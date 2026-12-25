# Changelog

## 1.0.1 (2026-12-25)

A small fix release. Installed copies of 1.0.0 are offered it as an update.

### Fixed

- **Pady no longer piles up handles over days of use** (Windows). Each time the touchpad listener was replaced (after sleep, after unlocking, after a quiet spell) it left its sleep and unlock notifications registered, about seven handles a time: around a thousand after ten days on a laptop that sleeps often. Nothing broke, but it grew for as long as Pady ran. The listener now gives them back when it stops, and a test restarts it 300 times to keep it that way.

### Security

- **Updated the `serde_json` library to 1.0.157.** Version 1.0.154 had three advisories published in December 2026 (RUSTSEC-2026-0649, -0650 and -0659), one of them a stack overflow on deeply nested untrusted JSON. Pady only reads its own notes and settings files with it, so no way to trigger them in Pady is known; the update keeps the dependency check clean.

## 1.0.0 (2026-12-02)

The first public release.

Earlier builds were published under this number on 20 and 27 November and 1 December 2026; this one replaces them and adds note titles, filters for notes, a pin for quick notes, the "Cut" notice, the trim setting and the fixes listed below. If you installed an earlier build, download Pady again: a copy cannot update itself to a release with the same number.

Pady gives a precision touchpad 33 multi-finger gestures (taps, double and triple taps, holds, swipes, pinches and a three-finger drag) and lets each one run an action: a shortcut, volume, brightness, media keys, a link, an app, a command, the app switcher, a quick note. Gestures can differ per app, five starter presets get you going, and a first-run tutorial shows the basics. It runs as one small process in the tray, updates itself, keeps a backup of your settings before every change, and sends nothing anywhere.

### New since the last preview build

- **Choose an app from a menu.** *Launch an app* and *Switch to an app* now have a **Choose an app** button: a searchable list of everything installed, with icons, the same apps Start shows. Type a few letters, press Enter, done. It also finds apps that have no file to browse to (Microsoft Store and other packaged apps such as Claude or WhatsApp), and stores an address that keeps working when the app updates. Gesture cards show the app's name instead of its path. On Linux the list comes from your desktop's app entries.
- **Quick note.** A new action (under *Everyday*): do the gesture in any app and a small note opens by the cursor. Esc, Ctrl+Enter, a click elsewhere or the same gesture again saves it. It is made to be instant: while a Quick note gesture is set, the note's window is kept ready in the background, so the gesture only has to show it.
- **Selected text in quick notes** (Settings › General, off by default). With it on, a quick note starts with the text you had selected. This is the one thing that makes Pady open the clipboard: it presses Ctrl+C, reads the text and puts back what was there, while the note is already on screen. In a terminal the note still starts empty, because Ctrl+C means something else there.
- **Notes page.** Everything you jot down, in the app: search (matches are highlighted), `#tags`, colours, pins, to-do lists you can tick, a reading view, and sorting. Notes save as you type. Deleting has an **Undo**, Ctrl+N starts a note, Ctrl+F searches, and **Export all notes** writes them into one Markdown file. Notes are plain text in `notes.json` next to the config, on your computer only.
- **Pin a quick note.** A pin button in the quick note's corner (or Ctrl+P) keeps the note on screen, on top of other windows, when you click into another app, so you can copy things into it or read from it while you work. Closing it still saves it. While it's pinned, the Quick note gesture brings it back to the front, and does it again to save and close. Each new note starts unpinned.
- **A "Cut" notice.** Cutting (Ctrl+X, Shift+Delete, or a gesture bound to them) shows its own pill with scissors instead of "Copied". Cut from a right-click menu still says "Copied": Pady only sees that the clipboard changed, never what was in it or how.
- **Clipboard history.** A new action that opens the system's own clipboard history (Win+V on Windows, Super+V on Linux desktops that have one), so a gesture can paste something you copied earlier.
- **Notes have titles.** The open note has a title field above its text, and the list, the search, sorting by title, copying and the export all use it. Enter in the title moves on to the text. A note without a title, such as one taken with the Quick note gesture, is still shown by its first line.
- **Filter notes by date and app.** Two menus above the list: when a note was taken (today, yesterday, the last 7 or 30 days, older, or a day you pick) and the app you were in when you took it, each with how many notes it holds. They work together with the search, tags and colours, and **All** clears them.
- **A Notes page that fits the window.** The list is grouped under headings (Pinned, Today, Yesterday, Last 7 days and so on), the open note shows its title, its dates and its buttons in one header, and Heading, Bold and Italic sit next to To-do and List. The list and the note fill the window's height, so the colours and the word count stay in view, and with no notes the page shows one clear way to start.
- **Trim spaces when pasting** (Settings › General, off by default, Windows). Text copied from a web page often starts with a space, a tab or a line break picked up from the page's layout, and a form field shows it as a gap before the text. With this on, a gesture that pastes (Ctrl+V or Shift+Insert) first removes the blank space around a single copied line. Text of several lines is left alone, so code keeps its indentation, and so is anything copied together with a picture. Formatting copied with the line stays. To do this Pady reads the copied text; it keeps and sends nothing, and with the setting off a paste gesture never opens the clipboard.
- **"No update available."** Checking for updates when there is nothing newer now says so: in About, in a short notice, and in the tray menu. When GitHub has no release to compare with, that counts as no update too. Without a connection, Pady says in plain words that it couldn't reach GitHub.
- **The log says why a "Copied" notice stayed away.** When the clipboard changes and Pady doesn't announce it, the log names the reason (for example, that a program other than the one in front wrote it), at most twelve times per run. It never records what was copied.

