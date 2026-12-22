// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::InnerNatural::Small;
use crate::natural::Natural;
use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::linear_algebra::mod_lu_decomposition::{
    assert_reduced, non_invertible_pivot,
};
use crate::natural_matrix::linear_algebra::mod_ple_decomposition::ple_in_place;
use crate::natural_matrix::linear_algebra::mod_strong_echelon_form::to_limb_matrix;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::{
    ModLeftNullspaceCompact, ModSolveLowerTriangularRight,
};
use malachite_base::num::modular::traits::ModNegAssign;

fn mod_left_nullspace_compact_helper(
    mut a: NaturalMatrix,
    m: &Natural,
) -> (Vec<u64>, NaturalMatrix) {
    assert_reduced(&a, m);
    if let Natural(Small(small_m)) = *m {
        let (rows, x) = to_limb_matrix(&a).mod_left_nullspace_compact(small_m);
        return (rows, NaturalMatrix::from(x));
    }
    let (pq, r) = ple_in_place(&mut a, m).unwrap_or_else(|| non_invertible_pivot(m));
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
    let mut x = vec![Natural::ZERO; d * r];
    if r != 0 && d != 0 {
        // L1, the unit lower triangular block of the first `r` rows of L, and L2, its other rows.
        let mut l1 = Vec::with_capacity(r * r);
        for i in 0..r {
            for j in 0..r {
                l1.push(if j < i {
                    a.elements[i * width + j].clone()
                } else {
                    Natural::ZERO
                });
            }
        }
        let mut l2 = Vec::with_capacity(d * r);
        for i in r..height {
            l2.extend_from_slice(&a.elements[i * width..i * width + r]);
        }
        let mut block = NaturalMatrix {
            elements: l1,
            height: r,
            width: r,
        }
        .mod_solve_lower_triangular_right(
            NaturalMatrix {
                elements: l2,
                height: d,
                width: r,
            },
            m,
            true,
        );
        for y in &mut block.elements {
            y.mod_neg_assign(m);
        }
        // Column t of the result is the column of the block for the row `rows[t]`.
        for (k, row) in x.chunks_exact_mut(r).enumerate() {
            for (t, y) in row.iter_mut().enumerate() {
                *y = core::mem::take(&mut block.elements[k * r + pos[rows[t]]]);
            }
        }
    }
    (
        rows.into_iter().map(u64::exact_from).collect(),
        NaturalMatrix {
            elements: x,
            height: d,
            width: r,
        },
    )
}

impl ModLeftNullspaceCompact<Natural> for NaturalMatrix {
    type Output = (Vec<u64>, Self);

    /// Computes a compact basis of the left nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by value and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(R, X)$, where $R$ is a permutation of $0, 1,
    /// \ldots, h - 1$: the rows of the row rank profile of $A$ (the rows of the pivots of a PLE
    /// decomposition), in increasing order, followed by the other rows, in increasing order; and
    /// $X$ is an $(h - r) \times r$ matrix. For each $k < h - r$, the vector with 1 in position
    /// $R_{r + k}$, the element $X_{k, t}$ in position $R_t$ for each $t < r$, and 0 elsewhere is
    /// in the left nullspace, and these $h - r$ vectors form a basis of it. If $L$ is the lower
    /// triangular matrix of a PLE decomposition of $A$, with $L_1$ its first $r$ rows and $L_2$ the
    /// others, then the columns of $X$ are those of $-L_2L_1^{-1}$, reordered. When $m$ fits in a
    /// limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + h^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + h^2)b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, $w$ is its
    /// width, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModLeftNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The second row is twice the first, so the left nullspace is spanned by (5, 1, 0).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (rows, x) = a.mod_left_nullspace_compact(Natural::from(7u32));
    /// assert_eq!(rows, &[0, 2, 1]);
    /// assert_eq!(x.to_string(), "[5, 0]");
    ///
    /// // The pivots are in rows 1 and 3.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (rows, x) = a.mod_left_nullspace_compact(Natural::from(5u32));
    /// assert_eq!(rows, &[1, 3, 0, 2]);
    /// assert_eq!(x.to_string(), "[0, 0; 3, 0]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_left_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_left_nullspace_compact(self, m: Natural) -> Self::Output {
        mod_left_nullspace_compact_helper(self, &m)
    }
}

impl ModLeftNullspaceCompact<&Natural> for NaturalMatrix {
    type Output = (Vec<u64>, Self);

