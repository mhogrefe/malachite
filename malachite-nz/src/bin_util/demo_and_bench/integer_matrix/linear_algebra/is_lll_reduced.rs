// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::{IsLllReduced, LllReduce};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{is_lll_reduced_naive, lll_params_for_index};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_is_lll_reduced);
    register_demo!(runner, demo_integer_matrix_is_lll_reduced_of_reduced);
    register_bench!(runner, benchmark_integer_matrix_is_lll_reduced_algorithms);
}

fn demo_integer_matrix_is_lll_reduced(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        println!(
            "{a}.is_lll_reduced(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            a.is_lll_reduced(p)
        );
    }
}

// Reduced matrices, tested with the parameters they were reduced with or with others, so that the
// answers are not all false.
fn demo_integer_matrix_is_lll_reduced_of_reduced(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let a = a.lll_reduce(lll_params_for_index(i));
        let p = lll_params_for_index(i >> 1);
        println!(
            "{a}.is_lll_reduced(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            a.is_lll_reduced(p)
        );
    }
}

fn benchmark_integer_matrix_is_lll_reduced_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.is_lll_reduced(LllParams)",
        BenchmarkType::Algorithms,
        integer_matrix_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            ("default", &mut |a| {
                no_out!(a.is_lll_reduced(lll_params_for_index(0)));
            }),
            ("naive", &mut |a| {
                no_out!(is_lll_reduced_naive(&a, lll_params_for_index(0)));
            }),
        ],
    );
}
