// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2023 Mathieu Gouttenoire
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::gaussian_integer::factorization::is_prime::gaussian_integer_is_prime_with_test;
use crate::natural::Natural;
use malachite_base::num::factorization::traits::IsProbablePrime;

impl IsProbablePrime for GaussianInteger {
    /// Determines whether a [`GaussianInteger`] is a probable prime, using the Baillie–PSW test.
    ///
    /// A Gaussian integer $a + bi$ with $b = 0$ is prime exactly when $|a|$ is a prime congruent to
    /// 3 mod 4, and likewise with $a = 0$. Otherwise, it is prime exactly when its norm $a^2 + b^2$
    /// is prime. This function applies the Baillie–PSW test to $|a|$, $|b|$, or the norm
    /// accordingly. No composite that passes that test is known, and none has 64 bits or fewer.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^2 \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::IsProbablePrime;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// assert!(GaussianInteger::from_str("3").unwrap().is_probable_prime());
    /// assert!(GaussianInteger::from_str("3i").unwrap().is_probable_prime());
    /// assert!(
    ///     GaussianInteger::from_str("1+i")
    ///         .unwrap()
    ///         .is_probable_prime()
    /// );
    /// assert!(
    ///     GaussianInteger::from_str("2+i")
    ///         .unwrap()
    ///         .is_probable_prime()
    /// );
    /// assert!(!GaussianInteger::from_str("2").unwrap().is_probable_prime());
    /// assert!(!GaussianInteger::from_str("5").unwrap().is_probable_prime());
    /// assert!(!GaussianInteger::from_str("i").unwrap().is_probable_prime());
    /// ```
    #[inline]
    fn is_probable_prime(&self) -> bool {
        gaussian_integer_is_prime_with_test(self, Natural::is_probable_prime)
    }
}
