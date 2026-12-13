// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Reverse benchmarks: given a time budget, find the largest input size whose run fits in it, rather
// than the time that given sizes take.

use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::factorization::traits::NextProbablePrime;
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::num::modular::traits::ModPowerOf2Assign;
use malachite_base::num::random::random_primitive_ints;
use malachite_base::random::{EXAMPLE_SEED, Seed};
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::natural::Natural;
use malachite_nz::platform::Limb;
use std::cmp::max;
use std::time::Duration;

pub mod natural_factor;
pub mod natural_is_prime;
pub mod natural_is_probable_prime;

pub fn run_reverse_bench(key: &str, seconds: f64) {
    match key {
        "natural_factor" => natural_factor::reverse_benchmark_natural_factor(seconds),
        "natural_is_prime" => natural_is_prime::reverse_benchmark_natural_is_prime(seconds),
        "natural_is_probable_prime" => {
            natural_is_probable_prime::reverse_benchmark_natural_is_probable_prime(seconds);
        }
        _ => panic!("Invalid reverse benchmark key: {key}"),
    }
}

// A random prime with exactly `bits` bits, at least 2, the same one each time for a given `bits`,
// so that the reverse benchmarks of different functions time the same primes: a random odd number
// with `bits` bits, advanced to the next probable prime, retrying in the rare case that the prime
// has more bits.
//
// `next_probable_prime` sieves a window of candidates by all primes up to a bound that grows with
// the size, so most composites are eliminated without a strong probable prime test. Still, about
// 0.02 * `bits` candidates survive the sieve and need one, so finding the prime takes far longer
// than testing it: about an hour at 65,000 bits, and seconds at 6,500.
pub(crate) fn random_prime(bits: u64) -> Natural {
    random_prime_from_seed(EXAMPLE_SEED.fork(&bits.to_string()), bits)
}

// A random prime with exactly `bits` bits, at least 2, drawn as `random_prime` draws one, from a
// given seed.
pub(crate) fn random_prime_from_seed(seed: Seed, bits: u64) -> Natural {
    assert!(bits >= 2);
    let mut limbs = random_primitive_ints::<Limb>(seed);
    let limb_count = usize::exact_from(bits.div_ceil(Limb::WIDTH));
    loop {
        let mut x = Natural::from_owned_limbs_asc((&mut limbs).take(limb_count).collect());
        x.mod_power_of_2_assign(bits);
        x.set_bit(bits - 1);
        x.set_bit(0);
        let p = x.next_probable_prime();
        if p.significant_bits() == bits {
            return p;
        }
    }
}

// The default bounds of the exponent k of the cost model t ~ n^k that predicts the next size to
// try, suited to primality proving. A smaller fitted exponent is taken to be noise: underestimating
// k makes the next size too large, and a run cannot be stopped once it starts.
const MIN_EXPONENT: f64 = 3.0;
const MAX_EXPONENT: f64 = 6.0;

// No step multiplies the size by more than this.
const MAX_GROWTH: f64 = 2.0;

// The search stops when the largest size known to fit and the smallest known not to are within this
// fraction of each other.
const RELATIVE_TOLERANCE: u64 = 100;

// Finds the largest size n, starting from `start`, for which `run(n)` takes at most `budget`, and
// returns it with its time, or `None` if even `start` takes longer. Each size is run once, and
// every run is printed.
//
// The search first grows n, predicting from the last two runs the size at which the time would
// reach the budget, under a power law t ~ n^k, so that the run that first exceeds the budget is not
// far over it. It then bisects between the largest size that fit and the smallest that did not,
// down to a relative difference of 1 / `RELATIVE_TOLERANCE`.
//
// Since each size is run once, on one input, and the time varies from input to input, the result is
// approximate, and the times need not increase with n.
pub(crate) fn largest_size_within(
    budget: Duration,
    start: u64,
    unit: &str,
    run: impl FnMut(u64) -> Duration,
) -> Option<(u64, Duration)> {
    largest_size_within_exponents(budget, start, unit, MIN_EXPONENT, MAX_EXPONENT, run)
}

// Like `largest_size_within`, with given bounds on the exponent of the cost model, for costs that
// grow faster or slower than primality proving's.
pub(crate) fn largest_size_within_exponents(
    budget: Duration,
    start: u64,
    unit: &str,
    min_exponent: f64,
    max_exponent: f64,
    mut run: impl FnMut(u64) -> Duration,
) -> Option<(u64, Duration)> {
    let budget_seconds = budget.as_secs_f64();
    let mut timed_run = |n: u64| {
        let t = run(n);
        println!(
            "{n} {unit}: {:.6} s{}",
            t.as_secs_f64(),
            if t <= budget { "" } else { " (over the limit)" }
        );
        t
    };
    let mut n = start;
    let mut t = timed_run(n);
    if t > budget {
        return None;
    }
    let mut lo = (n, t);
    let mut previous: Option<(u64, Duration)> = None;
    let mut hi = loop {
        let exponent = previous.map_or(min_exponent, |(previous_n, previous_t)| {
            let k = (t.as_secs_f64() / previous_t.as_secs_f64()).ln()
                / (f64::rounding_from(n, Nearest).0 / f64::rounding_from(previous_n, Nearest).0)
                    .ln();
            if k.is_finite() {
                k.clamp(min_exponent, max_exponent)
            } else {
                min_exponent
            }
        });
        let growth = (budget_seconds / t.as_secs_f64().max(1.0e-9))
            .powf(1.0 / exponent)
            .min(MAX_GROWTH);
        let next = max(
            n + 1,
            u64::rounding_from(f64::rounding_from(n, Nearest).0 * growth, Floor).0,
        );
        previous = Some((n, t));
        n = next;
        t = timed_run(n);
        if t > budget {
            break n;
        }
        lo = (n, t);
    };
    while hi - lo.0 > max(1, lo.0 / RELATIVE_TOLERANCE) {
        let mid = lo.0 + ((hi - lo.0) >> 1);
        let t = timed_run(mid);
        if t <= budget {
            lo = (mid, t);
        } else {
            hi = mid;
        }
    }
    Some(lo)
}
