// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::factor::NaturalFactors;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::traits::{Factor, SquarefreePart};

impl NaturalFactors {
    /// Computes the squarefree part of the number with this factorization: the unique squarefree
    /// $s$ such that the number is $s m^2$ for some $m$.
    ///
    /// $$
    /// f(p_1^{e_1} \cdots p_k^{e_k}) = \prod_ {e_i \text{ odd}} p_i.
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
    /// assert_eq!(Natural::ONE.factor().squarefree_part(), 1);
    /// assert_eq!(Natural::from(720u32).factor().squarefree_part(), 5);
    ///
    /// // 50!
    /// let n =
    ///     Natural::from_str("30414093201713378043612608166064768844377641568960512000000000000")
    ///         .unwrap();
    /// assert_eq!(n.factor().squarefree_part(), 71661341518u64);
    /// ```
    #[inline]
    pub fn squarefree_part(&self) -> Natural {
        self.iter()
            .filter(|(_, e)| e.odd())
            .map(|(p, _)| p)
            .product()
    }
}

impl SquarefreePart for Natural {
    type Output = Self;

    /// Computes the squarefree part of a [`Natural`]: the unique squarefree $s$ such that the
    /// [`Natural`] is $s m^2$ for some $m$.
    ///
    /// $$
    /// f(p_1^{e_1} \cdots p_k^{e_k}) = \prod_ {e_i \text{ odd}} p_i.
    /// $$
    /// By convention, the squarefree part of 0 is 0.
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
    /// use malachite_base::num::factorization::traits::SquarefreePart;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.squarefree_part(), 0);
    /// assert_eq!(Natural::from(720u32).squarefree_part(), 5);
    ///
    /// // 10^30 = 2^30 * 5^30
    /// let n = Natural::from_str("1000000000000000000000000000000").unwrap();
    /// assert_eq!(n.squarefree_part(), 1);
    ///
    /// // 2^101
    /// let n = Natural::from_str("2535301200456458802993406410752").unwrap();
    /// assert_eq!(n.squarefree_part(), 2);
    /// ```
    fn squarefree_part(&self) -> Self {
        if let Ok(n) = u64::try_from(self) {
            return Self::from(n.squarefree_part());
        }
        self.factor().squarefree_part()
    }
}
