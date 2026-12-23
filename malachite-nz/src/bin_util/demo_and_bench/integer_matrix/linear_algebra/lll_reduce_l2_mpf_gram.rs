// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::Gram;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2_gram::lll_l2_gram_d;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2_mpf_gram::lll_l2_mpf_gram;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_prec_for_index, lll_removal_bound_for_index,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_lll_l2_mpf_gram);
    register_demo!(runner, demo_integer_matrix_lll_l2_mpf_gram_with_removal);
    register_bench!(runner, benchmark_integer_matrix_lll_l2_mpf_gram_algorithms);
}

fn demo_integer_matrix_lll_l2_mpf_gram(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let g_old = a.gram();
        let mut g = g_old.clone();
        let p = lll_params_for_index(i);
        let prec = lll_prec_for_index(i);
        let result = lll_l2_mpf_gram(&mut g, None, p, prec, None);
        println!(
            "g := {g_old}; lll_l2_mpf_gram(&mut g, None, LllParams::new({}, {}), {prec}, None) = \
             {result:?}; g = {g}",
            p.delta(),
            p.eta()
        );
    }
}

fn demo_integer_matrix_lll_l2_mpf_gram_with_removal(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let bound = lll_removal_bound_for_index(i, &a);
        let g_old = a.gram();
        let mut g = g_old.clone();
        let p = lll_params_for_index(i);
        let prec = lll_prec_for_index(i);
        let result = lll_l2_mpf_gram(&mut g, None, p, prec, Some(&bound));
        println!(
            "g := {g_old}; lll_l2_mpf_gram(&mut g, None, LllParams::new({}, {}), {prec}, \
             Some(&{bound})) = {result:?}; g = {g}",
            p.delta(),
            p.eta()
        );
    }
}

fn benchmark_integer_matrix_lll_l2_mpf_gram_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "lll_l2_mpf_gram(&mut IntegerMatrix, None, LllParams, u64, None)",
        BenchmarkType::Algorithms,
        integer_matrix_gen().get(gm, config).map(Gram::gram),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("g"),
        &mut [
            ("double precision", &mut |mut g| {
                no_out!(lll_l2_gram_d(&mut g, None, lll_params_for_index(0), None));
            }),
            ("precision 64", &mut |mut g| {
                no_out!(lll_l2_mpf_gram(
                    &mut g,
                    None,
                    lll_params_for_index(0),
                    64,
                    None
                ));
            }),
            ("precision 128", &mut |mut g| {
                no_out!(lll_l2_mpf_gram(
                    &mut g,
                    None,
                    lll_params_for_index(0),
                    128,
                    None
                ));
            }),
        ],
    );
}
