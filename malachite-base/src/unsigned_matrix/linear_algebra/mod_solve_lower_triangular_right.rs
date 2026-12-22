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
use crate::num::linear_algebra::traits::ModSolveLowerTriangularRight;
use crate::num::modular::traits::ModIsReduced;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::linear_algebra::mod_solve_lower_triangular::*;
use crate::unsigned_matrix::modular::mod_mul_matrix::classical::Strides;
use crate::unsigned_matrix::modular::mod_mul_matrix::strassen::{BlockRef, block};
use crate::unsigned_matrix::modular::mod_mul_matrix::*;
use crate::unsigned_vector::modular::mod_dot::{ModData, dot_sum};
use alloc::vec;
use alloc::vec::Vec;

// The number of columns of the triangular block that are copied to rows at a time, for the dot
// products of the classical algorithm.
//
// This is `TRSM_RIGHT_BLOCK` from `nmod_mat/solve_tril_right.c`, FLINT 3.7.0-dev.
pub(crate) const SOLVE_TRI_RIGHT_BLOCK: usize = 64;

// Solves X `l` = B modulo `m` by substitution, where `l` is an `n` by `n` lower triangular block
// and `xs` holds the `k` by `n` matrix B, with its rows `stride` elements apart, which is replaced
// by X. Each row of X is computed from its last element to its first: element j is B's minus the
// dot product of the later elements of the row with column j of `l` below the diagonal, divided by
// the diagonal element. For the dot products, the columns of `l` are copied to rows,
// `SOLVE_TRI_RIGHT_BLOCK` of them at a time, starting with the last ones, and each block serves
// every row of X.
//
// This is equivalent to `nmod_mat_solve_tril_right_classical` from `nmod_mat/solve_tril_right.c`,
// FLINT 3.7.0-dev, where `xs` is both `X` and `B`, without the delayed reductions that FLINT
// chooses for some shapes. The results are the same.
fn solve_lower_right_classical<T: PrimitiveUnsigned>(
    xs: &mut [T],
    stride: usize,
    l: BlockRef<'_, T>,
    n: usize,
    k: usize,
    m: T,
    unit: bool,
) {
    if n == 0 || k == 0 {
        return;
    }
    let inverses: Vec<T> = if unit {
        Vec::new()
    } else {
        (0..n).map(|j| diagonal_inverse(l, j, m)).collect()
    };
    let d = ModData::new(m, n);
    let mut columns = vec![T::ZERO; n.min(SOLVE_TRI_RIGHT_BLOCK) * n];
    let mut j_end = n;
    while j_end != 0 {
        let j_start = j_end.saturating_sub(SOLVE_TRI_RIGHT_BLOCK);
        for j in j_start..j_end {
            let column = &mut columns[(j - j_start) * n..(j - j_start + 1) * n];
            for (t, c) in column.iter_mut().enumerate().skip(j + 1) {
                *c = l.row(t, j + 1)[j];
            }
        }
        for i in 0..k {
            let x = &mut xs[i * stride..i * stride + n];
            for j in (j_start..j_end).rev() {
                let column = &columns[(j - j_start) * n + j + 1..(j - j_start + 1) * n];
                let mut y = x[j].mod_sub(d.reduce_sum(dot_sum(column, &x[j + 1..], &d)), m);
                if !unit {
                    y.mod_mul_assign(inverses[j], m);
                }
                x[j] = y;
            }
        }
        j_end = j_start;
    }
}

// Solves X `l` = B modulo `m` by splitting `l` in half, where `l` is an `n` by `n` lower triangular
// block and `xs` holds the `k` by `n` matrix B, with its rows `stride` elements apart, which is
// replaced by X. With `l` = [A 0; C D], X = [X_1 X_2], and B = [B_1 B_2], X_2 = B_2 D^-1, and then
// X_1 = (B_1 - X_2 C) A^-1.
//
// This is equivalent to `nmod_mat_solve_tril_right_recursive` from `nmod_mat/solve_tril_right.c`,
// FLINT 3.7.0-dev, where `xs` is both `X` and `B`, with X_2 and C copied for their product rather
// than referenced through windows.
fn solve_lower_right_recursive<T: PrimitiveUnsigned>(
    xs: &mut [T],
    stride: usize,
    l: BlockRef<'_, T>,
    n: usize,
    k: usize,
    m: T,
    unit: bool,
) {
    if n == 0 || k == 0 {
        return;
    }
    let r = n >> 1;
    let ld = BlockRef {
        row: l.row + r,
        column: l.column + r,
        ..l
    };
    solve_lower_right(&mut xs[r..], stride, ld, n - r, k, m, unit);
    let x_2 = block(xs, stride, 0..k, r..n);
    let c = block(l.xs, l.width, l.row + r..l.row + n, l.column..l.column + r);
    matrix_mod_add_or_sub_mul(
        xs,
        ModMulOp::Sub,
        &x_2,
        Strides {
            out: stride,
            xs: n - r,
        },
        &c,
        ProductShape {
            ar: k,
            br: n - r,
            bc: r,
        },
        m,
    );
    solve_lower_right(xs, stride, l, r, k, m, unit);
}

