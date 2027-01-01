// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::bucketers::quadruple_3_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::BigExponentFloat;
use malachite_float::test_util::big_exponent_float::float_to_big_exponent_float;
use malachite_float::test_util::generators::{
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34,
    rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_prec_round
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_prec_round_ref
    );
    register_demo!(runner, demo_big_exponent_float_unsigned_pow_x_minus_1_prec);
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_prec_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_prec_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_ref
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_unsigned_pow_x_minus_1_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_unsigned_pow_x_minus_1_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_evaluation_strategy
    );
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x = float_to_big_exponent_float(&x);
        let x_old = x.clone();
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round(base, x, prec, rm);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_prec_round({base}, {x_old}, {prec}, {rm}) = (\
            {y}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x = float_to_big_exponent_float(&x);
        let x_old = x.clone();
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round(base, x, prec, rm);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_prec_round({base}, {x_old:#x}, {prec}, {rm}) \
            = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x = float_to_big_exponent_float(&x);
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(base, &x, prec, rm);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref({base}, &{x}, {prec}, {rm}) = \
            ({y}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x = float_to_big_exponent_float(&x);
        let x_old = x.clone();
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec(base, x, prec);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_prec({base}, {x_old}, {prec}) = ({y}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x = float_to_big_exponent_float(&x);
        let x_old = x.clone();
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec(base, x, prec);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_prec({base}, {x_old:#x}, {prec}) = ({y:#x}, \
            {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x = float_to_big_exponent_float(&x);
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_ref(base, &x, prec);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_prec_ref({base}, &{x}, {prec}) = ({y}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) =
            BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(base, x, prec, rm);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round({base}, {x_old}, {prec}, \
            {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) =
            BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(base, x, prec, rm);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round({base}, {x_old}, {prec}, \
            {rm}) = ({y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) =
            BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref(base, &x, prec, rm);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref({base}, &{x}, \
            {prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(base, x, prec);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec({base}, {x_old}, {prec}) = (\
            {y}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(base, x, prec);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec({base}, {x_old}, {prec}) = (\
            {y:#x}, {o:?})"
        );
    }
}

fn demo_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref(base, &x, prec);
        println!(
            "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref({base}, &{x}, {prec}) = (\
            {y}, {o:?})"
        );
    }
}

fn benchmark_big_exponent_float_unsigned_pow_x_minus_1_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::unsigned_pow_x_minus_1_prec_round(u64, BigExponentFloat, u64, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_prec_round(u64, BigExponentFloat, u64, \
                RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    let x = float_to_big_exponent_float(&x);
                    no_out!(BigExponentFloat::unsigned_pow_x_minus_1_prec_round(
                        base, x, prec, rm
                    ));
                },
            ),
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(u64, &BigExponentFloat, \
                u64, RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    let x = float_to_big_exponent_float(&x);
                    no_out!(BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(
                        base, &x, prec, rm
                    ));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_unsigned_pow_x_minus_1_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::unsigned_pow_x_minus_1_prec(u64, BigExponentFloat, u64)",
        BenchmarkType::EvaluationStrategy,
        float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_prec(u64, BigExponentFloat, u64)",
                &mut |(x, base, prec, _)| {
                    let x = float_to_big_exponent_float(&x);
                    no_out!(BigExponentFloat::unsigned_pow_x_minus_1_prec(base, x, prec));
                },
            ),
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_prec_ref(u64, &BigExponentFloat, u64)",
                &mut |(x, base, prec, _)| {
                    let x = float_to_big_exponent_float(&x);
                    no_out!(BigExponentFloat::unsigned_pow_x_minus_1_prec_ref(
                        base, &x, prec
                    ));
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(u64, Rational, u64, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(u64, Rational, u64, \
                RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    no_out!(
                        BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(
                            base, x, prec, rm
                        )
                    );
                },
            ),
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref(u64, &Rational, \
                u64, RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    no_out!(
                        BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref(
                            base, &x, prec, rm
                        )
                    );
                },
            ),
        ],
    );
}

fn benchmark_big_exponent_float_unsigned_pow_x_minus_1_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(u64, Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(u64, Rational, u64)",
                &mut |(x, base, prec, _)| {
                    no_out!(BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(
                        base, x, prec
                    ));
                },
            ),
            (
                "BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref(u64, &Rational, u64)",
                &mut |(x, base, prec, _)| {
                    no_out!(BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref(
                        base, &x, prec
                    ));
                },
            ),
        ],
    );
}
