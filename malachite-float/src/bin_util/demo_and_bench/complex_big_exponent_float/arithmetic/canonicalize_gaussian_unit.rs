// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{
    CanonicalizeGaussianUnit, CanonicalizeGaussianUnitAssign,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_canonicalize_gaussian_unit
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_canonicalize_gaussian_unit_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_canonicalize_gaussian_unit_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_canonicalize_gaussian_unit_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_canonicalize_gaussian_unit_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_canonicalize_gaussian_unit_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_canonicalize_gaussian_unit_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_canonicalize_gaussian_unit_assign
    );
}

fn demo_complex_big_exponent_float_canonicalize_gaussian_unit(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = x.canonicalize_gaussian_unit();
        println!("({x_old}).canonicalize_gaussian_unit() = {y}");
    }
}

fn demo_complex_big_exponent_float_canonicalize_gaussian_unit_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = x.canonicalize_gaussian_unit();
        println!("({x_old:#x}).canonicalize_gaussian_unit() = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_canonicalize_gaussian_unit_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = (&x).canonicalize_gaussian_unit();
        println!("(&{x}).canonicalize_gaussian_unit() = {y}");
    }
}

fn demo_complex_big_exponent_float_canonicalize_gaussian_unit_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = (&x).canonicalize_gaussian_unit();
        println!("(&{x:#x}).canonicalize_gaussian_unit() = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_canonicalize_gaussian_unit_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for mut x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.canonicalize_gaussian_unit_assign();
        println!("x := {x_old}; x.canonicalize_gaussian_unit_assign(); x = {x}");
    }
}

fn demo_complex_big_exponent_float_canonicalize_gaussian_unit_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for mut x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.canonicalize_gaussian_unit_assign();
        println!("x := {x_old:#x}; x.canonicalize_gaussian_unit_assign(); x = {x:#x}");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_canonicalize_gaussian_unit_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.canonicalize_gaussian_unit()",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.canonicalize_gaussian_unit()",
                &mut |x| {
                    no_out!(x.canonicalize_gaussian_unit());
                },
            ),
            (
                "(&ComplexBigExponentFloat).canonicalize_gaussian_unit()",
                &mut |x| {
                    no_out!((&x).canonicalize_gaussian_unit());
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_canonicalize_gaussian_unit_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.canonicalize_gaussian_unit_assign()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            no_out!(x.canonicalize_gaussian_unit_assign());
        })],
    );
}
