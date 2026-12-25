//! Windows Precision Touchpad backend using Raw Input.
//!
//! A hidden message-only window registers for the touchpad top-level
//! collection (usage page 0x0D Digitizer, usage 0x05 Touch Pad) with
//! `RIDEV_INPUTSINK`, so reports arrive even while another app has focus.
//! Each report is decoded with the device's preparsed HID data.
//!
//! Raw Input is read-only: Windows keeps running its own gestures. Users
//! should set the 3/4-finger gestures they rebind to "Nothing" in Settings
//! (the app detects and explains this).

use crate::hid::{pad_size_mm, AxisCaps, FrameAssembler, SlotReading};
use crate::{DeviceInfo, InputError, InputHandle, Status};
use crossbeam_channel::{bounded, Sender};
use pady_core::{now_ms, Contact, TouchFrame};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use windows::core::{w, PCWSTR};
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification, HPOWERNOTIFY,
};
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const PAGE_GENERIC: u16 = 0x01;
const PAGE_DIGITIZER: u16 = 0x0D;
const USAGE_X: u16 = 0x30;
const USAGE_Y: u16 = 0x31;
const USAGE_TOUCHPAD: u16 = 0x05;
const USAGE_TIP_SWITCH: u16 = 0x42;
const USAGE_CONFIDENCE: u16 = 0x47;
const USAGE_CONTACT_ID: u16 = 0x51;
const USAGE_CONTACT_COUNT: u16 = 0x54;

pub(crate) fn start(frames: Sender<TouchFrame>) -> Result<InputHandle, InputError> {
    let handle = InputHandle::new(Arc::new(Mutex::new(Vec::new())));
    let (ready_tx, ready_rx) = bounded::<Result<(), InputError>>(1);
    let (thread_devices, status) = (handle.devices.clone(), handle.status.clone());
    std::thread::Builder::new()
        .name("pady-touchpad".into())
        .spawn(move || {
            // However the thread ends (stop, error, panic), report it.
            struct Exit(Arc<Status>);
            impl Drop for Exit {
                fn drop(&mut self) {
                    self.0.alive.store(false, Ordering::Release);
                }
            }
            let _exit = Exit(status.clone());
            status.thread_id.store(unsafe { GetCurrentThreadId() }, Ordering::Release);
            run(frames, thread_devices, status, ready_tx)
        })
        .map_err(|e| InputError::Os(e.to_string()))?;
    ready_rx.recv().map_err(|_| InputError::Os("touchpad thread exited during startup".into()))??;
    Ok(handle)
}

