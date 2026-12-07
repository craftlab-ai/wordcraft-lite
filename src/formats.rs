use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::Event;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::doc::{Align, Document, ListKind, ParaStyle, Paragraph};

#[derive(Debug)]
pub enum FormatError {
    Io(std::io::Error),
    Zip(zip::result::ZipError),
    Xml(String),
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::Zip(e) => write!(f, "Archive error: {e}"),
            Self::Xml(e) => write!(f, "XML error: {e}"),
        }
    }
}

impl From<std::io::Error> for FormatError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<zip::result::ZipError> for FormatError {
    fn from(value: zip::result::ZipError) -> Self {
        Self::Zip(value)
    }
}

pub fn load_document(path: &Path) -> Result<Document, FormatError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Document")
        .to_owned();

    let mut doc = match ext.as_str() {
        "docx" => load_docx(path)?,
        "md" | "markdown" => {
            let content = std::fs::read_to_string(path)?;
            from_markdown(&content)
        }
        _ => {
            let content = std::fs::read_to_string(path)?;
            from_plain_text(&content)
        }
    };
    doc.name = name;
    doc.dirty = false;
    Ok(doc)
}

pub fn save_document(doc: &Document, path: &Path) -> Result<(), FormatError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "docx" => save_docx(doc, path),
        "md" | "markdown" => {
            std::fs::write(path, to_markdown(doc))?;
            Ok(())
        }
        "html" | "htm" => {
            std::fs::write(path, to_html(doc))?;
            Ok(())
        }
        _ => {
            std::fs::write(path, to_plain_text(doc))?;
            Ok(())
        }
    }
}

pub fn from_plain_text(input: &str) -> Document {
    let mut paragraphs: Vec<Paragraph> = input
        .lines()
        .map(|line| Paragraph::new(line, ParaStyle::Normal))
        .collect();
    if paragraphs.is_empty() {
        paragraphs.push(Paragraph::default());
    }
    Document::from_paragraphs(paragraphs)
}

