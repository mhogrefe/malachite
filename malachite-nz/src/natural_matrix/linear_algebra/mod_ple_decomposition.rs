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

use crate::natural::InnerNatural::Small;
use crate::natural::Natural;
use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::linear_algebra::mod_lu_decomposition::{
    NaturalLuBlock, assert_reduced, non_invertible_pivot,
};
use crate::natural_matrix::linear_algebra::mod_strong_echelon_form::to_limb_matrix;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{AddMulAssign, DivModPrecomputed};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
use malachite_base::num::modular::traits::{ModInverse, ModMul};

// Writes the columns without a pivot, in increasing order, to `q[rank..width]`, after the pivot
// columns `q[..rank]`, which are in increasing order.
fn append_nonpivots(q: &mut [usize], width: usize, rank: usize) {
    let mut k = 0;
    let mut l = rank;
    for j in 0..width {
        if k < rank && q[k] == j {
            k += 1;
        } else {
            q[l] = j;
            l += 1;
        }
    }
}

// Computes the PLE decomposition of `a` modulo `m` in place by Gaussian elimination, column by
// column, and returns its rank, or `None` if a pivot is not invertible modulo `m`. The rows stay in
// place while they are eliminated: the row in logical position `i` is row `p[i]` of `a`, and
// bringing the pivot row to position `rank` is a rotation of `p[rank..=r]`; at the end, the rows
// are moved to their logical positions. Rows with a zero multiplier are not updated. Afterwards,
// `q[..rank]` holds the pivot columns, in increasing order, and `q[rank..width]` the other columns,
// in increasing order; the rows hold the multipliers of L in the first `rank` columns below the
// diagonal, and the rows of E from their pivot columns on. The reductions are delayed: each update
// adds (m - e) times a reduced element without reducing, and each column, and each new pivot row,
// is reduced just before it is read.
//
// This is equivalent to `_nmod_mat_ple_classical` from `nmod_mat/ple_classical.c`, FLINT 3.7.0-dev,
// without the inversion-free variant, for elements and moduli of any size, except that FLINT
// reduces each update immediately. The results are the same, since every element is reduced before
// it is read.
pub(crate) fn ple_classical(
    p: &mut [usize],
    q: &mut [usize],
    a: &mut NaturalLuBlock<'_>,
    m: &Natural,
) -> Option<usize> {
    let (height, width, stride) = (a.height, a.width, a.stride);
    for (i, x) in p[..height].iter_mut().enumerate() {
        *x = i;
    }
    let data = Natural::precompute_div_mod_data(m);
    let reduce = |x: &mut Natural| {
        if *x >= *m {
            *x = (&*x).div_mod_precomputed(m, &data).1;
        }
    };
    let mut rank = 0;
    let mut col = 0;
    while col < width && rank < height {
        // Before the first pivot, no element has been updated.
        if rank != 0 {
            for &r in &p[rank..height] {
                reduce(&mut a.xs[r * stride + col]);
            }
        }
        let Some(r) = (rank..height).find(|&r| *a.get(p[r], col) != 0u32) else {
            col += 1;
            continue;
        };
        p[rank..=r].rotate_right(1);
        let pr = p[rank];
        if rank != 0 {
            for x in &mut a.xs[pr * stride + col + 1..pr * stride + width] {
                reduce(x);
            }
        }
        let d = a.get(pr, col).mod_inverse(m)?;
        for &ri in &p[rank + 1..height] {
            let e = a.get(ri, col);
            if *e == 0u32 {
                continue;
            }
            let e = e.mod_mul(&d, m);
            let f = m - &e;
            let (prow, row) = if pr < ri {
                let (x, y) = a.two_rows(pr, ri);
                (&*x, y)
            } else {
                let (y, x) = a.two_rows(ri, pr);
                (&*x, y)
            };
            for (x, y) in row[col + 1..].iter_mut().zip(&prow[col + 1..]) {
                x.add_mul_assign(&f, y);
            }
            row[col] = Natural::ZERO;
            row[rank] = e;
        }
        q[rank] = col;
        rank += 1;
        col += 1;
    }
    append_nonpivots(q, width, rank);
    // Move the rows to their logical positions.
    let mut rows: Vec<Natural> = Vec::with_capacity(height * width);
    for &r in &p[..height] {
        rows.extend(
            a.xs[r * stride..r * stride + width]
                .iter_mut()
                .map(core::mem::take),
        );
    }
    for (i, row) in rows.chunks_exact_mut(width.max(1)).enumerate().take(height) {
        for (x, y) in a.xs[i * stride..i * stride + width].iter_mut().zip(row) {
            *x = core::mem::take(y);
        }
    }
    Some(rank)
}

