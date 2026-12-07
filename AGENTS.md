# WordCraft Lite — Agent Guidelines

Follows the Craft `AGENTS.md` engineering principles (`unsafe_code = "forbid"`, pure Rust without JS/Electron/Tauri/WebView, command-driven UI, centralized theme tokens, and accessible contrast).

## Layout
- `src/doc.rs`: Document model, paragraph styles, outline, word/page metrics, undo/redo stack.
- `src/formats.rs`: `.docx` (OOXML), `.md`, `.txt`, and printable `.html` codecs.
- `src/cmd.rs`: Registered `CommandId` catalog and command execution for GUI and CLI.
- `src/theme.rs`: Light and dark `Tokens`.
- `src/i18n.rs`: Localized UI strings (`En`, `PtBr`).
- `src/ui.rs`: Native `eframe`/`egui` A4 editor.
- `src/main.rs`: GUI entry point + headless CLI (`--commands`, `--convert`).

## Checks
- `cargo fmt --all --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
