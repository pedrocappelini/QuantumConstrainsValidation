# QCC

QCC is a small Rust project for describing and validating quantum circuits.

The project currently contains:

- A Rust metamodel for quantum circuits.
- Validation rules for measurements, classical dependencies, terminal measurements, resets, and barriers.
- A Bernstein–Vazirani circuit with barriers, alongside the teleportation example.
- Malformed circuit mutants that demonstrate validation failures.
- A command-line interface for running a circuit and displaying its validation errors.

## Running the project

Run commands from the project root:

```bash
cargo run -- list
```

This shows the available circuits:

```text
bv-barrier
bv-barrier-mutant
simple-barrier
SBmutant1
SBmutant2
SBmutant3
teleportation
teleportation-c6
teleportation-c7
teleportation-c9
teleportation-c10
grover
grover-mutant
qft
qft-mutant
custom-phase
```

To validate the Bernstein–Vazirani circuit with barriers:

```bash
cargo run -- bv-barrier
```

Expected output:

```text
bv-barrier: all constraints passed
```

The mutant uses an undeclared qubit in a barrier and should fail C12:

```bash
cargo run -- bv-barrier-mutant
```

The one-qubit example is an H gate, a barrier on `q0`, and a measurement:

```bash
cargo run -- simple-barrier
```

Its three full-copy mutants each demonstrate one C12 failure:

```bash
cargo run -- SBmutant1  # empty barrier qubit list
cargo run -- SBmutant2  # unknown qubit
cargo run -- SBmutant3  # duplicate qubit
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
cargo run -- bv-barrier-mutant
cargo run -- SBmutant1
cargo run -- SBmutant2
cargo run -- SBmutant3
cargo run -- teleportation-c6
cargo run -- teleportation-c7
cargo run -- teleportation-c9
cargo run -- teleportation-c10
cargo run -- grover
cargo run -- grover-mutant
cargo run -- qft
cargo run -- qft-mutant
cargo run -- custom-phase
```

A malformed circuit exits with status `1` and prints the violations found. For example:

```text
teleportation-c7: 1 constraint violation(s)
- C7 Violation: gate 'g5' depends on classical output 'c1' before its measurement was performed
```

The command-line program is in `src/main.rs`. It selects a circuit by name, builds it, runs the validator, and prints all detected violations.

`custom-phase` is a separate one-qubit circuit that applies H, then a custom S phase gate, then H, and measures the qubit. Its custom gate is described by its action on the computational basis: `|0>` maps to `|0>`, and `|1>` maps to `i|1>`. The Rust example builds the matrix from that semantic mapping before passing it to the existing numerical validator.

## Lean custom-gate proof prototype

The `lean/` directory contains a standalone Lean 4 project for the semantic-to-matrix proof. A gate semantics maps each input basis state to the amplitudes of its output basis states. `matrixOfSemantics` derives the matrix columns from that definition; the gate does not provide a separate matrix.

The first example is the one-qubit S phase gate. Lean proves the derived matrix is unitary using exact Gaussian-integer amplitudes. A second theorem shows that a gate which scales `|0>` by 2 is not unitary. This initial scalar representation is deliberately small: it supports this exact phase example, but not gates such as H that require irrational amplitudes.

With Lean 4 installed through `elan`, build the proof project from the repository root:

```bash
cd lean
lake build
```

This Lean prototype and the Rust circuit are currently separate examples of the same semantics; Rust does not yet invoke Lean. The Rust validator still checks its generated `f64` matrix with a tolerance, while Lean proves the exact semantic example.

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

### C12: Barrier operands

A barrier must name at least one qubit, every named qubit must exist in the circuit, and qubits cannot be repeated. `SBmutant1`, `SBmutant2`, and `SBmutant3` each violate exactly one of these checks. Barriers are graph nodes, so operations before and after them retain their circuit ordering.

The Bernstein–Vazirani mutant references a non-existent qubit in a barrier. The Grover mutant tests the terminal measurement rule. In the current validator, using a qubit after measuring it is C9; C10 is the reset rule.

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
