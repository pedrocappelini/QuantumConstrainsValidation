use crate::circuits::grover;
use crate::metamodel::{ForkNode, JoinNode, QuantumCircuit};
use crate::validation::CircuitValidation;

/// Mutant: runs z_q1_diff (on q1) in parallel with cz_diff (control q0, target q1).
/// Should fail C13
pub fn build() -> QuantumCircuit {
    let mut circuit = grover::build();
    circuit.name = "Grover2QMutantParallelCzConflict".to_string();

    circuit.flows.clear();
    circuit
        .fork_nodes
        .push(ForkNode::new("fork_diff".to_string()));
    circuit
        .join_nodes
        .push(JoinNode::new("join_diff".to_string()));

    circuit.connect_chain(&[
        "init",
        "h_q0_init",
        "h_q1_init",
        "oracle_cz",
        "h_q0_diff_in",
        "h_q1_diff_in",
        "z_q0_diff",
        "fork_diff",
    ]);
    circuit.connect_parallel("fork_diff", "join_diff", &[&["z_q1_diff"], &["cz_diff"]]);
    circuit.connect_chain(&[
        "join_diff",
        "h_q0_diff_out",
        "h_q1_diff_out",
        "m_q0",
        "m_q1",
        "final",
    ]);

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
