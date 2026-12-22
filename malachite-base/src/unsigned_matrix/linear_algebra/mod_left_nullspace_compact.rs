// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adapted from the FLINT Library.
//
//      Copyright © 2026 Vincent Neiger
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::WrappingFrom;
use crate::num::linear_algebra::traits::ModLeftNullspaceCompact;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::linear_algebra::mod_lu_decomposition::assert_reduced;
use crate::unsigned_matrix::linear_algebra::mod_ple_decomposition::ple_in_place;
use crate::unsigned_matrix::linear_algebra::mod_solve_lower_triangular_right::solve_lower_right;
use crate::unsigned_matrix::modular::mod_mul_matrix::strassen::{BlockRef, block};
use alloc::vec;
use alloc::vec::Vec;

// The `h - r` by `r` block D = -L2 L1^-1 of the compact basis of the left nullspace, from a packed
// PLE decomposition `lu` of height `h`, width `w`, and rank `r`: L1 is the unit lower triangular
// block of the first `r` rows of L, and L2 the block of its other rows.
//
// This is equivalent to `_ple_left_block` from `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev.
pub(crate) fn ple_left_block<T: PrimitiveUnsigned>(
    lu: &[T],
    height: usize,
    width: usize,
    r: usize,
    m: T,
) -> Vec<T> {
    let mut d = block(lu, width, r..height, 0..r);
    solve_lower_right(
        &mut d,
        r,
        BlockRef {
            xs: lu,
            width,
            row: 0,
            column: 0,
        },
        r,
        height - r,
        m,
        true,
    );
    for x in &mut d {
        x.mod_neg_assign(m);
    }
    d
}

fn mod_left_nullspace_compact_helper<T: PrimitiveUnsigned>(
    mut a: UnsignedMatrix<T>,
    m: T,
) -> (Vec<u64>, UnsignedMatrix<T>) {
    assert_reduced(&a, m);
    let (pq, r) = ple_in_place(&mut a, m);
    let (height, width) = (a.height, a.width);
    let p = &pq[..height];
    let d = height - r;
    // The rows: the pivot rows in increasing order (the row rank profile), then the others.
    let mut pos = vec![usize::MAX; height];
    for (j, &pj) in p[..r].iter().enumerate() {
        pos[pj] = j;
    }
    let mut rows: Vec<usize> = (0..height).filter(|&i| pos[i] != usize::MAX).collect();
    rows.extend_from_slice(&p[r..]);
    let mut x = vec![T::ZERO; d * r];
    if r != 0 && d != 0 {
        let block = ple_left_block(&a.elements, height, width, r, m);
        // Column t of the result is the column of the block for the row `rows[t]`.
        for (k, row) in x.chunks_exact_mut(r).enumerate() {
            for (t, y) in row.iter_mut().enumerate() {
                *y = block[k * r + pos[rows[t]]];
            }
        }
    }
    (
        rows.into_iter().map(u64::wrapping_from).collect(),
        UnsignedMatrix {
            elements: x,
            height: d,
            width: r,
        },
    )
}

impl<T: PrimitiveUnsigned> ModLeftNullspaceCompact<T> for UnsignedMatrix<T> {
    type Output = (Vec<u64>, Self);

