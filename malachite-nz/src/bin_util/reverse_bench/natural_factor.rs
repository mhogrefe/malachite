// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::reverse_bench::{
    largest_size_within_exponents, random_prime, random_prime_from_seed,
};
use malachite_base::num::arithmetic::traits::Pow;
use malachite_base::num::factorization::traits::Factor;
use malachite_base::random::EXAMPLE_SEED;
use malachite_nz::natural::Natural;
use std::collections::HashMap;
use std::time::{Duration, Instant};

// The smallest size tried, in bits of each prime factor.
const START_BITS: u64 = 8;

// The bounds of the exponent k of the cost model t ~ n^k. Factoring takes time subexponential in
// the size, so its local exponent grows with n: about 0.12 n for n-bit factors around 100 bits,
// where the quadratic sieve does the work. The default bounds, made for primality proving, would
// let one step overshoot the budget many times over.
const MIN_EXPONENT: f64 = 6.0;
const MAX_EXPONENT: f64 = 30.0;

// The product of two distinct random primes of exactly `bits` bits, the same one each time for a
// given `bits`: `random_prime(bits)` and a second prime drawn from another seed.
fn semiprime(bits: u64) -> Natural {
    let p = random_prime(bits);
    let mut seed = EXAMPLE_SEED.fork(&format!("second {bits}"));
    loop {
        let q = random_prime_from_seed(seed, bits);
        if q != p {
            return p * q;
        }
        seed = seed.fork("again");
    }
}

// Finds the largest n such that `Natural::factor` factors the product of two random n-bit primes
// within `seconds` seconds, and prints that product and its factors. Only the factorization is
// timed, not the search for the primes.
pub(crate) fn reverse_benchmark_natural_factor(seconds: f64) {
    let budget = Duration::from_secs_f64(seconds);
    println!(
        "The largest n such that Natural::factor factors the product of two random n-bit primes in \
        at most {seconds} s"
    );
    let mut products = HashMap::new();
    match largest_size_within_exponents(
        budget,
        START_BITS,
        "bits per factor",
        MIN_EXPONENT,
        MAX_EXPONENT,
        |bits| {
            let n = semiprime(bits);
            let start = Instant::now();
            let factors = n.factor();
            let t = start.elapsed();
            assert_eq!(factors.len(), 2, "{n} = {factors}");
            assert_eq!(
                factors.iter().map(|(p, e)| p.pow(*e)).product::<Natural>(),
                n
            );
            products.insert(bits, (n, factors));
            t
        },
    ) {
        Some((bits, t)) => {
            println!("n = {bits} bits per factor ({:.6} s)", t.as_secs_f64());
            let (n, factors) = &products[&bits];
            println!("product = {n}");
            println!("factors = {factors}");
        }
        None => println!("Even {START_BITS}-bit factors take longer"),
    }
}
