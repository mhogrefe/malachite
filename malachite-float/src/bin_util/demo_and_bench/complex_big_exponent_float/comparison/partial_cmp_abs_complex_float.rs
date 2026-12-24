// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::complex_big_exponent_float_complex_float_pair_gen;
use std::cmp::Ordering::*;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_partial_cmp_abs_complex_float
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_partial_cmp_abs_complex_float_debug
    );
    register_demo!(
        runner,
        demo_complex_float_partial_cmp_abs_complex_big_exponent_float
    );
    register_demo!(
        runner,
        demo_complex_float_partial_cmp_abs_complex_big_exponent_float_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_partial_cmp_abs_complex_float
    );
    register_bench!(
        runner,
        benchmark_complex_float_partial_cmp_abs_complex_big_exponent_float
    );
}

fn demo_complex_big_exponent_float_partial_cmp_abs_complex_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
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

fn demo_complex_big_exponent_float_partial_cmp_abs_complex_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match x.partial_cmp_abs(&y) {
            None => {
                println!(
                    "|{x:#x}| and |{:#x}| are incomparable",
                    ComparableComplexFloatRef(&y)
                );
            }
            Some(Less) => {
                println!("|{x:#x}| < |{:#x}|", ComparableComplexFloatRef(&y));
            }
            Some(Equal) => {
                println!("|{x:#x}| = |{:#x}|", ComparableComplexFloatRef(&y));
            }
            Some(Greater) => {
                println!("|{x:#x}| > |{:#x}|", ComparableComplexFloatRef(&y));
            }
        }
    }
}

fn demo_complex_float_partial_cmp_abs_complex_big_exponent_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match y.partial_cmp_abs(&x) {
            None => {
                println!("|{y}| and |{x}| are incomparable");
            }
            Some(Less) => {
                println!("|{y}| < |{x}|");
            }
            Some(Equal) => {
                println!("|{y}| = |{x}|");
            }
            Some(Greater) => {
                println!("|{y}| > |{x}|");
            }
        }
    }
}

fn demo_complex_float_partial_cmp_abs_complex_big_exponent_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        match y.partial_cmp_abs(&x) {
            None => {
                println!(
                    "|{:#x}| and |{x:#x}| are incomparable",
                    ComparableComplexFloatRef(&y)
                );
            }
            Some(Less) => {
                println!("|{:#x}| < |{x:#x}|", ComparableComplexFloatRef(&y));
            }
            Some(Equal) => {
                println!("|{:#x}| = |{x:#x}|", ComparableComplexFloatRef(&y));
            }
            Some(Greater) => {
                println!("|{:#x}| > |{x:#x}|", ComparableComplexFloatRef(&y));
            }
        }
    }
}

fn benchmark_complex_big_exponent_float_partial_cmp_abs_complex_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.partial_cmp_abs(&ComplexFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_complex_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x.partial_cmp_abs(&y));
        })],
    );
}

fn benchmark_complex_float_partial_cmp_abs_complex_big_exponent_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.partial_cmp_abs(&ComplexBigExponentFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_complex_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(y.partial_cmp_abs(&x));
        })],
    );
}
