// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::comparison::traits::EqAbs;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::complex_big_exponent_float_complex_float_pair_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_eq_abs_complex_float);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_eq_abs_complex_float_debug
    );
    register_demo!(runner, demo_complex_float_eq_abs_complex_big_exponent_float);
    register_demo!(
        runner,
        demo_complex_float_eq_abs_complex_big_exponent_float_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_eq_abs_complex_float
    );
    register_bench!(
        runner,
        benchmark_complex_float_eq_abs_complex_big_exponent_float
    );
}

fn demo_complex_big_exponent_float_eq_abs_complex_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        if x.eq_abs(&y) {
            println!("|{x}| = |{y}|");
        } else {
            println!("|{x}| ≠ |{y}|");
        }
    }
}

fn demo_complex_big_exponent_float_eq_abs_complex_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        if x.eq_abs(&y) {
            println!("|{x:#x}| = |{:#x}|", ComparableComplexFloatRef(&y));
        } else {
            println!("|{x:#x}| ≠ |{:#x}|", ComparableComplexFloatRef(&y));
        }
    }
}

fn demo_complex_float_eq_abs_complex_big_exponent_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        if y.eq_abs(&x) {
            println!("|{y}| = |{x}|");
        } else {
            println!("|{y}| ≠ |{x}|");
        }
    }
}

fn demo_complex_float_eq_abs_complex_big_exponent_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_complex_float_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        if y.eq_abs(&x) {
            println!("|{:#x}| = |{x:#x}|", ComparableComplexFloatRef(&y));
        } else {
            println!("|{:#x}| ≠ |{x:#x}|", ComparableComplexFloatRef(&y));
        }
    }
}

fn benchmark_complex_big_exponent_float_eq_abs_complex_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.eq_abs(&ComplexFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_complex_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x.eq_abs(&y));
        })],
    );
}

fn benchmark_complex_float_eq_abs_complex_big_exponent_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.eq_abs(&ComplexBigExponentFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_complex_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(y.eq_abs(&x));
        })],
    );
}
