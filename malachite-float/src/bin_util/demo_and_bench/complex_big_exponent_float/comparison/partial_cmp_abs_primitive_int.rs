// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_signed_pair_gen, complex_big_exponent_float_unsigned_pair_gen,
};
use std::cmp::Ordering::*;

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(
        runner,
        demo_complex_big_exponent_float_partial_cmp_abs_unsigned
    );
    register_unsigned_demos!(
        runner,
        demo_complex_big_exponent_float_partial_cmp_abs_unsigned_debug
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_partial_cmp_abs_complex_big_exponent_float
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_partial_cmp_abs_complex_big_exponent_float_debug
    );
    register_signed_demos!(
        runner,
        demo_complex_big_exponent_float_partial_cmp_abs_signed
    );
    register_signed_demos!(
        runner,
        demo_complex_big_exponent_float_partial_cmp_abs_signed_debug
    );
    register_signed_demos!(
        runner,
        demo_signed_partial_cmp_abs_complex_big_exponent_float
    );
    register_signed_demos!(
        runner,
        demo_signed_partial_cmp_abs_complex_big_exponent_float_debug
    );

    register_unsigned_benches!(
        runner,
        benchmark_complex_big_exponent_float_partial_cmp_abs_unsigned
    );
    register_unsigned_benches!(
        runner,
        benchmark_unsigned_partial_cmp_abs_complex_big_exponent_float
    );
    register_signed_benches!(
        runner,
        benchmark_complex_big_exponent_float_partial_cmp_abs_signed
    );
    register_signed_benches!(
        runner,
        benchmark_signed_partial_cmp_abs_complex_big_exponent_float
    );
}

fn demo_complex_big_exponent_float_partial_cmp_abs_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: PartialOrdAbs<T>,
{
    for (x, y) in complex_big_exponent_float_unsigned_pair_gen::<T>()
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

fn demo_complex_big_exponent_float_partial_cmp_abs_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: PartialOrdAbs<T>,
{
    for (x, y) in complex_big_exponent_float_unsigned_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match x.partial_cmp_abs(&y) {
            None => {
                println!("|{x:#x}| and |{y}| are incomparable");
            }
            Some(Less) => {
                println!("|{x:#x}| < |{y}|");
            }
            Some(Equal) => {
                println!("|{x:#x}| = |{y}|");
            }
            Some(Greater) => {
                println!("|{x:#x}| > |{y}|");
            }
        }
    }
}

fn demo_unsigned_partial_cmp_abs_complex_big_exponent_float<
    T: PrimitiveUnsigned + PartialOrdAbs<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_unsigned_pair_gen::<T>()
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

fn demo_unsigned_partial_cmp_abs_complex_big_exponent_float_debug<
    T: PrimitiveUnsigned + PartialOrdAbs<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_unsigned_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match y.partial_cmp_abs(&x) {
            None => {
                println!("|{y}| and |{x:#x}| are incomparable");
            }
            Some(Less) => {
                println!("|{y}| < |{x:#x}|");
            }
            Some(Equal) => {
                println!("|{y}| = |{x:#x}|");
            }
            Some(Greater) => {
                println!("|{y}| > |{x:#x}|");
            }
        }
    }
}

fn benchmark_complex_big_exponent_float_partial_cmp_abs_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexBigExponentFloat: PartialOrdAbs<T>,
{
    run_benchmark(
        "ComplexBigExponentFloat.partial_cmp_abs(&T)",
        BenchmarkType::Single,
        complex_big_exponent_float_unsigned_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x.partial_cmp_abs(&y));
        })],
    );
}

fn benchmark_unsigned_partial_cmp_abs_complex_big_exponent_float<
    T: PrimitiveUnsigned + PartialOrdAbs<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "T.partial_cmp_abs(&ComplexBigExponentFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_unsigned_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(y.partial_cmp_abs(&x));
        })],
    );
}

fn demo_complex_big_exponent_float_partial_cmp_abs_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: PartialOrdAbs<T>,
{
    for (x, y) in complex_big_exponent_float_signed_pair_gen::<T>()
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

fn demo_complex_big_exponent_float_partial_cmp_abs_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: PartialOrdAbs<T>,
{
    for (x, y) in complex_big_exponent_float_signed_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match x.partial_cmp_abs(&y) {
            None => {
                println!("|{x:#x}| and |{y}| are incomparable");
            }
            Some(Less) => {
                println!("|{x:#x}| < |{y}|");
            }
            Some(Equal) => {
                println!("|{x:#x}| = |{y}|");
            }
            Some(Greater) => {
                println!("|{x:#x}| > |{y}|");
            }
        }
    }
}

fn demo_signed_partial_cmp_abs_complex_big_exponent_float<
    T: PrimitiveSigned + PartialOrdAbs<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_signed_pair_gen::<T>()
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

fn demo_signed_partial_cmp_abs_complex_big_exponent_float_debug<
    T: PrimitiveSigned + PartialOrdAbs<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_signed_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match y.partial_cmp_abs(&x) {
            None => {
                println!("|{y}| and |{x:#x}| are incomparable");
            }
            Some(Less) => {
                println!("|{y}| < |{x:#x}|");
            }
            Some(Equal) => {
                println!("|{y}| = |{x:#x}|");
            }
            Some(Greater) => {
                println!("|{y}| > |{x:#x}|");
            }
        }
    }
}

fn benchmark_complex_big_exponent_float_partial_cmp_abs_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexBigExponentFloat: PartialOrdAbs<T>,
{
    run_benchmark(
        "ComplexBigExponentFloat.partial_cmp_abs(&T)",
        BenchmarkType::Single,
        complex_big_exponent_float_signed_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x.partial_cmp_abs(&y));
        })],
    );
}

fn benchmark_signed_partial_cmp_abs_complex_big_exponent_float<
    T: PrimitiveSigned + PartialOrdAbs<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "T.partial_cmp_abs(&ComplexBigExponentFloat)",
        BenchmarkType::Single,
        complex_big_exponent_float_signed_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(y.partial_cmp_abs(&x));
        })],
    );
}
