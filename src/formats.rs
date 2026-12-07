use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::Event;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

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
    let ext = ext_lower(path);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Document")
        .to_owned();

    let mut doc = match ext.as_str() {
        "docx" => load_docx(path)?,
        "odt" => load_odt(path)?,
        "rtf" => from_rtf(&std::fs::read_to_string(path)?),
        "tex" | "latex" => from_latex(&std::fs::read_to_string(path)?),
        "md" | "markdown" => from_markdown(&std::fs::read_to_string(path)?),
        _ => from_plain_text(&std::fs::read_to_string(path)?),
    };
    doc.name = name;
    doc.dirty = false;
    Ok(doc)
}

pub fn save_document(doc: &Document, path: &Path) -> Result<(), FormatError> {
    match ext_lower(path).as_str() {
        "docx" => save_docx(doc, path),
        "odt" => save_odt(doc, path),
        "rtf" => Ok(std::fs::write(path, to_rtf(doc))?),
        "tex" | "latex" => Ok(std::fs::write(path, to_latex(doc))?),
        "pdf" => Ok(std::fs::write(path, to_pdf(doc))?),
        "md" | "markdown" => Ok(std::fs::write(path, to_markdown(doc))?),
        "html" | "htm" => Ok(std::fs::write(path, to_html(doc))?),
        _ => Ok(std::fs::write(path, to_plain_text(doc))?),
    }
}

fn ext_lower(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn from_plain_text(input: &str) -> Document {
    let paragraphs: Vec<Paragraph> = input
        .lines()
        .map(|line| Paragraph::new(line, ParaStyle::Normal))
        .collect();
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

pub fn from_rtf(input: &str) -> Document {
    let mut paragraphs = Vec::new();
    let mut current = String::new();
    let mut chars = input.chars().peekable();
    let mut depth = 0usize;
    let mut skip_group = false;

    while let Some(ch) = chars.next() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth <= 1 {
                    skip_group = false;
                }
            }
            '\\' if !skip_group => {
                let word = read_rtf_word(&mut chars);
                if word == "par" || word == "line" {
                    paragraphs.push(Paragraph::new(current.trim(), ParaStyle::Normal));
                    current.clear();
                } else if matches!(word.as_str(), "fonttbl" | "colortbl" | "stylesheet" | "info") {
                    skip_group = true;
                }
            }
            '\r' | '\n' => {}
            _ if !skip_group && depth <= 2 => current.push(ch),
            _ => {}
        }
    }
    if !current.trim().is_empty() {
        paragraphs.push(Paragraph::new(current.trim(), ParaStyle::Normal));
    }
    Document::from_paragraphs(paragraphs)
}

fn read_rtf_word(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut word = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_alphanumeric() || c == '-' {
            word.push(c);
            chars.next();
        } else {
            if c == ' ' {
                chars.next();
            }
            break;
        }
    }
    word
}

pub fn to_rtf(doc: &Document) -> String {
    let mut out = String::from("{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Segoe UI;}}\n");
    for p in &doc.paragraphs {
        let align = match p.align {
            Align::Left => "\\ql",
            Align::Center => "\\qc",
            Align::Right => "\\qr",
        };
        let fs = (p.style.default_size_pt() * 2.0) as u32;
        out.push_str(&format!("{align}\\fs{fs}"));
        if p.bold {
            out.push_str("\\b");
        }
        if p.italic {
            out.push_str("\\i");
        }
        if p.underline {
            out.push_str("\\ul");
        }
        out.push(' ');
        out.push_str(&escape_rtf(&p.text));
        if p.bold {
            out.push_str("\\b0");
        }
        if p.italic {
            out.push_str("\\i0");
        }
        if p.underline {
            out.push_str("\\ulnone");
        }
        out.push_str("\\par\n");
    }
    out.push('}');
    out
}

fn escape_rtf(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            c if (c as u32) < 128 => out.push(c),
            c => out.push_str(&format!("\\u{}?", c as i32)),
        }
    }
    out
}

