// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Root, RootAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_pow_s_pair_gen, complex_float_pow_s_part_precs_gen,
    complex_float_root_s_part_precs_and_rms_gen, complex_float_root_s_rms_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_root_s);
    register_demo!(runner, demo_complex_float_root_s_debug);
    register_demo!(runner, demo_complex_float_root_s_ref);
    register_demo!(runner, demo_complex_float_root_s_ref_debug);
    register_demo!(runner, demo_complex_float_root_s_assign);
    register_demo!(runner, demo_complex_float_root_s_assign_debug);
    register_demo!(runner, demo_complex_float_root_s_prec_round);
    register_demo!(runner, demo_complex_float_root_s_prec_round_debug);
    register_demo!(runner, demo_complex_float_root_s_prec_round_ref);
    register_demo!(runner, demo_complex_float_root_s_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_root_s_prec_round_assign);
    register_demo!(runner, demo_complex_float_root_s_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_root_s_prec);
    register_demo!(runner, demo_complex_float_root_s_prec_debug);
    register_demo!(runner, demo_complex_float_root_s_prec_ref);
    register_demo!(runner, demo_complex_float_root_s_prec_ref_debug);
    register_demo!(runner, demo_complex_float_root_s_prec_assign);
    register_demo!(runner, demo_complex_float_root_s_prec_assign_debug);
    register_demo!(runner, demo_complex_float_root_s_round);
    register_demo!(runner, demo_complex_float_root_s_round_debug);
    register_demo!(runner, demo_complex_float_root_s_round_ref);
    register_demo!(runner, demo_complex_float_root_s_round_ref_debug);
    register_demo!(runner, demo_complex_float_root_s_round_assign);
    register_demo!(runner, demo_complex_float_root_s_round_assign_debug);

    register_bench!(runner, benchmark_complex_float_root_s_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_root_s_assign);
    register_bench!(
        runner,
        benchmark_complex_float_root_s_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_root_s_prec_round_assign);
    register_bench!(
        runner,
        benchmark_complex_float_root_s_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_root_s_prec_assign);
    register_bench!(
        runner,
        benchmark_complex_float_root_s_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_root_s_round_assign);
}

fn demo_complex_float_root_s(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.root(n);
        println!("({x_old}).root({n}) = {z}");
    }
}

fn demo_complex_float_root_s_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.root(n);
        println!(
            "({:#x}).root({n}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let z = (&x).root(n);
        println!("(&{x}).root({n}) = {z}");
    }
}

fn demo_complex_float_root_s_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let z = (&x).root(n);
        println!(
            "(&{:#x}).root({n}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.root_assign(n);
        println!("x := {x_old}; x.root_assign({n}); x = {x}");
    }
}

fn demo_complex_float_root_s_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.root_assign(n);
        println!(
            "x := {:#x}; x.root_assign({n}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root(i64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_s_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.root(i64)", &mut |(x, n)| {
                no_out!(x.root(n));
            }),
            ("(&ComplexFloat).root(i64)", &mut |(x, n)| {
                no_out!((&x).root(n));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root_assign(i64)",
        BenchmarkType::Single,
        complex_float_pow_s_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, n)| {
            no_out!(x.root_assign(n));
        })],
    );
}

fn demo_complex_float_root_s_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_root_s_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.root_s_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).root_s_prec_round({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_root_s_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_root_s_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.root_s_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).root_s_prec_round({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_root_s_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.root_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).root_s_prec_round_ref({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_root_s_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_root_s_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.root_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).root_s_prec_round_ref({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_root_s_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.root_s_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.root_s_prec_round_assign({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) \
            = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_root_s_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_root_s_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.root_s_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.root_s_prec_round_assign({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
            ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root_s_prec_round(i64, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_root_s_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.root_s_prec_round(i64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.root_s_prec_round(n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).root_s_prec_round_ref(i64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.root_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root_s_prec_round_assign(i64, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_root_s_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(
            mut x,
            n,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        )| {
            no_out!(x.root_s_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_root_s_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.root_s_prec(n, prec_re, prec_im);
        println!("({x_old}).root_s_prec({n}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_root_s_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.root_s_prec(n, prec_re, prec_im);
        println!(
            "({:#x}).root_s_prec({n}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.root_s_prec_ref(n, prec_re, prec_im);
        println!("(&{x}).root_s_prec_ref({n}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_root_s_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.root_s_prec_ref(n, prec_re, prec_im);
        println!(
            "(&{:#x}).root_s_prec_ref({n}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.root_s_prec_assign(n, prec_re, prec_im);
        println!(
            "x := {x_old}; x.root_s_prec_assign({n}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); \
            x = {x}"
        );
    }
}

fn demo_complex_float_root_s_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.root_s_prec_assign(n, prec_re, prec_im);
        println!(
            "x := {:#x}; x.root_s_prec_assign({n}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); x \
            = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root_s_prec(i64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_s_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.root_s_prec(i64, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.root_s_prec(n, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).root_s_prec_ref(i64, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.root_s_prec_ref(n, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root_s_prec_assign(i64, u64, u64)",
        BenchmarkType::Single,
        complex_float_pow_s_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, n, prec_re, prec_im)| {
            no_out!(x.root_s_prec_assign(n, prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_root_s_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_root_s_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.root_s_round(n, rm_re, rm_im);
        println!("({x_old}).root_s_round({n}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_root_s_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_root_s_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.root_s_round(n, rm_re, rm_im);
        println!(
            "({:#x}).root_s_round({n}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_root_s_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.root_s_round_ref(n, rm_re, rm_im);
        println!("(&{x}).root_s_round_ref({n}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_root_s_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_root_s_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.root_s_round_ref(n, rm_re, rm_im);
        println!(
            "(&{:#x}).root_s_round_ref({n}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_root_s_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm_re, rm_im) in complex_float_root_s_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.root_s_round_assign(n, rm_re, rm_im);
        println!(
            "x := {x_old}; x.root_s_round_assign({n}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x \
            = {x}"
        );
    }
}

fn demo_complex_float_root_s_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm_re, rm_im) in complex_float_root_s_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.root_s_round_assign(n, rm_re, rm_im);
        println!(
            "x := {:#x}; x.root_s_round_assign({n}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = \
            {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root_s_round(i64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_root_s_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.root_s_round(i64, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.root_s_round(n, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).root_s_round_ref(i64, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.root_s_round_ref(n, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_root_s_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.root_s_round_assign(i64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_root_s_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, n, rm_re, rm_im)| {
            no_out!(x.root_s_round_assign(n, rm_re, rm_im));
        })],
    );
}
