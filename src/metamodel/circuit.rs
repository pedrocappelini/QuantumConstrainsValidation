use crate::metamodel::{
    ClassicalStore, FinalNode, Flow, ForkNode, GateNode, InitialNode, JoinNode, MeasureNode, Qubit,
    ResetNode,
};

pub struct QuantumCircuit {
    pub name: String,
    pub num_qubits: usize,
    pub ordering: bool, // true for little, false for big
    pub qubits: Vec<Qubit>,
    pub initial_node: InitialNode,
    pub final_node: FinalNode,
    pub fork_nodes: Vec<ForkNode>,
    pub join_nodes: Vec<JoinNode>,
    pub gates: Vec<GateNode>,
    pub measures: Vec<MeasureNode>,
    pub resets: Vec<ResetNode>,
    pub classical_stores: Vec<ClassicalStore>,
    pub flows: Vec<Flow>,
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
            classical_stores: Vec::new(),
            flows: Vec::new(),
        }
    }

    /// Connects a slice of node IDs in sequence: a -> b -> c
    pub fn connect_chain(&mut self, nodes: &[&str]) {
        for pair in nodes.windows(2) {
            self.flows
                .push(Flow::new(pair[0].to_string(), pair[1].to_string()));
        }
    }

    /// Connects a fork to multiple parallel branches, then merges them into a join.
    pub fn connect_parallel(&mut self, fork_id: &str, join_id: &str, branches: &[&[&str]]) {
        for branch in branches {
            if branch.is_empty() {
                continue;
            }
            self.flows
                .push(Flow::new(fork_id.to_string(), branch[0].to_string()));
            self.connect_chain(branch);
            self.flows.push(Flow::new(
                branch[branch.len() - 1].to_string(),
                join_id.to_string(),
            ));
        }
    }

    fn has_node(&self, id: &str) -> bool {
        self.initial_node.id == id
            || self.final_node.id == id
            || self.gates.iter().any(|g| g.id == id)
            || self.measures.iter().any(|m| m.id == id)
            || self.resets.iter().any(|r| r.id == id)
            || self.fork_nodes.iter().any(|fk| fk.id == id)
            || self.join_nodes.iter().any(|jn| jn.id == id)
    }

    fn has_qubit(&self, id: &str) -> bool {
        self.qubits.iter().any(|q| q.id == id)
    }

    pub fn validate_all(&self) -> Vec<String> {
        let mut errors = Vec::new();

        if self.num_qubits < 1 {
            errors.push("num_qubits must be >= 1".to_string());
        }

        if self.qubits.len() != self.num_qubits {
            errors.push("len(qubits) must equal num_qubits".to_string());
        }

        for (i, q) in self.qubits.iter().enumerate() {
            for qu in &self.qubits[i + 1..] {
                if q.id == qu.id {
                    errors.push(format!("Duplicate qubit id '{}'", q.id));
                }
                if q.index == qu.index {
                    errors.push(format!("Duplicate qubit index '{}'", q.index));
                }
            }
        }

        for g in &self.gates {
            if let Err(err) = g.validate() {
                errors.push(err);
            }
            for t in &g.targets {
                if !self.has_qubit(t) {
                    errors.push(format!(
                        "C5 Violation: gate '{}' target '{}' does not exist in qubits",
                        g.id, t
                    ));
                }
            }
            for c in &g.controls {
                if !self.has_qubit(c) {
                    errors.push(format!(
                        "C5 Violation: gate '{}' control '{}' does not exist in qubits",
                        g.id, c
                    ));
                }
            }
        }

        for m in &self.measures {
            if !self.has_qubit(&m.qubit) {
                errors.push(format!(
                    "C5 Violation: measure '{}' qubit '{}' does not exist",
                    m.id, m.qubit
                ));
            }
            if !self.classical_stores.iter().any(|cs| cs.name == m.output) {
                errors.push(format!(
                    "C5 Violation: measure '{}' output '{}' does not exist in classical_stores",
                    m.id, m.output
                ));
            }
        }

        for r in &self.resets {
            if !self.has_qubit(&r.qubit) {
                errors.push(format!(
                    "C5 Violation: reset '{}' qubit '{}' does not exist",
                    r.id, r.qubit
                ));
            }
        }

        for f in &self.flows {
            if let Err(err) = f.validate() {
                errors.push(err);
            }
            if !self.has_node(&f.source) {
                errors.push(format!(
                    "C2 Violation: flow source '{}' does not exist",
                    f.source
                ));
            }
            if !self.has_node(&f.target) {
                errors.push(format!(
                    "C2 Violation: flow target '{}' does not exist",
                    f.target
                ));
            }
            if f.source == self.final_node.id {
                errors.push("C1 Violation: FinalNode cannot be a source".to_string());
            }
            if f.target == self.initial_node.id {
                errors.push("C1 Violation: InitialNode cannot be a target".to_string());
            }
        }

        if !self.flows.iter().any(|f| f.source == self.initial_node.id) {
            errors.push("C8 Violation: No outgoing flow from InitialNode".to_string());
        }
        if !self.flows.iter().any(|f| f.target == self.final_node.id) {
            errors.push("C8 Violation: No incoming flow to FinalNode".to_string());
        }

        errors
    }
}
