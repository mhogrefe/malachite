// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::trigonometric::traits::Cis;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    float_complexity_bucketer, quadruple_1_float_complexity_bucketer,
    quintuple_1_float_complexity_bucketer, sextuple_1_float_complexity_bucketer,
    triple_1_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    float_cis_part_precs_and_rms_gen, float_cis_pi_part_precs_and_rms_gen, float_cis_pi_rms_gen,
    float_cis_rms_gen, float_cis_with_period_part_precs_and_rms_gen, float_cis_with_period_rms_gen,
    float_gen, float_part_precs_gen, float_period_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_cis);
    register_demo!(runner, demo_complex_float_cis_debug);
    register_demo!(runner, demo_complex_float_cis_ref);
    register_demo!(runner, demo_complex_float_cis_ref_debug);
    register_demo!(runner, demo_complex_float_cis_prec_round);
    register_demo!(runner, demo_complex_float_cis_prec_round_debug);
    register_demo!(runner, demo_complex_float_cis_prec_round_ref);
    register_demo!(runner, demo_complex_float_cis_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_cis_prec);
    register_demo!(runner, demo_complex_float_cis_prec_debug);
    register_demo!(runner, demo_complex_float_cis_prec_ref);
    register_demo!(runner, demo_complex_float_cis_prec_ref_debug);
    register_demo!(runner, demo_complex_float_cis_round);
    register_demo!(runner, demo_complex_float_cis_round_debug);
    register_demo!(runner, demo_complex_float_cis_round_ref);
    register_demo!(runner, demo_complex_float_cis_round_ref_debug);
    register_demo!(runner, demo_complex_float_cis_with_period_prec_round);
    register_demo!(runner, demo_complex_float_cis_with_period_prec_round_debug);
    register_demo!(runner, demo_complex_float_cis_with_period_prec_round_ref);
    register_demo!(
        runner,
        demo_complex_float_cis_with_period_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_cis_with_period_prec);
    register_demo!(runner, demo_complex_float_cis_with_period_prec_debug);
    register_demo!(runner, demo_complex_float_cis_with_period_prec_ref);
    register_demo!(runner, demo_complex_float_cis_with_period_prec_ref_debug);
    register_demo!(runner, demo_complex_float_cis_with_period_round);
    register_demo!(runner, demo_complex_float_cis_with_period_round_debug);
    register_demo!(runner, demo_complex_float_cis_with_period_round_ref);
    register_demo!(runner, demo_complex_float_cis_with_period_round_ref_debug);
    register_demo!(runner, demo_complex_float_cis_pi_prec_round);
    register_demo!(runner, demo_complex_float_cis_pi_prec_round_debug);
    register_demo!(runner, demo_complex_float_cis_pi_prec_round_ref);
    register_demo!(runner, demo_complex_float_cis_pi_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_cis_pi_prec);
    register_demo!(runner, demo_complex_float_cis_pi_prec_debug);
    register_demo!(runner, demo_complex_float_cis_pi_prec_ref);
    register_demo!(runner, demo_complex_float_cis_pi_prec_ref_debug);
    register_demo!(runner, demo_complex_float_cis_pi_round);
    register_demo!(runner, demo_complex_float_cis_pi_round_debug);
    register_demo!(runner, demo_complex_float_cis_pi_round_ref);
    register_demo!(runner, demo_complex_float_cis_pi_round_ref_debug);

    register_bench!(runner, benchmark_complex_float_cis_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_float_cis_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_cis_prec_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_float_cis_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_cis_with_period_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_cis_with_period_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_cis_with_period_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_cis_pi_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_cis_pi_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_cis_pi_round_evaluation_strategy
    );
}

fn demo_complex_float_cis(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = ComplexFloat::cis(x);
        println!("ComplexFloat::cis({x_old}) = {z}");
    }
}

fn demo_complex_float_cis_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = ComplexFloat::cis(x);
        println!(
            "ComplexFloat::cis({:#x}) = {:#x}",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in float_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::cis(&x);
        println!("ComplexFloat::cis(&{x}) = {z}");
    }
}

fn demo_complex_float_cis_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in float_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::cis(&x);
        println!(
            "ComplexFloat::cis(&{:#x}) = {:#x}",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis(Float)",
        BenchmarkType::EvaluationStrategy,
        float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat::cis(Float)", &mut |x| {
                no_out!(ComplexFloat::cis(x));
            }),
            ("ComplexFloat::cis(&Float)", &mut |x| {
                no_out!(ComplexFloat::cis(&x));
            }),
        ],
    );
}

