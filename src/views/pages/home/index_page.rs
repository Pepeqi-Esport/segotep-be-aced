//! Home page — hosts `eframe::App` and connects `HomeState` to `main_layout`.

use std::path::PathBuf;
use std::time::Duration;

use eframe::egui;

use crate::app::helpers::autostart_helper;
use crate::app::helpers::logo_helper;
use crate::app::helpers::tray_helper::{self, TrayAction};
use crate::app::services::background_service;
use crate::app::states::home_state::HomeState;
use crate::app::utils::app::constants::{WINDOW_TITLE, WIN_H, WIN_MIN_H, WIN_MIN_W, WIN_W};
use crate::app::utils::ui::{fonts, theme::apply_theme};
use crate::config::app::AppConfig;
use crate::views::layouts::main::main_layout;

pub struct HomePage {
    pub(crate) state: HomeState,
}

impl HomePage {
    pub fn new(state: HomeState) -> Self {
        Self { state }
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
            fonts::install(&cc.egui_ctx);
            let palette = apply_theme(&cc.egui_ctx, cfg.theme);
            let logo = logo_helper::load_texture(&cc.egui_ctx);
            let tray = match tray_helper::install(&cc.egui_ctx) {
                Ok(t) => Some(t),
                Err(err) => {
                    tracing::warn!("tray icon unavailable: {err}");
                    None
                }
            };
            let state = HomeState::new(cfg, config_path, tray, logo, palette, start_in_tray);
            Ok(Box::new(HomePage::new(state)))
        }),
    )
}

impl eframe::App for HomePage {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.state.poll_update_worker();

        if self.state.pending_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if self.state.start_in_tray {
            self.state.start_in_tray = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            if self.state.tray.is_some() {
                self.state.handoff_to_tray();
            }
        }

        if tray_helper::take_external_show_request() {
            self.state.resume_from_tray();
        }

        if let Some(tray) = &self.state.tray {
            match tray_helper::poll_actions(tray) {
                Some(TrayAction::Show) => self.state.resume_from_tray(),
                // Window hidden → no loader pass; exit immediately.
                Some(TrayAction::Quit) if self.state.tray_hidden => self.state.finish_quit(),
                Some(TrayAction::Quit) => self.state.begin_quit(),
                None => {}
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.state.quit_fully {
                // Already shutting down — keep the window up so the loader can show.
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else if self.state.pending_quit {
                // Update replace/install in progress — allow close.
            } else if self.state.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.state.handoff_to_tray();
            } else {
                self.state.device = None;
                if let Err(err) = background_service::start(self.state.screen_on) {
                    self.state.status = format!("Background handoff failed: {err}");
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
            }
        }

        // Keep spinning the modal for a few frames / ~0.45s so the block UI is
        // actually presented before we freeze the UI thread on cleanup.
        if self.state.quit_fully {
            ctx.request_repaint();
            let shown_long_enough = self
                .state
                .quit_since
                .is_some_and(|t| t.elapsed() >= Duration::from_millis(450));
            if self.state.tray_hidden || (self.state.quit_ui_frames >= 3 && shown_long_enough) {
                self.state.finish_quit();
            }
        }

        self.state.tick();
        self.state.sync_system_theme(ctx);
        if !self.state.quit_fully {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        main_layout(ui, &mut self.state);
    }
}
