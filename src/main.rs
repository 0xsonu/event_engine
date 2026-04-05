use std::{env, process};

use event_engine::{compressed, uncompressed};

fn main() -> std::io::Result<()> {
    let mut use_compressed = false;

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--compressed" | "-c" => use_compressed = true,
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            _ => {
                eprintln!("Unknown Arguments: {}", arg);
                print_help();
                process::exit(1);
            }
        }
    }
    if use_compressed {
        println!("Running compressed pipeline...");
        compressed::run()?
    } else {
        println!("Running uncompressed pipeline...");
        uncompressed::run()?
    };

    Ok(())
}
fn print_help() {
    println!(
        r#"Usage: cargo run --release [OPTIONS]

Options:
    --compressed     Run compressed (gzip) pipeline
    -h, --help       Show this help message

Default behavior runs uncompressed pipeline."#
    );
}
