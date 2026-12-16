use crate::circuits::teleportation;
use crate::metamodel::{ForkNode, JoinNode, QuantumCircuit};
use crate::validation::CircuitValidation;

/// Mutant: forks g5 (X on q2) and g6 (Z on q2) in parallel
/// Should fail C13
pub fn build() -> QuantumCircuit {
    let mut circuit = teleportation::build();
    circuit.name = "TeleportationMutantParallelSameQubit".to_string();

    circuit.fork_nodes.clear();
    circuit.join_nodes.clear();
    circuit.flows.clear();

    circuit
        .fork_nodes
        .push(ForkNode::new("fork_corr".to_string()));
    circuit
        .join_nodes
        .push(JoinNode::new("join_corr".to_string()));

    circuit.connect_chain(&["init", "g1", "g2", "g3", "g4", "m1", "m2", "fork_corr"]);
    circuit.connect_parallel("fork_corr", "join_corr", &[&["g5"], &["g6"]]);
    circuit.connect_chain(&["join_corr", "final"]);

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
