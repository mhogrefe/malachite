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
    quadruple_1_gaussian_rational_bit_bucketer, sextuple_1_gaussian_rational_bit_bucketer,
};
use malachite_float::test_util::generators::{
    gaussian_rational_pair_ln_beta_part_precs_and_rms_gen,
    gaussian_rational_pair_power_part_precs_gen,
};
use malachite_float::{ComparableFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_ln_abs_beta_gaussian_rational_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_beta_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_ln_abs_beta_gaussian_rational_prec_evaluation_strategy
    );
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in gaussian_rational_pair_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec_round(x, y, prec, rm);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec_round({x_old}, {y_old}, {prec}, \
            {rm}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in gaussian_rational_pair_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec_round(x, y, prec, rm);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec_round({x_old}, {y_old}, {prec}, \
            {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in gaussian_rational_pair_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&x, &y, prec, rm);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&{x}, &{y}, {prec}, {rm}) \
            = ({z}, {o:?})"
        );
    }
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in gaussian_rational_pair_ln_beta_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&x, &y, prec, rm);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&{x}, &{y}, {prec}, {rm}) \
            = ({:#x}, {o:?})",
            ComparableFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_ln_abs_beta_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::ln_abs_beta_gaussian_rational_prec_round(GaussianRational, \
        GaussianRational, u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_pair_ln_beta_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexFloat::ln_abs_beta_gaussian_rational_prec_round(GaussianRational, \
                GaussianRational, u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(ComplexFloat::ln_abs_beta_gaussian_rational_prec_round(
                        x, y, prec, rm
                    ));
                },
            ),
            (
                "ComplexFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&GaussianRational, \
                &GaussianRational, u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(ComplexFloat::ln_abs_beta_gaussian_rational_prec_round_ref(
                        &x, &y, prec, rm
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in gaussian_rational_pair_power_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec(x, y, prec);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec({x_old}, {y_old}, {prec}) = ({z}, \
            {o:?})"
        );
    }
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in gaussian_rational_pair_power_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec(x, y, prec);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec({x_old}, {y_old}, {prec}) = ({:#x}, \
            {o:?})",
            ComparableFloatRef(&z)
        );
    }
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in gaussian_rational_pair_power_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec_ref(&x, &y, prec);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec_ref(&{x}, &{y}, {prec}) = ({z}, \
            {o:?})"
        );
    }
}

fn demo_complex_float_ln_abs_beta_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in gaussian_rational_pair_power_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) = ComplexFloat::ln_abs_beta_gaussian_rational_prec_ref(&x, &y, prec);
        println!(
            "ComplexFloat::ln_abs_beta_gaussian_rational_prec_ref(&{x}, &{y}, {prec}) = ({:#x}, \
            {o:?})",
            ComparableFloatRef(&z)
        );
    }
}

fn benchmark_complex_float_ln_abs_beta_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::ln_abs_beta_gaussian_rational_prec(GaussianRational, GaussianRational, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_pair_power_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexFloat::ln_abs_beta_gaussian_rational_prec(GaussianRational, \
                GaussianRational, u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(ComplexFloat::ln_abs_beta_gaussian_rational_prec(x, y, prec));
                },
            ),
            (
                "ComplexFloat::ln_abs_beta_gaussian_rational_prec_ref(&GaussianRational, \
                &GaussianRational, u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(ComplexFloat::ln_abs_beta_gaussian_rational_prec_ref(
                        &x, &y, prec
                    ));
                },
            ),
        ],
    );
}
