# Stillane

<img src="ui/stillane.png" alt="Stillane logo" width="128">

Stillane is a lightweight network monitor for Windows 11 x64 and Ubuntu Desktop 26.04 LTS x64 (preview target). Open it to see live download and upload rates for your active Wi-Fi and Ethernet adapters. It reads local counters about once a second, including traffic on your local network, without running a speed test or saving traffic history.

[GitHub releases](https://github.com/plmtmbnn/stillane/releases) · [User guide](GUIDE.txt) · [Technical handoff](AGENT.MD)

## Display modes

| Mode | How it works |
| --- | --- |
| Desktop | See both rates in the full window. Select **Widget** or **Tray** to switch views. |
| Widget | Keep both rates in a compact window. Drag the title bar to move it or select **Desktop** to expand it. Windows also offers **Pin on top**. |
| Tray | On Windows, hover over the tray icon for rates. On Ubuntu, open its top-bar menu for the latest sample. The menu offers **Open Stillane**, **Show widget**, and **Quit**. |

All three modes use the same sampler. Minimize a window to keep monitoring while the PC is awake. Close either window or choose **Quit** from the tray menu to exit.

## Screenshots

### Desktop

![Stillane Desktop with download and upload cards and controls to switch modes](docs/screenshots/desktop.png)

### Widget

![Stillane Widget with both rates in a compact window](docs/screenshots/widget.png)

### Tray on Ubuntu

![Stillane in the Ubuntu top bar with the tray menu showing current rates, Open Stillane, Show widget, and Quit](docs/screenshots/tray-ubuntu.png)

## Build and test on Windows

Install Rust 1.95 or newer with the Windows MSVC toolchain and Visual Studio C++ Build Tools with a Windows SDK. From the project directory, run the following commands.

```powershell
cargo test --release --locked
cargo run --release --locked
```

Stillane uses Slint's software renderer. Windows reads adapter counters through IP Helper. Ubuntu reads the kernel's interface counters from sysfs. Both use the same rate calculation and UI.

## Build and package on Ubuntu

Use Ubuntu Desktop 26.04 LTS x64 and Rust 1.95 or newer. Install the compiler tools and font dependencies, then build and test from the project directory.

```sh
sudo apt install build-essential pkg-config libfontconfig1-dev
cargo test --release --locked
sh packaging/build-deb.sh
```

The package appears in `dist/stillane_0.1.0_amd64.deb`. Open it in App Center or install it from the project directory with `sudo apt install ./dist/stillane_0.1.0_amd64.deb`. Launch **Stillane** from the app grid. Use App Center or `sudo apt remove stillane` to uninstall.

Ubuntu uses its GNOME AppIndicator host for Tray mode. When the host is unavailable, Stillane keeps a window open and displays a status message.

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

For Ubuntu, install and remove the `.deb` on a clean 26.04 LTS desktop. Test all three modes in the default GNOME Wayland session, including fresh rates on each tray menu open and recovery when the tray host goes away. Compare rates with `ip -s link` for the same physical adapters. Record installer size and five minutes of idle process memory and CPU per mode.

## Preview installer size and idle RAM

| Preview build | Installer size | Desktop peak | Widget peak | Tray peak |
| --- | ---: | ---: | ---: | ---: |
| Windows 11 x64 | 6.80 MB | 6.44 MB | 6.26 MB | 5.57 MB |
| Ubuntu Desktop 26.04 LTS x64 | 8.88 MB | 16.0 MiB | 16.1 MiB | 17.0 MiB |

- **Windows.** Private working set on Windows 11 Home build 26300, sampled once a second for eight samples per mode.
- **Ubuntu.** Private clean plus private dirty memory in a headless GNOME Wayland session, sampled every half second for eight idle samples per mode. The local `.deb` is 8,878,326 bytes.

The Ubuntu package passed installation and removal checks. All three modes ran in headless GNOME Wayland, including a tray menu that displayed fresh rates and reopened Desktop. Physical Wi-Fi and Ethernet checks and the five-minute RAM benchmark remain before public release. Windows release checks still include the visual tray tooltip, multiple monitors, a clean-account install, and the longer benchmark.
