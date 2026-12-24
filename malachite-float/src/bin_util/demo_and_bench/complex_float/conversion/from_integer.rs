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
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_nz::test_util::bench::bucketers::integer_bit_bucketer;
use malachite_nz::test_util::generators::integer_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_try_from_integer);
    register_demo!(runner, demo_complex_float_try_from_integer_debug);
    register_demo!(runner, demo_complex_float_try_from_integer_ref);
    register_demo!(runner, demo_complex_float_try_from_integer_ref_debug);
    register_demo!(runner, demo_complex_float_convertible_from_integer);

    register_bench!(
        runner,
        benchmark_complex_float_try_from_integer_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_convertible_from_integer_algorithms
    );
}

fn demo_complex_float_try_from_integer(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in integer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexFloat::try_from(x) {
            println!("ComplexFloat::try_from({x_old}) = Ok({y})");
        } else {
            println!("ComplexFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_float_try_from_integer_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in integer_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexFloat::try_from(x) {
            println!(
                "ComplexFloat::try_from({x_old}) = Ok({:#x})",
                ComparableComplexFloatRef(&y)
            );
        } else {
            println!("ComplexFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_float_try_from_integer_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in integer_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexFloat::try_from(&x) {
            println!("ComplexFloat::try_from(&{x}) = Ok({y})");
        } else {
            println!("ComplexFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_float_try_from_integer_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in integer_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexFloat::try_from(&x) {
            println!(
                "ComplexFloat::try_from(&{x}) = Ok({:#x})",
                ComparableComplexFloatRef(&y)
            );
        } else {
            println!("ComplexFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_float_convertible_from_integer(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in integer_gen().get(gm, config).take(limit) {
        if ComplexFloat::convertible_from(&x) {
            println!("{x} is convertible to a ComplexFloat");
        } else {
            println!("{x} is not convertible to a ComplexFloat");
        }
    }
}

fn benchmark_complex_float_try_from_integer_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::try_from(Integer)",
        BenchmarkType::EvaluationStrategy,
        integer_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_bit_bucketer("x"),
        &mut [
            ("ComplexFloat::try_from(Integer)", &mut |x| {
                no_out!(ComplexFloat::try_from(x).ok());
            }),
            ("ComplexFloat::try_from(&Integer)", &mut |x| {
                no_out!(ComplexFloat::try_from(&x).ok());
            }),
        ],
    );
}

fn benchmark_complex_float_convertible_from_integer_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::convertible_from(&Integer)",
        BenchmarkType::Algorithms,
        integer_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_bit_bucketer("x"),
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
