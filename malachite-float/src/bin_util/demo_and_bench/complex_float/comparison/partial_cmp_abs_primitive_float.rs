// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::float::NiceFloat;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::pair_1_complex_float_complexity_bucketer;
use malachite_float::test_util::generators::complex_float_primitive_float_pair_gen;
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use std::cmp::Ordering::*;

pub(crate) fn register(runner: &mut Runner) {
    register_primitive_float_demos!(runner, demo_complex_float_partial_cmp_abs_primitive_float);
    register_primitive_float_demos!(
        runner,
        demo_complex_float_partial_cmp_abs_primitive_float_debug
    );
    register_primitive_float_demos!(runner, demo_primitive_float_partial_cmp_abs_complex_float);
    register_primitive_float_demos!(
        runner,
        demo_primitive_float_partial_cmp_abs_complex_float_debug
    );

    register_primitive_float_benches!(
        runner,
        benchmark_complex_float_partial_cmp_abs_primitive_float
    );
    register_primitive_float_benches!(
        runner,
        benchmark_primitive_float_partial_cmp_abs_complex_float
    );
}

fn demo_complex_float_partial_cmp_abs_primitive_float<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: PartialOrdAbs<T>,
{
    for (x, y) in complex_float_primitive_float_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match x.partial_cmp_abs(&y) {
            None => {
                println!("|{x}| and |{}| are incomparable", NiceFloat(y));
            }
            Some(Less) => {
                println!("|{x}| < |{}|", NiceFloat(y));
            }
            Some(Equal) => {
                println!("|{x}| = |{}|", NiceFloat(y));
            }
            Some(Greater) => {
                println!("|{x}| > |{}|", NiceFloat(y));
            }
        }
    }
}

fn demo_complex_float_partial_cmp_abs_primitive_float_debug<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: PartialOrdAbs<T>,
{
    for (x, y) in complex_float_primitive_float_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match x.partial_cmp_abs(&y) {
            None => {
                println!(
                    "|{:#x}| and |{}| are incomparable",
                    ComparableComplexFloatRef(&x),
                    NiceFloat(y)
                );
            }
            Some(Less) => {
                println!(
                    "|{:#x}| < |{}|",
                    ComparableComplexFloatRef(&x),
                    NiceFloat(y)
                );
            }
            Some(Equal) => {
                println!(
                    "|{:#x}| = |{}|",
                    ComparableComplexFloatRef(&x),
                    NiceFloat(y)
                );
            }
            Some(Greater) => {
                println!(
                    "|{:#x}| > |{}|",
                    ComparableComplexFloatRef(&x),
                    NiceFloat(y)
                );
            }
        }
    }
}

fn demo_primitive_float_partial_cmp_abs_complex_float<
    T: PrimitiveFloat + PartialOrdAbs<ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_primitive_float_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match y.partial_cmp_abs(&x) {
            None => {
                println!("|{}| and |{x}| are incomparable", NiceFloat(y));
            }
            Some(Less) => {
                println!("|{}| < |{x}|", NiceFloat(y));
            }
            Some(Equal) => {
                println!("|{}| = |{x}|", NiceFloat(y));
            }
            Some(Greater) => {
                println!("|{}| > |{x}|", NiceFloat(y));
            }
        }
    }
}

fn demo_primitive_float_partial_cmp_abs_complex_float_debug<
    T: PrimitiveFloat + PartialOrdAbs<ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_primitive_float_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        match y.partial_cmp_abs(&x) {
            None => {
                println!(
                    "|{}| and |{:#x}| are incomparable",
                    NiceFloat(y),
                    ComparableComplexFloatRef(&x)
                );
            }
            Some(Less) => {
                println!(
                    "|{}| < |{:#x}|",
                    NiceFloat(y),
                    ComparableComplexFloatRef(&x)
                );
            }
            Some(Equal) => {
                println!(
                    "|{}| = |{:#x}|",
                    NiceFloat(y),
                    ComparableComplexFloatRef(&x)
                );
            }
            Some(Greater) => {
                println!(
                    "|{}| > |{:#x}|",
                    NiceFloat(y),
                    ComparableComplexFloatRef(&x)
                );
            }
        }
    }
}

fn benchmark_complex_float_partial_cmp_abs_primitive_float<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexFloat: PartialOrdAbs<T>,
{
    run_benchmark(
        "ComplexFloat.partial_cmp_abs(&T)",
        BenchmarkType::Single,
        complex_float_primitive_float_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x.partial_cmp_abs(&y));
        })],
    );
}

fn benchmark_primitive_float_partial_cmp_abs_complex_float<
    T: PrimitiveFloat + PartialOrdAbs<ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "T.partial_cmp_abs(&ComplexFloat)",
        BenchmarkType::Single,
        complex_float_primitive_float_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(y.partial_cmp_abs(&x));
        })],
    );
}
