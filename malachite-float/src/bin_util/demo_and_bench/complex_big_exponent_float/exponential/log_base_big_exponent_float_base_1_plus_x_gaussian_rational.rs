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
use malachite_float::ComplexBigExponentFloat as Complex;
use malachite_float::test_util::bench::bucketers::{
    quadruple_1_gaussian_rational_bit_bucketer, sextuple_1_gaussian_rational_bit_bucketer,
};
use malachite_float::test_util::generators::{
    gaussian_rational_big_exponent_float_base_part_precs_gen,
    gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
                x, &base, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round({x_old}, \
&{base}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
                x, &base, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round({x_old}, \
&{base:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
                &x, &base, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(&{x}, \
&{base}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
                &x, &base, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(&{x}, \
&{base:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(\
        GaussianRational, &BigExponentFloat, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(\
                GaussianRational, &BigExponentFloat, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, base, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
                            x, &base, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(\
                &GaussianRational, &BigExponentFloat, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, base, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
                            &x, &base, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in gaussian_rational_big_exponent_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
                x, &base, prec_re, prec_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec({x_old}, &{base}, \
            {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in gaussian_rational_big_exponent_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
                x, &base, prec_re, prec_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec({x_old}, &{base:#x}, \
            {prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in gaussian_rational_big_exponent_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
                &x, &base, prec_re, prec_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(&{x}, &{base}, \
            {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in gaussian_rational_big_exponent_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
                &x, &base, prec_re, prec_im,
            );
        println!(
            "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(&{x}, &{base:#x}, \
            {prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(\
        GaussianRational, &BigExponentFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_big_exponent_float_base_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(\
                GaussianRational, &BigExponentFloat, u64, u64)",
                &mut |(x, base, prec_re, prec_im)| {
                    no_out!(
                        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
                            x, &base, prec_re, prec_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::\
log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(\
                &GaussianRational, &BigExponentFloat, u64, u64)",
                &mut |(x, base, prec_re, prec_im)| {
                    no_out!(
                        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
                            &x, &base, prec_re, prec_im
                        )
                    );
                },
            ),
        ],
    );
}
