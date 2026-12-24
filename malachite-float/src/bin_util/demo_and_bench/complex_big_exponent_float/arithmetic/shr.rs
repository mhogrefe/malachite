// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::ops::{Shr, ShrAssign};
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::*;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_signed_pair_gen_var_1,
    complex_big_exponent_float_unsigned_pair_gen_var_2,
};

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_complex_big_exponent_float_shr_unsigned);
    register_unsigned_demos!(runner, demo_complex_big_exponent_float_shr_unsigned_debug);
    register_unsigned_demos!(runner, demo_complex_big_exponent_float_shr_unsigned_ref);
    register_unsigned_demos!(
        runner,
        demo_complex_big_exponent_float_shr_unsigned_ref_debug
    );
    register_unsigned_demos!(runner, demo_complex_big_exponent_float_shr_assign_unsigned);
    register_unsigned_demos!(
        runner,
        demo_complex_big_exponent_float_shr_assign_unsigned_debug
    );
    register_signed_demos!(runner, demo_complex_big_exponent_float_shr_signed);
    register_signed_demos!(runner, demo_complex_big_exponent_float_shr_signed_debug);
    register_signed_demos!(runner, demo_complex_big_exponent_float_shr_signed_ref);
    register_signed_demos!(runner, demo_complex_big_exponent_float_shr_signed_ref_debug);
    register_signed_demos!(runner, demo_complex_big_exponent_float_shr_assign_signed);
    register_signed_demos!(
        runner,
        demo_complex_big_exponent_float_shr_assign_signed_debug
    );

    register_unsigned_benches!(
        runner,
        benchmark_complex_big_exponent_float_shr_unsigned_evaluation_strategy
    );
    register_unsigned_benches!(
        runner,
        benchmark_complex_big_exponent_float_shr_assign_unsigned
    );
    register_signed_benches!(
        runner,
        benchmark_complex_big_exponent_float_shr_signed_evaluation_strategy
    );
    register_signed_benches!(
        runner,
        benchmark_complex_big_exponent_float_shr_assign_signed
    );
}

fn demo_complex_big_exponent_float_shr_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_unsigned_pair_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y = x >> u;
        println!("({x_old}) >> {u} = {y}");
    }
}

fn demo_complex_big_exponent_float_shr_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_unsigned_pair_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y = x >> u;
        println!("({x_old:#x}) >> {u} = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_shr_unsigned_ref<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    for<'a> &'a ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_unsigned_pair_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let y = &x >> u;
        println!("&({x}) >> {u} = {y}");
    }
}

fn demo_complex_big_exponent_float_shr_unsigned_ref_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    for<'a> &'a ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_unsigned_pair_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let y = &x >> u;
        println!("&({x:#x}) >> {u} = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_shr_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: ShrAssign<T>,
{
    for (mut x, u) in complex_big_exponent_float_unsigned_pair_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x >>= u;
        println!("x := {x_old}; x >>= {u}; x = {x}");
    }
}

fn demo_complex_big_exponent_float_shr_assign_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: ShrAssign<T>,
{
    for (mut x, u) in complex_big_exponent_float_unsigned_pair_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x >>= u;
        println!("x := {x_old:#x}; x >>= {u}; x = {x:#x}");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_shr_unsigned_evaluation_strategy<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
    for<'a> &'a ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    run_benchmark(
        "ComplexBigExponentFloat >> T",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_pair_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat >> T", &mut |(x, u)| {
                no_out!(x >> u);
            }),
            ("&ComplexBigExponentFloat >> T", &mut |(x, u)| {
                no_out!(&x >> u);
            }),
        ],
    );
}

fn benchmark_complex_big_exponent_float_shr_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexBigExponentFloat: ShrAssign<T>,
{
    run_benchmark(
        "ComplexBigExponentFloat >>= T",
        BenchmarkType::Single,
        complex_big_exponent_float_unsigned_pair_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, u)| {
            no_out!(x >>= u);
        })],
    );
}

fn demo_complex_big_exponent_float_shr_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_signed_pair_gen_var_1::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y = x >> u;
        println!("({x_old}) >> {u} = {y}");
    }
}

fn demo_complex_big_exponent_float_shr_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_signed_pair_gen_var_1::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y = x >> u;
        println!("({x_old:#x}) >> {u} = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_shr_signed_ref<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    for<'a> &'a ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_signed_pair_gen_var_1::<T>()
        .get(gm, config)
        .take(limit)
    {
        let y = &x >> u;
        println!("&({x}) >> {u} = {y}");
    }
}

fn demo_complex_big_exponent_float_shr_signed_ref_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    for<'a> &'a ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    for (x, u) in complex_big_exponent_float_signed_pair_gen_var_1::<T>()
        .get(gm, config)
        .take(limit)
    {
        let y = &x >> u;
        println!("&({x:#x}) >> {u} = {y:#x}");
    }
}

fn demo_complex_big_exponent_float_shr_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: ShrAssign<T>,
{
    for (mut x, u) in complex_big_exponent_float_signed_pair_gen_var_1::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x >>= u;
        println!("x := {x_old}; x >>= {u}; x = {x}");
    }
}

fn demo_complex_big_exponent_float_shr_assign_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    ComplexBigExponentFloat: ShrAssign<T>,
{
    for (mut x, u) in complex_big_exponent_float_signed_pair_gen_var_1::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x >>= u;
        println!("x := {x_old:#x}; x >>= {u}; x = {x:#x}");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_shr_signed_evaluation_strategy<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
    for<'a> &'a ComplexBigExponentFloat: Shr<T, Output = ComplexBigExponentFloat>,
{
    run_benchmark(
        "ComplexBigExponentFloat >> T",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_signed_pair_gen_var_1::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat >> T", &mut |(x, u)| {
                no_out!(x >> u);
            }),
            ("&ComplexBigExponentFloat >> T", &mut |(x, u)| {
                no_out!(&x >> u);
            }),
        ],
    );
}

fn benchmark_complex_big_exponent_float_shr_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    ComplexBigExponentFloat: ShrAssign<T>,
{
    run_benchmark(
        "ComplexBigExponentFloat >>= T",
        BenchmarkType::Single,
        complex_big_exponent_float_signed_pair_gen_var_1::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, u)| {
            no_out!(x >>= u);
        })],
    );
}
