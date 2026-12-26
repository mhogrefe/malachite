// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, quintuple_1_complex_float_complexity_bucketer,
    septuple_1_complex_float_complexity_bucketer, triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_9, complex_float_part_precs_gen,
    complex_float_part_precs_pair_and_rms_gen_var_1, complex_float_part_precs_pair_gen,
    complex_float_rms_gen_var_8,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_fractional_part_prec_round);
    register_demo!(runner, demo_complex_float_fractional_part_prec_round_debug);
    register_demo!(runner, demo_complex_float_fractional_part_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_float_fractional_part_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_fractional_part_prec);
    register_demo!(runner, demo_complex_float_fractional_part_prec_debug);
    register_demo!(runner, demo_complex_float_fractional_part_prec_ref);
    register_demo!(runner, demo_complex_float_fractional_part_prec_ref_debug);
    register_demo!(runner, demo_complex_float_fractional_part_round);
    register_demo!(runner, demo_complex_float_fractional_part_round_debug);
    register_demo!(runner, demo_complex_float_fractional_part_round_ref);
    register_demo!(runner, demo_complex_float_fractional_part_round_ref_debug);
    register_demo!(runner, demo_complex_float_fractional_part);
    register_demo!(runner, demo_complex_float_fractional_part_debug);
    register_demo!(runner, demo_complex_float_fractional_part_ref);
    register_demo!(runner, demo_complex_float_fractional_part_ref_debug);
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_integer_and_fractional_parts_prec);
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_round
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_integer_and_fractional_parts);
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_debug
    );
    register_demo!(runner, demo_complex_float_integer_and_fractional_parts_ref);
    register_demo!(
        runner,
        demo_complex_float_integer_and_fractional_parts_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_fractional_part_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_fractional_part_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_fractional_part_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_fractional_part_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_integer_and_fractional_parts_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_integer_and_fractional_parts_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_integer_and_fractional_parts_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_integer_and_fractional_parts_evaluation_strategy
    );
}

