// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::exponential::traits::{LambertW, LambertWAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_lambert_w_part_precs_and_rms_gen, complex_float_lambert_w_rms_gen,
    complex_float_pow_integer_pair_gen, complex_float_pow_integer_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_lambert_w);
    register_demo!(runner, demo_complex_float_lambert_w_debug);
    register_demo!(runner, demo_complex_float_lambert_w_ref);
    register_demo!(runner, demo_complex_float_lambert_w_ref_debug);
    register_demo!(runner, demo_complex_float_lambert_w_assign);
    register_demo!(runner, demo_complex_float_lambert_w_assign_debug);
    register_demo!(runner, demo_complex_float_lambert_w_prec_round);
    register_demo!(runner, demo_complex_float_lambert_w_prec_round_debug);
    register_demo!(runner, demo_complex_float_lambert_w_prec_round_ref);
    register_demo!(runner, demo_complex_float_lambert_w_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_lambert_w_prec_round_assign);
    register_demo!(runner, demo_complex_float_lambert_w_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_lambert_w_prec);
    register_demo!(runner, demo_complex_float_lambert_w_prec_debug);
    register_demo!(runner, demo_complex_float_lambert_w_prec_ref);
    register_demo!(runner, demo_complex_float_lambert_w_prec_ref_debug);
    register_demo!(runner, demo_complex_float_lambert_w_prec_assign);
    register_demo!(runner, demo_complex_float_lambert_w_prec_assign_debug);
    register_demo!(runner, demo_complex_float_lambert_w_round);
    register_demo!(runner, demo_complex_float_lambert_w_round_debug);
    register_demo!(runner, demo_complex_float_lambert_w_round_ref);
    register_demo!(runner, demo_complex_float_lambert_w_round_ref_debug);
    register_demo!(runner, demo_complex_float_lambert_w_round_assign);
    register_demo!(runner, demo_complex_float_lambert_w_round_assign_debug);

    register_bench!(
        runner,
        benchmark_complex_float_lambert_w_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_lambert_w_assign);
    register_bench!(
        runner,
        benchmark_complex_float_lambert_w_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_lambert_w_prec_round_assign);
    register_bench!(
        runner,
        benchmark_complex_float_lambert_w_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_lambert_w_prec_assign);
    register_bench!(
        runner,
        benchmark_complex_float_lambert_w_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_lambert_w_round_assign);
}

fn demo_complex_float_lambert_w(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.lambert_w(&k);
        println!("({x_old}).lambert_w(&{k}) = {z}");
    }
}

fn demo_complex_float_lambert_w_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.lambert_w(&k);
        println!(
            "({:#x}).lambert_w(&{k}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).lambert_w(&k);
        println!("(&{x}).lambert_w(&{k}) = {z}");
    }
}

fn demo_complex_float_lambert_w_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).lambert_w(&k);
        println!(
            "(&{:#x}).lambert_w(&{k}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.lambert_w_assign(&k);
        println!("x := {x_old}; x.lambert_w_assign(&{k}); x = {x}");
    }
}

fn demo_complex_float_lambert_w_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.lambert_w_assign(&k);
        println!(
            "x := {:#x}; x.lambert_w_assign(&{k}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w(&Integer)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.lambert_w(&Integer)", &mut |(x, k)| {
                no_out!(x.lambert_w(&k));
            }),
            ("(&ComplexFloat).lambert_w(&Integer)", &mut |(x, k)| {
                no_out!((&x).lambert_w(&k));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w_assign(&Integer)",
        BenchmarkType::Single,
        complex_float_pow_integer_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, k)| {
            no_out!(x.lambert_w_assign(&k));
        })],
    );
}

