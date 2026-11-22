use crate::metamodel::{
    Basis, ClassicalStore, FinalNode, Flow, GateNode, GateType, InitialNode, MeasureNode,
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
        .push(crate::metamodel::ForkNode::new("fork_corr".to_string()));
    circuit
        .join_nodes
        .push(crate::metamodel::JoinNode::new("join_corr".to_string()));

    circuit
        .classical_stores
        .push(ClassicalStore::new("c0".to_string()));
    circuit
        .classical_stores
        .push(ClassicalStore::new("c1".to_string()));

    let g1 = GateNode::new("g1".to_string(), GateType::H, vec!["q1".to_string()]);

    let mut g2 = GateNode::new("g2".to_string(), GateType::Cnot, vec!["q2".to_string()]);
    g2.controls.push("q1".to_string());

    let mut g3 = GateNode::new("g3".to_string(), GateType::Cnot, vec!["q1".to_string()]);
    g3.controls.push("q0".to_string());

    let g4 = GateNode::new("g4".to_string(), GateType::H, vec!["q0".to_string()]);

    let mut g5 = GateNode::new("g5".to_string(), GateType::X, vec!["q2".to_string()]);
    g5.classical_depends_on.push("c1".to_string());

    let mut g6 = GateNode::new("g6".to_string(), GateType::Z, vec!["q2".to_string()]);
    g6.classical_depends_on.push("c0".to_string());

    circuit.gates.push(g1);
    circuit.gates.push(g2);
    circuit.gates.push(g3);
    circuit.gates.push(g4);
    circuit.gates.push(g5);
    circuit.gates.push(g6);

    circuit.measures.push(MeasureNode::new(
        "m1".to_string(),
        "q0".to_string(),
        Basis::Z,
        "c0".to_string(),
    ));
    circuit.measures.push(MeasureNode::new(
        "m2".to_string(),
        "q1".to_string(),
        Basis::Z,
        "c1".to_string(),
    ));

    circuit
        .flows
        .push(Flow::new("init".to_string(), "g1".to_string()));
    circuit
        .flows
        .push(Flow::new("g1".to_string(), "g2".to_string()));
    circuit
        .flows
        .push(Flow::new("g2".to_string(), "g3".to_string()));
    circuit
        .flows
        .push(Flow::new("g3".to_string(), "g4".to_string()));
    circuit
        .flows
        .push(Flow::new("g4".to_string(), "m1".to_string()));
    circuit
        .flows
        .push(Flow::new("m1".to_string(), "m2".to_string()));
    circuit
        .flows
        .push(Flow::new("m2".to_string(), "fork_corr".to_string()));
    circuit
        .flows
        .push(Flow::new("fork_corr".to_string(), "g5".to_string()));
    circuit
        .flows
        .push(Flow::new("fork_corr".to_string(), "g6".to_string()));
    circuit
        .flows
        .push(Flow::new("g5".to_string(), "join_corr".to_string()));
    circuit
        .flows
        .push(Flow::new("g6".to_string(), "join_corr".to_string()));
    circuit
        .flows
        .push(Flow::new("join_corr".to_string(), "final".to_string()));

    circuit
}

pub fn validate() -> Result<(), String> {
    let errors = validate_all();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors[0].clone())
    }
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    let validation = CircuitValidation::new(&circuit);
    validation.validate_all()
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn teleportation_passes_constraints() {
        assert!(validate().is_ok());
    }
}
