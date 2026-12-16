use std::collections::{HashMap, HashSet};

use crate::metamodel::QuantumCircuit;

type Predecessors = HashMap<String, HashSet<String>>;

pub struct ValidationConfig {
    pub strict_measurement_checks: bool,
    pub strict_classical_dependency_checks: bool,
    pub strict_terminal_measurement_checks: bool,
    pub strict_reset_checks: bool,
    pub strict_cnot_checks: bool,
    pub strict_parallel_qubit_checks: bool,
    pub strict_acyclic_checks: bool,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            strict_measurement_checks: true,
            strict_classical_dependency_checks: true,
            strict_terminal_measurement_checks: true,
            strict_reset_checks: true,
            strict_cnot_checks: true,
            strict_parallel_qubit_checks: true,
            strict_acyclic_checks: true,
        }
    }
}

pub struct CircuitValidation<'a> {
    pub circuit: &'a QuantumCircuit,
    pub config: ValidationConfig,
}

impl<'a> CircuitValidation<'a> {
    pub fn new(circuit: &'a QuantumCircuit) -> Self {
        Self {
            circuit,
            config: ValidationConfig::default(),
        }
    }

    pub fn validate_all(&self) -> Vec<String> {
        let mut errors = self.circuit.validate_all();
        let preds = self.build_reachable_predecessors();

        if self.config.strict_measurement_checks {
            self.check_measurements(&mut errors);
        }
        if self.config.strict_classical_dependency_checks {
            self.check_classical_dependencies(&preds, &mut errors);
        }
        if self.config.strict_terminal_measurement_checks {
            self.check_terminal_measurements(&preds, &mut errors);
        }
        if self.config.strict_reset_checks {
            self.check_resets(&preds, &mut errors);
        }
        if self.config.strict_parallel_qubit_checks {
            self.check_parallel_qubits(&preds, &mut errors);
        }
        if self.config.strict_acyclic_checks {
            self.check_acyclic(&preds, &mut errors);
        }

        // C11 is intentionally disabled, as in the original constraints.
        let _ = self.config.strict_cnot_checks;

        errors
    }

    // ---------------------------------------------------------
    // Graph & Operation Helpers
    // ---------------------------------------------------------

    fn is_before(preds: &Predecessors, earlier: &str, later: &str) -> bool {
        match preds.get(later) {
            Some(set) => set.contains(earlier),
            None => false,
        }
    }

    fn collect_operations(&self) -> Vec<(String, Vec<String>)> {
        let mut ops = Vec::new();

        for g in &self.circuit.gates {
            let mut qubits = g.targets.clone();
            qubits.extend(g.controls.clone());
            ops.push((g.id.clone(), qubits));
        }
        for m in &self.circuit.measures {
            ops.push((m.id.clone(), vec![m.qubit.clone()]));
        }
        for r in &self.circuit.resets {
            ops.push((r.id.clone(), vec![r.qubit.clone()]));
        }

        ops
    }

    fn build_reachable_predecessors(&self) -> Predecessors {
        let mut direct: HashMap<&str, Vec<&str>> = HashMap::new();
        for flow in &self.circuit.flows {
            direct
                .entry(flow.target.as_str())
                .or_default()
                .push(flow.source.as_str());
        }

        let mut reachable: Predecessors = HashMap::new();

        for &node in direct.keys() {
            let mut visited = HashSet::new();
            let mut stack = direct[node].clone();

            while let Some(prev) = stack.pop() {
                if !visited.insert(prev.to_string()) {
                    continue;
                }
                if let Some(next_preds) = direct.get(prev) {
                    stack.extend(next_preds);
                }
            }

            reachable.insert(node.to_string(), visited);
        }

        reachable
    }

    // ---------------------------------------------------------
    // Individual Constraint Checks
    // ---------------------------------------------------------

