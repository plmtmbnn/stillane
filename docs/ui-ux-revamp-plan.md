# Stillane UI/UX revamp plan

Date: 2026-12-09. Implementation is underway following the user's instruction to execute the plan. The later visual revision replaces the initial two-card Desktop composition with one continuous instrument surface and a charcoal mode dock. See [revision verification](ui-ux-revision-verification.md) for observed checks and remaining limits. The original planning gate below records the planning phase, not current runtime verification.

## Confirmed decisions

| Decision | Selected direction |
| --- | --- |
| Product scope | Keep live download/upload rates and existing monitoring behavior. |
| Visual language | Adapted softness: off-white surfaces, charcoal contrast, restrained orange, rounded containers, selective shadows. |
| Desktop | Compact instrument panel. |
| Widget controls | Readings and one persistent, keyboard-accessible menu button. |
| Widget shape | Two stacked rows: Download above Upload. |
| Tray | Native menu with both readings and existing commands. |
| Window Close | Quit Stillane. Minimize and explicit Tray selection keep monitoring active. |
| Themes | System, Light, and Dark; System is the default. Save the selected preference. |
| Window chrome | Native title bars on Desktop and Widget. |

Windows 11 and the existing Ubuntu preview remain supported. Theme selection is the one approved addition to the current UI behavior.

## Direction and reference interpretation

Reading this as: a compact network-monitor utility for people checking live traffic during desktop work, using adapted soft surfaces, dial ENERGY 1 / RHYTHM 1 / MOTION 1.

The audience description is inferred from the existing product. The dials and detailed layouts below are proposed from the confirmed decisions.

- ENERGY 1: quiet, readable, suitable for leaving open while working.
- RHYTHM 1: predictable alignment and deliberate symmetry for two equally important rates.
- MOTION 1: control feedback only, with no authored continuous animation or animated rate counters.

Use the references for their warm neutral surfaces, dark type, restrained orange, generous internal spacing, and shallow depth. The reference text, fitness statistics, chatbot, charts, and navigation are visual-reference content, not Stillane requirements.

The repeated identity is a paired network instrument: large aligned numbers, closely attached units, explicit direction labels, and a small status line. The readings form the focal group in both windows.

| Major decision | Reason |
| --- | --- |
| Warm off-white and charcoal | Retain the references' material character while making the readings easy to scan. |
| One orange accent | Identify selection and focus without competing with the numbers. |
| Native system sans serif | Fit the desktop environment, preserve local rendering, and avoid bundled or remote font dependencies. |
| Stable value and unit columns | Prevent normal sample and unit changes from moving surrounding controls. Use tabular figures where supported. |
| Two Desktop reading surfaces | Give download and upload equal weight, with the same order used in Widget. |
| One Widget surface | Keep the smaller window focused on the readings and menu. |
| Selective shallow shadows | Separate the two Desktop readings from the canvas; Widget relies mainly on its native window elevation. |
| Different corner sizes | Distinguish reading surfaces from controls rather than making every element a pill. |
| Explicit labels and existing direction glyphs | Identify traffic direction without relying on color or a new icon library. |
| Native title bars and menus | Preserve platform movement, resizing, keyboard interaction, and familiar window controls. |

No new logo, avatar, illustration, icon pack, or decorative asset is proposed. Reuse the existing app and tray icons.

## Proposed visual tokens

These are implementation candidates, not a rendered or approved final UI. Keep all colors, spacing, typography, and radii in the existing Slint theme layer.

| Token | Light | Dark |
| --- | --- | --- |
| Canvas | `#F3F2EF` | `#1C1E1D` |
| Reading surface | `#FFFDFC` | `#272A28` |
| Primary text | `#252625` | `#F4F4EF` |
| Secondary text | `#5D625E` | `#B9C0BA` |
| Control boundary | `#7B817C` | `#828C84` |
| Accent | `#B6482A` | `#F28C65` |
| Text on accent | `#FFFFFF` | `#1C1E1D` |

