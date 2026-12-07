<p align="center">
  <a href="https://craftlab-ai.github.io/wordcraft-lite/">
    <img src="docs/assets/preview.jpg" alt="WordCraft Lite — Lightweight Pure-Rust Word Processor" width="100%">
  </a>
</p>

<h1 align="center">WordCraft Lite</h1>

<p align="center">
  <b>A fast, ultra-lightweight, open-source word processor in pure Rust — inspired by <a href="https://github.com/storytold/wordcraft">WordCraft</a>.</b>
</p>

<p align="center">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-C8F542?style=flat-square&logo=rust&logoColor=0A0A0B">
  <img alt="GUI: egui / eframe" src="https://img.shields.io/badge/UI-egui%20%2F%20eframe-191B20?style=flat-square">
  <img alt="Formats: DOCX · ODT · RTF · TEX · PDF · MD · HTML" src="https://img.shields.io/badge/formats-.docx%20%C2%B7%20.odt%20%C2%B7%20.rtf%20%C2%B7%20.tex%20%C2%B7%20.pdf%20%C2%B7%20.md-191B20?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-2b47b5?style=flat-square">
  <a href="https://craftlab-ai.github.io/wordcraft-lite/"><img alt="Landing Page" src="https://img.shields.io/badge/CraftLab%20AI-Landing%20Page-C8F542?style=flat-square"></a>
</p>

---

## 60s Promo Video

<p align="center">
  <a href="https://craftlab-ai.github.io/wordcraft-lite/#demo">
    <img src="docs/assets/promo.gif" alt="WordCraft Lite 60s Promo Video" width="300">
  </a>
  <br>
  <sub><b>Click to watch the full 60s narrated video with audio</b> on the <a href="https://craftlab-ai.github.io/wordcraft-lite/#demo">Landing Page</a> or <a href="docs/assets/promo.mp4">download promo.mp4</a>.</sub>
</p>

---

## Why WordCraft Lite?

[WordCraft](https://github.com/storytold/wordcraft) is an ambitious pure-Rust word processor targeting full Microsoft Word parity across 17+ crates. **WordCraft Lite** distills that same engineering philosophy (pure Rust, `egui`, command-driven state, `unsafe_code = "forbid"`, theme tokens) into a **single-crate, minimal, fast-compiling desktop & CLI word processor** for everyday writing.

| Feature | WordCraft (Full) | WordCraft Lite |
|---|---|---|
| **Architecture** | 17+ workspace crates | **1 single Rust crate** (7 source files) |
| **UI Engine** | Pure Rust (`egui` / `eframe`) | **Pure Rust (`egui` / `eframe`)** |
| **JS / Electron / WebView** | None | **None** |
| **Formats** | `.docx`, `.doc`, `.odt`, `.rtf`, `.tex`, `.pdf` | **`.docx`, `.odt`, `.rtf`, `.tex`, `.pdf` (export), `.md`, `.html`, `.txt`** |
| **Editing** | Full ribbon, Track Changes, Mail Merge, Zotero | **Single-row toolbar, A4 canvas, Outline, Undo/Redo** |
| **Automation / CLI** | `wordcraft-cli` + MCP server | **`--commands` & `--convert` headless CLI** |
| **Safety** | `unsafe_code = "forbid"` | **`unsafe_code = "forbid"` + strict Clippy** |

---

## Features

- **Focused A4 Page Canvas:** Centered A4 sheet with subtle drop shadow, adjustable zoom (`60%`–`180%`), and Light/Dark theme tokens.
- **Streamlined Single-Row Toolbar:** Style selector (`Title`, `Subtitle`, `Heading 1`, `Heading 2`, `Normal`), Bold (`Ctrl+B`), Italic (`Ctrl+I`), Underline (`Ctrl+U`), Alignment, Bullet & Numbered Lists.
- **Collapsible Outline (*Estrutura*):** Live heading tree to jump across sections instantly.
- **Command-Driven Core:** Every UI action routes through `cmd::execute(...)`, keeping GUI and CLI behavior unified.
- **Zero-Bloat Multi-Format Support:** Reads and writes `.docx` (OOXML), `.odt` (OpenDocument), `.rtf`, `.tex` (LaTeX), `.md`, `.txt`, plus exports A4 `.pdf` and printable `.html` with **zero extra dependencies**.
- **Bilingual UI:** Instant toggle between `PT-BR` and `EN`.

---

## Quick Start

```bash
git clone https://github.com/craftlab-ai/wordcraft-lite.git
cd wordcraft-lite
cargo run --release
```

### Headless CLI

```bash
# List all registered commands
cargo run -- --commands

# Convert between .docx, .md, .txt, and .html
cargo run -- --convert README.md output.docx
```

---

## Project Structure

```text
wordcraft-lite/
├── .github/workflows/ci.yml   # fmt, clippy (-D warnings), test
├── docs/                      # CraftLab AI landing page (GitHub Pages)
├── src/
│   ├── main.rs                # GUI entry point + headless CLI
│   ├── doc.rs                 # Document model, outline, undo/redo
│   ├── formats.rs             # .docx (OOXML), .md, .txt, .html codecs
│   ├── cmd.rs                 # Registered CommandId catalog & executor
│   ├── theme.rs               # Light & Dark color tokens
│   ├── i18n.rs                # PT-BR & EN string tables
│   └── ui.rs                  # Native egui/eframe A4 editor
├── AGENTS.md                  # Craft engineering rules
└── Cargo.toml                 # Single-crate manifest (unsafe_code = forbid)
```

---

## Part of CraftLab AI

- **Landing Page:** https://craftlab-ai.github.io/wordcraft-lite/
- **CraftLab AI Portal:** https://craftlab-ai.github.io/
- **Changelog & Releases:** [CHANGELOG.md](CHANGELOG.md) · [v0.1.0](https://github.com/craftlab-ai/wordcraft-lite/releases/tag/v0.1.0)
- **Inspired by:** https://github.com/storytold/wordcraft

## License

MIT OR Apache-2.0
