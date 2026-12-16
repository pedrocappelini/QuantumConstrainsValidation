use crate::circuits::qft;
use crate::metamodel::QuantumCircuit;
use crate::validation::CircuitValidation;

/// Mutant: moves swap_q0_q2 after m_q0.
/// Should fail C9 (a gate cannot operate on a qubit after its measurement).
pub fn build() -> QuantumCircuit {
    let mut circuit = qft::build();
    circuit.name = "QFT3MutantGateAfterMeasure".to_string();

    circuit.flows.clear();
    circuit.connect_chain(&[
        "init",
        "h_q0",
        "cp_q1_q0",
        "cp_q2_q0",
        "h_q1",
        "cp_q2_q1",
        "h_q2",
        "m_q0",
        "swap_q0_q2",
        "m_q1",
        "final",
    ]);

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