    /// Computes a compact basis of the left nullspace of an [`UnsignedMatrix`] modulo a prime $m$,
    /// taking the matrix by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(R, X)$, where $R$ is a permutation of $0, 1,
    /// \ldots, h - 1$: the rows of the row rank profile of $A$ (the rows of the pivots of a PLE
    /// decomposition), in increasing order, followed by the other rows, in increasing order; and
    /// $X$ is an $(h - r) \times r$ matrix. For each $k < h - r$, the vector with 1 in position
    /// $R_{r + k}$, the element $X_{k, t}$ in position $R_t$ for each $t < r$, and 0 elsewhere is
    /// in the left nullspace, and these $h - r$ vectors form the basis returned by
    /// [`mod_left_nullspace`](crate::num::linear_algebra::traits::ModLeftNullspace). If $L$ is the
    /// lower triangular matrix of a PLE decomposition of $A$, with $L_1$ its first $r$ rows and
    /// $L_2$ the others, then the columns of $X$ are those of $-L_2L_1^{-1}$, reordered.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(hw\min(h, w) + h^3)$
    ///
    /// $M(h, w) = O(hw + h^2)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, and $w$ is its
    /// width.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModLeftNullspaceCompact;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// // The second row is twice the first, so the left nullspace is spanned by (5, 1, 0).
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (rows, x) = a.mod_left_nullspace_compact(7);
    /// assert_eq!(rows, &[0, 2, 1]);
    /// assert_eq!(x.to_string(), "[5, 0]");
    ///
    /// // The pivots are in rows 1 and 3.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (rows, x) = a.mod_left_nullspace_compact(5);
    /// assert_eq!(rows, &[1, 3, 0, 2]);
    /// assert_eq!(x.to_string(), "[0, 0; 3, 0]");
    ///
    /// // A matrix of full row rank has a trivial left nullspace.
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 1; 4, 3]").unwrap();
    /// let (rows, x) = a.mod_left_nullspace_compact(5);
    /// assert_eq!(rows, &[0, 1]);
    /// assert_eq!(x.to_string(), "[]_{0,2}");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_left_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, except that it panics if an element is not
    /// reduced.
    #[inline]
    fn mod_left_nullspace_compact(self, m: T) -> Self::Output {
        mod_left_nullspace_compact_helper(self, m)
    }
}

impl<T: PrimitiveUnsigned> ModLeftNullspaceCompact<T> for &UnsignedMatrix<T> {
    type Output = (Vec<u64>, UnsignedMatrix<T>);

    /// Computes a compact basis of the left nullspace of an [`UnsignedMatrix`] modulo a prime $m$,
    /// taking the matrix by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(R, X)$, where $R$ is a permutation of $0, 1,
    /// \ldots, h - 1$: the rows of the row rank profile of $A$ (the rows of the pivots of a PLE
    /// decomposition), in increasing order, followed by the other rows, in increasing order; and
    /// $X$ is an $(h - r) \times r$ matrix. For each $k < h - r$, the vector with 1 in position
    /// $R_{r + k}$, the element $X_{k, t}$ in position $R_t$ for each $t < r$, and 0 elsewhere is
    /// in the left nullspace, and these $h - r$ vectors form the basis returned by
    /// [`mod_left_nullspace`](crate::num::linear_algebra::traits::ModLeftNullspace). If $L$ is the
    /// lower triangular matrix of a PLE decomposition of $A$, with $L_1$ its first $r$ rows and
    /// $L_2$ the others, then the columns of $X$ are those of $-L_2L_1^{-1}$, reordered.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(hw\min(h, w) + h^3)$
    ///
    /// $M(h, w) = O(hw + h^2)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, and $w$ is its
    /// width.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModLeftNullspaceCompact;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// // The second row is twice the first, so the left nullspace is spanned by (5, 1, 0).
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (rows, x) = (&a).mod_left_nullspace_compact(7);
    /// assert_eq!(rows, &[0, 2, 1]);
    /// assert_eq!(x.to_string(), "[5, 0]");
    ///
    /// // The pivots are in rows 1 and 3.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (rows, x) = (&a).mod_left_nullspace_compact(5);
    /// assert_eq!(rows, &[1, 3, 0, 2]);
    /// assert_eq!(x.to_string(), "[0, 0; 3, 0]");
    ///
    /// // A matrix of full row rank has a trivial left nullspace.
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 1; 4, 3]").unwrap();
    /// let (rows, x) = (&a).mod_left_nullspace_compact(5);
    /// assert_eq!(rows, &[0, 1]);
    /// assert_eq!(x.to_string(), "[]_{0,2}");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_left_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, except that it panics if an element is not
    /// reduced.
    #[inline]
    fn mod_left_nullspace_compact(self, m: T) -> Self::Output {
        mod_left_nullspace_compact_helper(self.clone(), m)
    }
}
