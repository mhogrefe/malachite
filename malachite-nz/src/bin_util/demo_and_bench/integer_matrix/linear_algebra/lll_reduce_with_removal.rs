// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::{
    LllReduceWithRemoval, LllReduceWithRemovalAssign,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_removal_bound_for_index,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_lll_reduce_with_removal);
    register_demo!(runner, demo_integer_matrix_lll_reduce_with_removal_val);
    register_demo!(runner, demo_integer_matrix_lll_reduce_with_removal_assign);
    register_bench!(
        runner,
        benchmark_integer_matrix_lll_reduce_with_removal_evaluation_strategy
    );
}

fn demo_integer_matrix_lll_reduce_with_removal(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        println!(
            "(&{a}).lll_reduce_with_removal(LllParams::new({}, {}), &{bound}) = {:?}",
            p.delta(),
            p.eta(),
            (&a).lll_reduce_with_removal(p, &bound)
        );
    }
}

fn demo_integer_matrix_lll_reduce_with_removal_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let a_old = a.clone();
        println!(
            "{a_old}.lll_reduce_with_removal(LllParams::new({}, {}), &{bound}) = {:?}",
            p.delta(),
            p.eta(),
            a.lll_reduce_with_removal(p, &bound)
        );
    }
}

fn demo_integer_matrix_lll_reduce_with_removal_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (i, mut a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let a_old = a.clone();
        let newd = a.lll_reduce_with_removal_assign(p, &bound);
        println!(
            "a := {a_old}; a.lll_reduce_with_removal_assign(LllParams::new({}, {}), &{bound}) = \
            {newd}; a = {a}",
            p.delta(),
            p.eta()
        );
    }
}

fn benchmark_integer_matrix_lll_reduce_with_removal_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.lll_reduce_with_removal(LllParams, &Natural)",
        BenchmarkType::EvaluationStrategy,
        integer_matrix_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            (
                "IntegerMatrix.lll_reduce_with_removal(LllParams, &Natural)",
                &mut |a| {
                    let bound = lll_removal_bound_for_index(4, &a);
                    no_out!(a.lll_reduce_with_removal(lll_params_for_index(0), &bound));
                },
            ),
            (
                "(&IntegerMatrix).lll_reduce_with_removal(LllParams, &Natural)",
                &mut |a| {
                    let bound = lll_removal_bound_for_index(4, &a);
                    no_out!((&a).lll_reduce_with_removal(lll_params_for_index(0), &bound));
                },
            ),
        ],
    );
}
