#[derive(Debug, Clone, Copy)]
pub struct Complex {
    pub real: f64,
    pub imaginary: f64,
}

impl Complex {
    pub fn new(real: f64, imaginary: f64) -> Self {
        Self { real, imaginary }
    }

    pub fn zero() -> Self {
        Self::new(0.0, 0.0)
    }

    pub fn one() -> Self {
        Self::new(1.0, 0.0)
    }

    pub fn conjugate(&self) -> Self {
        Self::new(self.real, -self.imaginary)
    }

    pub fn from_polar(radius: f64, angle: f64) -> Self {
        Self::new(radius * angle.cos(), radius * angle.sin())
    }

    pub fn add(&self, other: &Self) -> Self {
        Self::new(self.real + other.real, self.imaginary + other.imaginary)
    }

    pub fn multiply(&self, other: &Self) -> Self {
        Self::new(
            self.real * other.real - self.imaginary * other.imaginary,
            self.real * other.imaginary + self.imaginary * other.real,
        )
    }

    pub fn absolute_difference(&self, other: &Self) -> f64 {
        let real_difference = self.real - other.real;
        let imaginary_difference = self.imaginary - other.imaginary;
        (real_difference * real_difference + imaginary_difference * imaginary_difference).sqrt()
    }
}

#[derive(Debug, Clone)]
pub struct ComplexMatrix {
    pub rows: usize,
    pub columns: usize,
    pub values: Vec<Vec<Complex>>,
}

impl ComplexMatrix {
    pub fn new(values: Vec<Vec<Complex>>) -> Result<Self, String> {
        if values.is_empty() {
            return Err("Matrix cannot be empty".to_string());
        }

        if values[0].is_empty() {
            return Err("Matrix cannot have empty rows".to_string());
        }

        let columns = values[0].len();

        for row in &values {
            if row.len() != columns {
                return Err("Matrix rows must have the same length".to_string());
            }
        }

        Ok(Self {
            rows: values.len(),
            columns,
            values,
        })
    }

    pub fn identity(size: usize) -> Self {
        let mut values: Vec<Vec<Complex>> = Vec::new();

        for row_index in 0..size {
            let mut row: Vec<Complex> = Vec::new();

            for column_index in 0..size {
                if row_index == column_index {
                    row.push(Complex::one());
                } else {
                    row.push(Complex::zero());
                }
            }

            values.push(row);
        }

        Self {
            rows: size,
            columns: size,
            values,
        }
    }

    pub fn conjugate_transpose(&self) -> Self {
        let mut values: Vec<Vec<Complex>> = Vec::new();

        for column_index in 0..self.columns {
            let mut row: Vec<Complex> = Vec::new();

            for row_index in 0..self.rows {
                row.push(self.values[row_index][column_index].conjugate());
            }

            values.push(row);
        }

        Self {
            rows: self.columns,
            columns: self.rows,
            values,
        }
    }

    pub fn multiply(&self, other: &Self) -> Result<Self, String> {
        if self.columns != other.rows {
            return Err(format!(
                "Cannot multiply a {}x{} matrix by a {}x{} matrix",
                self.rows, self.columns, other.rows, other.columns
            ));
        }

        let mut values: Vec<Vec<Complex>> = Vec::new();

        for row_index in 0..self.rows {
            let mut row: Vec<Complex> = Vec::new();

            for column_index in 0..other.columns {
                let mut value = Complex::zero();

                for index in 0..self.columns {
                    let product =
                        self.values[row_index][index].multiply(&other.values[index][column_index]);
                    value = value.add(&product);
                }

                row.push(value);
            }

            values.push(row);
        }

        Ok(Self {
            rows: self.rows,
            columns: other.columns,
            values,
        })
    }
}

pub struct CustomGate {
    pub name: String,
    pub qubit_count: usize,
    pub matrix: ComplexMatrix,
}

impl CustomGate {
    pub fn new(name: String, qubit_count: usize, matrix: ComplexMatrix) -> Self {
        Self {
            name,
            qubit_count,
            matrix,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_custom_gate(
            &self.name,
            &self.matrix,
            self.qubit_count,
            DEFAULT_UNITARITY_TOLERANCE,
        )
    }
}

pub const DEFAULT_UNITARITY_TOLERANCE: f64 = 1.0e-9;

pub fn validate_custom_gate(
    name: &str,
    matrix: &ComplexMatrix,
    qubit_count: usize,
    tolerance: f64,
) -> Result<(), String> {
    if matrix.rows != matrix.columns {
        return Err(format!(
            "Custom gate '{}' is not square: {}x{}",
            name, matrix.rows, matrix.columns
        ));
    }

    if qubit_count >= usize::BITS as usize {
        return Err(format!(
            "Custom gate '{}' has too many qubits for this platform",
            name
        ));
    }

    let expected_size = 1usize << qubit_count;

    if matrix.rows != expected_size {
        return Err(format!(
            "Custom gate '{}' has matrix size {}x{}, expected {}x{} for {} qubit(s)",
            name, matrix.rows, matrix.columns, expected_size, expected_size, qubit_count
        ));
    }

    if tolerance < 0.0 {
        return Err("Unitary tolerance cannot be negative".to_string());
    }

    let conjugate_transpose = matrix.conjugate_transpose();
    let product = conjugate_transpose.multiply(matrix)?;
    let identity = ComplexMatrix::identity(expected_size);

    for row_index in 0..expected_size {
        for column_index in 0..expected_size {
            let difference = product.values[row_index][column_index]
                .absolute_difference(&identity.values[row_index][column_index]);

            if difference > tolerance {
                return Err(format!(
                    "Custom gate '{}' is not unitary at matrix position ({}, {}): difference {} exceeds tolerance {}",
                    name, row_index, column_index, difference, tolerance
                ));
            }
        }
    }

    Ok(())
}
