// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::traits::{Factor, RamanujanTau};
use malachite_base::test_util::bench::bucketers::unsigned_bit_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_ramanujan_tau);
    register_demo!(runner, demo_natural_factors_ramanujan_tau);
    register_bench!(runner, benchmark_natural_ramanujan_tau);
}

// The time taken grows with the largest prime factor of n, so n is kept small.
fn demo_natural_ramanujan_tau(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in unsigned_gen_var_5::<u64>().get(gm, config).take(limit) {
        println!("ramanujan_tau({n}) = {}", Natural::from(n).ramanujan_tau());
    }
}

fn demo_natural_factors_ramanujan_tau(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in unsigned_gen_var_5::<u64>().get(gm, config).take(limit) {
        if n != 0 {
            println!(
                "ramanujan_tau({n}) = {}",
                Natural::from(n).factor().ramanujan_tau()
            );
        }
    }
}

fn benchmark_natural_ramanujan_tau(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "Natural.ramanujan_tau()",
        BenchmarkType::Single,
        unsigned_gen_var_5::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_bit_bucketer(),
        &mut [("Malachite", &mut |n| {
            no_out!(Natural::from(n).ramanujan_tau());
        })],
    );
}
