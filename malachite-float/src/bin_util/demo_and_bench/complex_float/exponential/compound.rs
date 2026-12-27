// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::exponential::traits::{Compound, CompoundAssign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::{
    pair_1_complex_float_complexity_bucketer, quadruple_1_complex_float_complexity_bucketer,
    sextuple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_compound_part_precs_and_rms_gen, complex_float_compound_rms_gen,
    complex_float_pow_s_pair_gen, complex_float_pow_s_part_precs_gen,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_compound);
    register_demo!(runner, demo_complex_float_compound_debug);
    register_demo!(runner, demo_complex_float_compound_ref);
    register_demo!(runner, demo_complex_float_compound_ref_debug);
    register_demo!(runner, demo_complex_float_compound_assign);
    register_demo!(runner, demo_complex_float_compound_assign_debug);
    register_demo!(runner, demo_complex_float_compound_prec_round);
    register_demo!(runner, demo_complex_float_compound_prec_round_debug);
    register_demo!(runner, demo_complex_float_compound_prec_round_ref);
    register_demo!(runner, demo_complex_float_compound_prec_round_ref_debug);
    register_demo!(runner, demo_complex_float_compound_prec_round_assign);
    register_demo!(runner, demo_complex_float_compound_prec_round_assign_debug);
    register_demo!(runner, demo_complex_float_compound_prec);
    register_demo!(runner, demo_complex_float_compound_prec_debug);
    register_demo!(runner, demo_complex_float_compound_prec_ref);
    register_demo!(runner, demo_complex_float_compound_prec_ref_debug);
    register_demo!(runner, demo_complex_float_compound_prec_assign);
    register_demo!(runner, demo_complex_float_compound_prec_assign_debug);
    register_demo!(runner, demo_complex_float_compound_round);
    register_demo!(runner, demo_complex_float_compound_round_debug);
    register_demo!(runner, demo_complex_float_compound_round_ref);
    register_demo!(runner, demo_complex_float_compound_round_ref_debug);
    register_demo!(runner, demo_complex_float_compound_round_assign);
    register_demo!(runner, demo_complex_float_compound_round_assign_debug);

    register_bench!(runner, benchmark_complex_float_compound_evaluation_strategy);
    register_bench!(runner, benchmark_complex_float_compound_assign);
    register_bench!(
        runner,
        benchmark_complex_float_compound_prec_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_compound_prec_round_assign);
    register_bench!(
        runner,
        benchmark_complex_float_compound_prec_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_compound_prec_assign);
    register_bench!(
        runner,
        benchmark_complex_float_compound_round_evaluation_strategy
    );
    register_bench!(runner, benchmark_complex_float_compound_round_assign);
}

fn demo_complex_float_compound(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.compound(n);
        println!("({x_old}).compound({n}) = {z}");
    }
}

fn demo_complex_float_compound_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = x.compound(n);
        println!(
            "({:#x}).compound({n}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let z = (&x).compound(n);
        println!("(&{x}).compound({n}) = {z}");
    }
}

fn demo_complex_float_compound_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let z = (&x).compound(n);
        println!(
            "(&{:#x}).compound({n}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.compound_assign(n);
        println!("x := {x_old}; x.compound_assign({n}); x = {x}");
    }
}

fn demo_complex_float_compound_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n) in complex_float_pow_s_pair_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.compound_assign(n);
        println!(
            "x := {:#x}; x.compound_assign({n}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound(i64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_s_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat.compound(i64)", &mut |(x, n)| {
                no_out!(x.compound(n));
            }),
            ("(&ComplexFloat).compound(i64)", &mut |(x, n)| {
                no_out!((&x).compound(n));
            }),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound_assign(i64)",
        BenchmarkType::Single,
        complex_float_pow_s_pair_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, n)| {
            no_out!(x.compound_assign(n));
        })],
    );
}

