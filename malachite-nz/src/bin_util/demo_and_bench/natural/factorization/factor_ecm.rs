// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::factor_ecm::natural_factor_ecm;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor_ecm);
    register_bench!(runner, benchmark_natural_factor_ecm);
}

// Each line uses a newly initialized random state. Even n are skipped, and n < 9, for which the
// curve parameters cannot be drawn.
fn demo_natural_factor_ecm(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in natural_gen_var_2()
        .get(gm, config)
        .filter(|n| n.odd() && *n >= 9u32)
        .take(limit)
    {
        for (curves, b1, b2) in [(1, 10, 100), (4, 100, 10000), (8, 1000, 10000)] {
            println!(
                "natural_factor_ecm({n}, {curves}, {b1}, {b2}) = {:?}",
                natural_factor_ecm(&mut FlintRandomState::new(), &n, curves, b1, b2)
            );
        }
    }
}

fn benchmark_natural_factor_ecm(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "natural_factor_ecm(&mut FlintRandomState, &Natural, 8, 1000, 10000)",
        BenchmarkType::Single,
        natural_gen_var_2()
            .get(gm, config)
            .filter(|n| n.odd() && *n >= 9u32),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| {
            no_out!(natural_factor_ecm(
                &mut FlintRandomState::new(),
                &n,
                8,
                1000,
                10000
            ));
        })],
    );
}