// Solves X `l` = B modulo `m`, where `l` is an `n` by `n` lower triangular block and `xs` holds the
// `k` by `n` matrix B, with its rows `stride` elements apart, which is replaced by X. As for the
// left solves, the classical algorithm is used when `n` or `k` is below 64.
//
// This is equivalent to `nmod_mat_solve_tril_right` from `nmod_mat/solve_tril_right.c`, FLINT
// 3.7.0-dev, where `xs` is both `X` and `B`, except that the choice of algorithm follows the
// cutoffs of `nmod_mat_solve_tril` from FLINT 3.6.0.
pub(crate) fn solve_lower_right<T: PrimitiveUnsigned>(
    xs: &mut [T],
    stride: usize,
    l: BlockRef<'_, T>,
    n: usize,
    k: usize,
    m: T,
    unit: bool,
) {
    if n < SOLVE_TRI_ROWS_CUTOFF || k < SOLVE_TRI_COLUMNS_CUTOFF {
        solve_lower_right_classical(xs, stride, l, n, k, m, unit);
    } else {
        solve_lower_right_recursive(xs, stride, l, n, k, m, unit);
    }
}

// Checks the arguments of a triangular solve on the right: `m` is positive, the triangular matrix
// is square and as wide as the right-hand side, and the elements of both are reduced.
pub(crate) fn assert_right_triangular_arguments<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    b: &UnsignedMatrix<T>,
    m: T,
) {
    assert_ne!(m, T::ZERO, "m cannot be zero");
    assert_eq!(a.height, a.width, "the triangular matrix must be square");
    assert_eq!(
        a.width, b.width,
        "the width of the triangular matrix must equal the width of the right-hand side"
    );
    assert!(
        a.mod_is_reduced(&m),
        "the triangular matrix must be reduced mod m, but {a} has an element >= {m}"
    );
    assert!(
        b.mod_is_reduced(&m),
        "the right-hand side must be reduced mod m, but {b} has an element >= {m}"
    );
}

fn mod_solve_lower_triangular_right_in_place<T: PrimitiveUnsigned>(
    l: &UnsignedMatrix<T>,
    b: &mut UnsignedMatrix<T>,
    m: T,
    unit: bool,
) {
    assert_right_triangular_arguments(l, b, m);
    if m == T::ONE {
        // Every element of `b` is 0.
        return;
    }
    let lr = BlockRef {
        xs: &l.elements,
        width: l.width,
        row: 0,
        column: 0,
    };
    solve_lower_right(&mut b.elements, b.width, lr, l.height, b.height, m, unit);
}

impl<T: PrimitiveUnsigned> ModSolveLowerTriangularRight<Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`UnsignedMatrix`],
    /// taking both by value.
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
    /// where $d_j$ is 1 if `unit_diagonal` is `true` and $L_{jj}$ otherwise.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, 7, false).to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, 7, true).to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(b, 7, false).to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_tril_right` from `nmod_mat/solve_tril_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_lower_triangular_right(self, mut b: Self, m: T, unit_diagonal: bool) -> Self {
        mod_solve_lower_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl<T: PrimitiveUnsigned> ModSolveLowerTriangularRight<&Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`UnsignedMatrix`],
    /// taking the triangular matrix by value and the right-hand side by reference.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, 7, false).to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, 7, true).to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_lower_triangular_right(&b, 7, false).to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_tril_right` from `nmod_mat/solve_tril_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_lower_triangular_right(self, b: &Self, m: T, unit_diagonal: bool) -> Self {
        let mut b = b.clone();
        mod_solve_lower_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl<T: PrimitiveUnsigned> ModSolveLowerTriangularRight<UnsignedMatrix<T>, T>
    for &UnsignedMatrix<T>
{
    type Output = UnsignedMatrix<T>;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`UnsignedMatrix`],
    /// taking the triangular matrix by reference and the right-hand side by value.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, 7, false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, 7, true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(b, 7, false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_tril_right` from `nmod_mat/solve_tril_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_lower_triangular_right(
        self,
        mut b: UnsignedMatrix<T>,
        m: T,
        unit_diagonal: bool,
    ) -> UnsignedMatrix<T> {
        mod_solve_lower_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}

impl<T: PrimitiveUnsigned> ModSolveLowerTriangularRight<&UnsignedMatrix<T>, T>
    for &UnsignedMatrix<T>
{
    type Output = UnsignedMatrix<T>;

    /// Solves $XL = B$ modulo $m$ for $X$, where $L$ is a lower triangular [`UnsignedMatrix`],
    /// taking the triangular matrix by reference and the right-hand side by reference.
    ///
    /// See the documentation for the [`ModSolveLowerTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $L$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, 7, false)
    ///         .to_string(),
    ///     "[5, 4]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, 7, true)
    ///         .to_string(),
    ///     "[2, 2]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 0; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_lower_triangular_right(&b, 7, false)
    ///         .to_string(),
    ///     "[4, 0; 4, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_tril_right` from `nmod_mat/solve_tril_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_lower_triangular_right(
        self,
        b: &UnsignedMatrix<T>,
        m: T,
        unit_diagonal: bool,
    ) -> UnsignedMatrix<T> {
        let mut b = b.clone();
        mod_solve_lower_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}