fn demo_complex_float_cis_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_prec_round({x_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_prec_round({:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_prec_round_ref(&{x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_prec_round_ref(&{:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_prec_round(Float, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_cis_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_prec_round(Float, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_prec_round(
                        x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::cis_prec_round_ref(&Float, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_prec({x_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_prec({:#x}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_prec_ref(&{x}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_prec_ref(&{:#x}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_prec(Float, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_prec(Float, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::cis_prec(x, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat::cis_prec_ref(&Float, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::cis_prec_ref(&x, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_round(x, rm_re, rm_im);
        println!("ComplexFloat::cis_round({x_old}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_cis_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_round(x, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_round({:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_round_ref(&x, rm_re, rm_im);
        println!("ComplexFloat::cis_round_ref(&{x}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_cis_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_round_ref(&x, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_round_ref(&{:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_round(Float, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_cis_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_round(Float, RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_round(x, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat::cis_round_ref(&Float, RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_round_ref(&x, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_with_period_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in float_cis_with_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexFloat::cis_with_period_prec_round(x, u, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_prec_round({x_old}, {u}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_with_period_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in float_cis_with_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexFloat::cis_with_period_prec_round(x, u, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_prec_round({:#x}, {u}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_with_period_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in float_cis_with_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::cis_with_period_prec_round_ref(&x, u, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_prec_round_ref(&{x}, {u}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_with_period_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im, rm_re, rm_im) in float_cis_with_period_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::cis_with_period_prec_round_ref(&x, u, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_prec_round_ref(&{:#x}, {u}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_with_period_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_with_period_prec_round(Float, u64, u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_cis_with_period_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_with_period_prec_round(Float, u64, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_with_period_prec_round(
                        x, u, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::cis_with_period_prec_round_ref(&Float, u64, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, u, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_with_period_prec_round_ref(
                        &x, u, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_with_period_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec_re, prec_im) in float_period_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec(x, u, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_with_period_prec({x_old}, {u}, {prec_re}, {prec_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_with_period_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec_re, prec_im) in float_period_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec(x, u, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_with_period_prec({:#x}, {u}, {prec_re}, {prec_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_with_period_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, prec_re, prec_im) in float_period_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_with_period_prec_ref(&{x}, {u}, {prec_re}, {prec_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_with_period_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, prec_re, prec_im) in float_period_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_with_period_prec_ref(&{:#x}, {u}, {prec_re}, {prec_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_with_period_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_with_period_prec(Float, u64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        float_period_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_with_period_prec(Float, u64, u64, u64)",
                &mut |(x, u, prec_re, prec_im)| {
                    no_out!(ComplexFloat::cis_with_period_prec(x, u, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat::cis_with_period_prec_ref(&Float, u64, u64, u64)",
                &mut |(x, u, prec_re, prec_im)| {
                    no_out!(ComplexFloat::cis_with_period_prec_ref(
                        &x, u, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_with_period_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, rm_re, rm_im) in float_cis_with_period_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_round(x, u, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_round({x_old}, {u}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_with_period_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, rm_re, rm_im) in float_cis_with_period_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_round(x, u, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_round({:#x}, {u}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_with_period_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, u, rm_re, rm_im) in float_cis_with_period_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_round_ref(&x, u, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_round_ref(&{x}, {u}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_with_period_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, u, rm_re, rm_im) in float_cis_with_period_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_with_period_round_ref(&x, u, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_with_period_round_ref(&{:#x}, {u}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_with_period_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_with_period_round(Float, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_cis_with_period_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_with_period_round(Float, u64, RoundingMode, RoundingMode)",
                &mut |(x, u, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_with_period_round(x, u, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat::cis_with_period_round_ref(&Float, u64, RoundingMode, RoundingMode)",
                &mut |(x, u, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_with_period_round_ref(&x, u, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_pi_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_prec_round({x_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_pi_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_prec_round({:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_pi_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_prec_round_ref(&{x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_pi_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in float_cis_pi_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_prec_round_ref(&{:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
            ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_pi_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_pi_prec_round(Float, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_cis_pi_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_pi_prec_round(Float, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_pi_prec_round(
                        x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::cis_pi_prec_round_ref(&Float, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_pi_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_pi_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_pi_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_pi_prec({x_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_pi_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_pi_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_pi_prec({:#x}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_pi_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_pi_prec_ref(&{x}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_pi_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::cis_pi_prec_ref(&{:#x}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_pi_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_pi_prec(Float, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_pi_prec(Float, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::cis_pi_prec(x, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat::cis_pi_prec_ref(&Float, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::cis_pi_prec_ref(&x, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_cis_pi_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_pi_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_pi_round(x, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_round({x_old}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_pi_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_pi_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::cis_pi_round(x, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_round({:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_cis_pi_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_pi_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_pi_round_ref(&x, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_round_ref(&{x}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_cis_pi_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in float_cis_pi_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = ComplexFloat::cis_pi_round_ref(&x, rm_re, rm_im);
        println!(
            "ComplexFloat::cis_pi_round_ref(&{:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_cis_pi_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::cis_pi_round(Float, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        float_cis_pi_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::cis_pi_round(Float, RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_pi_round(x, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat::cis_pi_round_ref(&Float, RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::cis_pi_round_ref(&x, rm_re, rm_im));
                },
            ),
        ],
    );
}
