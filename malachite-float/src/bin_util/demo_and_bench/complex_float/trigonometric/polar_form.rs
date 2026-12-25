// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::trigonometric::traits::PolarForm;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    quintuple_1_complex_float_complexity_bucketer, sextuple_1_complex_float_complexity_bucketer,
    triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_3,
    complex_float_part_precs_and_rms_gen_var_4, complex_float_part_precs_gen,
    complex_float_period_part_precs_and_rms_gen, complex_float_period_part_precs_gen,
    complex_float_period_rms_gen, complex_float_rms_gen_var_3, complex_float_rms_gen_var_4,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_polar_form);
    register_demo!(runner, demo_complex_float_polar_form_debug);
    register_demo!(runner, demo_complex_float_polar_form_ref);
    register_demo!(runner, demo_complex_float_polar_form_ref_debug);
    register_demo!(runner, demo_complex_float_polar_form_prec_round);
    register_demo!(runner, demo_complex_float_polar_form_prec_round_debug);
    register_demo!(runner, demo_complex_float_polar_form_prec_round_ref);
    register_demo!(runner, demo_complex_float_polar_form_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_polar_form_prec);
    register_demo!(runner, demo_complex_float_polar_form_prec_debug);
    register_demo!(runner, demo_complex_float_polar_form_prec_ref);
    register_demo!(runner, demo_complex_float_polar_form_prec_ref_debug);
    register_demo!(runner, demo_complex_float_polar_form_round);
    register_demo!(runner, demo_complex_float_polar_form_round_debug);
    register_demo!(runner, demo_complex_float_polar_form_round_ref);
    register_demo!(runner, demo_complex_float_polar_form_round_ref_debug);
    register_demo!(runner, demo_complex_float_polar_form_with_period_prec_round);
    register_demo!(
        runner,
        demo_complex_float_polar_form_with_period_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_polar_form_with_period_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_polar_form_with_period_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_polar_form_with_period_prec);
    register_demo!(runner, demo_complex_float_polar_form_with_period_prec_debug);
    register_demo!(runner, demo_complex_float_polar_form_with_period_prec_ref);
    register_demo!(
        runner,
        demo_complex_float_polar_form_with_period_prec_ref_debug
    );
    register_demo!(runner, demo_complex_float_polar_form_with_period_round);
    register_demo!(
        runner,
        demo_complex_float_polar_form_with_period_round_debug
    );
    register_demo!(runner, demo_complex_float_polar_form_with_period_round_ref);
    register_demo!(
        runner,
        demo_complex_float_polar_form_with_period_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_polar_form_pi_prec_round);
    register_demo!(runner, demo_complex_float_polar_form_pi_prec_round_debug);
    register_demo!(runner, demo_complex_float_polar_form_pi_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_float_polar_form_pi_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_polar_form_pi_prec);
    register_demo!(runner, demo_complex_float_polar_form_pi_prec_debug);
    register_demo!(runner, demo_complex_float_polar_form_pi_prec_ref);
    register_demo!(runner, demo_complex_float_polar_form_pi_prec_ref_debug);
    register_demo!(runner, demo_complex_float_polar_form_pi_round);
    register_demo!(runner, demo_complex_float_polar_form_pi_round_debug);
    register_demo!(runner, demo_complex_float_polar_form_pi_round_ref);
    register_demo!(runner, demo_complex_float_polar_form_pi_round_ref_debug);

    register_bench!(
        runner,
        benchmark_complex_float_polar_form_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_with_period_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_with_period_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_with_period_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_pi_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_pi_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_polar_form_pi_round_evaluation_strategy
    );
}

fn demo_complex_float_polar_form(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg) = x.polar_form();
        println!("({x_old}).polar_form() = ({abs}, {arg})");
    }
}

fn demo_complex_float_polar_form_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg) = x.polar_form();
        println!(
            "({:#x}).polar_form() = ({:#x}, {:#x})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let (abs, arg) = (&x).polar_form();
        println!("(&{x}).polar_form() = ({abs}, {arg})");
    }
}

fn demo_complex_float_polar_form_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let (abs, arg) = (&x).polar_form();
        println!(
            "(&{:#x}).polar_form() = ({:#x}, {:#x})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.polar_form()", &mut |x| {
                no_out!(x.polar_form());
            }),
            ("(&ComplexFloat).polar_form()", &mut |x| {
                no_out!((&x).polar_form());
            }),
        ],
    );
}

