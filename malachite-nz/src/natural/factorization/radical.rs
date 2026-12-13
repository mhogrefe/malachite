// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::factor::NaturalFactors;
use malachite_base::num::factorization::traits::{Factor, Radical};

impl NaturalFactors {
    /// Computes the radical of the number with this factorization: the product of its distinct
    /// prime factors.
    ///
    /// $$
    /// f(p_1^{e_1} \cdots p_k^{e_k}) = p_1 \cdots p_k.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of bits of the number
    /// with this factorization.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ONE.factor().radical(), 1);
    /// assert_eq!(Natural::from(720u32).factor().radical(), 30);
    ///
    /// // 50!
    /// let n =
    ///     Natural::from_str("30414093201713378043612608166064768844377641568960512000000000000")
    ///         .unwrap();
    /// assert_eq!(n.factor().radical(), 614889782588491410u64);
    /// ```
    #[inline]
    pub fn radical(&self) -> Natural {
        self.iter().map(|(p, _)| p).product()
    }
}

impl Radical for Natural {
    type Output = Self;

    /// Computes the radical of a [`Natural`]: the product of its distinct prime factors, which is
    /// its largest squarefree divisor.
    ///
    /// $$
    /// f(n) = \operatorname{rad}(n) = \prod_ {p \mid n} p,
    /// $$
    /// where the product is over the primes $p$ dividing $n$. By convention, $\operatorname{rad}(0)
    /// = 1$.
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
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_base::num::factorization::traits::Radical;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.radical(), 1);
    /// assert_eq!(Natural::from(720u32).radical(), 30);
    ///
    /// // 10^30 = 2^30 * 5^30
    /// let n = Natural::from_str("1000000000000000000000000000000").unwrap();
    /// assert_eq!(n.radical(), 10);
    ///
    /// // 2^128 + 1 = 59649589127497217 * 5704689200685129054721
    /// let n = Natural::from_str("340282366920938463463374607431768211457").unwrap();
    /// assert_eq!(n.radical(), n);
    /// ```
    fn radical(&self) -> Self {
        if let Ok(n) = u64::try_from(self) {
            return Self::from(n.radical());
        }
        self.factor().radical()
    }
}
