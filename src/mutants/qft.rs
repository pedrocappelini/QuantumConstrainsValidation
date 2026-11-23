use crate::custom_gate_validation::{Complex, ComplexMatrix, CustomGate};
use crate::metamodel::{
    Basis, ClassicalStore, FinalNode, Flow, GateNode, GateType, InitialNode, MeasureNode,
    QuantumCircuit, Qubit, QubitKind,
};
use crate::validation::CircuitValidation;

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

    circuit
        .classical_stores
        .push(ClassicalStore::new("c0".to_string()));
    circuit
        .classical_stores
        .push(ClassicalStore::new("c1".to_string()));

    let h_q0 = GateNode::new("h_q0".to_string(), GateType::H, vec!["q0".to_string()]);

    let mut cp_q1_q0 = GateNode::new(
        "cp_q1_q0".to_string(),
        GateType::Custom,
        vec!["q0".to_string()],
    );
    cp_q1_q0.controls.push("q1".to_string());
    cp_q1_q0.custom_gate = Some(CustomGate::new(
        "CP(pi/2)".to_string(),
        2,
        ComplexMatrix::new(vec![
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
                // Mutant line: this phase has magnitude 2, so the matrix is not unitary.
                Complex::new(2.0, 0.0),
            ],
        ])
        .unwrap(),
    ));

    let mut cp_q2_q0 = GateNode::new(
        "cp_q2_q0".to_string(),
        GateType::Custom,
        vec!["q0".to_string()],
    );
    cp_q2_q0.controls.push("q2".to_string());
    cp_q2_q0.custom_gate = Some(CustomGate::new(
        "CP(pi/4)".to_string(),
        2,
        ComplexMatrix::new(vec![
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
                Complex::from_polar(1.0, std::f64::consts::PI / 4.0),
            ],
        ])
        .unwrap(),
    ));

    let h_q1 = GateNode::new("h_q1".to_string(), GateType::H, vec!["q1".to_string()]);

    let mut cp_q2_q1 = GateNode::new(
        "cp_q2_q1".to_string(),
        GateType::Custom,
        vec!["q1".to_string()],
    );
    cp_q2_q1.controls.push("q2".to_string());
    cp_q2_q1.custom_gate = Some(CustomGate::new(
        "CP(pi/2)".to_string(),
        2,
        ComplexMatrix::new(vec![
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
                Complex::from_polar(1.0, std::f64::consts::PI / 2.0),
            ],
        ])
        .unwrap(),
    ));

    let h_q2 = GateNode::new("h_q2".to_string(), GateType::H, vec!["q2".to_string()]);
    let swap_q0_q2 = GateNode::new(
        "swap_q0_q2".to_string(),
        GateType::Swap,
        vec!["q0".to_string(), "q2".to_string()],
    );

    circuit.gates.push(h_q0);
    circuit.gates.push(cp_q1_q0);
    circuit.gates.push(cp_q2_q0);
    circuit.gates.push(h_q1);
    circuit.gates.push(cp_q2_q1);
    circuit.gates.push(h_q2);
    circuit.gates.push(swap_q0_q2);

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
        .push(Flow::new("init".to_string(), "h_q0".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q0".to_string(), "cp_q1_q0".to_string()));
    circuit
        .flows
        .push(Flow::new("cp_q1_q0".to_string(), "cp_q2_q0".to_string()));
    circuit
        .flows
        .push(Flow::new("cp_q2_q0".to_string(), "h_q1".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q1".to_string(), "cp_q2_q1".to_string()));
    circuit
        .flows
        .push(Flow::new("cp_q2_q1".to_string(), "h_q2".to_string()));
    circuit
        .flows
        .push(Flow::new("h_q2".to_string(), "swap_q0_q2".to_string()));
    circuit
        .flows
        .push(Flow::new("swap_q0_q2".to_string(), "m_q0".to_string()));
    circuit
        .flows
        .push(Flow::new("m_q0".to_string(), "m_q1".to_string()));
    circuit
        .flows
        .push(Flow::new("m_q1".to_string(), "final".to_string()));

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
