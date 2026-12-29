// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::exponential::traits::{LogBaseOf1PlusX, LogBaseOf1PlusXAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_float_base_pair_gen, complex_float_float_base_part_precs_gen,
    complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
    complex_float_log_base_float_base_1_plus_x_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_log_base_float_base_1_plus_x);
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_debug
    );
    register_demo!(runner, demo_complex_float_log_base_float_base_1_plus_x_ref);
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_round_assign_debug
    );
    register_demo!(runner, demo_complex_float_log_base_float_base_1_plus_x_prec);
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_round
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_log_base_float_base_1_plus_x_round_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_prec_round_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_prec_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_log_base_float_base_1_plus_x_round_assign
    );
}

fn demo_complex_float_log_base_float_base_1_plus_x(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base) in complex_float_float_base_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.log_base_1_plus_x(&base);
        println!("({x_old}).log_base_1_plus_x(&{base}) = {z}");
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base) in complex_float_float_base_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.log_base_1_plus_x(&base);
        println!(
            "({:#x}).log_base_1_plus_x(&{:#x}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base) in complex_float_float_base_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).log_base_1_plus_x(&base);
        println!("(&{x}).log_base_1_plus_x(&{base}) = {z}");
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base) in complex_float_float_base_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).log_base_1_plus_x(&base);
        println!(
            "(&{:#x}).log_base_1_plus_x(&{:#x}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base) in complex_float_float_base_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.log_base_1_plus_x_assign(&base);
        println!("x := {x_old}; x.log_base_1_plus_x_assign(&{base}); x = {x}");
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base) in complex_float_float_base_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.log_base_1_plus_x_assign(&base);
        println!(
            "x := {:#x}; x.log_base_1_plus_x_assign(&{:#x}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_float_base_1_plus_x_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_1_plus_x(&Float)",
        BenchmarkType::EvaluationStrategy,
        complex_float_float_base_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_1_plus_x(&Float)",
                &mut |(x, base)| {
                    no_out!(x.log_base_1_plus_x(&base));
                },
            ),
            (
                "(&ComplexFloat).log_base_1_plus_x(&Float)",
                &mut |(x, base)| {
                    no_out!((&x).log_base_1_plus_x(&base));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_float_base_1_plus_x_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_1_plus_x_assign(&Float)",
        BenchmarkType::Single,
        complex_float_float_base_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, base)| {
            no_out!(x.log_base_1_plus_x_assign(&base));
        })],
    );
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.log_base_float_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).log_base_float_base_1_plus_x_prec_round(&{base}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) =
            x.log_base_float_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).log_base_float_base_1_plus_x_prec_round(&{:#x}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            x.log_base_float_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).log_base_float_base_1_plus_x_prec_round_ref(&{base}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let (z, o_re, o_im) =
            x.log_base_float_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).log_base_float_base_1_plus_x_prec_round_ref(&{:#x}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.log_base_float_base_1_plus_x_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.log_base_float_base_1_plus_x_prec_round_assign(&{base}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im, rm_re, rm_im) in
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.log_base_float_base_1_plus_x_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.log_base_float_base_1_plus_x_prec_round_assign(&{:#x}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_float_base_1_plus_x_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_float_base_1_plus_x_prec_round(&Float, u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_float_base_1_plus_x_prec_round(\
                &Float, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, base, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.log_base_float_base_1_plus_x_prec_round(
                        &base, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "(&ComplexFloat).log_base_float_base_1_plus_x_prec_round_ref(\
                &Float, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, base, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.log_base_float_base_1_plus_x_prec_round_ref(
                        &base, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_float_base_1_plus_x_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_float_base_1_plus_x_prec_round_assign(\
        &Float, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            base,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.log_base_float_base_1_plus_x_prec_round_assign(
                &base, prec_re, prec_im, rm_re, rm_im
            ));
        })],
    );
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in complex_float_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_prec(&base, prec_re, prec_im);
        println!(
            "({x_old}).log_base_float_base_1_plus_x_prec(&{base}, {prec_re}, {prec_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in complex_float_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_prec(&base, prec_re, prec_im);
        println!(
            "({:#x}).log_base_float_base_1_plus_x_prec(&{:#x}, {prec_re}, {prec_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in complex_float_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
        println!(
            "(&{x}).log_base_float_base_1_plus_x_prec_ref(&{base}, {prec_re}, {prec_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, prec_re, prec_im) in complex_float_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
        println!(
            "(&{:#x}).log_base_float_base_1_plus_x_prec_ref(&{:#x}, {prec_re}, {prec_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im) in complex_float_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
        println!(
            "x := {x_old}; x.log_base_float_base_1_plus_x_prec_assign(&{base}, {prec_re}, \
            {prec_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, prec_re, prec_im) in complex_float_float_base_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
        println!(
            "x := {:#x}; x.log_base_float_base_1_plus_x_prec_assign(&{:#x}, {prec_re}, {prec_im}) \
            = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_float_base_1_plus_x_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_float_base_1_plus_x_prec(&Float, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_float_base_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_float_base_1_plus_x_prec(&Float, u64, u64)",
                &mut |(x, base, prec_re, prec_im)| {
                    no_out!(x.log_base_float_base_1_plus_x_prec(&base, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).log_base_float_base_1_plus_x_prec_ref(&Float, u64, u64)",
                &mut |(x, base, prec_re, prec_im)| {
                    no_out!(x.log_base_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_float_base_1_plus_x_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_float_base_1_plus_x_prec_assign(&Float, u64, u64)",
        BenchmarkType::Single,
        complex_float_float_base_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, base, prec_re, prec_im)| {
            no_out!(x.log_base_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_log_base_float_base_1_plus_x_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, rm_re, rm_im) in complex_float_log_base_float_base_1_plus_x_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_round(&base, rm_re, rm_im);
        println!(
            "({x_old}).log_base_float_base_1_plus_x_round(&{base}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, rm_re, rm_im) in complex_float_log_base_float_base_1_plus_x_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_round(&base, rm_re, rm_im);
        println!(
            "({:#x}).log_base_float_base_1_plus_x_round(&{:#x}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, rm_re, rm_im) in complex_float_log_base_float_base_1_plus_x_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_round_ref(&base, rm_re, rm_im);
        println!(
            "(&{x}).log_base_float_base_1_plus_x_round_ref(&{base}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base, rm_re, rm_im) in complex_float_log_base_float_base_1_plus_x_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_round_ref(&base, rm_re, rm_im);
        println!(
            "(&{:#x}).log_base_float_base_1_plus_x_round_ref(&{:#x}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, rm_re, rm_im) in complex_float_log_base_float_base_1_plus_x_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_float_base_1_plus_x_round_assign(&base, rm_re, rm_im);
        println!(
            "x := {x_old}; x.log_base_float_base_1_plus_x_round_assign(&{base}, {rm_re}, {rm_im}) \
            = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_log_base_float_base_1_plus_x_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, base, rm_re, rm_im) in complex_float_log_base_float_base_1_plus_x_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.log_base_float_base_1_plus_x_round_assign(&base, rm_re, rm_im);
        println!(
            "x := {:#x}; x.log_base_float_base_1_plus_x_round_assign(&{:#x}, {rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableFloatRef(&base),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_log_base_float_base_1_plus_x_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_float_base_1_plus_x_round(&Float, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_log_base_float_base_1_plus_x_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.log_base_float_base_1_plus_x_round(&Float, RoundingMode, \
                RoundingMode)",
                &mut |(x, base, rm_re, rm_im)| {
                    no_out!(x.log_base_float_base_1_plus_x_round(&base, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).log_base_float_base_1_plus_x_round_ref(&Float, RoundingMode, \
                RoundingMode)",
                &mut |(x, base, rm_re, rm_im)| {
                    no_out!(x.log_base_float_base_1_plus_x_round_ref(&base, rm_re, rm_im));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_log_base_float_base_1_plus_x_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.log_base_float_base_1_plus_x_round_assign(&Float, RoundingMode, \
        RoundingMode)",
        BenchmarkType::Single,
        complex_float_log_base_float_base_1_plus_x_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, base, rm_re, rm_im)| {
            no_out!(x.log_base_float_base_1_plus_x_round_assign(&base, rm_re, rm_im));
        })],
    );
}
