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
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2::{L2Strategy, lll_l2_d};
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen_var_7;
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_lll_l2_d_knapsack);
    register_bench!(
        runner,
        benchmark_integer_matrix_lll_l2_d_knapsack_algorithms
    );
}

fn demo_integer_matrix_lll_l2_d_knapsack(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, mut a) in integer_matrix_gen_var_7()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        let p = lll_params_for_index(i);
        let a_old = a.clone();
        let ok = lll_l2_d(&mut a, None, p, L2Strategy::Knapsack);
        println!(
            "a := {a_old}; lll_l2_d(&mut a, None, LllParams::new({}, {}), L2Strategy::Knapsack) = \
             {ok}; a = {a}",
            p.delta(),
            p.eta()
        );
    }
}

fn benchmark_integer_matrix_lll_l2_d_knapsack_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "lll_l2_d(&mut IntegerMatrix, None, LllParams, L2Strategy)",
        BenchmarkType::Algorithms,
        integer_matrix_gen_var_7().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            ("default", &mut |mut a| {
                no_out!(lll_l2_d(
                    &mut a,
                    None,
                    lll_params_for_index(0),
                    L2Strategy::Plain
                ));
            }),
            ("knapsack", &mut |mut a| {
                no_out!(lll_l2_d(
                    &mut a,
                    None,
                    lll_params_for_index(0),
                    L2Strategy::Knapsack
                ));
            }),
        ],
    );
}
