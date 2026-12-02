//! Background update check / apply for [`HomePage`].

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use crate::services::background_service;
use crate::services::update_service::{
    self, UpdateCheckResult, UpdateInfo, UpdateKind,
};
use crate::utils::i18n::Texts;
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
    pub fn t(&self) -> crate::utils::i18n::Texts {
        self.language.t()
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
}
