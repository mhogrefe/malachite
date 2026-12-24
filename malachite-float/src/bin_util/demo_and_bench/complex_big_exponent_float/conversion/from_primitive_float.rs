// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::float::NiceFloat;
use malachite_base::test_util::bench::bucketers::primitive_float_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::primitive_float_gen;
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;

pub(crate) fn register(runner: &mut Runner) {
    register_primitive_float_demos!(runner, demo_complex_big_exponent_float_from_primitive_float);
    register_primitive_float_demos!(
        runner,
        demo_complex_big_exponent_float_from_primitive_float_debug
    );

    register_primitive_float_benches!(
        runner,
        benchmark_complex_big_exponent_float_from_primitive_float
    );
}

fn demo_complex_big_exponent_float_from_primitive_float<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: From<T>,
{
    for x in primitive_float_gen::<T>().get(gm, config).take(limit) {
        let y = ComplexBigExponentFloat::from(x);
        println!("ComplexBigExponentFloat::from({}) = {y}", NiceFloat(x));
    }
}

fn demo_complex_big_exponent_float_from_primitive_float_debug<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: From<T>,
{
    for x in primitive_float_gen::<T>().get(gm, config).take(limit) {
        let y = ComplexBigExponentFloat::from(x);
        println!("ComplexBigExponentFloat::from({}) = {y:#x}", NiceFloat(x));
    }
}

fn benchmark_complex_big_exponent_float_from_primitive_float<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexBigExponentFloat: From<T>,
{
    run_benchmark(
        "ComplexBigExponentFloat::from(T)",
        BenchmarkType::Single,
        primitive_float_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &primitive_float_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(ComplexBigExponentFloat::from(x));
        })],
    );
}
