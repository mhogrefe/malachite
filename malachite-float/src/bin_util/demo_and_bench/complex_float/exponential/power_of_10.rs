// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::exponential::traits::{PowerOf10, PowerOf10Assign};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    complex_float_complexity_bucketer, quintuple_1_complex_float_complexity_bucketer,
    triple_1_complex_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_7, complex_float_part_precs_gen,
    complex_float_rms_gen_var_6,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_float_power_of_10_of_complex_float);
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_debug
    );
    register_demo!(runner, demo_complex_float_power_of_10_of_complex_float_ref);
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_assign
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_round_assign_debug
    );
    register_demo!(runner, demo_complex_float_power_of_10_of_complex_float_prec);
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_assign
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_prec_assign_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_round
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_round_assign
    );
    register_demo!(
        runner,
        demo_complex_float_power_of_10_of_complex_float_round_assign_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_prec_round_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_prec_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_prec_assign
    );
    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_power_of_10_of_complex_float_round_assign
    );
}

fn demo_complex_float_power_of_10_of_complex_float(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = ComplexFloat::power_of_10(x);
        println!("ComplexFloat::power_of_10({x_old}) = {z}");
    }
}

fn demo_complex_float_power_of_10_of_complex_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let z = ComplexFloat::power_of_10(x);
        println!(
            "ComplexFloat::power_of_10({:#x}) = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::power_of_10(&x);
        println!("ComplexFloat::power_of_10(&{x}) = {z}");
    }
}

fn demo_complex_float_power_of_10_of_complex_float_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let z = ComplexFloat::power_of_10(&x);
        println!(
            "ComplexFloat::power_of_10(&{:#x}) = {:#x}",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.power_of_10_assign();
        println!("x := {x_old}; x.power_of_10_assign(); x = {x}");
    }
}

fn demo_complex_float_power_of_10_of_complex_float_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for mut x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        x.power_of_10_assign();
        println!(
            "x := {:#x}; x.power_of_10_assign(); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_power_of_10_of_complex_float_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::power_of_10(ComplexFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("ComplexFloat::power_of_10(ComplexFloat)", &mut |x| {
                no_out!(ComplexFloat::power_of_10(x));
            }),
            ("ComplexFloat::power_of_10(&ComplexFloat)", &mut |x| {
                no_out!(ComplexFloat::power_of_10(&x));
            }),
        ],
    );
}

fn benchmark_complex_float_power_of_10_of_complex_float_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.power_of_10_assign()",
        BenchmarkType::Single,
        complex_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |mut x| {
            no_out!(x.power_of_10_assign());
        })],
    );
}