fn demo_complex_float_compound_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_compound_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.compound_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({x_old}).compound_prec_round({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_compound_prec_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_compound_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.compound_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "({:#x}).compound_prec_round({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_prec_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_compound_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.compound_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{x}).compound_prec_round_ref({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_compound_prec_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im, rm_re, rm_im) in complex_float_compound_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.compound_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "(&{:#x}).compound_prec_round_ref({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_prec_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in
        complex_float_compound_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.compound_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.compound_prec_round_assign({n}, {prec_re}, {prec_im}, {rm_re}, \
            {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_compound_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, n, prec_re, prec_im, rm_re, rm_im) in
        complex_float_compound_part_precs_and_rms_gen()
            .get(gm, config)
            .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.compound_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.compound_prec_round_assign({n}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) \
            = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound_prec_round(i64, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_compound_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &sextuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.compound_prec_round(i64, u64, u64, RoundingMode, RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.compound_prec_round(n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).compound_prec_round_ref(i64, u64, u64, RoundingMode, \
                RoundingMode)",
                &mut |(x, n, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(x.compound_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound_prec_round_assign(i64, u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_compound_part_precs_and_rms_gen().get(gm, config),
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
            no_out!(x.compound_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im));
        })],
    );
}

fn demo_complex_float_compound_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.compound_prec(n, prec_re, prec_im);
        println!("({x_old}).compound_prec({n}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_compound_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.compound_prec(n, prec_re, prec_im);
        println!(
            "({:#x}).compound_prec({n}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_prec_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.compound_prec_ref(n, prec_re, prec_im);
        println!("(&{x}).compound_prec_ref({n}, {prec_re}, {prec_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_compound_prec_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = x.compound_prec_ref(n, prec_re, prec_im);
        println!(
            "(&{:#x}).compound_prec_ref({n}, {prec_re}, {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_prec_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.compound_prec_assign(n, prec_re, prec_im);
        println!(
            "x := {x_old}; x.compound_prec_assign({n}, {prec_re}, {prec_im}) = ({o_re:?}, \
            {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_compound_prec_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, prec_re, prec_im) in complex_float_pow_s_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) = x.compound_prec_assign(n, prec_re, prec_im);
        println!(
            "x := {:#x}; x.compound_prec_assign({n}, {prec_re}, {prec_im}) = ({o_re:?}, {o_im:?}); \
            x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound_prec(i64, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_pow_s_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.compound_prec(i64, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.compound_prec(n, prec_re, prec_im));
                },
            ),
            (
                "(&ComplexFloat).compound_prec_ref(i64, u64, u64)",
                &mut |(x, n, prec_re, prec_im)| {
                    no_out!(x.compound_prec_ref(n, prec_re, prec_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound_prec_assign(i64, u64, u64)",
        BenchmarkType::Single,
        complex_float_pow_s_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, n, prec_re, prec_im)| {
            no_out!(x.compound_prec_assign(n, prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_compound_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_compound_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.compound_round(n, rm_re, rm_im);
        println!("({x_old}).compound_round({n}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_compound_round_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_compound_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = x.compound_round(n, rm_re, rm_im);
        println!(
            "({:#x}).compound_round({n}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_round_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_compound_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.compound_round_ref(n, rm_re, rm_im);
        println!("(&{x}).compound_round_ref({n}, {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})");
    }
}

fn demo_complex_float_compound_round_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, n, rm_re, rm_im) in complex_float_compound_rms_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) = x.compound_round_ref(n, rm_re, rm_im);
        println!(
            "(&{:#x}).compound_round_ref({n}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_compound_round_assign(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm_re, rm_im) in complex_float_compound_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.compound_round_assign(n, rm_re, rm_im);
        println!(
            "x := {x_old}; x.compound_round_assign({n}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); \
            x = {x}"
        );
    }
}

fn demo_complex_float_compound_round_assign_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (mut x, n, rm_re, rm_im) in complex_float_compound_rms_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.compound_round_assign(n, rm_re, rm_im);
        println!(
            "x := {:#x}; x.compound_round_assign({n}, {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x \
            = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound_round(i64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_compound_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat.compound_round(i64, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.compound_round(n, rm_re, rm_im));
                },
            ),
            (
                "(&ComplexFloat).compound_round_ref(i64, RoundingMode, RoundingMode)",
                &mut |(x, n, rm_re, rm_im)| {
                    no_out!(x.compound_round_ref(n, rm_re, rm_im));
                },
            ),
        ],
    );
}

#[allow(unused_must_use)]
fn benchmark_complex_float_compound_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.compound_round_assign(i64, RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_compound_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quadruple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, n, rm_re, rm_im)| {
            no_out!(x.compound_round_assign(n, rm_re, rm_im));
        })],
    );
}