    /// Computes a compact basis of the left nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by value and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(R, X)$, where $R$ is a permutation of $0, 1,
    /// \ldots, h - 1$: the rows of the row rank profile of $A$ (the rows of the pivots of a PLE
    /// decomposition), in increasing order, followed by the other rows, in increasing order; and
    /// $X$ is an $(h - r) \times r$ matrix. For each $k < h - r$, the vector with 1 in position
    /// $R_{r + k}$, the element $X_{k, t}$ in position $R_t$ for each $t < r$, and 0 elsewhere is
    /// in the left nullspace, and these $h - r$ vectors form a basis of it. If $L$ is the lower
    /// triangular matrix of a PLE decomposition of $A$, with $L_1$ its first $r$ rows and $L_2$ the
    /// others, then the columns of $X$ are those of $-L_2L_1^{-1}$, reordered. When $m$ fits in a
    /// limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + h^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + h^2)b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, $w$ is its
    /// width, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModLeftNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The second row is twice the first, so the left nullspace is spanned by (5, 1, 0).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (rows, x) = a.mod_left_nullspace_compact(&Natural::from(7u32));
    /// assert_eq!(rows, &[0, 2, 1]);
    /// assert_eq!(x.to_string(), "[5, 0]");
    ///
    /// // The pivots are in rows 1 and 3.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (rows, x) = a.mod_left_nullspace_compact(&Natural::from(5u32));
    /// assert_eq!(rows, &[1, 3, 0, 2]);
    /// assert_eq!(x.to_string(), "[0, 0; 3, 0]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_left_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_left_nullspace_compact(self, m: &Natural) -> Self::Output {
        mod_left_nullspace_compact_helper(self, m)
    }
}

impl ModLeftNullspaceCompact<Natural> for &NaturalMatrix {
    type Output = (Vec<u64>, NaturalMatrix);

    /// Computes a compact basis of the left nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by reference and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(R, X)$, where $R$ is a permutation of $0, 1,
    /// \ldots, h - 1$: the rows of the row rank profile of $A$ (the rows of the pivots of a PLE
    /// decomposition), in increasing order, followed by the other rows, in increasing order; and
    /// $X$ is an $(h - r) \times r$ matrix. For each $k < h - r$, the vector with 1 in position
    /// $R_{r + k}$, the element $X_{k, t}$ in position $R_t$ for each $t < r$, and 0 elsewhere is
    /// in the left nullspace, and these $h - r$ vectors form a basis of it. If $L$ is the lower
    /// triangular matrix of a PLE decomposition of $A$, with $L_1$ its first $r$ rows and $L_2$ the
    /// others, then the columns of $X$ are those of $-L_2L_1^{-1}$, reordered. When $m$ fits in a
    /// limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + h^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + h^2)b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, $w$ is its
    /// width, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModLeftNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The second row is twice the first, so the left nullspace is spanned by (5, 1, 0).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (rows, x) = (&a).mod_left_nullspace_compact(Natural::from(7u32));
    /// assert_eq!(rows, &[0, 2, 1]);
    /// assert_eq!(x.to_string(), "[5, 0]");
    ///
    /// // The pivots are in rows 1 and 3.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (rows, x) = (&a).mod_left_nullspace_compact(Natural::from(5u32));
    /// assert_eq!(rows, &[1, 3, 0, 2]);
    /// assert_eq!(x.to_string(), "[0, 0; 3, 0]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_left_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_left_nullspace_compact(self, m: Natural) -> Self::Output {
        mod_left_nullspace_compact_helper(self.clone(), &m)
    }
}

impl ModLeftNullspaceCompact<&Natural> for &NaturalMatrix {
    type Output = (Vec<u64>, NaturalMatrix);

    /// Computes a compact basis of the left nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by reference and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(R, X)$, where $R$ is a permutation of $0, 1,
    /// \ldots, h - 1$: the rows of the row rank profile of $A$ (the rows of the pivots of a PLE
    /// decomposition), in increasing order, followed by the other rows, in increasing order; and
    /// $X$ is an $(h - r) \times r$ matrix. For each $k < h - r$, the vector with 1 in position
    /// $R_{r + k}$, the element $X_{k, t}$ in position $R_t$ for each $t < r$, and 0 elsewhere is
    /// in the left nullspace, and these $h - r$ vectors form a basis of it. If $L$ is the lower
    /// triangular matrix of a PLE decomposition of $A$, with $L_1$ its first $r$ rows and $L_2$ the
    /// others, then the columns of $X$ are those of $-L_2L_1^{-1}$, reordered. When $m$ fits in a
    /// limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + h^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + h^2)b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, $w$ is its
    /// width, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if any element of the matrix is greater than or equal to `m`, or if a
    /// pivot is not invertible modulo `m`, which can only happen if `m` is composite.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModLeftNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The second row is twice the first, so the left nullspace is spanned by (5, 1, 0).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (rows, x) = (&a).mod_left_nullspace_compact(&Natural::from(7u32));
    /// assert_eq!(rows, &[0, 2, 1]);
    /// assert_eq!(x.to_string(), "[5, 0]");
    ///
    /// // The pivots are in rows 1 and 3.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (rows, x) = (&a).mod_left_nullspace_compact(&Natural::from(5u32));
    /// assert_eq!(rows, &[1, 3, 0, 2]);
    /// assert_eq!(x.to_string(), "[0, 0; 3, 0]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_left_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_left_nullspace_compact(self, m: &Natural) -> Self::Output {
        mod_left_nullspace_compact_helper(self.clone(), m)
    }
}
