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
use crate::natural_matrix::linear_algebra::mod_strong_echelon_form::to_limb_matrix;
use malachite_base::matrix::Matrix;
use malachite_base::num::linear_algebra::traits::{
    ModSolveLowerTriangularRight, ModSolveUpperTriangular,
};
use malachite_base::num::modular::traits::ModIsReduced;

// Checks the arguments of a triangular solve on the right: `m` is positive, the triangular matrix
// is square and as wide as the right-hand side, and the elements of both are reduced.
pub(crate) fn assert_right_triangular_arguments(a: &NaturalMatrix, b: &NaturalMatrix, m: &Natural) {
    assert_ne!(*m, 0u32, "m cannot be zero");
    assert_eq!(a.height, a.width, "the triangular matrix must be square");
    assert_eq!(
        a.width, b.width,
        "the width of the triangular matrix must equal the width of the right-hand side"
    );
    assert!(
        a.mod_is_reduced(m),
        "the triangular matrix must be reduced mod m, but {a} has an element >= {m}"
    );
    assert!(
        b.mod_is_reduced(m),
        "the right-hand side must be reduced mod m, but {b} has an element >= {m}"
    );
}

fn mod_solve_lower_triangular_right_in_place(
    l: &NaturalMatrix,
    b: &mut NaturalMatrix,
    m: &Natural,
    unit: bool,
) {
    assert_right_triangular_arguments(l, b, m);
    *b = if let Natural(Small(small_m)) = *m {
        NaturalMatrix::from(to_limb_matrix(l).mod_solve_lower_triangular_right(
            to_limb_matrix(b),
            small_m,
            unit,
        ))
    } else {
        // XL = B exactly when L^T X^T = B^T, and L^T is upper triangular.
        l.transpose()
            .mod_solve_upper_triangular(b.transpose(), m, unit)
            .transpose()
    };
}

impl ModSolveLowerTriangularRight<Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix, the right-hand side, and the modulus by value.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. $L$ must be square, and
    /// $B$ must have the same width. Only the elements of $L$ on and below its diagonal are used;
    /// the ones above it are ignored. If `unit_diagonal` is `true`, the diagonal elements are taken
    /// to be 1 and are ignored too; otherwise, each must be invertible modulo $m$. Either way, the
    /// solution is unique. If $L$ is $n \times n$ and $B$ is $k \times n$, then $X$ is the $k
    /// \times n$ matrix with
    ///
    /// $$
    /// X_{ij} = d_j^{-1} \left ( B_{ij} - \sum_{l=j+1}^{n-1} X_{il}L_{lj} \right ) \bmod m,
    /// $$
    ///
    /// where $d_j$ is 1 if `unit_diagonal` is `true` and $L_{jj}$ otherwise. When $m$ fits in a
    /// limb, the solution is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs; otherwise,
    /// since $XL = B$ exactly when $L^T X^T = B^T$, the transposed system is solved with
    /// [`ModSolveUpperTriangular`].
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(
        self,
        mut b: Self,
        m: Natural,
        unit_diagonal: bool,
    ) -> Self {
        mod_solve_lower_triangular_right_in_place(&self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveLowerTriangularRight<Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix by value, the right-hand side by value, and the modulus by
    /// reference.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(
        self,
        mut b: Self,
        m: &Natural,
        unit_diagonal: bool,
    ) -> Self {
        mod_solve_lower_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl ModSolveLowerTriangularRight<&Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix by value, the right-hand side by reference, and the modulus by
    /// value.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(self, b: &Self, m: Natural, unit_diagonal: bool) -> Self {
        let mut b = b.clone();
        mod_solve_lower_triangular_right_in_place(&self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveLowerTriangularRight<&Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix by value, the right-hand side by reference, and the modulus by
    /// reference.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(self, b: &Self, m: &Natural, unit_diagonal: bool) -> Self {
        let mut b = b.clone();
        mod_solve_lower_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl ModSolveLowerTriangularRight<NaturalMatrix, Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by value, and the modulus by
    /// value.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(
        self,
        mut b: NaturalMatrix,
        m: Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        mod_solve_lower_triangular_right_in_place(self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveLowerTriangularRight<NaturalMatrix, &Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by value, and the modulus by
    /// reference.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(
        self,
        mut b: NaturalMatrix,
        m: &Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        mod_solve_lower_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}

impl ModSolveLowerTriangularRight<&NaturalMatrix, Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by reference, and the modulus
    /// by value.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(
        self,
        b: &NaturalMatrix,
        m: Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        let mut b = b.clone();
        mod_solve_lower_triangular_right_in_place(self, &mut b, &m, unit_diagonal);
        b
    }
}

impl ModSolveLowerTriangularRight<&NaturalMatrix, &Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`NaturalMatrix`],
    /// taking the triangular matrix by reference, the right-hand side by reference, and the modulus
    /// by reference.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k, b) = O(n^2 k b \log b \log \log b)$
    ///
    /// $M(n, k, b) = O(n^2 b + nkb)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, $k$ is the height of
    /// $B$, and $b$ is `m.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if $L$ is not square, if the widths of $L$ and $B$ differ, if any
    /// element of either is greater than or equal to `m`, or if `unit_diagonal` is `false` and a
    /// diagonal element of $L$ is not invertible modulo `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, &Natural::from(7u32), true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, &Natural::from(7u32), false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    fn mod_solve_lower_triangular_right(
        self,
        b: &NaturalMatrix,
        m: &Natural,
        unit_diagonal: bool,
    ) -> NaturalMatrix {
        let mut b = b.clone();
        mod_solve_lower_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}
