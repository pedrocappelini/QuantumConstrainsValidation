namespace QCC

inductive Basis where
  | ket0
  | ket1
  deriving DecidableEq, Repr

structure GaussianInt where
  real : Int
  imaginary : Int
  deriving DecidableEq, Repr

def gaussianZero : GaussianInt := ⟨0, 0⟩
def gaussianOne : GaussianInt := ⟨1, 0⟩
def gaussianI : GaussianInt := ⟨0, 1⟩

def gaussianAdd (left right : GaussianInt) : GaussianInt :=
  ⟨left.real + right.real, left.imaginary + right.imaginary⟩

def gaussianMultiply (left right : GaussianInt) : GaussianInt :=
  ⟨ left.real * right.real - left.imaginary * right.imaginary
  , left.real * right.imaginary + left.imaginary * right.real
  ⟩

def gaussianConjugate (value : GaussianInt) : GaussianInt :=
  ⟨value.real, -value.imaginary⟩

/-- Amplitudes for the output basis states produced from one input basis state. -/
abbrev State := Basis → GaussianInt

/-- A gate's semantics maps each input basis state to its output amplitudes. -/
abbrev GateSemantics := Basis → State

/-- A matrix is indexed by output basis state, then input basis state. -/
abbrev Matrix := Basis → Basis → GaussianInt

def matrixOfSemantics (semantics : GateSemantics) : Matrix :=
  fun output input => semantics input output

def adjoint (matrix : Matrix) : Matrix :=
  fun row column => gaussianConjugate (matrix column row)

def matrixProduct (left right : Matrix) : Matrix :=
  fun row column =>
    gaussianAdd
      (gaussianMultiply (left row Basis.ket0) (right Basis.ket0 column))
      (gaussianMultiply (left row Basis.ket1) (right Basis.ket1 column))

def identityMatrix : Matrix := fun row column =>
  match row, column with
  | .ket0, .ket0 => gaussianOne
  | .ket1, .ket1 => gaussianOne
  | _, _ => gaussianZero

def IsUnitary (matrix : Matrix) : Prop :=
  ∀ row column, matrixProduct (adjoint matrix) matrix row column = identityMatrix row column

end QCC
