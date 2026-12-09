// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2009, 2010 William Hart
//
//      Copyright © 2010, 2012 Sebastian Pancratz
//
//      Copyright © 2011, 2024 Fredrik Johansson
//
//      Copyright © 2015 Kushagra Singh
//
//      Copyright © 2024 Albin Ahlbäck
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::arithmetic::add::limbs_slice_add_same_length_in_place_left;
use crate::natural::arithmetic::sub::{
    limbs_sub_same_length_in_place_left, limbs_sub_same_length_to_out,
};
use crate::natural::comparison::cmp::limbs_cmp_same_length;
use crate::natural::modular::mod_pow::LimbsRedc;
use crate::platform::Limb;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{IsPowerOf2, Parity};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::num::conversion::traits::{ExactFrom, PowerOf2Digits};
use malachite_base::num::factorization::factor::{
    FlintRandomState, u64_factor_pollard_brent, u64_factor_pollard_brent_single,
};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::Gcd;
use malachite_base::slices::slice_test_zero;

// A uniformly random value in [0, 2^bits), from `state`.
//
// This is flint_mpn_urandomb from mpn_extras/random.c, FLINT 3.7.0-dev, where FLINT_BITS is 64.
fn random_bits(state: &mut FlintRandomState, bits: u64) -> Natural {
    let num_words = bits.div_ceil(u64::WIDTH);
    let mut words: Vec<u64> = (0..num_words).map(|_| state.next_limb()).collect();
    let rem = bits & u64::WIDTH_MASK;
    if rem != 0 {
        *words.last_mut().unwrap() >>= u64::WIDTH - rem;
    }
    Natural::from_power_of_2_digits_asc(u64::WIDTH, words.into_iter()).unwrap()
}

// A uniformly random value in [0, m), from `state`. Requires m positive.
//
// This is fmpz_randm from fmpz/rand.c, FLINT 3.7.0-dev, for positive m, together with
// flint_mpn_urandomm from mpn_extras/random.c, where FLINT_BITS is 64: a word-sized m uses
// n_randint (fmpz_randm does so up to 62 bits, and flint_mpn_urandomm for a single limb), a larger
// one rejection sampling, or a single draw if it is a power of 2.
crate_test_fn! {natural_random_below(state: &mut FlintRandomState, m: &Natural) -> Natural {
    assert_ne!(*m, 0u32);
    let bits = m.significant_bits();
    if bits <= u64::WIDTH {
        return Natural::from(state.next_below(u64::exact_from(m)));
    }
    if m.is_power_of_2() {
        return random_bits(state, bits - 1);
    }
    loop {
        let x = random_bits(state, bits);
        if x < *m {
            return x;
        }
    }
}}

// Montgomery arithmetic modulo the odd n, which has at least two limbs, on fully reduced values.
//
// FLINT uses multiplication with a precomputed inverse, on values shifted left so that n's top bit
// is set. Values in Montgomery form, x R mod n with R a power of 2, give the same results: the map
// y -> y^2 + a and the product of differences commute with the scaling, each difference |X - Y| is
// (x - y) R or (y - x) R mod n, and since R is coprime to n, the gcds with n are unchanged.
struct RhoArithmetic<'a> {
    redc: LimbsRedc<'a>,
    out: Vec<Limb>,
}

// Subtracts n from xs if xs >= n; xs must be less than 2n.
fn reduce_once(xs: &mut [Limb], ns: &[Limb]) {
    if limbs_cmp_same_length(xs, ns) != Ordering::Less {
        limbs_sub_same_length_in_place_left(xs, ns);
    }
}

impl RhoArithmetic<'_> {
    // Sets y to y^2 + a mod n.
    //
    // This is flint_mpn_sqr_and_add_a from fmpz_factor/pollard_brent_single.c, FLINT 3.7.0-dev, on
    // values in Montgomery form.
    fn square_and_add(&mut self, y: &mut [Limb], a: &[Limb]) {
        self.redc.square(&mut self.out, y);
        // the square of a reduced value is less than n B^len, so its REDC is less than 2n
        reduce_once(&mut self.out, self.redc.ms);
        // since y < n and a < n, y + a < 2n
        if limbs_slice_add_same_length_in_place_left(&mut self.out, a)
            || limbs_cmp_same_length(&self.out, self.redc.ms) != Ordering::Less
        {
            limbs_sub_same_length_in_place_left(&mut self.out, self.redc.ms);
        }
        y.copy_from_slice(&self.out);
    }

    // Sets q to q * s mod n.
    fn mul_assign(&mut self, q: &mut [Limb], s: &[Limb]) {
        self.redc.mul(&mut self.out, q, s);
        reduce_once(&mut self.out, self.redc.ms);
        q.copy_from_slice(&self.out);
    }
}

// The gcd of q and n, or n if q is 0.
fn gcd_or_n(qs: &[Limb], n: &Natural) -> Natural {
    if slice_test_zero(qs) {
        n.clone()
    } else {
        Natural::from_limbs_asc(qs).gcd(n)
    }
}

