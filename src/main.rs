use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!(
            "Usage: {} <input.csv>",
            env::args().next().unwrap_or_else(|| "program".into())
        );
        std::process::exit(1);
    }

    let filename = &args[0];
    let path = Path::new(filename);
    if !path.exists() {
        eprintln!("Error: File '{}' not found.", filename);
        std::process::exit(1);
    }
    if !path.is_file() {
        eprintln!("Error: '{}' is not a file.", filename);
        std::process::exit(1);
    }

    match fs::read_to_string(path) {
        Ok(contents) => {
            println!(
                "File '{}' loaded successfully ({} bytes).",
                filename,
                contents.len()
            );
            // TODO: load and process
        }
        Err(err) => {
            eprintln!("Error reading '{}': {}", filename, err);
            std::process::exit(1);
        }
    }
}
