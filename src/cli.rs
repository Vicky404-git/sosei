use crate::manifest;
use std::env;
use std::io;
use std::process;

pub fn run() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let command = match args.get(1) {
        Some(cmd) => cmd.as_str(),
        None => {
            print_help();
            return Ok(());
        }
    };

    match command {
        "init" => manifest::init()?,
        "sync" => println!("TODO: clone/pull repos from sosei.toml"),
        "temp" => println!("TODO: spin up isolated temp session and wipe on exit"),
        "list" => println!("TODO: List managed repositories"),
        "add" => println!("TODO: Add a repository"),
        "remove" => println!("TODO: Remove a repository"),
        "help" | "--help" | "-h" => print_help(),
        unknown => {
            eprintln!("Unknown command: '{unknown}'");
            print_help();
            process::exit(1);
        }
    }

    Ok(())
}

fn print_help() {
    println!("Sosei (創世) — Your Universe of Development");
    println!();
    println!("Usage:");
    println!("  sosei init     Create a starter sosei.toml manifest");
    println!("  sosei sync     Clone or update all repos listed in sosei.toml");
    println!("  sosei temp     Start a temporary isolated session (auto-cleans on exit)");
    println!("  sosei list     List managed repositories");
    println!("  sosei add      Add a repository");
    println!("  sosei remove   Remove a repository");
    println!("  sosei help     Show this message");
}
