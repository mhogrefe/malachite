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
use malachite_base::num::factorization::traits::{IsSquarefree, MoebiusMu};

impl NaturalFactors {
    /// Determines whether the number with this factorization is squarefree: whether every exponent
    /// is 1.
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
    /// assert!(Natural::from(30u32).factor().is_squarefree());
    /// assert!(!Natural::from(36u32).factor().is_squarefree());
    ///
    /// // 10007 * 863573771^2 * 1255373411^2
    /// let n = Natural::from_str("11761118835872066140072258839150893311127").unwrap();
    /// assert!(!n.factor().is_squarefree());
    /// ```
    #[inline]
    pub fn is_squarefree(&self) -> bool {
        self.iter().all(|(_, e)| *e == 1)
    }
}

impl IsSquarefree for Natural {
    /// Determines whether a [`Natural`] is squarefree: whether it is not divisible by the square of
    /// any prime.
    ///
    /// $f(n) = (n \neq 0 \land \forall p \text{ prime} : p^2 \nmid n)$.
    ///
    /// By convention, 0 is not squarefree.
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
    /// use malachite_base::num::factorization::traits::IsSquarefree;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert!(!Natural::ZERO.is_squarefree());
    /// assert!(Natural::ONE.is_squarefree());
    /// assert!(Natural::from(30u32).is_squarefree());
    /// assert!(!Natural::from(36u32).is_squarefree());
    ///
    /// // 2^128 + 1 = 59649589127497217 * 5704689200685129054721
    /// let n = Natural::from_str("340282366920938463463374607431768211457").unwrap();
    /// assert!(n.is_squarefree());
    ///
    /// // 10007 * 863573771^2 * 1255373411^2
    /// let n = Natural::from_str("11761118835872066140072258839150893311127").unwrap();
    /// assert!(!n.is_squarefree());
    /// ```
    ///
    /// This is equivalent to `n_is_squarefree` from `ulong_extras.h`, FLINT 3.7.0-dev, extended to
    /// [`Natural`]s.
    #[inline]
    fn is_squarefree(&self) -> bool {
        self.moebius_mu() != 0
    }
}
