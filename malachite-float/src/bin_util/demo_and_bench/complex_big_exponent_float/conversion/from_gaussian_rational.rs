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
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::{
    quintuple_gaussian_rational_prec_prec_max_bucketer,
    triple_gaussian_rational_prec_prec_max_bucketer,
};
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_q::test_util::bench::bucketers::gaussian_rational_bit_bucketer;
use malachite_q::test_util::generators::gaussian_rational_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(
        runner,
        demo_complex_big_exponent_float_try_from_gaussian_rational
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_try_from_gaussian_rational_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_try_from_gaussian_rational_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_try_from_gaussian_rational_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_convertible_from_gaussian_rational
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec_round
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec_round_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec_round_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec_round_ref_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec_debug
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec_ref
    );
    register_demo!(
        runner,
        demo_complex_big_exponent_float_from_gaussian_rational_prec_ref_debug
    );

    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_try_from_gaussian_rational_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_convertible_from_gaussian_rational_algorithms
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_from_gaussian_rational_prec_round_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_from_gaussian_rational_prec_evaluation_strategy
    );
}

fn demo_complex_big_exponent_float_try_from_gaussian_rational(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexBigExponentFloat::try_from(x) {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Ok({y})");
        } else {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_try_from_gaussian_rational_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = ComplexBigExponentFloat::try_from(x) {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Ok({y:#x})");
        } else {
            println!("ComplexBigExponentFloat::try_from({x_old}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_try_from_gaussian_rational_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Ok({y})");
        } else {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_try_from_gaussian_rational_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Ok({y:#x})");
        } else {
            println!("ComplexBigExponentFloat::try_from(&{x}) = Err");
        }
    }
}

fn demo_complex_big_exponent_float_convertible_from_gaussian_rational(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in gaussian_rational_gen().get(gm, config).take(limit) {
        if ComplexBigExponentFloat::convertible_from(&x) {
            println!("{x} is convertible to a ComplexBigExponentFloat");
        } else {
            println!("{x} is not convertible to a ComplexBigExponentFloat");
        }
    }
}

fn benchmark_complex_big_exponent_float_try_from_gaussian_rational_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::try_from(GaussianRational)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &gaussian_rational_bit_bucketer("x"),
        &mut [
            (
                "ComplexBigExponentFloat::try_from(GaussianRational)",
                &mut |x| {
                    no_out!(ComplexBigExponentFloat::try_from(x).ok());
                },
            ),
            (
                "ComplexBigExponentFloat::try_from(&GaussianRational)",
                &mut |x| {
                    no_out!(ComplexBigExponentFloat::try_from(&x).ok());
                },
            ),
        ],
    );
}

fn benchmark_complex_big_exponent_float_convertible_from_gaussian_rational_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::convertible_from(&GaussianRational)",
        BenchmarkType::Algorithms,
        gaussian_rational_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &gaussian_rational_bit_bucketer("x"),
        &mut [
            ("standard", &mut |x| {
                no_out!(ComplexBigExponentFloat::convertible_from(&x));
            }),
            ("using try_from", &mut |x| {
                no_out!(ComplexBigExponentFloat::try_from(&x).is_ok());
            }),
        ],
    );
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in gaussian_rational_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
            x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec_round({x_old}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in gaussian_rational_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
            x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec_round({x_old}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({y:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec_round_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in gaussian_rational_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(&{x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec_round_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im, rm_re, rm_im) in gaussian_rational_part_precs_and_rms_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(&{x}, \
             {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({y:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn benchmark_complex_big_exponent_float_from_gaussian_rational_prec_round_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_gaussian_rational_prec_round(GaussianRational, \
         u64, u64, RoundingMode, RoundingMode)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_part_precs_and_rms_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &quintuple_gaussian_rational_prec_prec_max_bucketer("x"),
        &mut [
            ("by value", &mut |(x, prec_re, prec_im, rm_re, rm_im)| {
                no_out!(ComplexBigExponentFloat::from_gaussian_rational_prec_round(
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
                    ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im
                    )
                );
            }),
        ],
    );
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec(x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec({x_old}, {prec_re}, \
             {prec_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        let (y, o_re, o_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec(x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec({x_old}, {prec_re}, \
             {prec_im}) = ({y:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec_ref(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec_ref(&{x}, {prec_re}, \
             {prec_im}) = ({y}, {o_re:?}, {o_im:?})"
        );
    }
}

fn demo_complex_big_exponent_float_from_gaussian_rational_prec_ref_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, prec_re, prec_im) in gaussian_rational_part_precs_gen()
        .get(gm, config)
        .take(limit)
    {
        let (y, o_re, o_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_ref(&x, prec_re, prec_im);
        println!(
            "ComplexBigExponentFloat::from_gaussian_rational_prec_ref(&{x}, {prec_re}, \
             {prec_im}) = ({y:#x}, {o_re:?}, {o_im:?})"
        );
    }
}

fn benchmark_complex_big_exponent_float_from_gaussian_rational_prec_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat::from_gaussian_rational_prec(GaussianRational, \
         u64, u64)",
        BenchmarkType::EvaluationStrategy,
        gaussian_rational_part_precs_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_gaussian_rational_prec_prec_max_bucketer("x"),
        &mut [
            ("by value", &mut |(x, prec_re, prec_im)| {
                no_out!(ComplexBigExponentFloat::from_gaussian_rational_prec(
                    x, prec_re, prec_im
                ));
            }),
            ("by reference", &mut |(x, prec_re, prec_im)| {
                no_out!(ComplexBigExponentFloat::from_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im
                ));
            }),
        ],
    );
}
