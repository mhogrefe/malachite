// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::trigonometric::traits::{Acsc, AcscAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, quintuple_1_complex_float_complexity_bucketer,
    triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_acsc_part_precs_and_rms_gen, complex_float_acsc_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_acsc);
    register_demo!(runner, demo_complex_float_acsc_debug);
    register_demo!(runner, demo_complex_float_acsc_ref);
    register_demo!(runner, demo_complex_float_acsc_ref_debug);
    register_demo!(runner, demo_complex_float_acsc_assign);
    register_demo!(runner, demo_complex_float_acsc_assign_debug);
    register_demo!(runner, demo_complex_float_acsc_prec_round);
    register_demo!(runner, demo_complex_float_acsc_prec_round_debug);
    register_demo!(runner, demo_complex_float_acsc_prec_round_ref);
    register_demo!(runner, demo_complex_float_acsc_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_acsc_prec_round_assign);
    register_demo!(runner, demo_complex_float_acsc_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_acsc_prec);
    register_demo!(runner, demo_complex_float_acsc_prec_debug);
    register_demo!(runner, demo_complex_float_acsc_prec_ref);
    register_demo!(runner, demo_complex_float_acsc_prec_ref_debug);
    register_demo!(runner, demo_complex_float_acsc_prec_assign);
    register_demo!(runner, demo_complex_float_acsc_prec_assign_debug);
    register_demo!(runner, demo_complex_float_acsc_round);
    register_demo!(runner, demo_complex_float_acsc_round_debug);
    register_demo!(runner, demo_complex_float_acsc_round_ref);
    register_demo!(runner, demo_complex_float_acsc_round_ref_debug);
    register_demo!(runner, demo_complex_float_acsc_round_assign);
    register_demo!(runner, demo_complex_float_acsc_round_assign_debug);

    register_bench!(runner, benchmark_complex_float_acsc_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_acsc_assign);
    register_bench!(
        runner,
        benchmark_complex_float_acsc_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_acsc_prec_round_assign);
    register_bench!(
        runner,
        benchmark_complex_float_acsc_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_acsc_prec_assign);
    register_bench!(
        runner,
        benchmark_complex_float_acsc_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_acsc_round_assign);
}

fn demo_complex_float_acsc(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.acsc();
        println!("({x_old}).acsc() = {z}");
    }
}

fn demo_complex_float_acsc_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.acsc();
        println!(
            "({:#x}).acsc() = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = (&x).acsc();
        println!("(&{x}).acsc() = {z}");
    }
}

fn demo_complex_float_acsc_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = (&x).acsc();
        println!(
            "(&{:#x}).acsc() = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.acsc_assign();
        println!("x := {x_old}; x.acsc_assign(); x = {x}");
    }
}

fn demo_complex_float_acsc_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.acsc_assign();
        println!(
            "x := {:#x}; x.acsc_assign(); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.acsc()", &mut |x| {
                no_out!(x.acsc());
            }),
            ("(&ComplexFloat).acsc()", &mut |x| {
                no_out!((&x).acsc());
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc_assign()",
        BenchmarkType::Single,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            no_out!(x.acsc_assign());
        })],
    );
}

fn demo_complex_float_acsc_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_acsc_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.acsc_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).acsc_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_acsc_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_acsc_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.acsc_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).acsc_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_acsc_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.acsc_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).acsc_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_acsc_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_acsc_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.acsc_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).acsc_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_acsc_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.acsc_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.acsc_prec_round_assign({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_acsc_prec_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_acsc_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.acsc_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.acsc_prec_round_assign({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc_prec_round(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_acsc_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.acsc_prec_round(u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.acsc_prec_round(prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).acsc_prec_round_ref(u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.acsc_prec_round_ref(prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc_prec_round_assign(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_acsc_part_precs_and_rms_gen().get(gm, config),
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
            no_out!(x.acsc_prec_round_assign(prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_acsc_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.acsc_prec(prec_re, prec_im);
        println!("({x_old}).acsc_prec({prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_acsc_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.acsc_prec(prec_re, prec_im);
        println!(
            "({:#x}).acsc_prec({prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.acsc_prec_ref(prec_re, prec_im);
        println!("(&{x}).acsc_prec_ref({prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_acsc_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.acsc_prec_ref(prec_re, prec_im);
        println!(
            "(&{:#x}).acsc_prec_ref({prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.acsc_prec_assign(prec_re, prec_im);
        println!(
            "x := {x_old}; x.acsc_prec_assign({prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_acsc_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.acsc_prec_assign(prec_re, prec_im);
        println!(
            "x := {:#x}; x.acsc_prec_assign({prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x = \
            {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.acsc_prec(u64, u64)", &mut |(
                x,
                prec_re,
                prec_im,
            )| {
                no_out!(x.acsc_prec(prec_re, prec_im));
            }),
            (
                "(&ComplexFloat).acsc_prec_ref(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.acsc_prec_ref(prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc_prec_assign(u64, u64)",
        BenchmarkType::Single,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, prec_re, prec_im)| {
            no_out!(x.acsc_prec_assign(prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_acsc_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_acsc_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.acsc_round(rm_re, rm_im);
        println!("({x_old}).acsc_round({rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_acsc_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_acsc_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.acsc_round(rm_re, rm_im);
        println!(
            "({:#x}).acsc_round({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_acsc_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.acsc_round_ref(rm_re, rm_im);
        println!("(&{x}).acsc_round_ref({rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_acsc_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_acsc_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.acsc_round_ref(rm_re, rm_im);
        println!(
            "(&{:#x}).acsc_round_ref({rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_acsc_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_acsc_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.acsc_round_assign(rm_re, rm_im);
        println!(
            "x := {x_old}; x.acsc_round_assign({rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_acsc_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_acsc_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.acsc_round_assign(rm_re, rm_im);
        println!(
            "x := {:#x}; x.acsc_round_assign({rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_acsc_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.acsc_round(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.acsc_round(rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).acsc_round_ref(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.acsc_round_ref(rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_acsc_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.acsc_round_assign(RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_acsc_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, rm_re, rm_im)| {
            no_out!(x.acsc_round_assign(rm_re, rm_im));
        })],
    );
}
