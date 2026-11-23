# QCC

QCC is a small Rust project for describing and validating quantum circuits.

The project currently contains:

- A Rust metamodel for quantum circuits.
- Validation rules for measurements, classical dependencies, terminal measurements, and resets.
- A teleportation circuit used as the valid example.
- Individual malformed versions of the teleportation circuit, one for each active validation rule.
- A command-line interface for running a circuit and displaying its validation errors.

## Running the project

Run commands from the project root:

```bash
cargo run -- list
```

This shows the available circuits:

```text
teleportation
teleportation-c6
teleportation-c7
teleportation-c9
teleportation-c10
grover
grover-mutant
qft
qft-mutant
```

To validate the working teleportation circuit:

```bash
cargo run -- teleportation
```

Expected output:

```text
teleportation: all constraints passed
```

To run one of the malformed circuits:

```bash
cargo run -- teleportation-c6
cargo run -- teleportation-c7
cargo run -- teleportation-c9
cargo run -- teleportation-c10
cargo run -- grover
cargo run -- grover-mutant
cargo run -- qft
cargo run -- qft-mutant
```

A malformed circuit exits with status `1` and prints the violations found. For example:

```text
teleportation-c7: 1 constraint violation(s)
- C7 Violation: gate 'g5' depends on classical output 'c1' before its measurement was performed
```

The command-line program is in `src/main.rs`. It selects a circuit by name, builds it, runs the validator, and prints all detected violations.

## Validation rules

### C6: Measurement references

Every measurement must reference:

- An existing qubit.
- An existing classical store.

### C7: Classical dependency safety

A gate may depend only on a classical output that was produced by a measurement before the gate is reached.

### C9: Terminal measurement safety

A gate cannot operate on a qubit after that qubit has been measured.

### C10: Reset safety

A reset must have a previous reachable operation on the same qubit.

The Grover mutant tests the terminal measurement rule. In the current validator, using a qubit after measuring it is C9; C10 is the reset rule.

## Reachability

The validator builds a predecessor graph from the circuit flows and follows predecessors until there are no more nodes to visit.

This is not limited to four hardcoded levels. A dependency can be found regardless of how many nodes separate it from the gate, as long as the nodes are connected through the circuit flows.

Already visited nodes are skipped, which also prevents an accidental cycle from causing an infinite traversal.

## Adding a circuit

Create a new Rust module under `src/circuits/`.

For example:

```text
src/circuits/my_circuit.rs
```

Add it to `src/circuits/mod.rs`:

```rust
pub mod my_circuit;
```

The circuit module should provide a builder and a validation function. A simple pattern is:

```rust
pub fn build() -> QuantumCircuit {
    // Construct the circuit.
}

pub fn validate_all() -> Vec<String> {
    let circuit = build();
    let validation = CircuitValidation::new(&circuit);
    validation.validate_all()
}
```

Then add the circuit name to the match in `src/main.rs`:

```rust
"my-circuit" => circuits::my_circuit::validate_all(),
```

It can then be run with:

```bash
cargo run -- my-circuit
```

## Adding a mutant

Mutants are kept under `src/mutants/`. Each mutant should be a complete circuit definition, not a manually constructed error result.

A mutant should resemble a realistic mistake made while writing a circuit, such as:

- Omitting a measurement.
- Using the wrong qubit identifier.
- Putting a gate after a measurement.
- Adding a reset without a previous operation.

Each mutant should have its own file and should be registered in the corresponding `mod.rs` file. Add a command-line name in `src/main.rs` so it can be run independently.
