// One-qubit barrier example: prepare, mark a boundary, then measure.
// q0: |0> -- H -- Barrier -- M -> c0
use crate::metamodel::{
    BarrierNode, Basis, ClassicalStore, FinalNode, Flow, GateNode, GateType, InitialNode,
    MeasureNode, QuantumCircuit, Qubit, QubitKind,
};
use crate::validation::CircuitValidation;

pub fn build() -> QuantumCircuit {
    let qubits = vec![Qubit::new("q0".to_string(), 0, QubitKind::Data)];

    let mut circuit = QuantumCircuit::new(
        "SimpleBarrier".to_string(),
        1,
        true,
        qubits,
        InitialNode::new("init".to_string()),
        FinalNode::new("final".to_string()),
    );

    circuit
        .classical_stores
        .push(ClassicalStore::new("c0".to_string()));

    let h_q0 = GateNode::new("h_q0".to_string(), GateType::H, vec!["q0".to_string()]);
    circuit.gates.push(h_q0);

    let barrier_qubits = vec!["q0".to_string(), "q0".to_string()];
    circuit
        .barriers
        .push(BarrierNode::new("barrier_q0".to_string(), barrier_qubits));

    circuit.measures.push(MeasureNode::new(
        "measure_q0".to_string(),
        "q0".to_string(),
        Basis::Z,
        "c0".to_string(),
    ));

    circuit
        .flows
        .push(Flow::new("init".to_string(), "h_q0".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q0".to_string(), "barrier_q0".to_string()));
    circuit.flows.push(Flow::new(
        "barrier_q0".to_string(),
        "measure_q0".to_string(),
    ));
    circuit
        .flows
        .push(Flow::new("measure_q0".to_string(), "final".to_string()));

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
