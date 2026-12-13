// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::traits::{IsPrime, IsProbablePrime};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::gaussian_integer_bit_bucketer;
use malachite_nz::test_util::generators::gaussian_integer_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gaussian_integer_is_prime);
    register_demo!(runner, demo_gaussian_integer_is_prime_primes);
    register_bench!(runner, benchmark_gaussian_integer_is_prime);
}

fn demo_gaussian_integer_is_prime(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in gaussian_integer_gen().get(gm, config).take(limit) {
        if n.is_prime() {
            println!("{n} is prime");
        } else {
            println!("{n} is not prime");
        }
    }
}

// Gaussian primes are rare among random Gaussian integers, so these inputs are the ones whose
// primality candidate (the norm, or the absolute value on an axis) is a probable prime.
fn demo_gaussian_integer_is_prime_primes(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in gaussian_integer_gen()
        .get(gm, config)
        .filter(IsProbablePrime::is_probable_prime)
        .take(limit)
    {
        if n.is_prime() {
            println!("{n} is prime");
        } else {
            println!("{n} is not prime");
        }
    }
}

fn benchmark_gaussian_integer_is_prime(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianInteger.is_prime()",
        BenchmarkType::Single,
        gaussian_integer_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &gaussian_integer_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.is_prime()))],
    );
}
