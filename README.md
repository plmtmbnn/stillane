# Stillane

Stillane is a lightweight network monitor for Windows 11 x64. Open it to see live download and upload rates for your active Wi-Fi and Ethernet adapters. It reads local counters about once a second, including traffic on your local network, without running a speed test or saving traffic history.

[GitHub releases](https://github.com/plmtmbnn/stillane/releases) · [User guide](GUIDE.txt) · [Technical handoff](AGENT.MD)

## Display modes

| Mode | How it works |
| --- | --- |
| Desktop | See both rates in the full window. Select **Widget** or **Tray** to switch views. |
| Widget | Keep both rates in a compact window. Drag the title bar to move it, select **Pin on top** to keep it visible over other windows, or select **Desktop** to expand it. |
| Tray | Hover over the Stillane icon to read the rates. Click it to return to Desktop. The right-click menu offers **Open Stillane**, **Show widget**, and **Quit**. Look under the hidden icons arrow if needed. |

All three modes use the same sampler. Minimize a window to keep monitoring while the PC is awake. Close either window or choose **Quit** from the tray menu to exit.

## Build and test

Install Rust 1.95 or newer with the Windows MSVC toolchain and Visual Studio C++ Build Tools with a Windows SDK. From the project directory, run the following commands.

```powershell
cargo test --release --locked
cargo run --release --locked
```

Stillane uses Slint's software renderer and Windows interface counters. The Windows API supplies adapter classification, byte counts, and read errors in one call. The rate calculation is independent of Windows.

## Package for Windows

Install Inno Setup 7. From the project directory, build the release and run the Inno compiler.

```powershell
cargo build --release --locked
ISCC.exe installer.iss
```

The installer appears in `dist\Stillane-Setup-x64.exe`. Add the Inno Setup folder to PATH or run its compiler by full path. For public distribution, confirm the dependency license and attribution terms, include the required notices, and sign the executable and installer. [Slint terms](https://slint.dev/terms-and-conditions) and [Inno Setup licensing](https://jrsoftware.org/inno-setup/purchase).

## Check a release

Compare both rates against Windows counters on the same adapters over the same interval. Check ordinary transfers, idle, Wi-Fi or Ethernet changes, VPN use, and sleep and wake. Check the window at 100%, 150%, and 200% scaling and with Windows Narrator.

On a clean Windows 11 standard account, run the installer, launch Stillane from Start, then uninstall it. Record download size. After a one-minute warmup, measure private working set and CPU for five minutes per scenario, with the window visible at idle, minimized at idle, and visible during traffic. Record median, 95th percentile, peak, Windows version, and build. The proposed targets are under 30 MB private working set at the 95th percentile and under 20 MB installer download.

## Preview measurements

The local three-mode preview produced a **6.80 MB** installer. On Windows 11 Home build 26300, eight samples per mode, one second apart, recorded peak private working sets of **6.44 MB in Desktop**, **5.57 MB in Tray**, and **6.26 MB in Widget**. These short checks are separate from the five-minute release benchmark.

Rate tests passed. The preview showed live rates in Desktop and Widget, returned to Desktop from Widget and Tray, and quit on Desktop close. The visual tray-tooltip check, multi-monitor behavior, clean-account install, and longer benchmark remain open. The GitHub release page may list an earlier build.
