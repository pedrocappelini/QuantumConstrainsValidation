# QCC

QCC is a small Rust project for modeling and validating quantum circuits as directed execution graphs. It includes a metamodel (`src/metamodel/`), structural and flow-based constraint checks (`src/validation.rs`), example circuits (`src/circuits/`), and malformed circuit mutants (`src/mutants/`) to test constraint violations.

## Running the project

Run `cargo run` from the project root to see usage instructions, or `cargo run -- list` to view available circuits and mutants. You can also check `src/main.rs` directly for all registered CLI names and how they are executed.

```bash
cargo run
cargo run -- list
cargo run -- <circuit-name>
```

Valid circuits exit with status `0`. Circuits with constraint violations exit with status `1` and print each detected error.

## Constraints

| ID      | Constraint                    | Description                                                                                              | Status          |
| ------- | ----------------------------- | -------------------------------------------------------------------------------------------------------- | --------------- |
| **C1**  | Boundary node direction       | `InitialNode` cannot be a flow target; `FinalNode` cannot be a flow source.                              | Active          |
| **C2**  | Flow endpoint existence       | Every flow's source and target must match an existing node in the circuit.                               | Active          |
| **C3**  | Non-empty gate operands       | Every gate must reference at least one qubit (`targets + controls >= 1`).                                | Active          |
| **C4**  | Disjoint controls and targets | A gate cannot use the same qubit as both a control and a target.                                         | Active          |
| **C5**  | Resource locality             | All qubits and classical stores referenced by operations must be declared in the circuit.                | Active          |
| **C6**  | Measurement references        | Every measurement must reference an existing qubit and classical store.                                  | Active          |
| **C7**  | Classical dependency order    | A gate depending on a classical store must come after a measurement that writes to it.                   | Active          |
| **C8**  | Start and end connectivity    | `InitialNode` must have an outgoing flow; `FinalNode` must have an incoming flow.                        | Active          |
| **C9**  | Terminal measurement          | A gate cannot operate on a qubit after that qubit has been measured.                                     | Active          |
| **C10** | Reset prerequisite            | A reset requires at least one preceding operation on the same qubit.                                     | Active          |
| **C11** | CNOT checks                   | Hardware/topology-level CNOT restrictions.                                                               | Disabled        |
| **C12** | Barrier operands              | Validated barrier qubit lists (barriers were removed from the model).                                    | Removed         |
| **C13** | Same-qubit ordering           | Any two operations sharing a qubit must be ordered in `flows` (no parallel execution on the same qubit). | Active          |
| **C14** | Acyclic flow graph            | The execution graph must be a DAG with no cycles.                                                        | Active          |
| **C15** | Full node reachability        | Every node must be reachable from `InitialNode` and able to reach `FinalNode`.                           | Not implemented |
| **C16** | Global node ID uniqueness     | No two nodes across gates, measures, resets, forks, or joins may share an ID.                            | Not implemented |
| **C17** | Explicit branching rules      | Enforce incoming/outgoing flow counts for forks, joins, and operation nodes.                             | Not implemented |
| **C18** | No duplicate flows            | Prevent identical `(source, target)` edges from appearing more than once in `flows`.                     | Not implemented |
