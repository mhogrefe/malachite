// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Square, SquareAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, quintuple_1_complex_float_complexity_bucketer,
    triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_1, complex_float_part_precs_gen,
    complex_float_rms_gen_var_1,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_square);
    register_demo!(runner, demo_complex_float_square_debug);
    register_demo!(runner, demo_complex_float_square_ref);
    register_demo!(runner, demo_complex_float_square_ref_debug);
    register_demo!(runner, demo_complex_float_square_assign);
    register_demo!(runner, demo_complex_float_square_assign_debug);
    register_demo!(runner, demo_complex_float_square_prec_round);
    register_demo!(runner, demo_complex_float_square_prec_round_debug);
    register_demo!(runner, demo_complex_float_square_prec_round_ref);
    register_demo!(runner, demo_complex_float_square_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_square_prec_round_assign);
    register_demo!(runner, demo_complex_float_square_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_square_prec);
    register_demo!(runner, demo_complex_float_square_prec_debug);
    register_demo!(runner, demo_complex_float_square_prec_ref);
    register_demo!(runner, demo_complex_float_square_prec_ref_debug);
    register_demo!(runner, demo_complex_float_square_prec_assign);
    register_demo!(runner, demo_complex_float_square_prec_assign_debug);
    register_demo!(runner, demo_complex_float_square_round);
    register_demo!(runner, demo_complex_float_square_round_debug);
    register_demo!(runner, demo_complex_float_square_round_ref);
    register_demo!(runner, demo_complex_float_square_round_ref_debug);
    register_demo!(runner, demo_complex_float_square_round_assign);
    register_demo!(runner, demo_complex_float_square_round_assign_debug);

    register_bench!(runner, benchmark_complex_float_square_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_square_algorithms);
    register_bench!(runner, benchmark_complex_float_square_assign);
    register_bench!(
        runner,
        benchmark_complex_float_square_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_square_prec_round_assign);
    register_bench!(
        runner,
        benchmark_complex_float_square_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_square_prec_assign);
    register_bench!(
        runner,
        benchmark_complex_float_square_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_square_round_assign);
}

fn demo_complex_float_square(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.square();
        println!("({x_old}).square() = {z}");
    }
}

fn demo_complex_float_square_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.square();
        println!(
            "({:#x}).square() = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = (&x).square();
        println!("(&{x}).square() = {z}");
    }
}

fn demo_complex_float_square_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = (&x).square();
        println!(
            "(&{:#x}).square() = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.square_assign();
        println!("x := {x_old}; x.square_assign(); x = {x}");
    }
}

fn demo_complex_float_square_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.square_assign();
        println!(
            "x := {:#x}; x.square_assign(); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.square()", &mut |x| {
                no_out!(x.square());
            }),
            ("(&ComplexFloat).square()", &mut |x| {
                no_out!((&x).square());
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square()",
        BenchmarkType::Algorithms,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("default", &mut |x| {
                no_out!((&x).square());
            }),
            ("using multiplication", &mut |x| {
                no_out!(&x * x.clone());
            }),
        ],
    );
}

fn benchmark_complex_float_square_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square_assign()",
        BenchmarkType::Single,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            no_out!(x.square_assign());
        })],
    );
}

fn demo_complex_float_square_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.square_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).square_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_square_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.square_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).square_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.square_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).square_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_square_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.square_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).square_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.square_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.square_prec_round_assign({prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_square_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.square_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.square_prec_round_assign({prec_re}, {prec_im}, {rm_re}, \
             {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square_prec_round(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.square_prec_round", &mut |(
                x,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(x.square_prec_round(prec_re, prec_im, rm_re, rm_im));
            }),
            ("ComplexFloat.square_prec_round_ref", &mut |(
                x,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(x.square_prec_round_ref(prec_re, prec_im, rm_re, rm_im));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square_prec_round_assign",
        BenchmarkType::Single,
        complex_float_part_precs_and_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.square_prec_round_assign(prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_square_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.square_prec(prec_re, prec_im);
        println!("({x_old}).square_prec({prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_square_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.square_prec(prec_re, prec_im);
        println!(
            "({:#x}).square_prec({prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.square_prec_ref(prec_re, prec_im);
        println!("(&{x}).square_prec_ref({prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_square_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.square_prec_ref(prec_re, prec_im);
        println!(
            "(&{:#x}).square_prec_ref({prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
             {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.square_prec_assign(prec_re, prec_im);
        println!(
            "x := {x_old}; x.square_prec_assign({prec_re}, {prec_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_square_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.square_prec_assign(prec_re, prec_im);
        println!(
            "x := {:#x}; x.square_prec_assign({prec_re}, {prec_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.square_prec", &mut |(x, prec_re, prec_im)| {
                no_out!(x.square_prec(prec_re, prec_im));
            }),
            ("ComplexFloat.square_prec_ref", &mut |(
                x,
                prec_re,
                prec_im,
            )| {
                no_out!(x.square_prec_ref(prec_re, prec_im));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square_prec_assign",
        BenchmarkType::Single,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, prec_re, prec_im)| {
            no_out!(x.square_prec_assign(prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_square_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.square_round(rm_re, rm_im);
        println!("({x_old}).square_round({rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_square_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.square_round(rm_re, rm_im);
        println!(
            "({:#x}).square_round({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_1().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.square_round_ref(rm_re, rm_im);
        println!("(&{x}).square_round_ref({rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_square_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_1().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.square_round_ref(rm_re, rm_im);
        println!(
            "(&{:#x}).square_round_ref({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_square_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_rms_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.square_round_assign(rm_re, rm_im);
        println!(
            "x := {x_old}; x.square_round_assign({rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_square_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_rms_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.square_round_assign(rm_re, rm_im);
        println!(
            "x := {:#x}; x.square_round_assign({rm_re}, {rm_im}) = ({o_re:?}, \
             {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.square_round", &mut |(x, rm_re, rm_im)| {
                no_out!(x.square_round(rm_re, rm_im));
            }),
            ("ComplexFloat.square_round_ref", &mut |(x, rm_re, rm_im)| {
                no_out!(x.square_round_ref(rm_re, rm_im));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_square_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.square_round_assign",
        BenchmarkType::Single,
        complex_float_rms_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, rm_re, rm_im)| {
            no_out!(x.square_round_assign(rm_re, rm_im));
        })],
    );
}
