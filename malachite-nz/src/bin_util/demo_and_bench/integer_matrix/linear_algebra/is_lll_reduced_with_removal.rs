// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::{IsLllReducedWithRemoval, LllReduceWithRemoval};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{
    is_lll_reduced_with_removal_naive, lll_params_for_index, lll_removal_bound_for_index,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_is_lll_reduced_with_removal);
    register_demo!(
        runner,
        demo_integer_matrix_is_lll_reduced_with_removal_of_reduced
    );
    register_bench!(
        runner,
        benchmark_integer_matrix_is_lll_reduced_with_removal_algorithms
    );
}

fn demo_integer_matrix_is_lll_reduced_with_removal(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let newd = (u64::exact_from(i) >> 1) % (a.height() + 1);
        println!(
            "{a}.is_lll_reduced_with_removal(LllParams::new({}, {}), &{bound}, {newd}) = {}",
            p.delta(),
            p.eta(),
            a.is_lll_reduced_with_removal(p, &bound, newd)
        );
    }
}

fn demo_integer_matrix_is_lll_reduced_with_removal_of_reduced(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let bound = lll_removal_bound_for_index(i, &a);
        let (a, newd) = a.lll_reduce_with_removal(lll_params_for_index(i), &bound);
        let p = lll_params_for_index(i >> 1);
        println!(
            "{a}.is_lll_reduced_with_removal(LllParams::new({}, {}), &{bound}, {newd}) = {}",
            p.delta(),
            p.eta(),
            a.is_lll_reduced_with_removal(p, &bound, newd)
        );
    }
}

fn benchmark_integer_matrix_is_lll_reduced_with_removal_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.is_lll_reduced_with_removal(LllParams, &Natural, u64)",
        BenchmarkType::Algorithms,
        integer_matrix_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            ("default", &mut |a| {
                let bound = lll_removal_bound_for_index(4, &a);
                no_out!(a.is_lll_reduced_with_removal(lll_params_for_index(0), &bound, 1));
            }),
            ("naive", &mut |a| {
                let bound = lll_removal_bound_for_index(4, &a);
                no_out!(is_lll_reduced_with_removal_naive(
                    &a,
                    lll_params_for_index(0),
                    &bound,
                    1
                ));
            }),
        ],
    );
}
