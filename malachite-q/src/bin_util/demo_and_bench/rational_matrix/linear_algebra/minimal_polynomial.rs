// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_q::test_util::bench::bucketers::rational_matrix_bit_bucketer;
use malachite_q::test_util::generators::rational_matrix_gen_var_1;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_rational_matrix_minimal_polynomial);
    register_demo!(runner, demo_rational_matrix_minimal_polynomial_ref);
    register_bench!(
        runner,
        benchmark_rational_matrix_minimal_polynomial_evaluation_strategy
    );
}

fn demo_rational_matrix_minimal_polynomial(gm: GenMode, config: &GenConfig, limit: usize) {
    for a in rational_matrix_gen_var_1().get(gm, config).take(limit) {
        let a_old = a.clone();
        println!("{a_old}.minimal_polynomial() = {}", a.minimal_polynomial());
    }
}

fn demo_rational_matrix_minimal_polynomial_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for a in rational_matrix_gen_var_1().get(gm, config).take(limit) {
        println!(
            "(&{a}).minimal_polynomial() = {}",
            (&a).minimal_polynomial()
        );
    }
}

fn benchmark_rational_matrix_minimal_polynomial_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "RationalMatrix.minimal_polynomial()",
        BenchmarkType::EvaluationStrategy,
        rational_matrix_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &rational_matrix_bit_bucketer("a"),
        &mut [
            ("RationalMatrix.minimal_polynomial()", &mut |a| {
                no_out!(a.minimal_polynomial());
            }),
            ("(&RationalMatrix).minimal_polynomial()", &mut |a| {
                no_out!((&a).minimal_polynomial());
            }),
        ],
    );
}
