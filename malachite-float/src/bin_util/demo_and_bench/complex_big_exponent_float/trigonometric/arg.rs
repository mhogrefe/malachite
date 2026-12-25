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
    pair_1_complex_big_exponent_float_complexity_bucketer,
    quadruple_1_complex_big_exponent_float_complexity_bucketer,
    triple_1_complex_big_exponent_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_unsigned_pair_gen_var_3,
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
    complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_arg_prec_round);
    register_demo!(runner, demo_complex_big_exponent_float_arg_prec_round_debug);
    register_demo!(runner, demo_complex_big_exponent_float_arg_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_arg_prec);
    register_demo!(runner, demo_complex_big_exponent_float_arg_prec_debug);
    register_demo!(runner, demo_complex_big_exponent_float_arg_prec_ref);
    register_demo!(runner, demo_complex_big_exponent_float_arg_prec_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_arg_with_period_prec);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_prec_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_arg_pi_prec_round);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_arg_pi_prec);
    register_demo!(runner, demo_complex_big_exponent_float_arg_pi_prec_debug);
    register_demo!(runner, demo_complex_big_exponent_float_arg_pi_prec_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_with_period_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_with_period_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_pi_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_pi_prec_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_arg_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec_round(prec, rm);
        println!("({x_old}).arg_prec_round({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec_round(prec, rm);
        println!("({x_old:#x}).arg_prec_round({prec}, {rm}) = ({y:#x}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_round_ref(prec, rm);
        println!("(&{x}).arg_prec_round_ref({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_round_ref(prec, rm);
        println!("(&{x:#x}).arg_prec_round_ref({prec}, {rm}) = ({y:#x}, {o:?})");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.arg_prec_round(u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.arg_prec_round(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_prec_round(prec, rm));
                },
            ),
            (
                "(&ComplexBigExponentFloat).arg_prec_round_ref(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_prec_round_ref(prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec(prec);
        println!("({x_old}).arg_prec({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec(prec);
        println!("({x_old:#x}).arg_prec({prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_ref(prec);
        println!("(&{x}).arg_prec_ref({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_ref(prec);
        println!("(&{x:#x}).arg_prec_ref({prec}) = ({y:#x}, {o:?})");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.arg_prec(u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_pair_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("ComplexBigExponentFloat.arg_prec(u64)", &mut |(x, prec)| {
                no_out!(x.arg_prec(prec));
            }),
            (
                "(&ComplexBigExponentFloat).arg_prec_ref(u64)",
                &mut |(x, prec)| {
                    no_out!(x.arg_prec_ref(prec));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_with_period_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in
        complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec_round(u, prec, rm);
        println!("({x_old}).arg_with_period_prec_round({u}, {prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_with_period_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in
        complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec_round(u, prec, rm);
        println!(
            "({x_old:#x}).arg_with_period_prec_round({u}, {prec}, {rm}) = ({y:#x}, \
{o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_with_period_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in
        complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_round_ref(u, prec, rm);
        println!("(&{x}).arg_with_period_prec_round_ref({u}, {prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_with_period_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in
        complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
            .get(gm, config)
            .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_round_ref(u, prec, rm);
        println!(
            "(&{x:#x}).arg_with_period_prec_round_ref({u}, {prec}, {rm}) = ({y:#x}, \
{o:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_with_period_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.arg_with_period_prec_round(u64, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
            .get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.arg_with_period_prec_round(u64, u64, RoundingMode)",
                &mut |(x, u, prec, rm)| {
                    no_out!(x.arg_with_period_prec_round(u, prec, rm));
                },
            ),
            (
                "(&ComplexBigExponentFloat).arg_with_period_prec_round_ref(u64, u64, \
RoundingMode)",
                &mut |(x, u, prec, rm)| {
                    no_out!(x.arg_with_period_prec_round_ref(u, prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_with_period_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec(u, prec);
        println!("({x_old}).arg_with_period_prec({u}, {prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_with_period_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec(u, prec);
        println!("({x_old:#x}).arg_with_period_prec({u}, {prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_with_period_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_ref(u, prec);
        println!("(&{x}).arg_with_period_prec_ref({u}, {prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_with_period_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_ref(u, prec);
        println!("(&{x:#x}).arg_with_period_prec_ref({u}, {prec}) = ({y:#x}, {o:?})");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_with_period_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.arg_with_period_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.arg_with_period_prec(u64, u64)",
                &mut |(x, u, prec)| {
                    no_out!(x.arg_with_period_prec(u, prec));
                },
            ),
            (
                "(&ComplexBigExponentFloat).arg_with_period_prec_ref(u64, u64)",
                &mut |(x, u, prec)| {
                    no_out!(x.arg_with_period_prec_ref(u, prec));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_pi_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec_round(prec, rm);
        println!("({x_old}).arg_pi_prec_round({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_pi_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec_round(prec, rm);
        println!("({x_old:#x}).arg_pi_prec_round({prec}, {rm}) = ({y:#x}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_pi_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_round_ref(prec, rm);
        println!("(&{x}).arg_pi_prec_round_ref({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_pi_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_round_ref(prec, rm);
        println!("(&{x:#x}).arg_pi_prec_round_ref({prec}, {rm}) = ({y:#x}, {o:?})");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_pi_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.arg_pi_prec_round(u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.arg_pi_prec_round(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_pi_prec_round(prec, rm));
                },
            ),
            (
                "(&ComplexBigExponentFloat).arg_pi_prec_round_ref(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_pi_prec_round_ref(prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_pi_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec(prec);
        println!("({x_old}).arg_pi_prec({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_pi_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec(prec);
        println!("({x_old:#x}).arg_pi_prec({prec}) = ({y:#x}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_pi_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_ref(prec);
        println!("(&{x}).arg_pi_prec_ref({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_big_exponent_float_arg_pi_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in complex_big_exponent_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_ref(prec);
        println!("(&{x:#x}).arg_pi_prec_ref({prec}) = ({y:#x}, {o:?})");
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_pi_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.arg_pi_prec(u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_unsigned_pair_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.arg_pi_prec(u64)",
                &mut |(x, prec)| {
                    no_out!(x.arg_pi_prec(prec));
                },
            ),
            (
                "(&ComplexBigExponentFloat).arg_pi_prec_ref(u64)",
                &mut |(x, prec)| {
                    no_out!(x.arg_pi_prec_ref(prec));
                },
            ),
        ],
    );
}
