// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::num::float::NiceFloat;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::test_util::bench::bucketers::complex_float_complexity_bucketer;
use malachite_float::test_util::generators::{complex_float_gen, complex_float_gen_var_1};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

pub(crate) fn register(runner: &mut Runner) {
    register_primitive_float_demos!(runner, demo_primitive_float_try_from_complex_float);
    register_primitive_float_demos!(runner, demo_primitive_float_try_from_complex_float_debug);
    register_primitive_float_demos!(runner, demo_primitive_float_try_from_complex_float_ref);
    register_primitive_float_demos!(
        runner,
        demo_primitive_float_try_from_complex_float_ref_debug
    );
    register_primitive_float_demos!(runner, demo_primitive_float_convertible_from_complex_float);
    register_primitive_float_demos!(
        runner,
        demo_primitive_float_convertible_from_complex_float_debug
    );
    register_primitive_float_demos!(runner, demo_primitive_float_try_from_complex_float_real);
    register_primitive_float_demos!(
        runner,
        demo_primitive_float_try_from_complex_float_real_debug
    );
    register_primitive_float_demos!(runner, demo_primitive_float_try_from_complex_float_ref_real);
    register_primitive_float_demos!(
        runner,
        demo_primitive_float_try_from_complex_float_ref_real_debug
    );
    register_primitive_float_demos!(
        runner,
        demo_primitive_float_convertible_from_complex_float_real
    );
    register_primitive_float_demos!(
        runner,
        demo_primitive_float_convertible_from_complex_float_real_debug
    );

    register_primitive_float_benches!(
        runner,
        benchmark_primitive_float_try_from_complex_float_evaluation_strategy
    );
    register_primitive_float_benches!(
        runner,
        benchmark_primitive_float_convertible_from_complex_float_algorithms
    );
}

fn demo_primitive_float_try_from_complex_float<T: PrimitiveFloat + TryFrom<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old}) = Ok({})", T::NAME, NiceFloat(y));
        } else {
            println!("{}::try_from({x_old}) = Err", T::NAME);
        }
    }
}

fn demo_primitive_float_try_from_complex_float_debug<T: PrimitiveFloat + TryFrom<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!(
                "{}::try_from({:#x}) = Ok({})",
                T::NAME,
                ComparableComplexFloatRef(&x_old),
                NiceFloat(y)
            );
        } else {
            println!(
                "{}::try_from({:#x}) = Err",
                T::NAME,
                ComparableComplexFloatRef(&x_old)
            );
        }
    }
}

fn demo_primitive_float_try_from_complex_float_ref<
    T: PrimitiveFloat + for<'a> TryFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x}) = Ok({})", T::NAME, NiceFloat(y));
        } else {
            println!("{}::try_from(&{x}) = Err", T::NAME);
        }
    }
}

fn demo_primitive_float_try_from_complex_float_ref_debug<
    T: PrimitiveFloat + for<'a> TryFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!(
                "{}::try_from(&{:#x}) = Ok({})",
                T::NAME,
                ComparableComplexFloatRef(&x),
                NiceFloat(y)
            );
        } else {
            println!(
                "{}::try_from(&{:#x}) = Err",
                T::NAME,
                ComparableComplexFloatRef(&x)
            );
        }
    }
}

fn demo_primitive_float_convertible_from_complex_float<
    T: PrimitiveFloat + for<'a> ConvertibleFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!("{x} is convertible to {}", T::NAME);
        } else {
            println!("{x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_primitive_float_convertible_from_complex_float_debug<
    T: PrimitiveFloat + for<'a> ConvertibleFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!(
                "{:#x} is convertible to {}",
                ComparableComplexFloatRef(&x),
                T::NAME
            );
        } else {
            println!(
                "{:#x} is not convertible to {}",
                ComparableComplexFloatRef(&x),
                T::NAME
            );
        }
    }
}

fn demo_primitive_float_try_from_complex_float_real<T: PrimitiveFloat + TryFrom<ComplexFloat>>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!("{}::try_from({x_old}) = Ok({})", T::NAME, NiceFloat(y));
        } else {
            println!("{}::try_from({x_old}) = Err", T::NAME);
        }
    }
}

fn demo_primitive_float_try_from_complex_float_real_debug<
    T: PrimitiveFloat + TryFrom<ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = T::try_from(x) {
            println!(
                "{}::try_from({:#x}) = Ok({})",
                T::NAME,
                ComparableComplexFloatRef(&x_old),
                NiceFloat(y)
            );
        } else {
            println!(
                "{}::try_from({:#x}) = Err",
                T::NAME,
                ComparableComplexFloatRef(&x_old)
            );
        }
    }
}

fn demo_primitive_float_try_from_complex_float_ref_real<
    T: PrimitiveFloat + for<'a> TryFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!("{}::try_from(&{x}) = Ok({})", T::NAME, NiceFloat(y));
        } else {
            println!("{}::try_from(&{x}) = Err", T::NAME);
        }
    }
}

fn demo_primitive_float_try_from_complex_float_ref_real_debug<
    T: PrimitiveFloat + for<'a> TryFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if let Ok(y) = T::try_from(&x) {
            println!(
                "{}::try_from(&{:#x}) = Ok({})",
                T::NAME,
                ComparableComplexFloatRef(&x),
                NiceFloat(y)
            );
        } else {
            println!(
                "{}::try_from(&{:#x}) = Err",
                T::NAME,
                ComparableComplexFloatRef(&x)
            );
        }
    }
}

fn demo_primitive_float_convertible_from_complex_float_real<
    T: PrimitiveFloat + for<'a> ConvertibleFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!("{x} is convertible to {}", T::NAME);
        } else {
            println!("{x} is not convertible to {}", T::NAME);
        }
    }
}

fn demo_primitive_float_convertible_from_complex_float_real_debug<
    T: PrimitiveFloat + for<'a> ConvertibleFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if T::convertible_from(&x) {
            println!(
                "{:#x} is convertible to {}",
                ComparableComplexFloatRef(&x),
                T::NAME
            );
        } else {
            println!(
                "{:#x} is not convertible to {}",
                ComparableComplexFloatRef(&x),
                T::NAME
            );
        }
    }
}

fn benchmark_primitive_float_try_from_complex_float_evaluation_strategy<
    T: PrimitiveFloat + TryFrom<ComplexFloat> + for<'a> TryFrom<&'a ComplexFloat>,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "T::try_from(ComplexFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("T::try_from(ComplexFloat)", &mut |x| {
                no_out!(T::try_from(x).ok());
            }),
            ("T::try_from(&ComplexFloat)", &mut |x| {
                no_out!(T::try_from(&x).ok());
            }),
        ],
    );
}

fn benchmark_primitive_float_convertible_from_complex_float_algorithms<T>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) where
    T: PrimitiveFloat
        + for<'a> ConvertibleFrom<&'a ComplexFloat>
        + for<'a> TryFrom<&'a ComplexFloat>,
{
    run_benchmark(
        "T::convertible_from(&ComplexFloat)",
        BenchmarkType::Algorithms,
        complex_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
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