Contrast was calculated from solid sRGB token pairs using relative luminance. Across the two specified backgrounds, primary text has a minimum ratio of 13.14:1; secondary text 5.56:1; accent text 4.75:1. Control boundaries have a minimum ratio of 3.56:1. Text on accent measures 5.32:1 in Light and 6.96:1 in Dark. Composed hover, pressed, selected, disabled, and focus states still require verification in the app.

Start with a 4/8-based spacing scale, 20px Desktop padding, 12px Widget padding, approximately 16px reading-surface corners, and 8px control corners. Use approximately 36-40px Desktop values, 18px Widget values, and 14px labels and units. Adjust through measured text layout and display scaling rather than shrinking essential labels to force a fit.

## Mode layouts and behavior

### Desktop

- Keep the native Stillane title bar.
- Header: Network activity, direct Widget and Tray buttons, and a Menu button for theme selection and Quit.
- Body: equal Download and Upload reading surfaces side by side, with explicit labels, large values, and attached units.
- Footer: one restrained status region for monitoring, startup, missing adapters, read failures, and tray availability feedback.
- Start layout evaluation around the current 560px content width and approximately 260-280px content height. Native title bars are additional to content dimensions.
- At narrow widths, wrap header actions and stack the readings in the same Download/Upload order. Retain the existing approximately 350px minimum-width use case, subject to text measurement.
- Keep content comfortably capped when enlarged; grow spacing before making numbers excessively large.

The numeric group is the focal point. A sidebar has no useful destination in this single-purpose app, so no sidebar or dashboard sections are proposed.

### Widget

- Keep the native Stillane widget title bar for movement and window controls.
- Two stacked reading rows, with direction labels on the left and stable, right-aligned values and units.
- One visible Menu button beside the readings. No separate row of mode buttons or pin checkbox.
- Preserve essential status feedback without letting it displace or overlap readings. Final placement and reserved space are part of layout verification.
- Begin evaluation around the current 286px content width. Determine height from actual labels, control targets, and status wrapping rather than promising an untested minimum.
- Use the same color and type hierarchy as Desktop, with smaller values and less padding.

| Widget menu item | Behavior |
| --- | --- |
| Open Stillane | Show Desktop with the latest cached reading. |
| Move to tray | Enter Tray only after successful registration. Omit when unsupported. |
| Pin on top | Checked toggle on supported Windows builds. Omit on the Ubuntu Wayland configuration. |
| Theme | System, Light, and Dark, with exactly one selected choice. |
| Quit | Stop monitoring and exit. |

Use Slint's existing menu facilities through a real Button. Open on click, Enter, or Space; dismiss on Escape; restore focus to the invoking button. Verify these behaviors rather than assuming native menus satisfy every requirement automatically.

### Tray

- Retain the current icon and platform-native menu presentation.
- Menu order: latest Download and Upload readings, separator, Open Stillane, Show widget, Theme submenu, separator, Quit.
- When readings are unavailable, show the actual status instead of stale readings or a fabricated zero.
- Keep the Windows rate tooltip and the Linux tooltip where the host supports it. Reading access must also work through the menu.
- Windows left-click continues to open Desktop. Ubuntu follows its host's existing activation/menu behavior.
- Keep Ubuntu registration failure and host-loss recovery. A failed transition leaves a recoverable visible window.
- Menu readings must be fresh when opened. Do not promise continuously redrawing text inside an already-open native menu until observed on each platform.

Native title bars and tray menus retain platform styling. An in-app theme override governs app-owned content and Slint controls; matching every native shell surface is outside this design.

## Reading and feedback states

| State | Required presentation |
| --- | --- |
| Startup or new sampling baseline | Neutral placeholders and Reading network activity. No zero until a valid sample exists. |
| Valid traffic | Existing formatted values and decimal B/s, KB/s, MB/s, or GB/s units. |
| Valid idle sample | Real zero values, clearly distinct from unavailable readings. |
| No active adapters | Neutral placeholders and No active Wi-Fi or Ethernet. |
| Counter read failure | Neutral placeholders and Network activity unavailable. Automatic sampling continues. |
| Tray registration failure | Keep the current window visible and expose the existing availability message. |
| Linux tray host disappears | Restore Desktop using the current recovery path. |
| Theme preference cannot load | Start in System mode; preserve monitoring startup. |
| Theme preference cannot save | Apply the choice for this session, preserve the prior saved file, and give nonblocking feedback that it was not saved. |

