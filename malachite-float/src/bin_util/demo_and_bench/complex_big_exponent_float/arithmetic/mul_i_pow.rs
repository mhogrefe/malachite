// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{MulIPow, MulIPowAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::complex_big_exponent_float_unsigned_pair_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_mul_i_pow);
    register_demo!(runner, demo_complex_big_exponent_float_mul_i_pow_debug);
    register_demo!(runner, demo_complex_big_exponent_float_mul_i_pow_ref);
    register_demo!(runner, demo_complex_big_exponent_float_mul_i_pow_ref_debug);
    register_demo!(runner, demo_complex_big_exponent_float_mul_i_pow_assign);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_mul_i_pow_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_mul_i_pow_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_mul_i_pow_assign
    );
}

fn demo_complex_big_exponent_float_mul_i_pow(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k) in complex_big_exponent_float_unsigned_pair_gen::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y = x.mul_i_pow(k);
        println!("({x_old}).mul_i_pow({k}) = {y}");
    }
}

fn demo_complex_big_exponent_float_mul_i_pow_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k) in complex_big_exponent_float_unsigned_pair_gen::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y = x.mul_i_pow(k);
        println!("({x_old:#x}).mul_i_pow({k}) = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_mul_i_pow_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k) in complex_big_exponent_float_unsigned_pair_gen::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let y = (&x).mul_i_pow(k);
        println!("(&{x}).mul_i_pow({k}) = {y}");
    }
}

fn demo_complex_big_exponent_float_mul_i_pow_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, k) in complex_big_exponent_float_unsigned_pair_gen::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let y = (&x).mul_i_pow(k);
        println!("(&{x:#x}).mul_i_pow({k}) = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_mul_i_pow_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k) in complex_big_exponent_float_unsigned_pair_gen::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.mul_i_pow_assign(k);
        println!("x := {x_old}; x.mul_i_pow_assign({k}); x = {x}");
    }
}

fn demo_complex_big_exponent_float_mul_i_pow_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, k) in complex_big_exponent_float_unsigned_pair_gen::<u64>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.mul_i_pow_assign(k);
        println!("x := {x_old:#x}; x.mul_i_pow_assign({k}); x = {x:#x}");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_mul_i_pow_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.mul_i_pow(u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_pair_gen::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat.mul_i_pow(u64)", &mut |(x, k)| {
                no_out!(x.mul_i_pow(k));
            }),
            (
                "(&ComplexBigExponentFloat).mul_i_pow(u64)",
                &mut |(x, k)| {
                    no_out!((&x).mul_i_pow(k));
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_mul_i_pow_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.mul_i_pow_assign(u64)",
        BenchmarkType::Single,
        complex_big_exponent_float_unsigned_pair_gen::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, k)| {
            no_out!(x.mul_i_pow_assign(k));
        })],
    );
}
