import QCC.Semantics

namespace QCC.Examples

open QCC

/-- |0> stays |0>; |1> acquires the phase i. -/
def customPhaseSemantics : GateSemantics := fun input output =>
  match input, output with
  | .ket0, .ket0 => gaussianOne
  | .ket1, .ket1 => gaussianI
  | _, _ => gaussianZero

/-- The matrix is derived from the basis-state semantics, not entered separately. -/
def customPhaseMatrix : Matrix := matrixOfSemantics customPhaseSemantics

theorem customPhaseIsUnitary : IsUnitary customPhaseMatrix := by
  intro row column
  cases row <;> cases column <;> decide

/-- A deliberately invalid gate: it doubles |0> instead of preserving norm. -/
def scaleZeroSemantics : GateSemantics := fun input output =>
  match input, output with
  | .ket0, .ket0 => ⟨2, 0⟩
  | .ket1, .ket1 => gaussianOne
  | _, _ => gaussianZero

theorem scaleZeroIsNotUnitary : ¬ IsUnitary (matrixOfSemantics scaleZeroSemantics) := by
  intro unitary
  have zeroEntry := unitary Basis.ket0 Basis.ket0
  have impossible : (⟨4, 0⟩ : GaussianInt) = ⟨1, 0⟩ := by
    simp [matrixProduct, adjoint, matrixOfSemantics, scaleZeroSemantics,
      identityMatrix, gaussianZero, gaussianOne, gaussianConjugate,
      gaussianMultiply, gaussianAdd] at zeroEntry
  have unequal : (⟨4, 0⟩ : GaussianInt) ≠ ⟨1, 0⟩ := by decide
  exact unequal impossible

end QCC.Examples
