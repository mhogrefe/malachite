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
    pair_complex_float_max_complexity_bucketer,
    quadruple_1_2_complex_float_max_complexity_bucketer,
    sextuple_1_2_complex_float_max_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_pair_gen, complex_float_pair_part_precs_and_rms_gen_var_4,
    complex_float_pair_part_precs_gen, complex_float_pair_rms_gen_var_4,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_div);
    register_demo!(runner, demo_complex_float_div_debug);
    register_demo!(runner, demo_complex_float_div_val_ref);
    register_demo!(runner, demo_complex_float_div_val_ref_debug);
    register_demo!(runner, demo_complex_float_div_ref_val);
    register_demo!(runner, demo_complex_float_div_ref_val_debug);
    register_demo!(runner, demo_complex_float_div_ref_ref);
    register_demo!(runner, demo_complex_float_div_ref_ref_debug);
    register_demo!(runner, demo_complex_float_div_assign);
    register_demo!(runner, demo_complex_float_div_assign_debug);
    register_demo!(runner, demo_complex_float_div_assign_ref);
    register_demo!(runner, demo_complex_float_div_assign_ref_debug);
    register_demo!(runner, demo_complex_float_div_prec_round);
    register_demo!(runner, demo_complex_float_div_prec_round_debug);
    register_demo!(runner, demo_complex_float_div_prec_round_val_ref);
    register_demo!(runner, demo_complex_float_div_prec_round_val_ref_debug);
    register_demo!(runner, demo_complex_float_div_prec_round_ref_val);
    register_demo!(runner, demo_complex_float_div_prec_round_ref_val_debug);
    register_demo!(runner, demo_complex_float_div_prec_round_ref_ref);
    register_demo!(runner, demo_complex_float_div_prec_round_ref_ref_debug);
    register_demo!(runner, demo_complex_float_div_prec_round_assign);
    register_demo!(runner, demo_complex_float_div_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_div_prec_round_assign_ref);
    register_demo!(runner, demo_complex_float_div_prec_round_assign_ref_debug);
    register_demo!(runner, demo_complex_float_div_prec);
    register_demo!(runner, demo_complex_float_div_prec_debug);
    register_demo!(runner, demo_complex_float_div_prec_val_ref);
    register_demo!(runner, demo_complex_float_div_prec_val_ref_debug);
    register_demo!(runner, demo_complex_float_div_prec_ref_val);
    register_demo!(runner, demo_complex_float_div_prec_ref_val_debug);
    register_demo!(runner, demo_complex_float_div_prec_ref_ref);
    register_demo!(runner, demo_complex_float_div_prec_ref_ref_debug);
    register_demo!(runner, demo_complex_float_div_prec_assign);
    register_demo!(runner, demo_complex_float_div_prec_assign_debug);
    register_demo!(runner, demo_complex_float_div_prec_assign_ref);
    register_demo!(runner, demo_complex_float_div_prec_assign_ref_debug);
    register_demo!(runner, demo_complex_float_div_round);
    register_demo!(runner, demo_complex_float_div_round_debug);
    register_demo!(runner, demo_complex_float_div_round_val_ref);
    register_demo!(runner, demo_complex_float_div_round_val_ref_debug);
    register_demo!(runner, demo_complex_float_div_round_ref_val);
    register_demo!(runner, demo_complex_float_div_round_ref_val_debug);
    register_demo!(runner, demo_complex_float_div_round_ref_ref);
    register_demo!(runner, demo_complex_float_div_round_ref_ref_debug);
    register_demo!(runner, demo_complex_float_div_round_assign);
    register_demo!(runner, demo_complex_float_div_round_assign_debug);
    register_demo!(runner, demo_complex_float_div_round_assign_ref);
    register_demo!(runner, demo_complex_float_div_round_assign_ref_debug);

    register_bench!(runner, benchmark_complex_float_div_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_float_div_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_div_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_div_prec_round_assign_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_div_prec_evaluation_strategy);
    register_bench!(
        runner,
        benchmark_complex_float_div_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_div_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_div_round_assign_evaluation_strategy
    );
}

fn demo_complex_float_div(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x / y;
        println!("({x_old}) / ({y_old}) = {z}");
    }
}

fn demo_complex_float_div_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        let z = x / y;
        println!(
            "({:#x}) / ({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x / &y;
        println!("({x_old}) / &({y}) = {z}");
    }
}

fn demo_complex_float_div_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x / &y;
        println!(
            "({:#x}) / &({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        let z = &x / y;
        println!("&({x}) / ({y_old}) = {z}");
    }
}

fn demo_complex_float_div_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let y_old = y.clone();
        let z = &x / y;
        println!(
            "&({:#x}) / ({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let z = &x / &y;
        println!("&({x}) / &({y}) = {z}");
    }
}

fn demo_complex_float_div_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let z = &x / &y;
        println!(
            "&({:#x}) / &({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        x /= y;
        println!("x := {x_old}; x /= ({y_old}); x = {x}");
    }
}