Keep the existing status live region polite. Do not announce every one-second numeric update. Values retain accessible labels including their direction and unit.

## Theme implementation boundaries

- Keep one controller-owned theme choice and apply it to every component instance. Slint globals belong to individual component trees; Desktop globals do not automatically update Widget or Tray.
- Load the saved choice before showing the first window to avoid a theme flash.
- Use Slint 1.19.1's supported palette override facilities. Confirm that returning to System follows live OS changes and resolves the effective dark/light scheme correctly. Do not interpret an unknown/system enum value as necessarily Light.
- Update native menu selection marks after theme changes even when network readings have not changed.
- Save only the theme choice in the standard per-user config directory. Use a small standard-library helper, not a general settings framework or a new dependency.
- Missing or malformed preferences fall back to System. Save on user selection, never on the sampling timer.
- Persist no rates, traffic history, or additional personal data.

## Planned file scope

| File | Planned responsibility |
| --- | --- |
| `ui/main.slint` | Shared tokens; Desktop and Widget composition; Menu controls; theme choices; states, focus, and accessible labels; Windows tray menu readings. |
| `src/main.rs` | Controller-owned theme choice; loading/saving and callbacks; synchronization across component instances; populate the Windows tray's own reading properties. Add focused tests for the new preference logic. |
| `src/linux_tray.rs` | Theme choices and selected marks in the native menu; route actions to the same controller; retain existing reading and recovery behavior. |
| `GUIDE.txt`, `README.md`, `AGENT.MD` | Describe the revised menus and theme preference while preserving Close-to-Quit behavior. Preserve existing working-tree edits. |
| `docs/screenshots/` | Replace screenshots with real captures after implementation and interaction verification. |

Retain the current sampler, platform counter readers, rate formatter, software renderer, sampling interval, icons, installer setup, and dependency set. Reuse the existing mode callbacks and window lifecycle. No monitoring features or general component/settings framework are part of this work.

## Implementation sequence

1. Prove theme selection, System restoration, per-component synchronization, and button-triggered menu keyboard behavior using the existing dependency versions. Add focused preference parsing and persistence tests, including malformed input and save failure.
2. Implement the shared visual tokens and Desktop layout, then adapt the same reading hierarchy to Widget. Preserve native controls and explicit mode callbacks.
3. Add Windows menu readings and theme entries to both native tray implementations. Exercise unchanged readings, mode round trips, registration failures, and host recovery.
4. Run the verification below, capture the actual results, and update documentation and real screenshots. Re-run the full antislop Delivery Gate against the implemented UI.

Implementation begins only after the user requests it. This document does not authorize implementation during the planning-only phase.

## Verification required after implementation

Run the repository's required checks:

```text
cargo fmt --all --check
cargo test --release --locked
cargo build --release --locked
```

Record each interaction with its observed result:

| Check | Required observation |
| --- | --- |
| Desktop Widget and Tray controls | Correct destination appears with the latest reading; sampler continues. |
| Widget Menu | Mouse and keyboard open it; Escape dismisses it; focus returns correctly. |
| Every menu command | Destination, checkmark, or exit actually happens, including every theme choice. |
| Pin on top | Works on supported Windows builds; unsupported control is absent on Ubuntu Wayland. |
| System theme | Live OS changes work; manual choices remain fixed; switching back restores automatic behavior. |
| Theme persistence | Choice survives restart; malformed or unwritable config does not prevent monitoring. |
| Theme synchronization | Desktop, Widget, and menu checkmarks agree after repeated switches, including idle traffic. |
| Tray access and rates | Latest values/status are readable in native menus; Windows tooltip is checked visually. |
| Failure recovery | Failed registration leaves a window visible; Ubuntu host loss restores Desktop. |
| Close, minimize, Quit | Both Close buttons and all Quit commands exit; minimize preserves monitoring. |
| Reading states | Startup, idle zero, traffic, no adapters, counter errors, and post-sleep baseline remain distinct. |
| Layout resilience | Long values and all current unit widths fit; native resizing and multi-monitor moves work at 100%, 150%, and 200% scaling. |
| Accessibility | Logical Tab order, Enter/Space activation, visible focus, menu Escape behavior, and Narrator labels work; status updates do not flood announcements. Check the corresponding Linux accessibility behavior. |
| Contrast and control states | Measure text, boundaries, focus, hover, pressed, selected, and disabled presentation in both themes. App-owned buttons target at least 44 logical pixels; native menus retain their platform geometry. |
| Performance | Compare the release build before/after under matching idle conditions in all modes. Record actual memory and CPU measurements; make no unmeasured performance claim. |

