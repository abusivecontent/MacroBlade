use super::{config, keys, ActiveTab, App, CaptureTarget, Mode, R};
use eframe::egui::*;
use std::time::Duration;

const BG: Color32 = Color32::from_rgb(17, 18, 22);
const PANEL: Color32 = Color32::from_rgb(26, 28, 34);
const FIELD: Color32 = Color32::from_rgb(39, 42, 50);
const LINE: Color32 = Color32::from_rgb(51, 54, 63);
const TEXT: Color32 = Color32::from_rgb(246, 246, 249);
const MUTED: Color32 = Color32::from_rgb(171, 176, 190);
const ACCENT: Color32 = Color32::from_rgb(255, 111, 76);
const GREEN: Color32 = Color32::from_rgb(92, 220, 165);

pub fn style(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |s| {
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
        s.visuals.widgets.noninteractive.fg_stroke.color = MUTED;
        s.spacing.item_spacing = vec2(8., 6.);
        s.spacing.button_padding = vec2(12., 7.);
        s.spacing.interact_size.y = 30.;
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = PANEL;
        s.visuals.extreme_bg_color = BG;
        s.visuals.override_text_color = Some(TEXT);
        s.visuals.selection.bg_fill = Color32::from_rgb(113, 53, 43);
        s.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        s.visuals.slider_trailing_fill = true;
        s.visuals.widgets.inactive.bg_fill = FIELD;
        s.visuals.widgets.inactive.weak_bg_fill = FIELD;
        s.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        s.visuals.widgets.hovered.weak_bg_fill = LINE;
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, MUTED);
        s.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        for w in [
            &mut s.visuals.widgets.inactive,
            &mut s.visuals.widgets.hovered,
            &mut s.visuals.widgets.active,
        ] {
            w.rounding = Rounding::same(7.);
        }
    });
}

fn hint(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(13.).color(MUTED));
}

fn card(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    Frame::none()
        .fill(PANEL)
        .rounding(14.)
        .stroke(Stroke::new(1.0_f32, LINE))
        .inner_margin(Margin::symmetric(19., 14.))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui);
        });
    ui.add_space(6.);
}

fn row(ui: &mut Ui, title: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(15.));
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
}

fn primary(text: &str) -> Button<'_> {
    Button::new(RichText::new(text).size(15.).strong().color(BG))
        .fill(ACCENT)
        .rounding(9.)
}

fn nav_icon(p: &Painter, tab: ActiveTab, center: Pos2, color: Color32) {
    let pen = Stroke::new(1.6_f32, color);
    let at = |x, y| center + vec2(x, y);
    match tab {
        ActiveTab::Core => {
            for (y, x) in [(-6., -2.), (0., 3.), (6., -4.)] {
                p.line_segment([at(-8., y), at(8., y)], pen);
                p.circle(at(x, y), 2.1, PANEL, pen);
            }
        }
        ActiveTab::Boost => {
            p.add(Shape::closed_line(
                vec![
                    at(2., -9.),
                    at(-7., 1.),
                    at(-1., 1.),
                    at(-2., 9.),
                    at(7., -1.),
                    at(1., -1.),
                ],
                pen,
            ));
        }
        ActiveTab::Profiles => {
            p.add(Shape::closed_line(
                vec![at(0., -8.), at(9., -3.), at(0., 2.), at(-9., -3.)],
                pen,
            ));
            for y in [1., 5.] {
                p.add(Shape::line(vec![at(-8., y), at(0., y + 4.), at(8., y)], pen));
            }
        }
        ActiveTab::Journal => {
            p.circle_stroke(center, 8., pen);
            p.add(Shape::line(vec![at(0., -5.), center, at(4., 2.)], pen));
        }
    }
}

fn profile_name(name: &str) -> &str {
    if name == "Default" {
        "Par défaut"
    } else {
        name
    }
}

