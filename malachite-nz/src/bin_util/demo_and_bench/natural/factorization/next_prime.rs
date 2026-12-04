// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::traits::{NextPrime, NextPrimeAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_next_prime_assign);
    register_demo!(runner, demo_natural_next_prime);
    register_demo!(runner, demo_natural_next_prime_ref);

    register_bench!(runner, benchmark_natural_next_prime_assign);
    register_bench!(runner, benchmark_natural_next_prime_evaluation_strategy);
}

fn demo_natural_next_prime_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut n in natural_gen().get(gm, config).take(limit) {
        let n_old = n.clone();
        n.next_prime_assign();
        println!("x := {n_old}; x.next_prime_assign(); x = {n}");
    }
}

fn demo_natural_next_prime(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in natural_gen().get(gm, config).take(limit) {
        let n_old = n.clone();
        println!("{}.next_prime() = {}", n_old, n.next_prime());
    }
}

fn demo_natural_next_prime_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in natural_gen().get(gm, config).take(limit) {
        println!("(&{}).next_prime() = {}", n, (&n).next_prime());
    }
}

fn benchmark_natural_next_prime_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Natural.next_prime_assign()",
        BenchmarkType::Single,
        natural_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |mut n| n.next_prime_assign())],
    );
}

fn benchmark_natural_next_prime_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Natural.next_prime()",
        BenchmarkType::EvaluationStrategy,
        natural_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [
            ("Natural.next_prime()", &mut |n| no_out!(n.next_prime())),
            ("(&Natural).next_prime()", &mut |n| {
                no_out!((&n).next_prime());
            }),
        ],
    );
}
