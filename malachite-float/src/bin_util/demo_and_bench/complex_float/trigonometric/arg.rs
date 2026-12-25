// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::trigonometric::traits::Arg;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, pair_1_complex_float_complexity_bucketer,
    quadruple_1_complex_float_complexity_bucketer, triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_rounding_mode_pair_gen_var_3,
    complex_float_rounding_mode_pair_gen_var_4, complex_float_unsigned_pair_gen_var_3,
    complex_float_unsigned_rounding_mode_triple_gen_var_3,
    complex_float_unsigned_rounding_mode_triple_gen_var_4,
    complex_float_unsigned_rounding_mode_triple_gen_var_5,
    complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    complex_float_unsigned_unsigned_triple_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_arg);
    register_demo!(runner, demo_complex_float_arg_debug);
    register_demo!(runner, demo_complex_float_arg_ref);
    register_demo!(runner, demo_complex_float_arg_ref_debug);
    register_demo!(runner, demo_complex_float_arg_prec_round);
    register_demo!(runner, demo_complex_float_arg_prec_round_debug);
    register_demo!(runner, demo_complex_float_arg_prec_round_ref);
    register_demo!(runner, demo_complex_float_arg_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_arg_prec);
    register_demo!(runner, demo_complex_float_arg_prec_debug);
    register_demo!(runner, demo_complex_float_arg_prec_ref);
    register_demo!(runner, demo_complex_float_arg_prec_ref_debug);
    register_demo!(runner, demo_complex_float_arg_round);
    register_demo!(runner, demo_complex_float_arg_round_debug);
    register_demo!(runner, demo_complex_float_arg_round_ref);
    register_demo!(runner, demo_complex_float_arg_round_ref_debug);
    register_demo!(runner, demo_complex_float_arg_with_period_prec_round);
    register_demo!(runner, demo_complex_float_arg_with_period_prec_round_debug);
    register_demo!(runner, demo_complex_float_arg_with_period_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_float_arg_with_period_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_arg_with_period_prec);
    register_demo!(runner, demo_complex_float_arg_with_period_prec_debug);
    register_demo!(runner, demo_complex_float_arg_with_period_prec_ref);
    register_demo!(runner, demo_complex_float_arg_with_period_prec_ref_debug);
    register_demo!(runner, demo_complex_float_arg_with_period_round);
    register_demo!(runner, demo_complex_float_arg_with_period_round_debug);
    register_demo!(runner, demo_complex_float_arg_with_period_round_ref);
    register_demo!(runner, demo_complex_float_arg_with_period_round_ref_debug);
    register_demo!(runner, demo_complex_float_arg_pi_prec_round);
    register_demo!(runner, demo_complex_float_arg_pi_prec_round_debug);
    register_demo!(runner, demo_complex_float_arg_pi_prec_round_ref);
    register_demo!(runner, demo_complex_float_arg_pi_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_arg_pi_prec);
    register_demo!(runner, demo_complex_float_arg_pi_prec_debug);
    register_demo!(runner, demo_complex_float_arg_pi_prec_ref);
    register_demo!(runner, demo_complex_float_arg_pi_prec_ref_debug);
    register_demo!(runner, demo_complex_float_arg_pi_round);
    register_demo!(runner, demo_complex_float_arg_pi_round_debug);
    register_demo!(runner, demo_complex_float_arg_pi_round_ref);
    register_demo!(runner, demo_complex_float_arg_pi_round_ref_debug);

    register_bench!(runner, benchmark_complex_float_arg_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_float_arg_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_arg_prec_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_float_arg_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_arg_with_period_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_arg_with_period_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_arg_with_period_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_arg_pi_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_arg_pi_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_arg_pi_round_evaluation_strategy
    );
}

fn demo_complex_float_arg(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = x.arg();
        println!("({x_old}).arg() = {y}");
    }
}

fn demo_complex_float_arg_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y = x.arg();
        println!(
            "({:#x}).arg() = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let y = (&x).arg();
        println!("(&{x}).arg() = {y}");
    }
}

