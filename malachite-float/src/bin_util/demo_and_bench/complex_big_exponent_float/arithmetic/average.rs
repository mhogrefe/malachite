// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Average, AverageAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    pair_complex_big_exponent_float_max_complexity_bucketer,
    quadruple_1_2_complex_big_exponent_float_max_complexity_bucketer,
    sextuple_1_2_complex_big_exponent_float_max_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_pair_gen_var_1,
    complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_pair_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_average);
    register_demo!(runner, demo_complex_big_exponent_float_average_debug);
    register_demo!(runner, demo_complex_big_exponent_float_average_val_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_val_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_ref_val);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_ref_val_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_ref_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_ref_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_assign);
    register_demo!(runner, demo_complex_big_exponent_float_average_assign_debug);
    register_demo!(runner, demo_complex_big_exponent_float_average_assign_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_assign_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_prec_round);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_assign_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_round_assign_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_prec);
    register_demo!(runner, demo_complex_big_exponent_float_average_prec_debug);
    register_demo!(runner, demo_complex_big_exponent_float_average_prec_val_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_val_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_prec_ref_val);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_ref_val_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_prec_ref_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_ref_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_average_prec_assign);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_assign_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_average_prec_assign_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_average_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_average_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_average_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_average_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_average_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_average_prec_assign_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_average(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x.average(y);
        println!("({x_old}).average({y_old}) = {z}");
    }
}

fn demo_complex_big_exponent_float_average_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x.average(y);
        println!("({x_old:#x}).average({y_old:#x}) = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_average_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.average(&y);
        println!("({x_old}).average(&{y}) = {z}");
    }
}

fn demo_complex_big_exponent_float_average_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.average(&y);
        println!("({x_old:#x}).average(&{y:#x}) = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_average_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = (&x).average(y);
        println!("(&{x}).average({y_old}) = {z}");
    }
}

fn demo_complex_big_exponent_float_average_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = (&x).average(y);
        println!("(&{x:#x}).average({y_old:#x}) = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_average_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).average(&y);
        println!("(&{x}).average(&{y}) = {z}");
    }
}

fn demo_complex_big_exponent_float_average_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).average(&y);
        println!("(&{x:#x}).average(&{y:#x}) = {z:#x}");
    }
}

fn demo_complex_big_exponent_float_average_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.average_assign(y);
        println!("x := {x_old}; x.average_assign({y_old}); x = {x}");
    }
}

fn demo_complex_big_exponent_float_average_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x.average_assign(y);
        println!("x := {x_old:#x}; x.average_assign({y_old:#x}); x = {x:#x}");
    }
}

fn demo_complex_big_exponent_float_average_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.average_assign(&y);
        println!("x := {x_old}; x.average_assign(&{y}); x = {x}");
    }
}