pub fn from_latex(input: &str) -> Document {
    let mut paragraphs = Vec::new();
    for raw in input.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with('\\')
                && (line.starts_with("\\documentclass")
                    || line.starts_with("\\usepackage")
                    || line.starts_with("\\begin{")
                    || line.starts_with("\\end{"))
        {
            continue;
        }
        if let Some(inner) = extract_tex_arg(line, "\\title{") {
            paragraphs.push(Paragraph::new(inner, ParaStyle::Title));
        } else if let Some(inner) = extract_tex_arg(line, "\\section{")
            .or_else(|| extract_tex_arg(line, "\\section*{"))
        {
            paragraphs.push(Paragraph::new(inner, ParaStyle::Heading1));
        } else if let Some(inner) = extract_tex_arg(line, "\\subsection{")
            .or_else(|| extract_tex_arg(line, "\\subsection*{"))
        {
            paragraphs.push(Paragraph::new(inner, ParaStyle::Heading2));
        } else if let Some(rest) = line.strip_prefix("\\item ") {
            paragraphs.push(Paragraph {
                text: rest.to_owned(),
                list: ListKind::Bullet,
                ..Paragraph::default()
            });
        } else {
            paragraphs.push(Paragraph::new(line, ParaStyle::Normal));
        }
    }
    Document::from_paragraphs(paragraphs)
}

fn extract_tex_arg<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    line.strip_prefix(prefix)?.strip_suffix('}')
}

pub fn to_latex(doc: &Document) -> String {
    let mut out = String::from(
        "\\documentclass[11pt,a4paper]{article}\n\\usepackage[utf8]{inputenc}\n\\begin{document}\n",
    );
    let mut in_list = false;
    for p in &doc.paragraphs {
        let is_list = p.list != ListKind::None;
        if is_list && !in_list {
            out.push_str("\\begin{itemize}\n");
            in_list = true;
        } else if !is_list && in_list {
            out.push_str("\\end{itemize}\n");
            in_list = false;
        }
        let escaped = escape_latex(&p.text);
        if is_list {
            out.push_str(&format!("  \\item {escaped}\n"));
            continue;
        }
        match p.style {
            ParaStyle::Title => out.push_str(&format!("\\section*{{{escaped}}}\n")),
            ParaStyle::Heading1 => out.push_str(&format!("\\section{{{escaped}}}\n")),
            ParaStyle::Heading2 | ParaStyle::Subtitle => {
                out.push_str(&format!("\\subsection{{{escaped}}}\n"))
            }
            ParaStyle::Normal => out.push_str(&format!("{escaped}\n\n")),
        }
    }
    if in_list {
        out.push_str("\\end{itemize}\n");
    }
    out.push_str("\\end{document}\n");
    out
}

