// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::reverse_bench::{largest_size_within, random_prime};
use malachite_base::num::factorization::traits::IsPrime;
use std::collections::HashMap;
use std::time::{Duration, Instant};

// The smallest size tried.
const START_BITS: u64 = 8;

// Finds the largest n such that `Natural::is_prime` proves a random n-bit prime prime within
// `seconds` seconds, and prints that prime. Only the proof is timed, not the search for the prime.
pub(crate) fn reverse_benchmark_natural_is_prime(seconds: f64) {
    let budget = Duration::from_secs_f64(seconds);
    println!(
        "The largest n such that Natural::is_prime proves a random n-bit prime prime in at most \
        {seconds} s"
    );
    let mut primes = HashMap::new();
    match largest_size_within(budget, START_BITS, "bits", |bits| {
        let p = random_prime(bits);
        let start = Instant::now();
        let is_prime = p.is_prime();
        let t = start.elapsed();
        assert!(is_prime, "{p} is not prime");
        primes.insert(bits, p);
        t
    }) {
        Some((bits, t)) => {
            println!("n = {bits} bits ({:.6} s)", t.as_secs_f64());
            println!("p = {}", primes[&bits]);
        }
        None => println!("Even an {START_BITS}-bit prime takes longer"),
    }
}