// Computes the packed PLE decomposition of `a` modulo `m` in place, returning the row permutation
// followed by the pivot and non-pivot columns, in one buffer, and the rank, or `None` if a pivot is
// not invertible.
pub(crate) fn ple_in_place(a: &mut NaturalMatrix, m: &Natural) -> Option<(Vec<usize>, usize)> {
    let mut pq = vec![0; a.height + a.width];
    let (p, q) = pq.split_at_mut(a.height);
    let rank = ple_classical(
        p,
        q,
        &mut NaturalLuBlock {
            xs: &mut a.elements,
            stride: a.width,
            height: a.height,
            width: a.width,
        },
        m,
    )?;
    Some((pq, rank))
}

fn mod_ple_decomposition_helper(
    mut a: NaturalMatrix,
    m: &Natural,
) -> (Vec<u64>, Vec<u64>, NaturalMatrix, NaturalMatrix, u64) {
    assert_reduced(&a, m);
    if let Natural(Small(small_m)) = *m {
        let (p, q, l, e, rank) = to_limb_matrix(&a).mod_ple_decomposition(small_m);
        return (p, q, NaturalMatrix::from(l), NaturalMatrix::from(e), rank);
    }
    let (pq, rank) = ple_in_place(&mut a, m).unwrap_or_else(|| non_invertible_pivot(m));
    let (height, width) = (a.height, a.width);
    let (p, q) = pq.split_at(height);
    let mut l = Vec::with_capacity(height * rank);
    for i in 0..height {
        for c in 0..rank {
            l.push(match i.cmp(&c) {
                core::cmp::Ordering::Greater => core::mem::take(&mut a.elements[i * width + c]),
                core::cmp::Ordering::Equal => Natural::ONE,
                core::cmp::Ordering::Less => Natural::ZERO,
            });
        }
    }
    let mut e = Vec::with_capacity(rank * width);
    for (i, &qi) in q[..rank].iter().enumerate() {
        for j in 0..width {
            e.push(if j < qi {
                Natural::ZERO
            } else {
                core::mem::take(&mut a.elements[i * width + j])
            });
        }
    }
    (
        p.iter().map(|&x| u64::exact_from(x)).collect(),
        q.iter().map(|&x| u64::exact_from(x)).collect(),
        NaturalMatrix {
            elements: l,
            height,
            width: rank,
        },
        NaturalMatrix {
            elements: e,
            height: rank,
            width,
        },
        u64::exact_from(rank),
    )
}

impl ModPleDecomposition<Natural> for NaturalMatrix {
    type Output = (Vec<u64>, Vec<u64>, Self, Self, u64);

