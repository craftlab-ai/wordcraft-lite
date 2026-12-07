mod cmd;
mod doc;
mod formats;
mod i18n;
mod theme;
mod ui;

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        run_cli(&args[1..]);
        return;
    }

    if let Err(err) = ui::run_gui() {
        eprintln!("Failed to launch WordCraft Lite: {err}");
        std::process::exit(1);
    }
}

fn run_cli(args: &[String]) {
    match args[0].as_str() {
        "--commands" => {
            for spec in cmd::COMMAND_CATALOG {
                println!("{:<16} {:<20} {}", spec.id, spec.label, spec.shortcut);
            }
        }
        "--convert" if args.len() == 3 => {
            let input = Path::new(&args[1]);
            let output = Path::new(&args[2]);
            match formats::load_document(input).and_then(|d| formats::save_document(&d, output)) {
                Ok(()) => println!("Converted {} -> {}", input.display(), output.display()),
                Err(err) => {
                    eprintln!("Conversion failed: {err}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            println!("WordCraft Lite — pure-Rust lightweight word processor");
            println!("Usage:");
            println!("  wordcraft-lite                  Launch GUI");
            println!("  wordcraft-lite --commands       List registered commands");
            println!("  wordcraft-lite --convert IN OUT Convert between .docx, .odt, .rtf, .tex, .pdf, .md, .txt, .html");
        }
    }
}
