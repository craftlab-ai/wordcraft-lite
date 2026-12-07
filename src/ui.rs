use std::path::PathBuf;

use eframe::egui;
use egui::{Align as EguiAlign, Align2, FontId, Frame, Key, Layout, Margin, RichText, Stroke, TextEdit, Vec2};

use crate::cmd::{self, CommandId, ViewState};
use crate::doc::{Align, Document, ListKind, ParaStyle, Paragraph};
use crate::formats::{load_document, save_document};
use crate::i18n::{Locale, Strings, strings, style_label};
use crate::theme::{ThemeMode, Tokens};

pub struct WordCraftLiteApp {
    doc: Document,
    view: ViewState,
    locale: Locale,
    current_path: Option<PathBuf>,
    status_msg: Option<String>,
    pending_focus_para: Option<usize>,
    selection_range: Option<(usize, usize)>,
    drag_anchor: Option<usize>,
}

impl Default for WordCraftLiteApp {
    fn default() -> Self {
        Self {
            doc: Document::sample(),
            view: ViewState::default(),
            locale: Locale::En,
            current_path: None,
            status_msg: None,
            pending_focus_para: None,
            selection_range: None,
            drag_anchor: None,
        }
    }
}

impl eframe::App for WordCraftLiteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mode = if self.view.dark_mode { ThemeMode::Dark } else { ThemeMode::Light };
        let tokens = Tokens::for_mode(mode);
        let t = strings(self.locale);

        self.apply_egui_visuals(ui.ctx(), mode, &tokens);
        self.handle_shortcuts(ui.ctx());
        self.render_top_bars(ui, &tokens, &t);
        self.render_status_bar(ui, &tokens, &t);
        if self.view.show_outline {
            self.render_outline_sidebar(ui, &tokens, &t);
        }
        self.render_page_canvas(ui, &tokens);
    }
}

