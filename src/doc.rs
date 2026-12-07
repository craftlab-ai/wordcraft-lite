use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParaStyle {
    Title,
    Subtitle,
    Heading1,
    Heading2,
    Normal,
}

impl ParaStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Title => "Title",
            Self::Subtitle => "Subtitle",
            Self::Heading1 => "Heading 1",
            Self::Heading2 => "Heading 2",
            Self::Normal => "Normal",
        }
    }

    pub fn default_size_pt(self) -> f32 {
        match self {
            Self::Title => 24.0,
            Self::Subtitle => 14.0,
            Self::Heading1 => 18.0,
            Self::Heading2 => 14.5,
            Self::Normal => 11.5,
        }
    }

    pub fn is_heading(self) -> bool {
        matches!(self, Self::Title | Self::Heading1 | Self::Heading2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListKind {
    None,
    Bullet,
    Numbered,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paragraph {
    pub text: String,
    pub style: ParaStyle,
    pub align: Align,
    pub list: ListKind,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Default for Paragraph {
    fn default() -> Self {
        Self {
            text: String::new(),
            style: ParaStyle::Normal,
            align: Align::Left,
            list: ListKind::None,
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

impl Paragraph {
    pub fn new(text: impl Into<String>, style: ParaStyle) -> Self {
        let bold = matches!(style, ParaStyle::Title | ParaStyle::Heading1 | ParaStyle::Heading2);
        Self {
            text: text.into(),
            style,
            bold,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub name: String,
    pub paragraphs: Vec<Paragraph>,
    pub active_para: usize,
    #[serde(skip)]
    pub dirty: bool,
    #[serde(skip)]
    undo_stack: Vec<Vec<Paragraph>>,
    #[serde(skip)]
    redo_stack: Vec<Vec<Paragraph>>,
}

impl Default for Document {
    fn default() -> Self {
        Self::blank()
    }
}

impl Document {
    pub fn blank() -> Self {
        Self::from_paragraphs(vec![Paragraph::new("", ParaStyle::Normal)])
    }

    pub fn from_paragraphs(mut paragraphs: Vec<Paragraph>) -> Self {
        if paragraphs.is_empty() {
            paragraphs.push(Paragraph::default());
        }
        Self {
            name: "Untitled.docx".to_owned(),
            paragraphs,
            active_para: 0,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn sample() -> Self {
        Self {
            name: "WordCraft_Lite_Guide.docx".to_owned(),
            paragraphs: vec![
                Paragraph::new("WordCraft Lite", ParaStyle::Title),
                Paragraph {
                    text: "A fast, clean-room, pure-Rust word processor.".to_owned(),
                    style: ParaStyle::Subtitle,
                    italic: true,
                    ..Paragraph::default()
                },
                Paragraph::new("1. Why a lighter edition?", ParaStyle::Heading1),
                Paragraph::new(
                    "WordCraft Lite keeps the essentials of focused writing: an A4 page canvas, live outline navigation, keyboard-first formatting, and clean .docx / Markdown / HTML support without heavy legacy bloat.",
                    ParaStyle::Normal,
                ),
                Paragraph::new("2. Core capabilities", ParaStyle::Heading1),
                Paragraph {
                    text: "Pure Rust with egui — zero JavaScript, Electron, or WebView overhead.".to_owned(),
                    list: ListKind::Bullet,
                    ..Paragraph::default()
                },
                Paragraph {
                    text: "Command-driven architecture — every UI button maps to a registered command.".to_owned(),
                    list: ListKind::Bullet,
                    ..Paragraph::default()
                },
                Paragraph {
                    text: "Open & save .docx, .md, .txt, and export printable .html.".to_owned(),
                    list: ListKind::Bullet,
                    ..Paragraph::default()
                },
                Paragraph::new("3. Keyboard shortcuts", ParaStyle::Heading2),
                Paragraph::new(
                    "Use Ctrl+B (Bold), Ctrl+I (Italic), Ctrl+U (Underline), Ctrl+Z / Ctrl+Y (Undo/Redo), and Ctrl+S (Save).",
                    ParaStyle::Normal,
                ),
            ],
            active_para: 0,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn snapshot(&mut self) {
        self.undo_stack.push(self.paragraphs.clone());
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.dirty = true;
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.paragraphs.clone());
            self.paragraphs = prev;
            if self.paragraphs.is_empty() {
                self.paragraphs.push(Paragraph::default());
            }
            self.active_para = self.active_para.min(self.paragraphs.len().saturating_sub(1));
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.paragraphs.clone());
            self.paragraphs = next;
            if self.paragraphs.is_empty() {
                self.paragraphs.push(Paragraph::default());
            }
            self.active_para = self.active_para.min(self.paragraphs.len().saturating_sub(1));
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn active_mut(&mut self) -> Option<&mut Paragraph> {
        self.paragraphs.get_mut(self.active_para)
    }

    pub fn active(&self) -> Option<&Paragraph> {
        self.paragraphs.get(self.active_para)
    }

    pub fn word_count(&self) -> usize {
        self.paragraphs
            .iter()
            .map(|p| p.text.split_whitespace().count())
            .sum()
    }

    pub fn char_count(&self) -> usize {
        self.paragraphs.iter().map(|p| p.text.chars().count()).sum()
    }

    pub fn estimated_pages(&self) -> usize {
        let words = self.word_count();
        (words / 350).saturating_add(1)
    }

    pub fn outline(&self) -> Vec<(usize, ParaStyle, &str)> {
        self.paragraphs
            .iter()
            .enumerate()
            .filter(|(_, p)| p.style.is_heading() && !p.text.trim().is_empty())
            .map(|(idx, p)| (idx, p.style, p.text.as_str()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_redo_restores_paragraphs() {
        let mut doc = Document::blank();
        doc.snapshot();
        if let Some(p) = doc.active_mut() {
            p.text = "Hello world".to_owned();
        }
        assert_eq!(doc.word_count(), 2);
        assert!(doc.undo());
        assert_eq!(doc.word_count(), 0);
        assert!(doc.redo());
        assert_eq!(doc.word_count(), 2);
    }

    #[test]
    fn outline_collects_headings_only() {
        let doc = Document::sample();
        let outline = doc.outline();
        assert!(!outline.is_empty());
        assert!(outline.iter().all(|(_, s, _)| s.is_heading()));
    }
}
