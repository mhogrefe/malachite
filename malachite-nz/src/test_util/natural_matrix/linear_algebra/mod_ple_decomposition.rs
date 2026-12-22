// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::linear_algebra::mod_ple_decomposition::ple_in_place;
use alloc::vec::Vec;

/// The packed PLE decomposition of `a` modulo `m`, computed by the classical algorithm on
/// [`Natural`]s even when `m` fits in a limb: the row permutation followed by the pivot and
/// non-pivot columns, the rank, and the matrix holding the multipliers of L and the rows of E, or
/// `None` if a pivot is not invertible.
pub fn natural_matrix_mod_ple_packed_classical(
    a: &NaturalMatrix,
    m: &Natural,
) -> Option<(Vec<usize>, usize, NaturalMatrix)> {
    let mut a = a.clone();
    let (pq, rank) = ple_in_place(&mut a, m)?;
    Some((pq, rank, a))
}