    /// C6: every measurement must reference an existing qubit and classical store.
    fn check_measurements(&self, errors: &mut Vec<String>) {
        let mut qubit_ids: HashSet<&str> = HashSet::new();
        for q in &self.circuit.qubits {
            qubit_ids.insert(q.id.as_str());
        }

        let mut store_names: HashSet<&str> = HashSet::new();
        for cs in &self.circuit.classical_stores {
            store_names.insert(cs.name.as_str());
        }

        for m in &self.circuit.measures {
            if !qubit_ids.contains(m.qubit.as_str()) || !store_names.contains(m.output.as_str()) {
                errors.push(format!(
                    "C6 Violation: measurement '{}' references invalid qubit '{}' or classical store '{}'",
                    m.id, m.qubit, m.output
                ));
            }
        }
    }

    /// C7: every classical dependency must refer to a completed measurement.
    fn check_classical_dependencies(&self, preds: &Predecessors, errors: &mut Vec<String>) {
        for gate in &self.circuit.gates {
            for dep in &gate.classical_depends_on {
                let mut satisfied = false;

                for m in &self.circuit.measures {
                    if m.output == *dep && Self::is_before(preds, &m.id, &gate.id) {
                        satisfied = true;
                        break;
                    }
                }

                if !satisfied {
                    errors.push(format!(
                        "C7 Violation: gate '{}' depends on classical output '{}' before its measurement was performed",
                        gate.id, dep
                    ));
                }
            }
        }
    }

    /// C9: a gate cannot operate on a qubit after its measurement.
    fn check_terminal_measurements(&self, preds: &Predecessors, errors: &mut Vec<String>) {
        for gate in &self.circuit.gates {
            for m in &self.circuit.measures {
                let uses_same_qubit =
                    gate.targets.contains(&m.qubit) || gate.controls.contains(&m.qubit);

                if uses_same_qubit && Self::is_before(preds, &m.id, &gate.id) {
                    errors.push(format!(
                        "C9 Violation: gate '{}' operates on qubit '{}' after measurement '{}'",
                        gate.id, m.qubit, m.id
                    ));
                }
            }
        }
    }

    /// C10: a reset needs a previous operation on its qubit.
    fn check_resets(&self, preds: &Predecessors, errors: &mut Vec<String>) {
        let ops = self.collect_operations();

        for reset in &self.circuit.resets {
            let mut has_previous = false;

            for (op_id, op_qubits) in &ops {
                if *op_id != reset.id
                    && op_qubits.contains(&reset.qubit)
                    && Self::is_before(preds, op_id, &reset.id)
                {
                    has_previous = true;
                    break;
                }
            }

            if !has_previous {
                errors.push(format!(
                    "C10 Violation: reset '{}' targets qubit '{}' with no previous operation",
                    reset.id, reset.qubit
                ));
            }
        }
    }

    /// C13: operations sharing a qubit must be ordered in the flow graph.
    fn check_parallel_qubits(&self, preds: &Predecessors, errors: &mut Vec<String>) {
        let ops = self.collect_operations();

        for i in 0..ops.len() {
            for j in (i + 1)..ops.len() {
                let (id_a, qubits_a) = &ops[i];
                let (id_b, qubits_b) = &ops[j];

                let shared_qubit = qubits_a.iter().find(|q| qubits_b.contains(q));

                if let Some(qubit) = shared_qubit {
                    let ordered =
                        Self::is_before(preds, id_a, id_b) || Self::is_before(preds, id_b, id_a);

                    if !ordered {
                        errors.push(format!(
                            "C13 Violation: operations '{}' and '{}' both use qubit '{}' but are unordered (parallel)",
                            id_a, id_b, qubit
                        ));
                    }
                }
            }
        }
    }

    /// C14: the flow graph must be acyclic.
    fn check_acyclic(&self, preds: &Predecessors, errors: &mut Vec<String>) {
        let mut cyclic_nodes: Vec<&str> = Vec::new();

        for (node, pred_set) in preds {
            if pred_set.contains(node) {
                cyclic_nodes.push(node.as_str());
            }
        }

        if !cyclic_nodes.is_empty() {
            cyclic_nodes.sort();
            errors.push(format!(
                "C14 Violation: flow graph contains a cycle involving nodes: [{}]",
                cyclic_nodes.join(", ")
            ));
        }
    }
}
