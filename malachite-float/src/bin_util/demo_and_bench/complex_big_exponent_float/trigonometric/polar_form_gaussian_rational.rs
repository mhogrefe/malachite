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
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::{
    quadruple_1_gaussian_rational_bit_bucketer, quintuple_1_gaussian_rational_bit_bucketer,
    sextuple_1_gaussian_rational_bit_bucketer, triple_1_gaussian_rational_bit_bucketer,
};
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_1, gaussian_rational_part_precs_and_rms_gen_var_2,
    gaussian_rational_part_precs_gen, gaussian_rational_period_part_precs_and_rms_gen,
    gaussian_rational_period_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_ref
    );
    register_demo!(runner, demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_ref_debug
    );

    register_bench!(runner, benchmark_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_polar_form_gaussian_rational_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_evaluation_strategy);
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round({x_old}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs}, {arg}, {o_abs:?}, \
{o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round({x_old}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs:#x}, {arg:#x}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(&{x}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs}, {arg}, {o_abs:?}, \
{o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(&{x}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs:#x}, {arg:#x}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_polar_form_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(GaussianRational, \
u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(\
                GaussianRational, \
u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
                            x, prec_abs, prec_arg, rm_abs, rm_arg
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(\
                &GaussianRational, \
u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
                            &x, prec_abs, prec_arg, rm_abs, rm_arg
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec(x, prec_abs, prec_arg);
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec({x_old}, \
{prec_abs}, {prec_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec(x, prec_abs, prec_arg);
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec({x_old}, \
{prec_abs}, {prec_arg}) = ({abs:#x}, {arg:#x}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&x, prec_abs, prec_arg);
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&{x}, \
{prec_abs}, {prec_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&x, prec_abs, prec_arg);
        println!(
            "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&{x}, \
{prec_abs}, {prec_arg}) = ({abs:#x}, {arg:#x}, {o_abs:?}, {o_arg:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_polar_form_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::polar_form_gaussian_rational_prec(GaussianRational, \
u64, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::polar_form_gaussian_rational_prec(GaussianRational, \
u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(ComplexBigExponentFloat::polar_form_gaussian_rational_prec(
                        x, prec_abs, prec_arg
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&GaussianRational, \
u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(
                            &x, prec_abs, prec_arg
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in
        gaussian_rational_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
                x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round({x_old}, \
{u}, {prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in
        gaussian_rational_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
                x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round({x_old}, \
{u}, {prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs:#x}, {arg:#x}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in
        gaussian_rational_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
                &x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(\
            &{x}, \
{u}, {prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in
        gaussian_rational_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
                &x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(\
            &{x}, \
{u}, {prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs:#x}, {arg:#x}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(\
        GaussianRational, \
u64, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_period_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(\
                GaussianRational, \
u64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, u, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(ComplexBigExponentFloat::
                        polar_form_with_period_gaussian_rational_prec_round(
                            x, u, prec_abs, prec_arg, rm_abs, rm_arg
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(\
                &GaussianRational, \
u64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, u, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(ComplexBigExponentFloat::
                        polar_form_with_period_gaussian_rational_prec_round_ref(
                            &x, u, prec_abs, prec_arg, rm_abs, rm_arg
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg) in gaussian_rational_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
                x, u, prec_abs, prec_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec({x_old}, \
{u}, {prec_abs}, {prec_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg) in gaussian_rational_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
                x, u, prec_abs, prec_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec({x_old}, \
{u}, {prec_abs}, {prec_arg}) = ({abs:#x}, {arg:#x}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg) in gaussian_rational_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
                &x, u, prec_abs, prec_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(&{x}, \
{u}, {prec_abs}, {prec_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg) in gaussian_rational_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
                &x, u, prec_abs, prec_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(&{x}, \
{u}, {prec_abs}, {prec_arg}) = ({abs:#x}, {arg:#x}, {o_abs:?}, {o_arg:?})"
        );
    }
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_polar_form_with_period_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(GaussianRational, \
u64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_period_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(\
                GaussianRational, \
u64, u64, u64)",
                &mut |(x, u, prec_abs, prec_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
                            x, u, prec_abs, prec_arg
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(\
                &GaussianRational, \
u64, u64, u64)",
                &mut |(x, u, prec_abs, prec_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
                            &x, u, prec_abs, prec_arg
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round({x_old}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs}, {arg}, {o_abs:?}, \
{o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round({x_old}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs:#x}, {arg:#x}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(&{x}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs}, {arg}, {o_abs:?}, \
{o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in gaussian_rational_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(&{x}, \
{prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) = ({abs:#x}, {arg:#x}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(GaussianRational, \
u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_part_precs_and_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(\
                GaussianRational, \
u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
                            x, prec_abs, prec_arg, rm_abs, rm_arg
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(\
                &GaussianRational, \
u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
                            &x, prec_abs, prec_arg, rm_abs, rm_arg
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(x, prec_abs, prec_arg);
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec({x_old}, \
{prec_abs}, {prec_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(x, prec_abs, prec_arg);
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec({x_old}, \
{prec_abs}, {prec_arg}) = ({abs:#x}, {arg:#x}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(
                &x, prec_abs, prec_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(&{x}, \
{prec_abs}, {prec_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(
                &x, prec_abs, prec_arg,
            );
        println!(
            "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(&{x}, \
{prec_abs}, {prec_arg}) = ({abs:#x}, {arg:#x}, {o_abs:?}, {o_arg:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_polar_form_pi_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(GaussianRational, \
u64, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(GaussianRational, \
u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(
                            x, prec_abs, prec_arg
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(\
                &GaussianRational, \
u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(
                        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(
                            &x, prec_abs, prec_arg
                        )
                    );
                },
            ),
        ],
    );
}
