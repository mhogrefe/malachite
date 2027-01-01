// Copyright © 2027 Mikhail Hogrefe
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
    quadruple_1_complex_big_exponent_float_complexity_bucketer,
    sextuple_1_complex_big_exponent_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_big_exponent_float_base_part_precs_gen,
    complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_assign
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_assign
    );
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen(
        )
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old}).log_base_big_exponent_float_base_1_plus_x_prec_round(&{base}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen(
        )
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "({x_old:#x}).log_base_big_exponent_float_base_1_plus_x_prec_round(&{base:#x}, \
            {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen(
        )
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{x}).log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&{base}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen(
        )
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "(&{x:#x}).log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&{base:#x}, \
            {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen(
        )
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old}; x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(&{base}, \
            {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen(
        )
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "x := {x_old:#x}; x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(\
            &{base:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.log_base_big_exponent_float_base_1_plus_x_prec_round(\
        &BigExponentFloat, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.log_base_big_exponent_float_base_1_plus_x_prec_round(\
                &BigExponentFloat, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, base, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.log_base_big_exponent_float_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(\
                &ComplexBigExponentFloat).log_base_big_exponent_float_base_1_plus_x_prec_round_ref(\
                &BigExponentFloat, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, base, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im)
                    );
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(\
        &BigExponentFloat, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            base,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.log_base_big_exponent_float_base_1_plus_x_prec(&base, prec_re, prec_im);
        println!(
            "({x_old}).log_base_big_exponent_float_base_1_plus_x_prec(&{base}, {prec_re}, \
            {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.log_base_big_exponent_float_base_1_plus_x_prec(&base, prec_re, prec_im);
        println!(
            "({x_old:#x}).log_base_big_exponent_float_base_1_plus_x_prec(&{base:#x}, {prec_re}, \
            {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
        println!(
            "(&{x}).log_base_big_exponent_float_base_1_plus_x_prec_ref(&{base}, {prec_re}, \
            {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
        println!(
            "(&{x:#x}).log_base_big_exponent_float_base_1_plus_x_prec_ref(&{base:#x}, {prec_re}, \
            {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im) in
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
        println!(
            "x := {x_old}; x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&{base}, \
            {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im) in
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&{base:#x}, \
            {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.log_base_big_exponent_float_base_1_plus_x_prec(&BigExponentFloat, \
        u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.log_base_big_exponent_float_base_1_plus_x_prec(\
                &BigExponentFloat, u64, u64)",
                &mut |(x, base, prec_re, prec_im)| {
                    no_out!(
                        x.log_base_big_exponent_float_base_1_plus_x_prec(&base, prec_re, prec_im)
                    );
                },
            ),
            (
                "(&ComplexBigExponentFloat).log_base_big_exponent_float_base_1_plus_x_prec_ref(\
                &BigExponentFloat, u64, u64)",
                &mut |(x, base, prec_re, prec_im)| {
                    no_out!(x.log_base_big_exponent_float_base_1_plus_x_prec_ref(
                        &base, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.log_base_big_exponent_float_base_1_plus_x_prec_assign(\
        &BigExponentFloat, u64, u64)",
        BenchmarkType::Single,
        complex_big_exponent_float_big_exponent_float_base_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, base, prec_re, prec_im)| {
            no_out!(
                x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im)
            );
        })],
    );
}