/// Ends the touchpad thread's message loop; it destroys its window on the way out.
pub(crate) fn stop(thread_id: u32) {
    if thread_id != 0 {
        let _ = unsafe { PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

struct State {
    frames: Sender<TouchFrame>,
    status: Arc<Status>,
    devices: Arc<Mutex<Vec<DeviceInfo>>>,
    parsers: HashMap<isize, Option<Touchpad>>,
    buf: Vec<u64>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn run(
    frames: Sender<TouchFrame>,
    devices: Arc<Mutex<Vec<DeviceInfo>>>,
    status: Arc<Status>,
    ready: Sender<Result<(), InputError>>,
) {
    crate::sched::raise_thread_priority();
    let mut parsers = HashMap::new();
    for handle in enumerate_touchpads() {
        if let Some(pad) = Touchpad::open(handle) {
            devices.lock().unwrap_or_else(|e| e.into_inner()).push(pad.info.clone());
            parsers.insert(handle.0 as isize, Some(pad));
        }
    }
    if parsers.is_empty() {
        let _ = ready.send(Err(InputError::NoTouchpad));
        return;
    }
    STATE.with(|s| *s.borrow_mut() = Some(State { frames, status, devices, parsers, buf: Vec::new() }));

    let (hwnd, power) = match unsafe { create_sink_window() } {
        Ok(h) => h,
        Err(e) => {
            let _ = ready.send(Err(InputError::Os(format!("could not register for touchpad input: {e}"))));
            return;
        }
    };
    let _ = ready.send(Ok(()));
    log::info!("listening for precision touchpad input");

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&msg);
        }
        // Give back what the window signed up for: left registered, each
        // listener (one per sleep, unlock or quiet spell) would leave its
        // handles open for as long as Pady runs.
        let _ = WTSUnRegisterSessionNotification(hwnd);
        if let Some(power) = power {
            let _ = UnregisterSuspendResumeNotification(power);
        }
        let _ = DestroyWindow(hwnd);
    }
    STATE.with(|s| *s.borrow_mut() = None);
    log::info!("stopped listening for touchpad input");
}

unsafe fn create_sink_window() -> windows::core::Result<(HWND, Option<HPOWERNOTIFY>)> {
    let instance = GetModuleHandleW(None)?;
    let class = w!("PadyRawInputSink");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: instance.into(),
        lpszClassName: class,
        ..Default::default()
    };
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class,
        PCWSTR::null(),
        WINDOW_STYLE(0),
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        None,
        instance,
        None,
    )?;
    let device = RAWINPUTDEVICE {
        usUsagePage: PAGE_DIGITIZER,
        usUsage: USAGE_TOUCHPAD,
        dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
        hwndTarget: hwnd,
    };
    RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32)?;
    // Hear about waking from sleep and unlocking, to start clean afterwards.
    // Neither is essential, so a failure is only logged.
    let power = match RegisterSuspendResumeNotification(HANDLE(hwnd.0), DEVICE_NOTIFY_WINDOW_HANDLE) {
        Ok(power) => Some(power),
        Err(e) => {
            log::warn!("no wake-from-sleep notifications: {e}");
            None
        }
    };
    if let Err(e) = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) {
        log::warn!("no unlock notifications: {e}");
    }
    Ok((hwnd, power))
}

