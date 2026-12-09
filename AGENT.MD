# Stillane technical handoff

## Product and scope

Stillane displays current download and upload rates on Windows 11 x64 and targets Ubuntu Desktop 26.04 LTS x64 for its Linux preview. Desktop, Tray, and the floating Widget present the same reading. Low RAM and simple installation take priority. The monitor reads aggregate interface counters locally. It has no saved traffic history, per-process breakdown, packet capture, or active speed tests.

## Source map

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Owns the sampler, one-second timer, latest reading, active mode, and Slint callbacks. |
| `src/windows_network.rs` | Reads physical Wi-Fi and Ethernet counters through Windows IP Helper. |
| `src/linux_network.rs` | Reads active device-backed Linux adapters from sysfs and identifies each by interface index. |
| `src/linux_tray.rs` | Registers the Ubuntu tray with StatusNotifierItem and exposes the latest reading in the menu and tooltip. |
| `src/rates.rs` | Calculates elapsed-time rates, formats decimal byte units, and tests the sampler. |
| `ui/main.slint` | Owns shared theme tokens, Desktop and Widget layouts, reading labels, and the native tray menu. |
| `ui/stillane.png`, `ui/tray.png`, `ui/stillane.ico` | Original logo, compact window and tray icon, and multi-size Windows executable and installer icon. The tray icon is loaded before initialization. |
| `Cargo.toml`, `build.rs`, `.cargo/config.toml` | Pin Slint, compile the UI, and statically link the MSVC runtime for x64 builds. |
| `installer.iss`, `GUIDE.txt` | Package the per-user installer and describe the published behavior. |
| `packaging/` | Builds the Ubuntu amd64 package with its app launcher and icon. |

## How sampling works

`GetIfTable2` returns the interface table. Keep operational physical Ethernet and Wi-Fi entries, skip interfaces marked disconnected, and identify each adapter by its LUID. The reader copies only receive and transmit byte totals into a map. An owned guard frees the Windows table using `FreeMibTable`.

Linux reads 64-bit receive and transmit byte counters for active, device-backed Ethernet-class interfaces. That class includes Wi-Fi. The device check filters out common virtual interfaces such as VPN tunnels and software bridges. If an eligible interface disappears mid-sample, skip the removed entry. Other read errors clear the rate baseline.

`Sampler::update` subtracts counters for adapters found in both samples, sums their valid deltas, and divides by the actual monotonic elapsed time. A new adapter establishes a baseline. A decreasing receive or transmit counter excludes that adapter for the current interval. A zero-length interval or a gap over three seconds produces a fresh baseline. No eligible adapter and failed reads clear the sampler. Distinguish a valid zero rate from unavailable readings. Display units are decimal bytes per second.

Each timer tick records one `Reading`. Only the active mode receives display updates. The Slint `LiveReading` global is per component, so the Rust controller loads the cached reading into the destination before showing it. Switching modes keeps the timer and sampler alive.

## Window and tray lifecycle

- Desktop and Widget are native windows. Closing either requests event-loop shutdown. Widget movement uses native window controls. Windows exposes **Pin on top**. Ubuntu's Wayland session uses a movable Widget without pinning.
- Windows uses Slint's tray. Assign the tray image before creating Widget, then allow the delayed registration before hiding windows.
- Linux uses `ksni` directly so it can check registration before hiding either window. It leaves the current window open if registration fails and restores Desktop if the tray service stops. Ubuntu's AppIndicator menu shows the latest rates, plus **Open Stillane**, **Show widget**, and **Quit**. Hosts that render tooltips can also show the rates on hover.
- The shared Slint theme uses warm neutral surfaces, charcoal text, and one orange accent. Desktop has a continuous reading surface and charcoal mode dock; Widget has stacked rows and one menu button. Native title bars remain. System/Light/Dark preferences synchronize across component instances and persist through `src/preferences.rs`; native palette background resolves System mode. Authored buttons expose native accessibility actions, keyboard activation, pointer feedback, and visible focus.
- Keep generated output and scratch work out of source control. Preserve current working-tree changes and check `git status --short` before editing. Use GitHub release assets for installer binaries.

## Verification and packaging

From the repository root, run `cargo fmt --all --check`, `cargo test --release --locked`, and `cargo build --release --locked`. Use `ISCC.exe installer.iss` to package the release build. Confirm the source commit and installer version before attaching an asset to a release.

On Ubuntu 26.04 x64, run `sh packaging/build-deb.sh`. The script builds the locked release binary and includes the launcher and icon in `dist/stillane_<version>_amd64.deb`. Check the tray menu, rate refresh, and recovery in a GNOME Wayland session. Measure memory after install with the release binary and record the process metric and environment.

For changes to display modes, verify Desktop and Widget round trips, tray registration and restoration, menu actions, pinning, and quit. Verify Narrator labels, status during startup and disconnects, light and dark contrast, display scaling, and monitor changes. For changes to sampling, compare rates with Windows counters during idle, traffic, adapter changes, and VPN use. Check sleep and wake for false spikes.

## Latest verification

- **Ubuntu 26.04 x64.** Rate tests, package installation and removal, and all three modes passed in container-based checks. Headless GNOME Wayland verified keyboard switching, changing AppIndicator menu rates, reopening Desktop, and quitting. An isolated tray-host check verified Desktop recovery after the host stopped. The Linux reader test covers 64-bit counters, virtual and down interface filtering, and malformed counter data.
- **Windows 11 x64.** The release build and rate tests passed. UI automation verified Desktop and Widget switching, pinning, and quitting by closing Desktop.
- **Before public release.** Run the Ubuntu checks with physical Wi-Fi and Ethernet adapters and measure five minutes of idle RAM and CPU per mode. On Windows, verify the visual tray tooltip, multiple monitors, and installation on a clean standard account. Review dependency terms and signing before publishing.

See [preview installer size and idle RAM](README.md#preview-installer-size-and-idle-ram) for the measured peaks and sampling conditions.

## Commit messages

Use Conventional Commits 1.0.0. Start with a lowercase type, an optional scope in parentheses, a colon and space, and a short summary. Use `feat` for features, `fix` for bug fixes, and types such as `docs`, `build`, or `test` when they describe the change. Mark breaking changes with `!` before the colon or a `BREAKING CHANGE: …` footer. Leave a blank line before any body or footer.

Examples include `feat(linux): add Ubuntu desktop support` and `docs: add preview screenshots`. [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
