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
    quintuple_1_gaussian_rational_bit_bucketer, triple_1_gaussian_rational_bit_bucketer,
};
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_gen, gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_float_sinh_cosh_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_sinh_cosh_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_sinh_cosh_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_sinh_cosh_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(runner, demo_complex_float_sinh_cosh_gaussian_rational_prec);
    register_demo!(
        runner,
        demo_complex_float_sinh_cosh_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_sinh_cosh_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_sinh_cosh_gaussian_rational_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_sinh_cosh_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_sinh_cosh_gaussian_rational_prec_evaluation_strategy
    );
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec_round({x_old}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({sinh}, {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec_round(x, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec_round({x_old}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({:#x}, {:#x}, {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(&{x}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({sinh}, {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in
        gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(&{x}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({:#x}, {:#x}, {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sinh_cosh_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::sinh_cosh_gaussian_rational_prec_round(GaussianRational, u64, u64, \
        RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexFloat::sinh_cosh_gaussian_rational_prec_round(GaussianRational, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::sinh_cosh_gaussian_rational_prec_round(
                        x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(&GaussianRational, u64, \
                u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec({x_old}, {prec_re}, {prec_im}) = (\
            {sinh}, {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec({x_old}, {prec_re}, {prec_im}) = (\
            {:#x}, {:#x}, {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&{x}, {prec_re}, {prec_im}) = (\
            {sinh}, {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&{x}, {prec_re}, {prec_im}) = (\
            {:#x}, {:#x}, {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sinh_cosh_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::sinh_cosh_gaussian_rational_prec(GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexFloat::sinh_cosh_gaussian_rational_prec(GaussianRational, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::sinh_cosh_gaussian_rational_prec(
                        x, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&GaussianRational, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(
                        &x, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}
