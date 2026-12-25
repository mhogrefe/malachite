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
    quadruple_1_2_rational_bit_bucketer, quintuple_1_2_rational_bit_bucketer,
    septuple_1_2_rational_bit_bucketer, sextuple_1_2_rational_bit_bucketer,
};
use malachite_float::test_util::generators::{
    rational_pair_part_precs_and_rms_gen_var_1, rational_pair_part_precs_and_rms_gen_var_2,
    rational_pair_part_precs_gen, rational_pair_period_part_precs_and_rms_gen,
    rational_pair_period_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_rational_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_ref_debug
    );

    register_bench!(runner, benchmark_complex_big_exponent_float_from_polar_form_rational_prec_round_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_from_polar_form_rational_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_from_polar_form_with_period_rational_prec_evaluation_strategy);
    register_bench!(runner, benchmark_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_from_polar_form_pi_rational_prec_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round(
            r, theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec_round({r_old}, \
{theta_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round(
            r, theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec_round({r_old}, \
{theta_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(&{r}, \
&{theta}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(&{r}, \
&{theta}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
{o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_from_polar_form_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_polar_form_rational_prec_round(Rational, \
Rational, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_pair_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_rational_bit_bucketer("r", "theta"),
        &mut [
            (
                "ComplexBigExponentFloat::from_polar_form_rational_prec_round(Rational, \
Rational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_rational_prec_round(
                            r, theta, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(&Rational, \
&Rational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
                            &r, &theta, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_rational_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec({r_old}, \
{theta_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_rational_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec({r_old}, \
{theta_old}, {prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_ref(
            &r, &theta, prec_re, prec_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec_ref(&{r}, &{theta}, \
{prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_ref(
            &r, &theta, prec_re, prec_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_rational_prec_ref(&{r}, &{theta}, \
{prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_from_polar_form_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_polar_form_rational_prec(Rational, Rational, \
u64, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_rational_bit_bucketer("r", "theta"),
        &mut [
            (
                "ComplexBigExponentFloat::from_polar_form_rational_prec(Rational, Rational, \
u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::from_polar_form_rational_prec(
                        r, theta, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::from_polar_form_rational_prec_ref(&Rational, \
&Rational, u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::from_polar_form_rational_prec_ref(
                        &r, &theta, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in
        rational_pair_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
                r, theta, u, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round({r_old}, \
{theta_old}, {u}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in
        rational_pair_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
                r, theta, u, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round({r_old}, \
{theta_old}, {u}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in
        rational_pair_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
                &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(&{r}, \
&{theta}, {u}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in
        rational_pair_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
                &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(&{r}, \
&{theta}, {u}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, \
{o_re:?}, {o_im:?})"
        );
    }
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_from_polar_form_with_period_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(Rational, \
Rational, u64, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_pair_period_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &septuple_1_2_rational_bit_bucketer("r", "theta"),
        &mut [
            (
                "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(\
                Rational, \
Rational, u64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
                            r, theta, u, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(\
                &Rational, \
&Rational, u64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexBigExponentFloat::
                        from_polar_form_with_period_rational_prec_round_ref(
                            &r, &theta, u, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in rational_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
            r, theta, u, prec_re, prec_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec({r_old}, \
{theta_old}, {u}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in rational_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
            r, theta, u, prec_re, prec_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec({r_old}, \
{theta_old}, {u}, {prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in rational_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
                &r, &theta, u, prec_re, prec_im,
            );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(&{r}, \
&{theta}, {u}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_with_period_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in rational_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
                &r, &theta, u, prec_re, prec_im,
            );
        println!(
            "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(&{r}, \
&{theta}, {u}, {prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_from_polar_form_with_period_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(Rational, \
Rational, u64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_pair_period_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_2_rational_bit_bucketer("r", "theta"),
        &mut [
            (
                "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(Rational, \
Rational, u64, u64, u64)",
                &mut |(r, theta, u, prec_re, prec_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
                            r, theta, u, prec_re, prec_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(&Rational, \
&Rational, u64, u64, u64)",
                &mut |(r, theta, u, prec_re, prec_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
                            &r, &theta, u, prec_re, prec_im
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
            r, theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round({r_old}, \
{theta_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
            r, theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round({r_old}, \
{theta_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(&{r}, \
&{theta}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
{o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in rational_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(&{r}, \
&{theta}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
{o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_from_polar_form_pi_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(Rational, \
Rational, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        rational_pair_part_precs_and_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_rational_bit_bucketer("r", "theta"),
        &mut [
            (
                "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(Rational, \
Rational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
                            r, theta, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
            (
                "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(&Rational, \
&Rational, u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
                            &r, &theta, prec_re, prec_im, rm_re, rm_im
                        )
                    );
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_pi_rational_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec({r_old}, \
{theta_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::from_polar_form_pi_rational_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec({r_old}, \
{theta_old}, {prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(
            &r, &theta, prec_re, prec_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(&{r}, \
&{theta}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_polar_form_pi_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in rational_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(
            &r, &theta, prec_re, prec_im,
        );
        println!(
            "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(&{r}, \
&{theta}, {prec_re}, {prec_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_from_polar_form_pi_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_polar_form_pi_rational_prec(Rational, \
Rational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        rational_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_rational_bit_bucketer("r", "theta"),
        &mut [
            (
                "ComplexBigExponentFloat::from_polar_form_pi_rational_prec(Rational, \
Rational, u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::from_polar_form_pi_rational_prec(
                        r, theta, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(&Rational, \
&Rational, u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(
                        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(
                            &r, &theta, prec_re, prec_im
                        )
                    );
                },
            ),
        ],
    );
}
