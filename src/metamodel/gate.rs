use crate::custom_gate::CustomGate;
use crate::metamodel::GateType;

pub struct GateNode {
    pub id: String,
    pub gate_type: GateType,
    pub targets: Vec<String>,
    pub controls: Vec<String>,
    pub classical_depends_on: Vec<String>,
    pub phase_exact: bool,
    pub custom_gate: Option<CustomGate>,
}

impl GateNode {
    pub fn new(id: String, gate_type: GateType, targets: Vec<String>) -> Self {
        Self {
            id,
            gate_type,
            targets,
            controls: Vec::new(),
            classical_depends_on: Vec::new(),
            phase_exact: true,
            custom_gate: None,
        }
    }

    // Single-qubit gate constructors
    pub fn h(id: &str, target: &str) -> Self {
        Self::new(id.to_string(), GateType::H, vec![target.to_string()])
    }

    pub fn x(id: &str, target: &str) -> Self {
        Self::new(id.to_string(), GateType::X, vec![target.to_string()])
    }

    pub fn y(id: &str, target: &str) -> Self {
        Self::new(id.to_string(), GateType::Y, vec![target.to_string()])
    }

    pub fn z(id: &str, target: &str) -> Self {
        Self::new(id.to_string(), GateType::Z, vec![target.to_string()])
    }

    // Two-qubit gate constructors
    pub fn cnot(id: &str, control: &str, target: &str) -> Self {
        let mut gate = Self::new(id.to_string(), GateType::Cnot, vec![target.to_string()]);
        gate.controls.push(control.to_string());
        gate
    }

    pub fn cz(id: &str, control: &str, target: &str) -> Self {
        let mut gate = Self::new(id.to_string(), GateType::Cz, vec![target.to_string()]);
        gate.controls.push(control.to_string());
        gate
    }

    pub fn swap(id: &str, target1: &str, target2: &str) -> Self {
        Self::new(
            id.to_string(),
            GateType::Swap,
            vec![target1.to_string(), target2.to_string()],
        )
    }

    pub fn with_classical_dep(mut self, store: &str) -> Self {
        self.classical_depends_on.push(store.to_string());
        self
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.targets.len() + self.controls.len() < 1 {
            return Err(format!(
                "C3 Violation: gate '{}' must reference a qubit",
                self.id
            ));
        }

        match self.gate_type {
            GateType::H | GateType::X | GateType::Y | GateType::Z => {
                if self.targets.len() != 1 || !self.controls.is_empty() {
                    return Err(format!("Single-qubit gate '{}' shape mismatch", self.id));
                }
            }
            GateType::Cnot | GateType::Cz => {
                if self.targets.len() != 1 || self.controls.len() != 1 {
                    return Err(format!("Controlled gate '{}' shape mismatch", self.id));
                }
            }
            GateType::Swap => {
                if self.targets.len() != 2 || !self.controls.is_empty() {
                    return Err(format!("SWAP gate '{}' shape mismatch", self.id));
                }
            }
            GateType::Custom => {
                let custom_gate = self
                    .custom_gate
                    .as_ref()
                    .ok_or_else(|| format!("Custom gate '{}' must contain a matrix", self.id))?;

                let qubit_count = self.targets.len() + self.controls.len();
                if custom_gate.qubit_count != qubit_count {
                    return Err(format!(
                        "Custom gate '{}' matrix qubit count does not match gate operands",
                        self.id
                    ));
                }

                custom_gate.validate()?;
            }
        }

        for (i, t) in self.targets.iter().enumerate() {
            if self.targets[..i].contains(t) {
                return Err(format!("Gate '{}' targets must be unique", self.id));
            }
        }

        for (i, c) in self.controls.iter().enumerate() {
            if self.controls[..i].contains(c) {
                return Err(format!("Gate '{}' controls must be unique", self.id));
            }
        }

        for t in &self.targets {
            if self.controls.contains(t) {
                return Err(format!(
                    "C4 Violation: gate '{}' control and target qubits must be disjoint",
                    self.id
                ));
            }
        }

        Ok(())
    }
}
