// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::trigonometric::traits::{Sin, SinAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, quintuple_1_complex_float_complexity_bucketer,
    triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen, complex_float_sinh_part_precs_and_rms_gen,
    complex_float_sinh_rms_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_sin);
    register_demo!(runner, demo_complex_float_sin_debug);
    register_demo!(runner, demo_complex_float_sin_ref);
    register_demo!(runner, demo_complex_float_sin_ref_debug);
    register_demo!(runner, demo_complex_float_sin_assign);
    register_demo!(runner, demo_complex_float_sin_assign_debug);
    register_demo!(runner, demo_complex_float_sin_prec_round);
    register_demo!(runner, demo_complex_float_sin_prec_round_debug);
    register_demo!(runner, demo_complex_float_sin_prec_round_ref);
    register_demo!(runner, demo_complex_float_sin_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_sin_prec_round_assign);
    register_demo!(runner, demo_complex_float_sin_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_sin_prec);
    register_demo!(runner, demo_complex_float_sin_prec_debug);
    register_demo!(runner, demo_complex_float_sin_prec_ref);
    register_demo!(runner, demo_complex_float_sin_prec_ref_debug);
    register_demo!(runner, demo_complex_float_sin_prec_assign);
    register_demo!(runner, demo_complex_float_sin_prec_assign_debug);
    register_demo!(runner, demo_complex_float_sin_round);
    register_demo!(runner, demo_complex_float_sin_round_debug);
    register_demo!(runner, demo_complex_float_sin_round_ref);
    register_demo!(runner, demo_complex_float_sin_round_ref_debug);
    register_demo!(runner, demo_complex_float_sin_round_assign);
    register_demo!(runner, demo_complex_float_sin_round_assign_debug);

    register_bench!(runner, benchmark_complex_float_sin_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_sin_assign);
    register_bench!(
        runner,
        benchmark_complex_float_sin_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_sin_prec_round_assign);
    register_bench!(runner, benchmark_complex_float_sin_prec_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_sin_prec_assign);
    register_bench!(
        runner,
        benchmark_complex_float_sin_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_sin_round_assign);
}

fn demo_complex_float_sin(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.sin();
        println!("({x_old}).sin() = {z}");
    }
}

fn demo_complex_float_sin_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.sin();
        println!(
            "({:#x}).sin() = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = (&x).sin();
        println!("(&{x}).sin() = {z}");
    }
}

fn demo_complex_float_sin_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = (&x).sin();
        println!(
            "(&{:#x}).sin() = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.sin_assign();
        println!("x := {x_old}; x.sin_assign(); x = {x}");
    }
}

fn demo_complex_float_sin_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.sin_assign();
        println!(
            "x := {:#x}; x.sin_assign(); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sin_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.sin()", &mut |x| {
                no_out!(x.sin());
            }),
            ("(&ComplexFloat).sin()", &mut |x| {
                no_out!((&x).sin());
            }),
        ],
    );
}

fn benchmark_complex_float_sin_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin_assign()",
        BenchmarkType::Single,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            x.sin_assign();
        })],
    );
}

fn demo_complex_float_sin_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.sin_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).sin_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_sin_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.sin_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).sin_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x}).sin_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_sin_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).sin_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.sin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.sin_prec_round_assign({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_sin_prec_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.sin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.sin_prec_round_assign({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sin_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin_prec_round(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_sinh_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.sin_prec_round(u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.sin_prec_round(prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).sin_prec_round_ref(u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_sin_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin_prec_round_assign(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_sinh_part_precs_and_rms_gen().get(gm, config),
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
            no_out!(x.sin_prec_round_assign(prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_sin_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.sin_prec(prec_re, prec_im);
        println!("({x_old}).sin_prec({prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_sin_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.sin_prec(prec_re, prec_im);
        println!(
            "({:#x}).sin_prec({prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.sin_prec_ref(prec_re, prec_im);
        println!("({x}).sin_prec_ref({prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_sin_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.sin_prec_ref(prec_re, prec_im);
        println!(
            "({:#x}).sin_prec_ref({prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.sin_prec_assign(prec_re, prec_im);
        println!(
            "x := {x_old}; x.sin_prec_assign({prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_sin_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.sin_prec_assign(prec_re, prec_im);
        println!(
            "x := {:#x}; x.sin_prec_assign({prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sin_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.sin_prec(u64, u64)", &mut |(
                x,
                prec_re,
                prec_im,
            )| {
                no_out!(x.sin_prec(prec_re, prec_im));
            }),
            (
                "(&ComplexFloat).sin_prec_ref(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.sin_prec_ref(prec_re, prec_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_sin_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin_prec_assign(u64, u64)",
        BenchmarkType::Single,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, prec_re, prec_im)| {
            no_out!(x.sin_prec_assign(prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_sin_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.sin_round(rm_re, rm_im);
        println!("({x_old}).sin_round({rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_sin_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.sin_round(rm_re, rm_im);
        println!(
            "({:#x}).sin_round({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.sin_round_ref(rm_re, rm_im);
        println!("({x}).sin_round_ref({rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_sin_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.sin_round_ref(rm_re, rm_im);
        println!(
            "({:#x}).sin_round_ref({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_sin_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_sinh_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.sin_round_assign(rm_re, rm_im);
        println!(
            "x := {x_old}; x.sin_round_assign({rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_sin_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_sinh_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.sin_round_assign(rm_re, rm_im);
        println!(
            "x := {:#x}; x.sin_round_assign({rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sin_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_sinh_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.sin_round(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.sin_round(rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).sin_round_ref(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.sin_round_ref(rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_sin_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sin_round_assign(RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_sinh_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, rm_re, rm_im)| {
            no_out!(x.sin_round_assign(rm_re, rm_im));
        })],
    );
}
