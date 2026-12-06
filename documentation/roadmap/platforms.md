# Phase 11: Windows and Linux, a study

A study, not a plan. It says what of Blossom carries over to Windows and Linux, what is macOS only, what the notch could be on a machine without one, which interface technology fits the rules of the project, and what to prototype first. Nothing here is decided: the choices belong to the maintainer, and the phase gets a specification once they are made.

Every claim says where it comes from:

- **code**: read in this repository.
- **confirmed**: stated by the linked page, an official source of the platform or of the tool, read for this study.
- **assumed**: an inference, or a source that was not read. To be checked before anything depends on it.

## In short

1. The domain, the application, the protocol, the plugin contract and the SDKs carry over. The adapter host does not compile for Windows as written: it is Unix only. The macOS app is all macOS.
2. On Windows, a topmost window that is never activated, at the top center of the screen, stands in for the notch; the system offers the styles for it.
3. On Linux, X11 allows such a window, and Wayland only through the layer shell protocol, which GNOME does not implement. GNOME would need a Shell extension, a second interface in JavaScript.
4. A native interface per platform means WinUI 3 in C# on Windows and GTK 4 on Linux. UniFFI makes C# bindings only through a third party that trails UniFFI. GTK 4 in Rust needs no bindings at all.
5. Prototype first: the core built and tested on Linux and Windows, a window that never takes focus on Wayland and on Windows, and the global shortcut through the portal of Wayland.

## What carries over

