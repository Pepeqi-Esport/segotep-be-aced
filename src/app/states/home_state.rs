//! Home page state & desktop orchestration (HID / tray / theme / update).

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;
use hidapi::{HidApi, HidDevice};

use crate::app::helpers::autostart_helper;
use crate::app::helpers::tray_helper::{self, AppTray};
use crate::app::services::background_service;
use crate::app::services::device_service::{detect_default_mode, open_be_aced, write_report};
use crate::app::services::protocol_service::{build_report, DeviceMode};
use crate::app::services::sensor_service::{SensorReader, SensorSnapshot};
use crate::app::services::update_service::{
    self, UpdateCheckResult, UpdateInfo, UpdateKind,
};
use crate::app::states::metric_state::Metric;
use crate::app::utils::locale::i18n::{Language, Texts};
use crate::app::utils::ui::theme::{apply_theme, AppTheme, Palette};
use crate::config::app::AppConfig;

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

pub struct HomeState {
    pub(crate) cfg: AppConfig,
    pub(crate) config_path: PathBuf,
    pub(crate) theme: AppTheme,
    pub(crate) language: Language,
    pub(crate) palette: Palette,
    pub(crate) resolved_dark: bool,
    pub(crate) mode: DeviceMode,
    pub(crate) sensors: SensorReader,
    pub(crate) snap: SensorSnapshot,
    pub(crate) device: Option<HidDevice>,
    pub(crate) device_error: Option<String>,
    pub(crate) last_tick: Instant,
    pub(crate) interval: Duration,
    pub(crate) screen_on: bool,
    pub(crate) self_starting: bool,
    pub(crate) active: Metric,
    pub(crate) flash_flags: u8,
    pub(crate) status: String,
    pub(crate) quit_fully: bool,
    /// How many UI frames the quit modal has been drawn (need a few before blocking exit).
    pub(crate) quit_ui_frames: u32,
    /// When the quit modal first appeared.
    pub(crate) quit_since: Option<Instant>,
    pub(crate) tray_hidden: bool,
    pub(crate) tray: Option<AppTray>,
    pub(crate) logo: egui::TextureHandle,
    pub(crate) start_in_tray: bool,
    pub(crate) update_busy: bool,
    pub(crate) update_available: Option<UpdateInfo>,
    pub(crate) pending_quit: bool,
    pub(crate) update_tx: Sender<UpdateAction>,
    pub(crate) update_rx: Receiver<UpdateMsg>,
}

impl HomeState {
    pub fn new(
        cfg: AppConfig,
        config_path: PathBuf,
        tray: Option<AppTray>,
        logo: egui::TextureHandle,
        palette: Palette,
        start_in_tray: bool,
    ) -> Self {
        if !start_in_tray {
            background_service::stop();
        }

        let api = HidApi::new().ok();
        let mode = api
            .as_ref()
            .map(detect_default_mode)
            .unwrap_or(DeviceMode::Screen);
        let mut sensors = SensorReader::new();
        let snap = sensors.poll();
        let flash_flags = cfg.flash.flags;
        let theme = cfg.theme;
        let language = cfg.language;
        let active = Metric::all()
            .into_iter()
            .find(|m| flash_flags & m.bit() != 0)
            .unwrap_or(Metric::CpuTemp);

        let (device, device_error) = match &api {
            Some(api) => match open_be_aced(api, mode, cfg.vendor_id, cfg.product_id) {
                Ok(d) => (Some(d), None),
                Err(e) => (None, Some(e.to_string())),
            },
            None => (None, Some("hidapi init failed".into())),
        };

        let interval = Duration::from_millis(cfg.interval_ms.max(200));
        let self_starting = autostart_helper::is_enabled();
        let resolved_dark = palette.dark;
        let (update_tx, update_rx) = spawn_update_worker();

        let mut state = Self {
            cfg,
            config_path,
            theme,
            language,
            palette,
            resolved_dark,
            mode,
            sensors,
            snap,
            device,
            device_error,
            last_tick: Instant::now() - interval,
            interval,
            screen_on: true,
            self_starting,
            active,
            flash_flags,
            status: String::new(),
            quit_fully: false,
            quit_ui_frames: 0,
            quit_since: None,
            tray_hidden: false,
            tray,
            logo,
            start_in_tray,
            update_busy: false,
            update_available: None,
            pending_quit: false,
            update_tx,
            update_rx,
        };
        state.request_check_update(true);
        state
    }

    pub fn t(&self) -> &'static Texts {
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
                self.status = Texts::with_theme(&t.theme_saved, theme.label(self.language));
            }
            Err(err) => {
                self.status = Texts::with_error(&t.theme_save_failed, &err.to_string());
            }
        }
    }

    pub(crate) fn set_language(&mut self, language: Language) {
        self.language = language;
        self.cfg.language = language;
        let t = self.t();
        if let Err(err) = self.cfg.save(&self.config_path) {
            self.status = Texts::with_error(&t.language_save_failed, &err.to_string());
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
            self.status = self.t().checking_updates.clone();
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
        self.status = self.t().downloading_update.clone();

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
                                self.status = Texts::with_version(&t.up_to_date, &current);
                            }
                        }
                        Ok(UpdateCheckResult::Available(info)) => {
                            let version = info.version.clone();
                            self.update_available = Some(info);
                            self.status = Texts::with_version(&t.update_is_available, &version);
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
                        if let Some(version) = message.strip_prefix("installer:") {
                            self.status =
                                Texts::with_version(&t.updating_via_installer, version);
                        } else if let Some(version) = message.strip_prefix("portable:") {
                            self.status =
                                Texts::with_version(&t.updating_will_restart, version);
                        } else {
                            self.status = message;
                        }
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
        self.quit_since = Some(Instant::now());
        self.status = self.t().shutting_down.clone();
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
        self.last_tick = Instant::now();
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
