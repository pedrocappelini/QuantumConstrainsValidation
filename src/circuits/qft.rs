use std::f64::consts::PI;

use crate::custom_gate::{Complex, ComplexMatrix, CustomGate};
use crate::metamodel::{
    Basis, ClassicalStore, FinalNode, GateNode, GateType, InitialNode, MeasureNode, QuantumCircuit,
    Qubit, QubitKind,
};
use crate::validation::CircuitValidation;

fn cp_gate(id: &str, control: &str, target: &str, label: &str, angle: f64) -> GateNode {
    let matrix = ComplexMatrix::new(vec![
        vec![
            Complex::one(),
            Complex::zero(),
            Complex::zero(),
            Complex::zero(),
        ],
        vec![
            Complex::zero(),
            Complex::one(),
            Complex::zero(),
            Complex::zero(),
        ],
        vec![
            Complex::zero(),
            Complex::zero(),
            Complex::one(),
            Complex::zero(),
        ],
        vec![
            Complex::zero(),
            Complex::zero(),
            Complex::zero(),
            Complex::from_polar(1.0, angle),
        ],
    ])
    .unwrap();

    let mut gate = GateNode::new(id.to_string(), GateType::Custom, vec![target.to_string()]);
    gate.controls.push(control.to_string());
    gate.custom_gate = Some(CustomGate::new(label.to_string(), 2, matrix));
    gate
}

pub fn build() -> QuantumCircuit {
    let qubits = vec![
        Qubit::new("q0".to_string(), 0, QubitKind::Data),
        Qubit::new("q1".to_string(), 1, QubitKind::Data),
        Qubit::new("q2".to_string(), 2, QubitKind::Data),
    ];

    let mut circuit = QuantumCircuit::new(
        "QFT3".to_string(),
        3,
        false,
        qubits,
        InitialNode::new("init".to_string()),
        FinalNode::new("final".to_string()),
    );

    circuit.classical_stores.extend([
        ClassicalStore::new("c0".to_string()),
        ClassicalStore::new("c1".to_string()),
    ]);

    circuit.gates.extend([
        GateNode::h("h_q0", "q0"),
        cp_gate("cp_q1_q0", "q1", "q0", "CP(pi/2)", PI / 2.0),
        cp_gate("cp_q2_q0", "q2", "q0", "CP(pi/4)", PI / 4.0),
        GateNode::h("h_q1", "q1"),
        cp_gate("cp_q2_q1", "q2", "q1", "CP(pi/2)", PI / 2.0),
        GateNode::h("h_q2", "q2"),
        GateNode::swap("swap_q0_q2", "q0", "q2"),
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
        "h_q0",
        "cp_q1_q0",
        "cp_q2_q0",
        "h_q1",
        "cp_q2_q1",
        "h_q2",
        "swap_q0_q2",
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
