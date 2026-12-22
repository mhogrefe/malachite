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
use alloc::vec::Vec;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::{ModNullspaceCompact, ModSolveUpperTriangular};
use malachite_base::num::modular::traits::ModNegAssign;

fn mod_nullspace_compact_helper(mut a: NaturalMatrix, m: &Natural) -> (Vec<u64>, NaturalMatrix) {
    assert_reduced(&a, m);
    if let Natural(Small(small_m)) = *m {
        let (q, c) = to_limb_matrix(&a).mod_nullspace_compact(small_m);
        return (q, NaturalMatrix::from(c));
    }
    let (pq, r) = ple_in_place(&mut a, m).unwrap_or_else(|| non_invertible_pivot(m));
    let width = a.width;
    let q = &pq[a.height..];
    let d = width - r;
    // E2: the elements of E in the columns without a pivot, which are zero before the pivot of each
    // row; and E1, the upper triangular block of the pivot columns.
    let mut c = Vec::with_capacity(r * d);
    let mut e1 = Vec::with_capacity(r * r);
    for (i, &qi) in q[..r].iter().enumerate() {
        for &col in &q[r..] {
            c.push(if col > qi {
                a.elements[i * width + col].clone()
            } else {
                Natural::ZERO
            });
        }
        for (j, &qj) in q[..r].iter().enumerate() {
            e1.push(if j >= i {
                a.elements[i * width + qj].clone()
            } else {
                Natural::ZERO
            });
        }
    }
    let mut c = NaturalMatrix {
        elements: c,
        height: r,
        width: d,
    };
    if r != 0 && d != 0 {
        c = NaturalMatrix {
            elements: e1,
            height: r,
            width: r,
        }
        .mod_solve_upper_triangular(c, m, false);
        for x in &mut c.elements {
            x.mod_neg_assign(m);
        }
    }
    (q.iter().map(|&x| u64::exact_from(x)).collect(), c)
}

impl ModNullspaceCompact<Natural> for NaturalMatrix {
    type Output = (Vec<u64>, Self);

    /// Computes a compact basis of the right nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by value and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(Q, C)$, where $Q$ is the permutation of $0, 1,
    /// \ldots, w - 1$ returned by
    /// [`mod_ple_decomposition`](malachite_base::num::linear_algebra::traits::ModPleDecomposition):
    /// the columns of the pivots, in increasing order, followed by the other columns, in increasing
    /// order; and $C$ is an $r \times (w - r)$ matrix. For each $k < w - r$, the vector with 1 in
    /// position $Q_{r + k}$, the element $C_{j, k}$ in position $Q_j$ for each $j < r$, and 0
    /// elsewhere is in the right nullspace, and these $w - r$ vectors form a basis of it. If $E$ is
    /// the matrix in row echelon form of a PLE decomposition of $A$, with $E_1$ its pivot columns
    /// and $E_2$ its other columns, then $C = -E_1^{-1}E_2$. When $m$ fits in a limb, the result is
    /// computed as for [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of
    /// limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + w^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + w^2)b)$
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
    /// use malachite_base::num::linear_algebra::traits::ModNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The nullspace is spanned by (6, 6, 1).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(Natural::from(7u32));
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(c.to_string(), "[6; 6]");
    ///
    /// // The first column has no pivot.
    /// let a = NaturalMatrix::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(Natural::from(5u32));
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(c.to_string(), "[0, 3, 2]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_nullspace_compact(self, m: Natural) -> Self::Output {
        mod_nullspace_compact_helper(self, &m)
    }
}

impl ModNullspaceCompact<&Natural> for NaturalMatrix {
    type Output = (Vec<u64>, Self);

    /// Computes a compact basis of the right nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by value and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(Q, C)$, where $Q$ is the permutation of $0, 1,
    /// \ldots, w - 1$ returned by
    /// [`mod_ple_decomposition`](malachite_base::num::linear_algebra::traits::ModPleDecomposition):
    /// the columns of the pivots, in increasing order, followed by the other columns, in increasing
    /// order; and $C$ is an $r \times (w - r)$ matrix. For each $k < w - r$, the vector with 1 in
    /// position $Q_{r + k}$, the element $C_{j, k}$ in position $Q_j$ for each $j < r$, and 0
    /// elsewhere is in the right nullspace, and these $w - r$ vectors form a basis of it. If $E$ is
    /// the matrix in row echelon form of a PLE decomposition of $A$, with $E_1$ its pivot columns
    /// and $E_2$ its other columns, then $C = -E_1^{-1}E_2$. When $m$ fits in a limb, the result is
    /// computed as for [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of
    /// limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + w^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + w^2)b)$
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
    /// use malachite_base::num::linear_algebra::traits::ModNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The nullspace is spanned by (6, 6, 1).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(&Natural::from(7u32));
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(c.to_string(), "[6; 6]");
    ///
    /// // The first column has no pivot.
    /// let a = NaturalMatrix::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (q, c) = a.mod_nullspace_compact(&Natural::from(5u32));
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(c.to_string(), "[0, 3, 2]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_nullspace_compact(self, m: &Natural) -> Self::Output {
        mod_nullspace_compact_helper(self, m)
    }
}

