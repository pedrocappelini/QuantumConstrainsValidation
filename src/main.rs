mod circuits;
mod custom_gate_validation;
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
        "teleportation-c6" => mutants::teleportation::c6::validate_all(),
        "teleportation-c7" => mutants::teleportation::c7::validate_all(),
        "teleportation-c9" => mutants::teleportation::c9::validate_all(),
        "teleportation-c10" => mutants::teleportation::c10::validate_all(),
        "grover" => circuits::grover::validate_all(),
        "grover-mutant" => mutants::grover::grover::validate_all(),
        "qft" => circuits::qft::validate_all(),
        "qft-mutant" => mutants::qft::validate_all(),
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
    println!("teleportation-c6");
    println!("teleportation-c7");
    println!("teleportation-c9");
    println!("teleportation-c10");
    println!("grover");
    println!("grover-mutant");
    println!("qft");
    println!("qft-mutant");
}

fn print_usage() {
    println!("Choose a circuit to validate:");
    println!("  cargo run -- list");
    println!("  cargo run -- teleportation");
    println!("  cargo run -- teleportation-c6");
    println!("  cargo run -- teleportation-c7");
    println!("  cargo run -- teleportation-c9");
    println!("  cargo run -- teleportation-c10");
    println!("  cargo run -- grover");
    println!("  cargo run -- grover-mutant");
    println!("  cargo run -- qft");
    println!("  cargo run -- qft-mutant");
}
