// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::{LllReduce, LllReduceAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::{integer_matrix_gen, integer_matrix_pair_gen_var_4};
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_lll_reduce);
    register_demo!(runner, demo_integer_matrix_lll_reduce_val);
    register_demo!(runner, demo_integer_matrix_lll_reduce_assign);
    register_demo!(runner, demo_integer_matrix_lll_reduce_low_rank);
    register_bench!(
        runner,
        benchmark_integer_matrix_lll_reduce_evaluation_strategy
    );
}

fn demo_integer_matrix_lll_reduce(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        println!(
            "(&{a}).lll_reduce(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            (&a).lll_reduce(p)
        );
    }
}

fn demo_integer_matrix_lll_reduce_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        let a_old = a.clone();
        println!(
            "{a_old}.lll_reduce(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            a.lll_reduce(p)
        );
    }
}

fn demo_integer_matrix_lll_reduce_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, mut a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        let a_old = a.clone();
        a.lll_reduce_assign(p);
        println!(
            "a := {a_old}; a.lll_reduce_assign(LllParams::new({}, {})); a = {a}",
            p.delta(),
            p.eta()
        );
    }
}

// Products of matrices whose inner dimension is often smaller than the outer ones, so that many
// have linearly dependent rows.
fn demo_integer_matrix_lll_reduce_low_rank(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, (a, b)) in integer_matrix_pair_gen_var_4()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        let a = a * b;
        let p = lll_params_for_index(i);
        println!(
            "(&{a}).lll_reduce(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            (&a).lll_reduce(p)
        );
    }
}

fn benchmark_integer_matrix_lll_reduce_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.lll_reduce(LllParams)",
        BenchmarkType::EvaluationStrategy,
        integer_matrix_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            ("IntegerMatrix.lll_reduce(LllParams)", &mut |a| {
                no_out!(a.lll_reduce(lll_params_for_index(0)));
            }),
            ("(&IntegerMatrix).lll_reduce(LllParams)", &mut |a| {
                no_out!((&a).lll_reduce(lll_params_for_index(0)));
            }),
        ],
    );
}
