// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::pair_1_complex_float_complexity_bucketer;
use malachite_float::test_util::generators::{
    complex_float_signed_pair_gen, complex_float_unsigned_pair_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_complex_float_partial_eq_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_partial_eq_unsigned_debug);
    register_unsigned_demos!(runner, demo_unsigned_partial_eq_complex_float);
    register_unsigned_demos!(runner, demo_unsigned_partial_eq_complex_float_debug);
    register_signed_demos!(runner, demo_complex_float_partial_eq_signed);
    register_signed_demos!(runner, demo_complex_float_partial_eq_signed_debug);
    register_signed_demos!(runner, demo_signed_partial_eq_complex_float);
    register_signed_demos!(runner, demo_signed_partial_eq_complex_float_debug);

    register_unsigned_benches!(runner, benchmark_complex_float_partial_eq_unsigned);
    register_unsigned_benches!(runner, benchmark_unsigned_partial_eq_complex_float);
    register_signed_benches!(runner, benchmark_complex_float_partial_eq_signed);
    register_signed_benches!(runner, benchmark_signed_partial_eq_complex_float);
}

fn demo_complex_float_partial_eq_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: PartialEq<T>,
{
    for (x, y) in complex_float_unsigned_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if x == y {
            println!("{x} = {y}");
        } else {
            println!("{x} ≠ {y}");
        }
    }
}

fn demo_complex_float_partial_eq_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: PartialEq<T>,
{
    for (x, y) in complex_float_unsigned_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if x == y {
            println!("{:#x} = {y}", ComparableComplexFloatRef(&x));
        } else {
            println!("{:#x} ≠ {y}", ComparableComplexFloatRef(&x));
        }
    }
}

fn demo_unsigned_partial_eq_complex_float<T: PrimitiveUnsigned + PartialEq<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_unsigned_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if y == x {
            println!("{y} = {x}");
        } else {
            println!("{y} ≠ {x}");
        }
    }
}

fn demo_unsigned_partial_eq_complex_float_debug<T: PrimitiveUnsigned + PartialEq<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_unsigned_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if y == x {
            println!("{y} = {:#x}", ComparableComplexFloatRef(&x));
        } else {
            println!("{y} ≠ {:#x}", ComparableComplexFloatRef(&x));
        }
    }
}

fn benchmark_complex_float_partial_eq_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexFloat: PartialEq<T>,
{
    run_benchmark(
        "ComplexFloat == T",
        BenchmarkType::Single,
        complex_float_unsigned_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x == y);
        })],
    );
}

fn benchmark_unsigned_partial_eq_complex_float<T: PrimitiveUnsigned + PartialEq<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "T == ComplexFloat",
        BenchmarkType::Single,
        complex_float_unsigned_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(y == x);
        })],
    );
}

fn demo_complex_float_partial_eq_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: PartialEq<T>,
{
    for (x, y) in complex_float_signed_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if x == y {
            println!("{x} = {y}");
        } else {
            println!("{x} ≠ {y}");
        }
    }
}

fn demo_complex_float_partial_eq_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexFloat: PartialEq<T>,
{
    for (x, y) in complex_float_signed_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if x == y {
            println!("{:#x} = {y}", ComparableComplexFloatRef(&x));
        } else {
            println!("{:#x} ≠ {y}", ComparableComplexFloatRef(&x));
        }
    }
}

fn demo_signed_partial_eq_complex_float<T: PrimitiveSigned + PartialEq<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_signed_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if y == x {
            println!("{y} = {x}");
        } else {
            println!("{y} ≠ {x}");
        }
    }
}

fn demo_signed_partial_eq_complex_float_debug<T: PrimitiveSigned + PartialEq<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_signed_pair_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        if y == x {
            println!("{y} = {:#x}", ComparableComplexFloatRef(&x));
        } else {
            println!("{y} ≠ {:#x}", ComparableComplexFloatRef(&x));
        }
    }
}

fn benchmark_complex_float_partial_eq_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexFloat: PartialEq<T>,
{
    run_benchmark(
        "ComplexFloat == T",
        BenchmarkType::Single,
        complex_float_signed_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(x == y);
        })],
    );
}

fn benchmark_signed_partial_eq_complex_float<T: PrimitiveSigned + PartialEq<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "T == ComplexFloat",
        BenchmarkType::Single,
        complex_float_signed_pair_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, y)| {
            no_out!(y == x);
        })],
    );
}