/// After sleep or the lock screen: register for touchpad input again, pick
/// up touchpads that came back under a new handle, and end any touch that
/// was cut off, so the next gesture starts from a clean slate.
fn on_wake(state: &mut State, hwnd: HWND, why: &str) {
    log::info!("{why}: refreshing touchpad input");
    let device = RAWINPUTDEVICE {
        usUsagePage: PAGE_DIGITIZER,
        usUsage: USAGE_TOUCHPAD,
        dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
        hwndTarget: hwnd,
    };
    if let Err(e) = unsafe { RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) } {
        log::warn!("could not re-register for touchpad input: {e}");
    }
    for handle in enumerate_touchpads() {
        on_device_change(state, handle, true);
    }
    for pad in state.parsers.values_mut().flatten() {
        pad.assembler = FrameAssembler::default();
    }
    if let Some(pad) = state.parsers.values().flatten().next() {
        let lifted = TouchFrame {
            time_ms: now_ms(),
            contacts: Vec::new(),
            width_mm: pad.info.width_mm,
            height_mm: pad.info.height_mm,
        };
        if state.frames.send(lifted).is_err() {
            unsafe { PostQuitMessage(0) };
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            STATE.with(|s| {
                if let Some(state) = s.borrow_mut().as_mut() {
                    on_input(state, HRAWINPUT(lparam.0 as *mut c_void));
                }
            });
            // WM_INPUT must still reach DefWindowProc so the system can clean up.
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_INPUT_DEVICE_CHANGE => {
            let handle = HANDLE(lparam.0 as *mut c_void);
            STATE.with(|s| {
                if let Some(state) = s.borrow_mut().as_mut() {
                    on_device_change(state, handle, wparam.0 as u32 == GIDC_ARRIVAL);
                }
            });
            LRESULT(0)
        }
        WM_POWERBROADCAST if matches!(wparam.0 as u32, PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND) => {
            STATE.with(|s| {
                if let Some(state) = s.borrow_mut().as_mut() {
                    on_wake(state, hwnd, "woke from sleep");
                }
            });
            LRESULT(1)
        }
        WM_WTSSESSION_CHANGE if wparam.0 as u32 == WTS_SESSION_UNLOCK => {
            STATE.with(|s| {
                if let Some(state) = s.borrow_mut().as_mut() {
                    on_wake(state, hwnd, "unlocked");
                }
            });
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn on_device_change(state: &mut State, handle: HANDLE, arrived: bool) {
    let key = handle.0 as isize;
    let mut devices = state.devices.lock().unwrap_or_else(|e| e.into_inner());
    if arrived {
        if state.parsers.contains_key(&key) {
            return;
        }
        let pad = Touchpad::open(handle);
        if let Some(p) = &pad {
            log::info!("touchpad connected: {}", p.info.name);
            devices.push(p.info.clone());
        }
        state.parsers.insert(key, pad);
    } else if let Some(Some(pad)) = state.parsers.remove(&key) {
        log::info!("touchpad removed: {}", pad.info.name);
        if let Some(i) = devices.iter().position(|d| *d == pad.info) {
            devices.remove(i);
        }
    }
}

/// Where a HID record's reports start inside a `RAWINPUT` buffer (`bRawData`).
const REPORTS_AT: usize = offset_of!(RAWINPUT, data) + offset_of!(RAWHID, bRawData);

fn on_input(state: &mut State, input: HRAWINPUT) {
    let header = size_of::<RAWINPUTHEADER>() as u32;
    let mut size = 0u32;
    unsafe {
        GetRawInputData(input, RID_INPUT, None, &mut size, header);
    }
    if size == 0 {
        return;
    }
    // u64 backing keeps RAWINPUT suitably aligned.
    state.buf.resize((size as usize).div_ceil(8), 0);
    let ptr = state.buf.as_mut_ptr() as *mut c_void;
    let read = unsafe { GetRawInputData(input, RID_INPUT, Some(ptr), &mut size, header) };
    if read == u32::MAX || read < header {
        return;
    }
    let raw = unsafe { &*(ptr as *const RAWINPUT) };
    // The HID header (report size and count) must lie within what was read
    // before it is touched; the reports after it are checked below.
    if raw.header.dwType != RIM_TYPEHID.0 || (read as usize) < REPORTS_AT {
        return;
    }
    let key = raw.header.hDevice.0 as isize;
    let pad = state.parsers.entry(key).or_insert_with(|| {
        let pad = Touchpad::open(raw.header.hDevice);
        if let Some(p) = &pad {
            state.devices.lock().unwrap_or_else(|e| e.into_inner()).push(p.info.clone());
        }
        pad
    });
    let Some(pad) = pad.as_mut() else { return };

    let hid = unsafe { &raw.data.hid };
    let (report_size, count) = (hid.dwSizeHid as usize, hid.dwCount as usize);
    let Some(total) = report_size.checked_mul(count) else { return };
    if report_size == 0 || total > read as usize - REPORTS_AT {
        return;
    }
    // bRawData is a flexible array member that runs past the struct.
    let data = unsafe { std::slice::from_raw_parts_mut(ptr.cast::<u8>().add(REPORTS_AT), total) };
    for report in data.chunks_exact_mut(report_size) {
        if let Some(frame) = pad.parse(report) {
            state.status.last_frame_ms.store(frame.time_ms.max(1), Ordering::Relaxed);
            if state.frames.send(frame).is_err() {
                unsafe { PostQuitMessage(0) };
                return;
            }
        }
    }
}

fn enumerate_touchpads() -> Vec<HANDLE> {
    let entry = size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut count = 0u32;
    unsafe {
        if GetRawInputDeviceList(None, &mut count, entry) == u32::MAX || count == 0 {
            return Vec::new();
        }
        let mut list = vec![RAWINPUTDEVICELIST::default(); count as usize];
        let n = GetRawInputDeviceList(Some(list.as_mut_ptr()), &mut count, entry);
        if n == u32::MAX {
            return Vec::new();
        }
        list.truncate(n as usize);
        list.into_iter().filter(|d| d.dwType == RIM_TYPEHID && is_touchpad(d.hDevice)).map(|d| d.hDevice).collect()
    }
}

fn is_touchpad(device: HANDLE) -> bool {
    let mut info = RID_DEVICE_INFO { cbSize: size_of::<RID_DEVICE_INFO>() as u32, ..Default::default() };
    let mut size = info.cbSize;
    let ok =
        unsafe { GetRawInputDeviceInfoW(device, RIDI_DEVICEINFO, Some(&mut info as *mut _ as *mut c_void), &mut size) };
    if ok == u32::MAX || info.dwType != RIM_TYPEHID {
        return false;
    }
    let hid = unsafe { info.Anonymous.hid };
    hid.usUsagePage == PAGE_DIGITIZER && hid.usUsage == USAGE_TOUCHPAD
}

/// One finger slot = one HID link collection holding X and Y.
struct Finger {
    link: u16,
    has_id: bool,
}

struct Touchpad {
    info: DeviceInfo,
    preparsed: Vec<u64>,
    fingers: Vec<Finger>,
    x: AxisCaps,
    y: AxisCaps,
    contact_count_link: Option<u16>,
    has_confidence: bool,
    assembler: FrameAssembler,
    usages: Vec<u16>,
}

impl Touchpad {
    /// Read the report descriptor; `None` if this isn't a usable touchpad.
    fn open(device: HANDLE) -> Option<Touchpad> {
        let preparsed = preparsed_data(device)?;
        let pp = PHIDP_PREPARSED_DATA(preparsed.as_ptr() as isize);

        let mut caps = HIDP_CAPS::default();
        if unsafe { HidP_GetCaps(pp, &mut caps) } != HIDP_STATUS_SUCCESS {
            return None;
        }

        let mut n = caps.NumberInputValueCaps;
        let mut values = vec![HIDP_VALUE_CAPS::default(); n as usize];
        if unsafe { HidP_GetValueCaps(HidP_Input, values.as_mut_ptr(), &mut n, pp) } != HIDP_STATUS_SUCCESS {
            return None;
        }
        values.truncate(n as usize);

        let mut n = caps.NumberInputButtonCaps;
        let mut buttons = vec![HIDP_BUTTON_CAPS::default(); n as usize];
        if n > 0 && unsafe { HidP_GetButtonCaps(HidP_Input, buttons.as_mut_ptr(), &mut n, pp) } != HIDP_STATUS_SUCCESS {
            return None;
        }
        buttons.truncate(n as usize);

        let mut fingers: Vec<Finger> = Vec::new();
        let (mut x, mut y, mut contact_count_link) = (None, None, None);
        for v in &values {
            let usage = value_usage(v);
            match (v.UsagePage, usage) {
                (PAGE_GENERIC, USAGE_X) => {
                    x.get_or_insert_with(|| axis(v));
                    if !fingers.iter().any(|f| f.link == v.LinkCollection) {
                        fingers.push(Finger { link: v.LinkCollection, has_id: false });
                    }
                }
                (PAGE_GENERIC, USAGE_Y) => {
                    y.get_or_insert_with(|| axis(v));
                }
                (PAGE_DIGITIZER, USAGE_CONTACT_COUNT) => contact_count_link = Some(v.LinkCollection),
                _ => {}
            }
        }
        for v in values.iter().filter(|v| v.UsagePage == PAGE_DIGITIZER && value_usage(v) == USAGE_CONTACT_ID) {
            if let Some(f) = fingers.iter_mut().find(|f| f.link == v.LinkCollection) {
                f.has_id = true;
            }
        }
        let has_confidence = buttons.iter().any(|b| b.UsagePage == PAGE_DIGITIZER && button_has(b, USAGE_CONFIDENCE));
        let (x, y) = (x?, y?);
        if fingers.is_empty() {
            return None;
        }
        let (width_mm, height_mm) = pad_size_mm(&x, &y);
        let info = DeviceInfo {
            // Many pads report a bus name ("HIDI2C Device"); keep it as a hint only.
            name: match product_name(device) {
                Some(n) if n.to_ascii_lowercase().contains("touch") => n,
                Some(n) => format!("Precision Touchpad ({n})"),
                None => "Precision Touchpad".into(),
            },
            width_mm,
            height_mm,
            max_contacts: fingers.len().min(u8::MAX as usize) as u8,
        };
        log::info!(
            "touchpad `{}`: {:.0}×{:.0} mm, {} finger slots{}",
            info.name,
            width_mm,
            height_mm,
            fingers.len(),
            if has_confidence { ", palm rejection" } else { "" }
        );
        let max_usages = unsafe { HidP_MaxUsageListLength(HidP_Input, PAGE_DIGITIZER, pp) }.max(16) as usize;
        Some(Touchpad {
            info,
            preparsed,
            fingers,
            x,
            y,
            contact_count_link,
            has_confidence,
            assembler: FrameAssembler::default(),
            usages: vec![0; max_usages],
        })
    }

    fn parse(&mut self, report: &mut [u8]) -> Option<TouchFrame> {
        let pp = PHIDP_PREPARSED_DATA(self.preparsed.as_ptr() as isize);
        let value = |page: u16, link: u16, usage: u16, report: &[u8]| -> Option<u32> {
            let mut v = 0u32;
            let status = unsafe { HidP_GetUsageValue(HidP_Input, page, link, usage, &mut v, pp, report) };
            (status == HIDP_STATUS_SUCCESS).then_some(v)
        };

        let contact_count = self
            .contact_count_link
            .and_then(|link| value(PAGE_DIGITIZER, link, USAGE_CONTACT_COUNT, report))
            .unwrap_or(0);

        let mut slots = Vec::with_capacity(self.fingers.len());
        for (i, f) in self.fingers.iter().enumerate() {
            let mut len = self.usages.len() as u32;
            let status = unsafe {
                HidP_GetUsages(HidP_Input, PAGE_DIGITIZER, f.link, self.usages.as_mut_ptr(), &mut len, pp, report)
            };
            let pressed = if status == HIDP_STATUS_SUCCESS { &self.usages[..len as usize] } else { &[][..] };
            let x = value(PAGE_GENERIC, f.link, USAGE_X, report).unwrap_or(0);
            let y = value(PAGE_GENERIC, f.link, USAGE_Y, report).unwrap_or(0);
            let id = if f.has_id { value(PAGE_DIGITIZER, f.link, USAGE_CONTACT_ID, report) } else { None };
            slots.push(SlotReading {
                id: id.unwrap_or(i as u32),
                x: sign_extend(x, &self.x),
                y: sign_extend(y, &self.y),
                tip: pressed.contains(&USAGE_TIP_SWITCH),
                confident: !self.has_confidence || pressed.contains(&USAGE_CONFIDENCE),
            });
        }

        let touching = self.assembler.push(contact_count, &slots)?;
        let (w, h) = (self.info.width_mm, self.info.height_mm);
        Some(TouchFrame {
            time_ms: now_ms(),
            contacts: touching
                .iter()
                .map(|s| Contact { id: s.id, x: self.x.to_mm(s.x, w), y: self.y.to_mm(s.y, h) })
                .collect(),
            width_mm: w,
            height_mm: h,
        })
    }
}

/// HidP_GetUsageValue returns the raw bits; logical ranges can be signed.
fn sign_extend(v: u32, caps: &AxisCaps) -> i32 {
    if caps.logical_min < 0 {
        v as i32
    } else {
        v.min(i32::MAX as u32) as i32
    }
}

fn axis(v: &HIDP_VALUE_CAPS) -> AxisCaps {
    AxisCaps {
        logical_min: v.LogicalMin,
        logical_max: v.LogicalMax,
        physical_min: v.PhysicalMin,
        physical_max: v.PhysicalMax,
        units: v.Units,
        unit_exp: v.UnitsExp,
    }
}

fn value_usage(v: &HIDP_VALUE_CAPS) -> u16 {
    unsafe {
        if v.IsRange.as_bool() {
            v.Anonymous.Range.UsageMin
        } else {
            v.Anonymous.NotRange.Usage
        }
    }
}

fn button_has(b: &HIDP_BUTTON_CAPS, usage: u16) -> bool {
    unsafe {
        if b.IsRange.as_bool() {
            (b.Anonymous.Range.UsageMin..=b.Anonymous.Range.UsageMax).contains(&usage)
        } else {
            b.Anonymous.NotRange.Usage == usage
        }
    }
}

fn preparsed_data(device: HANDLE) -> Option<Vec<u64>> {
    let mut size = 0u32;
    unsafe {
        GetRawInputDeviceInfoW(device, RIDI_PREPARSEDDATA, None, &mut size);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let n = GetRawInputDeviceInfoW(device, RIDI_PREPARSEDDATA, Some(buf.as_mut_ptr() as *mut c_void), &mut size);
        (n != u32::MAX && n > 0).then_some(buf)
    }
}

/// Friendly product string ("Synaptics HID Touchpad"), via the device path.
fn product_name(device: HANDLE) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    let mut len = 0u32;
    unsafe {
        GetRawInputDeviceInfoW(device, RIDI_DEVICENAME, None, &mut len);
        if len == 0 {
            return None;
        }
        let mut path = vec![0u16; len as usize + 1];
        if GetRawInputDeviceInfoW(device, RIDI_DEVICENAME, Some(path.as_mut_ptr() as *mut c_void), &mut len) == u32::MAX
        {
            return None;
        }
        // Zero access rights are enough for HidD_* string queries.
        let file = CreateFileW(
            PCWSTR(path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
        .ok()?;
        let mut name = [0u16; 128];
        let ok = HidD_GetProductString(file, name.as_mut_ptr() as *mut c_void, (name.len() * 2) as u32);
        let _ = CloseHandle(file);
        if !ok.as_bool() {
            return None;
        }
        let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        let s = String::from_utf16_lossy(&name[..end]).trim().to_string();
        (!s.is_empty()).then_some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// This process's listener window (an installed Pady may have its own).
    fn sink() -> HWND {
        let mut after = HWND::default();
        loop {
            let found = unsafe { FindWindowExW(HWND_MESSAGE, after, w!("PadyRawInputSink"), PCWSTR::null()) };
            let Ok(hwnd) = found else { return HWND::default() };
            if hwnd.0.is_null() {
                return hwnd;
            }
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
            if pid == std::process::id() {
                return hwnd;
            }
            after = hwnd;
        }
    }

    /// With the laptop's real touchpad: waking from sleep and unlocking
    /// refresh the listener and end any cut-off touch, and a stopped listener
    /// can be replaced by a fresh one. Skipped on machines without one (CI).
    #[test]
    fn survives_sleep_unlock_and_restart() {
        let (tx, rx) = crossbeam_channel::unbounded();
        let first = match start(tx.clone()) {
            Ok(handle) => handle,
            Err(InputError::NoTouchpad) => return,
            Err(e) => panic!("start: {e}"),
        };
        assert!(first.is_alive());
        let hwnd = sink();
        assert!(!hwnd.0.is_null(), "listener window exists");

        for (msg, wparam, what) in [
            (WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC as usize, "wake from sleep"),
            (WM_POWERBROADCAST, PBT_APMRESUMESUSPEND as usize, "wake by the user"),
            (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK as usize, "unlock"),
        ] {
            while rx.try_recv().is_ok() {}
            unsafe { SendMessageW(hwnd, msg, WPARAM(wparam), LPARAM(0)) };
            let frame = rx.recv_timeout(Duration::from_secs(2)).unwrap_or_else(|_| panic!("{what}: no frame"));
            assert!(frame.contacts.is_empty(), "{what}: every finger lifted, so no stale touch survives");
            assert!(first.is_alive(), "{what}: still listening");
        }

        first.stop(Duration::from_secs(2));
        assert!(!first.is_alive(), "stop ends the listener");
        assert!(sink().0.is_null(), "and removes its window");

        let second = start(tx).expect("a fresh listener starts after the old one stopped");
        assert!(second.is_alive());
        assert!(!sink().0.is_null());
        second.stop(Duration::from_secs(2));
        assert!(!second.is_alive());
    }

    /// The bounds check starts the reports exactly where `bRawData` sits,
    /// as the pointer arithmetic it replaced did.
    #[test]
    fn reports_start_at_braw_data() {
        let raw = RAWINPUT::default();
        let start = &raw as *const RAWINPUT as usize;
        let reports = unsafe { raw.data.hid.bRawData.as_ptr() } as usize;
        assert_eq!(reports - start, REPORTS_AT);
        assert_eq!(REPORTS_AT, size_of::<RAWINPUTHEADER>() + 2 * size_of::<u32>());
    }
}
