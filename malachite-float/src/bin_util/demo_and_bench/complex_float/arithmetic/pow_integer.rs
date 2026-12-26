// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Pow, PowAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_pow_integer_pair_gen, complex_float_pow_integer_part_precs_and_rms_gen,
    complex_float_pow_integer_part_precs_gen, complex_float_pow_integer_rms_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_pow_integer);
    register_demo!(runner, demo_complex_float_pow_integer_debug);
    register_demo!(runner, demo_complex_float_pow_integer_val_ref);
    register_demo!(runner, demo_complex_float_pow_integer_val_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_ref_val);
    register_demo!(runner, demo_complex_float_pow_integer_ref_val_debug);
    register_demo!(runner, demo_complex_float_pow_integer_ref_ref);
    register_demo!(runner, demo_complex_float_pow_integer_ref_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_assign);
    register_demo!(runner, demo_complex_float_pow_integer_assign_debug);
    register_demo!(runner, demo_complex_float_pow_integer_assign_ref);
    register_demo!(runner, demo_complex_float_pow_integer_assign_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_prec_round);
    register_demo!(runner, demo_complex_float_pow_integer_prec_round_debug);
    register_demo!(runner, demo_complex_float_pow_integer_prec_round_val_ref);
    register_demo!(
        runner,
        demo_complex_float_pow_integer_prec_round_val_ref_debug
    );
    register_demo!(runner, demo_complex_float_pow_integer_prec_round_ref_val);
    register_demo!(
        runner,
        demo_complex_float_pow_integer_prec_round_ref_val_debug
    );
    register_demo!(runner, demo_complex_float_pow_integer_prec_round_ref_ref);
    register_demo!(
        runner,
        demo_complex_float_pow_integer_prec_round_ref_ref_debug
    );
    register_demo!(runner, demo_complex_float_pow_integer_prec_round_assign);
    register_demo!(
        runner,
        demo_complex_float_pow_integer_prec_round_assign_debug
    );
    register_demo!(runner, demo_complex_float_pow_integer_prec_round_assign_ref);
    register_demo!(
        runner,
        demo_complex_float_pow_integer_prec_round_assign_ref_debug
    );
    register_demo!(runner, demo_complex_float_pow_integer_prec);
    register_demo!(runner, demo_complex_float_pow_integer_prec_debug);
    register_demo!(runner, demo_complex_float_pow_integer_prec_val_ref);
    register_demo!(runner, demo_complex_float_pow_integer_prec_val_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_prec_ref_val);
    register_demo!(runner, demo_complex_float_pow_integer_prec_ref_val_debug);
    register_demo!(runner, demo_complex_float_pow_integer_prec_ref_ref);
    register_demo!(runner, demo_complex_float_pow_integer_prec_ref_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_prec_assign);
    register_demo!(runner, demo_complex_float_pow_integer_prec_assign_debug);
    register_demo!(runner, demo_complex_float_pow_integer_prec_assign_ref);
    register_demo!(runner, demo_complex_float_pow_integer_prec_assign_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_round);
    register_demo!(runner, demo_complex_float_pow_integer_round_debug);
    register_demo!(runner, demo_complex_float_pow_integer_round_val_ref);
    register_demo!(runner, demo_complex_float_pow_integer_round_val_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_round_ref_val);
    register_demo!(runner, demo_complex_float_pow_integer_round_ref_val_debug);
    register_demo!(runner, demo_complex_float_pow_integer_round_ref_ref);
    register_demo!(runner, demo_complex_float_pow_integer_round_ref_ref_debug);
    register_demo!(runner, demo_complex_float_pow_integer_round_assign);
    register_demo!(runner, demo_complex_float_pow_integer_round_assign_debug);
    register_demo!(runner, demo_complex_float_pow_integer_round_assign_ref);
    register_demo!(
        runner,
        demo_complex_float_pow_integer_round_assign_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_prec_round_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_prec_assign_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_pow_integer_round_assign_evaluation_strategy
    );
}

fn demo_complex_float_pow_integer(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let z = x.pow(n);
        println!("({x_old}).pow({n_old}) = {z}");
    }
}

fn demo_complex_float_pow_integer_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let z = x.pow(n);
        println!(
            "({:#x}).pow({n_old}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.pow(&n);
        println!("({x_old}).pow(&{n}) = {z}");
    }
}

fn demo_complex_float_pow_integer_val_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let z = x.pow(&n);
        println!(
            "({:#x}).pow(&{n}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let z = (&x).pow(n);
        println!("(&{x}).pow({n_old}) = {z}");
    }
}

fn demo_complex_float_pow_integer_ref_val_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let z = (&x).pow(n);
        println!(
            "(&{:#x}).pow({n_old}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).pow(&n);
        println!("(&{x}).pow(&{n}) = {z}");
    }
}

fn demo_complex_float_pow_integer_ref_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let z = (&x).pow(&n);
        println!(
            "(&{:#x}).pow(&{n}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        x.pow_assign(n);
        println!("x := {x_old}; x.pow_assign({n_old}); x = {x}");
    }
}

