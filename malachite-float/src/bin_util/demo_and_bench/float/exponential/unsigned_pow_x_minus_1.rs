// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::test_util::bench::bucketers::{pair_2_bucketer, quadruple_3_bucketer};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::primitive_float_unsigned_pair_gen_var_4;
use malachite_base::test_util::runner::Runner;
use malachite_float::float::exponential::unsigned_pow_x_minus_1::*;
use malachite_float::test_util::generators::{
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34,
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35,
    rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
};
use malachite_float::{ComparableFloatRef, Float};
use malachite_q::test_util::generators::rational_unsigned_pair_gen_var_1;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec_round);
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec_round_debug);
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec_round_ref);
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec_round_extreme);
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec);
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec_debug);
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec_ref);
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_prec_extreme);
    register_demo!(
        runner,
        demo_float_unsigned_pow_x_minus_1_rational_prec_round
    );
    register_demo!(
        runner,
        demo_float_unsigned_pow_x_minus_1_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_float_unsigned_pow_x_minus_1_rational_prec_round_ref
    );
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_rational_prec);
    register_demo!(
        runner,
        demo_float_unsigned_pow_x_minus_1_rational_prec_debug
    );
    register_demo!(runner, demo_float_unsigned_pow_x_minus_1_rational_prec_ref);
    register_primitive_float_demos!(runner, demo_primitive_float_unsigned_pow_x_minus_1);
    register_primitive_float_demos!(runner, demo_primitive_float_unsigned_pow_x_minus_1_rational);
    register_bench!(
        runner,
        benchmark_float_unsigned_pow_x_minus_1_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_unsigned_pow_x_minus_1_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_unsigned_pow_x_minus_1_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_float_unsigned_pow_x_minus_1_rational_prec_evaluation_strategy
    );
    register_primitive_float_benches!(runner, benchmark_primitive_float_unsigned_pow_x_minus_1);
    register_primitive_float_benches!(
        runner,
        benchmark_primitive_float_unsigned_pow_x_minus_1_rational
    );
}

fn demo_float_unsigned_pow_x_minus_1_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base, prec, rm) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_prec_round(base, x, prec, rm);
        println!(
            "Float::unsigned_pow_x_minus_1_prec_round({base}, {x_old}, {prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_prec_round(base, x, prec, rm);
        println!(
            "Float::unsigned_pow_x_minus_1_prec_round({base}, {:#x}, {prec}, {rm}) = ({:#x}, \
            {o:?})",
            ComparableFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base, prec, rm) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = Float::unsigned_pow_x_minus_1_prec_round_ref(base, &x, prec, rm);
        println!(
            "Float::unsigned_pow_x_minus_1_prec_round_ref({base}, &{x}, {prec}, {rm}) = ({y}, \
            {o:?})"
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_prec_round_extreme(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_prec_round(base, x, prec, rm);
        println!(
            "Float::unsigned_pow_x_minus_1_prec_round({base}, {x_old}, {prec}, {rm}) = ({y}, {o:?})"
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base, prec, _) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_prec(base, x, prec);
        println!("Float::unsigned_pow_x_minus_1_prec({base}, {x_old}, {prec}) = ({y}, {o:?})");
    }
}

fn demo_float_unsigned_pow_x_minus_1_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base, prec, _) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_prec(base, x, prec);
        println!(
            "Float::unsigned_pow_x_minus_1_prec({base}, {:#x}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x_old),
            ComparableFloatRef(&y)
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base, prec, _) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = Float::unsigned_pow_x_minus_1_prec_ref(base, &x, prec);
        println!("Float::unsigned_pow_x_minus_1_prec_ref({base}, &{x}, {prec}) = ({y}, {o:?})");
    }
}

fn demo_float_unsigned_pow_x_minus_1_prec_extreme(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base, prec, _) in float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_prec(base, x, prec);
        println!("Float::unsigned_pow_x_minus_1_prec({base}, {x_old}, {prec}) = ({y}, {o:?})");
    }
}

fn demo_float_unsigned_pow_x_minus_1_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round(base, x, prec, rm);
        println!(
            "Float::unsigned_pow_x_minus_1_rational_prec_round({base}, {x_old}, {prec}, {rm}) = (\
            {y}, {o:?})"
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round(base, x, prec, rm);
        println!(
            "Float::unsigned_pow_x_minus_1_rational_prec_round({base}, {x_old}, {prec}, {rm}) = (\
            {:#x}, {o:?})",
            ComparableFloatRef(&y)
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, rm) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round_ref(base, &x, prec, rm);
        println!(
            "Float::unsigned_pow_x_minus_1_rational_prec_round_ref({base}, &{x}, {prec}, {rm}) = (\
            {y}, {o:?})"
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base, prec, _) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec(base, x, prec);
        println!(
            "Float::unsigned_pow_x_minus_1_rational_prec({base}, {x_old}, {prec}) = ({y}, {o:?})"
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec(base, x, prec);
        println!(
            "Float::unsigned_pow_x_minus_1_rational_prec({base}, {x_old}, {prec}) = ({:#x}, {o:?})",
            ComparableFloatRef(&y)
        );
    }
}

