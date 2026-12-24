// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::comparison::traits::{OrdAbs, PartialOrdAbs};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::complex_big_exponent_float_pair_gen;
use std::cmp::Ordering::*;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_partial_cmp_abs);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_partial_cmp_abs_debug
    );
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_ref_cmp_abs
    );
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_ref_cmp_abs_debug
    );

    register_bench!(runner, benchmark_complex_big_exponent_float_partial_cmp_abs);
    register_bench!(
        runner,
        benchmark_comparable_complex_big_exponent_float_cmp_abs_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_partial_cmp_abs(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match x.partial_cmp_abs(&y) {
            None => {
                println!("|{x}| and |{y}| are incomparable");
            }
            Some(Less) => {
                println!("|{x}| < |{y}|");
            }
            Some(Equal) => {
                println!("|{x}| = |{y}|");
            }
            Some(Greater) => {
                println!("|{x}| > |{y}|");
            }
        }
    }
}

fn demo_complex_big_exponent_float_partial_cmp_abs_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match x.partial_cmp_abs(&y) {
            None => {
                println!("|{x:#x}| and |{y:#x}| are incomparable");
            }
            Some(Less) => {
                println!("|{x:#x}| < |{y:#x}|");
            }
            Some(Equal) => {
                println!("|{x:#x}| = |{y:#x}|");
            }
            Some(Greater) => {
                println!("|{x:#x}| > |{y:#x}|");
            }
        }
    }
}

fn demo_comparable_complex_big_exponent_float_ref_cmp_abs(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match ComparableComplexBigExponentFloatRef(&x)
            .cmp_abs(&ComparableComplexBigExponentFloatRef(&y))
        {
            Less => {
                println!("|{x}| < |{y}|");
            }
            Equal => {
                println!("|{x}| = |{y}|");
            }
            Greater => {
                println!("|{x}| > |{y}|");
            }
        }
    }
}

fn demo_comparable_complex_big_exponent_float_ref_cmp_abs_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match ComparableComplexBigExponentFloatRef(&x)
            .cmp_abs(&ComparableComplexBigExponentFloatRef(&y))
        {
            Less => {
                println!("|{x:#x}| < |{y:#x}|");
            }
            Equal => {
                println!("|{x:#x}| = |{y:#x}|");
            }
            Greater => {
                println!("|{x:#x}| > |{y:#x}|");
            }
        }
    }
}

fn benchmark_complex_big_exponent_float_partial_cmp_abs(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.partial_cmp_abs(&ComplexBigExponentFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x.partial_cmp_abs(&y));
        })],
    );
}

fn benchmark_comparable_complex_big_exponent_float_cmp_abs_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComparableComplexBigExponentFloat.cmp_abs(&ComparableComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComparableComplexBigExponentFloat", &mut |(x, y)| {
                no_out!(
                    ComparableComplexBigExponentFloat(x)
                        .cmp_abs(&ComparableComplexBigExponentFloat(y))
                );
            }),
            ("ComparableComplexBigExponentFloatRef", &mut |(x, y)| {
                no_out!(
                    ComparableComplexBigExponentFloatRef(&x)
                        .cmp_abs(&ComparableComplexBigExponentFloatRef(&y))
                );
            }),
        ],
    );
}
