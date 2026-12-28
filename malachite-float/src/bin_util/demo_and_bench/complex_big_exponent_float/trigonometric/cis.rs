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
    quadruple_1_big_exponent_float_complexity_bucketer,
    quintuple_1_big_exponent_float_complexity_bucketer,
    sextuple_1_big_exponent_float_complexity_bucketer,
    triple_1_big_exponent_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    big_exponent_float_cis_part_precs_and_rms_gen, big_exponent_float_cis_part_precs_gen,
    big_exponent_float_cis_pi_part_precs_and_rms_gen,
    big_exponent_float_cis_with_period_part_precs_and_rms_gen, big_exponent_float_part_precs_gen,
    big_exponent_float_period_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_cis_prec_round);
    register_demo!(runner, demo_complex_big_exponent_float_cis_prec_round_debug);
    register_demo!(runner, demo_complex_big_exponent_float_cis_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_cis_prec);
    register_demo!(runner, demo_complex_big_exponent_float_cis_prec_debug);
    register_demo!(runner, demo_complex_big_exponent_float_cis_prec_ref);
    register_demo!(runner, demo_complex_big_exponent_float_cis_prec_ref_debug);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_with_period_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_with_period_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_with_period_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_with_period_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_cis_with_period_prec);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_with_period_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_with_period_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_with_period_prec_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_cis_pi_prec_round);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_pi_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_pi_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_pi_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_big_exponent_float_cis_pi_prec);
    register_demo!(runner, demo_complex_big_exponent_float_cis_pi_prec_debug);
    register_demo!(runner, demo_complex_big_exponent_float_cis_pi_prec_ref);
    register_demo!(
        runner,
        demo_complex_big_exponent_float_cis_pi_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_cis_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_cis_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_cis_with_period_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_cis_with_period_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_cis_pi_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_cis_pi_prec_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_cis_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_prec_round({x_old}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_prec_round({x_old:#x}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_prec_round_ref(&{x}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_prec_round_ref(&{x:#x}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_cis_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::cis_prec_round(BigExponentFloat, u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_cis_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::cis_prec_round(BigExponentFloat, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexBigExponentFloat::cis_prec_round(
                        x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::cis_prec_round_ref(&BigExponentFloat, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexBigExponentFloat::cis_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_cis_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in big_exponent_float_cis_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_prec(x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_prec({x_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in big_exponent_float_cis_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_prec(x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_prec({x_old:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in big_exponent_float_cis_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_prec_ref(&{x}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in big_exponent_float_cis_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_prec_ref(&{x:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_cis_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::cis_prec(BigExponentFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_cis_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::cis_prec(BigExponentFloat, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::cis_prec(x, prec_re, prec_im));
                },
            ),
            (
                "ComplexBigExponentFloat::cis_prec_ref(&BigExponentFloat, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::cis_prec_ref(&x, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_cis_with_period_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in
        big_exponent_float_cis_with_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_prec_round(
            x, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec_round({x_old}, {u}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_with_period_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in
        big_exponent_float_cis_with_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_prec_round(
            x, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec_round({x_old:#x}, {u}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_with_period_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in
        big_exponent_float_cis_with_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_prec_round_ref(
            &x, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec_round_ref(&{x}, {u}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_with_period_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in
        big_exponent_float_cis_with_period_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_prec_round_ref(
            &x, u, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec_round_ref(&{x:#x}, {u}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_cis_with_period_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::cis_with_period_prec_round(BigExponentFloat, u64, u64, u64, \
        RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_cis_with_period_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::cis_with_period_prec_round(BigExponentFloat, u64, u64, \
                u64, RoundingMode, RoundingMode)",
                &mut |(x, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexBigExponentFloat::cis_with_period_prec_round(
                        x, u, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::cis_with_period_prec_round_ref(&BigExponentFloat, u64, \
                u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexBigExponentFloat::cis_with_period_prec_round_ref(
                        &x, u, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_cis_with_period_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im) in big_exponent_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_prec(x, u, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec({x_old}, {u}, {prec_re}, {prec_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_with_period_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im) in big_exponent_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_prec(x, u, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec({x_old:#x}, {u}, {prec_re}, {prec_im}) \
            = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_with_period_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im) in big_exponent_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec_ref(&{x}, {u}, {prec_re}, {prec_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_with_period_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im) in big_exponent_float_period_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_with_period_prec_ref(&{x:#x}, {u}, {prec_re}, {prec_im}) \
            = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_cis_with_period_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::cis_with_period_prec(BigExponentFloat, u64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_period_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::cis_with_period_prec(BigExponentFloat, u64, u64, u64)",
                &mut |(x, u, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::cis_with_period_prec(
                        x, u, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::cis_with_period_prec_ref(&BigExponentFloat, u64, u64, \
                u64)",
                &mut |(x, u, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::cis_with_period_prec_ref(
                        &x, u, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_cis_pi_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_pi_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec_round({x_old}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_pi_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_pi_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec_round({x_old:#x}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_pi_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec_round_ref(&{x}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_pi_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in big_exponent_float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec_round_ref(&{x:#x}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_cis_pi_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::cis_pi_prec_round(BigExponentFloat, u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_cis_pi_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::cis_pi_prec_round(BigExponentFloat, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexBigExponentFloat::cis_pi_prec_round(
                        x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexBigExponentFloat::cis_pi_prec_round_ref(&BigExponentFloat, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexBigExponentFloat::cis_pi_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_big_exponent_float_cis_pi_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_pi_prec(x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec({x_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_pi_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_pi_prec(x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec({x_old:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_pi_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_pi_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec_ref(&{x}, {prec_re}, {prec_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_cis_pi_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_pi_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::cis_pi_prec_ref(&{x:#x}, {prec_re}, {prec_im}) = ({z:#x}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_big_exponent_float_cis_pi_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::cis_pi_prec(BigExponentFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        big_exponent_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::cis_pi_prec(BigExponentFloat, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::cis_pi_prec(x, prec_re, prec_im));
                },
            ),
            (
                "ComplexBigExponentFloat::cis_pi_prec_ref(&BigExponentFloat, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexBigExponentFloat::cis_pi_prec_ref(
                        &x, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}
