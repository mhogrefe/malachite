// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::test_util::bench::bucketers::{signed_bit_bucketer, unsigned_bit_bucketer};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::{signed_gen, unsigned_gen};
use malachite_base::test_util::runner::Runner;
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_complex_float_from_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_from_unsigned_debug);
    register_signed_demos!(runner, demo_complex_float_from_signed);
    register_signed_demos!(runner, demo_complex_float_from_signed_debug);

    register_unsigned_benches!(runner, benchmark_complex_float_from_unsigned);
    register_signed_benches!(runner, benchmark_complex_float_from_signed);
}

fn demo_complex_float_from_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: From<T>,
{
    for x in unsigned_gen::<T>().get(gm, config).take(limit) {
        let y = ComplexFloat::from(x);
        println!("ComplexFloat::from({x}) = {y}");
    }
}

fn demo_complex_float_from_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: From<T>,
{
    for x in unsigned_gen::<T>().get(gm, config).take(limit) {
        let y = ComplexFloat::from(x);
        println!(
            "ComplexFloat::from({x}) = {:#x}",
            ComparableComplexFloatRef(&y)
        );
    }
}

fn benchmark_complex_float_from_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexFloat: From<T>,
{
    run_benchmark(
        "ComplexFloat::from(T)",
        BenchmarkType::Single,
        unsigned_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_bit_bucketer(),
        &mut [("Malachite", &mut |x| {
            no_out!(ComplexFloat::from(x));
        })],
    );
}

fn demo_complex_float_from_signed<T: PrimitiveSigned>(gm: GenMode, config: &GenConfig, limit: usize)
where
    ComplexFloat: From<T>,
{
    for x in signed_gen::<T>().get(gm, config).take(limit) {
        let y = ComplexFloat::from(x);
        println!("ComplexFloat::from({x}) = {y}");
    }
}

fn demo_complex_float_from_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: From<T>,
{
    for x in signed_gen::<T>().get(gm, config).take(limit) {
        let y = ComplexFloat::from(x);
        println!(
            "ComplexFloat::from({x}) = {:#x}",
            ComparableComplexFloatRef(&y)
        );
    }
}

fn benchmark_complex_float_from_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexFloat: From<T>,
{
    run_benchmark(
        "ComplexFloat::from(T)",
        BenchmarkType::Single,
        signed_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &signed_bit_bucketer(),
        &mut [("Malachite", &mut |x| {
            no_out!(ComplexFloat::from(x));
        })],
    );
}
