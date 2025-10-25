mod account;
mod state;
mod transaction;

use std::env;
use std::fs::File;
use std::path::Path;

use crate::state::State;
use crate::transaction::Transaction;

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

    let file = File::open(path).unwrap_or_else(|err| {
        eprintln!("Error opening '{}': {}", filename, err);
        std::process::exit(1);
    });
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(file);

    let mut transactions = Vec::new();
    for (i, result) in reader.deserialize::<Transaction>().enumerate() {
        match result {
            Ok(tx) => transactions.push(tx),
            Err(err) => {
                eprintln!("Error: malformed record on line {}: {}", i + 2, err);
                std::process::exit(1);
            }
        }
    }

    println!("Parsed {} transactions successfully.", transactions.len());
    for tx in &transactions {
        println!("{:?}", tx);
    }

    let mut state = State::new();
    state.apply_transactions(transactions);
    println!("State after transactions: {:?}", state);
}
