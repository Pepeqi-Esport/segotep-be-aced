//! Home page controller — HID / tray / theme / update orchestration.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use eframe::egui;
use hidapi::HidApi;

use crate::app::helpers::tray_helper;
use crate::app::services::background_service;
use crate::app::services::device_service::{open_be_aced, write_report};
use crate::app::services::protocol_service::build_report;
use crate::app::services::update_service::{
    self, UpdateCheckResult, UpdateInfo, UpdateKind,
};
use crate::app::utils::i18n::{Language, Texts};
use crate::app::utils::theme::{apply_theme, AppTheme, Palette};
use crate::views::components::Metric;
use crate::views::pages::HomePage;

pub(crate) enum UpdateAction {
    Check { silent: bool },
    Apply(UpdateInfo),
}

pub(crate) enum UpdateMsg {
    Check {
        silent: bool,
        result: Result<UpdateCheckResult, String>,
    },
    Apply {
        ok: bool,
        message: String,
        quit: bool,
    },
}

pub(crate) fn spawn_update_worker() -> (Sender<UpdateAction>, Receiver<UpdateMsg>) {
    let (action_tx, action_rx) = mpsc::channel::<UpdateAction>();
    let (msg_tx, msg_rx) = mpsc::channel::<UpdateMsg>();

    thread::spawn(move || {
        while let Ok(action) = action_rx.recv() {
            match action {
                UpdateAction::Check { silent } => {
                    let result = update_service::check_for_update();
                    let _ = msg_tx.send(UpdateMsg::Check { silent, result });
                }
                UpdateAction::Apply(info) => {
                    let version = info.version.clone();
                    let kind = info.kind;
                    let result = update_service::apply_update(&info);
                    let _ = msg_tx.send(match result {
                        Ok(()) => UpdateMsg::Apply {
                            ok: true,
                            message: match kind {
                                UpdateKind::Installer => format!("installer:{version}"),
                                UpdateKind::Portable => format!("portable:{version}"),
                            },
                            quit: true,
                        },
                        Err(message) => UpdateMsg::Apply {
                            ok: false,
                            message,
                            quit: false,
                        },
                    });
                }
            }
        }
    });

    (action_tx, msg_rx)
}

impl HomePage {
    pub fn t(&self) -> Texts {
        self.language.t()
    }

    pub fn palette(&self) -> Palette {
        self.palette
    }

    pub(crate) fn set_theme(&mut self, ctx: &egui::Context, theme: AppTheme) {
        self.theme = theme;
        self.cfg.theme = theme;
        self.palette = apply_theme(ctx, theme);
        self.resolved_dark = self.palette.dark;
        let t = self.t();
        match self.cfg.save(&self.config_path) {
            Ok(()) => {
                self.status = Texts::with_theme(t.theme_saved, theme.label(self.language));
            }
            Err(err) => {
                self.status = Texts::with_error(t.theme_save_failed, &err.to_string());
            }
        }
    }

    pub(crate) fn set_language(&mut self, language: Language) {
        self.language = language;
        self.cfg.language = language;
        let t = self.t();
        if let Err(err) = self.cfg.save(&self.config_path) {
            self.status = Texts::with_error(t.language_save_failed, &err.to_string());
        }
    }

    pub(crate) fn sync_system_theme(&mut self, ctx: &egui::Context) {
        if self.theme != AppTheme::System {
            return;
        }
        let next = Palette::resolve(AppTheme::System, ctx);
        if next.dark != self.resolved_dark {
            self.palette = apply_theme(ctx, AppTheme::System);
            self.resolved_dark = self.palette.dark;
        }
    }

    pub fn request_check_update(&mut self, silent: bool) {
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        if !silent {
            self.status = self.t().checking_updates.into();
        }
        let _ = self.update_tx.send(UpdateAction::Check { silent });
    }

    pub fn request_apply_update(&mut self) {
        let Some(info) = self.update_available.clone() else {
            return;
        };
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        self.status = self.t().downloading_update.into();

        // Release HID / sensors so files are not locked during replace.
        self.device = None;
        self.sensors.stop_bridge();
        background_service::stop();

        let _ = self.update_tx.send(UpdateAction::Apply(info));
    }

    pub fn can_apply_update(&self) -> bool {
        self.update_available.is_some() && !self.update_busy
    }

    pub(crate) fn poll_update_worker(&mut self) {
        while let Ok(msg) = self.update_rx.try_recv() {
            match msg {
                UpdateMsg::Check { silent, result } => {
                    self.update_busy = false;
                    let t = self.t();
                    match result {
                        Ok(UpdateCheckResult::UpToDate { current }) => {
                            self.update_available = None;
                            if !silent {
                                self.status = Texts::with_version(t.up_to_date, &current);
                            }
                        }
                        Ok(UpdateCheckResult::Available(info)) => {
                            let version = info.version.clone();
                            self.update_available = Some(info);
                            self.status = Texts::with_version(t.update_is_available, &version);
                        }
                        Err(message) => {
                            if !silent {
                                self.status = t.error(&message);
                            }
                        }
                    }
                }
                UpdateMsg::Apply { ok, message, quit } => {
                    self.update_busy = false;
                    let t = self.t();
                    if ok {
                        self.status = if let Some(version) = message.strip_prefix("installer:") {
                            Texts::with_version(t.updating_via_installer, version)
                        } else if let Some(version) = message.strip_prefix("portable:") {
                            Texts::with_version(t.updating_will_restart, version)
                        } else {
                            message
                        };
                        self.pending_quit = quit;
                    } else {
                        self.status = t.error(&message);
                        // Re-open device after a failed apply attempt.
                        self.sensors.ensure_bridge();
                        self.reopen_hid();
                    }
                }
            }
        }
    }