fn escape_latex(input: &str) -> String {
    input
        .replace('\\', "\\textbackslash{}")
        .replace('&', "\\&")
        .replace('%', "\\%")
        .replace('$', "\\$")
        .replace('#', "\\#")
        .replace('_', "\\_")
        .replace('{', "\\{")
        .replace('}', "\\}")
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

pub fn to_pdf(doc: &Document) -> Vec<u8> {
    let mut stream = String::from("BT\n");
    let mut y = 780.0f32;
    for p in &doc.paragraphs {
        if y < 60.0 {
            break;
        }
        let size = p.style.default_size_pt();
        let font = if p.bold { "/F2" } else { "/F1" };
        let prefix = match p.list {
            ListKind::Bullet => "* ",
            ListKind::Numbered => "- ",
            ListKind::None => "",
        };
        let line = format!("{prefix}{}", p.text);
        for wrapped in wrap_ascii_line(&line, 85) {
            if y < 60.0 {
                break;
            }
            stream.push_str(&format!(
                "{font} {size:.1} Tf 1 0 0 1 56 {y:.1} Tm ({}) Tj\n",
                escape_pdf(&wrapped)
            ));
            y -= size * 1.45;
        }
        y -= 6.0;
    }
    stream.push_str("ET\n");
    assemble_single_page_pdf(&stream)
}

fn wrap_ascii_line(text: &str, max_chars: usize) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.len() + word.len() + 1 > max_chars {
            lines.push(current);
            current = String::new();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn escape_pdf(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn assemble_single_page_pdf(stream: &str) -> Vec<u8> {
    let objs = [
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_owned(),
        "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_owned(),
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /Font << /F1 5 0 R /F2 6 0 R >> >> >>\nendobj\n".to_owned(),
        format!(
            "4 0 obj\n<< /Length {} >>\nstream\n{stream}endstream\nendobj\n",
            stream.len()
        ),
        "5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n".to_owned(),
        "6 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>\nendobj\n".to_owned(),
    ];

    let mut pdf = Vec::from(b"%PDF-1.4\n".as_slice());
    let mut offsets = Vec::with_capacity(objs.len() + 1);
    offsets.push(0usize);
    for obj in &objs {
        offsets.push(pdf.len());
        pdf.extend_from_slice(obj.as_bytes());
    }
    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

fn load_odt(path: &Path) -> Result<Document, FormatError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut xml_file = archive.by_name("content.xml")?;
    let mut xml = String::new();
    xml_file.read_to_string(&mut xml)?;

    let mut reader = Reader::from_str(&xml);
    let mut paragraphs = Vec::new();
    let mut current: Option<Paragraph> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let local = e.local_name();
                if local.as_ref() == b"h" {
                    current = Some(Paragraph::new("", ParaStyle::Heading1));
                } else if local.as_ref() == b"p" {
                    current = Some(Paragraph::default());
                }
            }
            Ok(Event::Text(e)) => {
                if let Some(p) = current.as_mut() {
                    let text = e.decode().map_err(|err| FormatError::Xml(err.to_string()))?;
                    p.text.push_str(&text);
                }
            }
            Ok(Event::End(e)) => {
                let local = e.local_name();
                if matches!(local.as_ref(), b"h" | b"p") && let Some(p) = current.take() {
                    paragraphs.push(p);
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(FormatError::Xml(err.to_string())),
            _ => {}
        }
    }

    Ok(Document::from_paragraphs(paragraphs))
}

fn save_odt(doc: &Document, path: &Path) -> Result<(), FormatError> {
    let file = File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let opts = SimpleFileOptions::default();

    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/vnd.oasis.opendocument.text")?;

    zip.start_file("META-INF/manifest.xml", opts)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">
  <manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/>
  <manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
</manifest:manifest>"#,
    )?;

    zip.start_file("content.xml", opts)?;
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.2"><office:body><office:text>"#,
    );
    for p in &doc.paragraphs {
        let escaped = escape_xml(&p.text);
        if p.style.is_heading() {
            xml.push_str(&format!("<text:h text:outline-level=\"1\">{escaped}</text:h>"));
        } else {
            xml.push_str(&format!("<text:p>{escaped}</text:p>"));
        }
    }
    xml.push_str("</office:text></office:body></office:document-content>");
    zip.write_all(xml.as_bytes())?;
    zip.finish()?;
    Ok(())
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
                    apply_docx_empty_tag(p, &e);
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

    Ok(Document::from_paragraphs(paragraphs))
}

fn apply_docx_empty_tag(p: &mut Paragraph, e: &quick_xml::events::BytesStart<'_>) {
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

    #[test]
    fn odt_roundtrip_works() {
        let mut path = std::env::temp_dir();
        path.push("wordcraft_lite_test.odt");
        let doc = Document::sample();
        save_document(&doc, &path).expect("save odt");
        let loaded = load_document(&path).expect("load odt");
        assert_eq!(loaded.paragraphs.len(), doc.paragraphs.len());
        assert_eq!(loaded.paragraphs[0].text, "WordCraft Lite");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rtf_and_latex_roundtrip_work() {
        let doc = Document::sample();
        let rtf = to_rtf(&doc);
        assert!(rtf.starts_with("{\\rtf1"));
        let from_r = from_rtf(&rtf);
        assert_eq!(from_r.paragraphs[0].text, "WordCraft Lite");

        let tex = to_latex(&doc);
        assert!(tex.contains("\\documentclass"));
        let from_t = from_latex(&tex);
        assert_eq!(from_t.paragraphs[0].text, "WordCraft Lite");
    }

    #[test]
    fn pdf_export_produces_valid_header_and_eof() {
        let doc = Document::sample();
        let pdf = to_pdf(&doc);
        assert!(pdf.starts_with(b"%PDF-1.4\n"));
        assert!(pdf.ends_with(b"%%EOF\n"));
    }
}
