//! Native executors for Pady actions, plus a few OS integrations the app
//! needs (start-with-system, detecting gestures the OS also handles).

pub mod apps;
#[cfg(windows)]
mod clipboard;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

pub use apps::{installed_apps, InstalledApp};

use pady_core::Config;
pub use pady_core::{ActionError, Executor};
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// The executor for this OS. Individual actions report their own errors, so
/// creating one never fails (e.g. a missing `/dev/uinput` only breaks keys).
pub fn executor() -> Box<dyn Executor> {
    #[cfg(windows)]
    return Box::new(windows::WindowsExecutor::new());
    #[cfg(target_os = "linux")]
    return Box::new(linux::LinuxExecutor::new());
    #[cfg(not(any(windows, target_os = "linux")))]
    return Box::new(pady_core::engine::LogExecutor);
}

/// The link an `open_url` action opens, made safe to hand to a browser or
/// the system opener:
///
/// * It can't start with `-`: it travels as a command-line argument, and
///   Chromium's `--gpu-launcher=` runs a program. No real link starts so.
/// * A link without a scheme (`example.com`) becomes `https://example.com`.
///   Handed over as it was, the system opener took it for a *file name* in
///   the current folder first, and `example.com` is a perfectly good name
///   for a program there (`.com` files run on Windows).
///
/// App links (`spotify:`, `ms-settings:`) and full paths to a local file
/// (`C:\page.html`, `/home/me/page.html`, `\\server\share\page.html`) pass
/// through unchanged.
#[cfg(any(windows, target_os = "linux"))]
pub fn link(url: &str) -> Result<String, ActionError> {
    let url = url.trim();
    if url.is_empty() {
        return Err("there is no link to open".into());
    }
    if url.starts_with('-') {
        return Err(format!("`{url}` is not a link (links can't start with `-`)").into());
    }
    let scheme = url.split_once(':').map(|(s, _)| s).filter(|s| {
        let mut chars = s.chars();
        chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    let full_path = url.starts_with('/') || url.starts_with("\\\\") || url.starts_with('~');
    if scheme.is_some() || full_path {
        Ok(url.to_string())
    } else {
        Ok(format!("https://{url}"))
    }
}

/// Let go of the mouse button if a drag holds it; for crash handlers. On
/// Linux the kernel releases it by itself when Pady's virtual device closes.
pub fn release_held_button() {
    #[cfg(windows)]
    windows::release_held_button();
}

/// Executable name of the app in front (e.g. `chrome.exe` or `firefox`), as
/// matched by per-app profiles. `None` where the OS won't say (e.g. native
/// Wayland without a helper).
pub fn foreground_app() -> Option<String> {
    #[cfg(windows)]
    return windows::foreground_app();
    #[cfg(target_os = "linux")]
    return linux::LinuxExecutor::new().foreground_app();
    #[cfg(not(any(windows, target_os = "linux")))]
    None
}

/// The text selected in the app in front, or `None` if nothing is.
///
/// Windows: copied with Ctrl+C, with the clipboard put back afterwards; it
/// waits for the app to answer, at most `wait`. Linux: the primary selection
/// (whatever is highlighted), read with wl-paste, xclip or xsel.
pub fn selected_text(wait: std::time::Duration) -> Result<Option<String>, ActionError> {
    #[cfg(windows)]
    return clipboard::selected_text(|| windows::press("ctrl+c"), wait);
    #[cfg(target_os = "linux")]
    return {
        let _ = wait;
        linux::primary_selection()
    };
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = wait;
        Ok(None)
    }
}

/// "Trim spaces when pasting" is on.
static TRIM_PASTE: AtomicBool = AtomicBool::new(false);
/// Called right before Pady writes to the clipboard.
static CLIPBOARD_WRITE: OnceLock<fn()> = OnceLock::new();
/// Called right before a gesture presses a cut shortcut.
static CUT_SENT: OnceLock<fn()> = OnceLock::new();

/// Turn "Trim spaces when pasting" on or off (Windows; nothing happens
/// elsewhere). On: a gesture that pastes (Ctrl+V or Shift+Insert) first
/// looks at the copied text and, if it is one line with blanks around it,
/// puts the line back without them. Off, the default: a paste gesture
/// presses its keys and never opens the clipboard.
pub fn set_trim_paste(on: bool) {
    TRIM_PASTE.store(on, Ordering::Relaxed);
}

/// Have `hook` called right before Pady writes a trimmed line to the
/// clipboard, so the app can keep its own "Copied" notice quiet. The
/// first hook set stays.
pub fn on_clipboard_write(hook: fn()) {
    let _ = CLIPBOARD_WRITE.set(hook);
}

/// Have `hook` called right before a gesture presses Ctrl+X or
/// Shift+Delete, so the app can call the clipboard change that follows a
/// cut rather than a copy. The first hook set stays.
pub fn on_cut(hook: fn()) {
    let _ = CUT_SENT.set(hook);
}

#[cfg(windows)]
pub(crate) fn cut_coming() {
    if let Some(hook) = CUT_SENT.get() {
        hook();
    }
}

#[cfg(windows)]
pub(crate) fn trim_paste() -> bool {
    TRIM_PASTE.load(Ordering::Relaxed)
}

#[cfg(windows)]
pub(crate) fn clipboard_write_coming() {
    if let Some(hook) = CLIPBOARD_WRITE.get() {
        hook();
    }
}

/// Something on this system that will fight with the user's bindings.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Conflict {
    pub message: String,
    /// What the user can do about it.
    pub fix: String,
    /// Whether [`open_touchpad_settings`] leads somewhere useful for it.
    pub can_open_settings: bool,
    /// Whether [`fix_permissions`] solves it.
    pub can_fix: bool,
}

