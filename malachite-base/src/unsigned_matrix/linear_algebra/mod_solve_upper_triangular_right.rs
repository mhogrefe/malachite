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
use crate::num::linear_algebra::traits::ModSolveUpperTriangularRight;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::linear_algebra::mod_solve_lower_triangular::*;
use crate::unsigned_matrix::linear_algebra::mod_solve_lower_triangular_right::*;
use crate::unsigned_matrix::modular::mod_mul_matrix::classical::Strides;
use crate::unsigned_matrix::modular::mod_mul_matrix::strassen::{BlockRef, block};
use crate::unsigned_matrix::modular::mod_mul_matrix::*;
use crate::unsigned_vector::modular::mod_dot::{ModData, dot_sum};
use alloc::vec;
use alloc::vec::Vec;

// Solves X `u` = B modulo `m` by substitution, where `u` is an `n` by `n` upper triangular block
// and `xs` holds the `k` by `n` matrix B, with its rows `stride` elements apart, which is replaced
// by X. Each row of X is computed from its first element to its last: element j is B's minus the
// dot product of the earlier elements of the row with column j of `u` above the diagonal, divided
// by the diagonal element. For the dot products, the columns of `u` are copied to rows,
// `SOLVE_TRI_RIGHT_BLOCK` of them at a time, and each block serves every row of X.
//
// This is equivalent to `nmod_mat_solve_triu_right_classical` from `nmod_mat/solve_triu_right.c`,
// FLINT 3.7.0-dev, where `xs` is both `X` and `B`, without the delayed reductions that FLINT
// chooses for some shapes. The results are the same.
fn solve_upper_right_classical<T: PrimitiveUnsigned>(
    xs: &mut [T],
    stride: usize,
    u: BlockRef<'_, T>,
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
        (0..n).map(|j| diagonal_inverse(u, j, m)).collect()
    };
    let d = ModData::new(m, n);
    let mut columns = vec![T::ZERO; n.min(SOLVE_TRI_RIGHT_BLOCK) * n];
    let mut j_start = 0;
    while j_start != n {
        let j_end = (j_start + SOLVE_TRI_RIGHT_BLOCK).min(n);
        for j in j_start..j_end {
            let column = &mut columns[(j - j_start) * n..(j - j_start) * n + j];
            for (t, c) in column.iter_mut().enumerate() {
                *c = u.row(t, j + 1)[j];
            }
        }
        for i in 0..k {
            let x = &mut xs[i * stride..i * stride + n];
            for j in j_start..j_end {
                let column = &columns[(j - j_start) * n..(j - j_start) * n + j];
                let mut y = x[j].mod_sub(d.reduce_sum(dot_sum(column, &x[..j], &d)), m);
                if !unit {
                    y.mod_mul_assign(inverses[j], m);
                }
                x[j] = y;
            }
        }
        j_start = j_end;
    }
}

// Solves X `u` = B modulo `m` by splitting `u` in half, where `u` is an `n` by `n` upper triangular
// block and `xs` holds the `k` by `n` matrix B, with its rows `stride` elements apart, which is
// replaced by X. With `u` = [A C; 0 D], X = [X_1 X_2], and B = [B_1 B_2], X_1 = B_1 A^-1, and then
// X_2 = (B_2 - X_1 C) D^-1.
//
// This is equivalent to `nmod_mat_solve_triu_right_recursive` from `nmod_mat/solve_triu_right.c`,
// FLINT 3.7.0-dev, where `xs` is both `X` and `B`, with X_1 and C copied for their product rather
// than referenced through windows.
fn solve_upper_right_recursive<T: PrimitiveUnsigned>(
    xs: &mut [T],
    stride: usize,
    u: BlockRef<'_, T>,
    n: usize,
    k: usize,
    m: T,
    unit: bool,
) {
    if n == 0 || k == 0 {
        return;
    }
    let r = n >> 1;
    solve_upper_right(xs, stride, u, r, k, m, unit);
    let x_1 = block(xs, stride, 0..k, 0..r);
    let c = block(u.xs, u.width, u.row..u.row + r, u.column + r..u.column + n);
    matrix_mod_add_or_sub_mul(
        &mut xs[r..],
        ModMulOp::Sub,
        &x_1,
        Strides { out: stride, xs: r },
        &c,
        ProductShape {
            ar: k,
            br: r,
            bc: n - r,
        },
        m,
    );
    let ud = BlockRef {
        row: u.row + r,
        column: u.column + r,
        ..u
    };
    solve_upper_right(&mut xs[r..], stride, ud, n - r, k, m, unit);
}

