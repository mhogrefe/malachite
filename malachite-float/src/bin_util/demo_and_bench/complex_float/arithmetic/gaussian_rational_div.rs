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
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_pair_gen,
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_5,
    complex_float_gaussian_rational_part_precs_gen, complex_float_gaussian_rational_rms_gen_var_5,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_gaussian_rational_div);
    register_demo!(runner, demo_complex_float_gaussian_rational_div_debug);
    register_demo!(runner, demo_complex_float_gaussian_rational_div_val_ref);
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_val_ref_debug
    );
    register_demo!(runner, demo_complex_float_gaussian_rational_div_ref_val);
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_ref_val_debug
    );
    register_demo!(runner, demo_complex_float_gaussian_rational_div_ref_ref);
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_gaussian_rational_div_prec_round);
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_round_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_gaussian_rational_div_prec);
    register_demo!(runner, demo_complex_float_gaussian_rational_div_prec_debug);
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_prec_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_gaussian_rational_div_round);
    register_demo!(runner, demo_complex_float_gaussian_rational_div_round_debug);
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_round_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_round_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_round_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_gaussian_rational_div_round_ref_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_gaussian_rational_div_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_gaussian_rational_div_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_gaussian_rational_div_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_gaussian_rational_div_round_evaluation_strategy
    );
}

fn demo_complex_float_gaussian_rational_div(gm: GenMode, config: &GenConfig, limit: usize) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x / y;
        println!("({x_old}) / ({y_old}) = {z}");
    }
}

fn demo_complex_float_gaussian_rational_div_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x / y;
        println!(
            "({x_old}) / ({:#x}) = {:#x}",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x / &y;
        println!("({x_old}) / &({y}) = {z}");
    }
}

fn demo_complex_float_gaussian_rational_div_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x / &y;
        println!(
            "({x_old}) / &({:#x}) = {:#x}",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = &x / y;
        println!("&({x}) / ({y_old}) = {z}");
    }
}

fn demo_complex_float_gaussian_rational_div_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = &x / y;
        println!(
            "&({x}) / ({:#x}) = {:#x}",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = &x / &y;
        println!("&({x}) / &({y}) = {z}");
    }
}

fn demo_complex_float_gaussian_rational_div_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = &x / &y;
        println!(
            "&({x}) / &({:#x}) = {:#x}",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_gaussian_rational_div_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational / ComplexFloat",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("y"),
        &mut [
            ("GaussianRational / ComplexFloat", &mut |(y, x)| {
                no_out!(x / y);
            }),
            ("GaussianRational / &ComplexFloat", &mut |(y, x)| {
                no_out!(x / &y);
            }),
            ("&GaussianRational / ComplexFloat", &mut |(y, x)| {
                no_out!(&x / y);
            }),
            ("&GaussianRational / &ComplexFloat", &mut |(y, x)| {
                no_out!(&x / &y);
            }),
        ],
    );
}

fn demo_complex_float_gaussian_rational_div_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_round(x, y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round({x_old}, {y_old}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_round(x, y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round({x_old}, {:#x}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_val_ref(
            x, &y, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round_val_ref({x_old}, &{y}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_val_ref(
            x, &y, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round_val_ref({x_old}, &{:#x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_ref_val(
            &x, y, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round_ref_val(&{x}, {y_old}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_ref_val(
            &x, y, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round_ref_val(&{x}, {:#x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_ref_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&{x}, &{y}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_ref_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&{x}, &{:#x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_gaussian_rational_div_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::gaussian_rational_div_prec_round(GaussianRational, \
         ComplexFloat, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_5().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("y"),
        &mut [
            (
                "ComplexFloat::gaussian_rational_div_prec_round",
                &mut |(y, x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec_round(
                        x, y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_prec_round_val_ref",
                &mut |(y, x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec_round_val_ref(
                        x, &y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_prec_round_ref_val",
                &mut |(y, x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec_round_ref_val(
                        &x, y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_prec_round_ref_ref",
                &mut |(y, x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec_round_ref_ref(
                        &x, &y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_gaussian_rational_div_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec(x, y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec({x_old}, {y_old}, {prec_re}, \
             {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec(x, y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec({x_old}, {:#x}, {prec_re}, \
             {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_val_ref(x, &y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_val_ref({x_old}, &{y}, {prec_re}, \
             {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_val_ref(x, &y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_val_ref({x_old}, &{:#x}, \
             {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_ref_val(&{x}, {y_old}, {prec_re}, \
             {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_ref_val(&{x}, {:#x}, {prec_re}, \
             {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_ref_ref(&{x}, &{y}, {prec_re}, \
             {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, prec_re, prec_im);
        println!(
            "ComplexFloat::gaussian_rational_div_prec_ref_ref(&{x}, &{:#x}, {prec_re}, \
             {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_gaussian_rational_div_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::gaussian_rational_div_prec(GaussianRational, ComplexFloat, \
         u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("y"),
        &mut [
            (
                "ComplexFloat::gaussian_rational_div_prec",
                &mut |(y, x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec(
                        x, y, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_prec_val_ref",
                &mut |(y, x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec_val_ref(
                        x, &y, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_prec_ref_val",
                &mut |(y, x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec_ref_val(
                        &x, y, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_prec_ref_ref",
                &mut |(y, x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_prec_ref_ref(
                        &x, &y, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_gaussian_rational_div_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_round(x, y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round({x_old}, {y_old}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_round(x, y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round({x_old}, {:#x}, {rm_re}, \
             {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_round_val_ref(x, &y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round_val_ref({x_old}, &{y}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_round_val_ref(x, &y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round_val_ref({x_old}, &{:#x}, \
             {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_round_ref_val(&x, y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round_ref_val(&{x}, {y_old}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_round_ref_val(&x, y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round_ref_val(&{x}, {:#x}, {rm_re}, \
             {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_gaussian_rational_div_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round_ref_ref(&{x}, &{y}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_gaussian_rational_div_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (y, x, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_5()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, rm_re, rm_im);
        println!(
            "ComplexFloat::gaussian_rational_div_round_ref_ref(&{x}, &{:#x}, {rm_re}, \
             {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_gaussian_rational_div_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::gaussian_rational_div_round(GaussianRational, ComplexFloat, \
         RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_rms_gen_var_5().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("y"),
        &mut [
            (
                "ComplexFloat::gaussian_rational_div_round",
                &mut |(y, x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_round(
                        x, y, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_round_val_ref",
                &mut |(y, x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_round_val_ref(
                        x, &y, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_round_ref_val",
                &mut |(y, x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_round_ref_val(
                        &x, y, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::gaussian_rational_div_round_ref_ref",
                &mut |(y, x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::gaussian_rational_div_round_ref_ref(
                        &x, &y, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}