### Security

- **Assessed before launch.** A full security and performance assessment in November 2026: a threat model, attack tests, fuzzing, load and 30-minute soak tests. Fourteen findings, twelve fixed and held in place by tests that run on every change, two open and documented. The write-up is in [security/REPORT.md](security/REPORT.md).
- **Control Flow Guard on Windows.** `pady.exe` and `pady-cli.exe` are now built with it, next to the address randomization and data execution prevention they already had. It stops a corrupted function pointer from being called, should the code that talks to Windows directly ever have a memory bug. No measurable cost.
- **Updated the `url` library to 2.5.9.** Version 2.5.8 could crash on a deeply nested `blob:` address (RUSTSEC-2026-0592, published 20 November 2026). Pady only handles its own pages and the update address with it, so no way to trigger it in Pady is known; the update keeps the dependency check clean.
- **Updated the `cookie` library to 0.18.3.** Version 0.18.2 could repeat a nonce for private cookies in a process that forks (RUSTSEC-2026-0594, published 23 November 2026). Pady uses no private cookies and never forks, so it was not affected; the update keeps the dependency check clean.

## Before 1.0.0: preview builds

These builds were handed out while Pady was being made, under version numbers that ran past 1.0.0. They are no longer offered, and everything in them is in 1.0.0. The notes are kept as the project's history.

### Preview 1.1.2 (2026-11-16)

Safer and steadier: the fixes from a security and performance assessment of 1.1.1. The full write-up is in [security/REPORT.md](security/REPORT.md).

#### Security

- **Programs are never started from the current folder by a bare name (Windows).** *Launch*, *Switch to an app* and *Open a link* let Windows look in the folder Pady was started from first, so a file planted there under an app's name ran in its place. Pady now finds a bare name itself: App Paths, the Windows folders, then `PATH`. A link without a scheme opens as `https://` and is never taken for a file name.
- **The log leaves out what may be secret.** A failed action used to be logged with its whole command or link, and bug reports ask for the log. It now names a command by its program and a link by its site. Line breaks and escape codes in device and app names can no longer forge log lines.
- **Limits on the config file.** A config over 4 MB is refused, and profiles (200), apps per profile (100), name lengths and command lengths are capped, so a huge or hostile config can't fill the disk with backups or slow every gesture.
- **A tighter window policy.** The settings window's Content Security Policy now also forbids plugins, frames, and changing the page's base or form targets.
- **A pinned release pipeline.** Every GitHub Action is pinned to an exact commit, the updater signing key reaches only the two build steps that sign, and CI runs with a read-only token. A new workflow scans the history for secrets and runs CodeQL.
- **The website treats GitHub's answer as text.** Download links from the release API are built as elements and must point at Pady's releases.

#### Fixed

- **Saving from two places at once could tear the config.** The window, the tray switch and `pady-cli` shared one temp file; a save could be renamed into place half-written, and the next start fell back to defaults. Every save now has its own temp file, is flushed to disk before the rename, and cleans up after a crash.
- **One misdated backup switched backups off.** A backup dated in the future (after the clock was wrong for a while) made every later save look too recent to back up. Such copies no longer count, and are the first to be pruned.
- **Run commands with quotes work on Windows.** A command such as `"C:\Program Files\App\app.exe" --flag` reached `cmd` mangled and never ran as written.

