#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
mod linux_network;
#[cfg(target_os = "linux")]
mod linux_tray;
mod preferences;
mod rates;
#[cfg(windows)]
mod windows_network;

use std::cell::Cell;
#[cfg(target_os = "linux")]
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::{ComponentHandle, Timer, TimerMode};

use rates::{Rates, Sampler};

slint::include_modules!();

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Desktop,
    Tray,
    Widget,
}

#[derive(Clone, Copy, PartialEq)]
struct Reading {
    rates: Option<Rates>,
    status: &'static str,
}

struct Presentation {
    desktop: MainWindow,
    tray: StillaneTray,
    widget: WidgetWindow,
    mode: Cell<Mode>,
    reading: Cell<Reading>,
    #[cfg(target_os = "linux")]
    linux_tray: RefCell<Option<ksni::blocking::Handle<linux_tray::LinuxTray>>>,
}

impl Presentation {
    fn sync_system_theme(&self) {
        // Resolve the native background, since Unknown means automatic, not Light.
        let dark = self
            .desktop
            .global::<NativePalette>()
            .get_background()
            .color()
            .red()
            < 128;
        for view in [
            self.desktop.global::<Preferences>(),
            self.widget.global::<Preferences>(),
            self.tray.global::<Preferences>(),
        ] {
            view.set_system_dark(dark);
        }
    }

    fn select_theme(&self, choice: i32, persist: bool) {
        if !(0..=2).contains(&choice) {
            return;
        }
        let error = if persist {
            preferences::path()
                .ok_or(std::io::ErrorKind::NotFound.into())
                .and_then(|path| preferences::save(&path, choice))
                .err()
        } else {
            None
        };
        for view in [
            self.desktop.global::<Preferences>(),
            self.widget.global::<Preferences>(),
            self.tray.global::<Preferences>(),
        ] {
            view.set_theme_choice(choice);
            view.set_save_error(if error.is_some() {
                "Theme applies this session; could not save".into()
            } else {
                "".into()
            });
        }
        let scheme = match choice {
            1 => slint::language::ColorScheme::Light,
            2 => slint::language::ColorScheme::Dark,
            _ => slint::language::ColorScheme::Unknown,
        };
        for palette in [
            self.desktop.global::<NativePalette>(),
            self.widget.global::<NativePalette>(),
            self.tray.global::<NativePalette>(),
        ] {
            palette.set_color_scheme(scheme);
        }
        self.sync_system_theme();
        #[cfg(target_os = "linux")]
        if let Some(handle) = self.linux_tray.borrow().as_ref() {
            handle.update(move |tray| tray.set_theme(choice));
        }
    }

    fn display(&self) {
        let Reading { rates, status } = self.reading.get();
        let (download, download_unit) =
            rates.map_or_else(Default::default, |r| rates::format_rate(r.download));
        let (upload, upload_unit) =
            rates.map_or_else(Default::default, |r| rates::format_rate(r.upload));

        let view = match self.mode.get() {
            Mode::Desktop => self.desktop.global::<LiveReading>(),
            Mode::Widget => self.widget.global::<LiveReading>(),
            Mode::Tray => {
                #[cfg(not(target_os = "linux"))]
                {
                    let tip = if rates.is_some() {
                        format!(
                            "Stillane\nDownload: {download} {download_unit}\nUpload: {upload} {upload_unit}"
                        )
                    } else {
                        format!("Stillane\n{status}")
                    };
                    self.tray.set_rates_tip(tip.into());
                }
                self.tray.global::<LiveReading>()
            }
        };
        view.set_download(download.into());
        view.set_download_unit(download_unit.into());
        view.set_upload(upload.into());
        view.set_upload_unit(upload_unit.into());
        view.set_status(status.into());
    }

    fn switch(self: &Rc<Self>, next: Mode) {
        let old = self.mode.get();
        if next == old {
            return;
        }
        #[cfg(target_os = "linux")]
        if next == Mode::Tray {
            match linux_tray::LinuxTray::show(&self.tray, self.reading.get()) {
                Ok(handle) => {
                    self.linux_tray.replace(Some(handle));
                    self.mode.set(next);
                    self.hide_windows();
                }
                Err(error) => {
                    eprintln!("{error}");
                    self.show_tray_unavailable();
                }
            }
            return;
        }
        self.mode.set(next);
        self.display();
        let show = match next {
            Mode::Desktop => self.desktop.show(),
            Mode::Widget => self.widget.show(),
            Mode::Tray => self.tray.show(),
        };
        if show.is_err() {
            self.mode.set(old);
            return;
        }

        if next == Mode::Tray {
            // Slint registers the icon on a delayed property update.
            let app = Rc::downgrade(self);
            Timer::single_shot(Duration::from_millis(100), move || {
                if let Some(app) = app.upgrade()
                    && app.mode.get() == Mode::Tray
                {
                    app.hide_windows();
                }
            });
        } else {
            if next == Mode::Desktop {
                let _ = self.widget.hide();
            } else {
                let _ = self.desktop.hide();
            }
            let _ = self.tray.hide();
            #[cfg(target_os = "linux")]
            if let Some(handle) = self.linux_tray.borrow_mut().take() {
                handle.shutdown();
            }
        }
    }

