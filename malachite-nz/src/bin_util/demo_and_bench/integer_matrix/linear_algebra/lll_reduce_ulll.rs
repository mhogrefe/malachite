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
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_ulll::lll_ulll;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::{integer_matrix_gen_var_6, integer_matrix_gen_var_7};
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_ulll_new_size_for_index,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_lll_ulll);
    register_demo!(runner, demo_integer_matrix_lll_ulll_knapsack);
    register_bench!(runner, benchmark_integer_matrix_lll_ulll_algorithms);
}

fn demo_integer_matrix_lll_ulll(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, mut a) in integer_matrix_gen_var_6()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        let p = lll_params_for_index(i);
        let new_size = lll_ulll_new_size_for_index(i);
        let a_old = a.clone();
        let ok = lll_ulll(&mut a, None, new_size, p);
        println!(
            "a := {a_old}; lll_ulll(&mut a, None, {new_size}, LllParams::new({}, {})) = {ok}; a = \
             {a}",
            p.delta(),
            p.eta()
        );
    }
}

fn demo_integer_matrix_lll_ulll_knapsack(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, mut a) in integer_matrix_gen_var_7()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        let p = lll_params_for_index(i);
        let new_size = lll_ulll_new_size_for_index(i);
        let a_old = a.clone();
        let ok = lll_ulll(&mut a, None, new_size, p);
        println!(
            "a := {a_old}; lll_ulll(&mut a, None, {new_size}, LllParams::new({}, {})) = {ok}; a = \
             {a}",
            p.delta(),
            p.eta()
        );
    }
}

fn benchmark_integer_matrix_lll_ulll_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "lll_ulll(&mut IntegerMatrix, None, u64, LllParams)",
        BenchmarkType::Algorithms,
        integer_matrix_gen_var_7().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            ("truncation to 250 bits", &mut |mut a| {
                no_out!(lll_ulll(&mut a, None, 250, lll_params_for_index(0)));
            }),
            ("no truncation", &mut |mut a| {
                no_out!(lll_ulll(&mut a, None, u64::MAX, lll_params_for_index(0)));
            }),
        ],
    );
}