/// OS gesture handling or permission problems that clash with `config`.
pub fn conflicts(config: &Config) -> Vec<Conflict> {
    #[cfg(windows)]
    return windows::conflicts(config);
    #[cfg(target_os = "linux")]
    return linux::conflicts(config);
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = config;
        Vec::new()
    }
}

/// Grant what only an administrator can: on Linux, install the udev rule
/// that lets the signed-in user read touchpads and use `/dev/uinput` (one
/// polkit password prompt; the .deb and .rpm packages already include it).
/// Windows needs nothing extra.
pub fn fix_permissions() -> Result<(), ActionError> {
    #[cfg(target_os = "linux")]
    return linux::fix_permissions();
    #[cfg(not(target_os = "linux"))]
    Err("Pady needs no extra permissions on this OS".into())
}

/// Open the OS touchpad settings page.
pub fn open_touchpad_settings() -> Result<(), ActionError> {
    #[cfg(windows)]
    return windows::open_touchpad_settings();
    #[cfg(target_os = "linux")]
    return linux::open_touchpad_settings();
    #[cfg(not(any(windows, target_os = "linux")))]
    Err("not supported on this OS".into())
}

/// Is Pady registered to start when the user logs in?
pub fn autostart_enabled() -> bool {
    #[cfg(windows)]
    return windows::autostart_enabled();
    #[cfg(target_os = "linux")]
    return linux::autostart_enabled();
    #[cfg(not(any(windows, target_os = "linux")))]
    false
}

/// Register or unregister `exe` (started with `--hidden`) to run at login.
pub fn set_autostart(enabled: bool, exe: &Path) -> Result<(), ActionError> {
    #[cfg(windows)]
    return windows::set_autostart(enabled, exe);
    #[cfg(target_os = "linux")]
    return linux::set_autostart(enabled, exe);
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (enabled, exe);
        Err("not supported on this OS".into())
    }
}

#[cfg(all(test, any(windows, target_os = "linux")))]
mod tests {
    #[test]
    fn links_cannot_smuggle_in_options() {
        for bad in ["--gpu-launcher=calc.exe", " -profile /tmp/x", "-", "\t--help", "", "  "] {
            assert!(super::link(bad).is_err(), "{bad:?}");
        }
        for good in ["https://example.com/a-b", "mailto:me@example.com", "ms-settings:display", "spotify:track:1"] {
            assert_eq!(super::link(good).unwrap(), good);
        }
    }

    #[test]
    fn a_link_without_a_scheme_is_a_web_address_never_a_file_name() {
        for (typed, opened) in [
            ("example.com", "https://example.com"),
            (" youtube.com/watch?v=1 ", "https://youtube.com/watch?v=1"),
            ("calc.exe", "https://calc.exe"),
            ("..\\..\\evil.bat", "https://..\\..\\evil.bat"),
            ("localhost:8080/x", "localhost:8080/x"), // reads as scheme `localhost`: left to the opener
        ] {
            assert_eq!(super::link(typed).unwrap(), opened, "{typed:?}");
        }
        // Full paths to a local page are the user's own choice.
        for path in ["C:\\Users\\me\\page.html", "/home/me/page.html", "\\\\server\\share\\page.html", "~/page.html"] {
            assert_eq!(super::link(path).unwrap(), path);
        }
    }
}
