// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::{ModLeftNullspace, ModLeftNullspaceCompact};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::pair_1_natural_matrix_bit_bucketer;
use malachite_nz::test_util::generators::natural_matrix_natural_pair_gen_var_5;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_matrix_mod_left_nullspace_compact);
    register_bench!(
        runner,
        benchmark_natural_matrix_mod_left_nullspace_compact_evaluation_strategy
    );
}

fn demo_natural_matrix_mod_left_nullspace_compact(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, m) in natural_matrix_natural_pair_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let (perm, x) = (&a).mod_left_nullspace_compact(&m);
        println!("{a}.mod_left_nullspace_compact({m}) = ({perm:?}, {x})");
    }
}

fn benchmark_natural_matrix_mod_left_nullspace_compact_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "(&NaturalMatrix).mod_left_nullspace_compact(&Natural)",
        BenchmarkType::EvaluationStrategy,
        natural_matrix_natural_pair_gen_var_5().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_natural_matrix_bit_bucketer("a"),
        &mut [
            (
                "(&NaturalMatrix).mod_left_nullspace_compact(&Natural)",
                &mut |(a, m)| {
                    no_out!((&a).mod_left_nullspace_compact(&m));
                },
            ),
            (
                "(&NaturalMatrix).mod_left_nullspace(&Natural)",
                &mut |(a, m)| {
                    no_out!((&a).mod_left_nullspace(&m));
                },
            ),
        ],
    );
}
