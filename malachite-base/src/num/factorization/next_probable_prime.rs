// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::factorization::traits::{
    CheckedNextProbablePrime, NextProbablePrime, NextProbablePrimeAssign,
};

macro_rules! impl_next_probable_prime {
    ($t:ident) => {
        impl NextProbablePrime for $t {
            type Output = $t;

            /// Finds the smallest probable prime greater than a number.
            ///
            /// $f(x) = p$, where $p$ is the smallest probable prime greater than $x$.
            ///
            /// # Expected complexity
            /// $T(n) = O(n^2)$
            ///
            /// $M(n) = O(1)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            ///
            /// # Panics
            /// Panics if the probable prime is greater than the type's maximum value.
            ///
            /// # Examples
            /// See [here](super::next_probable_prime#next_probable_prime).
            #[inline]
            fn next_probable_prime(self) -> $t {
                self.checked_next_probable_prime()
                    .expect("Next probable prime is too large to represent")
            }
        }

        impl NextProbablePrimeAssign for $t {
            /// Replaces a number with the smallest probable prime greater than it.
            ///
            /// $x \\gets p$, where $p$ is the smallest probable prime greater than $x$.
            ///
            /// # Expected complexity
            /// $T(n) = O(n^2)$
            ///
            /// $M(n) = O(1)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            ///
            /// # Panics
            /// Panics if the probable prime is greater than the type's maximum value.
            ///
            /// # Examples
            /// See [here](super::next_probable_prime#next_probable_prime_assign).
            #[inline]
            fn next_probable_prime_assign(&mut self) {
                *self = self.next_probable_prime();
            }
        }
    };
}
apply_to_unsigneds!(impl_next_probable_prime);
