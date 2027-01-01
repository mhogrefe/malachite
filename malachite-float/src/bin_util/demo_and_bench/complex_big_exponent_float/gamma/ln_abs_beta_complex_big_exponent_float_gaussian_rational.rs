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
    complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen,
    complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_debug);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref_debug);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val_debug);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref_debug);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_debug);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref_debug);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val_debug);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref);
    register_demo!(runner, demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref_debug);

    register_bench!(runner, benchmark_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_evaluation_strategy);
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round(y, prec, rm);
        println!(
            "({x_old}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round({y_old}, \
            {prec}, {rm}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round(y, prec, rm);
        println!(
            "({x_old:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round({y_old}, \
            {prec}, {rm}) = ({z:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
            &y, prec, rm,
        );
        println!(
            "({x_old}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(&{y}, \
            {prec}, {rm}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
            &y, prec, rm,
        );
        println!(
            "({x_old:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(&{y}, \
            {prec}, {rm}) = ({z:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
            y, prec, rm,
        );
        println!(
            "(&{x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val({y_old}, \
            {prec}, {rm}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
            y, prec, rm,
        );
        println!(
            "(&{x:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val({y_old}, \
            {prec}, {rm}) = ({z:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
            &y, prec, rm,
        );
        println!(
            "(&{x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(&{y}, \
            {prec}, {rm}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _, rm, _) in
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
            &y, prec, rm,
        );
        println!(
            "(&{x:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(&{y}, \
            {prec}, {rm}) = ({z:#x}, {o:?})"
        );
    }
}

fn benchmark_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round(GaussianRational, \
        u64, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
            .get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round(GaussianRational, \
                u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(
                        x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round(
                            y, prec, rm
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(&GaussianRational, \
                u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(&y, prec, rm));
                },
            ),
            (
                "(&ComplexBigExponentFloat).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(GaussianRational, \
                u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(y, prec, rm));
                },
            ),
            (
                "(&ComplexBigExponentFloat).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(&GaussianRational, \
                u64, RoundingMode)",
                &mut |(x, y, prec, _, rm, _)| {
                    no_out!(x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(&y, prec, rm));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec(y, prec);
        println!(
            "({x_old}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec({y_old}, \
            {prec}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o) = x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec(y, prec);
        println!(
            "({x_old:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec({y_old}, \
            {prec}) = ({z:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&y, prec);
        println!(
            "({x_old}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&{y}, \
            {prec}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&y, prec);
        println!(
            "({x_old:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&{y}, \
            {prec}) = ({z:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(y, prec);
        println!(
            "(&{x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val({y_old}, \
            {prec}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(y, prec);
        println!(
            "(&{x:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val({y_old}, \
            {prec}) = ({z:#x}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&y, prec);
        println!(
            "(&{x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&{y}, \
            {prec}) = ({z}, {o:?})"
        );
    }
}

fn demo_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec, _) in complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o) =
            x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&y, prec);
        println!(
            "(&{x:#x}).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&{y}, \
            {prec}) = ({z:#x}, {o:?})"
        );
    }
}

fn benchmark_complex_big_exponent_float_ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec(GaussianRational, \
        u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec(GaussianRational, \
                u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(
                        x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec(y, prec)
                    );
                },
            ),
            (
                "ComplexBigExponentFloat.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&GaussianRational, \
                u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(
                        x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(
                            &y, prec
                        )
                    );
                },
            ),
            (
                "(&ComplexBigExponentFloat).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(GaussianRational, \
                u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(
                        x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(
                            y, prec
                        )
                    );
                },
            ),
            (
                "(&ComplexBigExponentFloat).ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&GaussianRational, \
                u64)",
                &mut |(x, y, prec, _)| {
                    no_out!(
                        x.ln_abs_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                            &y, prec
                        )
                    );
                },
            ),
        ],
    );
}
