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
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen_var_6;
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_ulll_new_size_for_index,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_integer_matrix_lll_reduce_storjohann_ulll_assign
    );
    register_bench!(
        runner,
        benchmark_integer_matrix_lll_reduce_storjohann_ulll_assign_algorithms
    );
}

fn demo_integer_matrix_lll_reduce_storjohann_ulll_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (i, mut a) in integer_matrix_gen_var_6()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        let p = lll_params_for_index(i);
        let new_size = lll_ulll_new_size_for_index(i);
        let a_old = a.clone();
        a.lll_reduce_storjohann_ulll_assign(p, new_size);
        println!(
            "a := {a_old}; a.lll_reduce_storjohann_ulll_assign(LllParams::new({}, {}), \
             {new_size}); a = {a}",
            p.delta(),
            p.eta()
        );
    }
}

fn benchmark_integer_matrix_lll_reduce_storjohann_ulll_assign_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.lll_reduce_storjohann_ulll_assign(LllParams, u64)",
        BenchmarkType::Algorithms,
        integer_matrix_gen_var_6().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            ("Storjohann", &mut |mut a| {
                a.lll_reduce_storjohann_assign(lll_params_for_index(0));
            }),
            ("Storjohann with truncation to 64 bits", &mut |mut a| {
                a.lll_reduce_storjohann_ulll_assign(lll_params_for_index(0), 64);
            }),
            ("Storjohann with truncation to 250 bits", &mut |mut a| {
                a.lll_reduce_storjohann_ulll_assign(lll_params_for_index(0), 250);
            }),
        ],
    );
}