impl ModNullspaceCompact<Natural> for &NaturalMatrix {
    type Output = (Vec<u64>, NaturalMatrix);

    /// Computes a compact basis of the right nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by reference and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(Q, C)$, where $Q$ is the permutation of $0, 1,
    /// \ldots, w - 1$ returned by
    /// [`mod_ple_decomposition`](malachite_base::num::linear_algebra::traits::ModPleDecomposition):
    /// the columns of the pivots, in increasing order, followed by the other columns, in increasing
    /// order; and $C$ is an $r \times (w - r)$ matrix. For each $k < w - r$, the vector with 1 in
    /// position $Q_{r + k}$, the element $C_{j, k}$ in position $Q_j$ for each $j < r$, and 0
    /// elsewhere is in the right nullspace, and these $w - r$ vectors form a basis of it. If $E$ is
    /// the matrix in row echelon form of a PLE decomposition of $A$, with $E_1$ its pivot columns
    /// and $E_2$ its other columns, then $C = -E_1^{-1}E_2$. When $m$ fits in a limb, the result is
    /// computed as for [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of
    /// limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + w^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + w^2)b)$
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
    /// use malachite_base::num::linear_algebra::traits::ModNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The nullspace is spanned by (6, 6, 1).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(Natural::from(7u32));
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(c.to_string(), "[6; 6]");
    ///
    /// // The first column has no pivot.
    /// let a = NaturalMatrix::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(Natural::from(5u32));
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(c.to_string(), "[0, 3, 2]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_nullspace_compact(self, m: Natural) -> Self::Output {
        mod_nullspace_compact_helper(self.clone(), &m)
    }
}

impl ModNullspaceCompact<&Natural> for &NaturalMatrix {
    type Output = (Vec<u64>, NaturalMatrix);

    /// Computes a compact basis of the right nullspace of a [`NaturalMatrix`] modulo a prime $m$,
    /// taking the matrix by reference and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If the $h \times w$ matrix
    /// $A$ has rank $r$, the result is a pair $(Q, C)$, where $Q$ is the permutation of $0, 1,
    /// \ldots, w - 1$ returned by
    /// [`mod_ple_decomposition`](malachite_base::num::linear_algebra::traits::ModPleDecomposition):
    /// the columns of the pivots, in increasing order, followed by the other columns, in increasing
    /// order; and $C$ is an $r \times (w - r)$ matrix. For each $k < w - r$, the vector with 1 in
    /// position $Q_{r + k}$, the element $C_{j, k}$ in position $Q_j$ for each $j < r$, and 0
    /// elsewhere is in the right nullspace, and these $w - r$ vectors form a basis of it. If $E$ is
    /// the matrix in row echelon form of a PLE decomposition of $A$, with $E_1$ its pivot columns
    /// and $E_2$ its other columns, then $C = -E_1^{-1}E_2$. When $m$ fits in a limb, the result is
    /// computed as for [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of
    /// limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the result is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O((hw\min(h, w) + w^3) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O((hw + w^2)b)$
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
    /// use malachite_base::num::linear_algebra::traits::ModNullspaceCompact;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// // The nullspace is spanned by (6, 6, 1).
    /// let a = NaturalMatrix::from_str("[1, 2, 3; 2, 4, 6; 1, 0, 1]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(&Natural::from(7u32));
    /// assert_eq!(q, &[0, 1, 2]);
    /// assert_eq!(c.to_string(), "[6; 6]");
    ///
    /// // The first column has no pivot.
    /// let a = NaturalMatrix::from_str("[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]").unwrap();
    /// let (q, c) = (&a).mod_nullspace_compact(&Natural::from(5u32));
    /// assert_eq!(q, &[1, 0, 2, 3]);
    /// assert_eq!(c.to_string(), "[0, 3, 2]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` followed by `nmod_mat_ple_nullspace_compact` from
    /// `nmod_mat/ple_nullspace.c`, FLINT 3.7.0-dev, for moduli of any size, except that it panics
    /// if an element is not reduced.
    #[inline]
    fn mod_nullspace_compact(self, m: &Natural) -> Self::Output {
        mod_nullspace_compact_helper(self.clone(), m)
    }
}
