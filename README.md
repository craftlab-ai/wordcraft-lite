# WordCraft Lite

Lightweight, pure-Rust word processor inspired by [WordCraft](https://github.com/storytold/wordcraft) and built following the Craft `AGENTS.md` engineering guidelines.

## Highlights

- **Pure Rust (`eframe` / `egui`)** — zero JavaScript, TypeScript, Electron, or WebView.
- **Command-driven architecture** — UI actions and CLI commands share the same command registry.
- **Focused A4 writing canvas** — single-row toolbar, collapsible Outline (*Estrutura*), light/dark theme tokens, zoom, and live word/page counter.
- **Formats** — opens and saves `.docx` (OOXML), `.md` (Markdown), `.txt`, and exports printable `.html`.
- **CLI & Headless support** — `--commands` and `--convert IN OUT`.

## Quick Start

```bash
cargo run --release
```

### CLI Usage

```bash
cargo run -- --commands
cargo run -- --convert input.md output.docx
```

## License

Dual-licensed under MIT OR Apache-2.0.
