// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::NaN;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::{
    quintuple_1_complex_big_exponent_float_complexity_bucketer,
    triple_1_complex_big_exponent_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_gen_var_2,
    complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_sinh_cosh_prec_round);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_round_assign_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_sinh_cosh_prec);
    register_demo!(runner, demo_complex_big_exponent_float_sinh_cosh_prec_debug);
    register_demo!(runner, demo_complex_big_exponent_float_sinh_cosh_prec_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_sinh_cosh_prec_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_sinh_cosh_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_sinh_cosh_prec_round_assign
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_sinh_cosh_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_sinh_cosh_prec_assign
    );
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).sinh_cosh_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({sinh}, \
            {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old:#x}).sinh_cosh_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {sinh:#x}, {cosh:#x}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x}).sinh_cosh_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({sinh}, \
            {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x:#x}).sinh_cosh_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {sinh:#x}, {cosh:#x}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexBigExponentFloat::NAN;
        let (os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_assign(&mut cosh, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.sinh_cosh_prec_round_assign(&mut cosh, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({os_sinh:?}, {os_cosh:?}); x = {x}, cosh = {cosh}"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexBigExponentFloat::NAN;
        let (os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_assign(&mut cosh, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old:#x}; x.sinh_cosh_prec_round_assign(&mut cosh, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({os_sinh:?}, {os_cosh:?}); x = {x:#x}, cosh = {cosh:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_sinh_cosh_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.sinh_cosh_prec_round(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.sinh_cosh_prec_round(u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).sinh_cosh_prec_round_ref(u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_sinh_cosh_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.sinh_cosh_prec_round_assign(&mut ComplexBigExponentFloat, u64, \
        u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            let mut cosh = ComplexBigExponentFloat::NAN;
            no_out!(x.sinh_cosh_prec_round_assign(&mut cosh, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_big_exponent_float_sinh_cosh_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec(prec_re, prec_im);
        println!(
            "({x_old}).sinh_cosh_prec({prec_re}, {prec_im}) = ({sinh}, {cosh}, {os_sinh:?}, \
            {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec(prec_re, prec_im);
        println!(
            "({x_old:#x}).sinh_cosh_prec({prec_re}, {prec_im}) = ({sinh:#x}, {cosh:#x}, \
            {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(prec_re, prec_im);
        println!(
            "({x}).sinh_cosh_prec_ref({prec_re}, {prec_im}) = ({sinh}, {cosh}, {os_sinh:?}, \
            {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(prec_re, prec_im);
        println!(
            "({x:#x}).sinh_cosh_prec_ref({prec_re}, {prec_im}) = ({sinh:#x}, {cosh:#x}, \
            {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexBigExponentFloat::NAN;
        let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, prec_re, prec_im);
        println!(
            "x := {x_old}; x.sinh_cosh_prec_assign(&mut cosh, {prec_re}, {prec_im}) = (\
            {os_sinh:?}, {os_cosh:?}); x = {x}, cosh = {cosh}"
        );
    }
}

fn demo_complex_big_exponent_float_sinh_cosh_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexBigExponentFloat::NAN;
        let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; x.sinh_cosh_prec_assign(&mut cosh, {prec_re}, {prec_im}) = (\
            {os_sinh:?}, {os_cosh:?}); x = {x:#x}, cosh = {cosh:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_sinh_cosh_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.sinh_cosh_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_part_precs_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.sinh_cosh_prec(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.sinh_cosh_prec(prec_re, prec_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).sinh_cosh_prec_ref(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.sinh_cosh_prec_ref(prec_re, prec_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_sinh_cosh_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.sinh_cosh_prec_assign(&mut ComplexBigExponentFloat, u64, u64)",
        BenchmarkType::Single,
        complex_big_exponent_float_part_precs_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, prec_re, prec_im)| {
            let mut cosh = ComplexBigExponentFloat::NAN;
            no_out!(x.sinh_cosh_prec_assign(&mut cosh, prec_re, prec_im));
        })],
    );
}
