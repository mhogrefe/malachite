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

use crate::num::arithmetic::traits::{Parity, WrappingMulAssign, WrappingMulSubMul};
use crate::num::basic::integers::PrimitiveInt;
use crate::num::basic::signeds::PrimitiveSigned;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::{ExactFrom, WrappingFrom};
use crate::num::factorization::primes::primes_below_2_64_descending;
use crate::num::factorization::traits::CheckedRamanujanTau;
use crate::num::logic::traits::SignificantBits;
use crate::num::modular::traits::{ModMul, ModMulAssign, ModPow, ModSub};
use crate::polynomial::Polynomial;
use crate::polynomial::series::traits::{ModPowerOf2SquareTruncated, ModSquareTruncated};
use crate::unsigned_polynomial::UnsignedPolynomial;
use alloc::vec;
use alloc::vec::Vec;

/// Returns the coefficients of $\prod_ {k \geq 1} (1 - q^k)^6$ below $x^\text{len}$, computed as in
/// `arith_ramanujan_tau_series` from `arith/ramanujan_tau.c`, FLINT 3.7.0-dev, by squaring the sum
/// $\sum_ {j \geq 0} (-1)^j (2j + 1) q^{j(j + 1)/2}$ from Jacobi's identity. These are small enough
/// to fit in an [`i128`].
///
/// This is not part of the public API; it is public so that `malachite-nz` can compute the series
/// of the Ramanujan tau function.
#[doc(hidden)]
pub fn eta_6_coefficients(len: usize) -> Vec<i128> {
    let mut coefficients = vec![0i128; len];
    let mut j = 0;
    let mut jv = 0;
    while jv < len {
        let t = (j << 1) + 1;
        let mut k = 0;
        let mut kv = 0;
        while jv + kv < len {
            let c = i128::exact_from(t * ((k << 1) + 1));
            if (j + k).odd() {
                coefficients[jv + kv] -= c;
            } else {
                coefficients[jv + kv] += c;
            }
            k += 1;
            kv += k;
        }
        j += 1;
        jv += j;
    }
    coefficients
}

// tau(n) mod 2^128, where `factors` is the factorization of n and `max_prime` its largest prime.
//
// This is _arith_ramanujan_tau from arith/ramanujan_tau.c, FLINT 3.7.0-dev, with wrapping
// arithmetic.
fn ramanujan_tau_mod_power_of_2_128(factors: &[(u64, u8)], max_prime: u64) -> u128 {
    let len = max_prime + 1;
    let eta_6 = UnsignedPolynomial::from_coefficients_asc(
        eta_6_coefficients(usize::exact_from(len))
            .into_iter()
            .map(u128::wrapping_from)
            .collect(),
    );
    // Delta(q) = q prod (1 - q^k)^24, so tau(m) is the coefficient of x^(m - 1) of the fourth power
    // of `eta_6`.
    let eta_24 = eta_6
        .mod_power_of_2_square_truncated(len - 1, 128)
        .mod_power_of_2_square_truncated(len - 1, 128);
    let mut tau = 1u128;
    for &(p, e) in factors {
        let tau_p = eta_24.coefficient(p - 1);
        let p_11 = u128::from(p).wrapping_pow(11);
        let mut prev = 1u128;
        let mut this = tau_p;
        for _ in 1..e {
            let next = tau_p.wrapping_mul_sub_mul(this, p_11, prev);
            prev = this;
            this = next;
        }
        tau.wrapping_mul_assign(this);
    }
    tau
}

// tau(n) mod q, where `factors` is the factorization of n, `max_prime` its largest prime, and q is
// prime.
//
// This is _arith_ramanujan_tau from arith/ramanujan_tau.c, FLINT 3.7.0-dev, with modular
// arithmetic.
fn ramanujan_tau_mod(factors: &[(u64, u8)], max_prime: u64, q: u64) -> u64 {
    let len = max_prime + 1;
    let q_128 = i128::from(q);
    let eta_6 = UnsignedPolynomial::from_coefficients_asc(
        eta_6_coefficients(usize::exact_from(len))
            .into_iter()
            .map(|c| u64::wrapping_from(c.rem_euclid(q_128)))
            .collect(),
    );
    let eta_24 = eta_6
        .mod_square_truncated(len - 1, q)
        .mod_square_truncated(len - 1, q);
    let mut tau = 1u64;
    for &(p, e) in factors {
        let tau_p = eta_24.coefficient(p - 1);
        let p_11 = (p % q).mod_pow(11, q);
        let mut prev = 1u64;
        let mut this = tau_p;
        for _ in 1..e {
            let next = tau_p.mod_mul(this, q).mod_sub(p_11.mod_mul(prev, q), q);
            prev = this;
            this = next;
        }
        tau.mod_mul_assign(this, q);
    }
    tau
}

