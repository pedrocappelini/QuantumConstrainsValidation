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

pub struct Qubit {
    pub id: String,
    pub index: usize,
    pub kind: QubitKind,
}

impl Qubit {
    pub fn new(id: String, index: usize, kind: QubitKind) -> Self {
        Self { id, index, kind }
    }
}

pub struct ClassicalStore {
    pub name: String,
}

impl ClassicalStore {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

pub struct InitialNode {
    pub id: String,
}

impl InitialNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

pub struct FinalNode {
    pub id: String,
}

impl FinalNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

pub struct ForkNode {
    pub id: String,
}

impl ForkNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

pub struct JoinNode {
    pub id: String,
}

impl JoinNode {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

pub struct MeasureNode {
    pub id: String,
    pub qubit: String,
    pub basis: Basis,
    pub output: String,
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

pub struct ResetNode {
    pub id: String,
    pub qubit: String,
}

impl ResetNode {
    pub fn new(id: String, qubit: String) -> Self {
        Self { id, qubit }
    }
}

pub struct Flow {
    pub source: String,
    pub target: String,
}

impl Flow {
    pub fn new(source: String, target: String) -> Self {
        Self { source, target }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.source == self.target {
            return Err(format!(
                "Flow self-loop violation: '{}' cannot connect to itself",
                self.source
            ));
        }
        Ok(())
    }
}