// Pollard's rho method with Brent's cycle detection on the odd n, which has more than 64 bits,
// iterating y -> y^2 + a mod n from y and accumulating products of differences between gcds. The
// cycle length doubles until it exceeds `max_iters`. Returns a factor of n other than 1 and n if
// one is found, and None otherwise. Requires y < n and a < n.
//
// This is flint_mpn_factor_pollard_brent_single from fmpz_factor/pollard_brent_single.c, FLINT
// 3.7.0-dev, in Montgomery arithmetic (see `RhoArithmetic`). When the gcd is n, FLINT backtracks
// from the last saved value, but takes the gcd of the accumulated product with n again rather than
// that of each new difference, so it finds n again and fails; here the search fails directly.
fn limbs_factor_pollard_brent_single(
    n: &Natural,
    a: &Natural,
    y: &Natural,
    max_iters: u64,
) -> Option<Natural> {
    let ms = n.as_limbs_asc();
    let len = ms.len();
    let redc = LimbsRedc::new(ms);
    let a = redc.to_redc(a.as_limbs_asc());
    let mut y = redc.to_redc(y.as_limbs_asc());
    // 1 in Montgomery form
    let mut q = redc.to_redc(&[1]);
    let mut arithmetic = RhoArithmetic {
        redc,
        out: vec![0; len],
    };
    let mut buffer = vec![0; len << 1];
    let (x, diff) = buffer.split_at_mut(len);
    let mut factor;
    let m = 100;
    let mut iter = 1;
    loop {
        x.copy_from_slice(&y);
        let mut k = 0;
        for _ in 0..iter {
            arithmetic.square_and_add(&mut y, &a);
        }
        let mut j;
        loop {
            for _ in 0..(iter - k).min(m) {
                arithmetic.square_and_add(&mut y, &a);
                if limbs_cmp_same_length(x, &y) == Ordering::Greater {
                    limbs_sub_same_length_to_out(diff, x, &y);
                } else {
                    limbs_sub_same_length_to_out(diff, &y, x);
                }
                arithmetic.mul_assign(&mut q, diff);
            }
            factor = gcd_or_n(&q, n);
            k += m;
            j = factor == 1u32;
            if k >= iter || !j {
                break;
            }
        }
        if iter > max_iters {
            break;
        }
        iter <<= 1;
        if !j {
            break;
        }
    }
    if factor == 1u32 || factor == *n {
        None
    } else {
        Some(factor)
    }
}

// Pollard's rho method with Brent's cycle detection on n, iterating y -> y^2 + a mod n from the
// given starting value y; see `limbs_factor_pollard_brent_single`. Returns 2 for even n, and for n
// less than 2^64 uses the word-sized version. Requires y < n and a < n.
//
// This is fmpz_factor_pollard_brent_single from fmpz_factor/pollard_brent_single.c, FLINT
// 3.7.0-dev, returning the factor if one is found.
crate_test_fn! {natural_factor_pollard_brent_single(
    n: &Natural,
    y: &Natural,
    a: &Natural,
    max_iters: u64,
) -> Option<Natural> {
    if n.even() {
        return Some(Natural::TWO);
    }
    if n.significant_bits() <= u64::WIDTH {
        return u64_factor_pollard_brent_single(
            u64::exact_from(n),
            u64::exact_from(a),
            u64::exact_from(y),
            max_iters,
        )
        .map(Natural::from);
    }
    limbs_factor_pollard_brent_single(n, a, y, max_iters)
}}

// Pollard's rho method with Brent's cycle detection on n, with up to `max_tries` random choices of
// the increment a, from [1, n - 3], and the starting value y, from [1, n - 1], both from `state`.
// Returns 2 for even n, and for n less than 2^64 uses the word-sized version. Returns a factor of n
// other than 1 and n if one is found, and None otherwise.
//
// This is fmpz_factor_pollard_brent from fmpz_factor/pollard_brent.c, FLINT 3.7.0-dev, returning
// the factor if one is found.
crate_test_fn! {natural_factor_pollard_brent(
    state: &mut FlintRandomState,
    n: &Natural,
    max_tries: u64,
    max_iters: u64,
) -> Option<Natural> {
    if n.even() {
        return Some(Natural::TWO);
    }
    if n.significant_bits() <= u64::WIDTH {
        return u64_factor_pollard_brent(state, u64::exact_from(n), max_tries, max_iters)
            .map(Natural::from);
    }
    let max_a = n - const { Natural::const_from(3) };
    let max_y = n - Natural::ONE;
    for _ in 0..max_tries {
        let a = natural_random_below(state, &max_a) + Natural::ONE;
        let y = natural_random_below(state, &max_y) + Natural::ONE;
        let factor = limbs_factor_pollard_brent_single(n, &a, &y, max_iters);
        if factor.is_some() {
            return factor;
        }
    }
    None
}}
