use crate::circuits::qft;
use crate::custom_gate::Complex;
use crate::metamodel::QuantumCircuit;
use crate::validation::CircuitValidation;

pub fn build() -> QuantumCircuit {
    let mut circuit = qft::build();
    circuit.name = "QFT3MutantNonUnitary".to_string();

    if let Some(gate) = circuit.gates.iter_mut().find(|g| g.id == "cp_q1_q0") {
        if let Some(custom) = gate.custom_gate.as_mut() {
            custom.matrix.values[3][3] = Complex::new(2.0, 0.0);
        }
    }

    circuit
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    CircuitValidation::new(&circuit).validate_all()
}