    fn hide_windows(&self) {
        if self.desktop.window().is_visible() {
            let _ = self.desktop.hide();
        }
        if self.widget.window().is_visible() {
            let _ = self.widget.hide();
        }
    }

    fn switch_callback(self: &Rc<Self>, mode: Mode) -> impl Fn() + 'static {
        let app = Rc::downgrade(self);
        move || {
            if let Some(app) = app.upgrade() {
                app.switch(mode);
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn show_tray_unavailable(&self) {
        self.desktop.set_tray_unavailable(true);
        self.widget.set_tray_unavailable(true);
        let desktop = self.desktop.as_weak();
        let widget = self.widget.as_weak();
        Timer::single_shot(Duration::from_secs(4), move || {
            if let Some(desktop) = desktop.upgrade() {
                desktop.set_tray_unavailable(false);
            }
            if let Some(widget) = widget.upgrade() {
                widget.set_tray_unavailable(false);
            }
        });
    }
}

fn quit() {
    let _ = slint::quit_event_loop();
}

fn close() -> slint::CloseRequestResponse {
    quit();
    slint::CloseRequestResponse::HideWindow
}

fn main() -> Result<(), slint::PlatformError> {
    let desktop = MainWindow::new()?;
    #[cfg(target_os = "linux")]
    slint::set_xdg_app_id("com.github.plmtmbnn.stillane")?;
    let tray = StillaneTray::new()?;
    // Assign the image before creating another window, which can initialize the tray.
    let tray_supported = if cfg!(any(windows, target_os = "linux"))
        && let Ok(icon) =
            slint::Image::load_from_data(include_bytes!("../ui/tray.png"), Some("png"))
    {
        tray.set_tray_image(icon);
        true
    } else {
        false
    };
    let widget = WidgetWindow::new()?;
    desktop.set_tray_supported(tray_supported);
    widget.set_tray_supported(tray_supported);
    widget.set_pin_supported(cfg!(windows));
    let app = Rc::new(Presentation {
        desktop,
        tray,
        widget,
        mode: Cell::new(Mode::Desktop),
        reading: Cell::new(Reading {
            rates: None,
            status: "Reading network activity…",
        }),
        #[cfg(target_os = "linux")]
        linux_tray: RefCell::new(None),
    });
    app.desktop.on_enter_tray(app.switch_callback(Mode::Tray));
    app.desktop
        .on_enter_widget(app.switch_callback(Mode::Widget));
    app.desktop.window().on_close_requested(close);
    app.widget
        .on_open_desktop(app.switch_callback(Mode::Desktop));
    app.widget.on_enter_tray(app.switch_callback(Mode::Tray));
    app.widget.window().on_close_requested(close);
    app.tray.on_open_window(app.switch_callback(Mode::Desktop));
    app.tray.on_open_widget(app.switch_callback(Mode::Widget));
    app.tray.on_quit_app(quit);
    app.desktop.on_quit_app(quit);
    app.widget.on_quit_app(quit);
    app.select_theme(preferences::load(), false);
    for view in [
        app.desktop.global::<Preferences>(),
        app.widget.global::<Preferences>(),
        app.tray.global::<Preferences>(),
    ] {
        let weak = Rc::downgrade(&app);
        view.on_select_theme(move |choice| {
            if let Some(app) = weak.upgrade() {
                app.select_theme(choice, true);
            }
        });
    }

    let weak = Rc::downgrade(&app);
    let mut sampler = Sampler::default();
    let timer = Timer::default();
    let mut update = move || {
        let Some(app) = weak.upgrade() else { return };
        app.sync_system_theme();
        #[cfg(windows)]
        let result = windows_network::read_counters();
        #[cfg(target_os = "linux")]
        let result = linux_network::read_counters();
        #[cfg(not(any(windows, target_os = "linux")))]
        let result: std::io::Result<rates::Counters> = Err(std::io::ErrorKind::Unsupported.into());

        let reading = match result {
            Ok(counters) if counters.is_empty() => {
                sampler.clear();
                Reading {
                    rates: None,
                    status: "No active Wi-Fi or Ethernet",
                }
            }
            Ok(counters) => {
                let rates = sampler.update(Instant::now(), counters);
                let status = if rates.is_some() {
                    "Monitoring"
                } else {
                    "Reading network activity…"
                };
                Reading { rates, status }
            }
            Err(_) => {
                sampler.clear();
                Reading {
                    rates: None,
                    status: "Network activity unavailable",
                }
            }
        };
        #[cfg(target_os = "linux")]
        let previous = app.reading.get();
        app.reading.set(reading);
        #[cfg(target_os = "linux")]
        if app.mode.get() == Mode::Tray {
            let available = app.linux_tray.borrow().as_ref().is_some_and(|handle| {
                !handle.is_closed()
                    && (previous == reading
                        || handle.update(|tray| tray.set_reading(reading)).is_some())
            });
            if !available {
                app.switch(Mode::Desktop);
                app.show_tray_unavailable();
            }
            return;
        }
        app.display();
    };
    update();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), update);
    app.desktop.show()?;
    slint::run_event_loop_until_quit()
}
