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
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_pair_gen,
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_3,
    complex_float_gaussian_rational_part_precs_gen, complex_float_gaussian_rational_rms_gen_var_3,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_mul_gaussian_rational);
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_debug);
    register_demo!(runner, demo_gaussian_rational_mul_complex_float);
    register_demo!(runner, demo_gaussian_rational_mul_complex_float_debug);
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_val_ref);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_val_ref_debug
    );
    register_demo!(runner, demo_gaussian_rational_mul_complex_float_ref_val);
    register_demo!(
        runner,
        demo_gaussian_rational_mul_complex_float_ref_val_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_ref_val);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_ref_val_debug
    );
    register_demo!(runner, demo_gaussian_rational_mul_complex_float_val_ref);
    register_demo!(
        runner,
        demo_gaussian_rational_mul_complex_float_val_ref_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_ref_ref);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_ref_ref_debug
    );
    register_demo!(runner, demo_gaussian_rational_mul_complex_float_ref_ref);
    register_demo!(
        runner,
        demo_gaussian_rational_mul_complex_float_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_assign);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_assign_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_assign_ref);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_assign_ref_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_prec_round);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_assign_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_round_assign_ref_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_prec);
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_prec_debug);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_prec_assign);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_assign_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_prec_assign_ref_debug
    );
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_round);
    register_demo!(runner, demo_complex_float_mul_gaussian_rational_round_debug);
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_val_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_val_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_ref_val
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_ref_val_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_ref_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_ref_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_assign_ref
    );
    register_demo!(
        runner,
        demo_complex_float_mul_gaussian_rational_round_assign_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_gaussian_rational_mul_complex_float_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_mul_gaussian_rational_round_assign_evaluation_strategy
    );
}

fn demo_complex_float_mul_gaussian_rational(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x * y;
        println!("({x_old}) * ({y_old}) = {z}");
    }
}

fn demo_complex_float_mul_gaussian_rational_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x * y;
        println!(
            "({:#x}) * ({y_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_gaussian_rational_mul_complex_float(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = y * x;
        println!("({y_old}) * ({x_old}) = {z}");
    }
}

fn demo_gaussian_rational_mul_complex_float_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = y * x;
        println!(
            "({y_old}) * ({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x * &y;
        println!("({x_old}) * &({y}) = {z}");
    }
}

fn demo_complex_float_mul_gaussian_rational_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x * &y;
        println!(
            "({:#x}) * &({y}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_gaussian_rational_mul_complex_float_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = &y * x;
        println!("&({y}) * ({x_old}) = {z}");
    }
}

fn demo_gaussian_rational_mul_complex_float_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = &y * x;
        println!(
            "&({y}) * ({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = &x * y;
        println!("&({x}) * ({y_old}) = {z}");
    }
}

fn demo_complex_float_mul_gaussian_rational_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = &x * y;
        println!(
            "&({:#x}) * ({y_old}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_gaussian_rational_mul_complex_float_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = y * &x;
        println!("({y_old}) * &({x}) = {z}");
    }
}

fn demo_gaussian_rational_mul_complex_float_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let z = y * &x;
        println!(
            "({y_old}) * &({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = &x * &y;
        println!("&({x}) * &({y}) = {z}");
    }
}

fn demo_complex_float_mul_gaussian_rational_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = &x * &y;
        println!(
            "&({:#x}) * &({y}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_gaussian_rational_mul_complex_float_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = &y * &x;
        println!("&({y}) * &({x}) = {z}");
    }
}

fn demo_gaussian_rational_mul_complex_float_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = &y * &x;
        println!(
            "&({y}) * &({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x *= y;
        println!("x := {x_old}; x *= ({y_old}); x = {x}");
    }
}

fn demo_complex_float_mul_gaussian_rational_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        x *= y;
        println!(
            "x := {:#x}; x *= ({y_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x *= &y;
        println!("x := {x_old}; x *= &({y}); x = {x}");
    }
}

