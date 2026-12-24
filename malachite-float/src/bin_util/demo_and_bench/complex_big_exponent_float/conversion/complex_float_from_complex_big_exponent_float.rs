// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::{
    complex_big_exponent_float_complexity_bucketer,
    quintuple_complex_big_exponent_float_prec_prec_max_bucketer,
    triple_complex_big_exponent_float_prec_prec_max_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_float_try_from_complex_big_exponent_float
    );
    register_demo!(
        runner,
        demo_complex_float_try_from_complex_big_exponent_float_debug
    );
    register_demo!(
        runner,
        demo_complex_float_try_from_complex_big_exponent_float_ref
    );
    register_demo!(
        runner,
        demo_complex_float_try_from_complex_big_exponent_float_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_convertible_from_complex_big_exponent_float
    );
    register_demo!(
        runner,
        demo_complex_float_convertible_from_complex_big_exponent_float_debug
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec_round
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_float_from_complex_big_exponent_float_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_float_try_from_complex_big_exponent_float_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_convertible_from_complex_big_exponent_float_algorithms
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_complex_big_exponent_float_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_float_from_complex_big_exponent_float_prec_evaluation_strategy
    );
}

fn demo_complex_float_try_from_complex_big_exponent_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexFloat::try_from(x) {
            println!("ComplexFloat::try_from({x_old}) = Ok({y})");
        } else {
            println!("ComplexFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_float_try_from_complex_big_exponent_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexFloat::try_from(x) {
            println!(
                "ComplexFloat::try_from({x_old:#x}) = Ok({:#x})",
                ComparableComplexFloatRef(&y)
            );
        } else {
            println!("ComplexFloat::try_from({x_old:#x}) = Err");
        }
    }
}

fn demo_complex_float_try_from_complex_big_exponent_float_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexFloat::try_from(&x) {
            println!("ComplexFloat::try_from(&{x}) = Ok({y})");
        } else {
            println!("ComplexFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_float_try_from_complex_big_exponent_float_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexFloat::try_from(&x) {
            println!(
                "ComplexFloat::try_from(&{x:#x}) = Ok({:#x})",
                ComparableComplexFloatRef(&y)
            );
        } else {
            println!("ComplexFloat::try_from(&{x:#x}) = Err");
        }
    }
}

fn demo_complex_float_convertible_from_complex_big_exponent_float(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if ComplexFloat::convertible_from(&x) {
            println!("{x} is convertible to a ComplexFloat");
        } else {
            println!("{x} is not convertible to a ComplexFloat");
        }
    }
}

fn demo_complex_float_convertible_from_complex_big_exponent_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if ComplexFloat::convertible_from(&x) {
            println!("{x:#x} is convertible to a ComplexFloat");
        } else {
            println!("{x:#x} is not convertible to a ComplexFloat");
        }
    }
}

fn benchmark_complex_float_try_from_complex_big_exponent_float_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::try_from(ComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            (
                "ComplexFloat::try_from(ComplexBigExponentFloat)",
                &mut |x| {
                    no_out!(ComplexFloat::try_from(x).ok());
                },
            ),
            (
                "ComplexFloat::try_from(&ComplexBigExponentFloat)",
                &mut |x| {
                    no_out!(ComplexFloat::try_from(&x).ok());
                },
            ),
        ],
    );
}

fn benchmark_complex_float_convertible_from_complex_big_exponent_float_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::convertible_from(&ComplexBigExponentFloat)",
        BenchmarkType::Algorithms,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("standard", &mut |x| {
                no_out!(ComplexFloat::convertible_from(&x));
            }),
            ("using try_from", &mut |x| {
                no_out!(ComplexFloat::try_from(&x).is_ok());
            }),
        ],
    );
}

fn demo_complex_float_from_complex_big_exponent_float_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_big_exponent_float_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) = ComplexFloat::from_complex_big_exponent_float_prec_round(
            x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec_round({x_old}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_complex_big_exponent_float_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_big_exponent_float_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) = ComplexFloat::from_complex_big_exponent_float_prec_round(
            x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec_round({x_old:#x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y)
        );
    }
}

fn demo_complex_float_from_complex_big_exponent_float_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_big_exponent_float_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) = ComplexFloat::from_complex_big_exponent_float_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec_round_ref(&{x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_complex_big_exponent_float_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in complex_big_exponent_float_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) = ComplexFloat::from_complex_big_exponent_float_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec_round_ref(&{x:#x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y)
        );
    }
}

fn benchmark_complex_float_from_complex_big_exponent_float_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_complex_big_exponent_float_prec_round(ComplexBigExponentFloat, \
         u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_complex_big_exponent_float_prec_prec_max_bucketer("x"),
        &mut [
            ("by value", &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                no_out!(ComplexFloat::from_complex_big_exponent_float_prec_round(
                    x, prec_re, prec_im, rm_re, rm_im
                ));
            }),
            ("by reference", &mut |(
                x,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            )| {
                no_out!(
                    ComplexFloat::from_complex_big_exponent_float_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    )
                );
            }),
        ],
    );
}

fn demo_complex_float_from_complex_big_exponent_float_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) =
            ComplexFloat::from_complex_big_exponent_float_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec({x_old}, {prec_re}, \
             {prec_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_complex_big_exponent_float_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) =
            ComplexFloat::from_complex_big_exponent_float_prec(x, prec_re, prec_im);
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec({x_old:#x}, {prec_re}, \
             {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y)
        );
    }
}

fn demo_complex_float_from_complex_big_exponent_float_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) =
            ComplexFloat::from_complex_big_exponent_float_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec_ref(&{x}, {prec_re}, \
             {prec_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_float_from_complex_big_exponent_float_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in complex_big_exponent_float_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) =
            ComplexFloat::from_complex_big_exponent_float_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexFloat::from_complex_big_exponent_float_prec_ref(&{x:#x}, {prec_re}, \
             {prec_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&y)
        );
    }
}

fn benchmark_complex_float_from_complex_big_exponent_float_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexFloat::from_complex_big_exponent_float_prec(ComplexBigExponentFloat, \
         u64, u64)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_complex_big_exponent_float_prec_prec_max_bucketer("x"),
        &mut [
            ("by value", &mut |(x, prec_re, prec_im)| {
                no_out!(ComplexFloat::from_complex_big_exponent_float_prec(
                    x, prec_re, prec_im
                ));
            }),
            ("by reference", &mut |(x, prec_re, prec_im)| {
                no_out!(ComplexFloat::from_complex_big_exponent_float_prec_ref(
                    &x, prec_re, prec_im
                ));
            }),
        ],
    );
}
