mod cli;
mod manifest;
mod sync;
use std::process;

fn main() {
    if let Err(err) = cli::run() {
        eprintln!("sosei error: {err}");
        process::exit(1);
    }
}
