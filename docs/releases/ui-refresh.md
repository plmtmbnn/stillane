# Stillane: refreshed desktop, themes, and logo

Stillane's UI refresh puts download and upload readings on one surface, with mode controls in a charcoal bar. Widget keeps the readings in two stacked rows and moves its controls into one menu.

## Changes

- Choose System, Light, or Dark from the window or tray menu. Stillane saves the choice locally and reports a failed save without interrupting monitoring.
- Read current rates from the native tray menu on Windows and Linux.
- Use the updated gecko logo across window, tray, executable, and installer icons.
- View fresh Light, Dark, and Widget screenshots in the README.

Stillane reads local Wi-Fi and Ethernet counters about once a second. Closing either window quits; minimizing or explicitly selecting Tray keeps monitoring active.

## Packages

Windows 11 x64 installer and Ubuntu Desktop 26.04 LTS amd64 preview packages have been built with the updated UI and logo. The local package version is 0.2.0. Checksums accompany the packages.

## Validation

- Windows formatting, four release tests, and the release build passed.
- Linux passed five release tests and the release build.
- The Linux package passed installation and removal in an Ubuntu 26.04 container. Its launcher, installed binary, logo, and linked libraries passed checks.
- Windows Light and Dark views rendered in Desktop and Widget. Desktop-to-Widget switching, visible keyboard focus, and closing Widget were observed.

## Known limits

The Windows installer is unsigned, and Windows installation has not been tested. Complete native-menu interaction, live System-theme changes, screen-reader behavior, display scaling, multiple monitors, and Ubuntu GNOME Wayland recovery checks remain pending. Earlier README memory measurements describe older preview builds.

## Publication status

This file provides the release title and notes. The existing remote `v0.2.0` tag points to an earlier commit and must not be moved to publish this refresh. Choose a new release version and rebuild matching packages before creating a new tagged release. The current installers remain local build artifacts.