    /// Computes a PLE decomposition of a [`NaturalMatrix`] modulo a prime $m$, taking the matrix by
    /// value and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. The result is a tuple $(P, Q,
    /// L, E, r)$, where $r$ is the rank of the $h \times w$ matrix $A$ and:
    /// - $P$ is a permutation of $0, 1, \ldots, h - 1$, and $PA$ is the matrix whose row $i$ is row
    ///   $P_i$ of $A$;
    /// - $Q$ is a permutation of $0, 1, \ldots, w - 1$ whose first $r$ elements are the columns of
    ///   the pivots of $E$, in increasing order, followed by the other columns, in increasing
    ///   order;
    /// - $L$ is an $h \times r$ lower triangular matrix with ones on its diagonal;
    /// - $E$ is an $r \times w$ matrix in row echelon form whose row $k$ has its first nonzero
    ///   element in column $Q_k$;
    ///
    /// and $PA = LE$ modulo $m$. Unlike an LU decomposition, a PLE decomposition reveals the rank
    /// profile matrix of $A$: the matrix with ones at the $r$ positions $(P_k, Q_k)$, for $k < r$,
    /// and zeros elsewhere. It is the only matrix with at most one 1 in each row and column whose
    /// top-left $i \times j$ submatrices have the same ranks as those of $A$, for all $i$ and $j$.
    /// The rows $P_r, \ldots, P_{h - 1}$, which hold no pivot, are in increasing order. When $m$
    /// fits in a limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the decomposition is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O(hw\min(h, w) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O(hwb)$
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
    /// use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[0, 1; 1, 0]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(Natural::from(7u32));
    /// assert_eq!(p, &[1, 0]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(e.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(rank, 2);
    ///
    /// // The pivots are in rows 1 and 3; rows 0 and 2 follow, in increasing order.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(Natural::from(5u32));
    /// assert_eq!(p, &[1, 3, 0, 2]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1; 0, 0; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2; 0, 3]");
    /// assert_eq!(rank, 2);
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` from `nmod_mat/ple.c`, FLINT 3.7.0-dev, with no flags,
    /// for moduli of any size, except that $L$ and $E$ are returned as separate matrices rather
    /// than packed into one, and that it panics if an element is not reduced. FLINT has no PLE
    /// decomposition for `fmpz_mod_mat`.
    #[inline]
    fn mod_ple_decomposition(self, m: Natural) -> Self::Output {
        mod_ple_decomposition_helper(self, &m)
    }
}

impl ModPleDecomposition<&Natural> for NaturalMatrix {
    type Output = (Vec<u64>, Vec<u64>, Self, Self, u64);

    /// Computes a PLE decomposition of a [`NaturalMatrix`] modulo a prime $m$, taking the matrix by
    /// value and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. The result is a tuple $(P, Q,
    /// L, E, r)$, where $r$ is the rank of the $h \times w$ matrix $A$ and:
    /// - $P$ is a permutation of $0, 1, \ldots, h - 1$, and $PA$ is the matrix whose row $i$ is row
    ///   $P_i$ of $A$;
    /// - $Q$ is a permutation of $0, 1, \ldots, w - 1$ whose first $r$ elements are the columns of
    ///   the pivots of $E$, in increasing order, followed by the other columns, in increasing
    ///   order;
    /// - $L$ is an $h \times r$ lower triangular matrix with ones on its diagonal;
    /// - $E$ is an $r \times w$ matrix in row echelon form whose row $k$ has its first nonzero
    ///   element in column $Q_k$;
    ///
    /// and $PA = LE$ modulo $m$. Unlike an LU decomposition, a PLE decomposition reveals the rank
    /// profile matrix of $A$: the matrix with ones at the $r$ positions $(P_k, Q_k)$, for $k < r$,
    /// and zeros elsewhere. It is the only matrix with at most one 1 in each row and column whose
    /// top-left $i \times j$ submatrices have the same ranks as those of $A$, for all $i$ and $j$.
    /// The rows $P_r, \ldots, P_{h - 1}$, which hold no pivot, are in increasing order. When $m$
    /// fits in a limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the decomposition is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O(hw\min(h, w) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O(hwb)$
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
    /// use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[0, 1; 1, 0]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(&Natural::from(7u32));
    /// assert_eq!(p, &[1, 0]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(e.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(rank, 2);
    ///
    /// // The pivots are in rows 1 and 3; rows 0 and 2 follow, in increasing order.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (p, q, l, e, rank) = a.mod_ple_decomposition(&Natural::from(5u32));
    /// assert_eq!(p, &[1, 3, 0, 2]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1; 0, 0; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2; 0, 3]");
    /// assert_eq!(rank, 2);
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` from `nmod_mat/ple.c`, FLINT 3.7.0-dev, with no flags,
    /// for moduli of any size, except that $L$ and $E$ are returned as separate matrices rather
    /// than packed into one, and that it panics if an element is not reduced. FLINT has no PLE
    /// decomposition for `fmpz_mod_mat`.
    #[inline]
    fn mod_ple_decomposition(self, m: &Natural) -> Self::Output {
        mod_ple_decomposition_helper(self, m)
    }
}

impl ModPleDecomposition<Natural> for &NaturalMatrix {
    type Output = (Vec<u64>, Vec<u64>, NaturalMatrix, NaturalMatrix, u64);

