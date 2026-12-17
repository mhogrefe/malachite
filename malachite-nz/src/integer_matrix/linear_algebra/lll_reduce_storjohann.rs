// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2014 Abhinav Baid
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce::ExactLllParams;
use crate::natural::Natural;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::num::arithmetic::traits::{
    AddMulAssign, CeilingSqrt, DivExact, DivExactAssign, DivRound, MulSubMul, Square, SubMulAssign,
};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::comparison::traits::{OrdAbsDouble, OrdProducts};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::Gram;
use malachite_base::num::modular::traits::ModAssign;
use malachite_base::rounding_modes::RoundingMode::*;

// Replaces `x` by its symmetric residue modulo `m > 0`, the residue in (-m/2, m/2]. This is FLINT's
// `fmpz_smod`.
fn symmetric_mod_assign(x: &mut Integer, m: &Integer) {
    x.mod_assign(m);
    // Now 0 <= x < m; subtract m if x > m / 2.
    if m.cmp_abs_double(x) == Less {
        *x -= m;
    }
}

struct Storjohann<'a> {
    a: &'a mut IntegerMatrix,
    // The fraction-free upper triangular form of the Gram matrix: t[i][i] is the Gram determinant
    // of the first i + 1 rows, and t[i][j], for i < j, is the integral Gram–Schmidt coefficient
    // lambda_{ji}.
    t: Vec<Integer>,
    m: usize,
    modulus: Integer,
    params: ExactLllParams,
}

impl Storjohann<'_> {
    fn t(&self, i: usize, j: usize) -> &Integer {
        &self.t[i * self.m + j]
    }

    // The modulus for the elements of row `i` of t: t[i][i] t[i - 1][i - 1] M.
    fn row_modulus(&self, i: usize) -> Integer {
        let mut x = self.t(i, i) * &self.modulus;
        if i != 0 {
            x *= self.t(i - 1, i - 1);
        }
        x
    }

    // Size-reduces row `k` of A against row `j`, for `j < k`, if |mu_{kj}| > eta, reducing the
    // affected elements of t and of row `k` of A by their moduli.
    fn size_reduce(&mut self, k: usize, j: usize) {
        let m = self.m;
        let lambda = self.t(j, k);
        let d = self.t(j, j);
        if !self.params.exceeds_eta(lambda, d) {
            return;
        }
        // r = ceil(mu - 1/2) = ceil((2 lambda - d) / (2 d))
        let r = ((lambda << 1u32) - d).div_round(d << 1u32, Ceiling).0;
        let n = self.a.width;
        {
            let (lo, hi) = self.a.elements.split_at_mut(k * n);
            for (x, y) in hi[..n].iter_mut().zip(&lo[j * n..(j + 1) * n]) {
                x.sub_mul_assign(&r, y);
            }
        }
        for i in 0..m {
            let y = self.t(i, j).clone();
            self.t[i * m + k].sub_mul_assign(&r, y);
            if i < k {
                let modulus = self.row_modulus(i);
                symmetric_mod_assign(&mut self.t[i * m + k], &modulus);
            }
        }
        for x in &mut self.a.elements[k * n..(k + 1) * n] {
            symmetric_mod_assign(x, &self.modulus);
        }
    }

    // Row operations on t: row k = (row k * x + row j * y) / z, where any of the scalars may be
    // absent.
    fn combine_rows(
        &mut self,
        k: usize,
        x: Option<&Integer>,
        j: usize,
        y: Option<(&Integer, bool)>,
        z: Option<&Integer>,
    ) {
        let m = self.m;
        let (x, y, z) = (x.cloned(), y.map(|(y, s)| (y.clone(), s)), z.cloned());
        for c in 0..m {
            if let Some(x) = &x {
                self.t[k * m + c] *= x;
            }
            if let Some((y, add)) = &y {
                let other = self.t[j * m + c].clone();
                if *add {
                    self.t[k * m + c].add_mul_assign(other, y);
                } else {
                    self.t[k * m + c].sub_mul_assign(other, y);
                }
            }
            if let Some(z) = &z {
                self.t[k * m + c].div_exact_assign(z);
            }
        }
    }

    // Swaps rows k - 1 and k of A and updates t, as FLINT does.
    fn swap(&mut self, k: usize) {
        let m = self.m;
        let n = self.a.width;
        {
            let (lo, hi) = self.a.elements.split_at_mut(k * n);
            lo[(k - 1) * n..].swap_with_slice(&mut hi[..n]);
        }
        let previous = (k > 1).then(|| self.t(k - 2, k - 2).clone());
        let lambda = self.t(k - 1, k).clone();
        let d = self.t(k - 1, k - 1).clone();
        self.combine_rows(k, previous.as_ref(), k - 1, Some((&lambda, true)), Some(&d));
        {
            let (lo, hi) = self.t.split_at_mut(k * m);
            lo[(k - 1) * m..].swap_with_slice(&mut hi[..m]);
        }
        for i in 0..m {
            self.t.swap(i * m + k - 1, i * m + k);
        }
        let d = self.t(k - 1, k - 1).clone();
        let lambda = self.t(k - 1, k).clone();
        self.combine_rows(
            k,
            Some(&d),
            k - 1,
            Some((&lambda, false)),
            previous.as_ref(),
        );
        for i in 0..k - 1 {
            let modulus = self.row_modulus(i);
            symmetric_mod_assign(&mut self.t[i * m + k - 1], &modulus);
            symmetric_mod_assign(&mut self.t[i * m + k], &modulus);
        }
        let modulus = self.row_modulus(k - 1);
        let next_modulus = self.t(k - 1, k - 1) * &self.modulus * self.t(k, k);
        symmetric_mod_assign(&mut self.t[(k - 1) * m + k], &modulus);
        for j in k + 1..m {
            symmetric_mod_assign(&mut self.t[(k - 1) * m + j], &modulus);
            symmetric_mod_assign(&mut self.t[k * m + j], &next_modulus);
        }
    }

    // Lovász's condition for row k.
    fn lovasz(&self, k: usize) -> bool {
        let one = Integer::ONE;
        let previous = if k > 1 { self.t(k - 2, k - 2) } else { &one };
        self.params.satisfies_lovasz(
            previous,
            self.t(k - 1, k - 1),
            self.t(k, k),
            self.t(k - 1, k),
        )
    }

    fn run(&mut self) {
        let m = self.m;
        let mut k = 1;
        while k < m {
            self.size_reduce(k, k - 1);
            if self.lovasz(k) {
                k += 1;
            } else {
                self.swap(k);
                if k > 1 {
                    k -= 1;
                }
            }
        }
        for k in 1..m {
            for j in (0..k).rev() {
                self.size_reduce(k, j);
            }
        }
    }
}

