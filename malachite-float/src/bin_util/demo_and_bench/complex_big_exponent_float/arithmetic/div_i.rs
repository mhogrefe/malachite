// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{DivI, DivIAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_div_i);
    register_demo!(runner, demo_complex_big_exponent_float_div_i_debug);
    register_demo!(runner, demo_complex_big_exponent_float_div_i_ref);
    register_demo!(runner, demo_complex_big_exponent_float_div_i_ref_debug);
    register_demo!(runner, demo_complex_big_exponent_float_div_i_assign);
    register_demo!(runner, demo_complex_big_exponent_float_div_i_assign_debug);

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_div_i_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_big_exponent_float_div_i_assign);
}

fn demo_complex_big_exponent_float_div_i(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = x.div_i();
        println!("({x_old}).div_i() = {y}");
    }
}

fn demo_complex_big_exponent_float_div_i_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = x.div_i();
        println!("({x_old:#x}).div_i() = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_div_i_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = (&x).div_i();
        println!("(&{x}).div_i() = {y}");
    }
}

fn demo_complex_big_exponent_float_div_i_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = (&x).div_i();
        println!("(&{x:#x}).div_i() = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_div_i_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.div_i_assign();
        println!("x := {x_old}; x.div_i_assign(); x = {x}");
    }
}

fn demo_complex_big_exponent_float_div_i_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for mut x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.div_i_assign();
        println!("x := {x_old:#x}; x.div_i_assign(); x = {x:#x}");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_div_i_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.div_i()",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat.div_i()", &mut |x| {
                no_out!(x.div_i());
            }),
            ("(&ComplexBigExponentFloat).div_i()", &mut |x| {
                no_out!((&x).div_i());
            }),
        ],
    );
}

fn benchmark_complex_big_exponent_float_div_i_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.div_i_assign()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            no_out!(x.div_i_assign());
        })],
    );
}
