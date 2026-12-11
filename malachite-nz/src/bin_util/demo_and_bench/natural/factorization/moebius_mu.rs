// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor::factor_inputs;
use malachite_base::num::factorization::traits::{Factor, MoebiusMu};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_moebius_mu);
    register_demo!(runner, demo_natural_factors_moebius_mu);
    register_bench!(runner, benchmark_natural_moebius_mu);
}

fn demo_natural_moebius_mu(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("moebius_mu({n}) = {}", n.moebius_mu());
    }
}

fn demo_natural_factors_moebius_mu(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("moebius_mu({n}) = {}", n.factor().moebius_mu());
    }
}

fn benchmark_natural_moebius_mu(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "Natural.moebius_mu()",
        BenchmarkType::Single,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.moebius_mu()))],
    );
}
