// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::factor_pollard_brent::natural_factor_pollard_brent;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor_pollard_brent);
    register_bench!(runner, benchmark_natural_factor_pollard_brent);
}

// Each line uses a newly initialized random state.
fn demo_natural_factor_pollard_brent(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in natural_gen_var_2()
        .get(gm, config)
        .filter(|n| *n >= 5u32)
        .take(limit)
    {
        for (max_tries, max_iters) in [(1, 10), (3, 1000)] {
            let mut state = FlintRandomState::new();
            println!(
                "natural_factor_pollard_brent({n}, {max_tries}, {max_iters}) = {:?}",
                natural_factor_pollard_brent(&mut state, &n, max_tries, max_iters)
            );
        }
    }
}

fn benchmark_natural_factor_pollard_brent(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "natural_factor_pollard_brent(&mut FlintRandomState, &Natural, 3, 1000)",
        BenchmarkType::Single,
        natural_gen_var_2().get(gm, config).filter(|n| *n >= 5u32),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| {
            let mut state = FlintRandomState::new();
            no_out!(natural_factor_pollard_brent(&mut state, &n, 3, 1000));
        })],
    );
}
