// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor::factor_inputs;
use malachite_base::num::factorization::traits::{DivisorSigma, Factor};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_divisor_sigma);
    register_demo!(runner, demo_natural_factors_divisor_sigma);
    register_bench!(runner, benchmark_natural_divisor_sigma);
}

// The exponents k tried for each n.
const KS: [u64; 4] = [0, 1, 2, 5];

fn demo_natural_divisor_sigma(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        for k in KS {
            println!("divisor_sigma({n}, {k}) = {}", n.divisor_sigma(k));
        }
    }
}

fn demo_natural_factors_divisor_sigma(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        let factors = n.factor();
        for k in KS {
            println!("divisor_sigma({n}, {k}) = {}", factors.divisor_sigma(k));
        }
    }
}

fn benchmark_natural_divisor_sigma(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "Natural.divisor_sigma(1)",
        BenchmarkType::Single,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.divisor_sigma(1)))],
    );
}
