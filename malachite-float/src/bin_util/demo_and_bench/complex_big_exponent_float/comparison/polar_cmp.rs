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
use malachite_float::complex_big_exponent_float::{
    PolarComparableComplexBigExponentFloat, PolarComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_pair_gen,
};
use std::cmp::Ordering::*;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_polar_comparable_complex_big_exponent_float_cmp);
    register_demo!(
        runner,
        demo_polar_comparable_complex_big_exponent_float_cmp_debug
    );
    register_demo!(
        runner,
        demo_polar_comparable_complex_big_exponent_float_ref_cmp
    );
    register_demo!(
        runner,
        demo_polar_comparable_complex_big_exponent_float_ref_cmp_debug
    );
    register_demo!(
        runner,
        demo_polar_comparable_complex_big_exponent_float_ref_cmp_negative
    );
    register_demo!(
        runner,
        demo_polar_comparable_complex_big_exponent_float_ref_cmp_negative_debug
    );

    register_bench!(
        runner,
        benchmark_polar_comparable_complex_big_exponent_float_cmp_evaluation_strategy
    );
}

fn demo_polar_comparable_complex_big_exponent_float_cmp(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match PolarComparableComplexBigExponentFloat(x.clone())
            .cmp(&PolarComparableComplexBigExponentFloat(y.clone()))
        {
            Less => {
                println!("{x} < {y}");
            }
            Equal => {
                println!("{x} = {y}");
            }
            Greater => {
                println!("{x} > {y}");
            }
        }
    }
}

fn demo_polar_comparable_complex_big_exponent_float_cmp_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match PolarComparableComplexBigExponentFloat(x.clone())
            .cmp(&PolarComparableComplexBigExponentFloat(y.clone()))
        {
            Less => {
                println!("{x:#x} < {y:#x}");
            }
            Equal => {
                println!("{x:#x} = {y:#x}");
            }
            Greater => {
                println!("{x:#x} > {y:#x}");
            }
        }
    }
}

fn demo_polar_comparable_complex_big_exponent_float_ref_cmp(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match PolarComparableComplexBigExponentFloatRef(&x)
            .cmp(&PolarComparableComplexBigExponentFloatRef(&y))
        {
            Less => {
                println!("{x} < {y}");
            }
            Equal => {
                println!("{x} = {y}");
            }
            Greater => {
                println!("{x} > {y}");
            }
        }
    }
}

fn demo_polar_comparable_complex_big_exponent_float_ref_cmp_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match PolarComparableComplexBigExponentFloatRef(&x)
            .cmp(&PolarComparableComplexBigExponentFloatRef(&y))
        {
            Less => {
                println!("{x:#x} < {y:#x}");
            }
            Equal => {
                println!("{x:#x} = {y:#x}");
            }
            Greater => {
                println!("{x:#x} > {y:#x}");
            }
        }
    }
}

fn demo_polar_comparable_complex_big_exponent_float_ref_cmp_negative(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = ComplexBigExponentFloat {
            real: -&x.real,
            imaginary: -&x.imaginary,
        };
        match PolarComparableComplexBigExponentFloatRef(&x)
            .cmp(&PolarComparableComplexBigExponentFloatRef(&y))
        {
            Less => {
                println!("{x} < {y}");
            }
            Equal => {
                println!("{x} = {y}");
            }
            Greater => {
                println!("{x} > {y}");
            }
        }
    }
}

fn demo_polar_comparable_complex_big_exponent_float_ref_cmp_negative_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let y = ComplexBigExponentFloat {
            real: -&x.real,
            imaginary: -&x.imaginary,
        };
        match PolarComparableComplexBigExponentFloatRef(&x)
            .cmp(&PolarComparableComplexBigExponentFloatRef(&y))
        {
            Less => {
                println!("{x:#x} < {y:#x}");
            }
            Equal => {
                println!("{x:#x} = {y:#x}");
            }
            Greater => {
                println!("{x:#x} > {y:#x}");
            }
        }
    }
}

#[allow(unused_must_use)]
fn benchmark_polar_comparable_complex_big_exponent_float_cmp_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "PolarComparableComplexBigExponentFloat.cmp(&PolarComparableComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("PolarComparableComplexBigExponentFloat", &mut |(x, y)| {
                no_out!(
                    PolarComparableComplexBigExponentFloat(x)
                        .cmp(&PolarComparableComplexBigExponentFloat(y))
                );
            }),
            (
                "PolarComparableComplexBigExponentFloatRef",
                &mut |(x, y)| {
                    no_out!(
                        PolarComparableComplexBigExponentFloatRef(&x)
                            .cmp(&PolarComparableComplexBigExponentFloatRef(&y))
                    );
                },
            ),
        ],
    );
}
