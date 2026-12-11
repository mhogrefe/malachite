// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor::factor_inputs;
use malachite_base::num::factorization::traits::{EulerPhi, Factor};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_euler_phi);
    register_demo!(runner, demo_natural_factors_euler_phi);
    register_bench!(runner, benchmark_natural_euler_phi);
}

fn demo_natural_euler_phi(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("euler_phi({n}) = {}", n.euler_phi());
    }
}

fn demo_natural_factors_euler_phi(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("euler_phi({n}) = {}", n.factor().euler_phi());
    }
}

fn benchmark_natural_euler_phi(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "Natural.euler_phi()",
        BenchmarkType::Single,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.euler_phi()))],
    );
}
