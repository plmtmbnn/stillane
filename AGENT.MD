# Stillane technical handoff

## Product and scope

Stillane displays current download and upload rates on Windows 11 x64 while the PC is awake. Desktop, Tray, and the floating Widget present the same reading. The Widget is a Slint window, separate from the Windows Widgets Board. Low RAM and simple installation take priority. The monitor reads aggregate interface counters locally. It has no saved traffic history, per-process breakdown, packet capture, or active speed tests.

## Source map

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Owns the sampler, one-second timer, latest reading, active mode, and Slint callbacks. |
| `src/windows_network.rs` | Reads physical Wi-Fi and Ethernet counters through Windows IP Helper. |
| `src/rates.rs` | Calculates elapsed-time rates, formats decimal byte units, and tests the sampler. |
| `ui/main.slint` | Owns shared theme tokens, Desktop and Widget layouts, reading labels, and the native tray menu. |
| `ui/tray.png` | Icon embedded in the executable and loaded before the tray initializes. |
| `Cargo.toml`, `build.rs`, `.cargo/config.toml` | Pin Slint, compile the UI, and statically link the MSVC runtime for x64 builds. |
| `installer.iss`, `GUIDE.txt` | Package the per-user installer and describe the published behavior. |

## How sampling works

`GetIfTable2` returns the interface table. Keep operational physical Ethernet and Wi-Fi entries, skip interfaces marked disconnected, and identify each adapter by its LUID. The reader copies only receive and transmit byte totals into a map. An owned guard frees the Windows table using `FreeMibTable`.

`Sampler::update` subtracts counters for adapters found in both samples, sums their valid deltas, and divides by the actual monotonic elapsed time. A new adapter establishes a baseline. A decreasing receive or transmit counter excludes that adapter for the current interval. A zero-length interval or a gap over three seconds produces a fresh baseline. No eligible adapter and failed reads clear the sampler. Distinguish a valid zero rate from unavailable readings. Display units are decimal bytes per second.

Each timer tick records one `Reading`. Only the active mode receives display updates. The Slint `LiveReading` global is per component, so the Rust controller loads the cached reading into the destination before showing it. Switching modes keeps the timer and sampler alive.

## Window and tray lifecycle

- Desktop and Widget are native windows. Closing either requests event-loop shutdown. Widget movement uses native window controls. **Pin on top** changes the Widget's z-order.
- Tray mode updates the native tooltip. Clicking the icon restores Desktop. Its menu can restore Desktop, show Widget, or quit.
- The tray image must be assigned before creating Widget. Initializing another window can initialize the tray early. Show the tray before hiding the windows, and leave time for Slint's delayed registration. The application runs its event loop until an explicit quit so the hidden-window transition keeps sampling.
- Keep generated output and scratch work out of source control. Preserve current working-tree changes and check `git status --short` before editing. Use GitHub release assets for installer binaries.

## Verification and packaging

From the repository root, run `cargo fmt --all --check`, `cargo test --release --locked`, and `cargo build --release --locked`. Use `ISCC.exe installer.iss` to package the release build. Confirm the source commit and installer version before attaching an asset to a release.

For changes to display modes, verify Desktop and Widget round trips, tray registration and restoration, menu actions, pinning, and quit. Verify Narrator labels, status during startup and disconnects, light and dark contrast, display scaling, and monitor changes. For changes to sampling, compare rates with Windows counters during idle, traffic, adapter changes, and VPN use. Check sleep and wake for false spikes.

The latest preview passed the rate tests, Desktop–Widget switching, tray registration and Desktop restoration, and Desktop close. Eight samples per mode peaked at 6.44 MB for Desktop, 5.57 MB for Tray, and 6.26 MB for Widget. The installer measured 6.80 MB. Full release checks still include a visual tray-tooltip check, multi-monitor behavior, installation on a clean standard account, dependency terms and signing, and the five-minute memory benchmark.