impl WordCraftLiteApp {
    fn apply_egui_visuals(&self, ctx: &egui::Context, mode: ThemeMode, tokens: &Tokens) {
        let mut visuals = match mode {
            ThemeMode::Light => egui::Visuals::light(),
            ThemeMode::Dark => egui::Visuals::dark(),
        };
        visuals.panel_fill = tokens.chrome_bg;
        visuals.extreme_bg_color = tokens.page_bg;
        visuals.selection.bg_fill = tokens.accent_soft;
        ctx.set_visuals(visuals);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.handle_multi_selection_actions(ctx) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::A)) && !self.doc.paragraphs.is_empty() {
            self.selection_range = Some((0, self.doc.paragraphs.len() - 1));
            return;
        }
        let cmd_down = ctx.input(|i| i.modifiers.command);
        if !cmd_down {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::B)) {
            cmd::execute(CommandId::FormatBold, &mut self.doc, &mut self.view);
        } else if ctx.input(|i| i.key_pressed(Key::I)) {
            cmd::execute(CommandId::FormatItalic, &mut self.doc, &mut self.view);
        } else if ctx.input(|i| i.key_pressed(Key::U)) {
            cmd::execute(CommandId::FormatUnderline, &mut self.doc, &mut self.view);
        } else if ctx.input(|i| i.key_pressed(Key::Z)) {
            cmd::execute(CommandId::EditUndo, &mut self.doc, &mut self.view);
        } else if ctx.input(|i| i.key_pressed(Key::Y)) {
            cmd::execute(CommandId::EditRedo, &mut self.doc, &mut self.view);
        } else if ctx.input(|i| i.key_pressed(Key::N)) {
            self.current_path = None;
            cmd::execute(CommandId::DocNew, &mut self.doc, &mut self.view);
        } else if ctx.input(|i| i.key_pressed(Key::S)) {
            self.save_dialog();
        } else if ctx.input(|i| i.key_pressed(Key::O)) {
            self.open_dialog();
        }
    }

    fn handle_multi_selection_actions(&mut self, ctx: &egui::Context) -> bool {
        let Some((start, end)) = self.selection_range else {
            return false;
        };
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, Key::Backspace)
                || i.consume_key(egui::Modifiers::NONE, Key::Delete)
        }) {
            self.delete_para_range(start, end);
            return true;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::C)) {
            ctx.copy_text(self.selected_plain_text(start, end));
            return true;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::X)) {
            ctx.copy_text(self.selected_plain_text(start, end));
            self.delete_para_range(start, end);
            return true;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape) || i.pointer.any_pressed()) {
            self.selection_range = None;
        }
        false
    }

    fn selected_plain_text(&self, start: usize, end: usize) -> String {
        let lo = start.min(end);
        let hi = start.max(end).min(self.doc.paragraphs.len().saturating_sub(1));
        self.doc.paragraphs[lo..=hi]
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn delete_para_range(&mut self, start: usize, end: usize) {
        if self.doc.paragraphs.is_empty() {
            return;
        }
        self.doc.snapshot();
        let lo = start.min(end);
        let hi = start.max(end).min(self.doc.paragraphs.len() - 1);
        self.doc.paragraphs.drain(lo..=hi);
        if self.doc.paragraphs.is_empty() {
            self.doc.paragraphs.push(Paragraph::default());
        }
        self.doc.active_para = lo.min(self.doc.paragraphs.len() - 1);
        self.pending_focus_para = Some(self.doc.active_para);
        self.selection_range = None;
    }

    fn render_top_bars(&mut self, ui: &mut egui::Ui, tokens: &Tokens, t: &Strings) {
        egui::Panel::top("top_chrome")
            .frame(Frame::new().fill(tokens.chrome_bg).inner_margin(Margin::symmetric(12, 8)))
            .show(ui, |ui| {
                self.render_file_bar(ui, tokens, t);
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);
                self.render_format_bar(ui, tokens, t);
            });
    }

    fn render_file_bar(&mut self, ui: &mut egui::Ui, tokens: &Tokens, t: &Strings) {
        ui.horizontal(|ui| {
            let dirty_mark = if self.doc.dirty { " *" } else { "" };
            ui.label(
                RichText::new(format!("{} — {}{}", t.app_title, self.doc.name, dirty_mark))
                    .strong()
                    .color(tokens.text_primary),
            );
            ui.separator();

            if ui.button(t.new_doc).clicked() {
                self.current_path = None;
                cmd::execute(CommandId::DocNew, &mut self.doc, &mut self.view);
            }
            if ui.button(t.open_doc).clicked() {
                self.open_dialog();
            }
            if ui.button(t.save_doc).clicked() {
                self.save_dialog();
            }
            ui.separator();
            if ui.add_enabled(self.doc.can_undo(), egui::Button::new(t.undo)).clicked() {
                cmd::execute(CommandId::EditUndo, &mut self.doc, &mut self.view);
            }
            if ui.add_enabled(self.doc.can_redo(), egui::Button::new(t.redo)).clicked() {
                cmd::execute(CommandId::EditRedo, &mut self.doc, &mut self.view);
            }

            ui.with_layout(Layout::right_to_left(EguiAlign::Center), |ui| {
                if ui.button(t.toggle_theme).clicked() {
                    cmd::execute(CommandId::ViewToggleTheme, &mut self.doc, &mut self.view);
                }
                if ui.selectable_label(self.view.show_outline, t.toggle_outline).clicked() {
                    cmd::execute(CommandId::ViewToggleOutline, &mut self.doc, &mut self.view);
                }
                let lang_label = match self.locale {
                    Locale::En => "EN",
                    Locale::PtBr => "PT-BR",
                };
                if ui.button(lang_label).clicked() {
                    self.locale = match self.locale {
                        Locale::En => Locale::PtBr,
                        Locale::PtBr => Locale::En,
                    };
                }
            });
        });
    }

    fn render_format_bar(&mut self, ui: &mut egui::Ui, _tokens: &Tokens, t: &Strings) {
        let active = self.doc.active().cloned().unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("style_combo")
                .selected_text(style_label(active.style, self.locale))
                .show_ui(ui, |ui| {
                    for style in [
                        ParaStyle::Normal,
                        ParaStyle::Title,
                        ParaStyle::Subtitle,
                        ParaStyle::Heading1,
                        ParaStyle::Heading2,
                    ] {
                        if ui
                            .selectable_label(active.style == style, style_label(style, self.locale))
                            .clicked()
                        {
                            cmd::execute(CommandId::StyleSet(style), &mut self.doc, &mut self.view);
                        }
                    }
                });

            ui.separator();
            if ui.selectable_label(active.bold, RichText::new(t.bold).strong()).clicked() {
                cmd::execute(CommandId::FormatBold, &mut self.doc, &mut self.view);
            }
            if ui.selectable_label(active.italic, RichText::new(t.italic).italics()).clicked() {
                cmd::execute(CommandId::FormatItalic, &mut self.doc, &mut self.view);
            }
            if ui.selectable_label(active.underline, RichText::new(t.underline).underline()).clicked() {
                cmd::execute(CommandId::FormatUnderline, &mut self.doc, &mut self.view);
            }

            ui.separator();
            for (align, label) in [
                (Align::Left, t.align_left),
                (Align::Center, t.align_center),
                (Align::Right, t.align_right),
            ] {
                if ui.selectable_label(active.align == align, label).clicked() {
                    cmd::execute(CommandId::AlignSet(align), &mut self.doc, &mut self.view);
                }
            }

            ui.separator();
            if ui.selectable_label(active.list == ListKind::Bullet, t.bullet_list).clicked() {
                cmd::execute(CommandId::ListToggle(ListKind::Bullet), &mut self.doc, &mut self.view);
            }
            if ui.selectable_label(active.list == ListKind::Numbered, t.numbered_list).clicked() {
                cmd::execute(CommandId::ListToggle(ListKind::Numbered), &mut self.doc, &mut self.view);
            }

            ui.separator();
            if ui.button(t.add_paragraph).clicked() {
                cmd::execute(CommandId::ParaInsertAfter, &mut self.doc, &mut self.view);
                self.pending_focus_para = Some(self.doc.active_para);
            }
            if ui.button(t.move_up).clicked() {
                cmd::execute(CommandId::ParaMoveUp, &mut self.doc, &mut self.view);
            }
            if ui.button(t.move_down).clicked() {
                cmd::execute(CommandId::ParaMoveDown, &mut self.doc, &mut self.view);
            }
            if ui.add_enabled(self.doc.paragraphs.len() > 1, egui::Button::new(t.delete_paragraph)).clicked() {
                cmd::execute(CommandId::ParaDeleteActive, &mut self.doc, &mut self.view);
            }
        });
    }

    fn render_outline_sidebar(&mut self, ui: &mut egui::Ui, tokens: &Tokens, t: &Strings) {
        egui::Panel::left("outline_panel")
            .resizable(true)
            .default_size(210.0)
            .frame(Frame::new().fill(tokens.sidebar_bg).inner_margin(Margin::same(12)))
            .show(ui, |ui| {
                ui.label(RichText::new(t.outline).strong().color(tokens.text_primary));
                ui.add_space(8.0);
                let items: Vec<(usize, ParaStyle, String)> = self
                    .doc
                    .outline()
                    .into_iter()
                    .map(|(i, s, txt)| (i, s, txt.to_owned()))
                    .collect();

                if items.is_empty() {
                    ui.label(RichText::new("—").color(tokens.text_muted));
                }
                for (idx, style, text) in items {
                    let indent = if style == ParaStyle::Heading2 { 12.0 } else { 0.0 };
                    ui.horizontal(|ui| {
                        ui.add_space(indent);
                        let selected = self.doc.active_para == idx;
                        if ui.selectable_label(selected, text).clicked() {
                            self.doc.active_para = idx;
                            self.pending_focus_para = Some(idx);
                        }
                    });
                }
            });
    }

    fn render_page_canvas(&mut self, ui: &mut egui::Ui, tokens: &Tokens) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(tokens.canvas_bg))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(24.0);
                        let page_width = 720.0 * self.view.zoom;
                        let margin = (44.0 * self.view.zoom) as i8;
                        let inner_width = (page_width - (margin as f32 * 2.0)).max(240.0);
                        let page_resp = Frame::new()
                            .fill(tokens.page_bg)
                            .stroke(Stroke::new(1.0, tokens.page_border))
                            .shadow(egui::Shadow {
                                offset: [0, 4],
                                blur: 16,
                                spread: 0,
                                color: tokens.page_shadow,
                            })
                            .inner_margin(Margin::same(margin))
                            .show(ui, |ui| {
                                ui.set_min_width(page_width);
                                ui.set_max_width(page_width);
                                ui.set_min_height(920.0 * self.view.zoom);
                                self.render_paragraphs(ui, tokens, inner_width);
                                let remaining = ui.available_height().max(40.0);
                                let (_rect, empty_resp) = ui.allocate_exact_size(
                                    Vec2::new(inner_width, remaining),
                                    egui::Sense::click(),
                                );
                                if empty_resp.clicked() && !self.doc.paragraphs.is_empty() {
                                    let last = self.doc.paragraphs.len() - 1;
                                    self.doc.active_para = last;
                                    self.pending_focus_para = Some(last);
                                }
                            });
                        if page_resp.response.clicked() && !self.doc.paragraphs.is_empty() {
                            let last = self.doc.paragraphs.len() - 1;
                            self.doc.active_para = last;
                            self.pending_focus_para = Some(last);
                        }
                        ui.add_space(32.0);
                    });
                });
            });
    }

    fn render_paragraphs(&mut self, ui: &mut egui::Ui, tokens: &Tokens, inner_width: f32) {
        let mut numbered_counter = 0usize;
        let mut idx = 0usize;

        while idx < self.doc.paragraphs.len() {
            let para = self.doc.paragraphs[idx].clone();
            let prefix = match para.list {
                ListKind::Bullet => {
                    numbered_counter = 0;
                    "•  ".to_owned()
                }
                ListKind::Numbered => {
                    numbered_counter += 1;
                    format!("{numbered_counter}. ")
                }
                ListKind::None => {
                    numbered_counter = 0;
                    String::new()
                }
            };

            let prefix_width = if prefix.is_empty() { 0.0 } else { 24.0 * self.view.zoom };
            let text_width = (inner_width - prefix_width).max(120.0);
            let size = para.style.default_size_pt() * self.view.zoom * 1.15;

            ui.horizontal_top(|ui| {
                if !prefix.is_empty() {
                    ui.add_sized(
                        Vec2::new(prefix_width, size * 1.4),
                        egui::Label::new(RichText::new(prefix).size(size).color(tokens.text_muted)),
                    );
                }
                let font = FontId::proportional(size);
                let text_color = if para.style == ParaStyle::Subtitle {
                    tokens.text_muted
                } else {
                    tokens.text_primary
                };
                let align = match para.align {
                    Align::Left => Align2::LEFT_TOP,
                    Align::Center => Align2::CENTER_TOP,
                    Align::Right => Align2::RIGHT_TOP,
                };

                let is_selected = self
                    .selection_range
                    .is_some_and(|(a, b)| idx >= a.min(b) && idx <= a.max(b));
                let row_bg = if is_selected {
                    tokens.accent_soft
                } else {
                    egui::Color32::TRANSPARENT
                };
                let output = Frame::new().fill(row_bg).show(ui, |ui| {
                    TextEdit::multiline(&mut self.doc.paragraphs[idx].text)
                        .id_source(("para_edit", idx))
                        .frame(Frame::NONE)
                        .background_color(egui::Color32::TRANSPARENT)
                        .font(font)
                        .text_color(text_color)
                        .align(align)
                        .desired_width(text_width)
                        .desired_rows(1)
                        .show(ui)
                }).inner;

                let resp = output.response;
                if let Some(pos) = ui.ctx().pointer_latest_pos() {
                    let row_rect = egui::Rect::from_min_max(
                        egui::pos2(resp.rect.left(), resp.rect.top() - 4.0),
                        egui::pos2(resp.rect.right(), resp.rect.bottom() + 4.0),
                    );
                    if row_rect.contains(pos) {
                        if ui.input(|i| i.pointer.primary_pressed()) {
                            self.drag_anchor = Some(idx);
                        } else if ui.input(|i| i.pointer.primary_down())
                            && let Some(anchor) = self.drag_anchor
                            && anchor != idx
                        {
                            self.selection_range = Some((anchor, idx));
                        }
                    }
                }
                if ui.input(|i| i.pointer.primary_released()) {
                    self.drag_anchor = None;
                }
                if is_selected && resp.has_focus() {
                    resp.surrender_focus();
                }
                if self.pending_focus_para == Some(idx) {
                    resp.request_focus();
                    self.pending_focus_para = None;
                }
                if resp.gained_focus() {
                    self.doc.active_para = idx;
                }
                if resp.changed() {
                    self.doc.dirty = true;
                }

                let cursor_idx: usize = output
                    .cursor_range
                    .map(|r| r.primary.index.into())
                    .unwrap_or(0);
                self.handle_para_flow(ui, idx, resp.has_focus(), cursor_idx);
            });
            ui.add_space((4.0 * self.view.zoom).max(2.0));
            idx += 1;
        }
    }

    fn handle_para_flow(
        &mut self,
        ui: &egui::Ui,
        idx: usize,
        has_focus: bool,
        cursor_idx: usize,
    ) {
        if let Some(nl) = self.doc.paragraphs[idx].text.find('\n') {
            self.split_paragraph_at(idx, nl);
            return;
        }
        if !has_focus {
            return;
        }
        if idx > 0 && cursor_idx == 0 && ui.input(|i| i.key_pressed(Key::Backspace)) {
            self.merge_with_previous(idx);
        } else if idx > 0 && cursor_idx == 0 && ui.input(|i| i.key_pressed(Key::ArrowUp)) {
            self.doc.active_para = idx - 1;
            self.pending_focus_para = Some(idx - 1);
        } else if idx + 1 < self.doc.paragraphs.len()
            && cursor_idx >= self.doc.paragraphs[idx].text.chars().count()
            && ui.input(|i| i.key_pressed(Key::ArrowDown))
        {
            self.doc.active_para = idx + 1;
            self.pending_focus_para = Some(idx + 1);
        }
    }

    fn split_paragraph_at(&mut self, idx: usize, nl_byte: usize) {
        self.doc.snapshot();
        let current = &mut self.doc.paragraphs[idx];
        let after = current.text[nl_byte + 1..].to_owned();
        current.text.truncate(nl_byte);

        let cur_list = current.list;
        if cur_list != ListKind::None && current.text.is_empty() && after.is_empty() {
            current.list = ListKind::None;
            return;
        }

        let next = Paragraph {
            text: after,
            style: ParaStyle::Normal,
            align: current.align,
            list: cur_list,
            bold: false,
            italic: false,
            underline: false,
        };
        self.doc.paragraphs.insert(idx + 1, next);
        self.doc.active_para = idx + 1;
        self.pending_focus_para = Some(idx + 1);
    }

    fn merge_with_previous(&mut self, idx: usize) {
        if idx == 0 || idx >= self.doc.paragraphs.len() {
            return;
        }
        self.doc.snapshot();
        let removed = self.doc.paragraphs.remove(idx);
        self.doc.paragraphs[idx - 1].text.push_str(&removed.text);
        self.doc.active_para = idx - 1;
        self.pending_focus_para = Some(idx - 1);
    }

    fn render_status_bar(&mut self, ui: &mut egui::Ui, tokens: &Tokens, t: &Strings) {
        egui::Panel::bottom("status_bar")
            .frame(Frame::new().fill(tokens.chrome_bg).inner_margin(Margin::symmetric(12, 6)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let info = format!(
                        "{} 1 / {}  |  {} {}  |  {} {}",
                        t.page_label,
                        self.doc.estimated_pages(),
                        self.doc.word_count(),
                        t.words_label,
                        self.doc.char_count(),
                        t.chars_label,
                    );
                    ui.label(RichText::new(info).small().color(tokens.text_muted));
                    if let Some(msg) = &self.status_msg {
                        ui.separator();
                        ui.label(RichText::new(msg).small().color(tokens.accent));
                    }

                    ui.with_layout(Layout::right_to_left(EguiAlign::Center), |ui| {
                        if ui.small_button("+").clicked() {
                            cmd::execute(CommandId::ViewZoomIn, &mut self.doc, &mut self.view);
                        }
                        let zoom_pct = (self.view.zoom * 100.0).round() as u32;
                        if ui.small_button(format!("{zoom_pct}%")).clicked() {
                            cmd::execute(CommandId::ViewZoomReset, &mut self.doc, &mut self.view);
                        }
                        if ui.small_button("-").clicked() {
                            cmd::execute(CommandId::ViewZoomOut, &mut self.doc, &mut self.view);
                        }
                    });
                });
            });
    }

    fn open_dialog(&mut self) {
        let t = strings(self.locale);
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(t.filter_documents, &["docx", "odt", "rtf", "tex", "md", "txt"])
            .pick_file()
        {
            match load_document(&path) {
                Ok(doc) => {
                    self.doc = doc;
                    self.current_path = Some(path);
                    self.status_msg = Some(t.opened_msg.to_owned());
                }
                Err(err) => self.status_msg = Some(err.to_string()),
            }
        }
    }

    fn save_dialog(&mut self) {
        let t = strings(self.locale);
        let target = self.current_path.clone().or_else(|| {
            rfd::FileDialog::new()
                .set_file_name(&self.doc.name)
                .add_filter("Word Document", &["docx"])
                .add_filter("OpenDocument Text", &["odt"])
                .add_filter("Rich Text Format", &["rtf"])
                .add_filter("LaTeX", &["tex"])
                .add_filter("PDF", &["pdf"])
                .add_filter("Markdown", &["md"])
                .add_filter("HTML", &["html"])
                .add_filter("Plain Text", &["txt"])
                .save_file()
        });
        if let Some(path) = target {
            match save_document(&self.doc, &path) {
                Ok(()) => {
                    self.doc.dirty = false;
                    self.current_path = Some(path);
                    self.status_msg = Some(t.saved_msg.to_owned());
                }
                Err(err) => self.status_msg = Some(err.to_string()),
            }
        }
    }
}

pub fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(Vec2::new(1120.0, 780.0))
            .with_title("WordCraft Lite"),
        ..Default::default()
    };
    eframe::run_native(
        "WordCraft Lite",
        options,
        Box::new(|_cc| Ok(Box::new(WordCraftLiteApp::default()))),
    )
}
