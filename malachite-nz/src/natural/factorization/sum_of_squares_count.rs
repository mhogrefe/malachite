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
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Two, Zero};
use malachite_base::num::conversion::traits::WrappingFrom;
use malachite_base::num::factorization::traits::{
    CheckedSumOfSquaresCount, DivisorSigma, Factor, IsSquare, SumOfSquaresCount,
};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::special::traits::SumOfSquaresCountSeries;

// This is sum_of_two_squares from arith/sum_of_squares.c, FLINT 3.7.0-dev.
fn sum_of_two_squares(n: &Natural) -> Natural {
    let mut r = Natural::ONE;
    for (p, e) in n.factor() {
        let res = (&p).mod_power_of_2(2);
        if res == 1u32 {
            r *= Natural::from(e + 1);
        } else if res == 3u32 && e.odd() {
            return Natural::ZERO;
        }
    }
    r << 2u32
}

// This is sum_of_four_squares from arith/sum_of_squares.c, FLINT 3.7.0-dev.
fn sum_of_four_squares(n: &Natural) -> Natural {
    const EIGHT: Natural = Natural::const_from(8);
    const TWENTY_FOUR: Natural = Natural::const_from(24);
    let v = n.trailing_zeros().unwrap();
    if v == 0 {
        n.divisor_sigma(1) * EIGHT
    } else {
        (n >> v).divisor_sigma(1) * TWENTY_FOUR
    }
}

// This is sum_of_squares_series from arith/sum_of_squares.c, FLINT 3.7.0-dev.
fn sum_of_squares_series(k: u64, n: u64) -> Natural {
    NaturalPolynomial::sum_of_squares_count_series(k, n + 1)
        .coefficient(n)
        .clone()
}

impl SumOfSquaresCount for Natural {
    type Output = Self;

    /// Counts the ways of writing a [`Natural`] as a sum of $k$ squares of integers, counting order
    /// and signs.
    ///
    /// $$
    /// f(n, k) = r_k(n) = |\\{(x_1, \ldots, x_k) \in \mathbb{Z}^k : x_1^2 + \cdots + x_k^2 = n\\}|.
    /// $$
    /// So $r_k(0) = 1$, $r_0(n) = 0$ for $n > 0$, and $r_k(n)$ is even for $n > 0$.
    ///
    /// For $k = 1$, $k = 2$, and $k = 4$, $r_k(n)$ is computed from the factorization of $n$; for
    /// $k = 3$ and $k = 5$, as a sum of $r_{k - 1}(n - j^2)$; and for $k \geq 6$, as a coefficient
    /// of $\theta(q)^k$, where $\theta(q) = \sum_ {m=-\infty}^\infty q^{m^2}$.
    ///
    /// # Worst-case complexity
    /// $T(m, n, k) = \exp(O(\sqrt{n \log n})) + O(m^{3/4} + mk^2 (\log m)^2 \log(mk) \log\log(mk))$
    ///
    /// $M(m, n, k) = \exp(O(\sqrt{n \log n})) + O(mk \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $m$ is `self`, $n$ is
    /// `self.significant_bits()`, and $k$ is `k`. The first term is the cost of factoring `self`
    /// with [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), for $k
    /// = 2$ and $k = 4$; the second, the cost of the sum for $k = 3$ and $k = 5$ and of the series
    /// for $k \geq 6$. So for $k = 3$, $k = 5$, and $k \geq 6$, this is only practical when `self`
    /// is small.
    ///
    /// # Panics
    /// Panics if $k$ is 3 or 5 and `self` is at least $2^{64}$, or if $k \geq 6$ and `self` is at
    /// least $2^{63}$.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_base::num::factorization::traits::SumOfSquaresCount;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.sum_of_squares_count(0), 1);
    /// // 5 = (±1)^2 + (±2)^2 = (±2)^2 + (±1)^2
    /// assert_eq!(Natural::from(5u32).sum_of_squares_count(2), 8);
    /// assert_eq!(Natural::from(1000000u32).sum_of_squares_count(3), 750);
    /// assert_eq!(
    ///     Natural::from(10u32)
    ///         .pow(30)
    ///         .sum_of_squares_count(4)
    ///         .to_string(),
    ///     "27939677238464355468744"
    /// );
    /// assert_eq!(
    ///     Natural::from(1000u32).sum_of_squares_count(24).to_string(),
    ///     "23166160116752063808769181343168"
    /// );
    /// ```
    ///
    /// This is equivalent to `arith_sum_of_squares` from `arith.h`, FLINT 3.7.0-dev.
    fn sum_of_squares_count(&self, k: u64) -> Self {
        if *self == 0u32 || k == 0 {
            Self::from(*self == 0u32)
        } else if k == 1 {
            if self.is_square() {
                Self::TWO
            } else {
                Self::ZERO
            }
        } else if k == 2 {
            sum_of_two_squares(self)
        } else if k == 4 {
            sum_of_four_squares(self)
        } else if k == 3 || k == 5 {
            // This is sum_of_squares_recursive from arith/sum_of_squares.c, FLINT 3.7.0-dev, which
            // needs n to fit in a u64. Then r_5(n) is less than 2^102, so the u128 version doesn't
            // overflow.
            assert!(
                self.significant_bits() <= u64::WIDTH,
                "For k = 3 or k = 5, n must be less than 2^64"
            );
            Self::from(
                u128::from(u64::wrapping_from(self))
                    .checked_sum_of_squares_count(k)
                    .unwrap(),
            )
        } else {
            assert!(
                self.significant_bits() < u64::WIDTH,
                "For k >= 6, n must be less than 2^63"
            );
            sum_of_squares_series(k, u64::wrapping_from(self))
        }
    }
}
