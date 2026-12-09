# Stillane

<img src="ui/stillane.png" alt="Stillane logo: a white gecko on purple" width="128" height="128">

Stillane shows live download and upload rates for active Wi-Fi and Ethernet adapters. It runs on Windows 11 x64, with an Ubuntu Desktop 26.04 LTS x64 preview target. Readings update about once a second from local interface counters, including traffic on your local network. Stillane does not run speed tests or save traffic history.

[GitHub releases](https://github.com/plmtmbnn/stillane/releases) · [User guide](GUIDE.txt) · [Technical handoff](AGENT.MD)

## Display modes

| Mode | How it works |
| --- | --- |
| Desktop | Read both rates in one panel. Use Widget or Tray in the bottom bar to switch modes. |
| Widget | Keep both rates in two stacked rows. Drag the title bar to move it. Menu offers Open Stillane, Move to tray, Theme, and Quit. Windows also offers Pin on top. |
| Tray | Read the latest rates in the native menu, alongside Open Stillane, Show widget, Theme, and Quit. Windows also shows rates when you hover over the icon. On Ubuntu, open the top-bar menu. |

All three modes use the same sampler. Minimize a window to keep monitoring while the PC is awake. Close either window or choose Quit from a menu to exit.

Use Menu > Theme in either window, or Theme in the tray menu, to choose System, Light, or Dark. System follows your desktop theme by default. Stillane saves your choice locally. If saving fails, it keeps the selection for the current session and shows a message. Native title bars and tray menus keep their platform styling.

## Screenshots

These Windows screenshots show the current UI and logo. Rates reflect traffic at capture time.

### Desktop in Light mode

![Stillane in Light mode, with download and upload readings above the mode controls](docs/screenshots/desktop-light.jpg)

### Desktop in Dark mode

![Stillane in Dark mode, with the same rate panel and mode controls](docs/screenshots/desktop-dark.jpg)

### Widget

![Stillane Widget with download and upload readings, a Menu button, and monitoring status](docs/screenshots/widget.jpg)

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

The package appears in `dist/stillane_0.2.0_amd64.deb`. Open it in App Center or install it from the project directory with `sudo apt install ./dist/stillane_0.2.0_amd64.deb`. Launch **Stillane** from the app grid. Use App Center or `sudo apt remove stillane` to uninstall.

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

These measurements come from earlier preview builds, before the current UI and logo changes. They are not benchmarks of the current build.

| Preview build | Installer size | Desktop peak | Widget peak | Tray peak |
| --- | ---: | ---: | ---: | ---: |
| Windows 11 x64 | 6.80 MB | 6.44 MB | 6.26 MB | 5.57 MB |
| Ubuntu Desktop 26.04 LTS x64 | 8.88 MB | 16.0 MiB | 16.1 MiB | 17.0 MiB |

- **Windows.** Private working set on Windows 11 Home build 26300, sampled once a second for eight samples per mode.
- **Ubuntu.** Private clean plus private dirty memory in a headless GNOME Wayland session, sampled every half second for eight idle samples per mode. The measured preview `.deb` was 8,878,326 bytes.

The earlier Ubuntu package passed installation and removal checks. All three modes ran in headless GNOME Wayland, including a tray menu that displayed fresh rates and reopened Desktop. Physical Wi-Fi and Ethernet checks and the five-minute RAM benchmark remain before public release. Windows release checks still include the visual tray tooltip, multiple monitors, a clean-account install, and the longer benchmark. Repeat the runtime and performance checks for the current UI before publishing a release.
