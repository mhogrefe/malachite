// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::AbsSquared;
use malachite_base::num::factorization::traits::Factor;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::test_util::bench::bucketers::gaussian_integer_bit_bucketer;
use malachite_nz::test_util::generators::gaussian_integer_gen_var_3;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_gaussian_integer_factor);
    register_bench!(runner, benchmark_gaussian_integer_factor);
}

// Nonzero Gaussian integers whose norms have at most 200 bits, the inputs of `Natural`'s factor
// demo, with parts of 50 bits on average unless the config says otherwise.
fn factor_inputs(gm: GenMode, config: &GenConfig) -> impl Iterator<Item = GaussianInteger> {
    let mut config = config.clone();
    if config.get_or("mean_bits_n", 0) == 0 {
        config.insert("mean_bits_n", 50);
    }
    gaussian_integer_gen_var_3()
        .get(gm, &config)
        .filter(|n| n.abs_squared().significant_bits() <= 200)
}

fn demo_gaussian_integer_factor(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("({n}).factor() = {}", n.factor());
    }
}

fn benchmark_gaussian_integer_factor(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianInteger.factor()",
        BenchmarkType::Single,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &gaussian_integer_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.factor()))],
    );
}