fn demo_complex_float_mul_gaussian_rational_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y) in complex_float_gaussian_rational_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x *= &y;
        println!(
            "x := {:#x}; x *= &({y}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_gaussian_rational_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat * GaussianRational",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat * GaussianRational", &mut |(x, y)| {
                no_out!(x * y);
            }),
            ("ComplexFloat * &GaussianRational", &mut |(x, y)| {
                no_out!(x * &y);
            }),
            ("&ComplexFloat * GaussianRational", &mut |(x, y)| {
                no_out!(&x * y);
            }),
            ("&ComplexFloat * &GaussianRational", &mut |(x, y)| {
                no_out!(&x * &y);
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_gaussian_rational_mul_complex_float_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "GaussianRational * ComplexFloat",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("GaussianRational * ComplexFloat", &mut |(x, y)| {
                no_out!(y * x);
            }),
            ("&GaussianRational * ComplexFloat", &mut |(x, y)| {
                no_out!(&y * x);
            }),
            ("GaussianRational * &ComplexFloat", &mut |(x, y)| {
                no_out!(y * &x);
            }),
            ("&GaussianRational * &ComplexFloat", &mut |(x, y)| {
                no_out!(&y * &x);
            }),
        ],
    );
}

fn benchmark_complex_float_mul_gaussian_rational_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat *= GaussianRational",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat *= GaussianRational", &mut |(mut x, y)| {
                no_out!(x *= y);
            }),
            ("ComplexFloat *= &GaussianRational", &mut |(mut x, y)| {
                no_out!(x *= &y);
            }),
        ],
    );
}

