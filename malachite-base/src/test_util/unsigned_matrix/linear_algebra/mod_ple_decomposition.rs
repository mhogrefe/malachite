// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::matrix::Matrix;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::ExactFrom;
use crate::num::linear_algebra::traits::ModRank;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::linear_algebra::mod_lu_decomposition::MatrixBlock;
use crate::unsigned_matrix::linear_algebra::mod_ple_decomposition::{
    ple, ple_classical, ple_classical_delayed, ple_crout, ple_recursive, ple_recursive_cutoff,
};
use alloc::vec;
use alloc::vec::Vec;

/// A packed PLE decomposition: the rank, or `None` if the decomposition stopped because too many
/// columns had no pivot; the row permutation; the pivot and non-pivot columns; and the matrix
/// holding the multipliers of L and the rows of E.
pub type PackedPle<T> = (Option<usize>, Vec<usize>, Vec<usize>, UnsignedMatrix<T>);

type PleFn<T> =
    fn(&mut [usize], &mut [usize], &mut MatrixBlock<'_, T>, T, Option<usize>) -> Option<usize>;

fn packed_ple<T: PrimitiveUnsigned, F>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
    f: F,
) -> PackedPle<T>
where
    F: Fn(&mut [usize], &mut [usize], &mut MatrixBlock<'_, T>, T, Option<usize>) -> Option<usize>,
{
    let mut a = a.clone();
    let height = usize::exact_from(a.height());
    let width = usize::exact_from(a.width());
    let mut p = vec![0; height];
    let mut q = vec![0; width];
    let rank = f(
        &mut p,
        &mut q,
        &mut MatrixBlock {
            xs: &mut a.elements,
            stride: width,
            height,
            width,
        },
        m,
        max_nonpivots,
    );
    (rank, p, q, a)
}

fn packed_ple_with<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
    f: PleFn<T>,
) -> PackedPle<T> {
    packed_ple(a, m, max_nonpivots, f)
}

/// The packed PLE decomposition of `a` modulo the prime `m`, as computed by FLINT's
/// `_nmod_mat_ple`, stopping when more than `max_nonpivots` columns have no pivot.
pub fn unsigned_matrix_mod_ple_packed<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> PackedPle<T> {
    packed_ple_with(a, m, max_nonpivots, ple)
}

/// `unsigned_matrix_mod_ple_packed`, always with the classical algorithm.
pub fn unsigned_matrix_mod_ple_packed_classical<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> PackedPle<T> {
    packed_ple_with(a, m, max_nonpivots, ple_classical)
}

/// `unsigned_matrix_mod_ple_packed`, always with the classical algorithm with delayed reduction.
pub fn unsigned_matrix_mod_ple_packed_delayed<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> PackedPle<T> {
    packed_ple_with(a, m, max_nonpivots, ple_classical_delayed)
}

/// `unsigned_matrix_mod_ple_packed`, always with the Crout algorithm.
pub fn unsigned_matrix_mod_ple_packed_crout<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> PackedPle<T> {
    packed_ple_with(a, m, max_nonpivots, ple_crout)
}

/// `unsigned_matrix_mod_ple_packed`, always with the recursive algorithm at the top level.
pub fn unsigned_matrix_mod_ple_packed_recursive<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
) -> PackedPle<T> {
    packed_ple_with(a, m, max_nonpivots, ple_recursive)
}

/// `unsigned_matrix_mod_ple_packed`, with the recursive algorithm for blocks whose dimensions are
/// both at least `cutoff`, and the classical algorithm with delayed reduction below.
pub fn unsigned_matrix_mod_ple_packed_recursive_cutoff<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    max_nonpivots: Option<usize>,
    cutoff: usize,
) -> PackedPle<T> {
    packed_ple(a, m, max_nonpivots, |p, q, block, m, max| {
        ple_recursive_cutoff(p, q, block, m, max, Some(cutoff))
    })
}

/// The rank profile matrix of `a` modulo the prime `m`, from its definition: the positions `(i,
/// j)`, in increasing order of `j`, at which $r_{i + 1, j + 1} - r_{i, j + 1} - r_{i + 1, j} +
/// r_{i, j} = 1$, where $r_{i, j}$ is the rank of the top-left $i \times j$ submatrix.
pub fn unsigned_matrix_rank_profile_naive<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
) -> Vec<(u64, u64)> {
    let (height, width) = (a.height(), a.width());
    let rank = |i: u64, j: u64| -> u64 {
        if i == 0 || j == 0 {
            return 0;
        }
        let mut elements = Vec::new();
        for r in 0..i {
            elements.extend(a.row_iter(r).take(usize::exact_from(j)).copied());
        }
        UnsignedMatrix::from_owned_elements(i, j, elements).mod_rank(m)
    };
    let mut out = Vec::new();
    for j in 0..width {
        for i in 0..height {
            if rank(i + 1, j + 1) + rank(i, j) != rank(i, j + 1) + rank(i + 1, j) {
                out.push((i, j));
            }
        }
    }
    out
}