// Solves X `u` = B modulo `m`, where `u` is an `n` by `n` upper triangular block and `xs` holds the
// `k` by `n` matrix B, with its rows `stride` elements apart, which is replaced by X. As for the
// left solves, the classical algorithm is used when `n` or `k` is below 64.
//
// This is equivalent to `nmod_mat_solve_triu_right` from `nmod_mat/solve_triu_right.c`, FLINT
// 3.7.0-dev, where `xs` is both `X` and `B`, except that the choice of algorithm follows the
// cutoffs of `nmod_mat_solve_triu` from FLINT 3.6.0.
pub(crate) fn solve_upper_right<T: PrimitiveUnsigned>(
    xs: &mut [T],
    stride: usize,
    u: BlockRef<'_, T>,
    n: usize,
    k: usize,
    m: T,
    unit: bool,
) {
    if n < SOLVE_TRI_ROWS_CUTOFF || k < SOLVE_TRI_COLUMNS_CUTOFF {
        solve_upper_right_classical(xs, stride, u, n, k, m, unit);
    } else {
        solve_upper_right_recursive(xs, stride, u, n, k, m, unit);
    }
}

fn mod_solve_upper_triangular_right_in_place<T: PrimitiveUnsigned>(
    u: &UnsignedMatrix<T>,
    b: &mut UnsignedMatrix<T>,
    m: T,
    unit: bool,
) {
    assert_right_triangular_arguments(u, b, m);
    if m == T::ONE {
        // Every element of `b` is 0.
        return;
    }
    let ur = BlockRef {
        xs: &u.elements,
        width: u.width,
        row: 0,
        column: 0,
    };
    solve_upper_right(&mut b.elements, b.width, ur, u.height, b.height, m, unit);
}

impl<T: PrimitiveUnsigned> ModSolveUpperTriangularRight<Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`UnsignedMatrix`],
    /// taking both by value.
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
    /// where $d_j$ is 1 if `unit_diagonal` is `true` and $U_{jj}$ otherwise.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, 7, false).to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, 7, true).to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(b, 7, false).to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_triu_right` from `nmod_mat/solve_triu_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_upper_triangular_right(self, mut b: Self, m: T, unit_diagonal: bool) -> Self {
        mod_solve_upper_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl<T: PrimitiveUnsigned> ModSolveUpperTriangularRight<&Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`UnsignedMatrix`],
    /// taking the triangular matrix by value and the right-hand side by reference.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, 7, false).to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, 7, true).to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     a.mod_solve_upper_triangular_right(&b, 7, false).to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_triu_right` from `nmod_mat/solve_triu_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_upper_triangular_right(self, b: &Self, m: T, unit_diagonal: bool) -> Self {
        let mut b = b.clone();
        mod_solve_upper_triangular_right_in_place(&self, &mut b, m, unit_diagonal);
        b
    }
}

impl<T: PrimitiveUnsigned> ModSolveUpperTriangularRight<UnsignedMatrix<T>, T>
    for &UnsignedMatrix<T>
{
    type Output = UnsignedMatrix<T>;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`UnsignedMatrix`],
    /// taking the triangular matrix by reference and the right-hand side by value.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, 7, false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, 7, true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(b, 7, false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_triu_right` from `nmod_mat/solve_triu_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_upper_triangular_right(
        self,
        mut b: UnsignedMatrix<T>,
        m: T,
        unit_diagonal: bool,
    ) -> UnsignedMatrix<T> {
        mod_solve_upper_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}

impl<T: PrimitiveUnsigned> ModSolveUpperTriangularRight<&UnsignedMatrix<T>, T>
    for &UnsignedMatrix<T>
{
    type Output = UnsignedMatrix<T>;

    /// Solves $XU = B$ modulo $m$ for $X$, where $U$ is an upper triangular [`UnsignedMatrix`],
    /// taking the triangular matrix by reference and the right-hand side by reference.
    ///
    /// See the documentation for the [`ModSolveUpperTriangularRight`] implementation that takes
    /// everything by value for details.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^2k)$
    ///
    /// $M(n, k) = O(n^2 + nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the width of $U$, and $k$ is the height
    /// of $B$.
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
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, 7, false)
    ///         .to_string(),
    ///     "[4, 1]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, 7, true)
    ///         .to_string(),
    ///     "[1, 6]"
    /// );
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[2, 3; 0, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 0, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_solve_upper_triangular_right(&b, 7, false)
    ///         .to_string(),
    ///     "[4, 4; 0, 2]"
    /// );
    /// ```
    ///
    /// This is equivalent to `nmod_mat_solve_triu_right` from `nmod_mat/solve_triu_right.c`, FLINT
    /// 3.7.0-dev, except that it panics if the dimensions are incompatible or an element is not
    /// reduced, which FLINT does not check.
    fn mod_solve_upper_triangular_right(
        self,
        b: &UnsignedMatrix<T>,
        m: T,
        unit_diagonal: bool,
    ) -> UnsignedMatrix<T> {
        let mut b = b.clone();
        mod_solve_upper_triangular_right_in_place(self, &mut b, m, unit_diagonal);
        b
    }
}
