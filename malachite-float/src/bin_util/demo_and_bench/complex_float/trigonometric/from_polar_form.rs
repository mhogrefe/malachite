// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::trigonometric::traits::FromPolarForm;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    pair_float_max_complexity_bucketer, quadruple_1_2_float_max_complexity_bucketer,
    quintuple_1_2_float_max_complexity_bucketer, septuple_1_2_float_max_complexity_bucketer,
    sextuple_1_2_float_max_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    float_pair_gen, float_pair_part_precs_and_rms_gen_var_1,
    float_pair_part_precs_and_rms_gen_var_2, float_pair_part_precs_gen,
    float_pair_period_part_precs_and_rms_gen, float_pair_period_part_precs_gen,
    float_pair_period_rms_gen, float_pair_rms_gen_var_1, float_pair_rms_gen_var_2,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_from_polar_form);
    register_demo!(runner, demo_complex_float_from_polar_form_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_ref);
    register_demo!(runner, demo_complex_float_from_polar_form_ref_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_prec_round);
    register_demo!(runner, demo_complex_float_from_polar_form_prec_round_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_from_polar_form_prec);
    register_demo!(runner, demo_complex_float_from_polar_form_prec_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_prec_ref);
    register_demo!(runner, demo_complex_float_from_polar_form_prec_ref_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_round);
    register_demo!(runner, demo_complex_float_from_polar_form_round_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_round_ref);
    register_demo!(runner, demo_complex_float_from_polar_form_round_ref_debug);
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_from_polar_form_with_period_prec);
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_prec_ref_debug
    );
    register_demo!(runner, demo_complex_float_from_polar_form_with_period_round);
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_with_period_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_from_polar_form_pi_prec_round);
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_pi_prec_round_debug
    );
    register_demo!(runner, demo_complex_float_from_polar_form_pi_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_pi_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_from_polar_form_pi_prec);
    register_demo!(runner, demo_complex_float_from_polar_form_pi_prec_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_pi_prec_ref);
    register_demo!(runner, demo_complex_float_from_polar_form_pi_prec_ref_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_pi_round);
    register_demo!(runner, demo_complex_float_from_polar_form_pi_round_debug);
    register_demo!(runner, demo_complex_float_from_polar_form_pi_round_ref);
    register_demo!(
        runner,
        demo_complex_float_from_polar_form_pi_round_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_with_period_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_with_period_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_with_period_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_pi_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_pi_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_polar_form_pi_round_evaluation_strategy
    );
}

fn demo_complex_float_from_polar_form(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta) in float_pair_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let z = ComplexFloat::from_polar_form(r, theta);
        println!("ComplexFloat::from_polar_form({r_old}, {theta_old}) = {z}");
    }
}

fn demo_complex_float_from_polar_form_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta) in float_pair_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let z = ComplexFloat::from_polar_form(r, theta);
        println!(
            "ComplexFloat::from_polar_form({:#x}, {:#x}) = {:#x}",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta) in float_pair_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::from_polar_form(&r, &theta);
        println!("ComplexFloat::from_polar_form(&{r}, &{theta}) = {z}");
    }
}

