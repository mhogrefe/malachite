// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2007, 2008 William Hart
//
//      Copyright © 2008 Peter Shrimpton
//
//      Copyright © 2010 Fredrik Johansson
//
//      Copyright © 2015 Dana Jacobsen
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::integers::USIZE_IS_U32;
use crate::num::conversion::traits::WrappingFrom;
use crate::num::factorization::is_prime::u64_is_prime;
use crate::num::factorization::is_prime_tables::{MOD_30_PRIME_LOOKUP, ODD_PRIME_LOOKUP};
use crate::num::factorization::traits::{CheckedNextPrime, IsPrime};
use crate::num::modular::traits::ModPowerOf2;

// The largest prime less than 2^64.
#[doc(hidden)]
pub const U64_MAX_PRIME: u64 = 18446744073709551557;

// The same, as a `u128`.
const U64_MAX_PRIME_U128: u128 = 18446744073709551557;

// The largest prime less than 2^128.
const U128_MAX_PRIME: u128 = 340282366920938463463374607431768211297;

// The primes 2^63 + d for the d below, the first 64 primes above 2^63.
const N_MODULUS: u64 = 1 << 63;
const N_MODULAR_PRIMES: [u16; 64] = [
    29, 99, 123, 131, 155, 255, 269, 359, 435, 449, 453, 485, 491, 543, 585, 599, 753, 849, 879,
    885, 903, 995, 1209, 1251, 1311, 1373, 1403, 1485, 1533, 1535, 1545, 1551, 1575, 1601, 1625,
    1655, 1701, 1709, 1845, 1859, 1913, 1995, 2045, 2219, 2229, 2321, 2363, 2385, 2483, 2499, 2523,
    2543, 2613, 2639, 2679, 2829, 2931, 3089, 3165, 3189, 3245, 3273, 3291, 3341,
];

const WHEEL: [u8; 8] = [1, 7, 11, 13, 17, 19, 23, 29];
const WHEEL_INDEX: [u8; 30] =
    [0, 0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 4, 4, 4, 4, 5, 5, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7];

// For each residue r mod 30, the distance from r to the next residue coprime to 30, and that
// residue.
const NEXT_MOD_30: [u8; 30] =
    [1, 6, 5, 4, 3, 2, 1, 4, 3, 2, 1, 2, 1, 4, 3, 2, 1, 2, 1, 4, 3, 2, 1, 6, 5, 4, 3, 2, 1, 2];
const NEXT_INDEX: [u8; 30] = [
    1, 7, 7, 7, 7, 7, 7, 11, 11, 11, 11, 13, 13, 17, 17, 17, 17, 19, 19, 23, 23, 23, 23, 29, 29,
    29, 29, 29, 29, 1,
];

// The smallest prime greater than n, or None if there is none below 2^64.
//
// This is equivalent to `n_nextprime` from `ulong_extras/is_prime.c`, FLINT 3.7.0-dev, which throws
// instead of returning None.
pub(crate) fn u64_checked_next_prime(mut n: u64) -> Option<u64> {
    if n < 32749 {
        if n <= 1 {
            return Some(2);
        }
        let i = usize::wrapping_from(((n + 1) >> 1) >> 6);
        let j = ((n + 1) >> 1).mod_power_of_2(6);
        let b = ODD_PRIME_LOOKUP[i];
        let i = u64::wrapping_from(i);
        Some(if b >> j != 0 {
            (i << 7) + (u64::from((b >> j).trailing_zeros()) << 1) + (j << 1) + 1
        } else {
            ((i + 1) << 7)
                + (u64::from(ODD_PRIME_LOOKUP[usize::wrapping_from(i) + 1].trailing_zeros()) << 1)
                + 1
        })
    } else if n < 1048573 {
        let mut i = usize::wrapping_from((n + 1) / 30);
        let mut j = WHEEL_INDEX[usize::wrapping_from((n + 1) % 30)];
        let mut b = MOD_30_PRIME_LOOKUP[i];
        while b >> j == 0 {
            i += 1;
            b = MOD_30_PRIME_LOOKUP[i];
            j = 0;
        }
        Some(
            30 * u64::wrapping_from(i)
                + u64::from(WHEEL[usize::wrapping_from((b >> j).trailing_zeros() + u32::from(j))]),
        )
    } else {
        if n >= N_MODULUS && n < N_MODULUS + u64::from(N_MODULAR_PRIMES[63]) {
            for &d in &N_MODULAR_PRIMES {
                if N_MODULUS + u64::from(d) > n {
                    return Some(N_MODULUS + u64::from(d));
                }
            }
        }
        if n >= U64_MAX_PRIME {
            return None;
        }
        let mut index = usize::wrapping_from(n % 30);
        loop {
            n += u64::from(NEXT_MOD_30[index]);
            index = usize::from(NEXT_INDEX[index]);
            if u64_is_prime(n) {
                return Some(n);
            }
        }
    }
}

// The smallest u128 greater than n that satisfies `test`, a primality test that is exact on u64s,
// or None if there is none: below 2^64, the prime from `u64_checked_next_prime`, and above, a
// search over the residues coprime to 30 as in `n_nextprime`. The largest prime below 2^128 is
// U128_MAX_PRIME, so for n at least that, there is none.
pub(crate) fn u128_checked_next_by(mut n: u128, test: fn(&u128) -> bool) -> Option<u128> {
    if n < U64_MAX_PRIME_U128 {
        return u64_checked_next_prime(u64::wrapping_from(n)).map(u128::from);
    }
    if n >= U128_MAX_PRIME {
        return None;
    }
    let mut index = usize::wrapping_from(n % 30);
    loop {
        n += u128::from(NEXT_MOD_30[index]);
        index = usize::from(NEXT_INDEX[index]);
        if test(&n) {
            return Some(n);
        }
    }
}

