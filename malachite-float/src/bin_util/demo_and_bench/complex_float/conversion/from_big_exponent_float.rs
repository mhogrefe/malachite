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
use malachite_float::test_util::bench::bucketers::big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::big_exponent_float_gen;
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_try_from_big_exponent_float);
    register_demo!(runner, demo_complex_float_try_from_big_exponent_float_debug);
    register_demo!(runner, demo_complex_float_try_from_big_exponent_float_ref);
    register_demo!(
        runner,
        demo_complex_float_try_from_big_exponent_float_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_convertible_from_big_exponent_float
    );
    register_demo!(
        runner,
        demo_complex_float_convertible_from_big_exponent_float_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_try_from_big_exponent_float_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_convertible_from_big_exponent_float_algorithms
    );
}

fn demo_complex_float_try_from_big_exponent_float(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexFloat::try_from(x) {
            println!("ComplexFloat::try_from({x_old}) = Ok({y})");
        } else {
            println!("ComplexFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_float_try_from_big_exponent_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexFloat::try_from(x) {
            println!(
                "ComplexFloat::try_from({x_old:#x}) = Ok({:#x})",
                ComparableComplexFloatRef(&y)
            );
        } else {
            println!("ComplexFloat::try_from({x_old:#x}) = Err");
        }
    }
}

fn demo_complex_float_try_from_big_exponent_float_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexFloat::try_from(&x) {
            println!("ComplexFloat::try_from(&{x}) = Ok({y})");
        } else {
            println!("ComplexFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_float_try_from_big_exponent_float_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexFloat::try_from(&x) {
            println!(
                "ComplexFloat::try_from(&{x:#x}) = Ok({:#x})",
                ComparableComplexFloatRef(&y)
            );
        } else {
            println!("ComplexFloat::try_from(&{x:#x}) = Err");
        }
    }
}

fn demo_complex_float_convertible_from_big_exponent_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in big_exponent_float_gen().get(gm, config).take(limit) {
        if ComplexFloat::convertible_from(&x) {
            println!("{x} is convertible to a ComplexFloat");
        } else {
            println!("{x} is not convertible to a ComplexFloat");
        }
    }
}

fn demo_complex_float_convertible_from_big_exponent_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in big_exponent_float_gen().get(gm, config).take(limit) {
        if ComplexFloat::convertible_from(&x) {
            println!("{x:#x} is convertible to a ComplexFloat");
        } else {
            println!("{x:#x} is not convertible to a ComplexFloat");
        }
    }
}

fn benchmark_complex_float_try_from_big_exponent_float_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::try_from(BigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat::try_from(BigExponentFloat)", &mut |x| {
                no_out!(ComplexFloat::try_from(x).ok());
            }),
            ("ComplexFloat::try_from(&BigExponentFloat)", &mut |x| {
                no_out!(ComplexFloat::try_from(&x).ok());
            }),
        ],
    );
}

fn benchmark_complex_float_convertible_from_big_exponent_float_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::convertible_from(&BigExponentFloat)",
        BenchmarkType::Algorithms,
        big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("standard", &mut |x| {
                no_out!(ComplexFloat::convertible_from(&x));
            }),
            ("using try_from", &mut |x| {
                no_out!(ComplexFloat::try_from(&x).is_ok());
            }),
        ],
    );
}