#### Performance

- **Volume and brightness stop when your fingers do.** Steps of a repeating swipe that queue up behind a slow one now run as a single change of their sum. With a 5 ms step, a fast 400 mm swipe went from 195 calls over 1.07 s to 2 calls in 11 ms. A slow swipe still moves step by step.
- **Profile lookup is 4 times faster** (75 µs instead of 303 µs with 200 profiles) and allocates nothing.
- **A performance gate**: CI fails when allocations per frame are more than 20% over a recorded baseline. Time per frame is held to 20% on the machine the baseline was recorded on, as a step before each release. Load, spike and 30-minute soak results are in [docs/benchmarks.md](docs/benchmarks.md).

### Preview 1.1.1 (2026-11-12)

Faster gestures and a quieter language notice.

#### Performance

- **Actions go out first.** Pady used to update its stats, notices and window before running a gesture's action; now the action runs first and the rest follows. On a test where that work takes 5 ms, a gesture reached its action in 0.07 ms instead of 5.5 ms.
- **Taps learn your pace.** When a finger count has a double or triple tap too, a single tap waits for a possible second one. That wait now learns how quickly you tap again: after a few double taps it shrinks to just past your slowest recent gap (150 ms at the least, never more than Settings › Double-tap speed). A slower double tap that came out as two single taps widens it again.
- **App profiles cost less per gesture.** The app in front is remembered while its window stays in front, instead of being looked up for every gesture and every volume or brightness step.

#### Fixed

