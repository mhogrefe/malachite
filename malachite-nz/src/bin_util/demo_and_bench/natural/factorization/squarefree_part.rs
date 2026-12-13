// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor::factor_inputs;
use malachite_base::num::factorization::traits::{Factor, SquarefreePart};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_squarefree_part);
    register_demo!(runner, demo_natural_factors_squarefree_part);
    register_bench!(runner, benchmark_natural_squarefree_part);
}

fn demo_natural_squarefree_part(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("squarefree_part({n}) = {}", n.squarefree_part());
    }
}

fn demo_natural_factors_squarefree_part(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        println!("squarefree_part({n}) = {}", n.factor().squarefree_part());
    }
}

fn benchmark_natural_squarefree_part(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Natural.squarefree_part()",
        BenchmarkType::Single,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| no_out!(n.squarefree_part()))],
    );
}
