// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2010 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural_polynomial::NaturalPolynomial;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::{One, Two, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::sum_of_squares_count::theta3_qexp_squared;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::series::traits::{MulTruncated, PowTruncated};
use malachite_base::polynomial::special::traits::SumOfSquaresCountSeries;

// The coefficients of theta(q) below x^n: 1 at 0 and 2 at the positive squares.
//
// This is theta3_qexp from arith/sum_of_squares_vec.c, FLINT 3.7.0-dev.
fn theta3_qexp(n: usize) -> Vec<Natural> {
    let mut r = vec![Natural::ZERO; n];
    let mut i = 0;
    let mut j = 0;
    while j < n {
        r[j] = if i == 0 { Natural::ONE } else { Natural::TWO };
        j += 1 + (i << 1);
        i += 1;
    }
    r
}

impl SumOfSquaresCountSeries for NaturalPolynomial {
    /// Computes the series $\theta(q)^k$, where $\theta(q) = \sum_ {m=-\infty}^\infty q^{m^2}$,
    /// truncated to its first `len` coefficients, which are the numbers $r_k(n)$ of ways of writing
    /// $n$ as a sum of $k$ squares of integers.
    ///
    /// $$
    /// f(k, \ell) = \sum_ {n=0}^{\ell - 1} r_k(n) x^n.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(nk (\log n)(\log nk)(\log\log nk) \log k)$
    ///
    /// $M(n, k) = O(nk \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `len`, and $k$ is `k`.
    ///
    /// # Panics
    /// Panics if `len` is too large to be a [`usize`].
    ///
    /// # Examples
    /// ```
    /// use malachite_base::polynomial::special::traits::SumOfSquaresCountSeries;
    /// use malachite_nz::natural_polynomial::NaturalPolynomial;
    ///
    /// assert_eq!(
    ///     NaturalPolynomial::sum_of_squares_count_series(0, 6).to_string(),
    ///     "1"
    /// );
    /// assert_eq!(
    ///     NaturalPolynomial::sum_of_squares_count_series(2, 6).to_string(),
    ///     "8*x^5+4*x^4+4*x^2+4*x+1"
    /// );
    /// assert_eq!(
    ///     NaturalPolynomial::sum_of_squares_count_series(4, 6).to_string(),
    ///     "48*x^5+24*x^4+32*x^3+24*x^2+8*x+1"
    /// );
    /// ```
    ///
    /// This is equivalent to `arith_sum_of_squares_vec` from `arith.h`, FLINT 3.7.0-dev.
    fn sum_of_squares_count_series(k: u64, len: u64) -> Self {
        let n = usize::exact_from(len);
        if k == 0 || n <= 1 {
            return if n == 0 {
                Self::ZERO
            } else {
                Self::from_coefficients_asc(vec![Natural::ONE])
            };
        }
        if k == 1 {
            return Self::from_coefficients_asc(theta3_qexp(n));
        }
        let t = Self::from_coefficients_asc(
            theta3_qexp_squared::<u64>(n)
                .into_iter()
                .map(Natural::from)
                .collect(),
        );
        if k == 2 {
            return t;
        }
        if k.even() {
            return t.pow_truncated(k >> 1, len);
        }
        let u = if k == 3 {
            t
        } else {
            t.pow_truncated((k - 1) >> 1, len)
        };
        Self::from_coefficients_asc(theta3_qexp(n)).mul_truncated(u, len)
    }
}
