use super::actions::{spawn_embedded_terminal, spawn_ipc_poller};
use super::{BgEvent, NavSection};
use crate::config::AppConfig;
use crate::constants::{CONFIG_FILE_NAME, LOG_BUFFER_CAPACITY};
use crate::i18n::{LocaleCatalog, StaticLocaleCatalog};
use crate::runtime::pty_terminal::EmbeddedPtyTerminal;
use crate::runtime::sandbox::WorkspaceSandbox;
use crate::runtime::service_cli::discover_recipe_names;
use crate::ui::toolkit::ipc::{ServiceInstallDto, ToolkitIpcClient, ToolkitSnapshot};
use crate::ui::toolkit::model::{build_log_table_row, LogTableRow, LogTagKind};
use crate::ui::toolkit::theme::EnterpriseTheme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke};
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;

/*
 * Estado central y ciclo de vida (eframe::App) del Developer Toolkit (SRP).
 */
pub(super) struct DevToolkitApp {
    pub(super) ctx: egui::Context,
    pub(super) base_dir: PathBuf,
    pub(super) php_ini_dir: Option<PathBuf>,
    pub(super) config: AppConfig,
    pub(super) ipc: Option<ToolkitIpcClient>,
    pub(super) theme: EnterpriseTheme,
    pub(super) labels: crate::i18n::catalog::ToolkitLabels,
    pub(super) section: NavSection,
    pub(super) focus_terminal_once: bool,

    pub(super) terminal: Option<EmbeddedPtyTerminal>,
    pub(super) terminal_error: Option<String>,

    pub(super) snapshot: ToolkitSnapshot,
    pub(super) sandbox: WorkspaceSandbox,
    pub(super) logs: VecDeque<LogTableRow>,
    pub(super) selected_log_idx: Option<usize>,
    pub(super) log_filter: String,
    pub(super) log_level_filter: Option<LogTagKind>,

    pub(super) route_input: String,
    pub(super) route_history: VecDeque<String>,
    pub(super) last_seen_route: String,

    pub(super) service_output: String,
    pub(super) active_install: Option<ServiceInstallDto>,
    pub(super) status_banner: Option<(bool, String)>,
    pub(super) config_text: String,

    pub(super) tx: mpsc::Sender<BgEvent>,
    rx: mpsc::Receiver<BgEvent>,
}

impl DevToolkitApp {
    pub(super) fn new(
        ctx: egui::Context,
        base_dir: PathBuf,
        php_ini_dir: Option<PathBuf>,
        config: AppConfig,
        ipc: Option<ToolkitIpcClient>,
        theme: EnterpriseTheme,
    ) -> Self {
        let labels = StaticLocaleCatalog.toolkit_labels(&config.app.locale);
        let (tx, rx) = mpsc::channel::<BgEvent>();
        let sandbox = WorkspaceSandbox::new(&base_dir);
        let config_text = fs::read_to_string(base_dir.join(CONFIG_FILE_NAME))
            .unwrap_or_else(|_| labels.message("config_read_error"));

        let mut initial_snapshot = ToolkitSnapshot {
            app_name: config.app.name.clone(),
            app_version: config.app.version.clone(),
            framework: config.runtime.framework.clone(),
            locale: config.app.locale.clone(),
            debug: config.app.debug,
            current_route: "/".to_string(),
            recipe_names: discover_recipe_names(&base_dir),
            ..ToolkitSnapshot::default()
        };
        initial_snapshot.server.host = config.runtime.server.host.clone();
        initial_snapshot.server.port = config.runtime.server.port;
        initial_snapshot.server.document_root = config.runtime.server.document_root.clone();
        initial_snapshot.server.worker_mode = config.runtime.server.worker_mode;

        if let Some(client) = ipc.clone() {
            spawn_ipc_poller(client, tx.clone(), ctx.clone());
        }

        let (terminal, terminal_error) = spawn_embedded_terminal(
            &base_dir,
            &config,
            php_ini_dir.as_deref(),
            ctx.clone(),
        );

        Self {
            ctx,
            base_dir,
            php_ini_dir,
            config,
            ipc,
            theme,
            labels,
            section: NavSection::Overview,
            focus_terminal_once: false,
            terminal,
            terminal_error,
            snapshot: initial_snapshot,
            sandbox,
            logs: VecDeque::with_capacity(LOG_BUFFER_CAPACITY),
            selected_log_idx: None,
            log_filter: String::new(),
            log_level_filter: None,
            route_input: "/".to_string(),
            route_history: VecDeque::new(),
            last_seen_route: String::new(),
            service_output: String::new(),
            active_install: None,
            status_banner: None,
            config_text,
            tx,
            rx,
        }
    }