Use controlled fixtures for exceptional or long-value states, identified as test data. Documentation screenshots should show genuine runtime values or explicitly labeled test states.

## Antislop gate status

Planning gate: PASS for recorded direction, scope, source-backed content, and written purposes. UI delivery gate: PENDING. No redesigned UI was built or clicked during this planning-only phase. The following is the gate record for this plan, not a claim that implementation passed.

### Hard Gate

| Rule | Planning evidence and delivery status |
| --- | --- |
| R-02 Copy | PASS: this plan uses no em dash. Recheck new UI copy during implementation. |
| R-03 Responsive layout | PENDING: narrow windows, scaling, long values, and app-owned control targets are specified above; rendered checks remain. Mobile pages are outside this native-desktop scope. |
| R-17 Numbers | PASS: no invented product metrics; proposed dimensions are labeled candidates and contrast ratios were calculated. |
| R-18 Testimonials | PASS: none proposed or created. |
| R-23 Assets and structure | PASS: existing assets reused; mode structure was confirmed in the interview. No new visual asset created. |
| R-24 Navigation | PASS for plan: all destinations map to existing modes or the approved Theme choices. Runtime activation remains pending. |
| R-25 Contrast | PASS for listed solid token pairs; PENDING for composed controls and native rendering. |
| R-26 Functional controls | PASS for plan: each control has an explicit behavior in the mode tables. Runtime click-through remains pending. |
| R-27 States | PASS for plan: startup, valid, idle, missing-adapter, failure, and recovery states are mapped. Rendered checks remain pending. |
| R-28 FAQ | PASS: no FAQ proposed. |
| R-32 Keyboard | PENDING: interaction and screen-reader checks are listed; no redesigned controls exist yet. |
| R-33 Source editing | PASS: no source/CSS patching script used or proposed. Implementation belongs directly in the listed source files. |
| R-34 Themes | PENDING: both palettes are defined; all components and control states must be exercised in the running app. |
| R-35 Run and verify | PENDING under the user's planning-only instruction: no build or redesigned-UI click-through performed. |
| R-36 Claims | PASS: no invented performance, security, compliance, or customer claims. |
| R-37 Direction | PASS: references, nine user decisions, a Design Read, and explicit dials precede implementation. |
| R-38 Content | PASS: rates and status descriptions come from existing source; future fixtures must be labeled. |
| R-39 Semantics | PENDING: native Slint controls, names, focus, states, and platform motion behavior are specified for verification. HTML-specific requirements do not apply. |
| R-40 Performance mechanisms | PASS for plan: no new media or third-party runtime scripts; no fabricated benchmark. Actual rendering and performance checks remain pending. |

### Purpose-Gate

| Rule | Planning evidence |
| --- | --- |
| R-01 Color | PASS: neutral surfaces and one functional orange accent have written purposes. No decorative gradient proposed. |
| R-04 Icons | PASS: existing direction glyphs explain traffic direction; existing app icons retained; no new icon library. |
| R-06 Typography | PASS: system sans serif chosen for native readability and local rendering; stable numerical alignment has a reading purpose. |
| R-07 Background | PASS: no grid, dots, texture, or background illustration proposed. |
| R-08 Arrows | PASS: existing direction glyphs identify download/upload; no decorative CTA arrows. |
| R-09 Badges | PASS: no promotional or decorative badges proposed. |
| R-10 Glass | PASS: no blur or glass surfaces proposed. |
| R-12 Shadows | PASS: shallow depth is limited to Desktop reading hierarchy; Widget uses native window elevation. |
| R-13 Glow | PASS: no glow proposed. |
| R-14 Cards | PASS: equal reading surfaces deliberately express equal-weight paired data; unrelated features are not turned into cards. |
| R-19 Motion | PASS: MOTION 1 matches control feedback and direct sample updates; no continuous authored motion. |
| R-22 Illustration | PASS: no illustration proposed. |

