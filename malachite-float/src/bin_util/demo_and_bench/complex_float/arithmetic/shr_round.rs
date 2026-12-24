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
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    quadruple_1_complex_float_complexity_bucketer, sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_signed_part_precs_and_rms_gen_var_2, complex_float_signed_part_precs_gen,
    complex_float_signed_rms_gen_var_2, complex_float_unsigned_part_precs_and_rms_gen_var_2,
    complex_float_unsigned_part_precs_gen, complex_float_unsigned_rms_gen_var_2,
};

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_complex_float_shr_round_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_round_unsigned_debug);
    register_unsigned_demos!(runner, demo_complex_float_shr_round_ref_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_round_ref_unsigned_debug);
    register_unsigned_demos!(runner, demo_complex_float_shr_round_assign_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_round_assign_unsigned_debug);
    register_signed_demos!(runner, demo_complex_float_shr_round_signed);
    register_signed_demos!(runner, demo_complex_float_shr_round_signed_debug);
    register_signed_demos!(runner, demo_complex_float_shr_round_ref_signed);
    register_signed_demos!(runner, demo_complex_float_shr_round_ref_signed_debug);
    register_signed_demos!(runner, demo_complex_float_shr_round_assign_signed);
    register_signed_demos!(runner, demo_complex_float_shr_round_assign_signed_debug);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_round_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_round_unsigned_debug);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_round_ref_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_round_ref_unsigned_debug);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_round_assign_unsigned);
    register_unsigned_demos!(
        runner,
        demo_complex_float_shr_prec_round_assign_unsigned_debug
    );
    register_signed_demos!(runner, demo_complex_float_shr_prec_round_signed);
    register_signed_demos!(runner, demo_complex_float_shr_prec_round_signed_debug);
    register_signed_demos!(runner, demo_complex_float_shr_prec_round_ref_signed);
    register_signed_demos!(runner, demo_complex_float_shr_prec_round_ref_signed_debug);
    register_signed_demos!(runner, demo_complex_float_shr_prec_round_assign_signed);
    register_signed_demos!(
        runner,
        demo_complex_float_shr_prec_round_assign_signed_debug
    );
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_unsigned_debug);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_ref_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_ref_unsigned_debug);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_assign_unsigned);
    register_unsigned_demos!(runner, demo_complex_float_shr_prec_assign_unsigned_debug);
    register_signed_demos!(runner, demo_complex_float_shr_prec_signed);
    register_signed_demos!(runner, demo_complex_float_shr_prec_signed_debug);
    register_signed_demos!(runner, demo_complex_float_shr_prec_ref_signed);
    register_signed_demos!(runner, demo_complex_float_shr_prec_ref_signed_debug);
    register_signed_demos!(runner, demo_complex_float_shr_prec_assign_signed);
    register_signed_demos!(runner, demo_complex_float_shr_prec_assign_signed_debug);

    register_unsigned_benches!(
        runner,
        benchmark_complex_float_shr_round_unsigned_evaluation_strategy
    );
    register_unsigned_benches!(runner, benchmark_complex_float_shr_round_assign_unsigned);
    register_signed_benches!(
        runner,
        benchmark_complex_float_shr_round_signed_evaluation_strategy
    );
    register_signed_benches!(runner, benchmark_complex_float_shr_round_assign_signed);
    register_unsigned_benches!(
        runner,
        benchmark_complex_float_shr_prec_round_unsigned_evaluation_strategy
    );
    register_unsigned_benches!(
        runner,
        benchmark_complex_float_shr_prec_round_assign_unsigned
    );
    register_signed_benches!(
        runner,
        benchmark_complex_float_shr_prec_round_signed_evaluation_strategy
    );
    register_signed_benches!(runner, benchmark_complex_float_shr_prec_round_assign_signed);
    register_unsigned_benches!(
        runner,
        benchmark_complex_float_shr_prec_unsigned_evaluation_strategy
    );
    register_unsigned_benches!(runner, benchmark_complex_float_shr_prec_assign_unsigned);
    register_signed_benches!(
        runner,
        benchmark_complex_float_shr_prec_signed_evaluation_strategy
    );
    register_signed_benches!(runner, benchmark_complex_float_shr_prec_assign_signed);
}

