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
use crate::natural_matrix::linear_algebra::mod_solve_lower_triangular_right::*;
use crate::natural_matrix::linear_algebra::mod_strong_echelon_form::to_limb_matrix;
use malachite_base::matrix::Matrix;
use malachite_base::num::linear_algebra::traits::{
    ModSolveLowerTriangular, ModSolveUpperTriangularRight,
};

fn mod_solve_upper_triangular_right_in_place(
    u: &NaturalMatrix,
    b: &mut NaturalMatrix,
    m: &Natural,
    unit: bool,
) {
    assert_right_triangular_arguments(u, b, m);
    *b = if let Natural(Small(small_m)) = *m {
        NaturalMatrix::from(to_limb_matrix(u).mod_solve_upper_triangular_right(
            to_limb_matrix(b),
            small_m,
            unit,
        ))
    } else {
        // XU = B exactly when U^T X^T = B^T, and U^T is lower triangular.
        u.transpose()
            .mod_solve_lower_triangular(b.transpose(), m, unit)
            .transpose()
    };
}

impl ModSolveUpperTriangularRight<Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix, the right-hand side, and the modulus by value.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. $U$ must be square, and
    /// $B$ must have the same width. Only the elements of $U$ on and above its diagonal are used;
    /// the ones below it are ignored. If `unit_diagonal` is `true`, the diagonal elements are taken
    /// to be 1 and are ignored too; otherwise, each must be invertible modulo $m$. Either way, the
    /// solution is unique. If $U$ is $n \times n$ and $B$ is $k \times n$, then $X$ is the $k
    /// \times n$ matrix with
    ///
    /// $$
    /// X_{ij} = d_j^{-1} \left ( B_{ij} - \sum_{l=0}^{j-1} X_{il}U_{lj} \right ) \bmod m,
    /// $$
    ///
    /// where $d_j$ is 1 if `unit_diagonal` is `true` and $U_{jj}$ otherwise. When $m$ fits in a
    /// limb, the solution is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs; otherwise,
    /// since $XU = B$ exactly when $U^T X^T = B^T$, the transposed system is solved with
    /// [`ModSolveLowerTriangular`].
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(
        self,
        mut b: Self,
        m: Natural,
        unit_diagonal: bool,
    ) -> Self {
        mod_solve_upper_triangular_right_in_place(&self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveUpperTriangularRight<Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix by value, the right-hand side by value, and the modulus by
    /// reference.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(
        self,
        mut b: Self,
        m: &Natural,
        unit_diagonal: bool,
    ) -> Self {
        mod_solve_upper_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl ModSolveUpperTriangularRight<&Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix by value, the right-hand side by reference, and the modulus by
    /// value.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(self, b: &Self, m: Natural, unit_diagonal: bool) -> Self {
        let mut b = b.clone();
        mod_solve_upper_triangular_right_in_place(&self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveUpperTriangularRight<&Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix by value, the right-hand side by reference, and the modulus by
    /// reference.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(self, b: &Self, m: &Natural, unit_diagonal: bool) -> Self {
        let mut b = b.clone();
        mod_solve_upper_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl ModSolveUpperTriangularRight<NaturalMatrix, Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by value, and the modulus by
    /// value.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(
        self,
        mut b: NaturalMatrix,
        m: Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        mod_solve_upper_triangular_right_in_place(self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveUpperTriangularRight<NaturalMatrix, &Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by value, and the modulus by
    /// reference.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(
        self,
        mut b: NaturalMatrix,
        m: &Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        mod_solve_upper_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}

impl ModSolveUpperTriangularRight<&NaturalMatrix, Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by reference, and the modulus
    /// by value.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(
        self,
        b: &NaturalMatrix,
        m: Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        let mut b = b.clone();
        mod_solve_upper_triangular_right_in_place(self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveUpperTriangularRight<&NaturalMatrix, &Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by reference, and the modulus
    /// by reference.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $U$ is not square, if the widths of $U$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $U$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveUpperTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    fn mod_solve_upper_triangular_right(
        self,
        b: &NaturalMatrix,
        m: &Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        let mut b = b.clone();
        mod_solve_upper_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}
