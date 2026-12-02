//! Home page — owns UI state and implements `eframe::App` (like redis-manager).

mod actions;
mod theme;
mod update;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui;
use hidapi::{HidApi, HidDevice};

use crate::config::AppConfig;
use crate::helpers::autostart_helper;
use crate::helpers::logo_helper;
use crate::helpers::tray_helper::{self, AppTray, TrayAction};
use crate::services::background_service;
use crate::services::device_service::{detect_default_mode, open_be_aced};
use crate::services::protocol_service::DeviceMode;
use crate::services::sensor_service::{SensorReader, SensorSnapshot};
use crate::services::update_service::UpdateInfo;
use crate::utils::constants::{WINDOW_TITLE, WIN_H, WIN_MIN_H, WIN_MIN_W, WIN_W};
use crate::utils::i18n::Language;
use crate::utils::theme::{apply_theme, AppTheme, Palette};
use crate::views::components::Metric;
use crate::views::layouts::main_layout;
use crate::views::pages::home::update::{spawn_update_worker, UpdateAction, UpdateMsg};

pub struct HomePage {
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

impl HomePage {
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

        let mut page = Self {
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
        page.request_check_update(true);
        page
    }

    pub fn palette(&self) -> Palette {
        self.palette
    }
}

pub fn run_gui(
    cfg: AppConfig,
    config_path: PathBuf,
    start_in_tray: bool,
) -> eframe::Result<()> {
    if !tray_helper::try_become_singleton() {
        return Ok(());
    }

    if !start_in_tray && autostart_helper::is_enabled() {
        let _ = autostart_helper::set_enabled(true);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([WIN_W, WIN_H])
            .with_min_inner_size([WIN_MIN_W, WIN_MIN_H])
            .with_title(WINDOW_TITLE)
            .with_decorations(true)
            .with_visible(!start_in_tray)
            .with_icon(logo_helper::window_icon()),
        ..Default::default()
    };
    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| {
            crate::utils::fonts::install(&cc.egui_ctx);
            let palette = apply_theme(&cc.egui_ctx, cfg.theme);
            let logo = logo_helper::load_texture(&cc.egui_ctx);
            let tray = match tray_helper::install(&cc.egui_ctx) {
                Ok(t) => Some(t),
                Err(err) => {
                    tracing::warn!("tray icon unavailable: {err}");
                    None
                }
            };
            Ok(Box::new(HomePage::new(
                cfg,
                config_path,
                tray,
                logo,
                palette,
                start_in_tray,
            )))
        }),
    )
}

impl eframe::App for HomePage {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_update_worker();

        if self.pending_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if self.start_in_tray {
            self.start_in_tray = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            if self.tray.is_some() {
                self.handoff_to_tray();
            }
        }

        if tray_helper::take_external_show_request() {
            self.resume_from_tray();
        }

        if let Some(tray) = &self.tray {
            match tray_helper::poll_actions(tray) {
                Some(TrayAction::Show) => self.resume_from_tray(),
                // Window hidden → no loader pass; exit immediately.
                Some(TrayAction::Quit) if self.tray_hidden => self.finish_quit(),
                Some(TrayAction::Quit) => self.begin_quit(),
                None => {}
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.quit_fully {
                // Already shutting down — keep the window up so the loader can show.
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else if self.pending_quit {
                // Update replace/install in progress — allow close.
            } else if self.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.handoff_to_tray();
            } else {
                self.device = None;
                if let Err(err) = background_service::start(self.screen_on) {
                    self.status = format!("Background handoff failed: {err}");
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
            }
        }

        // Keep spinning the modal for a few frames / ~0.45s so the block UI is
        // actually presented before we freeze the UI thread on cleanup.
        if self.quit_fully {
            ctx.request_repaint();
            let shown_long_enough = self
                .quit_since
                .is_some_and(|t| t.elapsed() >= Duration::from_millis(450));
            if self.tray_hidden || (self.quit_ui_frames >= 3 && shown_long_enough) {
                self.finish_quit();
            }
        }

        self.tick();
        self.sync_system_theme(ctx);
        if !self.quit_fully {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        main_layout(ui, self);
    }
}
