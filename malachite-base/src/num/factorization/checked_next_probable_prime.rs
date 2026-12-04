// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::factorization::checked_next_prime::u128_checked_next_by;
use crate::num::factorization::traits::{
    CheckedNextPrime, CheckedNextProbablePrime, IsProbablePrime,
};

// Below 2^64, the probable prime test is exact, so the next probable prime is the next prime.
macro_rules! impl_checked_next_probable_prime {
    ($t:ident) => {
        impl CheckedNextProbablePrime for $t {
            type Output = $t;

            /// Finds the smallest probable prime greater than a number, returning `None` if it is
            /// not representable.
            ///
            /// $$
            /// f(x) = \\begin{cases}
            ///     \operatorname{Some}(p) & \text{if} \\quad p < 2^W, \\\\
            ///     \operatorname{None} & \text{if} \\quad p \geq 2^W,
            /// \\end{cases}
            /// $$
            /// where $p$ is the smallest probable prime greater than $x$ and $W$ is `Self::WIDTH`.
            ///
            /// For this type the answer is exact: every probable prime of this size is prime, so
            /// this is the same as [`checked_next_prime`](CheckedNextPrime::checked_next_prime).
            ///
            /// # Expected complexity
            /// $T(n) = O(n^2)$
            ///
            /// $M(n) = O(1)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            ///
            /// # Examples
            /// See [here](super::checked_next_probable_prime#checked_next_probable_prime).
            #[inline]
            fn checked_next_probable_prime(self) -> Option<$t> {
                self.checked_next_prime()
            }
        }
    };
}
impl_checked_next_probable_prime!(u8);
impl_checked_next_probable_prime!(u16);
impl_checked_next_probable_prime!(u32);
impl_checked_next_probable_prime!(u64);
impl_checked_next_probable_prime!(usize);

impl CheckedNextProbablePrime for u128 {
    type Output = Self;

    /// Finds the smallest probable prime greater than a number, returning `None` if it is not
    /// representable.
    ///
    /// $$
    /// f(x) = \\begin{cases}
    ///     \operatorname{Some}(p) & \text{if} \\quad p < 2^W, \\\\
    ///     \operatorname{None} & \text{if} \\quad p \geq 2^W,
    /// \\end{cases}
    /// $$
    /// where $p$ is the smallest probable prime greater than $x$ and $W$ is `Self::WIDTH`.
    ///
    /// A number less than $2^{64} - 59$, the largest prime less than $2^{64}$, is handled as a
    /// `u64`, so the answer is prime. For a larger number, the numbers after it that are coprime to
    /// 30 are tested in order with [`is_probable_prime`](IsProbablePrime::is_probable_prime), whose
    /// Baillie–PSW test no known composite passes.
    ///
    /// # Expected complexity
    /// $T(n) = O(n^2)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// See [here](super::checked_next_probable_prime#checked_next_probable_prime).
    #[inline]
    fn checked_next_probable_prime(self) -> Option<Self> {
        u128_checked_next_by(self, Self::is_probable_prime)
    }
}
