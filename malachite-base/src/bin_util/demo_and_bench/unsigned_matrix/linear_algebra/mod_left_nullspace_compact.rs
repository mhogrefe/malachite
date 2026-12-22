// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::{ModLeftNullspace, ModLeftNullspaceCompact};
use malachite_base::test_util::bench::bucketers::pair_1_unsigned_matrix_size_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_matrix_unsigned_pair_gen_var_10;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_unsigned_matrix_mod_left_nullspace_compact);
    register_bench!(
        runner,
        benchmark_unsigned_matrix_mod_left_nullspace_compact_evaluation_strategy
    );
}

fn demo_unsigned_matrix_mod_left_nullspace_compact(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, m) in unsigned_matrix_unsigned_pair_gen_var_10()
        .get(gm, config)
        .take(limit)
    {
        let (perm, x) = (&a).mod_left_nullspace_compact(m);
        println!("{a}.mod_left_nullspace_compact({m}) = ({perm:?}, {x})");
    }
}

fn benchmark_unsigned_matrix_mod_left_nullspace_compact_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "(&UnsignedMatrix).mod_left_nullspace_compact(u64)",
        BenchmarkType::EvaluationStrategy,
        unsigned_matrix_unsigned_pair_gen_var_10().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_unsigned_matrix_size_bucketer("a"),
        &mut [
            (
                "(&UnsignedMatrix).mod_left_nullspace_compact(u64)",
                &mut |(a, m)| {
                    no_out!((&a).mod_left_nullspace_compact(m));
                },
            ),
            (
                "(&UnsignedMatrix).mod_left_nullspace(u64)",
                &mut |(a, m)| {
                    no_out!((&a).mod_left_nullspace(m));
                },
            ),
        ],
    );
}
