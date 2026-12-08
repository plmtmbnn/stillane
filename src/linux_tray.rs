use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip, Tray};
use slint::{PlatformError, Weak};

use crate::{Reading, StillaneTray, rates};

pub struct LinuxTray {
    icon: Icon,
    reading: Reading,
    callbacks: Weak<StillaneTray>,
}

impl LinuxTray {
    pub fn show(callbacks: &StillaneTray, reading: Reading) -> Result<Handle<Self>, PlatformError> {
        let pixels = callbacks
            .get_tray_image()
            .to_rgba8()
            .ok_or_else(|| PlatformError::Other("Cannot read the tray icon pixels".into()))?;
        let mut data = pixels.as_bytes().to_vec();
        for pixel in data.chunks_exact_mut(4) {
            pixel.rotate_right(1); // StatusNotifierItem pixmaps use ARGB.
        }
        Self {
            icon: Icon {
                width: pixels.width() as i32,
                height: pixels.height() as i32,
                data,
            },
            reading,
            callbacks: callbacks.as_weak(),
        }
        .spawn()
        .map_err(|error| PlatformError::Other(format!("Tray unavailable: {error}")))
    }

    pub fn set_reading(&mut self, reading: Reading) {
        self.reading = reading;
    }

    fn labels(&self) -> Vec<String> {
        match self.reading.rates {
            Some(rates) => {
                let (download, down_unit) = rates::format_rate(rates.download);
                let (upload, up_unit) = rates::format_rate(rates.upload);
                vec![
                    format!("Download {download} {down_unit}"),
                    format!("Upload {upload} {up_unit}"),
                ]
            }
            None => vec![self.reading.status.into()],
        }
    }
}

impl Tray for LinuxTray {
    fn id(&self) -> String {
        "com.github.plmtmbnn.stillane".into()
    }

    fn title(&self) -> String {
        "Stillane".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![self.icon.clone()]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "Stillane".into(),
            description: self.labels().join("\n"),
            ..Default::default()
        }
    }

    fn activate(&mut self, _: i32, _: i32) {
        let _ = self
            .callbacks
            .upgrade_in_event_loop(|tray| tray.invoke_open_window());
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items: Vec<_> = self
            .labels()
            .into_iter()
            .map(|label| {
                StandardItem {
                    label,
                    enabled: false,
                    ..Default::default()
                }
                .into()
            })
            .collect();
        items.push(MenuItem::Separator);
        for (label, action) in [
            (
                "Open Stillane",
                StillaneTray::invoke_open_window as fn(&StillaneTray),
            ),
            ("Show widget", StillaneTray::invoke_open_widget),
            ("Quit", StillaneTray::invoke_quit_app),
        ] {
            items.push(
                StandardItem {
                    label: label.into(),
                    activate: Box::new(move |tray: &mut Self| {
                        let _ = tray
                            .callbacks
                            .upgrade_in_event_loop(move |tray| action(&tray));
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }
        items
    }

    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        // The next update restores the window when the tray service stops.
        false
    }
}
