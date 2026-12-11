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
use crate::natural::factorization::factor::NaturalFactors;
use malachite_base::num::arithmetic::traits::{DivExact, Pow};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::factorization::traits::{DivisorSigma, Factor};

impl NaturalFactors {
    /// Computes the sum of the $k$th powers of the divisors of the number with this factorization.
    ///
    /// $$
    /// f(p_1^{e_1} \cdots p_m^{e_m}, k) = \sigma_k(p_1^{e_1} \cdots p_m^{e_m})
    /// = \prod_ {i=1}^m \sum_ {j=0}^{e_i} p_i^{jk}.
    /// $$
    /// In particular, $\sigma_0$ is the number of divisors and $\sigma_1$ is their sum.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is $\max(k, 1)$ times the number of
    /// bits of the number with this factorization.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::from(12u32).factor().divisor_sigma(0), 6u32);
    /// assert_eq!(Natural::from(12u32).factor().divisor_sigma(1), 28u32);
    ///
    /// // 50!
    /// let n =
    ///     Natural::from_str("30414093201713378043612608166064768844377641568960512000000000000")
    ///         .unwrap();
    /// let factors = n.factor();
    /// assert_eq!(factors.divisor_sigma(0).to_string(), "4464046080");
    /// assert_eq!(
    ///     factors.divisor_sigma(1).to_string(),
    ///     "218174515904456969581674334837521529647143055709686266261790720000"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_factor_divisor_sigma` from `fmpz_factor.h`, FLINT 3.7.0-dev.
    pub fn divisor_sigma(&self, k: u64) -> Natural {
        if self.is_empty() {
            return Natural::ONE;
        }
        if k == 0 {
            // Multiply the e + 1 in a u64 until it would overflow, which almost never happens
            let mut tau = Natural::ONE;
            let mut small = 1u64;
            for (_, e) in self {
                let t = e + 1;
                small = if let Some(product) = small.checked_mul(t) {
                    product
                } else {
                    tau *= Natural::from(small);
                    t
                };
            }
            return tau * Natural::from(small);
        }
        self.iter()
            .map(|(p, e)| {
                let q = p.pow(k);
                let r = (&q).pow(e + 1) - Natural::ONE;
                r.div_exact(q - Natural::ONE)
            })
            .product()
    }
}

impl DivisorSigma for Natural {
    type Output = Self;

    /// Computes the sum of the $k$th powers of the divisors of a [`Natural`].
    ///
    /// $$
    /// f(n, k) = \sigma_k(n) = \sum_ {d \mid n} d^k,
    /// $$
    /// where the sum is over the positive divisors $d$ of $n$. In particular, $\sigma_0(n)$ is the
    /// number of divisors of $n$ and $\sigma_1(n)$ is their sum. By convention, $\sigma_k(0) = 0$.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = \exp(O(\sqrt{n \log n})) + O(nk (\log nk)^2 \log\log nk)$
    ///
    /// $M(n, k) = \exp(O(\sqrt{n \log n})) + O(nk \log nk)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $k$ is
    /// `k`. The first term is the cost of factoring `self` with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_base::num::factorization::traits::DivisorSigma;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.divisor_sigma(1), 0u32);
    /// assert_eq!(Natural::from(12u32).divisor_sigma(0), 6u32);
    /// assert_eq!(Natural::from(12u32).divisor_sigma(1), 28u32);
    ///
    /// // 2^128 + 1 = 59649589127497217 * 5704689200685129054721
    /// let n = Natural::from_str("340282366920938463463374607431768211457").unwrap();
    /// assert_eq!(n.divisor_sigma(0), 4u32);
    /// assert_eq!(
    ///     n.divisor_sigma(2).to_string(),
    ///     "115792089237316195423570985008687940397429429371092562661215782888834021195780"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_divisor_sigma` from `fmpz.h`, FLINT 3.7.0-dev.
    fn divisor_sigma(&self, k: u64) -> Self {
        if *self == 0u32 {
            return Self::ZERO;
        }
        self.factor().divisor_sigma(k)
    }
}
