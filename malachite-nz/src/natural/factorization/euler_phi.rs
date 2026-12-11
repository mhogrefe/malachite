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
use malachite_base::num::arithmetic::traits::Pow;
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::{EulerPhi, Factor};

impl NaturalFactors {
    /// Computes Euler's totient function of the number with this factorization: the number of
    /// integers in $[1, n]$ that are coprime to $n$.
    ///
    /// $$
    /// f(p_1^{e_1} \cdots p_m^{e_m}) = \varphi(p_1^{e_1} \cdots p_m^{e_m})
    /// = \prod_ {i=1}^m (p_i - 1)p_i^{e_i - 1}.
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
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::from(36u32).factor().euler_phi(), 12u32);
    ///
    /// // 50!
    /// let n =
    ///     Natural::from_str("30414093201713378043612608166064768844377641568960512000000000000")
    ///         .unwrap();
    /// assert_eq!(
    ///     n.factor().euler_phi().to_string(),
    ///     "4218559200885839042679312107816703841788854953574400000000000000"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_factor_euler_phi` from `fmpz_factor.h`, FLINT 3.7.0-dev.
    pub fn euler_phi(&self) -> Natural {
        let mut phi = Natural::ONE;
        for (p, e) in self {
            phi *= p - Natural::ONE;
            if *e != 1 {
                phi *= p.pow(e - 1);
            }
        }
        phi
    }
}

impl EulerPhi for Natural {
    type Output = Self;

    /// Computes Euler's totient function of a [`Natural`]: the number of integers in $[1, n]$ that
    /// are coprime to $n$.
    ///
    /// $$
    /// f(n) = \varphi(n) = n \prod_ {p \mid n} \left ( 1 - \frac{1}{p} \right ),
    /// $$
    /// where the product is over the primes $p$ dividing $n$. By convention, $\varphi(0) = 0$.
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
    /// use malachite_base::num::factorization::traits::EulerPhi;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.euler_phi(), 0u32);
    /// assert_eq!(Natural::from(36u32).euler_phi(), 12u32);
    ///
    /// // 2^128 + 1 = 59649589127497217 * 5704689200685129054721
    /// let n = Natural::from_str("340282366920938463463374607431768211457").unwrap();
    /// assert_eq!(
    ///     n.euler_phi().to_string(),
    ///     "340282366920938457758625757157511659520"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_euler_phi` from `fmpz.h`, FLINT 3.7.0-dev.
    fn euler_phi(&self) -> Self {
        if let Ok(n) = u64::try_from(self) {
            return Self::from(n.euler_phi());
        }
        self.factor().euler_phi()
    }
}
