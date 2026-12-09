// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor_trial::factors_string;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::factor_trial::natural_factor_trial_range;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor_trial_range);
    register_bench!(runner, benchmark_natural_factor_trial_range);
}

fn demo_natural_factor_trial_range(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in natural_gen_var_2().get(gm, config).take(limit) {
        for (start, num_primes) in [(0, 0), (0, 1), (0, 100), (1, 1000), (5, 3000), (100, 5000)] {
            let (factors, complete) = natural_factor_trial_range(&n, start, num_primes);
            println!(
                "natural_factor_trial_range({n}, {start}, {num_primes}) = ({}, {complete})",
                factors_string(&factors)
            );
        }
    }
}

fn benchmark_natural_factor_trial_range(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "natural_factor_trial_range(&Natural, 0, 10000)",
        BenchmarkType::Single,
        natural_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| {
            no_out!(natural_factor_trial_range(&n, 0, 10000));
        })],
    );
}
