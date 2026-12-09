// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2012 William Hart
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::FloorSqrt;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::Primes;
use malachite_base::num::modular::traits::{DivisibleBy, ModPowerOf2};
use malachite_base::num::number_theory::traits::Gcd;

// The prime factorization of n, in the order in which FLINT's sieve finds the factors: the odd
// primes at most `sieve_bound` in increasing order, then 2, then the prime factor above
// `sieve_bound`, if any (there is at most one, since sieve_bound^2 >= n).
//
// The loop always ends with n = 1, at the latest at the largest odd prime q <= sieve_bound: n <
// (sieve_bound + 1)^2 / 4, and by Bertrand's postulate q > sieve_bound / 2, so q^2 > n. (When
// sieve_bound = 2 there are no odd primes, but then n <= 2, and n = 1 after removing the twos.)
fn sieve_order_factors(mut n: u64, odd_primes: &[u64], sieve_bound: u64) -> Vec<(u64, u64)> {
    let mut factors = Vec::new();
    let twos = n.trailing_zeros();
    n >>= twos;
    let mut leftover = 1;
    for &p in odd_primes {
        if n == 1 {
            break;
        }
        if p * p > n {
            // n is prime
            if n <= sieve_bound {
                factors.push((n, 1));
            } else {
                leftover = n;
            }
            n = 1;
            break;
        }
        let mut e = 0;
        while n.divisible_by(p) {
            n /= p;
            e += 1;
        }
        if e != 0 {
            factors.push((p, e));
        }
    }
    debug_assert_eq!(n, 1);
    if twos != 0 {
        factors.push((2, u64::from(twos)));
    }
    if leftover != 1 {
        factors.push((leftover, 1));
    }
    factors
}

// The reduced primitive forms (a, b, c) of discriminant d < 0, |b| <= a <= c with b >= 0 when |b| =
// a or a = c, in FLINT's order: by increasing |b| (b = d mod 2), and for each b by the divisors a
// of (b^2 - d) / 4 in the order of a mixed-radix counter over the exponents of its prime factors,
// each form (a, b, c) followed by (a, -b, c) when that is a different reduced form. Empty if d is
// not 0 or 1 mod 4.
//
// The order matters: `class_group_series` takes its generators from the first forms, so it
// determines the class field tower and its polynomials.
//
// Requires |d| < 2^30 (checked only in debug builds). Panics if d >= 0.
//
// The time is O(|d| / log |d|): for each of the O(sqrt(|d|)) values of b, (b^2 - d) / 4 is factored
// by trial division with the O(sqrt(|d|) / log |d|) primes up to sqrt(|d|), and the divisors add
// only O(sqrt(|d|) log |d|) in total. The memory is O(sqrt(|d|) / log |d| + h), with h the class
// number.
//
// This is equivalent to `qfb_reduced_forms` from `qfb/reduced_forms.c`, FLINT 3.7.0-dev. FLINT's
// sieve is replaced by trial division with the same order of factors, and its variant for very
// large |d| (beyond about 4.6 * 10^9, where its table of primes runs out) is not needed for |d| <
// 2^30.
pub fn reduced_forms(d: i64) -> Vec<(i64, i64, i64)> {
    assert!(d < 0);
    let abs_d = d.unsigned_abs();
    debug_assert!(abs_d < 1 << 30);
    let mut forms = Vec::new();
    // d must be 0 or 1 mod 4, i.e. -d = 0 or 3 mod 4
    if matches!(abs_d.mod_power_of_2(2), 1 | 2) {
        return forms;
    }
    // the largest b, and the bound of FLINT's sieving primes
    let blim = (abs_d / 3).floor_sqrt();
    let sieve_bound = (blim * blim + abs_d).floor_sqrt();
    let odd_primes: Vec<u64> = u64::primes_less_than_or_equal_to(&sieve_bound)
        .skip(1)
        .collect();
    let mut b = abs_d & 1;
    while b <= blim {
        let n = (b * b + abs_d) >> 2;
        let factors = sieve_order_factors(n, &odd_primes, sieve_bound);
        // the prime powers p^e dividing n, for resetting the counter
        let full_powers: Vec<u64> = factors
            .iter()
            .map(|&(p, e)| p.pow(u32::exact_from(e)))
            .collect();
        let mut pows = alloc::vec![0u64; factors.len()];
        // a = prod p_i^pows[i]
        let mut a = 1;
        loop {
            let c = n / a;
            if a <= c && b <= a {
                let g = if b == 0 { c.gcd(a) } else { a.gcd(c.gcd(b)) };
                if g == 1 {
                    let (ai, bi, ci) = (i64::exact_from(a), i64::exact_from(b), i64::exact_from(c));
                    forms.push((ai, bi, ci));
                    if b != 0 && a != c && b != a {
                        forms.push((ai, -bi, ci));
                    }
                }
            }
            // the next exponents, the first varying fastest
            let mut i = 0;
            while i < pows.len() {
                pows[i] += 1;
                if pows[i] > factors[i].1 {
                    pows[i] = 0;
                    a /= full_powers[i];
                    i += 1;
                } else {
                    a *= factors[i].0;
                    break;
                }
            }
            if i == pows.len() {
                break;
            }
        }
        b += 2;
    }
    forms
}
