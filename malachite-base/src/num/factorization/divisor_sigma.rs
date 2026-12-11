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

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::factorization::traits::{CheckedDivisorSigma, DivisorSigma};

// The sum of the kth powers of the divisors of n, or None if it is not representable; 0 for n = 0.
// Each prime power p^e contributes the factor 1 + p^k + p^(2k) + ... + p^(ek).
//
// FLINT has no word-sized version; this follows fmpz_divisor_sigma from fmpz/divisor_sigma.c, FLINT
// 3.7.0-dev, which computes each factor as (p^(k(e + 1)) - 1) / (p^k - 1), but sums the powers
// instead, so that no intermediate value exceeds the result.
pub(crate) fn checked_divisor_sigma<T: PrimitiveUnsigned>(n: T, k: u64) -> Option<T> {
    if n == T::ZERO {
        return Some(T::ZERO);
    }
    let mut sigma = T::ONE;
    for (p, e) in n.factor() {
        let term = if k == 0 {
            T::from(e).checked_add(T::ONE)?
        } else {
            // 1 + q + ... + q^e, by Horner's rule. Adding 1 can't overflow: sum * q = 2^w - 1 would
            // need q + ... + q^i = 2^w - 1, whose only solution is i = 1 and q = 2^w - 1 = (2^(w/2)
            // - 1)(2^(w/2) + 1), which is not a prime power.
            let q = p.checked_pow(k)?;
            let mut sum = T::ONE;
            for _ in 0..e {
                sum = sum.checked_mul(q)? + T::ONE;
            }
            sum
        };
        sigma = sigma.checked_mul(term)?;
    }
    Some(sigma)
}

macro_rules! impl_divisor_sigma {
    ($t:ident) => {
        impl CheckedDivisorSigma for $t {
            type Output = $t;

            /// Computes the sum of the $k$th powers of the divisors of a number, returning `None`
            /// if the result is not representable.
            ///
            /// $$
            /// f(n, k) = \sigma_k(n) = \sum_ {d \mid n} d^k,
            /// $$
            /// where the sum is over the positive divisors $d$ of $n$. In particular, $\sigma_0(n)$
            /// is the number of divisors of $n$ and $\sigma_1(n)$ is their sum. By convention,
            /// $\sigma_k(0) = 0$.
            ///
            /// # Worst-case complexity
            /// $T(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// $M(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            /// The cost is that of factoring `self` with
            /// [`Factor::factor`](crate::num::factorization::traits::Factor::factor); for types of
            /// at most 64 bits, that takes $O(2^{n/4})$ time and constant memory.
            ///
            /// # Examples
            /// See [here](super::divisor_sigma#checked_divisor_sigma).
            #[inline]
            fn checked_divisor_sigma(&self, k: u64) -> Option<$t> {
                checked_divisor_sigma(*self, k)
            }
        }

        impl DivisorSigma for $t {
            type Output = $t;

            /// Computes the sum of the $k$th powers of the divisors of a number.
            ///
            /// $$
            /// f(n, k) = \sigma_k(n) = \sum_ {d \mid n} d^k,
            /// $$
            /// where the sum is over the positive divisors $d$ of $n$. In particular, $\sigma_0(n)$
            /// is the number of divisors of $n$ and $\sigma_1(n)$ is their sum. By convention,
            /// $\sigma_k(0) = 0$.
            ///
            /// # Worst-case complexity
            /// $T(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// $M(n) = \exp(O(\sqrt{n \log n}))$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
            /// The cost is that of factoring `self` with
            /// [`Factor::factor`](crate::num::factorization::traits::Factor::factor); for types of
            /// at most 64 bits, that takes $O(2^{n/4})$ time and constant memory.
            ///
            /// # Panics
            /// Panics if the result is not representable.
            ///
            /// # Examples
            /// See [here](super::divisor_sigma#divisor_sigma).
            #[inline]
            fn divisor_sigma(&self, k: u64) -> $t {
                checked_divisor_sigma(*self, k).unwrap()
            }
        }
    };
}
apply_to_unsigneds!(impl_divisor_sigma);
