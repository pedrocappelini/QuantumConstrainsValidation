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
        //teleportation
        "teleportation" => circuits::teleportation::validate_all(),
        "telem1" => mutants::teleportation::telem1::validate_all(),
        //qft
        "qft" => circuits::qft::validate_all(),
        "qftNU" => mutants::qft::qft_non_unitary::validate_all(),
        "qftAM" => mutants::qft::qft_after_measure::validate_all(),
        //grover
        "grover" => circuits::grover::validate_all(),
        "groverSC" => mutants::grover::grover_self_controlled::validate_all(),
        "groverFO" => mutants::grover::grover_fail_ordered::validate_all(),
        "groverLoop" => mutants::grover::grover_loop::validate_all(),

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
    //
    println!("qft");
    println!("qftNU");
    println!("qftAM");
    //
    println!("grover");
    println!("groverSC");
    println!("groverFO");
    println!("groverLoop");
}

fn print_usage() {
    println!("Choose a circuit to validate:");
    println!("  cargo run -- teleportation");
    println!("  cargo run -- telem1");
    //
    println!("  cargo run -- qft");
    println!("  cargo run -- qftNU");
    println!("  cargo run -- qftAM");
    //
    println!("  cargo run -- grover");
    println!("  cargo run -- groverSC");
    println!("  cargo run -- groverFO");
    println!("  cargo run -- groverLoop");
}