    pub(crate) fn reopen_hid(&mut self) {
        self.sensors.ensure_bridge();
        match HidApi::new() {
            Ok(api) => match open_be_aced(
                &api,
                self.mode,
                self.cfg.vendor_id,
                self.cfg.product_id,
            ) {
                Ok(d) => {
                    self.device = Some(d);
                    self.device_error = None;
                }
                Err(e) => {
                    self.device = None;
                    self.device_error = Some(e.to_string());
                }
            },
            Err(e) => {
                self.device = None;
                self.device_error = Some(e.to_string());
            }
        }
    }

    pub(crate) fn handoff_to_tray(&mut self) {
        self.device = None;
        self.sensors.stop_bridge();
        if let Err(err) = background_service::start(self.screen_on) {
            self.status = format!("Tray handoff failed: {err}");
            self.sensors.ensure_bridge();
            self.reopen_hid();
            self.tray_hidden = false;
            tray_helper::show_window();
            return;
        }
        self.tray_hidden = true;
        tray_helper::hide_window();
        self.status = "Running in tray".into();
    }

    pub(crate) fn resume_from_tray(&mut self) {
        if !self.tray_hidden && self.device.is_some() {
            tray_helper::show_window();
            return;
        }
        background_service::stop();
        self.tray_hidden = false;
        self.reopen_hid();
        tray_helper::show_window();
        self.status = "Opened from tray".into();
    }

    pub(crate) fn visible_metrics(&self) -> Vec<Metric> {
        Metric::all()
            .into_iter()
            .filter(|m| self.flash_flags & m.bit() != 0)
            .collect()
    }

    pub(crate) fn push_hid(&mut self) {
        let report = build_report(
            self.mode,
            self.screen_on,
            &self.cfg.flash,
            &self.snap,
            false,
        );
        if let Some(dev) = &self.device {
            match write_report(dev, &report) {
                Ok(()) => {
                    self.device_error = None;
                    self.status = format!(
                        "Synced · {}",
                        crate::app::services::protocol_service::format_hex(&report)
                    );
                }
                Err(e) => {
                    self.status = format!("Write failed: {e}");
                    self.device_error = Some(e.to_string());
                }
            }
        } else if let Some(err) = &self.device_error {
            self.status = err.clone();
        }
    }

    /// Start quit UI (modal). Heavy work runs after the modal has painted a few frames.
    pub(crate) fn begin_quit(&mut self) {
        if self.quit_fully {
            return;
        }
        self.quit_fully = true;
        self.quit_ui_frames = 0;
        self.quit_since = Some(std::time::Instant::now());
        self.status = self.t().shutting_down.into();
    }

    /// Blocking shutdown: sensors, kernel driver, tray, then exit.
    pub(crate) fn finish_quit(&mut self) {
        self.quit_fully = true;
        // Stops the tray daemon and sweeps any sensor-bridge it owned.
        background_service::stop();
        self.screen_on = false;
        self.push_hid();
        self.device = None;
        // Graceful bridge quit + force-kill leftovers + unload R0sensor-bridge
        // so sensor-bridge.sys is unlocked and deletable.
        self.sensors.stop_bridge_and_sweep();
        crate::app::services::sensor_service::unload_sensor_bridge_driver();
        if let Some(tray_icon) = self.tray.take() {
            tray_helper::dispose(tray_icon);
        }
        // Final sweep: sensor-bridge first, then every BeAced process.
        tray_helper::kill_all_app_processes();
        std::process::exit(0);
    }

    pub(crate) fn tick(&mut self) {
        if self.quit_fully || self.tray_hidden {
            return;
        }
        if self.last_tick.elapsed() < self.interval {
            return;
        }
        self.last_tick = std::time::Instant::now();
        self.snap = self.sensors.poll();
        self.push_hid();
    }

    pub(crate) fn metric_value(&self, m: Metric) -> (f32, &'static str) {
        match m {
            Metric::CpuTemp => (self.snap.cpu_temperature, "°C"),
            Metric::CpuLoad => (self.snap.cpu_load, "%"),
            Metric::CpuClock => (self.snap.cpu_clock, "MHz"),
            Metric::CpuPower => (self.snap.cpu_power, "W"),
            Metric::GpuTemp => (self.snap.gpu_temperature, "°C"),
            Metric::GpuLoad => (self.snap.gpu_load, "%"),
            Metric::GpuClock => (self.snap.gpu_clock, "MHz"),
            Metric::GpuPower => (self.snap.gpu_power, "W"),
        }
    }
}
