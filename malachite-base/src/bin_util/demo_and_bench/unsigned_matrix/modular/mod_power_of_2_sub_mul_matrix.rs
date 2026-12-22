// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::modular::traits::{
    ModPowerOf2Mul, ModPowerOf2Sub, ModPowerOf2SubMul, ModPowerOf2SubMulAssign,
};
use malachite_base::test_util::bench::bucketers::triple_1_unsigned_matrix_size_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::*;
use malachite_base::test_util::runner::Runner;
use malachite_base::unsigned_matrix::UnsignedMatrix;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_unsigned_matrix_mod_power_of_2_sub_mul_matrix);
    register_demo!(
        runner,
        demo_unsigned_matrix_mod_power_of_2_sub_mul_matrix_assign
    );
    register_bench!(
        runner,
        benchmark_unsigned_matrix_mod_power_of_2_sub_mul_matrix_evaluation_strategy
    );
}

// A matrix of the shape of the product of `a` and `b`, reduced modulo 2^k: their product, with
// its rows reversed.
fn added_matrix(a: &UnsignedMatrix<u64>, b: &UnsignedMatrix<u64>, pow: u64) -> UnsignedMatrix<u64> {
    let mut c = a.mod_power_of_2_mul(b, pow);
    c.reverse_rows();
    c
}

fn demo_unsigned_matrix_mod_power_of_2_sub_mul_matrix(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (a, b, pow) in unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let c = added_matrix(&a, &b, pow);
        println!(
            "{c}.mod_power_of_2_sub_mul({a}, {b}, {pow}) = {}",
            (&c).mod_power_of_2_sub_mul(&a, &b, pow)
        );
    }
}

fn demo_unsigned_matrix_mod_power_of_2_sub_mul_matrix_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (a, b, pow) in unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let mut c = added_matrix(&a, &b, pow);
        let c_old = c.clone();
        c.mod_power_of_2_sub_mul_assign(&a, &b, pow);
        println!("c := {c_old}; c.mod_power_of_2_sub_mul_assign({a}, {b}, {pow}); c = {c}");
    }
}

fn benchmark_unsigned_matrix_mod_power_of_2_sub_mul_matrix_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "UnsignedMatrix.mod_power_of_2_sub_mul(&UnsignedMatrix, &UnsignedMatrix, u64)",
        BenchmarkType::EvaluationStrategy,
        unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_unsigned_matrix_size_bucketer("a"),
        &mut [
            (
                "UnsignedMatrix.mod_power_of_2_sub_mul(&UnsignedMatrix, &UnsignedMatrix, u64)",
                &mut |(a, b, pow)| {
                    let c = UnsignedMatrix::zero(a.height(), b.width());
                    no_out!(c.mod_power_of_2_sub_mul(&a, &b, pow));
                },
            ),
            (
                "using mod_power_of_2_mul and mod_power_of_2_sub",
                &mut |(a, b, pow)| {
                    let c = UnsignedMatrix::zero(a.height(), b.width());
                    no_out!(c.mod_power_of_2_sub(a.mod_power_of_2_mul(&b, pow), pow));
                },
            ),
        ],
    );
}
