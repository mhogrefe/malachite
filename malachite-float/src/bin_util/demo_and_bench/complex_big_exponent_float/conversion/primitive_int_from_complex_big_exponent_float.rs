// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::bench::bucketers::complex_big_exponent_float_complexity_bucketer;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_gen_var_1,
};

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_unsigned_try_from_complex_big_exponent_float);
    register_unsigned_demos!(
        runner,
        demo_unsigned_try_from_complex_big_exponent_float_debug
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_try_from_complex_big_exponent_float_ref
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_try_from_complex_big_exponent_float_ref_debug
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_convertible_from_complex_big_exponent_float
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_convertible_from_complex_big_exponent_float_debug
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_try_from_complex_big_exponent_float_real
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_try_from_complex_big_exponent_float_real_debug
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_try_from_complex_big_exponent_float_ref_real
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_try_from_complex_big_exponent_float_ref_real_debug
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_convertible_from_complex_big_exponent_float_real
    );
    register_unsigned_demos!(
        runner,
        demo_unsigned_convertible_from_complex_big_exponent_float_real_debug
    );
    register_signed_demos!(runner, demo_signed_try_from_complex_big_exponent_float);
    register_signed_demos!(
        runner,
        demo_signed_try_from_complex_big_exponent_float_debug
    );
    register_signed_demos!(runner, demo_signed_try_from_complex_big_exponent_float_ref);
    register_signed_demos!(
        runner,
        demo_signed_try_from_complex_big_exponent_float_ref_debug
    );
    register_signed_demos!(
        runner,
        demo_signed_convertible_from_complex_big_exponent_float
    );
    register_signed_demos!(
        runner,
        demo_signed_convertible_from_complex_big_exponent_float_debug
    );
    register_signed_demos!(runner, demo_signed_try_from_complex_big_exponent_float_real);
    register_signed_demos!(
        runner,
        demo_signed_try_from_complex_big_exponent_float_real_debug
    );
    register_signed_demos!(
        runner,
        demo_signed_try_from_complex_big_exponent_float_ref_real
    );
    register_signed_demos!(
        runner,
        demo_signed_try_from_complex_big_exponent_float_ref_real_debug
    );
    register_signed_demos!(
        runner,
        demo_signed_convertible_from_complex_big_exponent_float_real
    );
    register_signed_demos!(
        runner,
        demo_signed_convertible_from_complex_big_exponent_float_real_debug
    );

    register_unsigned_benches!(
        runner,
        benchmark_unsigned_try_from_complex_big_exponent_float_evaluation_strategy
    );
    register_unsigned_benches!(
        runner,
        benchmark_unsigned_convertible_from_complex_big_exponent_float_algorithms
    );
    register_signed_benches!(
        runner,
        benchmark_signed_try_from_complex_big_exponent_float_evaluation_strategy
    );
    register_signed_benches!(
        runner,
        benchmark_signed_convertible_from_complex_big_exponent_float_algorithms
    );
}

fn demo_unsigned_try_from_complex_big_exponent_float<
    T: PrimitiveUnsigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_try_from_complex_big_exponent_float_debug<
    T: PrimitiveUnsigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old:#x}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_try_from_complex_big_exponent_float_ref<
    T: PrimitiveUnsigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_try_from_complex_big_exponent_float_ref_debug<
    T: PrimitiveUnsigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x:#x}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_convertible_from_complex_big_exponent_float<
    T: PrimitiveUnsigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!("{x} is convertible to {}", T::NAME);
        } else {
            println!("{x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_unsigned_convertible_from_complex_big_exponent_float_debug<
    T: PrimitiveUnsigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!("{x:#x} is convertible to {}", T::NAME);
        } else {
            println!("{x:#x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_unsigned_try_from_complex_big_exponent_float_real<
    T: PrimitiveUnsigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_try_from_complex_big_exponent_float_real_debug<
    T: PrimitiveUnsigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old:#x}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_try_from_complex_big_exponent_float_ref_real<
    T: PrimitiveUnsigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_try_from_complex_big_exponent_float_ref_real_debug<
    T: PrimitiveUnsigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x:#x}) = Err", T::NAME);
        }
    }
}

fn demo_unsigned_convertible_from_complex_big_exponent_float_real<
    T: PrimitiveUnsigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if T::convertible_from(&x) {
            println!("{x} is convertible to {}", T::NAME);
        } else {
            println!("{x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_unsigned_convertible_from_complex_big_exponent_float_real_debug<
    T: PrimitiveUnsigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if T::convertible_from(&x) {
            println!("{x:#x} is convertible to {}", T::NAME);
        } else {
            println!("{x:#x} is not convertible to {}", T::NAME);
        }
    }
}

