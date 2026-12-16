// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Hadamard matrices: [`IntegerMatrix::hadamard`](super::IntegerMatrix::hadamard) and
/// [`IntegerMatrix::is_hadamard`](super::IntegerMatrix::is_hadamard).
pub mod hadamard;
/// An implementation of [`StirlingMatrixOfTheFirstKind`](
/// malachite_base::num::number_theory::traits::StirlingMatrixOfTheFirstKind), a trait for computing
/// matrices of Stirling numbers of the first kind.
pub mod stirling_matrix;
