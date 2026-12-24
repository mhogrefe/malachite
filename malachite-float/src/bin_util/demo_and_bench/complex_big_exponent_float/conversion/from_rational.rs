// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;
use malachite_q::test_util::bench::bucketers::rational_bit_bucketer;
use malachite_q::test_util::generators::rational_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_try_from_rational);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_try_from_rational_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_try_from_rational_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_try_from_rational_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_convertible_from_rational
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_try_from_rational_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_convertible_from_rational_algorithms
    );
}

fn demo_complex_big_exponent_float_try_from_rational(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in rational_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexBigExponentFloat::try_from(x) {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Ok({y})");
        } else {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_try_from_rational_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in rational_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexBigExponentFloat::try_from(x) {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Ok({y:#x})");
        } else {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_try_from_rational_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in rational_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Ok({y})");
        } else {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_try_from_rational_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in rational_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Ok({y:#x})");
        } else {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_convertible_from_rational(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in rational_gen().get(gm, config).take(limit) {
        if ComplexBigExponentFloat::convertible_from(&x) {
            println!("{x} is convertible to a ComplexBigExponentFloat");
        } else {
            println!("{x} is not convertible to a ComplexBigExponentFloat");
        }
    }
}

fn benchmark_complex_big_exponent_float_try_from_rational_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::try_from(Rational)",
        BenchmarkType::EvaluationStrategy,
        rational_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &rational_bit_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat::try_from(Rational)", &mut |x| {
                no_out!(ComplexBigExponentFloat::try_from(x).ok());
            }),
            ("ComplexBigExponentFloat::try_from(&Rational)", &mut |x| {
                no_out!(ComplexBigExponentFloat::try_from(&x).ok());
            }),
        ],
    );
}

fn benchmark_complex_big_exponent_float_convertible_from_rational_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::convertible_from(&Rational)",
        BenchmarkType::Algorithms,
        rational_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &rational_bit_bucketer("x"),
        &mut [
            ("standard", &mut |x| {
                no_out!(ComplexBigExponentFloat::convertible_from(&x));
            }),
            ("using try_from", &mut |x| {
                no_out!(ComplexBigExponentFloat::try_from(&x).is_ok());
            }),
        ],
    );
}
