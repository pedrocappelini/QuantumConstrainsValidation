use crate::circuits::grover;
use crate::metamodel::QuantumCircuit;
use crate::validation::CircuitValidation;

/// Mutant: adds a backward arrow from z_q1_diff to z_q0_diff, creating a cycle.
/// Should fail C14
pub fn build() -> QuantumCircuit {
    let mut circuit = grover::build();
    circuit.name = "Grover2QMutantCycle".to_string();

    //z_q0_diff -> z_q1_diff becomes z_q0_diff -> z_q1_diff -> z_q0_diff
    circuit.connect_chain(&["z_q1_diff", "z_q0_diff"]);

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
