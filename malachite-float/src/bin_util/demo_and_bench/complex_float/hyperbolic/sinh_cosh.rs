// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::NaN;
use malachite_base::num::hyperbolic::traits::{SinhCosh, SinhCoshAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, quintuple_1_complex_float_complexity_bucketer,
    triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen,
    complex_float_sinh_with_cosh_part_precs_and_rms_gen, complex_float_sinh_with_cosh_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_sinh_cosh);
    register_demo!(runner, demo_complex_float_sinh_cosh_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_ref);
    register_demo!(runner, demo_complex_float_sinh_cosh_ref_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_assign);
    register_demo!(runner, demo_complex_float_sinh_cosh_assign_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_round);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_round_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_round_ref);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_round_assign);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_ref);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_ref_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_assign);
    register_demo!(runner, demo_complex_float_sinh_cosh_prec_assign_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_round);
    register_demo!(runner, demo_complex_float_sinh_cosh_round_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_round_ref);
    register_demo!(runner, demo_complex_float_sinh_cosh_round_ref_debug);
    register_demo!(runner, demo_complex_float_sinh_cosh_round_assign);
    register_demo!(runner, demo_complex_float_sinh_cosh_round_assign_debug);

    register_bench!(
        runner,
        benchmark_complex_float_sinh_cosh_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_sinh_cosh_assign);
    register_bench!(
        runner,
        benchmark_complex_float_sinh_cosh_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_sinh_cosh_prec_round_assign);
    register_bench!(
        runner,
        benchmark_complex_float_sinh_cosh_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_sinh_cosh_prec_assign);
    register_bench!(
        runner,
        benchmark_complex_float_sinh_cosh_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_sinh_cosh_round_assign);
}

fn demo_complex_float_sinh_cosh(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (sinh, cosh) = x.sinh_cosh();
        println!("({x_old}).sinh_cosh() = ({sinh}, {cosh})");
    }
}

fn demo_complex_float_sinh_cosh_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (sinh, cosh) = x.sinh_cosh();
        println!(
            "({:#x}).sinh_cosh() = ({:#x}, {:#x})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let (sinh, cosh) = (&x).sinh_cosh();
        println!("(&{x}).sinh_cosh() = ({sinh}, {cosh})");
    }
}

fn demo_complex_float_sinh_cosh_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let (sinh, cosh) = (&x).sinh_cosh();
        println!(
            "(&{:#x}).sinh_cosh() = ({:#x}, {:#x})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        x.sinh_cosh_assign(&mut cosh);
        println!("x := {x_old}; x.sinh_cosh_assign(&mut cosh); x = {x}, cosh = {cosh}");
    }
}

fn demo_complex_float_sinh_cosh_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        x.sinh_cosh_assign(&mut cosh);
        println!(
            "x := {:#x}; x.sinh_cosh_assign(&mut cosh); x = {:#x}, cosh = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sinh_cosh_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh()",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.sinh_cosh()", &mut |x| {
                no_out!(x.sinh_cosh());
            }),
            ("(&ComplexFloat).sinh_cosh()", &mut |x| {
                no_out!((&x).sinh_cosh());
            }),
        ],
    );
}

fn benchmark_complex_float_sinh_cosh_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh_assign(&mut ComplexFloat)",
        BenchmarkType::Single,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            let mut cosh = ComplexFloat::NAN;
            x.sinh_cosh_assign(&mut cosh);
        })],
    );
}

