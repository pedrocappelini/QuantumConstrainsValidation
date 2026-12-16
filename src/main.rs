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
        "bv-barrier" => circuits::barrier_bv::validate_all(),
        "bv-barrier-mutant" => mutants::barrier_bv::validate_all(),
        "simple-barrier" => circuits::simple_barrier::validate_all(),
        "SBmutant1" => mutants::simple_barrier::sb_mutant1::validate_all(),
        "SBmutant2" => mutants::simple_barrier::sb_mutant2::validate_all(),
        "SBmutant3" => mutants::simple_barrier::sb_mutant3::validate_all(),
        "teleportation" => circuits::teleportation::validate_all(),
        "teleportation-c6" => mutants::teleportation::c6::validate_all(),
        "teleportation-c7" => mutants::teleportation::c7::validate_all(),
        "teleportation-c9" => mutants::teleportation::c9::validate_all(),
        "teleportation-c10" => mutants::teleportation::c10::validate_all(),
        "grover" => circuits::grover::validate_all(),
        "grover-mutant" => mutants::grover::grover::validate_all(),
        "qft" => circuits::qft::validate_all(),
        "qft-mutant" => mutants::qft::validate_all(),
        "custom-phase" => circuits::custom_phase::validate_all(),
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
    println!("bv-barrier");
    println!("bv-barrier-mutant");
    println!("simple-barrier");
    println!("SBmutant1");
    println!("SBmutant2");
    println!("SBmutant3");
    println!("teleportation");
    println!("teleportation-c6");
    println!("teleportation-c7");
    println!("teleportation-c9");
    println!("teleportation-c10");
    println!("grover");
    println!("grover-mutant");
    println!("qft");
    println!("qft-mutant");
    println!("custom-phase");
}

fn print_usage() {
    println!("Choose a circuit to validate:");
    println!("  cargo run -- list");
    println!("  cargo run -- bv-barrier");
    println!("  cargo run -- bv-barrier-mutant");
    println!("  cargo run -- simple-barrier");
    println!("  cargo run -- SBmutant1");
    println!("  cargo run -- SBmutant2");
    println!("  cargo run -- SBmutant3");
    println!("  cargo run -- teleportation");
    println!("  cargo run -- teleportation-c6");
    println!("  cargo run -- teleportation-c7");
    println!("  cargo run -- teleportation-c9");
    println!("  cargo run -- teleportation-c10");
    println!("  cargo run -- grover");
    println!("  cargo run -- grover-mutant");
    println!("  cargo run -- qft");
    println!("  cargo run -- qft-mutant");
    println!("  cargo run -- custom-phase");
}
