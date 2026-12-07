#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod rates;
#[cfg(windows)]
mod windows_network;

use slint::{ComponentHandle, Timer, TimerMode};
use std::time::{Duration, Instant};

use rates::{Rates, Sampler};

slint::include_modules!();

fn show_reading(window: &MainWindow, rates: Option<Rates>, status: &str) {
    let download = rates.map_or_else(String::new, |r| rates::format_rate(r.download));
    let upload = rates.map_or_else(String::new, |r| rates::format_rate(r.upload));
    window.set_download(download.into());
    window.set_upload(upload.into());
    window.set_status(status.into());
}

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    let weak_window = window.as_weak();
    let mut sampler = Sampler::default();
    let timer = Timer::default();
    let mut update = move || {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        #[cfg(windows)]
        let result = windows_network::read_counters();
        #[cfg(not(windows))]
        let result: std::io::Result<rates::Counters> = Err(std::io::ErrorKind::Unsupported.into());

        match result {
            Ok(counters) if counters.is_empty() => {
                sampler.clear();
                show_reading(&window, None, "No active Wi-Fi or Ethernet");
            }
            Ok(counters) => {
                let sample = sampler.update(Instant::now(), counters);
                let status = if sample.is_some() {
                    "Monitoring"
                } else {
                    "Reading network activity…"
                };
                show_reading(&window, sample, status);
            }
            Err(_) => {
                sampler.clear();
                show_reading(&window, None, "Network activity unavailable");
            }
        }
    };
    update();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), update);
    window.run()
}
