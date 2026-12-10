// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::num::factorization::factor_ecm::u64_factor_ecm;
use malachite_base::test_util::bench::bucketers::unsigned_bit_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_1;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_u64_factor_ecm);
    register_bench!(runner, benchmark_u64_factor_ecm);
}

// Each line uses a newly initialized random state.
fn demo_u64_factor_ecm(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in unsigned_gen_var_1::<u64>().get(gm, config).take(limit) {
        for (curves, b1, b2) in [(1, 10, 100), (4, 100, 10000), (8, 1000, 10000)] {
            println!(
                "u64_factor_ecm({n}, {curves}, {b1}, {b2}) = {:?}",
                u64_factor_ecm(&mut FlintRandomState::new(), n, curves, b1, b2)
            );
        }
    }
}

fn benchmark_u64_factor_ecm(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "u64_factor_ecm(&mut FlintRandomState, u64, 8, 1000, 10000)",
        BenchmarkType::Single,
        unsigned_gen_var_1::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_bit_bucketer(),
        &mut [("Malachite", &mut |n| {
            no_out!(u64_factor_ecm(
                &mut FlintRandomState::new(),
                n,
                8,
                1000,
                10000
            ));
        })],
    );
}
