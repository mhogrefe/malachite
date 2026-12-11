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

use crate::integer::Integer;
use crate::integer_polynomial::IntegerPolynomial;
use crate::natural::Natural;
use crate::natural::factorization::factor::NaturalFactors;
use malachite_base::num::arithmetic::traits::{MulSubMul, Pow};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::WrappingFrom;
use malachite_base::num::factorization::traits::{Factor, RamanujanTau};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::special::traits::RamanujanTauSeries;

impl NaturalFactors {
    /// Computes the Ramanujan tau function of the number with this factorization.
    ///
    /// $$
    /// \sum_ {n=1}^\infty \tau(n) q^n = q \prod_ {k=1}^\infty (1 - q^k)^{24},
    /// $$
    /// and $f(p_1^{e_1} \cdots p_m^{e_m}) = \tau(p_1^{e_1} \cdots p_m^{e_m})$. Since $\tau$ is
    /// multiplicative, this is $\prod_ {i=1}^m \tau(p_i^{e_i})$, where $\tau(p)$ is read off the
    /// series and $\tau(p^{r + 1}) = \tau(p)\tau(p^r) - p^{11}\tau(p^{r - 1})$.
    ///
    /// # Worst-case complexity
    /// $T(n, p) = O(p (\log p)^2 \log\log p + n^2 \log n \log\log n)$
    ///
    /// $M(n, p) = O(p \log p + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of bits of the number with
    /// this factorization, and $p$ is its largest prime factor. The first term is the cost of the
    /// series of $\Delta(q)$ up to $q^p$, so the time grows with the largest prime factor, and is
    /// only practical when that is small.
    ///
    /// # Panics
    /// Panics if a prime factor is greater than $2^{64}$.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::TWO.factor().ramanujan_tau(), -24);
    /// assert_eq!(Natural::from(12u32).factor().ramanujan_tau(), -370944);
    /// assert_eq!(
    ///     Natural::TWO.pow(24).factor().ramanujan_tau().to_string(),
    ///     "5141538908507386166920374725609506471936"
    /// );
    /// ```
    ///
    /// This is equivalent to `_arith_ramanujan_tau` from `arith/ramanujan_tau.c`, FLINT 3.7.0-dev.
    pub fn ramanujan_tau(&self) -> Integer {
        // The primes are in ascending order
        let max_prime = self.iter().last().map_or(1, |(p, _)| {
            assert!(
                p.significant_bits() <= u64::WIDTH,
                "The prime factors must be less than 2^64"
            );
            u64::wrapping_from(p)
        });
        let series = IntegerPolynomial::ramanujan_tau_series(max_prime + 1);
        let mut tau = Integer::ONE;
        for (p, e) in self {
            let tau_p = series.coefficient(u64::wrapping_from(p)).clone();
            let p_11 = Integer::from(p).pow(11);
            let mut prev = Integer::ONE;
            let mut this = tau_p.clone();
            for _ in 1..*e {
                let next = (&tau_p).mul_sub_mul(&this, &p_11, &prev);
                prev = this;
                this = next;
            }
            tau *= this;
        }
        tau
    }
}

impl RamanujanTau for Natural {
    type Output = Integer;

    /// Computes the Ramanujan tau function of a [`Natural`].
    ///
    /// $$
    /// \sum_ {n=1}^\infty \tau(n) q^n = q \prod_ {k=1}^\infty (1 - q^k)^{24},
    /// $$
    /// and $f(n) = \tau(n)$. By convention, $\tau(0) = 0$.
    ///
    /// # Worst-case complexity
    /// $T(n, p) = \exp(O(\sqrt{n \log n})) + O(p (\log p)^2 \log\log p + n^2 \log n \log\log n)$
    ///
    /// $M(n, p) = \exp(O(\sqrt{n \log n})) + O(p \log p + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $p$ is
    /// the largest prime factor of `self`. The first term is the cost of factoring `self` with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor), and the
    /// second includes the cost of the series of $\Delta(q)$ up to $q^p$, so the time grows with
    /// the largest prime factor, and is only practical when that is small.
    ///
    /// # Panics
    /// Panics if `self` has a prime factor greater than $2^{64}$.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_base::num::basic::traits::{One, Two, Zero};
    /// use malachite_base::num::factorization::traits::RamanujanTau;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.ramanujan_tau(), 0);
    /// assert_eq!(Natural::ONE.ramanujan_tau(), 1);
    /// assert_eq!(Natural::TWO.ramanujan_tau(), -24);
    /// assert_eq!(Natural::from(23u32).ramanujan_tau(), 18643272);
    /// assert_eq!(
    ///     Natural::TWO.pow(24).ramanujan_tau().to_string(),
    ///     "5141538908507386166920374725609506471936"
    /// );
    /// ```
    ///
    /// This is equivalent to `arith_ramanujan_tau` from `arith.h`, FLINT 3.7.0-dev.
    fn ramanujan_tau(&self) -> Integer {
        if *self == 0u32 {
            return Integer::ZERO;
        }
        self.factor().ramanujan_tau()
    }
}
