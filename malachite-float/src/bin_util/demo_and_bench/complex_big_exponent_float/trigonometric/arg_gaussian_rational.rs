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
    quadruple_1_gaussian_rational_bit_bucketer, triple_1_gaussian_rational_bit_bucketer,
};
use malachite_float::test_util::generators::{
    gaussian_rational_unsigned_pair_gen_var_1,
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_2,
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_3,
    gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    gaussian_rational_unsigned_unsigned_triple_gen_var_1,
};
use malachite_q::test_util::bench::bucketers::pair_1_gaussian_rational_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_gaussian_rational_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_gaussian_rational_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_arg_pi_gaussian_rational_prec_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round(x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec_round({x_old}, {prec}, \
{rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round(x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec_round({x_old}, {prec}, \
{rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&{x}, \
{prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&{x}, \
{prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::arg_gaussian_rational_prec_round(GaussianRational, \
u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_unsigned_rounding_mode_triple_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::arg_gaussian_rational_prec_round(GaussianRational, \
u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(ComplexBigExponentFloat::arg_gaussian_rational_prec_round(
                        x, prec, rm
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&GaussianRational, \
u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(
                        ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm)
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec(x, prec);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec({x_old}, {prec}) = \
({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec(x, prec);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec({x_old}, {prec}) = \
({y:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&x, prec);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&{x}, {prec}) = \
({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&x, prec);
        println!(
            "ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&{x}, {prec}) = \
({y:#x}, {o:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::arg_gaussian_rational_prec(GaussianRational, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_unsigned_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::arg_gaussian_rational_prec(GaussianRational, u64)",
                &mut |(x, prec)| {
                    no_out!(ComplexBigExponentFloat::arg_gaussian_rational_prec(x, prec));
                },
            ),
            (
                "ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&GaussianRational, \
u64)",
                &mut |(x, prec)| {
                    no_out!(ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(
                        &x, prec
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) =
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(x, u, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round({x_old}, \
{u}, {prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) =
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(x, u, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round({x_old}, \
{u}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
            &x, u, prec, rm,
        );
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(&{x}, \
{u}, {prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec, rm) in gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
            &x, u, prec, rm,
        );
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(&{x}, \
{u}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(GaussianRational, \
u64, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(\
                GaussianRational, \
u64, u64, RoundingMode)",
                &mut |(x, u, prec, rm)| {
                    no_out!(
                        ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
                            x, u, prec, rm
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(\
                &GaussianRational, \
u64, u64, RoundingMode)",
                &mut |(x, u, prec, rm)| {
                    no_out!(
                        ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
                            &x, u, prec, rm
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in gaussian_rational_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x, u, prec);
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec({x_old}, \
{u}, {prec}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in gaussian_rational_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x, u, prec);
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec({x_old}, \
{u}, {prec}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in gaussian_rational_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) =
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&x, u, prec);
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&{x}, \
{u}, {prec}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec) in gaussian_rational_unsigned_unsigned_triple_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) =
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&x, u, prec);
        println!(
            "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&{x}, \
{u}, {prec}) = ({y:#x}, {o:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_with_period_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(GaussianRational, \
u64, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_unsigned_unsigned_triple_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(GaussianRational, \
u64, u64)",
                &mut |(x, u, prec)| {
                    no_out!(
                        ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x, u, prec)
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(\
                &GaussianRational, \
u64, u64)",
                &mut |(x, u, prec)| {
                    no_out!(
                        ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(
                            &x, u, prec
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round({x_old}, \
{prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round({x_old}, \
{prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&{x}, \
{prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec, rm) in gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, rm);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&{x}, \
{prec}, {rm}) = ({y:#x}, {o:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_pi_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(GaussianRational, \
u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_unsigned_rounding_mode_triple_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(GaussianRational, \
u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(
                        ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x, prec, rm)
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(\
                &GaussianRational, \
u64, RoundingMode)",
                &mut |(x, prec, rm)| {
                    no_out!(
                        ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(
                            &x, prec, rm
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(x, prec);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec({x_old}, {prec}) = \
({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(x, prec);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec({x_old}, {prec}) = \
({y:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&x, prec);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&{x}, {prec}) = \
({y}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_arg_pi_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec) in gaussian_rational_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&x, prec);
        println!(
            "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&{x}, {prec}) = \
({y:#x}, {o:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_arg_pi_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(GaussianRational, \
u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_unsigned_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(GaussianRational, \
u64)",
                &mut |(x, prec)| {
                    no_out!(ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(
                        x, prec
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&GaussianRational, \
u64)",
                &mut |(x, prec)| {
                    no_out!(ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(
                        &x, prec
                    ));
                },
            ),
        ],
    );
}
