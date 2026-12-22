// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::modular::traits::{ModAdd, ModAddMul, ModAddMulAssign, ModMul};
use malachite_base::test_util::bench::bucketers::triple_1_unsigned_matrix_size_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::*;
use malachite_base::test_util::runner::Runner;
use malachite_base::unsigned_matrix::UnsignedMatrix;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_unsigned_matrix_mod_add_mul_matrix);
    register_demo!(runner, demo_unsigned_matrix_mod_add_mul_matrix_assign);
    register_bench!(
        runner,
        benchmark_unsigned_matrix_mod_add_mul_matrix_evaluation_strategy
    );
}

// A matrix of the shape of the product of `a` and `b`, reduced modulo m: their product, with
// its rows reversed.
fn added_matrix(a: &UnsignedMatrix<u64>, b: &UnsignedMatrix<u64>, m: u64) -> UnsignedMatrix<u64> {
    let mut c = a.mod_mul(b, m);
    c.reverse_rows();
    c
}

fn demo_unsigned_matrix_mod_add_mul_matrix(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, b, m) in unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let c = added_matrix(&a, &b, m);
        println!(
            "{c}.mod_add_mul({a}, {b}, {m}) = {}",
            (&c).mod_add_mul(&a, &b, m)
        );
    }
}

fn demo_unsigned_matrix_mod_add_mul_matrix_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (a, b, m) in unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let mut c = added_matrix(&a, &b, m);
        let c_old = c.clone();
        c.mod_add_mul_assign(&a, &b, m);
        println!("c := {c_old}; c.mod_add_mul_assign({a}, {b}, {m}); c = {c}");
    }
}

fn benchmark_unsigned_matrix_mod_add_mul_matrix_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "UnsignedMatrix.mod_add_mul(&UnsignedMatrix, &UnsignedMatrix, u64)",
        BenchmarkType::EvaluationStrategy,
        unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_unsigned_matrix_size_bucketer("a"),
        &mut [
            (
                "UnsignedMatrix.mod_add_mul(&UnsignedMatrix, &UnsignedMatrix, u64)",
                &mut |(a, b, m)| {
                    let c = UnsignedMatrix::zero(a.height(), b.width());
                    no_out!(c.mod_add_mul(&a, &b, m));
                },
            ),
            ("using mod_mul and mod_add", &mut |(a, b, m)| {
                let c = UnsignedMatrix::zero(a.height(), b.width());
                no_out!(c.mod_add(a.mod_mul(&b, m), m));
            }),
        ],
    );
}