fn demo_complex_float_fractional_part_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_9()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).fractional_part_prec_round({prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_fractional_part_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_9()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).fractional_part_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) \
= ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_fractional_part_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_9()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.fractional_part_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).fractional_part_prec_round_ref({prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_fractional_part_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_9()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.fractional_part_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).fractional_part_prec_round_ref({prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_fractional_part_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.fractional_part_prec_round(u64, u64, RoundingMode, \
RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_and_rms_gen_var_9().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.fractional_part_prec_round(u64, u64, RoundingMode, \
RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.fractional_part_prec_round(prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).fractional_part_prec_round_ref(u64, u64, RoundingMode, \
RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.fractional_part_prec_round_ref(prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_fractional_part_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part_prec(prec_re, prec_im);
        println!(
            "({x_old}).fractional_part_prec({prec_re}, {prec_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_fractional_part_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part_prec(prec_re, prec_im);
        println!(
            "({:#x}).fractional_part_prec({prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_fractional_part_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.fractional_part_prec_ref(prec_re, prec_im);
        println!(
            "(&{x}).fractional_part_prec_ref({prec_re}, {prec_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_fractional_part_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.fractional_part_prec_ref(prec_re, prec_im);
        println!(
            "(&{:#x}).fractional_part_prec_ref({prec_re}, {prec_im}) = ({:#x}, \
{o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_fractional_part_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.fractional_part_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.fractional_part_prec(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.fractional_part_prec(prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).fractional_part_prec_ref(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.fractional_part_prec_ref(prec_re, prec_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_fractional_part_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part_round(rm_re, rm_im);
        println!(
            "({x_old}).fractional_part_round({rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_fractional_part_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part_round(rm_re, rm_im);
        println!(
            "({:#x}).fractional_part_round({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_fractional_part_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.fractional_part_round_ref(rm_re, rm_im);
        println!(
            "(&{x}).fractional_part_round_ref({rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_float_fractional_part_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.fractional_part_round_ref(rm_re, rm_im);
        println!(
            "(&{:#x}).fractional_part_round_ref({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
{o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_fractional_part_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.fractional_part_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rms_gen_var_8().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.fractional_part_round(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.fractional_part_round(rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).fractional_part_round_ref(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.fractional_part_round_ref(rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_fractional_part(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part();
        println!("({x_old}).fractional_part() = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_fractional_part_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.fractional_part();
        println!(
            "({:#x}).fractional_part() = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_fractional_part_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.fractional_part_ref();
        println!("(&{x}).fractional_part_ref() = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_fractional_part_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.fractional_part_ref();
        println!(
            "(&{:#x}).fractional_part_ref() = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_fractional_part_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.fractional_part()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.fractional_part()", &mut |x| {
                no_out!(x.fractional_part());
            }),
            ("(&ComplexFloat).fractional_part_ref()", &mut |x| {
                no_out!(x.fractional_part_ref());
            }),
        ],
    );
}

fn demo_complex_float_integer_and_fractional_parts_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im) in
        complex_float_part_precs_pair_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts_prec_round(
            iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).integer_and_fractional_parts_prec_round({iprec_re}, {iprec_im}, \
{fprec_re}, {fprec_im}, {rm_re}, {rm_im}) = (({i}, {io_re:?}, {io_im:?}), \
({f}, {fo_re:?}, {fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im) in
        complex_float_part_precs_pair_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts_prec_round(
            iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
        );
        println!(
            "({:#x}).integer_and_fractional_parts_prec_round({iprec_re}, {iprec_im}, \
{fprec_re}, {fprec_im}, {rm_re}, {rm_im}) = (({:#x}, {io_re:?}, \
{io_im:?}), ({:#x}, {fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im) in
        complex_float_part_precs_pair_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts_prec_round_ref(
            iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
        );
        println!(
            "(&{x}).integer_and_fractional_parts_prec_round_ref({iprec_re}, {iprec_im}, \
{fprec_re}, {fprec_im}, {rm_re}, {rm_im}) = (({i}, {io_re:?}, {io_im:?}), \
({f}, {fo_re:?}, {fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im) in
        complex_float_part_precs_pair_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts_prec_round_ref(
            iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
        );
        println!(
            "(&{:#x}).integer_and_fractional_parts_prec_round_ref({iprec_re}, \
{iprec_im}, {fprec_re}, {fprec_im}, {rm_re}, {rm_im}) = (({:#x}, \
{io_re:?}, {io_im:?}), ({:#x}, {fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_integer_and_fractional_parts_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.integer_and_fractional_parts_prec_round(u64, u64, u64, u64, \
RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_pair_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &septuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.integer_and_fractional_parts_prec_round(u64, u64, u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im)| {
                    no_out!(x.integer_and_fractional_parts_prec_round(
                        iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).integer_and_fractional_parts_prec_round_ref(u64, u64, u64, \
u64, RoundingMode, RoundingMode)",
                &mut |(x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im)| {
                    no_out!(x.integer_and_fractional_parts_prec_round_ref(
                        iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_integer_and_fractional_parts_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im) in complex_float_part_precs_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_prec(iprec_re, iprec_im, fprec_re, fprec_im);
        println!(
            "({x_old}).integer_and_fractional_parts_prec({iprec_re}, {iprec_im}, \
{fprec_re}, {fprec_im}) = (({i}, {io_re:?}, {io_im:?}), ({f}, {fo_re:?}, \
{fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im) in complex_float_part_precs_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_prec(iprec_re, iprec_im, fprec_re, fprec_im);
        println!(
            "({:#x}).integer_and_fractional_parts_prec({iprec_re}, {iprec_im}, \
{fprec_re}, {fprec_im}) = (({:#x}, {io_re:?}, {io_im:?}), ({:#x}, \
{fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im) in complex_float_part_precs_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_prec_ref(iprec_re, iprec_im, fprec_re, fprec_im);
        println!(
            "(&{x}).integer_and_fractional_parts_prec_ref({iprec_re}, {iprec_im}, \
{fprec_re}, {fprec_im}) = (({i}, {io_re:?}, {io_im:?}), ({f}, {fo_re:?}, \
{fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, iprec_re, iprec_im, fprec_re, fprec_im) in complex_float_part_precs_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_prec_ref(iprec_re, iprec_im, fprec_re, fprec_im);
        println!(
            "(&{:#x}).integer_and_fractional_parts_prec_ref({iprec_re}, {iprec_im}, \
{fprec_re}, {fprec_im}) = (({:#x}, {io_re:?}, {io_im:?}), ({:#x}, \
{fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_integer_and_fractional_parts_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.integer_and_fractional_parts_prec(u64, u64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.integer_and_fractional_parts_prec(u64, u64, u64, u64)",
                &mut |(x, iprec_re, iprec_im, fprec_re, fprec_im)| {
                    no_out!(
                        x.integer_and_fractional_parts_prec(iprec_re, iprec_im, fprec_re, fprec_im)
                    );
                },
            ),
            (
                "(&ComplexFloat).integer_and_fractional_parts_prec_ref(u64, u64, u64, u64)",
                &mut |(x, iprec_re, iprec_im, fprec_re, fprec_im)| {
                    no_out!(x.integer_and_fractional_parts_prec_ref(
                        iprec_re, iprec_im, fprec_re, fprec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_integer_and_fractional_parts_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_round(rm_re, rm_im);
        println!(
            "({x_old}).integer_and_fractional_parts_round({rm_re}, {rm_im}) = (({i}, \
{io_re:?}, {io_im:?}), ({f}, {fo_re:?}, {fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_round(rm_re, rm_im);
        println!(
            "({:#x}).integer_and_fractional_parts_round({rm_re}, {rm_im}) = (({:#x}, \
{io_re:?}, {io_im:?}), ({:#x}, {fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_round_ref(rm_re, rm_im);
        println!(
            "(&{x}).integer_and_fractional_parts_round_ref({rm_re}, {rm_im}) = (({i}, \
{io_re:?}, {io_im:?}), ({f}, {fo_re:?}, {fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_8().get(gm, config).take(limit) {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) =
            x.integer_and_fractional_parts_round_ref(rm_re, rm_im);
        println!(
            "(&{:#x}).integer_and_fractional_parts_round_ref({rm_re}, {rm_im}) = \
(({:#x}, {io_re:?}, {io_im:?}), ({:#x}, {fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_integer_and_fractional_parts_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.integer_and_fractional_parts_round(RoundingMode, \
RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rms_gen_var_8().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.integer_and_fractional_parts_round(RoundingMode, \
RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.integer_and_fractional_parts_round(rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).integer_and_fractional_parts_round_ref(RoundingMode, \
RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.integer_and_fractional_parts_round_ref(rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_integer_and_fractional_parts(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts();
        println!(
            "({x_old}).integer_and_fractional_parts() = (({i}, {io_re:?}, {io_im:?}), \
({f}, {fo_re:?}, {fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts();
        println!(
            "({:#x}).integer_and_fractional_parts() = (({:#x}, {io_re:?}, {io_im:?}), \
({:#x}, {fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts_ref();
        println!(
            "(&{x}).integer_and_fractional_parts_ref() = (({i}, {io_re:?}, {io_im:?}), \
({f}, {fo_re:?}, {fo_im:?}))"
        );
    }
}

fn demo_complex_float_integer_and_fractional_parts_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts_ref();
        println!(
            "(&{:#x}).integer_and_fractional_parts_ref() = (({:#x}, {io_re:?}, \
{io_im:?}), ({:#x}, {fo_re:?}, {fo_im:?}))",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&i),
            ComparableComplexFloatRef(&f)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_integer_and_fractional_parts_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.integer_and_fractional_parts()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.integer_and_fractional_parts()", &mut |x| {
                no_out!(x.integer_and_fractional_parts());
            }),
            (
                "(&ComplexFloat).integer_and_fractional_parts_ref()",
                &mut |x| {
                    no_out!(x.integer_and_fractional_parts_ref());
                },
            ),
        ],
    );
}
