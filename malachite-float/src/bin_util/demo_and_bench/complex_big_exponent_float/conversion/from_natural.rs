// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_from_natural);
    register_demo!(runner, demo_complex_big_exponent_float_from_natural_debug);
    register_demo!(runner, demo_complex_big_exponent_float_from_natural_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_natural_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_from_natural_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_from_natural(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in natural_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = ComplexBigExponentFloat::from(x);
        println!("ComplexBigExponentFloat::from({x_old}) = {y}");
    }
}

fn demo_complex_big_exponent_float_from_natural_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in natural_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = ComplexBigExponentFloat::from(x);
        println!("ComplexBigExponentFloat::from({x_old}) = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_from_natural_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in natural_gen().get(gm, config).take(limit) {
        let y = ComplexBigExponentFloat::from(&x);
        println!("ComplexBigExponentFloat::from(&{x}) = {y}");
    }
}

fn demo_complex_big_exponent_float_from_natural_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in natural_gen().get(gm, config).take(limit) {
        let y = ComplexBigExponentFloat::from(&x);
        println!("ComplexBigExponentFloat::from(&{x}) = {y:#x}");
    }
}

fn benchmark_complex_big_exponent_float_from_natural_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from(Natural)",
        BenchmarkType::EvaluationStrategy,
        natural_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat::from(Natural)", &mut |x| {
                no_out!(ComplexBigExponentFloat::from(x));
            }),
            ("ComplexBigExponentFloat::from(&Natural)", &mut |x| {
                no_out!(ComplexBigExponentFloat::from(&x));
            }),
        ],
    );
}
