// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::modular::traits::{
    ModPowerOf2Add, ModPowerOf2AddMul, ModPowerOf2AddMulAssign, ModPowerOf2Mul,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::bench::bucketers::triple_1_natural_matrix_bit_bucketer;
use malachite_nz::test_util::generators::natural_matrix_natural_matrix_unsigned_triple_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_matrix_mod_power_of_2_add_mul_matrix);
    register_demo!(
        runner,
        demo_natural_matrix_mod_power_of_2_add_mul_matrix_assign
    );
    register_bench!(
        runner,
        benchmark_natural_matrix_mod_power_of_2_add_mul_matrix_evaluation_strategy
    );
}

// A matrix of the shape of the product of `a` and `b`, reduced modulo 2^k: their product, with
// its rows reversed.
fn added_matrix(a: &NaturalMatrix, b: &NaturalMatrix, pow: u64) -> NaturalMatrix {
    let mut c = a.mod_power_of_2_mul(b, pow);
    c.reverse_rows();
    c
}

fn demo_natural_matrix_mod_power_of_2_add_mul_matrix(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (a, b, pow) in natural_matrix_natural_matrix_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let c = added_matrix(&a, &b, pow);
        println!(
            "{c}.mod_power_of_2_add_mul({a}, {b}, {pow}) = {}",
            (&c).mod_power_of_2_add_mul(&a, &b, pow)
        );
    }
}

fn demo_natural_matrix_mod_power_of_2_add_mul_matrix_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (a, b, pow) in natural_matrix_natural_matrix_unsigned_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let mut c = added_matrix(&a, &b, pow);
        let c_old = c.clone();
        c.mod_power_of_2_add_mul_assign(&a, &b, pow);
        println!("c := {c_old}; c.mod_power_of_2_add_mul_assign({a}, {b}, {pow}); c = {c}");
    }
}

fn benchmark_natural_matrix_mod_power_of_2_add_mul_matrix_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "NaturalMatrix.mod_power_of_2_add_mul(&NaturalMatrix, &NaturalMatrix, u64)",
        BenchmarkType::EvaluationStrategy,
        natural_matrix_natural_matrix_unsigned_triple_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_natural_matrix_bit_bucketer("a"),
        &mut [
            (
                "NaturalMatrix.mod_power_of_2_add_mul(&NaturalMatrix, &NaturalMatrix, u64)",
                &mut |(a, b, pow)| {
                    let c = NaturalMatrix::zero(a.height(), b.width());
                    no_out!(c.mod_power_of_2_add_mul(&a, &b, pow));
                },
            ),
            (
                "using mod_power_of_2_mul and mod_power_of_2_add",
                &mut |(a, b, pow)| {
                    let c = NaturalMatrix::zero(a.height(), b.width());
                    no_out!(c.mod_power_of_2_add(a.mod_power_of_2_mul(&b, pow), pow));
                },
            ),
        ],
    );
}