fn demo_complex_float_arg_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let y = (&x).arg();
        println!(
            "(&{:#x}).arg() = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.arg()", &mut |x| {
                no_out!(x.arg());
            }),
            ("(&ComplexFloat).arg()", &mut |x| {
                no_out!((&x).arg());
            }),
        ],
    );
}

fn demo_complex_float_arg_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec_round(prec, rm);
        println!("({x_old}).arg_prec_round({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec_round(prec, rm);
        println!(
            "({:#x}).arg_prec_round({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_round_ref(prec, rm);
        println!("(&{x}).arg_prec_round_ref({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_round_ref(prec, rm);
        println!(
            "(&{:#x}).arg_prec_round_ref({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_prec_round(u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_rounding_mode_triple_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.arg_prec_round(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_prec_round(prec, rm));
                },
            ),
            (
                "(&ComplexFloat).arg_prec_round_ref(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_prec_round_ref(prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_float_arg_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec(prec);
        println!("({x_old}).arg_prec({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_prec(prec);
        println!(
            "({:#x}).arg_prec({prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_ref(prec);
        println!("(&{x}).arg_prec_ref({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_prec_ref(prec);
        println!(
            "(&{:#x}).arg_prec_ref({prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_prec(u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_pair_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.arg_prec(u64)", &mut |(x, prec)| {
                no_out!(x.arg_prec(prec));
            }),
            ("(&ComplexFloat).arg_prec_ref(u64)", &mut |(x, prec)| {
                no_out!(x.arg_prec_ref(prec));
            }),
        ],
    );
}

fn demo_complex_float_arg_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_round(rm);
        println!("({x_old}).arg_round({rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_round(rm);
        println!(
            "({:#x}).arg_round({rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_round_ref(rm);
        println!("(&{x}).arg_round_ref({rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_round_ref(rm);
        println!(
            "(&{:#x}).arg_round_ref({rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_round(RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rounding_mode_pair_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.arg_round(RoundingMode)", &mut |(x, rm)| {
                no_out!(x.arg_round(rm));
            }),
            (
                "(&ComplexFloat).arg_round_ref(RoundingMode)",
                &mut |(x, rm)| {
                    no_out!(x.arg_round_ref(rm));
                },
            ),
        ],
    );
}

fn demo_complex_float_arg_with_period_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec, rm) in complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec_round(u, prec, rm);
        println!("({x_old}).arg_with_period_prec_round({u}, {prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_with_period_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec_round(u, prec, rm);
        println!(
            "({:#x}).arg_with_period_prec_round({u}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_with_period_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_round_ref(u, prec, rm);
        println!("(&{x}).arg_with_period_prec_round_ref({u}, {prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_with_period_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_round_ref(u, prec, rm);
        println!(
            "(&{:#x}).arg_with_period_prec_round_ref({u}, {prec}, {rm}) = ({:#x}, \
{o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_with_period_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_with_period_prec_round(u64, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.arg_with_period_prec_round(u64, u64, RoundingMode)",
                &mut |(x, u, prec, rm)| {
                    no_out!(x.arg_with_period_prec_round(u, prec, rm));
                },
            ),
            (
                "(&ComplexFloat).arg_with_period_prec_round_ref(u64, u64, RoundingMode)",
                &mut |(x, u, prec, rm)| {
                    no_out!(x.arg_with_period_prec_round_ref(u, prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_float_arg_with_period_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec) in complex_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec(u, prec);
        println!("({x_old}).arg_with_period_prec({u}, {prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_with_period_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec) in complex_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_prec(u, prec);
        println!(
            "({:#x}).arg_with_period_prec({u}, {prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_with_period_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec) in complex_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_ref(u, prec);
        println!("(&{x}).arg_with_period_prec_ref({u}, {prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_with_period_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in complex_float_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_prec_ref(u, prec);
        println!(
            "(&{:#x}).arg_with_period_prec_ref({u}, {prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_with_period_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_with_period_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.arg_with_period_prec(u64, u64)",
                &mut |(x, u, prec)| {
                    no_out!(x.arg_with_period_prec(u, prec));
                },
            ),
            (
                "(&ComplexFloat).arg_with_period_prec_ref(u64, u64)",
                &mut |(x, u, prec)| {
                    no_out!(x.arg_with_period_prec_ref(u, prec));
                },
            ),
        ],
    );
}

fn demo_complex_float_arg_with_period_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_round(u, rm);
        println!("({x_old}).arg_with_period_round({u}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_with_period_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_with_period_round(u, rm);
        println!(
            "({:#x}).arg_with_period_round({u}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_with_period_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_round_ref(u, rm);
        println!("(&{x}).arg_with_period_round_ref({u}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_with_period_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_with_period_round_ref(u, rm);
        println!(
            "(&{:#x}).arg_with_period_round_ref({u}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_with_period_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_with_period_round(u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_rounding_mode_triple_gen_var_5().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.arg_with_period_round(u64, RoundingMode)",
                &mut |(x, u, rm)| {
                    no_out!(x.arg_with_period_round(u, rm));
                },
            ),
            (
                "(&ComplexFloat).arg_with_period_round_ref(u64, RoundingMode)",
                &mut |(x, u, rm)| {
                    no_out!(x.arg_with_period_round_ref(u, rm));
                },
            ),
        ],
    );
}

fn demo_complex_float_arg_pi_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec_round(prec, rm);
        println!("({x_old}).arg_pi_prec_round({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_pi_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec_round(prec, rm);
        println!(
            "({:#x}).arg_pi_prec_round({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_pi_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_round_ref(prec, rm);
        println!("(&{x}).arg_pi_prec_round_ref({prec}, {rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_pi_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec, rm) in complex_float_unsigned_rounding_mode_triple_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_round_ref(prec, rm);
        println!(
            "(&{:#x}).arg_pi_prec_round_ref({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_pi_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_pi_prec_round(u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_rounding_mode_triple_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.arg_pi_prec_round(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_pi_prec_round(prec, rm));
                },
            ),
            (
                "(&ComplexFloat).arg_pi_prec_round_ref(u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(x.arg_pi_prec_round_ref(prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_float_arg_pi_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec(prec);
        println!("({x_old}).arg_pi_prec({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_pi_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_prec(prec);
        println!(
            "({:#x}).arg_pi_prec({prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_pi_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_ref(prec);
        println!("(&{x}).arg_pi_prec_ref({prec}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_pi_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec) in complex_float_unsigned_pair_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_prec_ref(prec);
        println!(
            "(&{:#x}).arg_pi_prec_ref({prec}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_pi_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_pi_prec(u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_unsigned_pair_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.arg_pi_prec(u64)", &mut |(x, prec)| {
                no_out!(x.arg_pi_prec(prec));
            }),
            ("(&ComplexFloat).arg_pi_prec_ref(u64)", &mut |(x, prec)| {
                no_out!(x.arg_pi_prec_ref(prec));
            }),
        ],
    );
}

fn demo_complex_float_arg_pi_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_round(rm);
        println!("({x_old}).arg_pi_round({rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_pi_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = x.arg_pi_round(rm);
        println!(
            "({:#x}).arg_pi_round({rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_complex_float_arg_pi_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_round_ref(rm);
        println!("(&{x}).arg_pi_round_ref({rm}) = ({y}, {o:?})");
    }
}

fn demo_complex_float_arg_pi_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm) in complex_float_rounding_mode_pair_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = x.arg_pi_round_ref(rm);
        println!(
            "(&{:#x}).arg_pi_round_ref({rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&y)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_arg_pi_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.arg_pi_round(RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rounding_mode_pair_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.arg_pi_round(RoundingMode)", &mut |(x, rm)| {
                no_out!(x.arg_pi_round(rm));
            }),
            (
                "(&ComplexFloat).arg_pi_round_ref(RoundingMode)",
                &mut |(x, rm)| {
                    no_out!(x.arg_pi_round_ref(rm));
                },
            ),
        ],
    );
}
