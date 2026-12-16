use crate::custom_gate::CustomGate;

//ENUMS
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateType {
    H,
    X,
    Y,
    Z,
    Cnot,
    Cz,
    Swap,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum QubitKind {
    #[default]
    Data,
    Ancila,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Basis {
    X,
    Y,
    #[default]
    Z,
}

//STRUCTS
pub struct Qubit {
    pub id: String,
    pub index: usize, //cannot be negativa
    pub kind: QubitKind,
}

pub struct ClassicalStore {
    pub name: String,
}

pub struct InitialNode {
    pub id: String,
}

pub struct FinalNode {
    pub id: String,
}

pub struct ForkNode {
    pub id: String,
}

pub struct JoinNode {
    pub id: String,
}

pub struct GateNode {
    pub id: String,
    pub gate_type: GateType,
    pub targets: Vec<String>,
    pub controls: Vec<String>,
    pub classical_depends_on: Vec<String>,
    pub phase_exact: bool,
    pub custom_gate: Option<CustomGate>,
}

pub struct MeasureNode {
    pub id: String,
    pub qubit: String,
    pub basis: Basis,
    pub output: String,
}

pub struct ResetNode {
    pub id: String,
    pub qubit: String,
}

pub struct BarrierNode {
    pub id: String,
    pub qubits: Vec<String>,
}

pub struct Flow {
    pub source: String,
    pub target: String,
    //check source != target
}

pub struct QuantumCircuit {
    pub name: String,
    pub num_qubits: usize,
    pub ordering: bool, //1 for little 0 for big
    pub qubits: Vec<Qubit>,
    pub initial_node: InitialNode,
    pub final_node: FinalNode,
    pub fork_nodes: Vec<ForkNode>,
    pub join_nodes: Vec<JoinNode>,
    pub gates: Vec<GateNode>,
    pub measures: Vec<MeasureNode>,
    pub resets: Vec<ResetNode>,
    pub barriers: Vec<BarrierNode>,
    pub classical_stores: Vec<ClassicalStore>,
    pub flows: Vec<Flow>,
}

impl Qubit {
    pub fn new(id: String, index: usize, kind: QubitKind) -> Self {
        Self { id, index, kind }
    }
    //no need for a check if index > 0. Usize does that.
}

impl ClassicalStore {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

impl InitialNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

impl FinalNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

impl ForkNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

impl JoinNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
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
    pub fn validate(&self) -> Result<(), String> {
        if self.targets.len() + self.controls.len() < 1 {
            return Err("C3 violation: Operation must reference a qubit".to_string());
        }

        match self.gate_type {
            GateType::H | GateType::X | GateType::Y | GateType::Z => {
                if self.targets.len() != 1 || self.controls.len() != 0 {
                    return Err("Single-qubit gate shape mismatch".to_string());
                }
            }
            GateType::Cnot | GateType::Cz => {
                if self.targets.len() != 1 || self.controls.len() != 1 {
                    return Err("Two-qubit gate shape mismatch".to_string());
                }
            }
            GateType::Swap => {
                if self.targets.len() != 2 || self.controls.len() != 0 {
                    return Err("SWAP gate type mismatch".to_string());
                }
            }
            GateType::Custom => {
                if self.custom_gate.is_none() {
                    return Err("Custom gate must contain a matrix".to_string());
                }

                let custom_gate = self.custom_gate.as_ref().unwrap();
                let qubit_count = self.targets.len() + self.controls.len();

                if custom_gate.qubit_count != qubit_count {
                    return Err(
                        "Custom gate matrix qubit count does not match gate operands".to_string(),
                    );
                }

                if let Err(error) = custom_gate.validate() {
                    return Err(error);
                }
            }
        }

        for t in &self.targets {
            let mut count = 0;
            for x in &self.targets {
                if x == t {
                    count += 1;
                }
            }
            if count != 1 {
                return Err("Gate targets must be unique".to_string());
            }
        }

        for c in &self.controls {
            let mut count = 0;
            for x in &self.controls {
                if x == c {
                    count += 1;
                }
            }
            if count != 1 {
                return Err("Gate controls must be unique".to_string());
            }
        }

        for t in &self.targets {
            for c in &self.controls {
                if t == c {
                    return Err(
                        "C4 Violation: Control and target qubits must be disjoint".to_string()
                    );
                }
            }
        }

        Ok(())
    }
}

impl MeasureNode {
    pub fn new(id: String, qubit: String, basis: Basis, output: String) -> Self {
        Self {
            id,
            qubit,
            basis,
            output,
        }
    }
}

impl ResetNode {
    pub fn new(id: String, qubit: String) -> Self {
        Self { id, qubit }
    }
}

impl BarrierNode {
    pub fn new(id: String, qubits: Vec<String>) -> Self {
        Self { id, qubits }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.qubits.is_empty() {
            return Err(format!(
                "C12 Violation: barrier '{}' must reference at least one qubit",
                self.id
            ));
        }

        for (index, qubit) in self.qubits.iter().enumerate() {
            if self.qubits[..index].contains(qubit) {
                return Err(format!(
                    "C12 Violation: barrier '{}' references qubit '{}' more than once",
                    self.id, qubit
                ));
            }
        }

        Ok(())
    }
}

impl Flow {
    pub fn new(source: String, target: String) -> Self {
        Self { source, target }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.source == self.target {
            return Err("Source can't be the target".to_string());
        }
        Ok(())
    }
}

impl QuantumCircuit {
    pub fn new(
        name: String,
        num_qubits: usize,
        ordering: bool,
        qubits: Vec<Qubit>,
        initial_node: InitialNode,
        final_node: FinalNode,
    ) -> Self {
        Self {
            name,
            num_qubits,
            ordering,
            qubits,
            initial_node,
            final_node,
            fork_nodes: Vec::new(),
            join_nodes: Vec::new(),
            gates: Vec::new(),
            measures: Vec::new(),
            resets: Vec::new(),
            barriers: Vec::new(),
            classical_stores: Vec::new(),
            flows: Vec::new(),
        }
    }
    pub fn validate_barriers(&self) -> Vec<String> {
        let mut errors = Vec::new();

        for barrier in &self.barriers {
            if let Err(error) = barrier.validate() {
                errors.push(error);
                continue;
            }

            for qubit in &barrier.qubits {
                if !self.qubits.iter().any(|defined| defined.id == *qubit) {
                    errors.push(format!(
                        "C12 Violation: barrier '{}' references unknown qubit '{}'",
                        barrier.id, qubit
                    ));
                }
            }
        }

        errors
    }

    pub fn validate(&self) -> Result<(), String> {
        if let Some(error) = self.validate_barriers().first() {
            return Err(error.clone());
        }

        if self.num_qubits < 1 {
            return Err("numQubits must be >= 1".to_string());
        }

        if self.qubits.len() != self.num_qubits {
            return Err("len(qubits) must equal numQubits".to_string());
        }

        for q in &self.qubits {
            for qu in &self.qubits {
                if q.id == qu.id {
                    return Err("Qubits ids must be unique".to_string());
                }
            }
        }

        for q in &self.qubits {
            for qu in &self.qubits {
                if q.index == qu.index {
                    return Err("Qubits indices must be unique".to_string());
                }
            }
        }

        for g in &self.gates {
            for t in &g.targets {
                let mut found = false;
                for q in &self.qubits {
                    if *t == q.id {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Err("Gate target does not exist in qubits".to_string());
                }
            }
        }

        for g in &self.gates {
            for c in &g.controls {
                let mut found = false;
                for q in &self.qubits {
                    if *c == q.id {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Err("Gate control does not exist in qubits".to_string());
                }
            }
        }

        for m in &self.measures {
            let mut found = false;
            for q in &self.qubits {
                if m.qubit == q.id {
                    found = true;
                    break;
                }
            }
            if !found {
                return Err("Measure qubit does not exist in qubits".to_string());
            }
        }

        for m in &self.measures {
            let mut found = false;
            for cs in &self.classical_stores {
                if m.output == cs.name {
                    found = true;
                    break;
                }
            }
            if !found {
                return Err("Measure output does not exist in classicalStores".to_string());
            }
        }

        for f in &self.flows {
            let mut found = false;
            if f.source == self.initial_node.id || f.source == self.final_node.id {
                found = true;
            }
            for g in &self.gates {
                if f.source == g.id {
                    found = true;
                }
            }
            for m in &self.measures {
                if f.source == m.id {
                    found = true;
                }
            }
            for r in &self.resets {
                if f.source == r.id {
                    found = true;
                }
            }
            for barrier in &self.barriers {
                if f.source == barrier.id {
                    found = true;
                }
            }
            for fk in &self.fork_nodes {
                if f.source == fk.id {
                    found = true;
                }
            }
            for jn in &self.join_nodes {
                if f.source == jn.id {
                    found = true;
                }
            }
            if !found {
                return Err("C2 Violation: Flow source does not exist".to_string());
            }
        }

        for f in &self.flows {
            let mut found = false;
            if f.target == self.initial_node.id || f.target == self.final_node.id {
                found = true;
            }
            for g in &self.gates {
                if f.target == g.id {
                    found = true;
                }
            }
            for m in &self.measures {
                if f.target == m.id {
                    found = true;
                }
            }
            for r in &self.resets {
                if f.target == r.id {
                    found = true;
                }
            }
            for barrier in &self.barriers {
                if f.target == barrier.id {
                    found = true;
                }
            }
            for fk in &self.fork_nodes {
                if f.target == fk.id {
                    found = true;
                }
            }
            for jn in &self.join_nodes {
                if f.target == jn.id {
                    found = true;
                }
            }
            if !found {
                return Err("C2 Violation: Flow target does not exist".to_string());
            }
        }

        for f in &self.flows {
            if f.source == self.final_node.id {
                return Err("C1 Violation: FinalNode cannot be a source".to_string());
            }
        }

        for f in &self.flows {
            if f.target == self.initial_node.id {
                return Err("C1 Violation: InitialNode cannot be a target".to_string());
            }
        }

        let mut has_initial_source = false;
        for f in &self.flows {
            if f.source == self.initial_node.id {
                has_initial_source = true;
                break;
            }
        }

        if !has_initial_source {
            return Err("C8 Violation: No outgoing flow from InitialNode".to_string());
        }

        let mut has_final_target = false;
        for f in &self.flows {
            if f.target == self.final_node.id {
                has_final_target = true;
                break;
            }
        }

        if !has_final_target {
            return Err("C8 Violation: No incoming flow to FinalNode".to_string());
        }

        Ok(())
    }
}
