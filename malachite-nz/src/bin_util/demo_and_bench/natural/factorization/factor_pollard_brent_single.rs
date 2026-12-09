// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor_pollard_brent::{
    natural_factor_pollard_brent_single, natural_random_below,
};
use malachite_nz::test_util::bench::bucketers::triple_1_natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor_pollard_brent_single);
    register_bench!(runner, benchmark_natural_factor_pollard_brent_single);
}

// A starting value in [1, n - 1] and an increment in [1, n - 3], drawn as FLINT's
// fmpz_factor_pollard_brent draws them, from a newly initialized state.
fn start_and_increment(n: &Natural) -> (Natural, Natural) {
    let mut state = FlintRandomState::new();
    let a =
        natural_random_below(&mut state, &(n - const { Natural::const_from(3) })) + Natural::ONE;
    let y = natural_random_below(&mut state, &(n - Natural::ONE)) + Natural::ONE;
    (y, a)
}

fn demo_natural_factor_pollard_brent_single(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in natural_gen_var_2()
        .get(gm, config)
        .filter(|n| *n >= 5u32)
        .take(limit)
    {
        let (y, a) = start_and_increment(&n);
        for max_iters in [10, 1000] {
            println!(
                "natural_factor_pollard_brent_single({n}, {y}, {a}, {max_iters}) = {:?}",
                natural_factor_pollard_brent_single(&n, &y, &a, max_iters)
            );
        }
    }
}

fn benchmark_natural_factor_pollard_brent_single(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "natural_factor_pollard_brent_single(&Natural, &Natural, &Natural, 1000)",
        BenchmarkType::Single,
        natural_gen_var_2()
            .get(gm, config)
            .filter(|n| *n >= 5u32)
            .map(|n| {
                let (y, a) = start_and_increment(&n);
                (n, y, a)
            }),
        gm.name(),
        limit,
        file_name,
        &triple_1_natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |(n, y, a)| {
            no_out!(natural_factor_pollard_brent_single(&n, &y, &a, 1000));
        })],
    );
}
