# Stillane visual revision verification

The user rejected the conventional two-card appearance. The revised Desktop uses one continuous, softly elevated reading surface, large numerical typography, a subtle separator, and a charcoal mode dock. Widget carries the same typography and a single charcoal menu button. Native title bars and native menus remain.

Design Read: a compact network instrument for desktop monitoring, adapted softness, ENERGY 1 / RHYTHM 1 / MOTION 1.

## Reasons for the revision

- One reading surface groups the two measurements as a single network instrument rather than unrelated dashboard cards.
- Large values and attached unit labels make the live measurements the focal group.
- The charcoal dock separates changing display mode from reading network activity.
- Authored controls remove the stock outlined-button appearance while exposing button roles, accessible actions, keyboard activation, pointer feedback, and immediate focus outlines.
- Rounded outer surfaces and smaller control corners express separate hierarchy levels.
- Orange is reserved for focus and limited reading/status emphasis. Backgrounds have no gradients, blur, patterns, or continuous animation.
- Existing icons and system fonts retain native integration without new visual assets or dependencies.

## Completed checks

- Windows: `cargo fmt --all --check`, `cargo test --release --locked` (4 tests), and `cargo build --release --locked` passed after the visual revision.
- Linux: release tests (5 tests) and release build passed in a Rust 1.95 Bookworm container. This checks Linux compilation and unit behavior, not Ubuntu desktop interaction.
- Preference tests cover parsing, invalid-input fallback, replacing a saved selection, invalid-choice rejection, failed writes, and preservation of the previous valid file.
- Windows Light and Dark Desktop and Widget were run and inspected. Real values and accessible direction/unit labels were present.
- Desktop Widget control: pointer activation displayed Widget with fresh readings.
- Desktop keyboard focus: Tab focused Widget with a visible orange outline. Enter displayed the Dark Widget. The automation call reported an unusable original window during the transition; refreshing window inventory confirmed the destination window, and its rendering was inspected.
- Widget Menu: pointer activation displayed Open Stillane, Move to tray, Pin on top, Theme, and Quit in a native popup.
- Widget native Close: the preview process exited and its windows disappeared.
- Whitespace validation passed for changed source and documentation.

The previews use a separate temporary APPDATA directory. The user's installed application and saved theme were not replaced. The installed application may still display its earlier design.

## Real previews

![Light Desktop](screenshots/desktop-review.jpg)

![Dark Desktop](screenshots/desktop-dark-review.jpg)

![Light Widget](screenshots/widget-review.jpg)

## Delivery Gate record

The complete rule inventory remains in the plan. This revision updates its evidence as follows. No full UI delivery PASS is claimed.

| Gate | Status and evidence |
| --- | --- |
| R-02, R-17, R-18, R-23, R-28, R-36, R-38 | PASS: no fabricated content, metrics, testimonials, new branding assets, or FAQ; screenshots show real runtime readings. |
| R-24, R-26 | PASS by source inspection: controls invoke existing mode/quit callbacks, pin state, or the shared theme callback. Desktop-to-Widget and Close were observed. Complete native-menu activation remains pending. |
| R-03, R-25 | PENDING: default-sized Light/Dark windows were inspected; solid palette contrast was calculated in the plan. Narrow windows, long values, all control states, and 150%/200% scaling still need execution. |
| R-27 | PASS by source inspection: existing unavailable/startup/idle/error status paths remain, and failed theme saves have explicit feedback. Exceptional-state rendering remains pending. |
| R-32, R-39 | PARTIAL: authored buttons expose button semantics, accessible action callbacks, pointer cursors, hover/pressed states, and keyboard handlers. Tab focus and Enter activation were observed. Full menu traversal, dismissal/focus return, and screen-reader operation remain pending. |
| R-33 | PASS: source edited directly; no script rewrites UI or CSS. |
| R-34 | PARTIAL: both themes rendered correctly in both windows. Live System-theme changes and menu-driven theme persistence need interaction verification. |
| R-35 | PARTIAL: builds, unit tests, and the recorded interactions ran. Complete per-control click-through has not passed. Native popup automation did not reliably verify menu-item activation. |
| R-37 | PASS: source references, prior user decisions, the user's rejection, and the revised Design Read establish direction. |
| R-40 | PASS by source inspection: no third-party scripts or new media-loading mechanisms; no benchmark claim. Runtime memory and CPU comparisons remain pending. |
| R-01, R-04, R-06, R-07, R-08, R-09, R-10, R-12, R-13, R-14, R-19, R-22 | PASS: purpose is documented above; no generic decoration, glow, blur, illustrations, or authored animation. The single raised surface expresses grouping. |
| Liveliness | PASS for the inspected default windows: explicit calm dials, one focal reading group, structural spacing, orange emphasis, and a repeated instrument motif. |
| C-1, C-3, C-5, R-05, R-11, R-15, R-16, R-20, R-21, R-29, R-30, R-31 | PASS for design/source review: deliberate product-specific composition, controlled palette/corners, specific action labels, documented purposes, and actual theme controls. |
| C-2, C-4 | PENDING for final delivery: all native commands, exceptional states, accessibility, platform recovery, and scaling require the remaining interaction checks. |

Also unperformed: Ubuntu GNOME Wayland interaction and tray-host-loss recovery, Windows tray tooltip/menu visual verification, multi-monitor movement, the five-minute per-mode performance comparison, Windows installer execution, and refreshed Ubuntu tray screenshots.

Installer update, 2026-12-09: Windows and Linux version 0.2.0 packages were generated with the current UI and replacement logo. Windows passed four release tests and Linux passed five. The Linux package passed installation, launcher validation, binary/logo comparison, dependency resolution, and removal in a disposable Ubuntu 26.04 container. The Windows installer compiled with Inno Setup 6.4.1 and remains unsigned. Its extraction check was unavailable because the installed innoextract version could not parse the setup headers. See `dist/SHA256SUMS.txt` and `dist/build-info.txt` for artifact hashes and provenance.