fn demo_complex_float_sinh_cosh_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_with_cosh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).sinh_cosh_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({sinh}, \
            {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_with_cosh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).sinh_cosh_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {:#x}, \
            {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_with_cosh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x}).sinh_cosh_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({sinh}, \
            {cosh}, {os_sinh:?}, {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_sinh_with_cosh_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).sinh_cosh_prec_round_ref({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {:#x}, {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        let (os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_assign(&mut cosh, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.sinh_cosh_prec_round_assign(&mut cosh, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({os_sinh:?}, {os_cosh:?}); x = {x}, cosh = {cosh}"
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in
        complex_float_sinh_with_cosh_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        let (os_sinh, os_cosh) =
            x.sinh_cosh_prec_round_assign(&mut cosh, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.sinh_cosh_prec_round_assign(&mut cosh, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({os_sinh:?}, {os_cosh:?}); x = {:#x}, cosh = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sinh_cosh_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh_prec_round(u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_sinh_with_cosh_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.sinh_cosh_prec_round(u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).sinh_cosh_prec_round_ref(u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_sinh_cosh_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh_prec_round_assign(&mut ComplexFloat, u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::Single,
        complex_float_sinh_with_cosh_part_precs_and_rms_gen().get(gm, config),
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
            let mut cosh = ComplexFloat::NAN;
            no_out!(x.sinh_cosh_prec_round_assign(&mut cosh, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_sinh_cosh_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec(prec_re, prec_im);
        println!(
            "({x_old}).sinh_cosh_prec({prec_re}, {prec_im}) = ({sinh}, {cosh}, {os_sinh:?}, \
            {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec(prec_re, prec_im);
        println!(
            "({:#x}).sinh_cosh_prec({prec_re}, {prec_im}) = ({:#x}, {:#x}, {os_sinh:?}, \
            {os_cosh:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(prec_re, prec_im);
        println!(
            "({x}).sinh_cosh_prec_ref({prec_re}, {prec_im}) = ({sinh}, {cosh}, {os_sinh:?}, \
            {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(prec_re, prec_im);
        println!(
            "({:#x}).sinh_cosh_prec_ref({prec_re}, {prec_im}) = ({:#x}, {:#x}, {os_sinh:?}, \
            {os_cosh:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, prec_re, prec_im);
        println!(
            "x := {x_old}; x.sinh_cosh_prec_assign(&mut cosh, {prec_re}, {prec_im}) = (\
            {os_sinh:?}, {os_cosh:?}); x = {x}, cosh = {cosh}"
        );
    }
}

fn demo_complex_float_sinh_cosh_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, prec_re, prec_im);
        println!(
            "x := {:#x}; x.sinh_cosh_prec_assign(&mut cosh, {prec_re}, {prec_im}) = ({os_sinh:?}, \
            {os_cosh:?}); x = {:#x}, cosh = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sinh_cosh_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh_prec(u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.sinh_cosh_prec(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.sinh_cosh_prec(prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).sinh_cosh_prec_ref(u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(x.sinh_cosh_prec_ref(prec_re, prec_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_sinh_cosh_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh_prec_assign(&mut ComplexFloat, u64, u64)",
        BenchmarkType::Single,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, prec_re, prec_im)| {
            let mut cosh = ComplexFloat::NAN;
            no_out!(x.sinh_cosh_prec_assign(&mut cosh, prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_sinh_cosh_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_with_cosh_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round(rm_re, rm_im);
        println!(
            "({x_old}).sinh_cosh_round({rm_re}, {rm_im}) = ({sinh}, {cosh}, {os_sinh:?}, \
            {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_with_cosh_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round(rm_re, rm_im);
        println!(
            "({:#x}).sinh_cosh_round({rm_re}, {rm_im}) = ({:#x}, {:#x}, {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_with_cosh_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round_ref(rm_re, rm_im);
        println!(
            "({x}).sinh_cosh_round_ref({rm_re}, {rm_im}) = ({sinh}, {cosh}, {os_sinh:?}, \
            {os_cosh:?})"
        );
    }
}

fn demo_complex_float_sinh_cosh_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, rm_re, rm_im) in complex_float_sinh_with_cosh_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round_ref(rm_re, rm_im);
        println!(
            "({:#x}).sinh_cosh_round_ref({rm_re}, {rm_im}) = ({:#x}, {:#x}, {os_sinh:?}, \
            {os_cosh:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

fn demo_complex_float_sinh_cosh_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_sinh_with_cosh_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        let (os_sinh, os_cosh) = x.sinh_cosh_round_assign(&mut cosh, rm_re, rm_im);
        println!(
            "x := {x_old}; x.sinh_cosh_round_assign(&mut cosh, {rm_re}, {rm_im}) = ({os_sinh:?}, \
            {os_cosh:?}); x = {x}, cosh = {cosh}"
        );
    }
}

fn demo_complex_float_sinh_cosh_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, rm_re, rm_im) in complex_float_sinh_with_cosh_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let mut cosh = ComplexFloat::NAN;
        let (os_sinh, os_cosh) = x.sinh_cosh_round_assign(&mut cosh, rm_re, rm_im);
        println!(
            "x := {:#x}; x.sinh_cosh_round_assign(&mut cosh, {rm_re}, {rm_im}) = ({os_sinh:?}, \
            {os_cosh:?}); x = {:#x}, cosh = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&cosh)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_sinh_cosh_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh_round(RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_sinh_with_cosh_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.sinh_cosh_round(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.sinh_cosh_round(rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).sinh_cosh_round_ref(RoundingMode, RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(x.sinh_cosh_round_ref(rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_sinh_cosh_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.sinh_cosh_round_assign(&mut ComplexFloat, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_sinh_with_cosh_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, rm_re, rm_im)| {
            let mut cosh = ComplexFloat::NAN;
            no_out!(x.sinh_cosh_round_assign(&mut cosh, rm_re, rm_im));
        })],
    );
}
