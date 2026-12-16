use crate::metamodel::{
    Basis, ClassicalStore, FinalNode, GateNode, InitialNode, MeasureNode, QuantumCircuit, Qubit,
    QubitKind,
};
use crate::validation::CircuitValidation;

pub fn build() -> QuantumCircuit {
    let qubits = vec![
        Qubit::new("q0".to_string(), 0, QubitKind::Data),
        Qubit::new("q1".to_string(), 1, QubitKind::Data),
    ];

    let mut circuit = QuantumCircuit::new(
        "Grover2Q".to_string(),
        2,
        true,
        qubits,
        InitialNode::new("init".to_string()),
        FinalNode::new("final".to_string()),
    );

    circuit.classical_stores.extend([
        ClassicalStore::new("c0".to_string()),
        ClassicalStore::new("c1".to_string()),
    ]);

    circuit.gates.extend([
        // Initial uniform superposition
        GateNode::h("h_q0_init", "q0"),
        GateNode::h("h_q1_init", "q1"),
        // Phase oracle marking |11>
        GateNode::cz("oracle_cz", "q0", "q1"),
        // Diffusion operator
        GateNode::h("h_q0_diff_in", "q0"),
        GateNode::h("h_q1_diff_in", "q1"),
        GateNode::z("z_q0_diff", "q0"),
        GateNode::z("z_q1_diff", "q1"),
        GateNode::cz("cz_diff", "q0", "q1"),
        GateNode::h("h_q0_diff_out", "q0"),
        GateNode::h("h_q1_diff_out", "q1"),
    ]);

    circuit.measures.extend([
        MeasureNode::new(
            "m_q0".to_string(),
            "q0".to_string(),
            Basis::Z,
            "c0".to_string(),
        ),
        MeasureNode::new(
            "m_q1".to_string(),
            "q1".to_string(),
            Basis::Z,
            "c1".to_string(),
        ),
    ]);

    circuit.connect_chain(&[
        "init",
        "h_q0_init",
        "h_q1_init",
        "oracle_cz",
        "h_q0_diff_in",
        "h_q1_diff_in",
        "z_q0_diff",
        "z_q1_diff",
        "cz_diff",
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
