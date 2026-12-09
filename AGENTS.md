# Stillane project context

Context recorded on 2026-12-09. Check the working tree and source before relying on this record.

## Working rules

- Preserve existing edits. Run `git status --short` before changing files; never reset unrelated work.
- Follow the user's current request and applicable global instructions. Keep changes small and use existing project patterns.
- Use Caveman for concise chat replies. Write complete, clear sentences in persisted documentation and code comments.
- Use antislop-copywriting for user-facing prose. State supported facts, keep technical details, and remove filler. Do not invent claims, benchmarks, or verification results.
- The UI revamp used antislop in During mode. Resolve the mode under the skill's rules in a new session rather than treating this historical choice as a saved global preference.
- Keep generated binaries and build caches out of source control. Keep documentation screenshots when they show the current app.
- Use Conventional Commits when the user requests a commit. Package installation tests ran only in disposable Linux containers; the user's installed app was not replaced.

## Product boundaries

Stillane shows live aggregate download and upload rates for active physical Wi-Fi and Ethernet adapters. Windows 11 x64 is supported; Ubuntu Desktop 26.04 LTS x64 remains a preview target. Low memory use and simple installation matter.

The app reads local interface counters about once a second. It has no saved traffic history, per-process breakdown, packet capture, or active speed test. Keep these boundaries unless the user requests a feature change.

Desktop, Widget, and Tray share one sampler and the latest cached reading. Switching modes must not restart sampling. Closing either window quits the app. Minimizing a window or explicitly selecting Tray keeps monitoring active.

## Stack and source map

The current package version is `0.2.0`. The project uses Rust 2024, requires Rust 1.95, and pins Slint and slint-build to `1.19.1`. Slint uses the winit backend, software renderer, system fonts, accessibility, and system-tray support. Windows uses `windows-sys`; Linux uses `ksni` for tray integration.

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | `Presentation`, active mode, cached reading, timer, Slint callbacks, and theme synchronization. |
| `src/rates.rs` | Counter deltas, elapsed-time rate calculation, decimal unit formatting, and sampler tests. |
| `src/windows_network.rs` | Windows IP Helper interface counters. |
| `src/linux_network.rs` | Linux sysfs counters and adapter filtering. |
| `src/linux_tray.rs` | Native Linux menu, readings, theme callbacks, registration, and host recovery. |
| `src/preferences.rs` | Theme parsing, config paths, loading, saving, and persistence tests. |
| `ui/main.slint` | Theme tokens, layouts, authored buttons, reading labels, window menus, and Windows tray menu. |
| `build.rs` | Slint compilation and Windows executable icon resources. |
| `.cargo/config.toml` | Static MSVC runtime configuration. |
| `installer.iss` | Per-user Windows installer. |
| `packaging/build-deb.sh` | Ubuntu package, launcher, and icon installation. |

### CodeGraph

This repository has a `.codegraph/` index. Use `codegraph_explore` with `projectPath` set to the repository root before locating or understanding indexed code. The shell alternative is `codegraph explore "<question or symbols>"`.

The initial index covered six Rust files. Later work added `src/preferences.rs`; refresh the index when needed. Slint layouts were not indexed, so inspect `ui/main.slint` directly after the CodeGraph lookup. Do not repeatedly reread source already returned verbatim by CodeGraph.

## Sampling and lifecycle constraints

- Preserve adapter identity across samples and divide valid byte deltas by actual monotonic elapsed time.
- New adapters establish a baseline. Counter resets, zero elapsed time, and gaps over three seconds must not create rate spikes.
- A valid idle reading is zero. Unavailable readings use placeholders and an explanatory status, not fabricated zero values.
- Slint globals belong to component instances. Update the destination's reading before showing it; synchronize preferences across Desktop, Widget, and Tray explicitly.
- Windows must receive the tray image before Widget initialization. Preserve the delayed registration handling before hiding windows.
- Linux must keep a window visible if tray registration fails and restore Desktop when its tray host disappears.
- Pin on top is available on supported Windows builds. Omit the control for the current Ubuntu Wayland configuration.
- Preserve accessible direction/unit labels and polite status announcements. Do not announce every numerical sample.

## Current design direction

The user requested a redesign of all three modes using soft, rounded dashboard references. They kept the existing monitoring scope and selected native title bars, native tray menus, Close-to-Quit behavior, and System/Light/Dark choices.

The user rejected the first revision because its separate cards and stock controls still looked like an average desktop app. Do not revert to that composition without a new request.

- Desktop uses one continuous, softly elevated reading surface. Download and Upload share large numerical typography, attached unit labels, and a subtle separator. A charcoal dock contains the mode controls and Menu.
- Widget uses two stacked reading rows and one persistent Menu button. Keep native movement and window controls.
- Tray uses platform-native presentation, current rates or status, Open Stillane, Show widget, Theme, and Quit.
- Use warm neutral surfaces, charcoal text, and restrained orange emphasis. Native shell surfaces retain their platform styling.
- Keep system fonts and the existing dependency set. Authored buttons provide button semantics, accessible actions, keyboard activation, pointer feedback, and visible focus.
- The design dials are ENERGY 1 / RHYTHM 1 / MOTION 1. Avoid decorative graphs, extra navigation, continuous motion, glow, or blur.

## Theme preferences

`src/preferences.rs` stores one plain-text choice: `system`, `light`, or `dark`. UI values are `0`, `1`, and `2` respectively.

