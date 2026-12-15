// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::pair_1_integer_matrix_height_bucketer;
use malachite_nz::test_util::generators::integer_matrix_pair_gen_var_7;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_solve_p_adic);
    register_bench!(runner, benchmark_integer_matrix_solve_p_adic);
}

fn demo_integer_matrix_solve_p_adic(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, b) in integer_matrix_pair_gen_var_7().get(gm, config).take(limit) {
        println!(
            "{a}.solve_p_adic(&{b}) = {}",
            a.solve_p_adic(&b)
                .map_or_else(|| "None".to_string(), |(x, m)| format!("Some(({x}, {m}))"))
        );
    }
}

fn benchmark_integer_matrix_solve_p_adic(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.solve_p_adic(&IntegerMatrix)",
        BenchmarkType::Single,
        integer_matrix_pair_gen_var_7().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_integer_matrix_height_bucketer("a"),
        &mut [("Malachite", &mut |(a, b)| no_out!(a.solve_p_adic(&b)))],
    );
}