fn demo_float_unsigned_pow_x_minus_1_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec, _) in rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
        .get(gm, config)
        .take(limit)
    {
        let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_ref(base, &x, prec);
        println!(
            "Float::unsigned_pow_x_minus_1_rational_prec_ref({base}, &{x}, {prec}) = ({y}, {o:?})"
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_unsigned_pow_x_minus_1<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, base) in primitive_float_unsigned_pair_gen_var_4::<T, u64>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "primitive_float_unsigned_pow_x_minus_1({}, {}) = {}",
            base,
            NiceFloat(x),
            NiceFloat(primitive_float_unsigned_pow_x_minus_1::<T>(base, x))
        );
    }
}

#[allow(clippy::type_repetition_in_bounds)]
fn demo_primitive_float_unsigned_pow_x_minus_1_rational<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    for (x, base) in rational_unsigned_pair_gen_var_1::<u64>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "primitive_float_unsigned_pow_x_minus_1_rational({}, {}) = {}",
            base,
            x,
            NiceFloat(primitive_float_unsigned_pow_x_minus_1_rational::<T>(
                base, &x
            ))
        );
    }
}

fn benchmark_float_unsigned_pow_x_minus_1_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::unsigned_pow_x_minus_1_prec_round(u64, Float, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "Float::unsigned_pow_x_minus_1_prec_round(u64, Float, u64, RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    no_out!(Float::unsigned_pow_x_minus_1_prec_round(base, x, prec, rm));
                },
            ),
            (
                "Float::unsigned_pow_x_minus_1_prec_round_ref(u64, &Float, u64, RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    no_out!(Float::unsigned_pow_x_minus_1_prec_round_ref(
                        base, &x, prec, rm
                    ));
                },
            ),
        ],
    );
}

fn benchmark_float_unsigned_pow_x_minus_1_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::unsigned_pow_x_minus_1_prec(u64, Float, u64)",
        BenchmarkType::EvaluationStrategy,
        float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "Float::unsigned_pow_x_minus_1_prec(u64, Float, u64)",
                &mut |(x, base, prec, _)| {
                    no_out!(Float::unsigned_pow_x_minus_1_prec(base, x, prec));
                },
            ),
            (
                "Float::unsigned_pow_x_minus_1_prec_ref(u64, &Float, u64)",
                &mut |(x, base, prec, _)| {
                    no_out!(Float::unsigned_pow_x_minus_1_prec_ref(base, &x, prec));
                },
            ),
        ],
    );
}

fn benchmark_float_unsigned_pow_x_minus_1_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::unsigned_pow_x_minus_1_rational_prec_round(u64, Rational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "Float::unsigned_pow_x_minus_1_rational_prec_round(u64, Rational, u64, \
                RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    no_out!(Float::unsigned_pow_x_minus_1_rational_prec_round(
                        base, x, prec, rm
                    ));
                },
            ),
            (
                "Float::unsigned_pow_x_minus_1_rational_prec_round_ref(u64, &Rational, u64, \
                RoundingMode)",
                &mut |(x, base, prec, rm)| {
                    no_out!(Float::unsigned_pow_x_minus_1_rational_prec_round_ref(
                        base, &x, prec, rm
                    ));
                },
            ),
        ],
    );
}

fn benchmark_float_unsigned_pow_x_minus_1_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Float::unsigned_pow_x_minus_1_rational_prec(u64, Rational, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_3_bucketer("prec"),
        &mut [
            (
                "Float::unsigned_pow_x_minus_1_rational_prec(u64, Rational, u64)",
                &mut |(x, base, prec, _)| {
                    no_out!(Float::unsigned_pow_x_minus_1_rational_prec(base, x, prec));
                },
            ),
            (
                "Float::unsigned_pow_x_minus_1_rational_prec_ref(u64, &Rational, u64)",
                &mut |(x, base, prec, _)| {
                    no_out!(Float::unsigned_pow_x_minus_1_rational_prec_ref(
                        base, &x, prec
                    ));
                },
            ),
        ],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_unsigned_pow_x_minus_1<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!("primitive_float_unsigned_pow_x_minus_1(u64, {})", T::NAME),
        BenchmarkType::Single,
        primitive_float_unsigned_pair_gen_var_4::<T, u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_bucketer("base"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(primitive_float_unsigned_pow_x_minus_1::<T>(base, x));
        })],
    );
}

#[allow(clippy::type_repetition_in_bounds)]
fn benchmark_primitive_float_unsigned_pow_x_minus_1_rational<T: PrimitiveFloat>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    run_benchmark(
        &format!(
            "primitive_float_unsigned_pow_x_minus_1_rational(u64, {})",
            "&Rational"
        ),
        BenchmarkType::Single,
        rational_unsigned_pair_gen_var_1::<u64>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_bucketer("base"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(primitive_float_unsigned_pow_x_minus_1_rational::<T>(
                base, &x
            ));
        })],
    );
}