macro_rules! impl_checked_next_prime_small {
    ($t:ident) => {
        impl CheckedNextPrime for $t {
            type Output = $t;

            /// Finds the smallest prime greater than a number, returning `None` if it is not
            /// representable.
            ///
            /// $$
            /// f(x) = \\begin{cases}
            ///     \operatorname{Some}(p) & \text{if} \\quad p < 2^W, \\\\
            ///     \operatorname{None} & \text{if} \\quad p \geq 2^W,
            /// \\end{cases}
            /// $$
            /// where $p$ is the smallest prime greater than $x$ and $W$ is `Self::WIDTH`.
            ///
            /// The answer for a number less than 32749 is looked up in a table of the odd primes,
            /// and for a number less than 1048573, in a table of the primes indexed by residues
            /// coprime to 30. Larger numbers are handled as in the `u64` implementation.
            ///
            /// This is equivalent to `n_nextprime` from `ulong_extras/is_prime.c`, FLINT 3.7.0-dev,
            /// which throws an exception instead of returning `None`.
            ///
            /// # Expected complexity
            /// $T(n) = O(n^2)$
            ///
            /// $M(n) = O(1)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            ///
            /// # Examples
            /// See [here](super::checked_next_prime#checked_next_prime).
            #[inline]
            fn checked_next_prime(self) -> Option<$t> {
                u64_checked_next_prime(u64::from(self)).and_then(|p| $t::try_from(p).ok())
            }
        }
    };
}
impl_checked_next_prime_small!(u8);
impl_checked_next_prime_small!(u16);
impl_checked_next_prime_small!(u32);

impl CheckedNextPrime for u64 {
    type Output = Self;

    /// Finds the smallest prime greater than a number, returning `None` if it is not representable.
    ///
    /// $$
    /// f(x) = \\begin{cases}
    ///     \operatorname{Some}(p) & \text{if} \\quad p < 2^W, \\\\
    ///     \operatorname{None} & \text{if} \\quad p \geq 2^W,
    /// \\end{cases}
    /// $$
    /// where $p$ is the smallest prime greater than $x$ and $W$ is `Self::WIDTH`.
    ///
    /// The answer for a number less than 32749 is looked up in a table of the odd primes, and for a
    /// number less than 1048573, in a table of the primes indexed by residues coprime to 30. Just
    /// above $2^{63}$, a table of the primes there is used. Otherwise, the numbers after the input
    /// that are coprime to 30 are tested in order with [`is_prime`](IsPrime::is_prime).
    ///
    /// This is equivalent to `n_nextprime` from `ulong_extras/is_prime.c`, FLINT 3.7.0-dev, which
    /// throws an exception instead of returning `None`.
    ///
    /// # Expected complexity
    /// $T(n) = O(n^2)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// See [here](super::checked_next_prime#checked_next_prime).
    #[inline]
    fn checked_next_prime(self) -> Option<Self> {
        u64_checked_next_prime(self)
    }
}

impl CheckedNextPrime for usize {
    type Output = Self;

    /// Finds the smallest prime greater than a number, returning `None` if it is not representable.
    ///
    /// $$
    /// f(x) = \\begin{cases}
    ///     \operatorname{Some}(p) & \text{if} \\quad p < 2^W, \\\\
    ///     \operatorname{None} & \text{if} \\quad p \geq 2^W,
    /// \\end{cases}
    /// $$
    /// where $p$ is the smallest prime greater than $x$ and $W$ is `Self::WIDTH`.
    ///
    /// The input is handled as a `u32` or a `u64`, depending on the width of a `usize`.
    ///
    /// # Expected complexity
    /// $T(n) = O(n^2)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// See [here](super::checked_next_prime#checked_next_prime).
    fn checked_next_prime(self) -> Option<Self> {
        if USIZE_IS_U32 {
            u32::wrapping_from(self)
                .checked_next_prime()
                .map(Self::wrapping_from)
        } else {
            u64::wrapping_from(self)
                .checked_next_prime()
                .map(Self::wrapping_from)
        }
    }
}

impl CheckedNextPrime for u128 {
    type Output = Self;

    /// Finds the smallest prime greater than a number, returning `None` if it is not representable.
    ///
    /// $$
    /// f(x) = \\begin{cases}
    ///     \operatorname{Some}(p) & \text{if} \\quad p < 2^W, \\\\
    ///     \operatorname{None} & \text{if} \\quad p \geq 2^W,
    /// \\end{cases}
    /// $$
    /// where $p$ is the smallest prime greater than $x$ and $W$ is `Self::WIDTH`.
    ///
    /// A number less than $2^{64} - 59$, the largest prime less than $2^{64}$, is handled as a
    /// `u64`. For a larger number, the numbers after it that are coprime to 30 are tested in order
    /// with [`is_prime`](IsPrime::is_prime).
    ///
    /// # Expected complexity
    /// $T(n) = O(n^2)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// See [here](super::checked_next_prime#checked_next_prime).
    #[inline]
    fn checked_next_prime(self) -> Option<Self> {
        u128_checked_next_by(self, Self::is_prime)
    }
}
