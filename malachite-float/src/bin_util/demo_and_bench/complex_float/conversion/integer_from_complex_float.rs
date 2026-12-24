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
use malachite_float::ComparableComplexFloatRef;
use malachite_float::test_util::bench::bucketers::complex_float_complexity_bucketer;
use malachite_float::test_util::generators::{complex_float_gen, complex_float_gen_var_1};
use malachite_nz::integer::Integer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_try_from_complex_float);
    register_demo!(runner, demo_integer_try_from_complex_float_debug);
    register_demo!(runner, demo_integer_try_from_complex_float_ref);
    register_demo!(runner, demo_integer_try_from_complex_float_ref_debug);
    register_demo!(runner, demo_integer_convertible_from_complex_float);
    register_demo!(runner, demo_integer_convertible_from_complex_float_debug);
    register_demo!(runner, demo_integer_try_from_complex_float_real);
    register_demo!(runner, demo_integer_try_from_complex_float_real_debug);
    register_demo!(runner, demo_integer_try_from_complex_float_ref_real);
    register_demo!(runner, demo_integer_try_from_complex_float_ref_real_debug);
    register_demo!(runner, demo_integer_convertible_from_complex_float_real);
    register_demo!(
        runner,
        demo_integer_convertible_from_complex_float_real_debug
    );

    register_bench!(
        runner,
        benchmark_integer_try_from_complex_float_evaluation_strategy
    );
    register_bench!(
        runner,
        benchmark_integer_convertible_from_complex_float_algorithms
    );
}

fn demo_integer_try_from_complex_float(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = Integer::try_from(x) {
            println!("Integer::try_from({x_old}) = Ok({y})");
        } else {
            println!("Integer::try_from({x_old}) = Err");
        }
    }
}

fn demo_integer_try_from_complex_float_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = Integer::try_from(x) {
            println!(
                "Integer::try_from({:#x}) = Ok({y})",
                ComparableComplexFloatRef(&x_old)
            );
        } else {
            println!(
                "Integer::try_from({:#x}) = Err",
                ComparableComplexFloatRef(&x_old)
            );
        }
    }
}

fn demo_integer_try_from_complex_float_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = Integer::try_from(&x) {
            println!("Integer::try_from(&{x}) = Ok({y})");
        } else {
            println!("Integer::try_from(&{x}) = Err");
        }
    }
}

fn demo_integer_try_from_complex_float_ref_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if let Ok(y) = Integer::try_from(&x) {
            println!(
                "Integer::try_from(&{:#x}) = Ok({y})",
                ComparableComplexFloatRef(&x)
            );
        } else {
            println!(
                "Integer::try_from(&{:#x}) = Err",
                ComparableComplexFloatRef(&x)
            );
        }
    }
}

fn demo_integer_convertible_from_complex_float(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if Integer::convertible_from(&x) {
            println!("{x} is convertible to an Integer");
        } else {
            println!("{x} is not convertible to an Integer");
        }
    }
}

fn demo_integer_convertible_from_complex_float_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen().get(gm, config).take(limit) {
        if Integer::convertible_from(&x) {
            println!(
                "{:#x} is convertible to an Integer",
                ComparableComplexFloatRef(&x)
            );
        } else {
            println!(
                "{:#x} is not convertible to an Integer",
                ComparableComplexFloatRef(&x)
            );
        }
    }
}

fn demo_integer_try_from_complex_float_real(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = Integer::try_from(x) {
            println!("Integer::try_from({x_old}) = Ok({y})");
        } else {
            println!("Integer::try_from({x_old}) = Err");
        }
    }
}

fn demo_integer_try_from_complex_float_real_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        let x_old = x.clone();
        if let Ok(y) = Integer::try_from(x) {
            println!(
                "Integer::try_from({:#x}) = Ok({y})",
                ComparableComplexFloatRef(&x_old)
            );
        } else {
            println!(
                "Integer::try_from({:#x}) = Err",
                ComparableComplexFloatRef(&x_old)
            );
        }
    }
}

fn demo_integer_try_from_complex_float_ref_real(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if let Ok(y) = Integer::try_from(&x) {
            println!("Integer::try_from(&{x}) = Ok({y})");
        } else {
            println!("Integer::try_from(&{x}) = Err");
        }
    }
}

fn demo_integer_try_from_complex_float_ref_real_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if let Ok(y) = Integer::try_from(&x) {
            println!(
                "Integer::try_from(&{:#x}) = Ok({y})",
                ComparableComplexFloatRef(&x)
            );
        } else {
            println!(
                "Integer::try_from(&{:#x}) = Err",
                ComparableComplexFloatRef(&x)
            );
        }
    }
}

fn demo_integer_convertible_from_complex_float_real(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if Integer::convertible_from(&x) {
            println!("{x} is convertible to an Integer");
        } else {
            println!("{x} is not convertible to an Integer");
        }
    }
}

fn demo_integer_convertible_from_complex_float_real_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_float_gen_var_1().get(gm, config).take(limit) {
        if Integer::convertible_from(&x) {
            println!(
                "{:#x} is convertible to an Integer",
                ComparableComplexFloatRef(&x)
            );
        } else {
            println!(
                "{:#x} is not convertible to an Integer",
                ComparableComplexFloatRef(&x)
            );
        }
    }
}

fn benchmark_integer_try_from_complex_float_evaluation_strategy(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Integer::try_from(ComplexFloat)",
        BenchmarkType::EvaluationStrategy,
        complex_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("Integer::try_from(ComplexFloat)", &mut |x| {
                no_out!(Integer::try_from(x).ok());
            }),
            ("Integer::try_from(&ComplexFloat)", &mut |x| {
                no_out!(Integer::try_from(&x).ok());
            }),
        ],
    );
}

fn benchmark_integer_convertible_from_complex_float_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Integer::convertible_from(&ComplexFloat)",
        BenchmarkType::Algorithms,
        complex_float_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_float_complexity_bucketer("x"),
        &mut [
            ("standard", &mut |x| {
                no_out!(Integer::convertible_from(&x));
            }),
            ("using try_from", &mut |x| {
                no_out!(Integer::try_from(&x).is_ok());
            }),
        ],
    );
}