pub fn to_plain_text(doc: &Document) -> String {
    doc.paragraphs
        .iter()
        .map(|p| p.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn from_markdown(input: &str) -> Document {
    let mut paragraphs = Vec::new();
    for line in input.lines() {
        let trimmed = line.trim_end();
        if let Some(rest) = trimmed.strip_prefix("# ") {
            paragraphs.push(Paragraph::new(rest, ParaStyle::Heading1));
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            paragraphs.push(Paragraph::new(rest, ParaStyle::Heading2));
        } else if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            paragraphs.push(Paragraph {
                text: rest.to_owned(),
                list: ListKind::Bullet,
                ..Paragraph::default()
            });
        } else {
            paragraphs.push(Paragraph::new(trimmed, ParaStyle::Normal));
        }
    }
    if paragraphs.is_empty() {
        paragraphs.push(Paragraph::default());
    }
    Document::from_paragraphs(paragraphs)
}

pub fn to_markdown(doc: &Document) -> String {
    let mut out = String::new();
    let mut num_idx = 0usize;
    for p in &doc.paragraphs {
        match p.list {
            ListKind::Bullet => {
                num_idx = 0;
                out.push_str("- ");
            }
            ListKind::Numbered => {
                num_idx += 1;
                out.push_str(&format!("{num_idx}. "));
            }
            ListKind::None => {
                num_idx = 0;
                match p.style {
                    ParaStyle::Title | ParaStyle::Heading1 => out.push_str("# "),
                    ParaStyle::Heading2 | ParaStyle::Subtitle => out.push_str("## "),
                    ParaStyle::Normal => {}
                }
            }
        }
        out.push_str(&p.text);
        out.push('\n');
    }
    out
}

pub fn to_html(doc: &Document) -> String {
    let mut body = String::new();
    for p in &doc.paragraphs {
        let tag = match p.style {
            ParaStyle::Title => "h1",
            ParaStyle::Subtitle => "p class=\"subtitle\"",
            ParaStyle::Heading1 => "h2",
            ParaStyle::Heading2 => "h3",
            ParaStyle::Normal => "p",
        };
        let close_tag = tag.split_whitespace().next().unwrap_or("p");
        let align = match p.align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
        };
        let escaped = escape_xml(&p.text);
        let prefix = match p.list {
            ListKind::Bullet => "• ",
            ListKind::Numbered => "▪ ",
            ListKind::None => "",
        };
        body.push_str(&format!(
            "<{tag} style=\"text-align:{align};font-weight:{};font-style:{};text-decoration:{};\">{prefix}{escaped}</{close_tag}>\n",
            if p.bold { "700" } else { "400" },
            if p.italic { "italic" } else { "normal" },
            if p.underline { "underline" } else { "none" },
        ));
    }

    format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>{}</title>\
         <style>body{{background:#f1f3f6;font-family:system-ui,sans-serif;padding:32px;}}\
         .page{{max-width:794px;min-height:1123px;margin:0 auto;background:#fff;padding:72px;box-shadow:0 4px 20px rgba(0,0,0,.08);}}\
         .subtitle{{color:#5e6776;font-size:1.1rem;}}</style></head>\
         <body><div class=\"page\">{body}</div></body></html>",
        escape_xml(&doc.name)
    )
}

fn load_docx(path: &Path) -> Result<Document, FormatError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut xml_file = archive.by_name("word/document.xml")?;
    let mut xml = String::new();
    xml_file.read_to_string(&mut xml)?;

    let mut reader = Reader::from_str(&xml);
    let mut paragraphs = Vec::new();
    let mut current_para: Option<Paragraph> = None;
    let mut in_text = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"p" => current_para = Some(Paragraph::default()),
                b"t" => in_text = true,
                _ => {}
            },
            Ok(Event::Empty(e)) => {
                if let Some(p) = current_para.as_mut() {
                    match e.local_name().as_ref() {
                        b"b" => p.bold = true,
                        b"i" => p.italic = true,
                        b"u" => p.underline = true,
                        b"pStyle" => {
                            for attr in e.attributes().flatten() {
                                if attr.key.local_name().as_ref() == b"val" {
                                    let val = String::from_utf8_lossy(&attr.value);
                                    p.style = match val.as_ref() {
                                        "Title" => ParaStyle::Title,
                                        "Subtitle" => ParaStyle::Subtitle,
                                        "Heading1" => ParaStyle::Heading1,
                                        "Heading2" => ParaStyle::Heading2,
                                        _ => ParaStyle::Normal,
                                    };
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if in_text && let Some(p) = current_para.as_mut() {
                    let text = e.decode().map_err(|err| FormatError::Xml(err.to_string()))?;
                    p.text.push_str(&text);
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                b"t" => in_text = false,
                b"p" => {
                    if let Some(p) = current_para.take() {
                        paragraphs.push(p);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(err) => return Err(FormatError::Xml(err.to_string())),
            _ => {}
        }
    }

    if paragraphs.is_empty() {
        paragraphs.push(Paragraph::default());
    }

    Ok(Document::from_paragraphs(paragraphs))
}

fn save_docx(doc: &Document, path: &Path) -> Result<(), FormatError> {
    let file = File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default();

    zip.start_file("[Content_Types].xml", opts)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#,
    )?;

    zip.start_file("_rels/.rels", opts)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#,
    )?;

    zip.start_file("word/document.xml", opts)?;
    let mut body = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );

    for p in &doc.paragraphs {
        body.push_str("<w:p><w:pPr>");
        let style_id = match p.style {
            ParaStyle::Title => "Title",
            ParaStyle::Subtitle => "Subtitle",
            ParaStyle::Heading1 => "Heading1",
            ParaStyle::Heading2 => "Heading2",
            ParaStyle::Normal => "Normal",
        };
        body.push_str(&format!("<w:pStyle w:val=\"{style_id}\"/>"));
        let jc = match p.align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
        };
        body.push_str(&format!("<w:jc w:val=\"{jc}\"/></w:pPr><w:r><w:rPr>"));
        if p.bold {
            body.push_str("<w:b/>");
        }
        if p.italic {
            body.push_str("<w:i/>");
        }
        if p.underline {
            body.push_str("<w:u w:val=\"single\"/>");
        }
        let sz = (p.style.default_size_pt() * 2.0) as u32;
        body.push_str(&format!("<w:sz w:val=\"{sz}\"/></w:rPr>"));
        body.push_str(&format!(
            "<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            escape_xml(&p.text)
        ));
    }

    body.push_str("</w:body></w:document>");
    zip.write_all(body.as_bytes())?;
    zip.finish()?;
    Ok(())
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_roundtrip_preserves_headings_and_bullets() {
        let md = "# Title\n## Sub\n- Item one\nPlain text\n";
        let doc = from_markdown(md);
        assert_eq!(doc.paragraphs.len(), 4);
        assert_eq!(doc.paragraphs[0].style, ParaStyle::Heading1);
        assert_eq!(doc.paragraphs[2].list, ListKind::Bullet);
        let back = to_markdown(&doc);
        assert_eq!(back, md);
    }

    #[test]
    fn docx_roundtrip_works() {
        let mut path = std::env::temp_dir();
        path.push("wordcraft_lite_test.docx");
        let doc = Document::sample();
        save_document(&doc, &path).expect("save docx");
        let loaded = load_document(&path).expect("load docx");
        assert_eq!(loaded.paragraphs.len(), doc.paragraphs.len());
        assert_eq!(loaded.paragraphs[0].text, "WordCraft Lite");
        let _ = std::fs::remove_file(&path);
    }
}
