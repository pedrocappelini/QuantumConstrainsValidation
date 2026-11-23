use crate::metamodel::{
    Basis, ClassicalStore, FinalNode, Flow, GateNode, GateType, InitialNode, MeasureNode,
    QuantumCircuit, Qubit, QubitKind,
};
use crate::validation::CircuitValidation;

pub fn build() -> QuantumCircuit {
    let qubits = vec![
        Qubit::new("q0".to_string(), 0, QubitKind::Data),
        Qubit::new("q1".to_string(), 1, QubitKind::Data),
    ];

    let mut circuit = QuantumCircuit::new(
        "Grover2Q_Mutant_C9".to_string(),
        2,
        true,
        qubits,
        InitialNode::new("init".to_string()),
        FinalNode::new("final".to_string()),
    );

    circuit
        .classical_stores
        .push(ClassicalStore::new("c0".to_string()));
    circuit
        .classical_stores
        .push(ClassicalStore::new("c1".to_string()));

    let h_q0_init = GateNode::new("h_q0_init".to_string(), GateType::H, vec!["q0".to_string()]);
    let h_q1_init = GateNode::new("h_q1_init".to_string(), GateType::H, vec!["q1".to_string()]);
    let mut oracle_cz = GateNode::new(
        "oracle_cz".to_string(),
        GateType::Cz,
        vec!["q1".to_string()],
    );
    oracle_cz.controls.push("q0".to_string());
    let h_q0_diff_in = GateNode::new(
        "h_q0_diff_in".to_string(),
        GateType::H,
        vec!["q0".to_string()],
    );
    let h_q1_diff_in = GateNode::new(
        "h_q1_diff_in".to_string(),
        GateType::H,
        vec!["q1".to_string()],
    );
    let z_q0_diff = GateNode::new("z_q0_diff".to_string(), GateType::Z, vec!["q0".to_string()]);
    let z_q1_diff = GateNode::new("z_q1_diff".to_string(), GateType::Z, vec!["q1".to_string()]);
    let mut cz_diff = GateNode::new("cz_diff".to_string(), GateType::Cz, vec!["q1".to_string()]);
    cz_diff.controls.push("q0".to_string());
    let h_q0_diff_out = GateNode::new(
        "h_q0_diff_out".to_string(),
        GateType::H,
        vec!["q0".to_string()],
    );
    let h_q1_diff_out = GateNode::new(
        "h_q1_diff_out".to_string(),
        GateType::H,
        vec!["q1".to_string()],
    );

    circuit.gates.push(h_q0_init);
    circuit.gates.push(h_q1_init);
    circuit.gates.push(oracle_cz);
    circuit.gates.push(h_q0_diff_in);
    circuit.gates.push(h_q1_diff_in);
    circuit.gates.push(z_q0_diff);
    circuit.gates.push(z_q1_diff);
    circuit.gates.push(cz_diff);
    circuit.gates.push(h_q0_diff_out);
    circuit.gates.push(h_q1_diff_out);

    circuit.measures.push(MeasureNode::new(
        "m_q0".to_string(),
        "q0".to_string(),
        Basis::Z,
        "c0".to_string(),
    ));
    circuit.measures.push(MeasureNode::new(
        "m_q1".to_string(),
        "q1".to_string(),
        Basis::Z,
        "c1".to_string(),
    ));

    circuit
        .flows
        .push(Flow::new("init".to_string(), "h_q0_init".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q0_init".to_string(), "h_q1_init".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q1_init".to_string(), "oracle_cz".to_string()));
    circuit.flows.push(Flow::new(
        "oracle_cz".to_string(),
        "h_q0_diff_in".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "h_q0_diff_in".to_string(),
        "h_q1_diff_in".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "h_q1_diff_in".to_string(),
        "z_q0_diff".to_string(),
    ));
    circuit
        .flows
        .push(Flow::new("z_q0_diff".to_string(), "z_q1_diff".to_string()));
    circuit
        .flows
        .push(Flow::new("z_q1_diff".to_string(), "cz_diff".to_string()));
    circuit.flows.push(Flow::new(
        "cz_diff".to_string(),
        "h_q1_diff_out".to_string(),
    ));

    // Mutant line: q0 is measured, then h_q0_diff_out uses q0 afterwards.
    circuit
        .flows
        .push(Flow::new("h_q1_diff_out".to_string(), "m_q0".to_string()));
    circuit
        .flows
        .push(Flow::new("m_q0".to_string(), "h_q0_diff_out".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q0_diff_out".to_string(), "m_q1".to_string()));
    circuit
        .flows
        .push(Flow::new("m_q1".to_string(), "final".to_string()));

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
