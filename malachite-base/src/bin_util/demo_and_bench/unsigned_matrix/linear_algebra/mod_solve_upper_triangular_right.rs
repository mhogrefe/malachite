// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::linear_algebra::traits::{
    ModSolveLowerTriangular, ModSolveUpperTriangularRight,
};
use malachite_base::test_util::bench::bucketers::triple_1_unsigned_matrix_size_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::*;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_unsigned_matrix_mod_solve_upper_triangular_right
    );
    register_demo!(
        runner,
        demo_unsigned_matrix_mod_solve_upper_triangular_right_unit_diagonal
    );
    register_bench!(
        runner,
        benchmark_unsigned_matrix_mod_solve_upper_triangular_right_evaluation_strategy
    );
}

fn demo_unsigned_matrix_mod_solve_upper_triangular_right(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (a, b, m) in unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let b = b.transpose();
        println!(
            "{a}.mod_solve_upper_triangular_right({b}, {m}, false) = {}",
            (&a).mod_solve_upper_triangular_right(&b, m, false)
        );
    }
}

fn demo_unsigned_matrix_mod_solve_upper_triangular_right_unit_diagonal(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (a, b, m) in unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let b = b.transpose();
        println!(
            "{a}.mod_solve_upper_triangular_right({b}, {m}, true) = {}",
            (&a).mod_solve_upper_triangular_right(&b, m, true)
        );
    }
}

fn benchmark_unsigned_matrix_mod_solve_upper_triangular_right_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "UnsignedMatrix.mod_solve_upper_triangular_right(&UnsignedMatrix, u64, bool)",
        BenchmarkType::EvaluationStrategy,
        unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_7()
            .get(gm, config)
            .map(|(a, b, m)| (a, b.transpose(), m)),
        gm.name(),
        limit,
        file_name,
        &triple_1_unsigned_matrix_size_bucketer("a"),
        &mut [
            (
                "UnsignedMatrix.mod_solve_upper_triangular_right(&UnsignedMatrix, u64, bool)",
                &mut |(a, b, m)| {
                    no_out!(a.mod_solve_upper_triangular_right(&b, m, false));
                },
            ),
            (
                "using transpose and mod_solve_lower_triangular",
                &mut |(a, b, m)| {
                    no_out!(
                        a.transpose()
                            .mod_solve_lower_triangular(b.transpose(), m, false)
                            .transpose()
                    );
                },
            ),
        ],
    );
}
