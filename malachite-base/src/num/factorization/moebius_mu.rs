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
use crate::num::factorization::traits::MoebiusMu;
use crate::num::logic::traits::NotAssign;

// The odd numbers below this are looked up in `MOEBIUS_ODD`.
//
// The base-2 logarithm of `MU_LOOKUP_CUTOFF`.
const MU_LOOKUP_CUTOFF_BITS: u64 = 10;

// This is FLINT_MU_LOOKUP_CUTOFF from ulong_extras/moebius_mu.c, FLINT 3.7.0-dev.
const MU_LOOKUP_CUTOFF: usize = 1 << MU_LOOKUP_CUTOFF_BITS;

// The Möbius function of the odd numbers 1, 3, 5, ..., MU_LOOKUP_CUTOFF - 1.
const fn moebius_odd() -> [i8; MU_LOOKUP_CUTOFF >> 1] {
    let mut mu = [1i8; MU_LOOKUP_CUTOFF];
    mu[0] = 0;
    let mut p = 2;
    while p < MU_LOOKUP_CUTOFF {
        // trial division suffices for these small p
        let mut is_prime = true;
        let mut d = 2;
        while d * d <= p {
            if p.is_multiple_of(d) {
                is_prime = false;
                break;
            }
            d += 1;
        }
        if is_prime {
            let mut q = p;
            while q < MU_LOOKUP_CUTOFF {
                mu[q] = -mu[q];
                q += p;
            }
            let mut q = p * p;
            while q < MU_LOOKUP_CUTOFF {
                mu[q] = 0;
                q += p * p;
            }
        }
        p += 1;
    }
    let mut odd = [0i8; MU_LOOKUP_CUTOFF >> 1];
    let mut i = 0;
    while i < MU_LOOKUP_CUTOFF >> 1 {
        odd[i] = mu[(i << 1) + 1];
        i += 1;
    }
    odd
}

// This is FLINT_MOEBIUS_ODD from ulong_extras/moebius_mu.c, FLINT 3.7.0-dev, computed rather than
// listed, with one entry per odd number instead of two bits.
const MOEBIUS_ODD: [i8; MU_LOOKUP_CUTOFF >> 1] = moebius_odd();

// This is n_moebius_mu from ulong_extras/moebius_mu.c, FLINT 3.7.0-dev.
fn moebius_mu<T: PrimitiveUnsigned>(n: T) -> i8 {
    if n.even() {
        if n.divisible_by_power_of_2(2) {
            return 0;
        }
        return -moebius_mu_odd(n >> 1);
    }
    moebius_mu_odd(n)
}

// n must be odd.
fn moebius_mu_odd<T: PrimitiveUnsigned>(n: T) -> i8 {
    // n < MU_LOOKUP_CUTOFF, without converting MU_LOOKUP_CUTOFF to T, where it may not fit
    if n.significant_bits() <= MU_LOOKUP_CUTOFF_BITS {
        let i: usize = n.wrapping_into();
        return MOEBIUS_ODD[i >> 1];
    }
    // weed out just a few more common squares first
    if n.divisible_by(T::from(9u8)) || n.divisible_by(T::from(25u8)) {
        return 0;
    }
    let mut odd_count = false;
    for (_, e) in n.factor() {
        if e != 1 {
            return 0;
        }
        odd_count.not_assign();
    }
    if odd_count { -1 } else { 1 }
}

macro_rules! impl_moebius_mu {
    ($t:ident) => {
        impl MoebiusMu for $t {
            /// Computes the Möbius function of a number.
            ///
            /// $$
            /// f(n) = \mu(n) = \\begin{cases}
            ///     (-1)^k & \text{if } n = p_1 p_2 \cdots p_k, \\\\
            ///     0 & \text{otherwise},
            /// \\end{cases}
            /// $$
            /// where $p_1, p_2, \ldots, p_k$ are distinct primes. So $\mu(1) = 1$, and by
            /// convention $\mu(0) = 0$.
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
            /// See [here](super::moebius_mu#moebius_mu).
            #[inline]
            fn moebius_mu(&self) -> i8 {
                moebius_mu(*self)
            }
        }
    };
}
apply_to_unsigneds!(impl_moebius_mu);