    pub(super) fn respawn_terminal(&mut self) {
        self.terminal = None;
        let (term, err) = spawn_embedded_terminal(
            &self.base_dir,
            &self.config,
            self.php_ini_dir.as_deref(),
            self.ctx.clone(),
        );
        self.terminal = term;
        self.terminal_error = err;
        self.focus_terminal_once = true;
    }

    pub(super) fn reload_config_preview(&mut self) {
        if let Ok(text) = fs::read_to_string(self.base_dir.join(CONFIG_FILE_NAME)) {
            self.config_text = text;
        }
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                BgEvent::ParentClosed => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                BgEvent::Snapshot(mut snap) => {
                    let new_logs = std::mem::take(&mut snap.new_logs);
                    for entry in new_logs {
                        let masked = self.sandbox.mask_host_paths(&entry.message);
                        let row = build_log_table_row(&entry, &masked);
                        if self.logs.len() >= LOG_BUFFER_CAPACITY {
                            self.logs.pop_front();
                        }
                        self.logs.push_back(row);
                    }
                    if !snap.current_route.is_empty() && snap.current_route != self.last_seen_route
                    {
                        self.last_seen_route = snap.current_route.clone();
                        self.route_input = snap.current_route.clone();
                        if self.route_history.len() >= 100 {
                            self.route_history.pop_front();
                        }
                        self.route_history.push_back(snap.current_route.clone());
                    }
                    self.snapshot = snap;
                }
                BgEvent::ActionMessage { ok, text } => {
                    self.status_banner = Some((ok, text));
                }
                BgEvent::ServiceOutput { title, ok, output } => {
                    self.service_output = self.sandbox.mask_host_paths(&output);
                    self.status_banner = Some((
                        ok,
                        self.labels
                            .message("action_completed")
                            .replace("{title}", &title),
                    ));
                    self.reload_config_preview();
                }
                BgEvent::ServiceInstall(res) => match res {
                    Ok(dto) => {
                        self.service_output = self.sandbox.mask_host_paths(&dto.log_output);
                        let ready = dto.binary_ready;
                        let name = dto.service_name.clone();
                        self.active_install = Some(dto);
                        let key = if ready {
                            "service_enabled"
                        } else {
                            "service_pending"
                        };
                        self.status_banner =
                            Some((ready, self.labels.message(key).replace("{name}", &name)));
                        self.reload_config_preview();
                    }
                    Err(err) => {
                        let masked = self.sandbox.mask_host_paths(&err);
                        self.service_output = masked.clone();
                        self.status_banner = Some((false, masked));
                    }
                },
            }
        }
    }
}

impl eframe::App for DevToolkitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events(ctx);
        let p = self.theme.palette();

        super::sidebar::render_sidebar(self, ctx, p);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.canvas_bg)
                    .inner_margin(Margin::symmetric(20, 16)),
            )
            .show(ctx, |ui| {
                if let Some((ok, ref msg)) = self.status_banner.clone() {
                    let stroke_col = if ok { p.status_ok } else { p.status_err };
                    egui::Frame::new()
                        .fill(p.card_bg)
                        .stroke(Stroke::new(1.0_f32, stroke_col))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(msg).size(12.0).color(p.text_primary));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("×").clicked() {
                                        self.status_banner = None;
                                    }
                                });
                            });
                        });
                    ui.add_space(10.0);
                }

                super::views::render_active_section(self, ui, p);
            });
    }
}
