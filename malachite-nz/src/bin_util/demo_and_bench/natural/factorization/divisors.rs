// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor::factor_inputs;
use itertools::Itertools;
use malachite_base::num::factorization::traits::{Divisors, Factor, UnorderedDivisors};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_divisors);
    register_demo!(runner, demo_natural_unordered_divisors);
    register_demo!(runner, demo_natural_factors_divisors);
    register_demo!(runner, demo_natural_factors_unordered_divisors);
    register_bench!(runner, benchmark_natural_divisors_algorithms);
}

fn list<I: Iterator<Item = Natural>>(mut xs: I) -> String {
    format!("[{}]", xs.join(", "))
}

fn demo_natural_divisors(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("divisors({n}) = {}", list(n.divisors().into_iter()));
    }
}

fn demo_natural_unordered_divisors(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("unordered_divisors({n}) = {}", list(n.unordered_divisors()));
    }
}

fn demo_natural_factors_divisors(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!(
            "divisors({n}) = {}",
            list(n.factor().divisors().into_iter())
        );
    }
}

fn demo_natural_factors_unordered_divisors(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!(
            "unordered_divisors({n}) = {}",
            list(n.factor().unordered_divisors())
        );
    }
}

fn benchmark_natural_divisors_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Natural.divisors()",
        BenchmarkType::Algorithms,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [
            ("divisors", &mut |n| no_out!(n.divisors())),
            ("unordered_divisors", &mut |n| {
                no_out!(n.unordered_divisors().count());
            }),
        ],
    );
}