- Windows path: `%APPDATA%\Stillane\theme`.
- Linux path: `$XDG_CONFIG_HOME/stillane/theme` when the config directory is absolute; otherwise `$HOME/.config/stillane/theme`.
- Missing, unreadable, or malformed preferences fall back to System.
- Save on user selection. A failed save keeps the selection for the session and displays feedback. Preserve the previous valid file.
- `Presentation::select_theme` updates every preference instance and native palette, then refreshes Linux menu selection marks.
- `sync_system_theme` resolves the native palette background because Slint's Unknown scheme means automatic selection. Returning to System and following live OS changes still need full interaction verification.

## Logo and screenshots

The owner supplied `stillane-logo.png`, a white gecko on purple. The repository copy is `ui/stillane.png` at 512 by 512 pixels. Keep the artwork unchanged unless the user asks for edits.

- `ui/tray.png` is the 32 by 32 window/tray version.
- `ui/stillane.ico` contains 16, 24, 32, 48, 64, 128, and 256 pixel sizes for Windows executable and installer resources.
- Regenerate both derivatives when replacing the main logo. Linux packaging reads `ui/stillane.png` directly.
- README screenshots with the current logo are `docs/screenshots/desktop-light.jpg`, `desktop-dark.jpg`, and `widget.jpg`.
- Older `*-review.jpg` and PNG captures remain historical. The README no longer uses the outdated Ubuntu tray image.
- Capture real app readings for documentation. Do not generate or paint replacement screenshots.

## Verification record

Keep completed checks separate from pending checks. The detailed current UI record is [revision verification](docs/ui-ux-revision-verification.md).

Completed during the UI revision:

- Windows formatting check, release tests, and release build passed. Windows ran four unit tests.
- Linux release tests and release build passed in a Rust 1.95 Bookworm container. Linux ran five unit tests. This was not an Ubuntu desktop interaction test.
- Preference tests covered parsing, replacement, invalid choices, failed writes, and preservation of the previous valid file.
- Windows Light and Dark Desktop and Widget rendered with real readings and accessible labels.
- Pointer activation switched Desktop to Widget. Tab showed visible focus on Widget; Enter switched modes. Refresh window inventory after a transition if the automation handle becomes invalid.
- Widget Menu opened a native popup. Closing Widget exited the preview.

After the logo replacement, the Windows release build passed and all seven ICO sizes and the tray PNG decoded correctly. The main PNG matched the owner's supplied file byte for byte. Fresh README screenshots show the updated logo. README image/document paths, image decoding, copy punctuation, and historical benchmark labels passed checks.

Installer generation on 2026-12-09 produced `dist/Stillane-Setup-0.2.0-x64.exe` and `dist/stillane_0.2.0_amd64.deb` from the current working tree. The Windows alias `dist/Stillane-Setup-x64.exe` matches the versioned file. `dist/SHA256SUMS.txt` and `dist/build-info.txt` record hashes and provenance. Build output remains ignored by Git.

Windows formatting, four release tests, and the release build passed before packaging with the available Inno Setup 6.4.1 compiler. The installer is unsigned; Windows installation was not tested. The available innoextract tool could not parse the compiler's setup headers, so extracted Windows payload verification remains unperformed.

Linux passed five release tests and built in Rust 1.95 Bookworm. The `.deb` installed and uninstalled in a disposable Ubuntu 26.04 container. Its launcher passed `desktop-file-validate`, its installed binary and logo matched the build inputs, and linked libraries resolved. This does not verify graphical desktop behavior.

Still pending:

- Complete native-menu command activation, keyboard traversal, Escape dismissal, and focus return.
- Menu-driven theme persistence, cross-mode selection marks, and live System-theme changes.
- Windows tray tooltip/menu inspection, pinning in the revised UI, and multiple-monitor movement.
- Narrow windows, long values, exceptional-state rendering, and 150%/200% display scaling.
- Full screen-reader checks and all composed control-state contrast checks.
- Ubuntu GNOME Wayland interaction, physical adapter checks, and tray-host-loss recovery for this revision.
- Five-minute memory/CPU comparisons per mode and clean-account Windows installation.

The README measurements and older verification claims in `AGENT.MD` describe earlier preview builds. Do not present them as benchmarks or full acceptance of the current UI. No full UI Delivery Gate PASS has been claimed.

## Commands and release boundaries

Run from the repository root after code changes:

```text
cargo fmt --all --check
cargo test --release --locked
cargo build --release --locked
```

Windows packaging uses `ISCC.exe installer.iss`. Ubuntu packaging uses `sh packaging/build-deb.sh`. Packaging and installation are separate from building the executable.

The local Windows release executable is `target/release/stillane.exe`. The installed copy under the user's local Programs directory was not replaced. Verify the executable path when reviewing the UI; the installed app can still show the older design. Screenshot sessions used isolated temporary APPDATA directories to preserve the user's saved theme.

## Context files

- [README.md](README.md): user-facing behavior, build instructions, current logo/screenshots, and historical measurements.
- [GUIDE.txt](GUIDE.txt): short usage and installation guide.
- [Release title and notes](docs/releases/ui-refresh.md): copy for the UI refresh and the existing-tag constraint. Do not move the earlier `v0.2.0` tag to this work.
- [AGENT.MD](AGENT.MD): existing detailed technical handoff. Preserve it; this new plural `AGENTS.md` does not rename or replace it.
- [UI/UX plan](docs/ui-ux-revamp-plan.md): interview decisions and planned scope. Its initial two-card composition was superseded by the later visual revision.
- [Revision verification](docs/ui-ux-revision-verification.md): observed interactions, design reasons, and pending delivery checks. Its review screenshots predate the logo replacement; use README screenshots for the current logo.

Update this context when behavior, assets, or verified status changes. Record what actually ran and what remains untested.
