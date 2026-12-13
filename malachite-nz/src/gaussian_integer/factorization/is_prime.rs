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
use crate::natural::Natural;
use malachite_base::num::arithmetic::traits::{AbsSquared, UnsignedAbs};
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::num::logic::traits::BitAccess;

// Decides the primality of a Gaussian integer a + bi with `test`, a primality test for rational
// integers. A Gaussian integer with b = 0 is prime exactly when |a| is a prime congruent to 3 mod
// 4, and likewise with a = 0; otherwise it is prime exactly when its norm a^2 + b^2 is prime.
//
// This is the reduction in fmpzi_is_prime and fmpzi_is_probabprime from fmpzi/is_prime.c and
// fmpzi/is_probabprime.c, FLINT 3.7.0-dev.
pub(crate) fn gaussian_integer_is_prime_with_test(
    n: &GaussianInteger,
    test: fn(&Natural) -> bool,
) -> bool {
    let axis = if n.imaginary == 0u32 {
        Some(&n.real)
    } else if n.real == 0u32 {
        Some(&n.imaginary)
    } else {
        None
    };
    match axis {
        // |x| = 3 mod 4: the low two bits are both set
        Some(x) => {
            let x = x.unsigned_abs_ref();
            x.get_bit(0) && x.get_bit(1) && test(x)
        }
        None => test(&n.abs_squared().unsigned_abs()),
    }
}

impl IsPrime for GaussianInteger {
    /// Determines whether a [`GaussianInteger`] is prime.
    ///
    /// A Gaussian integer $a + bi$ with $b = 0$ is prime exactly when $|a|$ is a prime congruent to
    /// 3 mod 4, and likewise with $a = 0$. Otherwise, it is prime exactly when its norm $a^2 + b^2$
    /// is prime. The result is proven.
    ///
    /// # Worst-case complexity
    /// $T(n) = n^{O(\log\log n)}$
    ///
    /// $M(n) = n^{O(\log\log n)}$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::IsPrime;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// assert!(GaussianInteger::from_str("3").unwrap().is_prime());
    /// assert!(GaussianInteger::from_str("3i").unwrap().is_prime());
    /// assert!(GaussianInteger::from_str("1+i").unwrap().is_prime());
    /// assert!(GaussianInteger::from_str("2+i").unwrap().is_prime());
    /// assert!(!GaussianInteger::from_str("2").unwrap().is_prime());
    /// assert!(!GaussianInteger::from_str("5").unwrap().is_prime());
    /// assert!(!GaussianInteger::from_str("i").unwrap().is_prime());
    /// ```
    #[inline]
    fn is_prime(&self) -> bool {
        gaussian_integer_is_prime_with_test(self, Natural::is_prime)
    }
}