- **The keyboard language notice no longer shows up by itself.** Clicking between apps, or between parts of one window (a browser's address bar and its page), could look like a language switch, and so could an app setting its own language while nobody was typing. Only a real switch is named now.

### Preview 1.1.0 (2026-11-09)

Pick any open app with one slide.

#### Added

- **App switcher.** A new action that shows every open app, like Alt+Tab. On a swipe it stays open until you lift your fingers: slide sideways to pick an app (each 12 mm to the right moves to the next one, to the left goes back), then lift to switch to it. A finger the touchpad loses for a moment doesn't close it. On a tap or hold it's one Alt+Tab, back to the app you used last.

### Preview 1.0.0 (2026-11-03)

The first stable release: faster, calmer, and safer with your settings.

#### Added

- **Keyboard language notice.** Switch your keyboard language (Win+Space or Alt+Shift) and a corner notice names it, like "Arabic" or "English". It has its own switch under Settings › Animations (Windows).
- **More animation options.** A Glow switch for every glow (notices, the swipe glow and the app's own highlights), glow strength, animation speed and how long notices stay.
- **Switch keyboard language** is a new action for any gesture. The corner pill names the language you switched to.
- **Settings backups.** Pady keeps a copy of your settings before every change (the newest 50), and **Settings › Restore a backup** brings one back.

#### Changed

- **Calmer by default.** New installs show the corner notices (Copied, Pasted, keyboard language, actions, pinch steps) and keep everything else off: swipe glow, touches, card previews, the live touchpad and celebrations. Settings now has a Notices section for the pill, separate from Animations; the Animations switch no longer turns the notices off. Settings you've already saved stay as they are.
- **The screenshot notice** has its own switch and is off by default: the screenshot tool already shows itself.
- **Snappier taps.** When a finger count has a double or triple tap too, a single tap now waits 250 ms for a second one instead of 300 ms (new installs; change it under Settings › Double-tap speed).

#### Performance

- **Gestures act sooner on Windows.** The check for a full-screen game, made before every gesture, took 17–90 ms; it now takes about 0.1 ms.
- **Brightness responds at once.** The first step after starting took about 100 ms and now takes 8 ms; every later step is twice as fast.
- **Switching the keyboard language by gesture is instant.** It now uses Windows' language hotkey (Left Alt+Shift, or Ctrl+Shift if you set that) instead of Win+Space, so Windows' language pop-up and its animation no longer get in the way. If the hotkey is off, Pady falls back to Win+Space.
- **The keyboard language notice follows the switch.** After a gesture it appears within a frame, and switches made on the keyboard show within 0.1 s instead of up to 0.2 s.
- **Lighter while touching.** Gesture recognition is 3–4 times faster and no longer allocates memory per touch frame, and two-finger scrolling skips the glyph tracker when you have no glyphs.
- Apps opened by name ("Spotify") no longer search the Start menu every time.

#### Fixed

- A touchpad that reports a broken finger position for a moment no longer fires a swipe, pinch or drag, and a swipe keeps working after one.
- Pausing Pady now stops the very next tap or hold too.
- On Windows, apps launched with arguments containing backslashes or quotes get exactly the arguments you wrote.
- A link starting with `-` is refused instead of being handed to the browser as an option.
- On Linux with `pactl`, volume steps stop at 100% instead of over-amplifying.
- The Test button keeps volume and brightness steps in range, like saved gestures.
- Smaller fixes for touches at absurd positions, very long sessions, and strokes too broken to become a glyph.
- The website's live demo no longer shows a warning on load or an old version number, and always loads matching files after an update.
- The keyboard language notice now names the language in every app, Pady's own window included.

### Preview 0.6.1 (2026-10-29)

#### Changed

- **Copy and paste moved to three fingers.** Pinch three fingers together to copy, spread them to paste. If you have the five-finger version from 0.6.0 and three fingers are free, Pady moves it for you once.

### Preview 0.6.0 (2026-10-29)

#### Added
- **Copy and paste with one hand.** Close your hand on the touchpad (a five-finger pinch in) to copy, and open it to paste. It's in the Recommended, Like a Mac and Productivity sets; if you set Pady up before, the app offers to add it once.
- **"Pasted" notice.** Pasting with a gesture gets its own glowing corner notice, like "Copied".
- **Swipe glow.** A soft glow in Pady's colours grows at the screen edge a swipe is heading for, and flashes when it fires (only for swipes that do something). Windows.
- **Pinch steps.** A corner notice counts each zoom step while you pinch. Windows.
- **Action notices.** Screenshots, play/pause and track changes get a small corner notice, since there's nothing else to see. Windows.
- **Gesture hints** (off by default): a corner notice names each gesture and what it did, while you learn your gestures. Windows.
- **Show touches** (off by default): glowing fingertips follow your fingers on a small touchpad in the corner, for recording tutorials. Windows.
- **Gesture previews.** On the Gestures page, the cards take turns playing a little loop of the fingers doing them.
- **Live touchpad in Settings.** The Pinch section shows your fingers as you move them.
- **First-time celebrations.** A small burst of confetti the first time each gesture works.
- **An Animations section in Settings**, with one switch for everything and one for each animation.

#### Changed
- "Copied" only shows for copies you make in the app in front of you, not when another program (a clipboard manager, cloud clipboard sync, a password manager) changes the clipboard.

#### Performance
- The glow and the touch pad are drawn once; each frame only moves them and changes their opacity, paced by the display, at about 0.2 ms of work per frame. With nothing moving, the thread sleeps and costs nothing.

### Preview 0.5.3 (2026-10-28)

#### Changed
- **Pinches register the way people actually pinch.** Pady now follows the span of your whole hand (the two fingers furthest apart) instead of the average spread, so pinches with a tilted hand, or where only the thumb moves, count straight away. When a pinch and a swipe are a close call, the pinch wins, and a pinch so fast that the touchpad merges two fingers still counts.
- **Pinch has its own section in Settings**, with a "Try it now" tester that lights up when Pady sees your pinch, and the pinch sensitivity slider.
- **The corner notices glow.** "Copied" and "Gestures paused" are bigger and wrapped in a soft purple aura whose colours turn around the pill; it blooms as the notice lands and breathes while it rests. Every frame waits for the display, so it stays smooth.

### Preview 0.5.2 (2026-10-28)

#### Added
- **A "Copied" notice.** A small glass notice slides in at the top-right corner each time you copy something, and fades away a second later. Pady is told *that* you copied, never *what*. Turn it off in Settings.
- **Pady never ignores a gesture silently.** If a gesture is skipped because a full-screen game is in front, a notice in the corner says so.

#### Fixed
- **A watchdog keeps gestures alive.** Every two seconds Pady checks its touchpad listener and replaces it with a fresh one after the computer slept, if it ever stopped, or if no touch has arrived for ten minutes while the computer is in use.
- **Gestures keep working after the laptop sleeps.** Windows can keep reporting a full-screen game after waking or unlocking (the lock screen counts), which paused every gesture until another window came to the front. Pady now also checks that the window in front really fills the screen and isn't part of Windows itself.
- After waking from sleep or unlocking, Pady re-registers for touchpad input and clears any touch that was cut off, so the first gesture starts clean.
- The log now says when gestures pause for a full-screen game and when they resume, and which app was in front.

#### Performance
- **Gestures stay instant on a busy computer.** On Windows, the touchpad, engine and action threads run at the highest normal priority, so a game, a compile or a video call can't make a gesture wait.
- **Holds, double taps and drag release fire on time.** Windows timers normally tick every ~15.6 ms; Pady asks for 1 ms timers only while one of these is pending and gives them back straight after, so idle battery use is unchanged.

#### Security
- **The updater no longer includes the `zip` library**, which had three known vulnerabilities (RUSTSEC-2026-0367, -0368, -0369). Pady's updates are a plain setup `.exe` or AppImage, so the zip support was never used.
- CI checks every dependency against the RustSec advisory database on each push and once a week.

### Preview 0.5.1 (2026-10-27)

#### Fixed
- **The first gesture after a long break is as quick as any other** on Windows. Pady no longer lets Windows put it in efficiency mode or page its memory out while it waits, and runs slightly above normal priority. It keeps about 48 MB resident; idle CPU is still zero.

#### Added
- **Feedback from the app.** About has *Report a bug*, *Suggest a feature* and *Share feedback* buttons that open a short GitHub form with your Pady version filled in.
- The website and README now warn up front to set Windows' own three- and four-finger gestures to *Nothing*.

### Preview 0.5.0 (2026-10-27)

#### Added
- **Browse for an app.** "Launch an app" and "Switch to an app" have a Browse… button that opens a file picker for apps and shortcuts (the Start menu on Windows).
- **Apps by name.** Type an app's name as it appears in Start (like `Antigravity`) and Pady finds its Start menu shortcut. "Switch to an app" also recognises shortcuts.

#### Changed
- New motto: *Your touchpad, finally awake.*

### Preview 0.4.6 (2026-10-27)

#### Changed
- The About page ends with a small "made by" signature, with links to the creator's LinkedIn and GitHub.

### Preview 0.4.2 (2026-10-27)

#### Fixed
- **A crash during a three-finger drag no longer leaves the mouse button held down** on Windows. Pady lets go of the button before it exits. (On Linux the system already did.)
- The website no longer says Pady works entirely offline: it checks GitHub for updates twice a day, which you can turn off.

### Preview 0.4.1 (2026-10-27)

#### Changed
- **Pady starts with your computer by default.** The first launch registers it to start quietly in the tray when you sign in, so gestures are always on. Turning it off in Settings is remembered.

### Preview 0.4.0 (2026-10-27)

#### Added
- **Auto-update.** Pady checks GitHub for a new version twice a day and offers it in the tray menu and as a notice in the window; one click downloads it, verifies its signature, installs it and restarts. Windows installs and the AppImage update themselves; .deb/.rpm installs are told to update through the package manager. Turn checking off in Settings.
- **MIT license.**
- The release workflow signs installers through SignPath (free for open source) once the project is set up there, and publishes the files the updater needs.

### Preview 0.3.2 (2026-10-27)

#### Changed
- **Volume uses Windows' own slider.** Volume and mute gestures press the real volume keys, so Windows shows its familiar volume flyout, and each step takes well under a millisecond instead of about 13 ms. Pady's own level pill is now off by default on Windows (it stays on by default on Linux, and is still a setting).
- **Volume and brightness swipes glide.** A repeating swipe bound to volume or brightness now steps 2% at a time every couple of millimetres, so the level follows your finger like a slider instead of jumping 4% every 7 mm.

### Preview 0.3.1 (2026-10-25)

#### Performance
- **The open settings window no longer keeps the CPU busy while idle.** A card under the mouse pointer replayed its animation forever (about 19% of a CPU core); it now plays twice. The Live page and the tutorial's touchpad draw only while fingers are down, and the tutorial's welcome animation rests after three loops.
- New measuring tools: `cargo bench -p pady-core` (cost per touch frame, gesture → action latency) and `cargo run -p pady-actions --release --example time_actions` (how long volume, mute and brightness take).

#### Security and robustness
- Pady's commands now need a permission that only the main window has; the overlay window can only listen for level updates.
- Stricter limits on what devices report: Raw Input records are size-checked before they're read, descriptor ranges no longer overflow, and absurd contact or slot counts are capped (a bogus device could otherwise make Pady grow without limit or exit at start-up).
- Hand-edited settings are clamped to workable ranges and volume/brightness steps to ±100%, and a driver glitch can no longer turn one frame into millions of repeated steps.
- Fuzz tests now feed random device reports, multitouch events, configs, triggers, shortcuts and frames through every parser on each CI run.

### Preview 0.3.0 (2026-10-25)

#### Added
- **Double and triple taps** for 3, 4 and 5 fingers (`doubletap:N`, `tripletap:N`). Single taps only wait to be told apart where a multi-tap is bound; the "Double-tap speed" setting controls how long.
- **Guided first-run tutorial.** It checks the touchpad, helps turn off clashing OS gestures, picks a starter preset and lets you practise with live feedback. You can reopen it from About.
- **Starter presets**: Recommended, Like a Mac, Media, Productivity and Minimal, in the tutorial, in Settings and through `pady-cli config preset <id>` / `pady-cli presets`.
- **Pause in full-screen games** (Windows): gestures, drags included, are ignored while a game runs in exclusive full screen.
- **Linux helper tools.** *Fix permissions* also installs missing helpers (brightnessctl, xdotool, wmctrl, playerctl) with the system package manager, and Pady flags bindings that need one.
- A redesigned README with screenshots and an animated demo, plus contributing and security guides, issue and PR templates, and Dependabot.

#### Performance
- **The settings window is freed when closed.** In the tray, Pady holds no WebView at all, and the volume/brightness overlay is drawn natively on Windows.
- **No CPU wake-ups while idle.** The engine sleeps until a frame arrives or a timer is due, instead of polling 60 times a second.

### Preview 0.2.0 (2026-10-25)

#### Added
- **Installers.**
  - Windows: a per-user setup `.exe` that installs WebView2 if it's missing, with the VC++ runtime linked statically so nothing else is needed, plus an MSI for managed PCs.
  - Linux: `.deb` and `.rpm` packages that declare their libraries and install a udev rule for touchpad and `/dev/uinput` access, plus an AppImage.
  - Uninstalling also removes autostart, and can remove your settings.
- **Fix permissions** (Linux): installs the same udev rule from inside the app (one password prompt), and as `pady-cli fix-permissions`.
- A release pipeline that builds every installer with SHA-256 checksums, and signs Windows builds once a certificate secret is added.
- A log file (`%LOCALAPPDATA%\com.lumidren.pady\logs` on Windows, `~/.local/share/com.lumidren.pady/logs` on Linux), rotated at 1 MB, that also records crashes.
- **Pinch gestures**: `pinch:N:in` and `pinch:N:out` for 3–5 fingers. With `repeat`, a single pinch keeps stepping, so the new default 4-finger pinch zooms smoothly with `ctrl+minus` / `ctrl+equal`.
- **Per-app profiles**: override any tap, hold, swipe or pinch while specific apps are in front, or switch a gesture off there. The profile editor can detect an app when you switch to it, and `pady-cli app` prints app names as you switch.
- **Level overlay**: while volume or brightness changes, a pill near the bottom of the screen under your cursor shows the level. It can't take focus or clicks. Toggle it with `show_overlay`.
- `pady-cli doctor`: a one-screen health check covering config, touchpad, clashing OS gestures, app detection and autostart.
- `pinch_threshold_mm` setting.
- Linux: palm rejection, touchpads plugged in after start are picked up, and per-app profiles on X11/XWayland and KDE Wayland.

#### Changed
- Gesture events report which profile a binding came from, including when a profile switches a gesture off ("Off in this app"), and actions report the resulting volume or brightness.
- Quitting Pady in the middle of a drag releases the mouse button instead of leaving it held down.
- `pady-cli.exe` no longer needs the VC++ Redistributable.
- Windows touchpad conflicts are merged into one warning per finger count.

### Preview 0.1.0

- First version: 3–5 finger taps, holds, swipes (with scrubbing) and three-finger drag, on Windows Precision Touchpads and Linux evdev.
- Actions: keyboard shortcuts, volume, mute, brightness, media keys, links (optionally in a chosen browser), launch or switch to apps, commands and lock.
- Tauri desktop app with a tray icon, live touchpad view, settings and conflict detection, and `pady-cli` for the terminal.