fn demo_complex_float_pow_integer_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        x.pow_assign(n);
        println!(
            "x := {:#x}; x.pow_assign({n_old}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_pow_integer_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.pow_assign(&n);
        println!("x := {x_old}; x.pow_assign(&{n}); x = {x}");
    }
}

fn demo_complex_float_pow_integer_assign_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_integer_pair_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        x.pow_assign(&n);
        println!(
            "x := {:#x}; x.pow_assign(&{n}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow(Integer)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.pow(Integer)", &mut |(x, n)| {
                no_out!(x.pow(n));
            }),
            ("ComplexFloat.pow(&Integer)", &mut |(x, n)| {
                no_out!(x.pow(&n));
            }),
            ("(&ComplexFloat).pow(Integer)", &mut |(x, n)| {
                no_out!((&x).pow(n));
            }),
            ("(&ComplexFloat).pow(&Integer)", &mut |(x, n)| {
                no_out!((&x).pow(&n));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow_assign(Integer)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.pow_assign(Integer)", &mut |(mut x, n)| {
                no_out!(x.pow_assign(n));
            }),
            ("ComplexFloat.pow_assign(&Integer)", &mut |(mut x, n)| {
                no_out!(x.pow_assign(&n));
            }),
        ],
    );
}

fn demo_complex_float_pow_integer_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).pow_integer_prec_round({n_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).pow_integer_prec_round({n_old}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_val_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_round_val_ref(&n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).pow_integer_prec_round_val_ref(&{n}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_round_val_ref(&n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).pow_integer_prec_round_val_ref(&{n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) \
            = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_ref_val(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_round_ref_val(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).pow_integer_prec_round_ref_val({n_old}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_round_ref_val(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).pow_integer_prec_round_ref_val({n_old}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_ref_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.pow_integer_prec_round_ref_ref(&n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).pow_integer_prec_round_ref_ref(&{n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
            ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_pow_integer_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.pow_integer_prec_round_ref_ref(&n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).pow_integer_prec_round_ref_ref(&{n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) \
            = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pow_integer_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (o_re, o_im) = x.pow_integer_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.pow_integer_prec_round_assign({n_old}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pow_integer_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (o_re, o_im) = x.pow_integer_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.pow_integer_prec_round_assign({n_old}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_assign_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pow_integer_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.pow_integer_prec_round_assign_ref(&n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.pow_integer_prec_round_assign_ref(&{n}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_pow_integer_prec_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in
        complex_float_pow_integer_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.pow_integer_prec_round_assign_ref(&n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.pow_integer_prec_round_assign_ref(&{n}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow_integer_prec_round(Integer, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.pow_integer_prec_round(Integer, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.pow_integer_prec_round(n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.pow_integer_prec_round_val_ref(&Integer, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.pow_integer_prec_round_val_ref(&n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).pow_integer_prec_round_ref_val(Integer, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.pow_integer_prec_round_ref_val(n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).pow_integer_prec_round_ref_ref(&Integer, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.pow_integer_prec_round_ref_ref(&n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_prec_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow_integer_prec_round_assign(Integer, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.pow_integer_prec_round_assign(Integer, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.pow_integer_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.pow_integer_prec_round_assign_ref(&Integer, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(mut x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(
                        x.pow_integer_prec_round_assign_ref(&n, prec_re, prec_im, rm_re, rm_im)
                    );
                },
            ),
        ],
    );
}

fn demo_complex_float_pow_integer_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec(n, prec_re, prec_im);
        println!(
            "({x_old}).pow_integer_prec({n_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec(n, prec_re, prec_im);
        println!(
            "({:#x}).pow_integer_prec({n_old}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_val_ref(&n, prec_re, prec_im);
        println!(
            "({x_old}).pow_integer_prec_val_ref(&{n}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_val_ref(&n, prec_re, prec_im);
        println!(
            "({:#x}).pow_integer_prec_val_ref(&{n}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_ref_val(n, prec_re, prec_im);
        println!(
            "(&{x}).pow_integer_prec_ref_val({n_old}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_prec_ref_val(n, prec_re, prec_im);
        println!(
            "(&{:#x}).pow_integer_prec_ref_val({n_old}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.pow_integer_prec_ref_ref(&n, prec_re, prec_im);
        println!(
            "(&{x}).pow_integer_prec_ref_ref(&{n}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_prec_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.pow_integer_prec_ref_ref(&n, prec_re, prec_im);
        println!(
            "(&{:#x}).pow_integer_prec_ref_ref(&{n}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (o_re, o_im) = x.pow_integer_prec_assign(n, prec_re, prec_im);
        println!(
            "x := {x_old}; x.pow_integer_prec_assign({n_old}, {prec_re}, {prec_im}) = ({o_re:?}, \
            {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_pow_integer_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (o_re, o_im) = x.pow_integer_prec_assign(n, prec_re, prec_im);
        println!(
            "x := {:#x}; x.pow_integer_prec_assign({n_old}, {prec_re}, {prec_im}) = ({o_re:?}, \
            {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_pow_integer_prec_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.pow_integer_prec_assign_ref(&n, prec_re, prec_im);
        println!(
            "x := {x_old}; x.pow_integer_prec_assign_ref(&{n}, {prec_re}, {prec_im}) = ({o_re:?}, \
            {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_pow_integer_prec_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_integer_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.pow_integer_prec_assign_ref(&n, prec_re, prec_im);
        println!(
            "x := {:#x}; x.pow_integer_prec_assign_ref(&{n}, {prec_re}, {prec_im}) = ({o_re:?}, \
            {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow_integer_prec(Integer, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.pow_integer_prec(Integer, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.pow_integer_prec(n, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.pow_integer_prec_val_ref(&Integer, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.pow_integer_prec_val_ref(&n, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).pow_integer_prec_ref_val(Integer, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.pow_integer_prec_ref_val(n, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).pow_integer_prec_ref_ref(&Integer, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.pow_integer_prec_ref_ref(&n, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_prec_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow_integer_prec_assign(Integer, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.pow_integer_prec_assign(Integer, u64, u64)",
                &mut |(mut x, n, prec_re, prec_im)| {
                    no_out!(x.pow_integer_prec_assign(n, prec_re, prec_im));
                },
            ),
            (
                "ComplexFloat.pow_integer_prec_assign_ref(&Integer, u64, u64)",
                &mut |(mut x, n, prec_re, prec_im)| {
                    no_out!(x.pow_integer_prec_assign_ref(&n, prec_re, prec_im));
                },
            ),
        ],
    );
}

fn demo_complex_float_pow_integer_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_round(n, rm_re, rm_im);
        println!(
            "({x_old}).pow_integer_round({n_old}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_round(n, rm_re, rm_im);
        println!(
            "({:#x}).pow_integer_round({n_old}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_round_val_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.pow_integer_round_val_ref(&n, rm_re, rm_im);
        println!(
            "({x_old}).pow_integer_round_val_ref(&{n}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_round_val_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.pow_integer_round_val_ref(&n, rm_re, rm_im);
        println!(
            "({:#x}).pow_integer_round_val_ref(&{n}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_round_ref_val(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_round_ref_val(n, rm_re, rm_im);
        println!(
            "(&{x}).pow_integer_round_ref_val({n_old}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, \
            {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_round_ref_val_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let n_old = n.clone();
        let (z, o_re, o_im) = x.pow_integer_round_ref_val(n, rm_re, rm_im);
        println!(
            "(&{:#x}).pow_integer_round_ref_val({n_old}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_round_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.pow_integer_round_ref_ref(&n, rm_re, rm_im);
        println!(
            "(&{x}).pow_integer_round_ref_ref(&{n}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_pow_integer_round_ref_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.pow_integer_round_ref_ref(&n, rm_re, rm_im);
        println!(
            "(&{:#x}).pow_integer_round_ref_ref(&{n}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_pow_integer_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (o_re, o_im) = x.pow_integer_round_assign(n, rm_re, rm_im);
        println!(
            "x := {x_old}; x.pow_integer_round_assign({n_old}, {rm_re}, {rm_im}) = ({o_re:?}, \
            {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_pow_integer_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let n_old = n.clone();
        let (o_re, o_im) = x.pow_integer_round_assign(n, rm_re, rm_im);
        println!(
            "x := {:#x}; x.pow_integer_round_assign({n_old}, {rm_re}, {rm_im}) = ({o_re:?}, \
            {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

fn demo_complex_float_pow_integer_round_assign_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.pow_integer_round_assign_ref(&n, rm_re, rm_im);
        println!(
            "x := {x_old}; x.pow_integer_round_assign_ref(&{n}, {rm_re}, {rm_im}) = ({o_re:?}, \
            {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_pow_integer_round_assign_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, rm_re, rm_im) in complex_float_pow_integer_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.pow_integer_round_assign_ref(&n, rm_re, rm_im);
        println!(
            "x := {:#x}; x.pow_integer_round_assign_ref(&{n}, {rm_re}, {rm_im}) = ({o_re:?}, \
            {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow_integer_round(Integer, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.pow_integer_round(Integer, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.pow_integer_round(n, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.pow_integer_round_val_ref(&Integer, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.pow_integer_round_val_ref(&n, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).pow_integer_round_ref_val(Integer, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.pow_integer_round_ref_val(n, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).pow_integer_round_ref_ref(&Integer, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.pow_integer_round_ref_ref(&n, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_pow_integer_round_assign_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.pow_integer_round_assign(Integer, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_integer_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.pow_integer_round_assign(Integer, RoundingMode, RoundingMode)",
                &mut |(mut x, n, rm_re, rm_im)| {
                    no_out!(x.pow_integer_round_assign(n, rm_re, rm_im));
                },
            ),
            (
                "ComplexFloat.pow_integer_round_assign_ref(&Integer, RoundingMode, RoundingMode)",
                &mut |(mut x, n, rm_re, rm_im)| {
                    no_out!(x.pow_integer_round_assign_ref(&n, rm_re, rm_im));
                },
            ),
        ],
    );
}