fn demo_complex_float_shr_round_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_unsigned_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_round(i, rm_re, rm_im);
        println!("({x_old}).shr_round({i}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_round_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_unsigned_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_round(i, rm_re, rm_im);
        println!(
            "({:#x}).shr_round({i}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_round_ref_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_unsigned_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_round_ref(i, rm_re, rm_im);
        println!("(&{x}).shr_round_ref({i}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_round_ref_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_unsigned_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_round_ref(i, rm_re, rm_im);
        println!(
            "(&{:#x}).shr_round_ref({i}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_round_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, rm_re, rm_im) in complex_float_unsigned_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_round_assign(i, rm_re, rm_im);
        println!(
            "x := {x_old}; x.shr_round_assign({i}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_shr_round_assign_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, rm_re, rm_im) in complex_float_unsigned_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_round_assign(i, rm_re, rm_im);
        println!(
            "x := {:#x}; x.shr_round_assign({i}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_round_unsigned_evaluation_strategy<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_round(T, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.shr_round(T, RoundingMode, RoundingMode)",
                &mut |(x, i, rm_re, rm_im)| {
                    no_out!(x.shr_round(i, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).shr_round_ref(T, RoundingMode, RoundingMode)",
                &mut |(x, i, rm_re, rm_im)| {
                    no_out!(x.shr_round_ref(i, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_round_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_round_assign(T, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_unsigned_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, i, rm_re, rm_im)| {
            no_out!(x.shr_round_assign(i, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_shr_round_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_signed_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_round(i, rm_re, rm_im);
        println!("({x_old}).shr_round({i}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_round_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_signed_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_round(i, rm_re, rm_im);
        println!(
            "({:#x}).shr_round({i}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_round_ref_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_signed_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_round_ref(i, rm_re, rm_im);
        println!("(&{x}).shr_round_ref({i}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_round_ref_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, rm_re, rm_im) in complex_float_signed_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_round_ref(i, rm_re, rm_im);
        println!(
            "(&{:#x}).shr_round_ref({i}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_round_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, rm_re, rm_im) in complex_float_signed_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_round_assign(i, rm_re, rm_im);
        println!(
            "x := {x_old}; x.shr_round_assign({i}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_shr_round_assign_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, rm_re, rm_im) in complex_float_signed_rms_gen_var_2::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_round_assign(i, rm_re, rm_im);
        println!(
            "x := {:#x}; x.shr_round_assign({i}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_round_signed_evaluation_strategy<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_round(T, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_signed_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.shr_round(T, RoundingMode, RoundingMode)",
                &mut |(x, i, rm_re, rm_im)| {
                    no_out!(x.shr_round(i, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).shr_round_ref(T, RoundingMode, RoundingMode)",
                &mut |(x, i, rm_re, rm_im)| {
                    no_out!(x.shr_round_ref(i, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_round_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_round_assign(T, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_signed_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, i, rm_re, rm_im)| {
            no_out!(x.shr_round_assign(i, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_shr_prec_round_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec_round(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).shr_prec_round({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_shr_prec_round_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec_round(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).shr_prec_round({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_round_ref_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).shr_prec_round_ref({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_shr_prec_round_ref_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).shr_prec_round_ref({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_round_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.shr_prec_round_assign({i}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_shr_prec_round_assign_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.shr_prec_round_assign({i}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_round_unsigned_evaluation_strategy<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec_round(T, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.shr_prec_round(T, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, i, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.shr_prec_round(i, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).shr_prec_round_ref(T, u64, u64, RoundingMode, \
                 RoundingMode)",
                &mut |(x, i, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_round_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec_round_assign(T, u64, u64, RoundingMode, \
         RoundingMode)",
        BenchmarkType::Single,
        complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            i,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_shr_prec_round_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec_round(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).shr_prec_round({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_shr_prec_round_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec_round(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).shr_prec_round({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_round_ref_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).shr_prec_round_ref({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_shr_prec_round_ref_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).shr_prec_round_ref({i}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_round_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.shr_prec_round_assign({i}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_shr_prec_round_assign_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im, rm_re, rm_im) in
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.shr_prec_round_assign({i}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_round_signed_evaluation_strategy<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec_round(T, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.shr_prec_round(T, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, i, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.shr_prec_round(i, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).shr_prec_round_ref(T, u64, u64, RoundingMode, \
                 RoundingMode)",
                &mut |(x, i, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_round_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec_round_assign(T, u64, u64, RoundingMode, \
         RoundingMode)",
        BenchmarkType::Single,
        complex_float_signed_part_precs_and_rms_gen_var_2::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            i,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_shr_prec_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_unsigned_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec(i, prec_re, prec_im);
        println!("({x_old}).shr_prec({i}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_prec_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_unsigned_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec(i, prec_re, prec_im);
        println!(
            "({:#x}).shr_prec({i}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_ref_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_unsigned_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_ref(i, prec_re, prec_im);
        println!("(&{x}).shr_prec_ref({i}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_prec_ref_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_unsigned_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_ref(i, prec_re, prec_im);
        println!(
            "(&{:#x}).shr_prec_ref({i}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im) in complex_float_unsigned_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_assign(i, prec_re, prec_im);
        println!(
            "x := {x_old}; x.shr_prec_assign({i}, {prec_re}, {prec_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_shr_prec_assign_unsigned_debug<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im) in complex_float_unsigned_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_assign(i, prec_re, prec_im);
        println!(
            "x := {:#x}; x.shr_prec_assign({i}, {prec_re}, {prec_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_unsigned_evaluation_strategy<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec(T, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_part_precs_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.shr_prec(T, u64, u64)", &mut |(
                x,
                i,
                prec_re,
                prec_im,
            )| {
                no_out!(x.shr_prec(i, prec_re, prec_im));
            }),
            (
                "(&ComplexFloat).shr_prec_ref(T, u64, u64)",
                &mut |(x, i, prec_re, prec_im)| {
                    no_out!(x.shr_prec_ref(i, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_assign_unsigned<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec_assign(T, u64, u64)",
        BenchmarkType::Single,
        complex_float_unsigned_part_precs_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, i, prec_re, prec_im)| {
            no_out!(x.shr_prec_assign(i, prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_shr_prec_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_signed_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec(i, prec_re, prec_im);
        println!("({x_old}).shr_prec({i}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_prec_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_signed_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.shr_prec(i, prec_re, prec_im);
        println!(
            "({:#x}).shr_prec({i}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_ref_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_signed_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_ref(i, prec_re, prec_im);
        println!("(&{x}).shr_prec_ref({i}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_shr_prec_ref_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, i, prec_re, prec_im) in complex_float_signed_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.shr_prec_ref(i, prec_re, prec_im);
        println!(
            "(&{:#x}).shr_prec_ref({i}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_shr_prec_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im) in complex_float_signed_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_assign(i, prec_re, prec_im);
        println!(
            "x := {x_old}; x.shr_prec_assign({i}, {prec_re}, {prec_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_shr_prec_assign_signed_debug<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, i, prec_re, prec_im) in complex_float_signed_part_precs_gen::<T>()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.shr_prec_assign(i, prec_re, prec_im);
        println!(
            "x := {:#x}; x.shr_prec_assign({i}, {prec_re}, {prec_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_signed_evaluation_strategy<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec(T, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_signed_part_precs_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.shr_prec(T, u64, u64)", &mut |(
                x,
                i,
                prec_re,
                prec_im,
            )| {
                no_out!(x.shr_prec(i, prec_re, prec_im));
            }),
            (
                "(&ComplexFloat).shr_prec_ref(T, u64, u64)",
                &mut |(x, i, prec_re, prec_im)| {
                    no_out!(x.shr_prec_ref(i, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_shr_prec_assign_signed<T: PrimitiveSigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.shr_prec_assign(T, u64, u64)",
        BenchmarkType::Single,
        complex_float_signed_part_precs_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, i, prec_re, prec_im)| {
            no_out!(x.shr_prec_assign(i, prec_re, prec_im));
        })],
    );
}
