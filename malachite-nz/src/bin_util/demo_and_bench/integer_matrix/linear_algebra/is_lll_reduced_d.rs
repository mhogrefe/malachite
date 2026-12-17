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
use malachite_nz::integer_matrix::linear_algebra::is_lll_reduced_d::is_lll_reduced_d;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_is_lll_reduced_d);
    register_demo!(runner, demo_integer_matrix_is_lll_reduced_d_of_reduced);
    register_bench!(runner, benchmark_integer_matrix_is_lll_reduced_d_algorithms);
}

fn demo_integer_matrix_is_lll_reduced_d(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        println!(
            "{a}.is_lll_reduced_d(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            is_lll_reduced_d(&a, p)
        );
    }
}

// Reduced matrices, tested with the parameters they were reduced with, so that the certificate has
// something to accept.
fn demo_integer_matrix_is_lll_reduced_d_of_reduced(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in integer_matrix_gen().get(gm, config).take(limit).enumerate() {
        let p = lll_params_for_index(i);
        let a = a.lll_reduce(p);
        println!(
            "{a}.is_lll_reduced_d(LllParams::new({}, {})) = {}",
            p.delta(),
            p.eta(),
            is_lll_reduced_d(&a, p)
        );
    }
}

fn benchmark_integer_matrix_is_lll_reduced_d_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    let p = lll_params_for_index(0);
    run_benchmark(
        "is_lll_reduced_d(&IntegerMatrix, LllParams)",
        BenchmarkType::Algorithms,
        integer_matrix_gen()
            .get(gm, config)
            .map(|a| a.lll_reduce(p)),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [
            ("certificate", &mut |a| no_out!(is_lll_reduced_d(&a, p))),
            ("IntegerMatrix.is_lll_reduced(LllParams)", &mut |a| {
                no_out!(a.is_lll_reduced(p));
            }),
        ],
    );
}