// tau(n), or None if it is not representable as an S, where S is a signed type no wider than 128
// bits.
//
// The value is computed modulo 2^128. By Deligne's bound, |tau(n)| <= d(n) n^(11/2), where d(n) is
// the number of divisors of n; if this is less than 2^127, the residue determines tau(n).
// Otherwise, if the residue c, taken in [-2^127, 2^127), is representable as an S, then it is the
// only candidate, and it is checked modulo 64-bit primes q until 2^128 prod q exceeds twice the
// bound. A mismatch means that tau(n) is not representable.
//
// FLINT has no word-sized version; this follows arith_ramanujan_tau from arith/ramanujan_tau.c,
// FLINT 3.7.0-dev.
fn checked_ramanujan_tau<T: PrimitiveUnsigned, S: PrimitiveSigned + TryFrom<i128>>(
    n: T,
) -> Option<S> {
    if n == T::ZERO {
        return Some(S::ZERO);
    }
    let mut factors = Vec::new();
    let mut d = 1u64;
    let mut max_prime = 1;
    for (p, e) in n.factor() {
        assert!(
            p.significant_bits() <= u64::WIDTH,
            "The prime factors must be less than 2^64"
        );
        let p: u64 = p.wrapping_into();
        max_prime = max_prime.max(p);
        d *= u64::from(e) + 1;
        factors.push((p, e));
    }
    let c = i128::wrapping_from(ramanujan_tau_mod_power_of_2_128(&factors, max_prime));
    let c_s = S::try_from(c).ok()?;
    // |tau(n)| < 2^bound_bits
    let bound_bits = d.significant_bits() + (11 * n.significant_bits()).div_ceil(2);
    if bound_bits < 128 {
        return Some(c_s);
    }
    // Each q exceeds 2^63, so the modulus exceeds 2^(128 + 63 * primes)
    let mut modulus_bits = 128;
    let mut primes = primes_below_2_64_descending();
    while modulus_bits <= bound_bits {
        let q = primes.next().unwrap();
        let c_q = u64::wrapping_from(c.rem_euclid(i128::from(q)));
        if ramanujan_tau_mod(&factors, max_prime, q) != c_q {
            return None;
        }
        modulus_bits += 63;
    }
    Some(c_s)
}

macro_rules! impl_checked_ramanujan_tau {
    ($t:ident, $s:ident) => {
        impl CheckedRamanujanTau for $t {
            type Output = $s;

            /// Computes the Ramanujan tau function of a number, returning `None` if the result is
            /// not representable as a signed integer of the same width.
            ///
            /// $$
            /// \sum_ {n=1}^\infty \tau(n) q^n = q \prod_ {k=1}^\infty (1 - q^k)^{24},
            /// $$
            /// and $f(n) = \tau(n)$. By convention, $\tau(0) = 0$.
            ///
            /// The value is computed modulo $2^{128}$ and, when Deligne's bound $|\tau(n)| \leq
            /// d(n) n^{11/2}$ (where $d(n)$ is the number of divisors of $n$) doesn't settle it,
            /// confirmed modulo a few 64-bit primes, so the result is exact.
            ///
            /// # Worst-case complexity
            /// $T(n, p) = \exp(O(\sqrt{n \log n})) + O(p^{\log_2 3})$
            ///
            /// $M(n, p) = \exp(O(\sqrt{n \log n})) + O(p)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and
            /// $p$ is the largest prime factor of `self`. The first term is the cost of factoring
            /// `self` with [`Factor::factor`](crate::num::factorization::traits::Factor::factor);
            /// for types of at most 64 bits, that takes $O(2^{n/4})$ time and constant memory. The
            /// second is the cost of the series of $\Delta(q)$ up to $q^p$, so the time grows with
            /// the largest prime factor, and is only practical when that is small.
            ///
            /// # Panics
            /// Panics if `self` has a prime factor greater than $2^{64}$.
            ///
            /// # Examples
            /// See [here](super::ramanujan_tau#checked_ramanujan_tau).
            ///
            /// This is equivalent to `arith_ramanujan_tau` from `arith.h`, FLINT 3.7.0-dev.
            #[inline]
            fn checked_ramanujan_tau(&self) -> Option<$s> {
                checked_ramanujan_tau::<$t, $s>(*self)
            }
        }
    };
}
impl_checked_ramanujan_tau!(u8, i8);
impl_checked_ramanujan_tau!(u16, i16);
impl_checked_ramanujan_tau!(u32, i32);
impl_checked_ramanujan_tau!(u64, i64);
impl_checked_ramanujan_tau!(usize, isize);
impl_checked_ramanujan_tau!(u128, i128);
