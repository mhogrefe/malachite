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
use malachite_float::test_util::bench::bucketers::{
    complex_big_exponent_float_complexity_bucketer,
    quintuple_1_complex_big_exponent_float_complexity_bucketer,
    triple_1_complex_big_exponent_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_part_precs_and_rms_gen_var_8,
    complex_big_exponent_float_part_precs_gen, complex_big_exponent_float_rms_gen_var_1,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_round_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_round_to_integer);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_round_to_integer_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_round_to_integer_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_round_to_integer_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_round_to_integer_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_round_to_integer_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_round_to_integer_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_round_to_integer_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_part_precs_and_rms_gen_var_8()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).round_to_integer_prec_round({prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_part_precs_and_rms_gen_var_8()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old:#x}).round_to_integer_prec_round({prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_part_precs_and_rms_gen_var_8()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.round_to_integer_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).round_to_integer_prec_round_ref({prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_part_precs_and_rms_gen_var_8()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.round_to_integer_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x:#x}).round_to_integer_prec_round_ref({prec_re}, {prec_im}, {rm_re}, \
{rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_round_to_integer_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.round_to_integer_prec_round(u64, u64, \
RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_part_precs_and_rms_gen_var_8().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.round_to_integer_prec_round(u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.round_to_integer_prec_round(prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).round_to_integer_prec_round_ref(u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.round_to_integer_prec_round_ref(prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_round_to_integer_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer_prec(prec_re, prec_im);
        println!(
            "({x_old}).round_to_integer_prec({prec_re}, {prec_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer_prec(prec_re, prec_im);
        println!(
            "({x_old:#x}).round_to_integer_prec({prec_re}, {prec_im}) = ({z:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.round_to_integer_prec_ref(prec_re, prec_im);
        println!(
            "(&{x}).round_to_integer_prec_ref({prec_re}, {prec_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.round_to_integer_prec_ref(prec_re, prec_im);
        println!(
            "(&{x:#x}).round_to_integer_prec_ref({prec_re}, {prec_im}) = ({z:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_round_to_integer_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.round_to_integer_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.round_to_integer_prec(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.round_to_integer_prec(prec_re, prec_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).round_to_integer_prec_ref(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.round_to_integer_prec_ref(prec_re, prec_im));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_round_to_integer_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_big_exponent_float_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer_round(rm_re, rm_im);
        println!(
            "({x_old}).round_to_integer_round({rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_big_exponent_float_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer_round(rm_re, rm_im);
        println!(
            "({x_old:#x}).round_to_integer_round({rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_big_exponent_float_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.round_to_integer_round_ref(rm_re, rm_im);
        println!(
            "(&{x}).round_to_integer_round_ref({rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_round_to_integer_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_big_exponent_float_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.round_to_integer_round_ref(rm_re, rm_im);
        println!(
            "(&{x:#x}).round_to_integer_round_ref({rm_re}, {rm_im}) = ({z:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_round_to_integer_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.round_to_integer_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.round_to_integer_round(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.round_to_integer_round(rm_re, rm_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).round_to_integer_round_ref(RoundingMode, \
RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.round_to_integer_round_ref(rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_round_to_integer(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer();
        println!("({x_old}).round_to_integer() = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_big_exponent_float_round_to_integer_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.round_to_integer();
        println!("({x_old:#x}).round_to_integer() = ({z:#x}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_big_exponent_float_round_to_integer_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.round_to_integer_ref();
        println!("(&{x}).round_to_integer_ref() = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_big_exponent_float_round_to_integer_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.round_to_integer_ref();
        println!("(&{x:#x}).round_to_integer_ref() = ({z:#x}, {o_re:?}, {o_im:?})");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_round_to_integer_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.round_to_integer()",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat.round_to_integer()", &mut |x| {
                no_out!(x.round_to_integer());
            }),
            (
                "(&ComplexBigExponentFloat).round_to_integer_ref()",
                &mut |x| {
                    no_out!(x.round_to_integer_ref());
                },
            ),
        ],
    );
}