fn demo_complex_float_from_polar_form_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta) in float_pair_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::from_polar_form(&r, &theta);
        println!(
            "ComplexFloat::from_polar_form(&{:#x}, &{:#x}) = {:#x}",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form(Float, Float)",
        BenchmarkType::EvaluationStrategy,
        float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form(Float, Float)",
                &mut |(r, theta)| {
                    no_out!(ComplexFloat::from_polar_form(r, theta));
                },
            ),
            (
                "ComplexFloat::from_polar_form(&Float, &Float)",
                &mut |(r, theta)| {
                    no_out!(ComplexFloat::from_polar_form(&r, &theta));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_prec_round(r, theta, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_prec_round({r_old}, {theta_old}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_prec_round(r, theta, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_prec_round({:#x}, {:#x}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_prec_round_ref(&{r}, &{theta}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_prec_round_ref(&{:#x}, &{:#x}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_prec_round(Float, Float, u64, u64, \
RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_pair_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_prec_round(Float, Float, u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_prec_round(
                        r, theta, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_prec_round_ref(&Float, &Float, u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_prec_round_ref(
                        &r, &theta, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_prec({r_old}, {theta_old}, {prec_re}, \
{prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_prec({:#x}, {:#x}, {prec_re}, {prec_im}) = \
({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_ref(&r, &theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_prec_ref(&{r}, &{theta}, {prec_re}, \
{prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_ref(&r, &theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_prec_ref(&{:#x}, &{:#x}, {prec_re}, \
{prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_prec(Float, Float, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        float_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_prec(Float, Float, u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(ComplexFloat::from_polar_form_prec(
                        r, theta, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_prec_ref(&Float, &Float, u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(ComplexFloat::from_polar_form_prec_ref(
                        &r, &theta, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_1().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_round(r, theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_round({r_old}, {theta_old}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_1().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_round(r, theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_round({:#x}, {:#x}, {rm_re}, {rm_im}) = \
({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_1().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_round_ref(&r, &theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_round_ref(&{r}, &{theta}, {rm_re}, {rm_im}) \
= ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_1().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_round_ref(&r, &theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_round_ref(&{:#x}, &{:#x}, {rm_re}, {rm_im}) \
= ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_round(Float, Float, RoundingMode, \
RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_pair_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_round(Float, Float, RoundingMode, \
RoundingMode)",
                &mut |(r, theta, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_round(r, theta, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat::from_polar_form_round_ref(&Float, &Float, RoundingMode, \
RoundingMode)",
                &mut |(r, theta, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_round_ref(
                        &r, &theta, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_with_period_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in float_pair_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round(
            r, theta, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_with_period_prec_round({r_old}, {theta_old}, \
{u}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in float_pair_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round(
            r, theta, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_with_period_prec_round({:#x}, {:#x}, {u}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in float_pair_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
            &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_with_period_prec_round_ref(&{r}, &{theta}, \
{u}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im, rm_re, rm_im) in float_pair_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
            &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_with_period_prec_round_ref(&{:#x}, &{:#x}, \
{u}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_with_period_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_with_period_prec_round(Float, Float, u64, \
u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_pair_period_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &septuple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_with_period_prec_round(Float, Float, u64, \
u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_with_period_prec_round(
                        r, theta, u, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_with_period_prec_round_ref(&Float, &Float, \
u64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(r, theta, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_with_period_prec_round_ref(
                        &r, &theta, u, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_with_period_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in float_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_prec(r, theta, u, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_prec({r_old}, {theta_old}, {u}, \
{prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in float_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_prec(r, theta, u, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_prec({:#x}, {:#x}, {u}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in float_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, u, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_prec_ref(&{r}, &{theta}, {u}, \
{prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, prec_re, prec_im) in float_pair_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, u, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_prec_ref(&{:#x}, &{:#x}, {u}, \
{prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_with_period_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_with_period_prec(Float, Float, u64, u64, \
u64)",
        BenchmarkType::EvaluationStrategy,
        float_pair_period_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_with_period_prec(Float, Float, u64, u64, \
u64)",
                &mut |(r, theta, u, prec_re, prec_im)| {
                    no_out!(ComplexFloat::from_polar_form_with_period_prec(
                        r, theta, u, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_with_period_prec_ref(&Float, &Float, u64, \
u64, u64)",
                &mut |(r, theta, u, prec_re, prec_im)| {
                    no_out!(ComplexFloat::from_polar_form_with_period_prec_ref(
                        &r, &theta, u, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_with_period_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, rm_re, rm_im) in float_pair_period_rms_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_round(r, theta, u, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_round({r_old}, {theta_old}, {u}, \
{rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, rm_re, rm_im) in float_pair_period_rms_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_round(r, theta, u, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_round({:#x}, {:#x}, {u}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, rm_re, rm_im) in float_pair_period_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, u, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_round_ref(&{r}, &{theta}, {u}, \
{rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_with_period_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, u, rm_re, rm_im) in float_pair_period_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, u, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_with_period_round_ref(&{:#x}, &{:#x}, {u}, \
{rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_with_period_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_with_period_round(Float, Float, u64, \
RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_pair_period_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_with_period_round(Float, Float, u64, \
RoundingMode, RoundingMode)",
                &mut |(r, theta, u, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_with_period_round(
                        r, theta, u, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_with_period_round_ref(&Float, &Float, u64, \
RoundingMode, RoundingMode)",
                &mut |(r, theta, u, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_with_period_round_ref(
                        &r, &theta, u, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_pi_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_pi_prec_round(r, theta, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_pi_prec_round({r_old}, {theta_old}, \
{prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_pi_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_pi_prec_round(r, theta, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_pi_prec_round({:#x}, {:#x}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_pi_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_pi_prec_round_ref(&{r}, &{theta}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_pi_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im, rm_re, rm_im) in float_pair_part_precs_and_rms_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_round_ref(
            &r, &theta, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_polar_form_pi_prec_round_ref(&{:#x}, &{:#x}, {prec_re}, \
{prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_pi_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_pi_prec_round(Float, Float, u64, u64, \
RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_pair_part_precs_and_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_pi_prec_round(Float, Float, u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_pi_prec_round(
                        r, theta, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_pi_prec_round_ref(&Float, &Float, u64, u64, \
RoundingMode, RoundingMode)",
                &mut |(r, theta, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_pi_prec_round_ref(
                        &r, &theta, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_pi_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_pi_prec({r_old}, {theta_old}, {prec_re}, \
{prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_pi_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec(r, theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_pi_prec({:#x}, {:#x}, {prec_re}, {prec_im}) \
= ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_pi_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_pi_prec_ref(&{r}, &{theta}, {prec_re}, \
{prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_pi_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, prec_re, prec_im) in float_pair_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, prec_re, prec_im);
        println!(
            "ComplexFloat::from_polar_form_pi_prec_ref(&{:#x}, &{:#x}, {prec_re}, \
{prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_pi_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_pi_prec(Float, Float, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        float_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_pi_prec(Float, Float, u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(ComplexFloat::from_polar_form_pi_prec(
                        r, theta, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_pi_prec_ref(&Float, &Float, u64, u64)",
                &mut |(r, theta, prec_re, prec_im)| {
                    no_out!(ComplexFloat::from_polar_form_pi_prec_ref(
                        &r, &theta, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_from_polar_form_pi_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_2().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_round(r, theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_pi_round({r_old}, {theta_old}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_pi_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_2().get(gm, config).take(limit) {
        let r_old = r.clone();
        let theta_old = theta.clone();
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_round(r, theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_pi_round({:#x}, {:#x}, {rm_re}, {rm_im}) = \
({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r_old),
            ComparableFloatRef(&theta_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_from_polar_form_pi_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_2().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_pi_round_ref(&{r}, &{theta}, {rm_re}, \
{rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_polar_form_pi_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (r, theta, rm_re, rm_im) in float_pair_rms_gen_var_2().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, rm_re, rm_im);
        println!(
            "ComplexFloat::from_polar_form_pi_round_ref(&{:#x}, &{:#x}, {rm_re}, \
{rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&r),
            ComparableFloatRef(&theta),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_from_polar_form_pi_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_polar_form_pi_round(Float, Float, RoundingMode, \
RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_pair_rms_gen_var_2().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_float_max_complexity_bucketer("r", "theta"),
        &mut [
            (
                "ComplexFloat::from_polar_form_pi_round(Float, Float, RoundingMode, \
RoundingMode)",
                &mut |(r, theta, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_pi_round(
                        r, theta, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::from_polar_form_pi_round_ref(&Float, &Float, RoundingMode, \
RoundingMode)",
                &mut |(r, theta, rm_re, rm_im)| {
                    no_out!(ComplexFloat::from_polar_form_pi_round_ref(
                        &r, &theta, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}
