// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::{
    Gram, LllReduce, LllReduceGram, LllReduceGramAssign,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::{
    integer_matrix_bit_bucketer, pair_integer_matrix_max_bit_bucketer,
};
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_lll_reduce_gram);
    register_demo!(runner, demo_integer_matrix_lll_reduce_gram_val);
    register_demo!(runner, demo_integer_matrix_lll_reduce_gram_assign);
    register_bench!(
        runner,
        benchmark_integer_matrix_lll_reduce_gram_evaluation_strategy
    );
    register_bench!(runner, benchmark_integer_matrix_lll_reduce_gram_algorithms);
}

fn demo_integer_matrix_lll_reduce_gram(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let g = a.gram();
        let p = lll_params_for_index(i);
        println!(
            "({g}).lll_reduce_gram(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            (&g).lll_reduce_gram(p)
        );
    }
}

fn demo_integer_matrix_lll_reduce_gram_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let g = a.gram();
        let p = lll_params_for_index(i);
        let g_old = g.clone();
        println!(
            "{g_old}.lll_reduce_gram(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            g.lll_reduce_gram(p)
        );
    }
}

fn demo_integer_matrix_lll_reduce_gram_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let g = a.gram();
        let p = lll_params_for_index(i);
        let mut g = g;
        let g_old = g.clone();
        g.lll_reduce_gram_assign(p);
        println!(
            "g := {g_old}; g.lll_reduce_gram_assign(LllParams::new({}, {})); g = {g}",
            p.delta(),
            p.eta()
        );
    }
}

fn benchmark_integer_matrix_lll_reduce_gram_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.lll_reduce_gram(LllParams)",
        BenchmarkType::EvaluationStrategy,
        integer_matrix_gen().get(gm, config).map(Gram::gram),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("g"),
        &mut [
            ("IntegerMatrix.lll_reduce_gram(LllParams)", &mut |g| {
                no_out!(g.lll_reduce_gram(lll_params_for_index(0)));
            }),
            ("(&IntegerMatrix).lll_reduce_gram(LllParams)", &mut |g| {
                no_out!((&g).lll_reduce_gram(lll_params_for_index(0)));
            }),
        ],
    );
}

fn benchmark_integer_matrix_lll_reduce_gram_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.lll_reduce_gram(LllParams)",
        BenchmarkType::Algorithms,
        integer_matrix_gen().get(gm, config).map(|a| {
            let g = (&a).gram();
            (a, g)
        }),
        gm.name(),
        limit,
        file_name,
        &pair_integer_matrix_max_bit_bucketer("a", "g"),
        &mut [
            ("reducing the Gram matrix", &mut |(_, g)| {
                no_out!(g.lll_reduce_gram(lll_params_for_index(0)));
            }),
            ("reducing the basis", &mut |(a, _)| {
                no_out!(a.lll_reduce(lll_params_for_index(0)));
            }),
        ],
    );
}