impl App {
    pub(super) fn draw(&mut self, ctx: &Context) {
        SidePanel::left("sidebar")
            .exact_width(199.)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(Color32::from_rgb(22, 23, 28))
                    .inner_margin(Margin::symmetric(15., 20.)),
            )
            .show(ctx, |ui| self.sidebar(ui));
        TopBottomPanel::top("heading")
            .show_separator_line(false)
            .frame(Frame::none().fill(BG).inner_margin(Margin::symmetric(26., 18.)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let title = match self.tab {
                        ActiveTab::Core => "Ma macro",
                        ActiveTab::Boost => "Boost",
                        ActiveTab::Profiles => "Profils",
                        ActiveTab::Journal => "Journal",
                    };
                    ui.label(RichText::new(title).size(25.).strong());
                    let (status, color) = if self.sh.blocked.load(R) {
                        ("En attente de Roblox", ACCENT)
                    } else if self.sh.running.load(R) {
                        ("En cours", GREEN)
                    } else {
                        ("À l’arrêt", MUTED)
                    };
                    ui.add_space(4.);
                    let (dot, _) = ui.allocate_exact_size(vec2(7., 7.), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.5, color);
                    ui.colored_label(color, status);
                    let drag =
                        ui.allocate_response(vec2((ui.available_width() - 80.).max(0.), 32.), Sense::drag());
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    if ui
                        .add(
                            Button::new(RichText::new("–").size(21.))
                                .frame(false)
                                .min_size(vec2(32., 32.)),
                        )
                        .on_hover_text("Réduire")
                        .clicked()
                    {
                        self.hidden_minimized = true;
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                    }
                    if ui
                        .add(
                            Button::new(RichText::new("×").size(21.))
                                .frame(false)
                                .min_size(vec2(32., 32.)),
                        )
                        .on_hover_text("Fermer")
                        .clicked()
                    {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                });
            });
        TopBottomPanel::bottom("actions")
            .frame(
                Frame::none()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(26., 17.)),
            )
            .show(ctx, |ui| self.actions(ui));
        CentralPanel::default()
            .frame(Frame::none().fill(BG).inner_margin(Margin::symmetric(26., 3.)))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt(self.tab as u8)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(2.);
                        match self.tab {
                            ActiveTab::Core => self.core(ui),
                            ActiveTab::Boost => self.boost(ui),
                            ActiveTab::Profiles => self.profiles(ui),
                            ActiveTab::Journal => self.journal(ui),
                        }
                    });
            });
        if let Some((msg, at)) = &self.status_msg {
            if at.elapsed() < Duration::from_secs(4) {
                ctx.request_repaint_after(Duration::from_secs(4).saturating_sub(at.elapsed()));
                Area::new(Id::new("feedback"))
                    .anchor(Align2::CENTER_BOTTOM, vec2(90., -85.))
                    .order(Order::Foreground)
                    .show(ctx, |ui| {
                        Frame::popup(ui.style())
                            .fill(FIELD)
                            .inner_margin(12.)
                            .show(ui, |ui| {
                                ui.set_max_width(470.);
                                ui.label(msg);
                            });
                    });
            } else {
                self.status_msg = None;
            }
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.image((self.logo.id(), vec2(36., 36.)));
            ui.label(RichText::new("MacroBlade").size(20.).strong());
        });
        ui.add_space(28.);
        for (tab, name) in [
            (ActiveTab::Core, "Macro"),
            (ActiveTab::Boost, "Boost"),
            (ActiveTab::Profiles, "Profils"),
            (ActiveTab::Journal, "Journal"),
        ] {
            let selected = self.tab == tab;
            let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::click());
            response.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, name));
            let color = if selected {
                ACCENT
            } else if response.hovered() {
                TEXT
            } else {
                MUTED
            };
            if selected || response.hovered() || response.has_focus() {
                ui.painter().rect_filled(
                    r,
                    9.,
                    if selected {
                        Color32::from_rgb(56, 35, 34)
                    } else {
                        FIELD
                    },
                );
            }
            nav_icon(ui.painter(), tab, r.left_center() + vec2(22., 0.), color);
            ui.painter().text(
                r.left_center() + vec2(45., 0.),
                Align2::LEFT_CENTER,
                name,
                FontId::proportional(15.),
                color,
            );
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.tab = tab;
                self.status_msg = None;
                self.capture = CaptureTarget::None;
                self.confirm_delete = false;
            }
        }
        ui.add_space(22.);
        ui.separator();
        ui.add_space(10.);
        hint(ui, "Profil actif");
        let mut index = self.selected_profile;
        ComboBox::from_id_salt("profile")
            .width(ui.available_width())
            .truncate()
            .selected_text(profile_name(&self.cfg.active_profile))
            .show_ui(ui, |ui| {
                ui.set_max_width(230.);
                for (i, p) in self.cfg.profiles.iter().enumerate() {
                    ui.selectable_value(&mut index, i, profile_name(&p.name));
                }
            });
        if index != self.selected_profile {
            self.load_profile(index);
        }
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.horizontal(|ui| {
                ui.add(Label::new(
                    RichText::new(" F8 ")
                        .monospace()
                        .size(15.)
                        .color(TEXT)
                        .background_color(FIELD),
                ));
                hint(ui, "Arrêter et quitter");
            });
            ui.separator();
            ui.add_space(6.);
            ui.label(RichText::new("Made by KS & ConanHunt").size(13.5).color(MUTED));
        });
    }

    fn actions(&mut self, ui: &mut Ui) {
        let running = self.sh.running.load(R);
        let waiting = self.sh.blocked.load(R);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - 205.).max(200.));
                ui.label(
                    RichText::new(if waiting {
                        "Passe sur Roblox"
                    } else if running {
                        "Macro en cours"
                    } else {
                        "Roblox uniquement"
                    })
                    .size(15.)
                    .strong(),
                );
                if waiting {
                    hint(ui, "Tu as 10 secondes pour ouvrir la fenêtre du jeu.");
                } else if running {
                    hint(ui, format!("{} frappes/s mesurées", self.sh.actual_kps.load(R)));
                } else {
                    hint(ui, "Après le clic, tu as 10 s pour revenir au jeu.");
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let text = if waiting {
                    "Annuler"
                } else if running {
                    "Arrêter"
                } else {
                    "Démarrer"
                };
                let btn = if running { Button::new(text) } else { primary(text) };
                if ui
                    .add_enabled(self.capture == CaptureTarget::None, btn.min_size(vec2(176., 44.)))
                    .clicked()
                {
                    if running {
                        self.sh.running.store(false, R);
                    } else {
                        self.sh.arm_requested.store(true, R);
                    }
                    self.push_log(if running {
                        "Arrêt demandé"
                    } else {
                        "Démarrage demandé"
                    });
                    ui.ctx().request_repaint();
                }
            });
        });
    }

    fn apply_settings(&mut self) {
        self.sync_active_profile_fields();
        self.sh.sync(&self.cfg);
        self.save_config();
    }

    fn core(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            row(ui, "Cadence", |ui| {
                let mut rate = self.target_kps();
                hint(
                    ui,
                    if self.cfg.key2_vk == 0 {
                        "frappes/s"
                    } else {
                        "cycles/s"
                    },
                );
                ui.spacing_mut().interact_size.x = 72.;
                ui.style_mut().drag_value_text_style = TextStyle::Monospace;
                ui.style_mut()
                    .text_styles
                    .insert(TextStyle::Monospace, FontId::monospace(16.));
                ui.visuals_mut().override_text_color = Some(ACCENT);
                let edit = ui.add(
                    DragValue::new(&mut rate)
                        .range(2..=2000)
                        .speed(2.)
                        .custom_formatter(|n, _| format!("{n:.0}")),
                );
                if edit.changed() {
                    self.set_rate(rate);
                }
                if edit.drag_stopped() || edit.lost_focus() {
                    self.save_config();
                }
                edit.on_hover_text("Clique pour saisir une valeur ou fais glisser le nombre.");
            });
            let (rect, res) =
                ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::click_and_drag());
            if res.clicked() || res.dragged() {
                if let Some(pos) = res.interact_pointer_pos() {
                    let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0., 1.);
                    self.set_rate(2 + (ratio * 1998.).round() as u32);
                }
            }
            if res.clicked() || res.drag_stopped() {
                self.save_config();
            }
            res.on_hover_cursor(CursorIcon::ResizeHorizontal);
            let ratio = (self.target_kps() - 2) as f32 / 1998.;
            let step = rect.width() / 80.;
            for i in 0..80 {
                let t = i as f32 / 79.;
                let base = rect.left_bottom() + vec2(step * (i as f32 + 0.5), -2.);
                let h = 10. + t * 29.;
                ui.painter().rect_filled(
                    Rect::from_center_size(base - vec2(0., h / 2.), vec2(step * 0.55, h)),
                    2.,
                    if t <= ratio {
                        ACCENT
                    } else {
                        Color32::from_rgb(69, 73, 84)
                    },
                );
            }
            ui.horizontal(|ui| {
                hint(ui, "2");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| hint(ui, "2 000"));
            });
        });
        card(ui, |ui| {
            let old = self.cfg.mode;
            row(ui, "Mode d’activation", |ui| {
                for (mode, label) in [(Mode::Toggle, "Basculer"), (Mode::Hold, "Maintenir")] {
                    let chosen = self.cfg.mode == mode;
                    let mut b = Button::new(RichText::new(label).size(14.).color(if chosen {
                        ACCENT
                    } else {
                        MUTED
                    }))
                    .min_size(vec2(105., 32.));
                    if chosen {
                        b = b
                            .fill(Color32::from_rgb(57, 36, 35))
                            .stroke(Stroke::new(1.0_f32, ACCENT));
                    }
                    if ui.add(b).clicked() {
                        self.cfg.mode = mode;
                    }
                }
            });
            if old != self.cfg.mode {
                self.apply_settings();
                self.push_log("Mode d’activation modifié");
            }
            let key = match self.cfg.trigger_vk {
                v @ 4..=6 => format!("le bouton {} de la souris", v - 1),
                v => keys::name(v),
            };
            let mut repeat = keys::name(self.cfg.key1_vk);
            if self.cfg.key2_vk != 0 {
                repeat.push_str(&format!(" puis {}", keys::name(self.cfg.key2_vk)));
            }
            if self.cfg.trigger_vk == 0 {
                hint(ui, "Sans raccourci, utilise le bouton Démarrer.");
            } else if self.cfg.mode == Mode::Hold {
                hint(
                    ui,
                    format!("Maintiens {key} pour répéter {repeat}. Relâche pour arrêter."),
                );
            } else {
                hint(
                    ui,
                    format!("Appuie sur {key} pour démarrer, puis à nouveau pour arrêter."),
                );
            }
        });
        card(ui, |ui| {
            self.binding(
                ui,
                "Raccourci d’activation",
                CaptureTarget::ActivationKey,
                self.cfg.trigger_vk,
            );
            ui.separator();
            self.binding(ui, "Touche à répéter", CaptureTarget::SpamKey, self.cfg.key1_vk);
            if self.cfg.key2_vk != 0 {
                self.binding(ui, "Deuxième touche", CaptureTarget::SecondKey, self.cfg.key2_vk);
            }
            ui.separator();
            self.binding(
                ui,
                "Réduire ou restaurer",
                CaptureTarget::HideKey,
                self.cfg.hide_vk,
            );
        });
        hint(
            ui,
            if self.capture != CaptureTarget::None {
                "Appuie sur une touche ou sur Échap pour annuler."
            } else {
                "Clique sur une touche pour la modifier. Sauvegarde automatique."
            },
        );
    }

    fn set_rate(&mut self, rate: u32) {
        self.cfg.interval_ms = 1000. / rate.clamp(2, 2000) as f32;
        self.sh.sync(&self.cfg);
        self.sync_active_profile_fields();
    }

    fn binding(&mut self, ui: &mut Ui, title: &str, target: CaptureTarget, vk: u32) {
        row(ui, title, |ui| {
            if target != CaptureTarget::SpamKey && vk != 0 {
                if ui
                    .add(
                        Button::new(RichText::new("×").size(17.).color(MUTED))
                            .frame(false)
                            .min_size(vec2(24., 22.)),
                    )
                    .on_hover_text("Retirer ce raccourci")
                    .clicked()
                {
                    self.capture = CaptureTarget::None;
                    match target {
                        CaptureTarget::ActivationKey => self.cfg.trigger_vk = 0,
                        CaptureTarget::HideKey => self.cfg.hide_vk = 0,
                        CaptureTarget::SecondKey => self.cfg.key2_vk = 0,
                        _ => {}
                    }
                    self.apply_settings();
                }
            } else {
                ui.allocate_exact_size(vec2(24., 22.), Sense::hover());
            }
            let label = if self.capture == target {
                "Appuie…".to_string()
            } else {
                keys::name(vk)
            };
            if ui
                .add(Button::new(RichText::new(label).monospace().size(14.)).min_size(vec2(106., 31.)))
                .clicked()
            {
                self.capture = target;
                ui.ctx().request_repaint();
            }
        });
    }
    fn boost(&mut self, ui: &mut Ui) {
        let armed = self.sh.boost_request.load(R);
        let active = self.sh.boost_active.load(R);
        card(ui, |ui| {
            if ui
                .checkbox(
                    &mut self.cfg.start_burst,
                    RichText::new("Autoriser le boost").size(17.),
                )
                .changed()
            {
                self.sh.boost_request.store(false, R);
                self.apply_settings();
            }
            hint(ui, "Accélère temporairement la macro au prochain démarrage.");
        });
        ui.add_enabled_ui(self.cfg.start_burst, |ui| {
            card(ui, |ui| {
                ui.spacing_mut().slider_width = 220.;
                let mut changed = false;
                row(ui, "Augmentation", |ui| {
                    changed |= ui
                        .add(Slider::new(&mut self.cfg.burst_power, 0..=100).suffix(" %"))
                        .changed();
                });
                row(ui, "Durée", |ui| {
                    changed |= ui
                        .add(Slider::new(&mut self.cfg.boost_duration_s, 1..=10).suffix(" s"))
                        .changed();
                });
                if changed {
                    self.apply_settings();
                }
                ui.separator();
                let unit = if self.cfg.key2_vk == 0 {
                    "frappes/s"
                } else {
                    "cycles/s"
                };
                let rate = (self.target_kps() * (100 + self.cfg.burst_power as u32) / 100).min(2000);
                hint(
                    ui,
                    format!(
                        "{rate} {unit} pendant {} s, puis retour à {} {unit}.",
                        self.cfg.boost_duration_s,
                        self.target_kps()
                    ),
                );
                ui.add_space(8.);
                let label = if active {
                    "Boost en cours"
                } else if armed {
                    "Annuler le boost"
                } else {
                    "Préparer le boost"
                };
                if ui
                    .horizontal(|ui| ui.add_enabled(!active, primary(label).min_size(vec2(180., 40.))))
                    .inner
                    .clicked()
                {
                    self.sh.boost_request.store(!armed, R);
                    self.push_log(if armed {
                        "Boost annulé"
                    } else {
                        "Boost prêt pour le prochain démarrage"
                    });
                    ui.ctx().request_repaint();
                }
            });
        });
        hint(ui, "La durée est commune à tous les profils.");
    }

    fn profiles(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.label(RichText::new("Gérer le profil actif").strong().size(17.));
            hint(
                ui,
                "Sélectionne un profil à gauche. Un nouveau profil reprend tes réglages actuels.",
            );
            ui.add_space(6.);
            ui.add(
                TextEdit::singleline(&mut self.new_profile_name)
                    .hint_text("Nom du profil")
                    .desired_width(f32::INFINITY)
                    .margin(Margin::same(10.)),
            );
            ui.horizontal(|ui| {
                let name = self.new_profile_name.trim().to_owned();
                let create = ui.add(primary("Créer une copie")).clicked();
                let rename = ui.button("Renommer").clicked();
                if create || rename {
                    if !self.available_name(&name) {
                        self.set_msg("Nom invalide ou déjà utilisé.");
                    } else {
                        if create {
                            self.sync_active_profile_fields();
                            let copy = self.cfg.profiles[self.selected_profile].clone();
                            self.cfg.profiles.push(copy);
                            self.selected_profile = self.cfg.profiles.len() - 1;
                        }
                        self.cfg.profiles[self.selected_profile].name = name.clone();
                        self.cfg.active_profile = name.clone();
                        self.new_profile_name.clear();
                        self.confirm_delete = false;
                        self.push_log(format!("Profil enregistré · {name}"));
                        self.save_config();
                    }
                }
                if ui
                    .add_enabled(self.cfg.profiles.len() > 1, Button::new("Supprimer…"))
                    .clicked()
                {
                    self.confirm_delete = true;
                }
            });
            if self.confirm_delete {
                ui.label(format!("Supprimer le profil « {} » ?", self.cfg.active_profile));
                ui.horizontal(|ui| {
                    if ui.button("Annuler").clicked() {
                        self.confirm_delete = false;
                    }
                    if ui
                        .button(RichText::new("Confirmer la suppression").color(ACCENT))
                        .clicked()
                    {
                        self.cfg.profiles.remove(self.selected_profile);
                        self.load_profile(0);
                    }
                });
            }
        });
        card(ui, |ui| {
            ui.label(RichText::new("Fichiers de profil").strong().size(17.));
            hint(
                ui,
                "Exporte le profil actif ou charge un fichier JSON de 16 Kio maximum.",
            );
            ui.horizontal(|ui| {
                if ui.button("Importer…").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                        let profile = std::fs::File::open(path)
                            .ok()
                            .and_then(|f| config::import(f, self.cfg.quit_vk))
                            .filter(|p| self.available_name(&p.name));
                        if let Some(p) = profile {
                            self.cfg.profiles.push(p);
                            self.load_profile(self.cfg.profiles.len() - 1);
                        } else {
                            self.set_msg("Vérifie le nom, les touches et la taille du fichier.");
                        }
                    }
                }
                if ui.button("Exporter…").clicked() {
                    let profile = &self.cfg.profiles[self.selected_profile];
                    if let Some(dest) = rfd::FileDialog::new()
                        .set_file_name(format!("KS-{}.json", profile.name))
                        .save_file()
                    {
                        let ok = serde_json::to_vec_pretty(profile)
                            .is_ok_and(|bytes| std::fs::write(dest, bytes).is_ok());
                        self.set_msg(if ok {
                            "Profil exporté."
                        } else {
                            "Impossible d’exporter le profil."
                        });
                    }
                }
            });
        });
    }

    fn journal(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            row(ui, "Activité de la session", |ui| {
                if ui.button("Effacer").clicked() {
                    self.logs.clear();
                }
            });
            hint(ui, "Les heures sont en UTC. Ce journal disparaît à la fermeture.");
            ui.separator();
            if self.logs.is_empty() {
                hint(ui, "Aucun événement.");
            }
            for entry in &self.logs {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&entry.ts).monospace().color(MUTED));
                    ui.label(&entry.msg);
                });
            }
        });
    }
}