### Liveliness

- PASS: ENERGY 1 / RHYTHM 1 / MOTION 1 is explicit and tied to a monitoring utility.
- PASS for plan: consistent paired readings support RHYTHM 1; visual confirmation remains pending.
- PASS for plan: the reading group is the focal point in each window; native Tray prioritizes rates and commands.
- PASS for plan: spacing separates labels, values, actions, and status rather than filling a dashboard template.
- PASS for plan: orange marks selection/focus and remains subordinate to the readings.
- PASS for plan: paired rate instruments repeat across the two windows and native menu content.
- PASS: the Design Read is recorded before implementation.

### Craftsmanship and Quality Locks

- C-1 PASS for plan: each major visual decision has a written purpose.
- C-2 PENDING: every planned control has a behavior, but runtime operation is unverified.
- C-3 PASS for plan: content follows the two-rate monitoring task, with no filler sections.
- C-4 PENDING: state, theme, scaling, keyboard, and platform resilience need execution.
- C-5 PASS: no invented proof, testimonials, or product metrics.
- R-05 PASS for plan: compact instrument layout follows actual content; no dashboard mosaic or landing-page template.
- R-11 PASS for plan: surfaces and controls use different, consistent corner sizes.
- R-15 PASS for plan: actions name actual destinations or operations.
- R-16 PASS: no marketing buzzwords in proposed copy.
- R-20 PASS for plan: material choices and paired traffic readouts give the utility a defined character; visual review remains pending.
- R-21 PASS for plan: approved System/Light/Dark controls; runtime behavior remains pending.
- R-29 PASS for plan: neutral palette with one orange accent family.
- R-30 PASS for plan: borrow the references' materials, not their dashboard composition or product identity.
- R-31 PASS: palette, layout, typography, spacing, surfaces, and icons each have a recorded reason.

## Investigation record and remaining limits

- CodeGraph 1.6.2 was already installed. Initialized this repository and explored its mode controller, tray integration, and formatter. The index covers six Rust files. Slint files are not indexed here, so `ui/main.slint` was read directly after the CodeGraph lookup.
- Reviewed existing Desktop and Widget screenshots, current Slint layouts, project handoff, dependencies, and the two user references.
- The broad UI/UX Pro Max design-system search returned an unsuitable marketing layout and palette; they were discarded. A narrower style search matched Soft UI Evolution, specifically restrained depth and improved contrast. Its sample pastel palette and web frameworks were not adopted. The catalog has no Slint-specific stack entry.
- Checked the installed Slint 1.19.1 palette definitions. Runtime proof of System restoration and cross-component propagation remains necessary.
- Existing modified files at inspection were `AGENT.MD`, `Cargo.lock`, `Cargo.toml`, `README.md`, and `installer.iss`. Their changes were not edited by this planning work.
- Planning added this document and `.codegraph/` metadata. No application code, dependency, installer, or branding asset changed. No application build, runtime interaction test, new screenshot capture, or performance measurement was performed.

Supporting API references: [SystemTrayIcon](https://docs.slint.dev/latest/docs/slint/reference/window/systemtrayicon/), [ContextMenuArea and Menu](https://docs.slint.dev/latest/docs/slint/reference/window/contextmenuarea/), [Slint globals](https://docs.slint.dev/latest/docs/slint/reference/language/globals/), and [widget styles](https://docs.slint.dev/latest/docs/slint/reference/std-widgets/style/). These describe menu facilities and per-component globals; verify implementation against the pinned local dependency.