| Part | Carries over | What stands in the way | Source |
|---|---|---|---|
| `crates/domain`, `crates/application` | As is | Nothing: no I/O, no platform type | code |
| `crates/protocol` and its JSON Schema | As is | Nothing | code |
| `crates/bridge` | The Rust facade, as is | `bindings.sh` generates Swift only, with `--language swift`; `xcframework.sh` builds for the architecture of the Mac that builds. Each platform needs its own generation and packaging. | code |
| `crates/infrastructure`, the plugin host | Mostly | The paths a plugin may read are written `~/…` under the home folder; the tests make links with `std::os::unix::fs::symlink`. That Extism and wasmtime run on Windows and Linux is assumed here, not read. | code; assumed |
| `crates/infrastructure`, the adapter host | Linux, not Windows | `host.rs` imports `std::os::unix::process::CommandExt` without a condition and starts each adapter with `process_group(0)`; `process.rs` waits with `libc::waitid` and ends the group with `libc::killpg`. It does not compile for Windows. Windows groups processes with a job object: closing the last handle of a job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` terminates every process in it. | code; [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) |
| The search path of an adapter | Linux in part | The folders are `~/.bun/bin`, `~/.local/bin`, `/opt/homebrew/bin` and `/usr/local/bin`. [../decisions/commands.md](../decisions/commands.md) already says that Windows will need its own list. | code |
| `SIGPIPE` | Linux | The macOS app ignores it first thing in `main.swift`, and [../architecture/overview.md](../architecture/overview.md) says each app that embeds the core must. A Linux app does the same; Windows has no such signal, which is assumed. | code; assumed |
| The configuration file | As is | Its path is chosen by the app, `URL.applicationSupportDirectory` in the composition root, so each app picks its own folder. The preference `screen`, `builtIn` or `main`, assumes a laptop with a built-in display. | code |
| `sdks/adapter` | `serve` over stdio, as is | `listenForHooks` claims a Unix socket, limits the length of its path and sets its mode. Windows supports `AF_UNIX` stream sockets since build 17063; whether Bun and the mode checks behave the same there is assumed. | code; [AF_UNIX comes to Windows](https://devblogs.microsoft.com/commandline/af_unix-comes-to-windows/) |
| `adapters/mock`, `adapters/actions` | As is, with Bun and `gh` | That `gh` behaves the same on the three systems is assumed. | assumed |
| `adapters/claude`, `codex`, `gemini`, `cursor`, `copilot`, `antigravity`, `grok`, `kiro`, `kimi`, `vibe`, `qoder`, `qwen`, `zcode`, `devin`, `codebuddy`, `droid`, `codewhale`, `hermes`, `trae`, `qoderwork`, `qwenwork` | The TypeScript, not the hooks | Each hook is a POSIX shell command that runs `/usr/bin/curl` and `/usr/bin/true`, those of Claude Code and Qoder CLI `/bin/test` too, those of Cursor `/usr/bin/head`, `/usr/bin/sed` and `/usr/bin/printf`, those of Copilot CLI, Antigravity CLI, Grok Build, Kimi Code and Mistral Vibe `/usr/bin/printf` and `/bin/cat`, and those of a prompt of every agent, and of the start of a conversation of Antigravity CLI, `/bin/ps`, against `$HOME/Library/Application Support/Blossom/<agent>/socket`. Linux needs other paths; Windows needs commands for whatever shell each agent runs its hooks with, which was not researched. | code |
| `adapters/pi`, `adapters/omp`, `adapters/gjc`, `adapters/amp`, `adapters/mimo` | The TypeScript and the module, not the paths | The module posts with `node:http` to `$HOME/Library/Application Support/Blossom/<agent>/socket`; on Linux only the path changes. On Windows `HOME` may be unset and the folder is another; whether `node:http` reaches an `AF_UNIX` socket there is assumed. The adapter reads the terminal device with `/bin/ps`. | code; assumed |
| `adapters/opencode` | Linux as is, with Bun; not Windows | It reads `opencode/service.json` under `XDG_STATE_HOME` or `~/.local/state`, checks that it belongs to the user and that others cannot read or write it, checks the process it names with a signal of zero, and connects over HTTP to the loopback. On Windows `userInfo().uid` is -1 and a file has no such mode, so `readRegistration` would refuse every file. That OpenCode 2 registers its service the same way on Linux is assumed. | code; assumed |
| `sdks/plugin`, `plugins/tally` and every plugin | As is | A plugin is a WASM module without WASI. | code |
| Tooling | Turbo and Bun | `scripts/bootstrap.sh` requires `rustup`, `brew` and `xcodebuild`; CI runs on a macOS runner. | code |

## What is macOS only

Everything under `apps/macos`. The platform layer, `apps/macos/sources/platform`, imports AppKit, Carbon, ServiceManagement and CoreGraphics; the presentation layer is SwiftUI. All of this is read in the code.

| What it does | How macOS does it today |
|---|---|
| A window that never takes the keyboard by itself | `NSPanel` with `.nonactivatingPanel`, a level above the menu bar extras, on every Space and over full screen apps (`canJoinAllSpaces`, `fullScreenAuxiliary`) |
| The geometry of the notch | `NSScreen.safeAreaInsets`, `auxiliaryTopLeftArea` and `auxiliaryTopRightArea`; a virtual notch as tall as the menu bar on a screen without one |
| The pointer | Local and global monitors of `NSEvent`, and `PointerEngagement`, `PointerRest` and `KeyboardHold`, pure values with tests |
| The global shortcut | A Carbon hot key, `RegisterEventHotKey`, with the key found by name on the current layout through `TISCopyCurrentKeyboardLayoutInputSource` and `UCKeyTranslate` |
| Opening at login | `SMAppService` |
| The trackpad tap and the sounds | `NSHapticFeedbackManager`, and the system sounds Tink, Basso and Pop through `NSSound` |
| A full screen app in front | The activation notifications of `NSWorkspace` and the presentation options of the app in front |
| Files | `NSOpenPanel` to pick a plugin, `NSWorkspace.activateFileViewerSelecting` to show the configuration |
| VoiceOver | Labels of SwiftUI, and `AccessibilityNotification.Announcement` for what appears without focus |
| Type | SF Pro, the system font, as `CLAUDE.md` requires, and Geist Mono bundled for code |

Most rules about this behavior are already in the core: the mode, the queue of toasts, which panel opens, when a plugin is asked. What the app keeps is how to draw, how to measure the screen, and when the pointer gives the window the mouse and the keys.

## The notch without a notch

The words of the glossary hold here too: the shape is the notch and what grows from it the ear, whatever the screen. An extension below is a GNOME Shell extension, GNOME's own term, not a plugin of Blossom.

| Option | Windows | Linux |
|---|---|---|
| A shape at the top center of the screen, drawn like the virtual notch of macOS | A topmost window that is never activated, kept off the taskbar and out of Alt+Tab: see the next section. Confirmed as possible by the styles; how it looks next to the title bars of maximized windows is assumed. | On X11 a window of type dock or notification, kept above. On Wayland only through the layer shell, anchored to the top edge, which centers it on that edge; not on GNOME. |
| The taskbar or the panel | Desk bands, the old way into the taskbar, have not been supported since Windows 7 ([IDeskBand](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ideskband)). The Widgets board is a flyout of Adaptive Cards opened with Win+W, from a packaged app, and is not always on screen ([Widgets](https://learn.microsoft.com/en-us/windows/apps/design/widgets/)). | GNOME draws its top bar itself: a Shell extension, written in JavaScript, adds a button to it with `PanelMenu.Button` ([creating an extension](https://gjs.guide/extensions/development/creating.html)). That an extension is the only way in is assumed. KDE Plasma widgets were not researched. |
| An icon in the status area with a panel under it | `Shell_NotifyIcon` adds an icon to the notification area; on Windows 11 its balloons show as transient banners ([Shell_NotifyIcon](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw)). | StatusNotifierItem is the D-Bus specification for such icons ([StatusNotifierItem](https://wiki.freedesktop.org/Specifications/StatusNotifierItem/)). That GNOME shows none without an extension is assumed. |

The first option is the only one that keeps the product of [../product/notch.md](../product/notch.md): the ear, live on both sides, toasts and panels growing from one shape. The other two would make Blossom a tray app with a popup, a different product. That choice is the maintainer's.

### X11 and Wayland

On X11 a client places its own windows. The window manager specifications define `_NET_WM_STATE_ABOVE`, on top of most windows, and the types `_NET_WM_WINDOW_TYPE_DOCK` and `_NOTIFICATION`; none of them says anything about focus ([EWMH](https://specifications.freedesktop.org/wm/latest/ar01s05.html)). Focus is the input hint of ICCCM: a window that sets `WM_HINTS.input` to false and offers no `WM_TAKE_FOCUS` follows the model "No Input", and a window with override-redirect is not managed by the window manager at all ([ICCCM, section 4](https://tronche.com/gui/x/icccm/sec-4.html), a mirror of the X.Org text). How each window manager honours the hint is assumed.

On Wayland a client cannot place itself or stay on top: `xdg_toplevel` has no request for a global position or for staying above, `move` is only an interactive move, and `xdg_positioner` is only for popups ([xdg-shell](https://wayland.app/protocols/xdg-shell)). The layer shell protocol, `wlr-layer-shell-unstable-v1`, gives a surface a layer, background, bottom, top or overlay, anchors to the edges of the output, an exclusive zone, and a keyboard interactivity of `none`, which is the default and never takes focus, `exclusive`, or `on_demand` from version 4 ([wlr-layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1)). Its page lists KWin, Hyprland, COSMIC, niri, Sway, Wayfire, labwc, river and Mir among the compositors that support it, and Mutter, which is GNOME, Weston and Cage among those that do not; that reading of the table is assumed. A version under `ext` exists only as a draft request in wayland-protocols ([merge request 28](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/merge_requests/28)).

`on_demand` is close to the focus rule of Blossom: the surface gets the keyboard when the user clicks it, and never by itself. That the compositors that support version 4 behave alike is assumed.

## Which interface technology

The rule is native per platform. [../decisions/core.md](../decisions/core.md) says each platform builds a thin native app on the core, and [../decisions/native.md](../decisions/native.md) rejected Electron, Tauri and similar shells because they cannot guarantee the focus rule.

| Option | Platform | Binding to the core | For | Against |
|---|---|---|---|---|
| WinUI 3, Windows App SDK, in C# | Windows | UniFFI through `uniffi-bindgen-cs` | Microsoft calls it the recommended native framework for new desktop apps, XAML in C# or C++, Windows 10 1809 and later ([WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/)); it follows the theme of the system by itself ([themes](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes)), and that its controls are accessible without work is assumed. | `uniffi-bindgen-cs` is pinned to a version of UniFFI, its latest to 0.32.0, says it is young and that its output may change between versions, and limits strings and collections to 2^31 ([uniffi-bindgen-cs](https://github.com/NordSecurity/uniffi-bindgen-cs)). Blossom uses UniFFI 0.33 (code, `Cargo.toml`). The window that never activates still needs Win32 calls under WinUI, which is assumed. |
| Win32 from Rust, through `windows-rs` | Windows | None: the app is Rust and calls the core directly | The `windows` crate gives typed bindings to Win32, COM and WinRT, and `windows-sys` raw ones ([windows-rs](https://github.com/microsoft/windows-rs)). No foreign binding to keep in step. | Every control and its accessibility by hand. The repository makes no statement of support by Microsoft. |
| GTK 4, through `gtk4-rs` | Linux | None: the app is Rust | gtk-rs gives safe Rust bindings to GTK 4, generated from GIR, and is part of GNOME Circle ([gtk-rs](https://gtk-rs.org/)). `gtk4-layer-shell` has Rust bindings and is MIT ([gtk4-layer-shell](https://github.com/wmww/gtk4-layer-shell)). Accessibility over AT-SPI comes with GTK. | `gtk4-layer-shell` works only on Wayland compositors with the layer shell, and lists GNOME on Wayland and every X11 desktop as unsupported (same link), so X11 needs its own code path. |
| Qt 6 and QML, through CXX-Qt | Linux, also Windows | CXX-Qt, between Rust and C++ | Bindings both ways for Qt 5.15 and 6, with QML ([CXX-Qt](https://github.com/KDAB/cxx-qt)). | Its README says it is in early development and its API changes often. |
| Tauri, Slint, Flutter, Avalonia | All three | Varies | One interface for all. Tauri has window options `focus`, `focusable` and `alwaysOnTop` ([Tauri configuration](https://v2.tauri.app/reference/config/)) and uses WebKitGTK on Linux ([webview versions](https://v2.tauri.app/reference/webview-versions/)). Slint is declarative and usable from Rust ([Slint](https://slint.dev/)). Avalonia is MIT and .NET ([Avalonia](https://avaloniaui.net/)). Flutter builds Windows and Linux apps ([Flutter desktop](https://docs.flutter.dev/platform-integration/desktop)). | Against the decision of a native interface per platform. Tauri lists no non-activating panel. Slint is GPL, royalty free for desktop, or commercial. Whether any of them can hold the focus rule on Wayland is assumed doubtful, since xdg-shell has no way to stay on top. |

### What UniFFI generates

UniFFI supports Kotlin, Swift and Python fully; Ruby ships with it with some features missing, kept working but rarely given new ones ([UniFFI](https://mozilla.github.io/uniffi-rs/latest/)). Its README lists bindings by others for C, C#, C++, Dart, Go, Haskell, Java, Kotlin Multiplatform, Lua, Zig, and JavaScript for Firefox, for WASM and React Native, and for Node; bindings by others may need an older UniFFI and support some features in part. It calls UniFFI ready for production but far from 1.0, with advanced features that may break on an upgrade ([UniFFI README](https://github.com/mozilla/uniffi-rs/blob/main/README.md)).

So the bridge reaches C# and C++ only through a third party, and an app written in Rust needs no UniFFI at all. A Rust app would still keep the layers apart by crates, as [../decisions/layers.md](../decisions/layers.md) asks; whether it uses the FFI records of the bridge or the projections of the application directly is a choice of the phase, and assumed here to be the second.

## What AppKit does, on each system

| Concern | Windows | Linux, X11 | Linux, Wayland |
|---|---|---|---|
| A window that never takes the keyboard by itself | `WS_EX_NOACTIVATE`: a click does not make it the foreground window, and Narrator does not activate it; `WS_EX_TOPMOST` keeps it above; `WS_EX_TOOLWINDOW` keeps it off the taskbar and Alt+Tab ([extended styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles)). Shown with `SW_SHOWNOACTIVATE` ([ShowWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-showwindow)), placed with `HWND_TOPMOST` and `SWP_NOACTIVATE` ([SetWindowPos](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos)), and `MA_NOACTIVATE` keeps a click from activating it without losing the click ([WM_MOUSEACTIVATE](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-mouseactivate)). | The input hint, or override-redirect, with `_NET_WM_STATE_ABOVE` (EWMH and ICCCM above). | The layer shell with keyboard interactivity `none`, then `on_demand` once the user clicks (above). Not on GNOME. |
| Taking the keys after a click, a hover or the shortcut | The foreground needs the permission of `SetForegroundWindow`, which SetWindowPos names (same link); how an app that is never active takes the keys for a typed query is assumed to need activation on that click. | Assumed: `XSetInputFocus` on the click; not researched. | `on_demand`. |
| The global shortcut | `RegisterHotKey`, system wide, no permission named; it fails when the keys are already registered, which matches "taken by another app" in Blossom; Windows-key combinations are reserved ([RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey)). | `XGrabKey`, which fails with `BadAccess` when another client grabbed the same keys ([XGrabKey](https://xorg.freedesktop.org/archive/current/doc/man/man3/XGrabKey.3.xhtml)). | The portal `GlobalShortcuts`: a session, then `BindShortcuts` with a preferred trigger, which typically shows a dialog where the user sets the keys, and only once per session ([GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)). GNOME 48 lets apps register global shortcuts ([GNOME 48](https://release.gnome.org/48/developers/)); KDE is assumed. |
| Opening at login | The `Run` key of the user, a command line of 260 characters at most ([Run keys](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys)); the Startup folder ([KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)); for a packaged app, `windows.startupTask`, registered once the user started the app and switched through `StartupTask` ([extensions](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/desktop-to-uwp-extensions)). | A desktop entry in `~/.config/autostart` ([XDG Autostart](https://specifications.freedesktop.org/autostart/latest/)). | The same, or the portal `Background` with `autostart` inside Flatpak ([Background](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Background.html)). |
| Saying what appears without focus | `UiaRaiseNotificationEvent`, from Windows 10 1709 ([UiaRaiseNotificationEvent](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationcoreapi/nf-uiautomationcoreapi-uiaraisenotificationevent)), or `RaiseNotificationEvent` of an automation peer in WinUI 3 ([RaiseNotificationEvent](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.peers.automationpeer.raisenotificationevent)). That it works from a window that is never activated is assumed. | GTK 4 speaks AT-SPI ([GTK accessibility](https://docs.gtk.org/gtk4/section-accessibility.html)), a protocol over D-Bus that screen readers such as Orca read ([AT-SPI2](https://wiki.freedesktop.org/Accessibility/AT-SPI2/)), and `gtk_accessible_announce`, since GTK 4.14, asks the screen reader to say a message ([announce](https://docs.gtk.org/gtk4/method.Accessible.announce.html)). | The same. |
| Light and dark | `UISettings` and the foreground color it gives, with an event when it changes; WinUI 3 follows the system by itself ([themes](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes)). | `color-scheme` of `org.freedesktop.appearance` through the portal `Settings`: no preference, dark or light, with an accent color and contrast too ([Settings](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html)). | The same. |
| The trackpad tap | `InputHapticsManager`, for haptic mice, touchpads and pens, from Windows 11 and a 2026 SDK, on few devices, and only on the device that delivered input last ([haptics](https://learn.microsoft.com/en-us/windows/apps/develop/input/haptics), [InputHapticsManager](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics.inputhapticsmanager)). A tap for a toast, with no input before it, is assumed not to fire. | None found. | None found. |
| Sounds | Not researched. | Not researched. | Not researched. |
| The screen | No notch to measure; the top center of the work area. Assumed. | The work area and the struts of panels, `_NET_WM_STRUT_PARTIAL` (EWMH above). | The anchors and the exclusive zone of the layer shell (above). |

## Risks

| Risk | Why | Source |
|---|---|---|
| GNOME on Wayland | No layer shell, so no window that stays on top without the keyboard. The way in is a Shell extension in JavaScript, which can break with each release of GNOME Shell. | [wlr-layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1), [GNOME Shell extensions](https://gjs.guide/extensions/) |
| The global shortcut on Wayland | The user sets the keys in a dialog of the desktop, and the app cannot count on its preferred keys. The Shortcuts pane and the default `⌥ Space` assume the app chooses. | [GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html) |
| C# bindings | The C# generator trails UniFFI, one version behind the one Blossom uses. Upgrading UniFFI for Swift could wait on it. | [uniffi-bindgen-cs](https://github.com/NordSecurity/uniffi-bindgen-cs); code |
| The adapter host on Windows | Unix only today; a job object would replace the process group. | code; [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) |
| The hooks of the agents | Shell commands with macOS paths; on Windows they depend on the shell each agent runs its hooks with. | code; assumed |
| The focus rule on Windows | A window that is never activated cannot take typed keys; the click that arms it may have to activate it, and Windows limits which process may take the foreground. | [SetWindowPos](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos); assumed |
| Rules written for macOS | `CLAUDE.md` names SF Pro, `NSPanel`, `NSHapticFeedbackManager` and ProMotion. Another platform needs its own reading of those rules, which the maintainer gives. | code |
| Three interfaces | Each platform repeats the views and the platform layer. The core keeps the rules once, which is what it was built for. | [../decisions/core.md](../decisions/core.md) |

## What to prototype first

A suggested order, not a choice: each step is cheap and answers a question the next ones depend on. Steps 2 and 3 name GTK 4 and `windows-rs` because they are the shortest way to try a window; they do not answer the question of technology below.

1. **The core on Linux and Windows.** `cargo test` of the crates on both. Linux should pass; Windows shows how much of the adapter host must change. No interface needed.
2. **The window on Wayland.** GTK 4 and `gtk4-layer-shell`, anchored to the top, keyboard interactivity `none`, then `on_demand` after a click, on Sway and on KDE. Then the same on GNOME, to see what is left without an extension.
3. **The window on Windows.** A topmost window that is never activated, at the top center, with `windows-rs`; then a click that arms the keys for a typed query, and `RegisterHotKey`.
4. **The shortcut through the portal.** `GlobalShortcuts` on GNOME 48 and on KDE: what the dialog asks, and whether the preferred keys are kept.
5. **The bindings.** `uniffi-bindgen-cs` against `crates/bridge`, if Windows is C#; or a Rust app that uses the core directly, for either system.
6. **An agent.** The hooks of Claude Code on Linux, with the paths of that system, and on Windows.

## Open questions

| Question | Why it matters |
|---|---|
| Which desktops count: Windows 11 only, or 10 too; which Linux desktops, and GNOME on Wayland among them? | GNOME on Wayland needs an extension; Windows 10 lacks the haptics API. |
| On a machine without a notch, a shape at the top center, or a tray app? | The second is a different product from [../product/notch.md](../product/notch.md). |
| WinUI 3 in C#, or Rust on both systems? | C# needs a third-party binding that trails UniFFI; Rust needs no binding but builds every control by hand on Windows. |
| What the design rules say on other systems: the system font, the springs, the tap | `CLAUDE.md` names macOS types and fonts. |

## Sources

Read for this study, on 2026-12-01:

- UniFFI: [user guide](https://mozilla.github.io/uniffi-rs/latest/), [README](https://github.com/mozilla/uniffi-rs/blob/main/README.md), [uniffi-bindgen-cs](https://github.com/NordSecurity/uniffi-bindgen-cs)
- Windows: [extended window styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles), [SetWindowPos](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowpos), [ShowWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-showwindow), [WM_MOUSEACTIVATE](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-mouseactivate), [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey), [Run keys](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys), [KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid), [package extensions](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/desktop-to-uwp-extensions), [UiaRaiseNotificationEvent](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationcoreapi/nf-uiautomationcoreapi-uiaraisenotificationevent), [RaiseNotificationEvent](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.peers.automationpeer.raisenotificationevent), [themes](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes), [IDeskBand](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ideskband), [Shell_NotifyIcon](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw), [Widgets](https://learn.microsoft.com/en-us/windows/apps/design/widgets/), [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/), [windows-rs](https://github.com/microsoft/windows-rs), [haptics](https://learn.microsoft.com/en-us/windows/apps/develop/input/haptics), [InputHapticsManager](https://learn.microsoft.com/en-us/uwp/api/windows.devices.haptics.inputhapticsmanager), [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects), [AF_UNIX comes to Windows](https://devblogs.microsoft.com/commandline/af_unix-comes-to-windows/)
- Linux: [EWMH](https://specifications.freedesktop.org/wm/latest/ar01s05.html), [ICCCM, section 4](https://tronche.com/gui/x/icccm/sec-4.html), [xdg-shell](https://wayland.app/protocols/xdg-shell), [wlr-layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1), [ext-layer-shell draft](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/merge_requests/28), [GNOME Shell extensions](https://gjs.guide/extensions/), [XGrabKey](https://xorg.freedesktop.org/archive/current/doc/man/man3/XGrabKey.3.xhtml), [GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html), [GNOME 48](https://release.gnome.org/48/developers/), [XDG Autostart](https://specifications.freedesktop.org/autostart/latest/), [Background](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Background.html), [AT-SPI2](https://wiki.freedesktop.org/Accessibility/AT-SPI2/), [GTK accessibility](https://docs.gtk.org/gtk4/section-accessibility.html), [gtk_accessible_announce](https://docs.gtk.org/gtk4/method.Accessible.announce.html), [Settings](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html), [StatusNotifierItem](https://wiki.freedesktop.org/Specifications/StatusNotifierItem/), [gtk-rs](https://gtk-rs.org/), [CXX-Qt](https://github.com/KDAB/cxx-qt), [gtk4-layer-shell](https://github.com/wmww/gtk4-layer-shell)
- Shared toolkits: [Tauri configuration](https://v2.tauri.app/reference/config/), [Tauri webviews](https://v2.tauri.app/reference/webview-versions/), [Slint](https://slint.dev/), [Flutter desktop](https://docs.flutter.dev/platform-integration/desktop), [Avalonia](https://avaloniaui.net/)

Not loaded: the page of desk bands, which returned 404, and the official X.Org copy of ICCCM, read through the mirror above.
