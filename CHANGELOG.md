# Changelog

All notable changes to **WordCraft Lite** are documented in this file.

## [0.1.0] - 2026-12-07

### Added
- **Pure-Rust A4 Editor (`eframe` / `egui` with `glow` backend):**
  - Single-row streamlined toolbar (styles, Bold/Italic/Underline, alignment, bullet & numbered lists, paragraph controls).
  - Centered A4 paper canvas with transparent text background, zoom (`60%`–`180%`), and collapsible `Navigation` / `Estrutura` outline sidebar.
  - Light and Dark theme tokens (`src/theme.rs`).
- **Command-Driven Architecture (`src/cmd.rs`):**
  - Unified `CommandId` catalog powering both GUI shortcuts and headless CLI (`--commands`, `--convert`).
- **Multi-Format Codecs (`src/formats.rs`):**
  - Read & write `.docx` (OOXML), `.odt` (OpenDocument Text), `.rtf`, `.tex` (LaTeX), `.md` (Markdown), `.txt`.
  - Export A4 `.pdf` (pure-Rust Type1 Helvetica) and printable A4 `.html`.
- **Fluid Editing & Multi-Paragraph Selection (`src/ui.rs`):**
  - Automatic line wrapping at the A4 page margin, `Enter` paragraph split (with list continuation/exit), `Backspace` paragraph merge, and `↑`/`↓` paragraph navigation.
  - Full-document `Ctrl+A` selection and mouse-drag selection across paragraphs (`Backspace`/`Delete`, `Ctrl+C`, `Ctrl+X`, `Ctrl+Z`/`Ctrl+Y`).
- **Bilingual UI (`src/i18n.rs`):**
  - English (`EN`) as default matching WordCraft terminology, with one-click toggle to Brazilian Portuguese (`PT-BR`).
- **CraftLab AI Landing Page & CI:**
  - GitHub Pages site in `docs/` matching the CraftLab AI design system (`https://craftlab-ai.github.io/wordcraft-lite/`).
  - GitHub Actions CI running `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` (`8/8` passing).