fn demo_complex_float_lambert_w_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, prec_re, prec_im, rm_re, rm_im) in complex_float_lambert_w_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.lambert_w_prec_round(&k, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).lambert_w_prec_round(&{k}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_lambert_w_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, prec_re, prec_im, rm_re, rm_im) in complex_float_lambert_w_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.lambert_w_prec_round(&k, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).lambert_w_prec_round(&{k}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, prec_re, prec_im, rm_re, rm_im) in complex_float_lambert_w_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.lambert_w_prec_round_ref(&k, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).lambert_w_prec_round_ref(&{k}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_lambert_w_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, k, prec_re, prec_im, rm_re, rm_im) in complex_float_lambert_w_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.lambert_w_prec_round_ref(&k, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).lambert_w_prec_round_ref(&{k}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k, prec_re, prec_im, rm_re, rm_im) in
        complex_float_lambert_w_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.lambert_w_prec_round_assign(&k, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.lambert_w_prec_round_assign(&{k}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_lambert_w_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, k, prec_re, prec_im, rm_re, rm_im) in
        complex_float_lambert_w_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.lambert_w_prec_round_assign(&k, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.lambert_w_prec_round_assign(&{k}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w_prec_round(&Integer, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_lambert_w_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.lambert_w_prec_round(&Integer, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, k, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.lambert_w_prec_round(&k, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).lambert_w_prec_round_ref(&Integer, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, k, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.lambert_w_prec_round_ref(&k, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w_prec_round_assign(&Integer, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_lambert_w_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            k,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.lambert_w_prec_round_assign(&k, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_lambert_w_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.lambert_w_prec(&k, prec_re, prec_im);
        println!(
            "({x_old}).lambert_w_prec(&{k}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_lambert_w_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.lambert_w_prec(&k, prec_re, prec_im);
        println!(
            "({:#x}).lambert_w_prec(&{k}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.lambert_w_prec_ref(&k, prec_re, prec_im);
        println!(
            "(&{x}).lambert_w_prec_ref(&{k}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_lambert_w_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.lambert_w_prec_ref(&k, prec_re, prec_im);
        println!(
            "(&{:#x}).lambert_w_prec_ref(&{k}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.lambert_w_prec_assign(&k, prec_re, prec_im);
        println!(
            "x := {x_old}; x.lambert_w_prec_assign(&{k}, {prec_re}, {prec_im}) = ({o_re:?}, \
            {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_lambert_w_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.lambert_w_prec_assign(&k, prec_re, prec_im);
        println!(
            "x := {:#x}; x.lambert_w_prec_assign(&{k}, {prec_re}, {prec_im}) = ({o_re:?}, \
            {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w_prec(&Integer, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.lambert_w_prec(&Integer, u64, u64)",
                &mut |(x, k, prec_re, prec_im)| {
                    no_out!(x.lambert_w_prec(&k, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).lambert_w_prec_ref(&Integer, u64, u64)",
                &mut |(x, k, prec_re, prec_im)| {
                    no_out!(x.lambert_w_prec_ref(&k, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w_prec_assign(&Integer, u64, u64)",
        BenchmarkType::Single,
        complex_float_pow_integer_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, k, prec_re, prec_im)| {
            no_out!(x.lambert_w_prec_assign(&k, prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_lambert_w_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, rm_re, rm_im) in complex_float_lambert_w_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.lambert_w_round(&k, rm_re, rm_im);
        println!("({x_old}).lambert_w_round(&{k}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_lambert_w_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, rm_re, rm_im) in complex_float_lambert_w_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.lambert_w_round(&k, rm_re, rm_im);
        println!(
            "({:#x}).lambert_w_round(&{k}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, rm_re, rm_im) in complex_float_lambert_w_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.lambert_w_round_ref(&k, rm_re, rm_im);
        println!("(&{x}).lambert_w_round_ref(&{k}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_lambert_w_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, k, rm_re, rm_im) in complex_float_lambert_w_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.lambert_w_round_ref(&k, rm_re, rm_im);
        println!(
            "(&{:#x}).lambert_w_round_ref(&{k}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_lambert_w_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k, rm_re, rm_im) in complex_float_lambert_w_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.lambert_w_round_assign(&k, rm_re, rm_im);
        println!(
            "x := {x_old}; x.lambert_w_round_assign(&{k}, {rm_re}, {rm_im}) = ({o_re:?}, \
            {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_lambert_w_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, k, rm_re, rm_im) in complex_float_lambert_w_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.lambert_w_round_assign(&k, rm_re, rm_im);
        println!(
            "x := {:#x}; x.lambert_w_round_assign(&{k}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); \
            x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w_round(&Integer, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_lambert_w_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.lambert_w_round(&Integer, RoundingMode, RoundingMode)",
                &mut |(x, k, rm_re, rm_im)| {
                    no_out!(x.lambert_w_round(&k, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).lambert_w_round_ref(&Integer, RoundingMode, RoundingMode)",
                &mut |(x, k, rm_re, rm_im)| {
                    no_out!(x.lambert_w_round_ref(&k, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_lambert_w_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.lambert_w_round_assign(&Integer, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_lambert_w_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, k, rm_re, rm_im)| {
            no_out!(x.lambert_w_round_assign(&k, rm_re, rm_im));
        })],
    );
}