fn demo_complex_float_power_of_10_of_complex_float_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec_round(
            x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec_round({x_old}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec_round(
            x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec_round({:#x}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec_round_ref(&{x}, {prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec_round_ref(&{:#x}, {prec_re}, \
            {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.power_of_10_of_complex_float_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {x_old}; x.power_of_10_of_complex_float_prec_round_assign({prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im, rm_re, rm_im) in complex_float_part_precs_and_rms_gen_var_7()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (o_re, o_im) =
            x.power_of_10_of_complex_float_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        println!(
            "x := {:#x}; x.power_of_10_of_complex_float_prec_round_assign({prec_re}, {prec_im}, \
            {rm_re}, {rm_im}) = ({o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_power_of_10_of_complex_float_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::power_of_10_of_complex_float_prec_round(ComplexFloat, u64, u64, \
        RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_and_rms_gen_var_7().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::power_of_10_of_complex_float_prec_round(ComplexFloat, u64, u64, \
                RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::power_of_10_of_complex_float_prec_round(
                        x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::power_of_10_of_complex_float_prec_round_ref(&ComplexFloat, u64, \
                u64, RoundingMode, RoundingMode)",
                &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                    no_out!(ComplexFloat::power_of_10_of_complex_float_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_power_of_10_of_complex_float_prec_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.power_of_10_of_complex_float_prec_round_assign(u64, u64, RoundingMode, \
        RoundingMode)",
        BenchmarkType::Single,
        complex_float_part_precs_and_rms_gen_var_7().get(gm, config),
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
            no_out!(
                x.power_of_10_of_complex_float_prec_round_assign(prec_re, prec_im, rm_re, rm_im)
            );
        })],
    );
}

fn demo_complex_float_power_of_10_of_complex_float_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec({x_old}, {prec_re}, {prec_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec({:#x}, {prec_re}, {prec_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::power_of_10_of_complex_float_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec_ref(&{x}, {prec_re}, {prec_im}) = (\
            {z}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::power_of_10_of_complex_float_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_prec_ref(&{:#x}, {prec_re}, {prec_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.power_of_10_of_complex_float_prec_assign(prec_re, prec_im);
        println!(
            "x := {x_old}; x.power_of_10_of_complex_float_prec_assign({prec_re}, {prec_im}) = (\
            {o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_prec_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, prec_re, prec_im) in complex_float_part_precs_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.power_of_10_of_complex_float_prec_assign(prec_re, prec_im);
        println!(
            "x := {:#x}; x.power_of_10_of_complex_float_prec_assign({prec_re}, {prec_im}) = (\
            {o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_power_of_10_of_complex_float_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::power_of_10_of_complex_float_prec(ComplexFloat, u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::power_of_10_of_complex_float_prec(ComplexFloat, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::power_of_10_of_complex_float_prec(
                        x, prec_re, prec_im
                    ));
                },
            ),
            (
                "ComplexFloat::power_of_10_of_complex_float_prec_ref(&ComplexFloat, u64, u64)",
                &mut |(x, prec_re, prec_im)| {
                    no_out!(ComplexFloat::power_of_10_of_complex_float_prec_ref(
                        &x, prec_re, prec_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_power_of_10_of_complex_float_prec_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.power_of_10_of_complex_float_prec_assign(u64, u64)",
        BenchmarkType::Single,
        complex_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, prec_re, prec_im)| {
            no_out!(x.power_of_10_of_complex_float_prec_assign(prec_re, prec_im));
        })],
    );
}

fn demo_complex_float_power_of_10_of_complex_float_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_6().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_round(x, rm_re, rm_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_round({x_old}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_6().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_round(x, rm_re, rm_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_round({:#x}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_6().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::power_of_10_of_complex_float_round_ref(&x, rm_re, rm_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_round_ref(&{x}, {rm_re}, {rm_im}) = ({z}, \
            {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, rm_re, rm_im) in complex_float_rms_gen_var_6().get(gm, config).take(limit) {
        let (z, o_re, o_im) =
            ComplexFloat::power_of_10_of_complex_float_round_ref(&x, rm_re, rm_im);
        println!(
            "ComplexFloat::power_of_10_of_complex_float_round_ref(&{:#x}, {rm_re}, {rm_im}) = (\
            {:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, rm_re, rm_im) in complex_float_rms_gen_var_6().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.power_of_10_of_complex_float_round_assign(rm_re, rm_im);
        println!(
            "x := {x_old}; x.power_of_10_of_complex_float_round_assign({rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {x}"
        );
    }
}

fn demo_complex_float_power_of_10_of_complex_float_round_assign_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (mut x, rm_re, rm_im) in complex_float_rms_gen_var_6().get(gm, config).take(limit) {
        let x_old = x.clone();
        let (o_re, o_im) = x.power_of_10_of_complex_float_round_assign(rm_re, rm_im);
        println!(
            "x := {:#x}; x.power_of_10_of_complex_float_round_assign({rm_re}, {rm_im}) = (\
            {o_re:?}, {o_im:?}); x = {:#x}",
            ComparableComplexFloatRef(&x_old),
            ComparableComplexFloatRef(&x)
        );
    }
}

#[allow(unused_must_use)]
fn benchmark_complex_float_power_of_10_of_complex_float_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::power_of_10_of_complex_float_round(ComplexFloat, RoundingMode, \
        RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_float_rms_gen_var_6().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::power_of_10_of_complex_float_round(ComplexFloat, RoundingMode, \
                RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::power_of_10_of_complex_float_round(
                        x, rm_re, rm_im
                    ));
                },
            ),
            (
                "ComplexFloat::power_of_10_of_complex_float_round_ref(&ComplexFloat, RoundingMode, \
                RoundingMode)",
                &mut |(x, rm_re, rm_im)| {
                    no_out!(ComplexFloat::power_of_10_of_complex_float_round_ref(
                        &x, rm_re, rm_im
                    ));
                },
            ),
        ],
    );
}

fn benchmark_complex_float_power_of_10_of_complex_float_round_assign(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat.power_of_10_of_complex_float_round_assign(RoundingMode, RoundingMode)",
        BenchmarkType::Single,
        complex_float_rms_gen_var_6().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_1_complex_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(mut x, rm_re, rm_im)| {
            no_out!(x.power_of_10_of_complex_float_round_assign(rm_re, rm_im));
        })],
    );
}
