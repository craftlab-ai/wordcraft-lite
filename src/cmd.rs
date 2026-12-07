use crate::doc::{Align, Document, ListKind, ParaStyle, Paragraph};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandId {
    DocNew,
    EditUndo,
    EditRedo,
    FormatBold,
    FormatItalic,
    FormatUnderline,
    StyleSet(ParaStyle),
    AlignSet(Align),
    ListToggle(ListKind),
    ParaInsertAfter,
    ParaDeleteActive,
    ParaMoveUp,
    ParaMoveDown,
    ViewZoomIn,
    ViewZoomOut,
    ViewZoomReset,
    ViewToggleTheme,
    ViewToggleOutline,
}

#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub shortcut: &'static str,
}

pub const COMMAND_CATALOG: &[CommandSpec] = &[
    CommandSpec { id: "doc.new", label: "New Document", shortcut: "Ctrl+N" },
    CommandSpec { id: "edit.undo", label: "Undo", shortcut: "Ctrl+Z" },
    CommandSpec { id: "edit.redo", label: "Redo", shortcut: "Ctrl+Y" },
    CommandSpec { id: "format.bold", label: "Bold", shortcut: "Ctrl+B" },
    CommandSpec { id: "format.italic", label: "Italic", shortcut: "Ctrl+I" },
    CommandSpec { id: "format.underline", label: "Underline", shortcut: "Ctrl+U" },
    CommandSpec { id: "para.insert", label: "Insert Paragraph", shortcut: "Ctrl+Enter" },
    CommandSpec { id: "para.delete", label: "Delete Paragraph", shortcut: "" },
    CommandSpec { id: "view.zoom_in", label: "Zoom In", shortcut: "Ctrl+=" },
    CommandSpec { id: "view.zoom_out", label: "Zoom Out", shortcut: "Ctrl+-" },
    CommandSpec { id: "view.theme", label: "Toggle Theme", shortcut: "" },
    CommandSpec { id: "view.outline", label: "Toggle Outline", shortcut: "" },
];

pub struct ViewState {
    pub zoom: f32,
    pub dark_mode: bool,
    pub show_outline: bool,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            dark_mode: false,
            show_outline: true,
        }
    }
}

pub fn execute(cmd: CommandId, doc: &mut Document, view: &mut ViewState) {
    match cmd {
        CommandId::DocNew => *doc = Document::blank(),
        CommandId::EditUndo => {
            doc.undo();
        }
        CommandId::EditRedo => {
            doc.redo();
        }
        CommandId::FormatBold => toggle_bold(doc),
        CommandId::FormatItalic => toggle_italic(doc),
        CommandId::FormatUnderline => toggle_underline(doc),
        CommandId::StyleSet(style) => set_style(doc, style),
        CommandId::AlignSet(align) => set_align(doc, align),
        CommandId::ListToggle(kind) => toggle_list(doc, kind),
        CommandId::ParaInsertAfter => insert_para_after(doc),
        CommandId::ParaDeleteActive => delete_active_para(doc),
        CommandId::ParaMoveUp => move_para_up(doc),
        CommandId::ParaMoveDown => move_para_down(doc),
        CommandId::ViewZoomIn => view.zoom = (view.zoom + 0.1).min(1.8),
        CommandId::ViewZoomOut => view.zoom = (view.zoom - 0.1).max(0.6),
        CommandId::ViewZoomReset => view.zoom = 1.0,
        CommandId::ViewToggleTheme => view.dark_mode = !view.dark_mode,
        CommandId::ViewToggleOutline => view.show_outline = !view.show_outline,
    }
}

fn toggle_bold(doc: &mut Document) {
    doc.snapshot();
    if let Some(p) = doc.active_mut() {
        p.bold = !p.bold;
    }
}

fn toggle_italic(doc: &mut Document) {
    doc.snapshot();
    if let Some(p) = doc.active_mut() {
        p.italic = !p.italic;
    }
}

fn toggle_underline(doc: &mut Document) {
    doc.snapshot();
    if let Some(p) = doc.active_mut() {
        p.underline = !p.underline;
    }
}

fn set_style(doc: &mut Document, style: ParaStyle) {
    doc.snapshot();
    if let Some(p) = doc.active_mut() {
        p.style = style;
        p.bold = matches!(style, ParaStyle::Title | ParaStyle::Heading1 | ParaStyle::Heading2);
        p.italic = matches!(style, ParaStyle::Subtitle);
    }
}

fn set_align(doc: &mut Document, align: Align) {
    doc.snapshot();
    if let Some(p) = doc.active_mut() {
        p.align = align;
    }
}

fn toggle_list(doc: &mut Document, kind: ListKind) {
    doc.snapshot();
    if let Some(p) = doc.active_mut() {
        p.list = if p.list == kind { ListKind::None } else { kind };
    }
}

fn insert_para_after(doc: &mut Document) {
    doc.snapshot();
    let idx = (doc.active_para + 1).min(doc.paragraphs.len());
    doc.paragraphs.insert(idx, Paragraph::default());
    doc.active_para = idx;
}

fn delete_active_para(doc: &mut Document) {
    if doc.paragraphs.len() <= 1 {
        return;
    }
    doc.snapshot();
    let idx = doc.active_para.min(doc.paragraphs.len() - 1);
    doc.paragraphs.remove(idx);
    doc.active_para = idx.min(doc.paragraphs.len() - 1);
}

fn move_para_up(doc: &mut Document) {
    if doc.active_para == 0 || doc.active_para >= doc.paragraphs.len() {
        return;
    }
    doc.snapshot();
    doc.paragraphs.swap(doc.active_para, doc.active_para - 1);
    doc.active_para -= 1;
}

fn move_para_down(doc: &mut Document) {
    if doc.active_para + 1 >= doc.paragraphs.len() {
        return;
    }
    doc.snapshot();
    doc.paragraphs.swap(doc.active_para, doc.active_para + 1);
    doc.active_para += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_command_toggles_and_records_undo() {
        let mut doc = Document::blank();
        let mut view = ViewState::default();
        execute(CommandId::FormatBold, &mut doc, &mut view);
        assert!(doc.active().is_some_and(|p| p.bold));
        execute(CommandId::EditUndo, &mut doc, &mut view);
        assert!(doc.active().is_some_and(|p| !p.bold));
    }
}
