#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod rates;
#[cfg(windows)]
mod windows_network;

use std::cell::Cell;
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

#[derive(Clone, Copy)]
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
}

impl Presentation {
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
                let tip = if rates.is_some() {
                    format!(
                        "Stillane\nDownload: {download} {download_unit}\nUpload: {upload} {upload_unit}"
                    )
                } else {
                    format!("Stillane\n{status}")
                };
                self.tray.set_rates_tip(tip.into());
                return;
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
    let tray = StillaneTray::new()?;
    // Assign the image before creating another window, which can initialize the tray.
    let tray_supported = if cfg!(windows)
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
    let app = Rc::new(Presentation {
        desktop,
        tray,
        widget,
        mode: Cell::new(Mode::Desktop),
        reading: Cell::new(Reading {
            rates: None,
            status: "Reading network activity…",
        }),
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

    let weak = Rc::downgrade(&app);
    let mut sampler = Sampler::default();
    let timer = Timer::default();
    let mut update = move || {
        let Some(app) = weak.upgrade() else { return };
        #[cfg(windows)]
        let result = windows_network::read_counters();
        #[cfg(not(windows))]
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
        app.reading.set(reading);
        app.display();
    };
    update();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), update);
    app.desktop.show()?;
    slint::run_event_loop_until_quit()
}
