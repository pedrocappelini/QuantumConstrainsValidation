// Bernstein-Vazirani with hidden string 101.
// B1 and B2 cover all four qubits; B3 covers only the measured data qubits.
//
// q0      |0> -- H -- B1 -- CNOT control -- B2 -- H -- B3 -- M -> c0
// q1      |0> -- H -- B1 --    (none)    -- B2 -- H -- B3 -- M -> c1
// q2      |0> -- H -- B1 -- CNOT control -- B2 -- H -- B3 -- M -> c2
// ancilla |0> -- X -- H -- B1 -- CNOT target x2 -- B2
//
// The oracle is CNOT(q0 -> ancilla), then CNOT(q2 -> ancilla).
// H gates on q0/q1/q2 after the oracle decode the hidden bits.
use crate::metamodel::{
    BarrierNode, Basis, ClassicalStore, FinalNode, Flow, GateNode, GateType, InitialNode,
    MeasureNode, QuantumCircuit, Qubit, QubitKind,
};
use crate::validation::CircuitValidation;

pub fn build() -> QuantumCircuit {
    let qubits = vec![
        Qubit::new("q0".to_string(), 0, QubitKind::Data),
        Qubit::new("q1".to_string(), 1, QubitKind::Data),
        Qubit::new("q2".to_string(), 2, QubitKind::Data),
        Qubit::new("ancilla".to_string(), 3, QubitKind::Ancila),
    ];

    let mut circuit = QuantumCircuit::new(
        "BernsteinVazirani101WithBarriers".to_string(),
        4,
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
    circuit
        .classical_stores
        .push(ClassicalStore::new("c2".to_string()));

    let h_q0_prep = GateNode::new("h_q0_prep".to_string(), GateType::H, vec!["q0".to_string()]);
    let h_q1_prep = GateNode::new("h_q1_prep".to_string(), GateType::H, vec!["q1".to_string()]);
    let h_q2_prep = GateNode::new("h_q2_prep".to_string(), GateType::H, vec!["q2".to_string()]);
    let x_ancilla = GateNode::new(
        "x_ancilla".to_string(),
        GateType::X,
        vec!["ancilla".to_string()],
    );
    let h_ancilla = GateNode::new(
        "h_ancilla".to_string(),
        GateType::H,
        vec!["ancilla".to_string()],
    );

    let mut oracle_cnot_q0 = GateNode::new(
        "oracle_cnot_q0".to_string(),
        GateType::Cnot,
        vec!["ancilla".to_string()],
    );
    oracle_cnot_q0.controls.push("q0".to_string());
    let mut oracle_cnot_q2 = GateNode::new(
        "oracle_cnot_q2".to_string(),
        GateType::Cnot,
        vec!["ancilla".to_string()],
    );
    oracle_cnot_q2.controls.push("q2".to_string());

    let h_q0_decode = GateNode::new(
        "h_q0_decode".to_string(),
        GateType::H,
        vec!["q0".to_string()],
    );
    let h_q1_decode = GateNode::new(
        "h_q1_decode".to_string(),
        GateType::H,
        vec!["q1".to_string()],
    );
    let h_q2_decode = GateNode::new(
        "h_q2_decode".to_string(),
        GateType::H,
        vec!["q2".to_string()],
    );

    circuit.gates.push(h_q0_prep);
    circuit.gates.push(h_q1_prep);
    circuit.gates.push(h_q2_prep);
    circuit.gates.push(x_ancilla);
    circuit.gates.push(h_ancilla);
    circuit.gates.push(oracle_cnot_q0);
    circuit.gates.push(oracle_cnot_q2);
    circuit.gates.push(h_q0_decode);
    circuit.gates.push(h_q1_decode);
    circuit.gates.push(h_q2_decode);

    circuit.barriers.push(BarrierNode::new(
        "barrier_before_oracle".to_string(),
        vec![
            "q0".to_string(),
            "q1".to_string(),
            "q2".to_string(),
            "ancilla".to_string(),
        ],
    ));
    circuit.barriers.push(BarrierNode::new(
        "barrier_after_oracle".to_string(),
        vec![
            "q0".to_string(),
            "q1".to_string(),
            "q2".to_string(),
            "ancilla".to_string(),
        ],
    ));
    circuit.barriers.push(BarrierNode::new(
        "barrier_before_measurement".to_string(),
        vec!["q0".to_string(), "q1".to_string(), "q2".to_string()],
    ));

    circuit.measures.push(MeasureNode::new(
        "measure_q0".to_string(),
        "q0".to_string(),
        Basis::Z,
        "c0".to_string(),
    ));
    circuit.measures.push(MeasureNode::new(
        "measure_q1".to_string(),
        "q1".to_string(),
        Basis::Z,
        "c1".to_string(),
    ));
    circuit.measures.push(MeasureNode::new(
        "measure_q2".to_string(),
        "q2".to_string(),
        Basis::Z,
        "c2".to_string(),
    ));

    circuit
        .flows
        .push(Flow::new("init".to_string(), "h_q0_prep".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q0_prep".to_string(), "h_q1_prep".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q1_prep".to_string(), "h_q2_prep".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q2_prep".to_string(), "x_ancilla".to_string()));
    circuit
        .flows
        .push(Flow::new("x_ancilla".to_string(), "h_ancilla".to_string()));
    circuit.flows.push(Flow::new(
        "h_ancilla".to_string(),
        "barrier_before_oracle".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "barrier_before_oracle".to_string(),
        "oracle_cnot_q0".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "oracle_cnot_q0".to_string(),
        "oracle_cnot_q2".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "oracle_cnot_q2".to_string(),
        "barrier_after_oracle".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "barrier_after_oracle".to_string(),
        "h_q0_decode".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "h_q0_decode".to_string(),
        "h_q1_decode".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "h_q1_decode".to_string(),
        "h_q2_decode".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "h_q2_decode".to_string(),
        "barrier_before_measurement".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "barrier_before_measurement".to_string(),
        "measure_q0".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "measure_q0".to_string(),
        "measure_q1".to_string(),
    ));
    circuit.flows.push(Flow::new(
        "measure_q1".to_string(),
        "measure_q2".to_string(),
    ));
    circuit
        .flows
        .push(Flow::new("measure_q2".to_string(), "final".to_string()));

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
