mod circuits;
mod custom_gate;
mod metamodel;
mod mutants;
mod validation;

use std::env;
use std::process;

fn main() {
    let mut arguments = env::args();
    arguments.next();

    let circuit_name = match arguments.next() {
        Some(name) => name,
        None => {
            print_usage();
            return;
        }
    };

    let errors = match circuit_name.as_str() {
        "teleportation" => circuits::teleportation::validate_all(),
        "telem1" => mutants::teleportation::telem1::validate_all(),

        "list" => {
            print_circuits();
            return;
        }
        _ => {
            print_usage();
            process::exit(2);
        }
    };

    if errors.is_empty() {
        println!("{}: all constraints passed", circuit_name);
    } else {
        println!("{}: {} constraint violation(s)", circuit_name, errors.len());
        for error in errors {
            println!("- {}", error);
        }
        process::exit(1);
    }
}

fn print_circuits() {
    println!("teleportation");
    println!("telem1");
}

fn print_usage() {
    println!("Choose a circuit to validate:");
    println!("  cargo run -- teleportation");
    println!("  cargo run -- telem1");
}
