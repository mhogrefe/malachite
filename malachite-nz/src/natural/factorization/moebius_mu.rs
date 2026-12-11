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
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::traits::{Factor, MoebiusMu};

impl NaturalFactors {
    /// Computes the Möbius function of the number with this factorization.
    ///
    /// $$
    /// f(p_1^{e_1} \cdots p_m^{e_m}) = \\begin{cases}
    ///     (-1)^m & \text{if } e_1 = e_2 = \cdots = e_m = 1, \\\\
    ///     0 & \text{otherwise}.
    /// \\end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.len()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::from(30u32).factor().moebius_mu(), -1);
    /// assert_eq!(Natural::from(36u32).factor().moebius_mu(), 0);
    ///
    /// // 2^128 + 1 = 59649589127497217 * 5704689200685129054721
    /// let n = Natural::from_str("340282366920938463463374607431768211457").unwrap();
    /// assert_eq!(n.factor().moebius_mu(), 1);
    /// ```
    ///
    /// This is equivalent to `fmpz_factor_moebius_mu` from `fmpz_factor.h`, FLINT 3.7.0-dev.
    pub fn moebius_mu(&self) -> i8 {
        if !self.is_squarefree() {
            return 0;
        }
        if self.len().odd() { -1 } else { 1 }
    }
}

impl MoebiusMu for Natural {
    /// Computes the Möbius function of a [`Natural`].
    ///
    /// $$
    /// f(n) = \mu(n) = \\begin{cases}
    ///     (-1)^k & \text{if } n = p_1 p_2 \cdots p_k, \\\\
    ///     0 & \text{otherwise},
    /// \\end{cases}
    /// $$
    /// where $p_1, p_2, \ldots, p_k$ are distinct primes. So $\mu(1) = 1$, and by convention
    /// $\mu(0) = 0$.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`. The cost
    /// is that of factoring `self` with
    /// [`Factor::factor`](malachite_base::num::factorization::traits::Factor::factor).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::num::factorization::traits::MoebiusMu;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.moebius_mu(), 0);
    /// assert_eq!(Natural::ONE.moebius_mu(), 1);
    /// assert_eq!(Natural::from(30u32).moebius_mu(), -1);
    /// assert_eq!(Natural::from(36u32).moebius_mu(), 0);
    ///
    /// // 2^128 + 1 = 59649589127497217 * 5704689200685129054721
    /// let n = Natural::from_str("340282366920938463463374607431768211457").unwrap();
    /// assert_eq!(n.moebius_mu(), 1);
    /// ```
    ///
    /// This is equivalent to `fmpz_moebius_mu` from `fmpz.h`, FLINT 3.7.0-dev.
    fn moebius_mu(&self) -> i8 {
        if let Ok(n) = u64::try_from(self) {
            return n.moebius_mu();
        }
        self.factor().moebius_mu()
    }
}
