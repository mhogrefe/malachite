// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::{
    Gram, IsLllReduced, IsLllReducedGram, LllReduce,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::pair_integer_matrix_max_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_is_lll_reduced_gram);
    register_demo!(runner, demo_integer_matrix_is_lll_reduced_gram_of_reduced);
    register_bench!(
        runner,
        benchmark_integer_matrix_is_lll_reduced_gram_evaluation_strategy
    );
}

fn demo_integer_matrix_is_lll_reduced_gram(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let g = a.gram();
        let p = lll_params_for_index(i);
        println!(
            "{g}.is_lll_reduced_gram(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            g.is_lll_reduced_gram(p)
        );
    }
}

fn demo_integer_matrix_is_lll_reduced_gram_of_reduced(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let g = a.lll_reduce(lll_params_for_index(i)).gram();
        let p = lll_params_for_index(i >> 1);
        println!(
            "{g}.is_lll_reduced_gram(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            g.is_lll_reduced_gram(p)
        );
    }
}

fn benchmark_integer_matrix_is_lll_reduced_gram_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.is_lll_reduced_gram(LllParams)",
        BenchmarkType::EvaluationStrategy,
        integer_matrix_gen().get(gm, config).map(|a| {
            let g = (&a).gram();
            (a, g)
        }),
        gm.name(),
        limit,
        file_name,
        &pair_integer_matrix_max_bit_bucketer("a", "g"),
        &mut [
            (
                "IntegerMatrix.is_lll_reduced_gram(LllParams)",
                &mut |(_, g)| {
                    no_out!(g.is_lll_reduced_gram(lll_params_for_index(0)));
                },
            ),
            (
                "IntegerMatrix.is_lll_reduced(LllParams) on the basis",
                &mut |(a, _)| {
                    no_out!(a.is_lll_reduced(lll_params_for_index(0)));
                },
            ),
        ],
    );
}
