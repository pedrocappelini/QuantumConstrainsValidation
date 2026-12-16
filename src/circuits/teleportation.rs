use crate::metamodel::{
    Basis, ClassicalStore, FinalNode, ForkNode, GateNode, InitialNode, JoinNode, MeasureNode,
    QuantumCircuit, Qubit, QubitKind,
};
use crate::validation::CircuitValidation;

pub fn build() -> QuantumCircuit {
    let qubits = vec![
        Qubit::new("q0".to_string(), 0, QubitKind::Data),
        Qubit::new("q1".to_string(), 1, QubitKind::Ancila),
        Qubit::new("q2".to_string(), 2, QubitKind::Data),
    ];

    let mut circuit = QuantumCircuit::new(
        "Teleportation".to_string(),
        3,
        true,
        qubits,
        InitialNode::new("init".to_string()),
        FinalNode::new("final".to_string()),
    );

    circuit
        .fork_nodes
        .push(ForkNode::new("fork_meas".to_string()));
    circuit
        .join_nodes
        .push(JoinNode::new("join_meas".to_string()));

    circuit
        .classical_stores
        .push(ClassicalStore::new("c0".to_string()));
    circuit
        .classical_stores
        .push(ClassicalStore::new("c1".to_string()));

    circuit.gates.extend([
        // bell-pair preparation on q1 and q2
        GateNode::h("g1", "q1"),
        GateNode::cnot("g2", "q1", "q2"),
        // bell-basis interaction between q0 and q1
        GateNode::cnot("g3", "q0", "q1"),
        GateNode::h("g4", "q0"),
        // conditional corrections on q2
        GateNode::x("g5", "q2").with_classical_dep("c1"),
        GateNode::z("g6", "q2").with_classical_dep("c0"),
    ]);

    circuit.measures.extend([
        MeasureNode::new(
            "m1".to_string(),
            "q0".to_string(),
            Basis::Z,
            "c0".to_string(),
        ),
        MeasureNode::new(
            "m2".to_string(),
            "q1".to_string(),
            Basis::Z,
            "c1".to_string(),
        ),
    ]);

    // Parallel measurements on disjoint qubits (q0, q1), sequential corrections on q2
    circuit.connect_chain(&["init", "g1", "g2", "g3", "g4", "fork_meas"]);
    circuit.connect_parallel("fork_meas", "join_meas", &[&["m1"], &["m2"]]);
    circuit.connect_chain(&["join_meas", "g5", "g6", "final"]);

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