fn demo_complex_float_div_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let y_old = y.clone();
        x /= y;
        println!(
            "x := {:#x}; x /= ({:#x}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_div_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x /= &y;
        println!("x := {x_old}; x /= &({y}); x = {x}");
    }
}

fn demo_complex_float_div_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y) in complex_float_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x /= &y;
        println!(
            "x := {:#x}; x /= &({:#x}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_div_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat / ComplexFloat",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat / ComplexFloat", &mut |(x, y)| {
                no_out!(x / y);
            }),
            ("ComplexFloat / &ComplexFloat", &mut |(x, y)| {
                no_out!(x / &y);
            }),
            ("&ComplexFloat / ComplexFloat", &mut |(x, y)| {
                no_out!(&x / y);
            }),
            ("&ComplexFloat / &ComplexFloat", &mut |(x, y)| {
                no_out!(&x / &y);
            }),
        ],
    );
}

fn benchmark_complex_float_div_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat /= ComplexFloat",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat /= ComplexFloat", &mut |(mut x, y)| {
                no_out!(x /= y);
            }),
            ("ComplexFloat /= &ComplexFloat", &mut |(mut x, y)| {
                no_out!(x /= &y);
            }),
        ],
    );
}

fn demo_complex_float_div_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).div_prec_round({y_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) \
             = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).div_prec_round({:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.div_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).div_prec_round_val_ref(&{y}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_round_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.div_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).div_prec_round_val_ref(&{:#x}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).div_prec_round_ref_val({y_old}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_round_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).div_prec_round_ref_val({:#x}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).div_prec_round_ref_ref(&{y}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_round_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im, rm_re, rm_im) in complex_float_pair_part_precs_and_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).div_prec_round_ref_ref(&{:#x}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_part_precs_and_rms_gen_var_4()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.div_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.div_prec_round_assign({y_old}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_div_prec_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_part_precs_and_rms_gen_var_4()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.div_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.div_prec_round_assign({:#x}, {prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_div_prec_round_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_part_precs_and_rms_gen_var_4()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.div_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.div_prec_round_assign_ref(&{y}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_div_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, y, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pair_part_precs_and_rms_gen_var_4()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.div_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.div_prec_round_assign_ref(&{:#x}, {prec_re}, {prec_im}, \
             {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_div_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.div_prec_round(ComplexFloat, u64, u64, RoundingMode, \
         RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_part_precs_and_rms_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat.div_prec_round", &mut |(
                x,
                y,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_prec_round(y, prec_re, prec_im, rm_re, rm_im));
            }),
            ("ComplexFloat.div_prec_round_val_ref", &mut |(
                x,
                y,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im));
            }),
            ("ComplexFloat.div_prec_round_ref_val", &mut |(
                x,
                y,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_prec_round_ref_val(y, prec_re, prec_im, rm_re, rm_im));
            }),
            ("ComplexFloat.div_prec_round_ref_ref", &mut |(
                x,
                y,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_div_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.div_prec_round_assign(ComplexFloat, u64, u64, RoundingMode, \
         RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_part_precs_and_rms_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_2_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat.div_prec_round_assign", &mut |(
                mut x,
                y,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_prec_round_assign(y, prec_re, prec_im, rm_re, rm_im));
            }),
            (
                "ComplexFloat.div_prec_round_assign_ref",
                &mut |(mut x, y, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.div_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_div_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec(y, prec_re, prec_im);
        println!(
            "({x_old}).div_prec({y_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec(y, prec_re, prec_im);
        println!(
            "({:#x}).div_prec({:#x}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.div_prec_val_ref(&y, prec_re, prec_im);
        println!(
            "({x_old}).div_prec_val_ref(&{y}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.div_prec_val_ref(&y, prec_re, prec_im);
        println!(
            "({:#x}).div_prec_val_ref(&{:#x}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec_ref_val(y, prec_re, prec_im);
        println!(
            "(&{x}).div_prec_ref_val({y_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_prec_ref_val(y, prec_re, prec_im);
        println!(
            "(&{:#x}).div_prec_ref_val({:#x}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.div_prec_ref_ref(&y, prec_re, prec_im);
        println!(
            "(&{x}).div_prec_ref_ref(&{y}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_float_div_prec_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.div_prec_ref_ref(&y, prec_re, prec_im);
        println!(
            "(&{:#x}).div_prec_ref_ref(&{:#x}, {prec_re}, {prec_im}) = ({:#x}, \
             {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.div_prec_assign(y, prec_re, prec_im);
        println!(
            "x := {x_old}; x.div_prec_assign({y_old}, {prec_re}, {prec_im}) = \
             ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_div_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.div_prec_assign(y, prec_re, prec_im);
        println!(
            "x := {:#x}; x.div_prec_assign({:#x}, {prec_re}, {prec_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_div_prec_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.div_prec_assign_ref(&y, prec_re, prec_im);
        println!(
            "x := {x_old}; x.div_prec_assign_ref(&{y}, {prec_re}, {prec_im}) = \
             ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_div_prec_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, prec_re, prec_im) in complex_float_pair_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.div_prec_assign_ref(&y, prec_re, prec_im);
        println!(
            "x := {:#x}; x.div_prec_assign_ref(&{:#x}, {prec_re}, {prec_im}) = \
             ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_div_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.div_prec(ComplexFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat.div_prec", &mut |(x, y, prec_re, prec_im)| {
                no_out!(x.div_prec(y, prec_re, prec_im));
            }),
            ("ComplexFloat.div_prec_val_ref", &mut |(
                x,
                y,
                prec_re,
                prec_im,
            )| {
                no_out!(x.div_prec_val_ref(&y, prec_re, prec_im));
            }),
            ("ComplexFloat.div_prec_ref_val", &mut |(
                x,
                y,
                prec_re,
                prec_im,
            )| {
                no_out!(x.div_prec_ref_val(y, prec_re, prec_im));
            }),
            ("ComplexFloat.div_prec_ref_ref", &mut |(
                x,
                y,
                prec_re,
                prec_im,
            )| {
                no_out!(x.div_prec_ref_ref(&y, prec_re, prec_im));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_div_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.div_prec_assign(ComplexFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat.div_prec_assign", &mut |(
                mut x,
                y,
                prec_re,
                prec_im,
            )| {
                no_out!(x.div_prec_assign(y, prec_re, prec_im));
            }),
            ("ComplexFloat.div_prec_assign_ref", &mut |(
                mut x,
                y,
                prec_re,
                prec_im,
            )| {
                no_out!(x.div_prec_assign_ref(&y, prec_re, prec_im));
            }),
        ],
    );
}

fn demo_complex_float_div_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_round(y, rm_re, rm_im);
        println!("({x_old}).div_round({y_old}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_div_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_round(y, rm_re, rm_im);
        println!(
            "({:#x}).div_round({:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.div_round_val_ref(&y, rm_re, rm_im);
        println!(
            "({x_old}).div_round_val_ref(&{y}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_float_div_round_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.div_round_val_ref(&y, rm_re, rm_im);
        println!(
            "({:#x}).div_round_val_ref(&{:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_round_ref_val(y, rm_re, rm_im);
        println!(
            "(&{x}).div_round_ref_val({y_old}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_float_div_round_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let y_old = y.clone();
        let (z, o_re, o_im) = x.div_round_ref_val(y, rm_re, rm_im);
        println!(
            "(&{:#x}).div_round_ref_val({:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.div_round_ref_ref(&y, rm_re, rm_im);
        println!(
            "(&{x}).div_round_ref_ref(&{y}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
             {o_im:?})"
        );
    }
}

fn demo_complex_float_div_round_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.div_round_ref_ref(&y, rm_re, rm_im);
        println!(
            "(&{:#x}).div_round_ref_ref(&{:#x}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_div_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.div_round_assign(y, rm_re, rm_im);
        println!(
            "x := {x_old}; x.div_round_assign({y_old}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_div_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let y_old = y.clone();
        let (o_re, o_im) = x.div_round_assign(y, rm_re, rm_im);
        println!(
            "x := {:#x}; x.div_round_assign({:#x}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_div_round_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.div_round_assign_ref(&y, rm_re, rm_im);
        println!(
            "x := {x_old}; x.div_round_assign_ref(&{y}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_div_round_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, y, rm_re, rm_im) in complex_float_pair_rms_gen_var_4()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.div_round_assign_ref(&y, rm_re, rm_im);
        println!(
            "x := {:#x}; x.div_round_assign_ref(&{:#x}, {rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_div_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.div_round(ComplexFloat, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_rms_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat.div_round", &mut |(x, y, rm_re, rm_im)| {
                no_out!(x.div_round(y, rm_re, rm_im));
            }),
            ("ComplexFloat.div_round_val_ref", &mut |(
                x,
                y,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_round_val_ref(&y, rm_re, rm_im));
            }),
            ("ComplexFloat.div_round_ref_val", &mut |(
                x,
                y,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_round_ref_val(y, rm_re, rm_im));
            }),
            ("ComplexFloat.div_round_ref_ref", &mut |(
                x,
                y,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_round_ref_ref(&y, rm_re, rm_im));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_div_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.div_round_assign(ComplexFloat, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pair_rms_gen_var_4().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_2_complex_float_max_complexity_bucketer("x", "y"),
        &mut [
            ("ComplexFloat.div_round_assign", &mut |(
                mut x,
                y,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_round_assign(y, rm_re, rm_im));
            }),
            ("ComplexFloat.div_round_assign_ref", &mut |(
                mut x,
                y,
                rm_re,
                rm_im,
            )| {
                no_out!(x.div_round_assign_ref(&y, rm_re, rm_im));
            }),
        ],
    );
}