fn benchmark_unsigned_try_from_complex_big_exponent_float_evaluation_strategy<T>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    T: PrimitiveUnsigned
        + TryFrom<ComplexBigExponentFloat>
        + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
{
    run_benchmark(
        "T::try_from(ComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("T::try_from(ComplexBigExponentFloat)", &mut |x| {
                no_out!(T::try_from(x).ok());
            }),
            ("T::try_from(&ComplexBigExponentFloat)", &mut |x| {
                no_out!(T::try_from(&x).ok());
            }),
        ],
    );
}

fn benchmark_unsigned_convertible_from_complex_big_exponent_float_algorithms<T>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    T: PrimitiveUnsigned
        + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>
        + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
{
    run_benchmark(
        "T::convertible_from(&ComplexBigExponentFloat)",
        BenchmarkType::Algorithms,
        complex_big_exponent_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("standard", &mut |x| {
                no_out!(T::convertible_from(&x));
            }),
            ("using try_from", &mut |x| {
                no_out!(T::try_from(&x).is_ok());
            }),
        ],
    );
}

fn demo_signed_try_from_complex_big_exponent_float<
    T: PrimitiveSigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old}) = Err", T::NAME);
        }
    }
}

fn demo_signed_try_from_complex_big_exponent_float_debug<
    T: PrimitiveSigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old:#x}) = Err", T::NAME);
        }
    }
}

fn demo_signed_try_from_complex_big_exponent_float_ref<
    T: PrimitiveSigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x}) = Err", T::NAME);
        }
    }
}

fn demo_signed_try_from_complex_big_exponent_float_ref_debug<
    T: PrimitiveSigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x:#x}) = Err", T::NAME);
        }
    }
}

fn demo_signed_convertible_from_complex_big_exponent_float<
    T: PrimitiveSigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!("{x} is convertible to {}", T::NAME);
        } else {
            println!("{x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_signed_convertible_from_complex_big_exponent_float_debug<
    T: PrimitiveSigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!("{x:#x} is convertible to {}", T::NAME);
        } else {
            println!("{x:#x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_signed_try_from_complex_big_exponent_float_real<
    T: PrimitiveSigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old}) = Err", T::NAME);
        }
    }
}

fn demo_signed_try_from_complex_big_exponent_float_real_debug<
    T: PrimitiveSigned + TryFrom<ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from({x_old:#x}) = Err", T::NAME);
        }
    }
}

fn demo_signed_try_from_complex_big_exponent_float_ref_real<
    T: PrimitiveSigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x}) = Err", T::NAME);
        }
    }
}

fn demo_signed_try_from_complex_big_exponent_float_ref_real_debug<
    T: PrimitiveSigned + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x:#x}) = Ok({y})", T::NAME);
        } else {
            println!("{}::try_from(&{x:#x}) = Err", T::NAME);
        }
    }
}

fn demo_signed_convertible_from_complex_big_exponent_float_real<
    T: PrimitiveSigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if T::convertible_from(&x) {
            println!("{x} is convertible to {}", T::NAME);
        } else {
            println!("{x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_signed_convertible_from_complex_big_exponent_float_real_debug<
    T: PrimitiveSigned + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        if T::convertible_from(&x) {
            println!("{x:#x} is convertible to {}", T::NAME);
        } else {
            println!("{x:#x} is not convertible to {}", T::NAME);
        }
    }
}

fn benchmark_signed_try_from_complex_big_exponent_float_evaluation_strategy<T>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    T: PrimitiveSigned
        + TryFrom<ComplexBigExponentFloat>
        + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
{
    run_benchmark(
        "T::try_from(ComplexBigExponentFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_big_exponent_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("T::try_from(ComplexBigExponentFloat)", &mut |x| {
                no_out!(T::try_from(x).ok());
            }),
            ("T::try_from(&ComplexBigExponentFloat)", &mut |x| {
                no_out!(T::try_from(&x).ok());
            }),
        ],
    );
}

fn benchmark_signed_convertible_from_complex_big_exponent_float_algorithms<T>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    T: PrimitiveSigned
        + for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>
        + for<'a> TryFrom<&'a ComplexBigExponentFloat>,
{
    run_benchmark(
        "T::convertible_from(&ComplexBigExponentFloat)",
        BenchmarkType::Algorithms,
        complex_big_exponent_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [
            ("standard", &mut |x| {
                no_out!(T::convertible_from(&x));
            }),
            ("using try_from", &mut |x| {
                no_out!(T::try_from(&x).is_ok());
            }),
        ],
    );
}
