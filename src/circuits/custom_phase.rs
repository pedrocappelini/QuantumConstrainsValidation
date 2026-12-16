use crate::custom_gate::{Complex, ComplexMatrix, CustomGate};
use crate::metamodel::{
    Basis, ClassicalStore, FinalNode, Flow, GateNode, GateType, InitialNode, MeasureNode,
    QuantumCircuit, Qubit, QubitKind,
};
use crate::validation::CircuitValidation;

pub fn build() -> QuantumCircuit {
    let mut circuit = QuantumCircuit::new(
        "CustomPhaseS".to_string(),
        1,
        true,
        vec![Qubit::new("q0".to_string(), 0, QubitKind::Data)],
        InitialNode::new("init".to_string()),
        FinalNode::new("final".to_string()),
    );
    circuit
        .classical_stores
        .push(ClassicalStore::new("c0".to_string()));

    let h_before = GateNode::new("h_before".to_string(), GateType::H, vec!["q0".to_string()]);
    let mut phase_s = GateNode::new(
        "phase_s".to_string(),
        GateType::Custom,
        vec!["q0".to_string()],
    );
    phase_s.custom_gate = Some(CustomGate::new(
        "S".to_string(),
        1,
        ComplexMatrix::new(vec![
            vec![Complex::one(), Complex::zero()],
            vec![
                Complex::zero(),
                Complex::from_polar(1.0, std::f64::consts::FRAC_PI_2),
            ],
        ])
        .expect("the S gate matrix is square"),
    ));
    let h_after = GateNode::new("h_after".to_string(), GateType::H, vec!["q0".to_string()]);

    circuit.gates.extend([h_before, phase_s, h_after]);
    circuit.measures.push(MeasureNode::new(
        "measure_q0".to_string(),
        "q0".to_string(),
        Basis::Z,
        "c0".to_string(),
    ));

    let node_ids = [
        "init",
        "h_before",
        "phase_s",
        "h_after",
        "measure_q0",
        "final",
    ];
    for pair in node_ids.windows(2) {
        circuit
            .flows
            .push(Flow::new(pair[0].to_string(), pair[1].to_string()));
    }

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
