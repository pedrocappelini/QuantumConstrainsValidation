use crate::circuits::grover;
use crate::metamodel::QuantumCircuit;
use crate::validation::CircuitValidation;

/// Mutant: sets oracle_cz to use q0 as both control and target.
/// Should fail C4
pub fn build() -> QuantumCircuit {
    let mut circuit = grover::build();
    circuit.name = "Grover2QMutantSelfControlledCz".to_string();

    if let Some(gate) = circuit.gates.iter_mut().find(|g| g.id == "oracle_cz") {
        gate.controls = vec!["q0".to_string()];
        gate.targets = vec!["q0".to_string()];
    }

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
