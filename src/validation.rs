use std::collections::HashMap;

use crate::metamodel::{GateType, QuantumCircuit};

pub struct ValidationConfig {
    pub strict_measurement_checks: bool,
    pub strict_classical_dependency_checks: bool,
    pub strict_terminal_measurement_checks: bool,
    pub strict_reset_checks: bool,
    pub strict_cnot_checks: bool,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            strict_measurement_checks: true,
            strict_classical_dependency_checks: true,
            strict_terminal_measurement_checks: true,
            strict_reset_checks: true,
            strict_cnot_checks: true,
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

    pub fn with_config(circuit: &'a QuantumCircuit, config: ValidationConfig) -> Self {
        Self { circuit, config }
    }

    pub fn validate(&self) -> Result<(), String> {
        let errors = self.validate_all();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors[0].clone())
        }
    }

    pub fn validate_all(&self) -> Vec<String> {
        let mut errors: Vec<String> = Vec::new();
        let circuit = self.circuit;
        let config = &self.config;

        errors.extend(circuit.validate_barriers());

        for gate in &circuit.gates {
            if gate.gate_type == GateType::Custom {
                if gate.custom_gate.is_none() {
                    errors.push(format!("Gate '{}' is custom but has no matrix", gate.id));
                } else {
                    let custom_gate = gate.custom_gate.as_ref().unwrap();
                    let operand_count = gate.targets.len() + gate.controls.len();

                    if custom_gate.qubit_count != operand_count {
                        errors.push(format!(
                            "Gate '{}' custom matrix describes {} qubit(s), but the gate uses {}",
                            gate.id, custom_gate.qubit_count, operand_count
                        ));
                    }

                    if let Err(error) = custom_gate.validate() {
                        errors.push(format!("Gate '{}': {}", gate.id, error));
                    }
                }
            }
        }

        let mut qubit_ids: Vec<String> = Vec::new();
        for q in &circuit.qubits {
            qubit_ids.push(q.id.clone());
        }

        let mut classical_store_names: Vec<String> = Vec::new();
        for cs in &circuit.classical_stores {
            classical_store_names.push(cs.name.clone());
        }

        let mut measurement_outputs: Vec<String> = Vec::new();
        for m in &circuit.measures {
            measurement_outputs.push(m.output.clone());
        }

        let mut producing_measurement_ids: HashMap<String, Vec<String>> = HashMap::new();
        for cs in &circuit.classical_stores {
            let mut ids: Vec<String> = Vec::new();
            for m in &circuit.measures {
                if m.output == cs.name {
                    ids.push(m.id.clone());
                }
            }
            producing_measurement_ids.insert(cs.name.clone(), ids);
        }

        let mut all_nodes: Vec<String> = Vec::new();
        all_nodes.push(circuit.initial_node.id.clone());
        all_nodes.push(circuit.final_node.id.clone());
        for g in &circuit.gates {
            all_nodes.push(g.id.clone());
        }
        for m in &circuit.measures {
            all_nodes.push(m.id.clone());
        }
        for r in &circuit.resets {
            all_nodes.push(r.id.clone());
        }
        for barrier in &circuit.barriers {
            all_nodes.push(barrier.id.clone());
        }
        for fork in &circuit.fork_nodes {
            all_nodes.push(fork.id.clone());
        }
        for join in &circuit.join_nodes {
            all_nodes.push(join.id.clone());
        }

        let mut direct_predecessors: HashMap<String, Vec<String>> = HashMap::new();
        for node in &all_nodes {
            let mut predecessors: Vec<String> = Vec::new();
            for flow in &circuit.flows {
                if flow.target == *node {
                    predecessors.push(flow.source.clone());
                }
            }
            direct_predecessors.insert(node.clone(), predecessors);
        }

        let mut reachable_predecessors: HashMap<String, Vec<String>> = HashMap::new();
        for node in &all_nodes {
            let mut reachable: Vec<String> = Vec::new();
            let mut pending: Vec<String> = Vec::new();

            if let Some(predecessors) = direct_predecessors.get(node) {
                for predecessor in predecessors {
                    pending.push(predecessor.clone());
                }
            }

            while !pending.is_empty() {
                let predecessor = pending.pop().unwrap();

                if reachable.contains(&predecessor) {
                    continue;
                }

                reachable.push(predecessor.clone());

                if let Some(predecessors) = direct_predecessors.get(&predecessor) {
                    for next in predecessors {
                        pending.push(next.clone());
                    }
                }
            }

            reachable_predecessors.insert(node.clone(), reachable);
        }

        // C6: every measurement must reference an existing qubit and store.
        if config.strict_measurement_checks {
            for measurement in &circuit.measures {
                if !qubit_ids.contains(&measurement.qubit)
                    || !classical_store_names.contains(&measurement.output)
                {
                    errors.push(format!(
                        "C6 Violation: measurement '{}' references invalid qubit '{}' or classical store '{}'",
                        measurement.id, measurement.qubit, measurement.output
                    ));
                }
            }
        }

        // C7: every classical dependency must refer to a completed measurement.
        if config.strict_classical_dependency_checks {
            for gate in &circuit.gates {
                for dependency in &gate.classical_depends_on {
                    let mut valid_measurement = false;
                    if let Some(measurement_ids) = producing_measurement_ids.get(dependency) {
                        if let Some(predecessors) = reachable_predecessors.get(&gate.id) {
                            for measurement_id in measurement_ids {
                                if predecessors.contains(measurement_id) {
                                    valid_measurement = true;
                                    break;
                                }
                            }
                        }
                    }

                    if !valid_measurement {
                        errors.push(format!(
                            "C7 Violation: gate '{}' depends on classical output '{}' before its measurement was performed",
                            gate.id, dependency
                        ));
                    }
                }
            }
        }

        // C9: a gate cannot operate on a qubit after its measurement.
        if config.strict_terminal_measurement_checks {
            for gate in &circuit.gates {
                for measurement in &circuit.measures {
                    let uses_same_qubit = gate.targets.contains(&measurement.qubit)
                        || gate.controls.contains(&measurement.qubit);

                    if uses_same_qubit {
                        let measurement_is_before_gate =
                            if let Some(predecessors) = reachable_predecessors.get(&gate.id) {
                                predecessors.contains(&measurement.id)
                            } else {
                                false
                            };

                        if measurement_is_before_gate {
                            errors.push(format!(
                                "C9 Violation: gate '{}' operates on qubit '{}' after measurement '{}'",
                                gate.id, measurement.qubit, measurement.id
                            ));
                        }
                    }
                }
            }
        }

        // C10: a reset needs a previous operation on its qubit. (Treat as Warning)
        if config.strict_reset_checks {
            for reset in &circuit.resets {
                let mut has_previous_operation = false;

                for gate in &circuit.gates {
                    if gate.targets.contains(&reset.qubit) || gate.controls.contains(&reset.qubit) {
                        if let Some(predecessors) = reachable_predecessors.get(&reset.id) {
                            if predecessors.contains(&gate.id) {
                                has_previous_operation = true;
                                break;
                            }
                        }
                    }
                }

                if !has_previous_operation {
                    for measurement in &circuit.measures {
                        if measurement.qubit == reset.qubit {
                            if let Some(predecessors) = reachable_predecessors.get(&reset.id) {
                                if predecessors.contains(&measurement.id) {
                                    has_previous_operation = true;
                                    break;
                                }
                            }
                        }
                    }
                }

                if !has_previous_operation {
                    for previous_reset in &circuit.resets {
                        if previous_reset.qubit == reset.qubit && previous_reset.id != reset.id {
                            if let Some(predecessors) = reachable_predecessors.get(&reset.id) {
                                if predecessors.contains(&previous_reset.id) {
                                    has_previous_operation = true;
                                    break;
                                }
                            }
                        }
                    }
                }

                if !has_previous_operation {
                    errors.push(format!(
                        "C10 Violation: reset '{}' targets qubit '{}' with no previous operation",
                        reset.id, reset.qubit
                    ));
                }
            }
        }

        // C11 is intentionally disabled, as in the original constraints.
        let _ = config.strict_cnot_checks;

        errors
    }
}