    /// Computes a PLE decomposition of a [`NaturalMatrix`] modulo a prime $m$, taking the matrix by
    /// reference and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. The result is a tuple $(P, Q,
    /// L, E, r)$, where $r$ is the rank of the $h \times w$ matrix $A$ and:
    /// - $P$ is a permutation of $0, 1, \ldots, h - 1$, and $PA$ is the matrix whose row $i$ is row
    ///   $P_i$ of $A$;
    /// - $Q$ is a permutation of $0, 1, \ldots, w - 1$ whose first $r$ elements are the columns of
    ///   the pivots of $E$, in increasing order, followed by the other columns, in increasing
    ///   order;
    /// - $L$ is an $h \times r$ lower triangular matrix with ones on its diagonal;
    /// - $E$ is an $r \times w$ matrix in row echelon form whose row $k$ has its first nonzero
    ///   element in column $Q_k$;
    ///
    /// and $PA = LE$ modulo $m$. Unlike an LU decomposition, a PLE decomposition reveals the rank
    /// profile matrix of $A$: the matrix with ones at the $r$ positions $(P_k, Q_k)$, for $k < r$,
    /// and zeros elsewhere. It is the only matrix with at most one 1 in each row and column whose
    /// top-left $i \times j$ submatrices have the same ranks as those of $A$, for all $i$ and $j$.
    /// The rows $P_r, \ldots, P_{h - 1}$, which hold no pivot, are in increasing order. When $m$
    /// fits in a limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the decomposition is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O(hw\min(h, w) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O(hwb)$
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
    /// use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[0, 1; 1, 0]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(Natural::from(7u32));
    /// assert_eq!(p, &[1, 0]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(e.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(rank, 2);
    ///
    /// // The pivots are in rows 1 and 3; rows 0 and 2 follow, in increasing order.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(Natural::from(5u32));
    /// assert_eq!(p, &[1, 3, 0, 2]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1; 0, 0; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2; 0, 3]");
    /// assert_eq!(rank, 2);
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` from `nmod_mat/ple.c`, FLINT 3.7.0-dev, with no flags,
    /// for moduli of any size, except that $L$ and $E$ are returned as separate matrices rather
    /// than packed into one, and that it panics if an element is not reduced. FLINT has no PLE
    /// decomposition for `fmpz_mod_mat`.
    #[inline]
    fn mod_ple_decomposition(self, m: Natural) -> Self::Output {
        mod_ple_decomposition_helper(self.clone(), &m)
    }
}

impl ModPleDecomposition<&Natural> for &NaturalMatrix {
    type Output = (Vec<u64>, Vec<u64>, NaturalMatrix, NaturalMatrix, u64);

    /// Computes a PLE decomposition of a [`NaturalMatrix`] modulo a prime $m$, taking the matrix by
    /// reference and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. The result is a tuple $(P, Q,
    /// L, E, r)$, where $r$ is the rank of the $h \times w$ matrix $A$ and:
    /// - $P$ is a permutation of $0, 1, \ldots, h - 1$, and $PA$ is the matrix whose row $i$ is row
    ///   $P_i$ of $A$;
    /// - $Q$ is a permutation of $0, 1, \ldots, w - 1$ whose first $r$ elements are the columns of
    ///   the pivots of $E$, in increasing order, followed by the other columns, in increasing
    ///   order;
    /// - $L$ is an $h \times r$ lower triangular matrix with ones on its diagonal;
    /// - $E$ is an $r \times w$ matrix in row echelon form whose row $k$ has its first nonzero
    ///   element in column $Q_k$;
    ///
    /// and $PA = LE$ modulo $m$. Unlike an LU decomposition, a PLE decomposition reveals the rank
    /// profile matrix of $A$: the matrix with ones at the $r$ positions $(P_k, Q_k)$, for $k < r$,
    /// and zeros elsewhere. It is the only matrix with at most one 1 in each row and column whose
    /// top-left $i \times j$ submatrices have the same ranks as those of $A$, for all $i$ and $j$.
    /// The rows $P_r, \ldots, P_{h - 1}$, which hold no pivot, are in increasing order. When $m$
    /// fits in a limb, the result is computed as for
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es of limbs.
    ///
    /// The modulus must be prime. Elimination only ever divides by a pivot, so if $m$ is composite
    /// but every pivot is a unit modulo $m$, the decomposition is still correct.
    ///
    /// # Worst-case complexity
    /// $T(h, w, b) = O(hw\min(h, w) b \log b \log \log b)$
    ///
    /// $M(h, w, b) = O(hwb)$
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
    /// use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[0, 1; 1, 0]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(&Natural::from(7u32));
    /// assert_eq!(p, &[1, 0]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(e.to_string(), "[1, 0; 0, 1]");
    /// assert_eq!(rank, 2);
    ///
    /// // The pivots are in rows 1 and 3; rows 0 and 2 follow, in increasing order.
    /// let a = NaturalMatrix::from_str("[0, 0; 1, 2; 2, 4; 0, 3]").unwrap();
    /// let (p, q, l, e, rank) = (&a).mod_ple_decomposition(&Natural::from(5u32));
    /// assert_eq!(p, &[1, 3, 0, 2]);
    /// assert_eq!(q, &[0, 1]);
    /// assert_eq!(l.to_string(), "[1, 0; 0, 1; 0, 0; 2, 0]");
    /// assert_eq!(e.to_string(), "[1, 2; 0, 3]");
    /// assert_eq!(rank, 2);
    /// ```
    ///
    /// This is equivalent to `nmod_mat_ple` from `nmod_mat/ple.c`, FLINT 3.7.0-dev, with no flags,
    /// for moduli of any size, except that $L$ and $E$ are returned as separate matrices rather
    /// than packed into one, and that it panics if an element is not reduced. FLINT has no PLE
    /// decomposition for `fmpz_mod_mat`.
    #[inline]
    fn mod_ple_decomposition(self, m: &Natural) -> Self::Output {
        mod_ple_decomposition_helper(self.clone(), m)
    }
}
