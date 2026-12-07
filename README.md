# Stillane

Stillane shows live download and upload rates for active Wi-Fi and Ethernet on Windows 11. Open it to start monitoring. Minimize it to keep monitoring while the computer is awake. Close the window to quit.

[User guide](GUIDE.txt)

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

## First build results

Version 0.1.0 produced a 6,230,169-byte installer. On Windows 11 Home build 26300, the installed app's private working set measured 4.76 MB at the 95th percentile while visible and 4.62 MB while minimized. Each check used 20 samples, one second apart.

The same machine verified per-user installation, Start menu shortcut launch, live rates in Windows UI Automation, minimize and restore, keyboard close, and uninstall. The five-minute runs, a clean standard account, Narrator, VPN transitions, sleep and wake, and display scaling remain release checks.
