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
use crate::num::linear_algebra::traits::ModNullspaceCompact;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::linear_algebra::mod_lu_decomposition::assert_reduced;
use crate::unsigned_matrix::linear_algebra::mod_ple_decomposition::ple_in_place;
use crate::unsigned_matrix::linear_algebra::mod_solve_upper_triangular::solve_upper;
use crate::unsigned_matrix::modular::mod_mul_matrix::strassen::BlockRef;
use alloc::vec;
use alloc::vec::Vec;

// The `r` by `w - r` block C = -E1^-1 E2 of the compact basis of the right nullspace, from a packed
// PLE decomposition `lu` of width `w` and rank `r`, with pivot and non-pivot columns `q`: E1 is the
// invertible upper triangular block of the pivot columns of E, and E2 the block of its other
// columns.
//
// This is equivalent to `_ple_right_block` from `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, with
// E1 always copied.
pub(crate) fn ple_right_block<T: PrimitiveUnsigned>(
    lu: &[T],
    width: usize,
    q: &[usize],
    r: usize,
    m: T,
) -> Vec<T> {
    let d = width - r;
    let mut c = Vec::with_capacity(r * d);
    // The elements of E before the pivot of each row are zero, and `lu` may hold L there.
    for (i, &qi) in q[..r].iter().enumerate() {
        for &col in &q[r..width] {
            c.push(if col > qi {
                lu[i * width + col]
            } else {
                T::ZERO
            });
        }
    }
    if r == 0 || d == 0 {
        return c;
    }
    let mut e1 = vec![T::ZERO; r * r];
    for i in 0..r {
        for j in i..r {
            e1[i * r + j] = lu[i * width + q[j]];
        }
    }
    solve_upper(
        &mut c,
        BlockRef {
            xs: &e1,
            width: r,
            row: 0,
            column: 0,
        },
        r,
        d,
        m,
        false,
    );
    for x in &mut c {
        x.mod_neg_assign(m);
    }
    c
}

fn mod_nullspace_compact_helper<T: PrimitiveUnsigned>(
    mut a: UnsignedMatrix<T>,
    m: T,
) -> (Vec<u64>, UnsignedMatrix<T>) {
    assert_reduced(&a, m);
    let (pq, r) = ple_in_place(&mut a, m);
    let width = a.width;
    let q = &pq[a.height..];
    let c = ple_right_block(&a.elements, width, q, r, m);
    (
        q.iter().map(|&x| u64::wrapping_from(x)).collect(),
        UnsignedMatrix {
            elements: c,
            height: r,
            width: width - r,
        },
    )
}

impl<T: PrimitiveUnsigned> ModNullspaceCompact<T> for UnsignedMatrix<T> {
    type Output = (Vec<u64>, Self);

    /// Computes a compact basis of the right nullspace of an [`UnsignedMatrix`] modulo a prime $m$,
    /// taking the matrix by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(Q, C)$, where $Q$ is the permutation of $0, 1,
    /// \ldots, w - 1$ returned by
    /// [`mod_ple_decomposition`](crate::num::linear_algebra::traits::ModPleDecomposition): the
    /// columns of the pivots, in increasing order, followed by the other columns, in increasing
    /// order; and $C$ is an $r \times (w - r)$ matrix. For each $k < w - r$, the vector with 1 in
    /// position $Q_{r + k}$, the element $C_{j, k}$ in position $Q_j$ for each $j < r$, and 0
    /// elsewhere is in the right nullspace, and these $w - r$ vectors form the basis returned by
    /// [`mod_nullspace`](crate::num::linear_algebra::traits::ModNullspace). If $E$ is the matrix in
    /// row echelon form of a PLE decomposition of $A$, with $E_1$ its pivot columns and $E_2$ its
    /// other columns, then $C = -E_1^{-1}E_2$.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(hw\min(h, w) + w^3)$
    ///
    /// $M(h, w) = O(hw + w^2)$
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
    /// use malachite_base::num::linear_algebra::traits::ModNullspaceCompact;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// // The nullspace is spanned by (5, 1).
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 2, 4]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(7);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(c.to_string(), "[5]");
    ///
    /// // The nullspace is spanned by (6, 6, 1).
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(7);
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(c.to_string(), "[6; 6]");
    ///
    /// // The first column has no pivot.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(5);
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(c.to_string(), "[0, 3, 2]");
    ///
    /// // A matrix of full column rank has a trivial nullspace.
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 1; 4, 3]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(5);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(c.to_string(), "[]_{2,0}");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, except that it panics if an element is not
    /// reduced.
    #[inline]
    fn mod_nullspace_compact(self, m: T) -> Self::Output {
        mod_nullspace_compact_helper(self, m)
    }
}

impl<T: PrimitiveUnsigned> ModNullspaceCompact<T> for &UnsignedMatrix<T> {
    type Output = (Vec<u64>, UnsignedMatrix<T>);

    /// Computes a compact basis of the right nullspace of an [`UnsignedMatrix`] modulo a prime $m$,
    /// taking the matrix by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(Q, C)$, where $Q$ is the permutation of $0, 1,
    /// \ldots, w - 1$ returned by
    /// [`mod_ple_decomposition`](crate::num::linear_algebra::traits::ModPleDecomposition): the
    /// columns of the pivots, in increasing order, followed by the other columns, in increasing
    /// order; and $C$ is an $r \times (w - r)$ matrix. For each $k < w - r$, the vector with 1 in
    /// position $Q_{r + k}$, the element $C_{j, k}$ in position $Q_j$ for each $j < r$, and 0
    /// elsewhere is in the right nullspace, and these $w - r$ vectors form the basis returned by
    /// [`mod_nullspace`](crate::num::linear_algebra::traits::ModNullspace). If $E$ is the matrix in
    /// row echelon form of a PLE decomposition of $A$, with $E_1$ its pivot columns and $E_2$ its
    /// other columns, then $C = -E_1^{-1}E_2$.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(hw\min(h, w) + w^3)$
    ///
    /// $M(h, w) = O(hw + w^2)$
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
    /// use malachite_base::num::linear_algebra::traits::ModNullspaceCompact;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// // The nullspace is spanned by (5, 1).
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 2, 4]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(7);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(c.to_string(), "[5]");
    ///
    /// // The nullspace is spanned by (6, 6, 1).
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(7);
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(c.to_string(), "[6; 6]");
    ///
    /// // The first column has no pivot.
    /// let a = UnsignedMatrix::<u8>::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(5);
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(c.to_string(), "[0, 3, 2]");
    ///
    /// // A matrix of full column rank has a trivial nullspace.
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 1; 4, 3]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(5);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(c.to_string(), "[]_{2,0}");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, except that it panics if an element is not
    /// reduced.
    #[inline]
    fn mod_nullspace_compact(self, m: T) -> Self::Output {
        mod_nullspace_compact_helper(self.clone(), m)
    }
}