fn demo_complex_big_exponent_float_average_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y) in complex_big_exponent_float_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.average_assign(&y);
        println!("x := {x_old:#x}; x.average_assign(&{y:#x}); x = {x:#x}");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_average_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.average(ComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "ComplexBigExponentFloat.average(ComplexBigExponentFloat)",
                &mut |(x, y)| {
                    no_out!(x.average(y));
                },
            ),
            (
                "ComplexBigExponentFloat.average(&ComplexBigExponentFloat)",
                &mut |(x, y)| {
                    no_out!(x.average(&y));
                },
            ),
            (
                "(&ComplexBigExponentFloat).average(ComplexBigExponentFloat)",
                &mut |(x, y)| {
                    no_out!((&x).average(y));
                },
            ),
            (
                "(&ComplexBigExponentFloat).average(&ComplexBigExponentFloat)",
                &mut |(x, y)| {
                    no_out!((&x).average(&y));
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_average_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.average_assign(ComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "ComplexBigExponentFloat.average_assign(ComplexBigExponentFloat)",
                &mut |(mut x, y)| {
                    no_out!(x.average_assign(y));
                },
            ),
            (
                "ComplexBigExponentFloat.average_assign(&ComplexBigExponentFloat)",
                &mut |(mut x, y)| {
                    no_out!(x.average_assign(&y));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_average_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).average_prec_round({y_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) \
             = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old:#x}).average_prec_round({y_old:#x}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.average_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).average_prec_round_val_ref(&{y}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.average_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old:#x}).average_prec_round_val_ref(&{y:#x}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).average_prec_round_ref_val({y_old}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x:#x}).average_prec_round_ref_val({y_old:#x}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.average_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).average_prec_round_ref_ref(&{y}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = x.average_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x:#x}).average_prec_round_ref_ref(&{y:#x}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.average_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.average_prec_round_assign({y_old}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.average_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old:#x}; x.average_prec_round_assign({y_old:#x}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.average_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.average_prec_round_assign_ref(&{y}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.average_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old:#x}; x.average_prec_round_assign_ref(&{y:#x}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_average_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.average_prec_round(ComplexBigExponentFloat, u64, u64, \
         RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "(ComplexBigExponentFloat).average_prec_round(ComplexBigExponentFloat, u64, \
                 u64, RoundingMode, RoundingMode)",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.average_prec_round(y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(ComplexBigExponentFloat).average_prec_round_val_ref(&ComplexBigExponentFloat, \
                 u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.average_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).average_prec_round_ref_val(ComplexBigExponentFloat, \
                 u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.average_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).average_prec_round_ref_ref(&ComplexBigExponentFloat, \
                 u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.average_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_average_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.average_prec_round_assign(ComplexBigExponentFloat, \
         u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "ComplexBigExponentFloat.average_prec_round_assign(ComplexBigExponentFloat, \
                 u64, u64, RoundingMode, RoundingMode)",
                &mut |(mut x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.average_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "ComplexBigExponentFloat.average_prec_round_assign_ref(&ComplexBigExponentFloat, \
                 u64, u64, RoundingMode, RoundingMode)",
                &mut |(mut x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.average_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_average_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec(y, prec_re, prec_im);
        println!(
            "({x_old}).average_prec({y_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec(y, prec_re, prec_im);
        println!(
            "({x_old:#x}).average_prec({y_old:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
             {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.average_prec_val_ref(&y, prec_re, prec_im);
        println!(
            "({x_old}).average_prec_val_ref(&{y}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.average_prec_val_ref(&y, prec_re, prec_im);
        println!(
            "({x_old:#x}).average_prec_val_ref(&{y:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
             {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec_ref_val(y, prec_re, prec_im);
        println!(
            "(&{x}).average_prec_ref_val({y_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.average_prec_ref_val(y, prec_re, prec_im);
        println!(
            "(&{x:#x}).average_prec_ref_val({y_old:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
             {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.average_prec_ref_ref(&y, prec_re, prec_im);
        println!(
            "(&{x}).average_prec_ref_ref(&{y}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.average_prec_ref_ref(&y, prec_re, prec_im);
        println!(
            "(&{x:#x}).average_prec_ref_ref(&{y:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
             {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.average_prec_assign(y, prec_re, prec_im);
        println!(
            "x := {x_old}; x.average_prec_assign({y_old}, {prec_re}, {prec_im}) = \
             ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.average_prec_assign(y, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; x.average_prec_assign({y_old:#x}, {prec_re}, {prec_im}) = \
             ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.average_prec_assign_ref(&y, prec_re, prec_im);
        println!(
            "x := {x_old}; x.average_prec_assign_ref(&{y}, {prec_re}, {prec_im}) = \
             ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_big_exponent_float_average_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_big_exponent_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.average_prec_assign_ref(&y, prec_re, prec_im);
        println!(
            "x := {x_old:#x}; x.average_prec_assign_ref(&{y:#x}, {prec_re}, {prec_im}) = \
             ({o_re:?}, {o_im:?}); x = {x:#x}"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_average_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.average_prec(ComplexBigExponentFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "(ComplexBigExponentFloat).average_prec(ComplexBigExponentFloat, u64, u64)",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.average_prec(y, prec_re, prec_im));
                },
            ),
            (
                "(ComplexBigExponentFloat).average_prec_val_ref(&ComplexBigExponentFloat, u64, \
                 u64)",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.average_prec_val_ref(&y, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).average_prec_ref_val(ComplexBigExponentFloat, u64, \
                 u64)",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.average_prec_ref_val(y, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexBigExponentFloat).average_prec_ref_ref(&ComplexBigExponentFloat, u64, \
                 u64)",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.average_prec_ref_ref(&y, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_average_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.average_prec_assign(ComplexBigExponentFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_complex_big_exponent_float_max_complexity_bucketer("x", "y"),
        &mut [
            (
                "ComplexBigExponentFloat.average_prec_assign(ComplexBigExponentFloat, u64, u64)",
                &mut |(mut x, y, prec_re, prec_im)| {
                    no_out!(x.average_prec_assign(y, prec_re, prec_im));
                },
            ),
            (
                "ComplexBigExponentFloat.average_prec_assign_ref(&ComplexBigExponentFloat, u64, \
                 u64)",
                &mut |(mut x, y, prec_re, prec_im)| {
                    no_out!(x.average_prec_assign_ref(&y, prec_re, prec_im));
                },
            ),
        ],
    );
}