// The fraction-free upper triangular form of the Gram matrix of the rows of `a`, as in FLINT, or
// `None` if the rows are linearly dependent.
fn fraction_free_gram(a: &IntegerMatrix) -> Option<Vec<Integer>> {
    let m = a.height;
    let mut t = a.gram().elements;
    for i in 0..m {
        if t[i * m + i] == 0u32 {
            return None;
        }
        for j in i + 1..m {
            for k in i + 1..m {
                let x = (&t[j * m + k]).mul_sub_mul(&t[i * m + i], &t[j * m + i], &t[i * m + k]);
                t[j * m + k] = if i > 0 {
                    x.div_exact(&t[(i - 1) * m + i - 1])
                } else {
                    x
                };
            }
        }
        for j in i + 1..m {
            t[j * m + i] = Integer::ZERO;
        }
    }
    Some(t)
}

// Storjohann's modulus M = 2 ceil(m sqrt(B)) + 1, where m is the number of rows and B is the
// largest squared Gram–Schmidt length, t[i][i] / t[i - 1][i - 1]. FLINT computes ceil(sqrt(m^2
// B)) in double precision; here it is computed exactly, as the ceiling of the square root of the
// ceiling of m^2 B.
fn modulus(t: &[Integer], m: usize) -> Integer {
    // The largest B, as a fraction num / den.
    let mut num = t[0].clone();
    let mut den = Integer::ONE;
    for i in 1..m {
        let (b_num, b_den) = (&t[i * m + i], &t[(i - 1) * m + i - 1]);
        if Integer::cmp_products(b_num, &den, &num, b_den) == Greater {
            num = b_num.clone();
            den = b_den.clone();
        }
    }
    let m_squared = Integer::from(u64::exact_from(m)).square();
    let x = (num * m_squared).div_round(den, Ceiling).0;
    let s = Natural::exact_from(x).ceiling_sqrt();
    (Integer::from(s) << 1u32) + Integer::ONE
}

// LLL-reduces the rows of `a` by Storjohann's modified algorithm, as FLINT's
// `fmpz_mat_lll_storjohann` does. Returns `false`, leaving `a` unchanged, if the rows are linearly
// dependent.
pub(crate) fn lll_storjohann(a: &mut IntegerMatrix, params: LllParams) -> bool {
    let m = a.height;
    if m == 0 {
        return true;
    }
    let Some(t) = fraction_free_gram(a) else {
        return false;
    };
    let modulus = modulus(&t, m);
    Storjohann {
        a,
        t,
        m,
        modulus,
        params: ExactLllParams::new(params),
    }
    .run();
    true
}

impl IntegerMatrix {
    /// LLL-reduces the linearly independent rows of an [`IntegerMatrix`] in place, by Storjohann's
    /// modified algorithm, giving the same basis as FLINT's `fmpz_mat_lll_storjohann`.
    ///
    /// The rows of the result are a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows
    /// of the input generate, in the sense of [`LllParams`]. The algorithm keeps the Gram–Schmidt
    /// data as integers, the fraction-free form of the Gram matrix, and reduces them, and the
    /// elements of the rows, modulo bounds derived from a modulus $M$; during the main loop each
    /// row is size-reduced only against the row before it, and the full size reduction is done at
    /// the end. The basis is the one that FLINT's `fmpz_mat_lll_storjohann` gives for the same
    /// matrix, $\delta$, and $\eta$; it may differ from the basis given by
    /// [`lll_reduce_original_assign`](IntegerMatrix::lll_reduce_original_assign).
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 (d + n) b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements.
    ///
    /// # Panics
    /// Panics if the rows are linearly dependent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let mut a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// a.lll_reduce_storjohann_assign(LllParams::default());
    /// assert_eq!(a.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_lll_storjohann` from `fmpz_mat/lll_storjohann.c`, FLINT
    /// 3.7.0-dev, except that $\delta$ and $\eta$ are [`f64`]s rather than arbitrary rationals, and
    /// that $M$ is computed exactly rather than in double precision, where FLINT fails when the
    /// Gram determinants are too large for a double.
    pub fn lll_reduce_storjohann_assign(&mut self, params: LllParams) {
        assert!(
            lll_storjohann(self, params),
            "the rows of the matrix must be linearly independent"
        );
    }
}