fn demo_complex_float_polar_form_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "({x_old}).polar_form_prec_round({prec_abs}, {prec_arg}, {rm_abs}, \
{rm_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "({:#x}).polar_form_prec_round({prec_abs}, {prec_arg}, {rm_abs}, {rm_arg}) \
= ({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "(&{x}).polar_form_prec_round_ref({prec_abs}, {prec_arg}, {rm_abs}, \
{rm_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "(&{:#x}).polar_form_prec_round_ref({prec_abs}, {prec_arg}, {rm_abs}, \
{rm_arg}) = ({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_prec_round(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_and_rms_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_prec_round(u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_prec_round(prec_abs, prec_arg, rm_abs, rm_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_prec_round_ref(u64, u64, RoundingMode, \
RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec(prec_abs, prec_arg);
        println!(
            "({x_old}).polar_form_prec({prec_abs}, {prec_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec(prec_abs, prec_arg);
        println!(
            "({:#x}).polar_form_prec({prec_abs}, {prec_arg}) = ({:#x}, {:#x}, \
{o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec_ref(prec_abs, prec_arg);
        println!(
            "(&{x}).polar_form_prec_ref({prec_abs}, {prec_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec_ref(prec_abs, prec_arg);
        println!(
            "(&{:#x}).polar_form_prec_ref({prec_abs}, {prec_arg}) = ({:#x}, {:#x}, \
{o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_prec(u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(x.polar_form_prec(prec_abs, prec_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_prec_ref(u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(x.polar_form_prec_ref(prec_abs, prec_arg));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_3().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_round(rm_abs, rm_arg);
        println!(
            "({x_old}).polar_form_round({rm_abs}, {rm_arg}) = ({abs}, {arg}, {o_abs:?}, \
{o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_3().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_round(rm_abs, rm_arg);
        println!(
            "({:#x}).polar_form_round({rm_abs}, {rm_arg}) = ({:#x}, {:#x}, {o_abs:?}, \
{o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_3().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_round_ref(rm_abs, rm_arg);
        println!(
            "(&{x}).polar_form_round_ref({rm_abs}, {rm_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_3().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_round_ref(rm_abs, rm_arg);
        println!(
            "(&{:#x}).polar_form_round_ref({rm_abs}, {rm_arg}) = ({:#x}, {:#x}, \
{o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rms_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_round(RoundingMode, RoundingMode)",
                &mut |(x, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_round(rm_abs, rm_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_round_ref(RoundingMode, RoundingMode)",
                &mut |(x, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_round_ref(rm_abs, rm_arg));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_with_period_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "({x_old}).polar_form_with_period_prec_round({u}, {prec_abs}, {prec_arg}, \
{rm_abs}, {rm_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_with_period_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "({:#x}).polar_form_with_period_prec_round({u}, {prec_abs}, {prec_arg}, \
{rm_abs}, {rm_arg}) = ({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_with_period_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "(&{x}).polar_form_with_period_prec_round_ref({u}, {prec_abs}, {prec_arg}, \
{rm_abs}, {rm_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_with_period_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "(&{:#x}).polar_form_with_period_prec_round_ref({u}, {prec_abs}, \
{prec_arg}, {rm_abs}, {rm_arg}) = ({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_with_period_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_with_period_prec_round(u64, u64, u64, \
RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_period_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_with_period_prec_round(u64, u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(x, u, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(
                        x.polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, rm_arg)
                    );
                },
            ),
            (
                "(&ComplexFloat).polar_form_with_period_prec_round_ref(u64, u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(x, u, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_with_period_prec_round_ref(
                        u, prec_abs, prec_arg, rm_abs, rm_arg
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_with_period_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec_abs, prec_arg) in complex_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_prec(u, prec_abs, prec_arg);
        println!(
            "({x_old}).polar_form_with_period_prec({u}, {prec_abs}, {prec_arg}) = \
({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_with_period_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg) in complex_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_prec(u, prec_abs, prec_arg);
        println!(
            "({:#x}).polar_form_with_period_prec({u}, {prec_abs}, {prec_arg}) = ({:#x}, \
{:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_with_period_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg) in complex_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_prec_ref(u, prec_abs, prec_arg);
        println!(
            "(&{x}).polar_form_with_period_prec_ref({u}, {prec_abs}, {prec_arg}) = \
({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_with_period_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_abs, prec_arg) in complex_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_prec_ref(u, prec_abs, prec_arg);
        println!(
            "(&{:#x}).polar_form_with_period_prec_ref({u}, {prec_abs}, {prec_arg}) = \
({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_with_period_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_with_period_prec(u64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_period_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_with_period_prec(u64, u64, u64)",
                &mut |(x, u, prec_abs, prec_arg)| {
                    no_out!(x.polar_form_with_period_prec(u, prec_abs, prec_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_with_period_prec_ref(u64, u64, u64)",
                &mut |(x, u, prec_abs, prec_arg)| {
                    no_out!(x.polar_form_with_period_prec_ref(u, prec_abs, prec_arg));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_with_period_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, rm_abs, rm_arg) in complex_float_period_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_round(u, rm_abs, rm_arg);
        println!(
            "({x_old}).polar_form_with_period_round({u}, {rm_abs}, {rm_arg}) = ({abs}, \
{arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_with_period_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, rm_abs, rm_arg) in complex_float_period_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_round(u, rm_abs, rm_arg);
        println!(
            "({:#x}).polar_form_with_period_round({u}, {rm_abs}, {rm_arg}) = ({:#x}, \
{:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_with_period_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, rm_abs, rm_arg) in complex_float_period_rms_gen().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_round_ref(u, rm_abs, rm_arg);
        println!(
            "(&{x}).polar_form_with_period_round_ref({u}, {rm_abs}, {rm_arg}) = ({abs}, \
{arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_with_period_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, rm_abs, rm_arg) in complex_float_period_rms_gen().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_round_ref(u, rm_abs, rm_arg);
        println!(
            "(&{:#x}).polar_form_with_period_round_ref({u}, {rm_abs}, {rm_arg}) = \
({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_with_period_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_with_period_round(u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_period_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_with_period_round(u64, RoundingMode, RoundingMode)",
                &mut |(x, u, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_with_period_round(u, rm_abs, rm_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_with_period_round_ref(u64, RoundingMode, \
RoundingMode)",
                &mut |(x, u, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_with_period_round_ref(u, rm_abs, rm_arg));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_pi_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "({x_old}).polar_form_pi_prec_round({prec_abs}, {prec_arg}, {rm_abs}, \
{rm_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_pi_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "({:#x}).polar_form_pi_prec_round({prec_abs}, {prec_arg}, {rm_abs}, \
{rm_arg}) = ({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_pi_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "(&{x}).polar_form_pi_prec_round_ref({prec_abs}, {prec_arg}, {rm_abs}, \
{rm_arg}) = ({abs}, {arg}, {o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_pi_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_abs, prec_arg, rm_abs, rm_arg) in complex_float_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (abs, arg, o_abs, o_arg) =
            x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
        println!(
            "(&{:#x}).polar_form_pi_prec_round_ref({prec_abs}, {prec_arg}, {rm_abs}, \
{rm_arg}) = ({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_pi_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_pi_prec_round(u64, u64, RoundingMode, \
RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_and_rms_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_pi_prec_round(u64, u64, RoundingMode, \
RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, rm_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_pi_prec_round_ref(u64, u64, RoundingMode, \
RoundingMode)",
                &mut |(x, prec_abs, prec_arg, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_pi_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_prec(prec_abs, prec_arg);
        println!(
            "({x_old}).polar_form_pi_prec({prec_abs}, {prec_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_pi_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_prec(prec_abs, prec_arg);
        println!(
            "({:#x}).polar_form_pi_prec({prec_abs}, {prec_arg}) = ({:#x}, {:#x}, \
{o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_pi_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_prec_ref(prec_abs, prec_arg);
        println!(
            "(&{x}).polar_form_pi_prec_ref({prec_abs}, {prec_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_pi_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_abs, prec_arg) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_prec_ref(prec_abs, prec_arg);
        println!(
            "(&{:#x}).polar_form_pi_prec_ref({prec_abs}, {prec_arg}) = ({:#x}, {:#x}, \
{o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_pi_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_pi_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_pi_prec(u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(x.polar_form_pi_prec(prec_abs, prec_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_pi_prec_ref(u64, u64)",
                &mut |(x, prec_abs, prec_arg)| {
                    no_out!(x.polar_form_pi_prec_ref(prec_abs, prec_arg));
                },
            ),
        ],
    );
}

fn demo_complex_float_polar_form_pi_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_4().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_round(rm_abs, rm_arg);
        println!(
            "({x_old}).polar_form_pi_round({rm_abs}, {rm_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_pi_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_4().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_round(rm_abs, rm_arg);
        println!(
            "({:#x}).polar_form_pi_round({rm_abs}, {rm_arg}) = ({:#x}, {:#x}, \
{o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

fn demo_complex_float_polar_form_pi_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_4().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_round_ref(rm_abs, rm_arg);
        println!(
            "(&{x}).polar_form_pi_round_ref({rm_abs}, {rm_arg}) = ({abs}, {arg}, \
{o_abs:?}, {o_arg:?})"
        );
    }
}

fn demo_complex_float_polar_form_pi_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_abs, rm_arg) in complex_float_rms_gen_var_4().get(gm, config).take(limit) {
        let (abs, arg, o_abs, o_arg) = x.polar_form_pi_round_ref(rm_abs, rm_arg);
        println!(
            "(&{:#x}).polar_form_pi_round_ref({rm_abs}, {rm_arg}) = ({:#x}, {:#x}, \
{o_abs:?}, {o_arg:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_polar_form_pi_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.polar_form_pi_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rms_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.polar_form_pi_round(RoundingMode, RoundingMode)",
                &mut |(x, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_pi_round(rm_abs, rm_arg));
                },
            ),
            (
                "(&ComplexFloat).polar_form_pi_round_ref(RoundingMode, RoundingMode)",
                &mut |(x, rm_abs, rm_arg)| {
                    no_out!(x.polar_form_pi_round_ref(rm_abs, rm_arg));
                },
            ),
        ],
    );
}