fn demo_complex_float_mul_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).mul_gaussian_rational_prec_round({y_old}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).mul_gaussian_rational_prec_round({y_old}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.mul_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).mul_gaussian_rational_prec_round_val_ref(&{y}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.mul_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).mul_gaussian_rational_prec_round_val_ref(&{y}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) =
            x.mul_gaussian_rational_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).mul_gaussian_rational_prec_round_ref_val({y_old}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) =
            x.mul_gaussian_rational_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).mul_gaussian_rational_prec_round_ref_val({y_old}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            x.mul_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).mul_gaussian_rational_prec_round_ref_ref(&{y}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            x.mul_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).mul_gaussian_rational_prec_round_ref_ref(&{y}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) =
            x.mul_gaussian_rational_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.mul_gaussian_rational_prec_round_assign({y_old}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) =
            x.mul_gaussian_rational_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.mul_gaussian_rational_prec_round_assign({y_old}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.mul_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.mul_gaussian_rational_prec_round_assign_ref(&{y}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.mul_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.mul_gaussian_rational_prec_round_assign_ref(&{y}, {prec_re}, \
             {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_gaussian_rational_prec_round(GaussianRational, u64, u64, \
         RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.mul_gaussian_rational_prec_round",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_prec_round(y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_round_val_ref",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_prec_round_val_ref(
                        &y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_round_ref_val",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_prec_round_ref_val(
                        y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_round_ref_ref",
                &mut |(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_prec_round_ref_ref(
                        &y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_gaussian_rational_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_gaussian_rational_prec_round_assign(GaussianRational, \
         u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_part_precs_and_rms_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.mul_gaussian_rational_prec_round_assign",
                &mut |(mut x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_prec_round_assign(
                        y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_round_assign_ref",
                &mut |(mut x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_prec_round_assign_ref(
                        &y, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn demo_complex_float_mul_gaussian_rational_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec(y, prec_re, prec_im);
        println!(
            "({x_old}).mul_gaussian_rational_prec({y_old}, {prec_re}, {prec_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec(y, prec_re, prec_im);
        println!(
            "({:#x}).mul_gaussian_rational_prec({y_old}, {prec_re}, {prec_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_val_ref(&y, prec_re, prec_im);
        println!(
            "({x_old}).mul_gaussian_rational_prec_val_ref(&{y}, {prec_re}, {prec_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_val_ref(&y, prec_re, prec_im);
        println!(
            "({:#x}).mul_gaussian_rational_prec_val_ref(&{y}, {prec_re}, {prec_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_val(y, prec_re, prec_im);
        println!(
            "(&{x}).mul_gaussian_rational_prec_ref_val({y_old}, {prec_re}, {prec_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_val(y, prec_re, prec_im);
        println!(
            "(&{:#x}).mul_gaussian_rational_prec_ref_val({y_old}, {prec_re}, {prec_im}) \
             = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
        println!(
            "(&{x}).mul_gaussian_rational_prec_ref_ref(&{y}, {prec_re}, {prec_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
        println!(
            "(&{:#x}).mul_gaussian_rational_prec_ref_ref(&{y}, {prec_re}, {prec_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_prec_assign(y, prec_re, prec_im);
        println!(
            "x := {x_old}; x.mul_gaussian_rational_prec_assign({y_old}, {prec_re}, \
             {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_prec_assign(y, prec_re, prec_im);
        println!(
            "x := {:#x}; x.mul_gaussian_rational_prec_assign({y_old}, {prec_re}, \
             {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
        println!(
            "x := {x_old}; x.mul_gaussian_rational_prec_assign_ref(&{y}, {prec_re}, \
             {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im) in complex_float_gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
        println!(
            "x := {:#x}; x.mul_gaussian_rational_prec_assign_ref(&{y}, {prec_re}, \
             {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_gaussian_rational_prec(GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.mul_gaussian_rational_prec",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.mul_gaussian_rational_prec(y, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_val_ref",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.mul_gaussian_rational_prec_val_ref(&y, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_ref_val",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.mul_gaussian_rational_prec_ref_val(y, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_ref_ref",
                &mut |(x, y, prec_re, prec_im)| {
                    no_out!(x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_gaussian_rational_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_gaussian_rational_prec_assign(GaussianRational, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.mul_gaussian_rational_prec_assign",
                &mut |(mut x, y, prec_re, prec_im)| {
                    no_out!(x.mul_gaussian_rational_prec_assign(y, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_prec_assign_ref",
                &mut |(mut x, y, prec_re, prec_im)| {
                    no_out!(x.mul_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_mul_gaussian_rational_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_round(y, rm_re, rm_im);
        println!(
            "({x_old}).mul_gaussian_rational_round({y_old}, {rm_re}, {rm_im}) = ({z}, \
             {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_round(y, rm_re, rm_im);
        println!(
            "({:#x}).mul_gaussian_rational_round({y_old}, {rm_re}, {rm_im}) = ({:#x}, \
             {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_round_val_ref(&y, rm_re, rm_im);
        println!(
            "({x_old}).mul_gaussian_rational_round_val_ref(&{y}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_round_val_ref(&y, rm_re, rm_im);
        println!(
            "({:#x}).mul_gaussian_rational_round_val_ref(&{y}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_val(y, rm_re, rm_im);
        println!(
            "(&{x}).mul_gaussian_rational_round_ref_val({y_old}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_val(y, rm_re, rm_im);
        println!(
            "(&{:#x}).mul_gaussian_rational_round_ref_val({y_old}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_ref(&y, rm_re, rm_im);
        println!(
            "(&{x}).mul_gaussian_rational_round_ref_ref(&{y}, {rm_re}, {rm_im}) = ({z}, \
             {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_ref(&y, rm_re, rm_im);
        println!(
            "(&{:#x}).mul_gaussian_rational_round_ref_ref(&{y}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_round_assign(y, rm_re, rm_im);
        println!(
            "x := {x_old}; x.mul_gaussian_rational_round_assign({y_old}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_round_assign(y, rm_re, rm_im);
        println!(
            "x := {:#x}; x.mul_gaussian_rational_round_assign({y_old}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        println!(
            "x := {x_old}; x.mul_gaussian_rational_round_assign_ref(&{y}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_mul_gaussian_rational_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, rm_re, rm_im) in complex_float_gaussian_rational_rms_gen_var_3()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.mul_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        println!(
            "x := {:#x}; x.mul_gaussian_rational_round_assign_ref(&{y}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_gaussian_rational_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_gaussian_rational_round(GaussianRational, RoundingMode, \
         RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_rms_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.mul_gaussian_rational_round",
                &mut |(x, y, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_round(y, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_round_val_ref",
                &mut |(x, y, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_round_val_ref(&y, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_round_ref_val",
                &mut |(x, y, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_round_ref_val(y, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_round_ref_ref",
                &mut |(x, y, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_round_ref_ref(&y, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_mul_gaussian_rational_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.mul_gaussian_rational_round_assign(GaussianRational, \
         RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gaussian_rational_rms_gen_var_3().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.mul_gaussian_rational_round_assign",
                &mut |(mut x, y, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_round_assign(y, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.mul_gaussian_rational_round_assign_ref",
                &mut |(mut x, y, rm_re, rm_im)| {
                    no_out!(x.mul_gaussian_rational_round_assign_ref(&y, rm_re, rm_im));
                },
            ),
        ],
    );
}
