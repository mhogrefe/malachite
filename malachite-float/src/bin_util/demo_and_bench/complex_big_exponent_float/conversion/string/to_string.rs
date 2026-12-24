// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ToStringBase;
use malachite_base::strings::{
    ToBinaryString, ToDebugString, ToLowerHexString, ToOctalString, ToUpperHexString,
};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::bench::bucketers::{
    complex_big_exponent_float_complexity_bucketer,
    pair_1_complex_big_exponent_float_complexity_bucketer,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_gen_var_1,
    complex_big_exponent_float_gen_var_2, complex_big_exponent_float_unsigned_pair_gen_var_1,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_complex_big_exponent_float_to_string);
    register_demo!(runner, demo_complex_big_exponent_float_to_string_real);
    register_demo!(runner, demo_complex_big_exponent_float_to_string_imaginary);
    register_demo!(runner, demo_complex_big_exponent_float_to_debug_string);
    register_demo!(runner, demo_complex_big_exponent_float_to_lower_hex_string);
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_to_lower_hex_string
    );
    register_demo!(runner, demo_complex_big_exponent_float_to_upper_hex_string);
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_to_upper_hex_string
    );
    register_demo!(runner, demo_complex_big_exponent_float_to_binary_string);
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_to_binary_string
    );
    register_demo!(runner, demo_complex_big_exponent_float_to_octal_string);
    register_demo!(
        runner,
        demo_comparable_complex_big_exponent_float_to_octal_string
    );
    register_demo!(runner, demo_complex_big_exponent_float_to_string_base);
    register_demo!(runner, demo_complex_big_exponent_float_to_string_base_upper);

    register_bench!(runner, benchmark_complex_big_exponent_float_to_string);
    register_bench!(runner, benchmark_complex_big_exponent_float_to_debug_string);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_to_lower_hex_string
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_to_upper_hex_string
    );
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_to_binary_string
    );
    register_bench!(runner, benchmark_complex_big_exponent_float_to_octal_string);
    register_bench!(runner, benchmark_complex_big_exponent_float_to_string_base);
    register_bench!(
        runner,
        benchmark_complex_big_exponent_float_to_string_base_upper
    );
}

fn demo_complex_big_exponent_float_to_string(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!("{x}");
    }
}

fn demo_complex_big_exponent_float_to_string_real(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        println!("{x}");
    }
}

fn demo_complex_big_exponent_float_to_string_imaginary(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen_var_2()
        .get(gm, config)
        .take(limit)
    {
        println!("{x}");
    }
}

fn demo_complex_big_exponent_float_to_debug_string(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!("to_debug_string({x}) = {}", x.to_debug_string());
    }
}

fn demo_complex_big_exponent_float_to_lower_hex_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!("to_lower_hex_string({x}) = {}", x.to_lower_hex_string());
    }
}

fn demo_comparable_complex_big_exponent_float_to_lower_hex_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!(
            "to_lower_hex_string({x}) = {}",
            ComparableComplexBigExponentFloatRef(&x).to_lower_hex_string()
        );
    }
}

fn demo_complex_big_exponent_float_to_upper_hex_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!("to_upper_hex_string({x}) = {}", x.to_upper_hex_string());
    }
}

fn demo_comparable_complex_big_exponent_float_to_upper_hex_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!(
            "to_upper_hex_string({x}) = {}",
            ComparableComplexBigExponentFloatRef(&x).to_upper_hex_string()
        );
    }
}

fn demo_complex_big_exponent_float_to_binary_string(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!("to_binary_string({x}) = {}", x.to_binary_string());
    }
}

fn demo_comparable_complex_big_exponent_float_to_binary_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!(
            "to_binary_string({x}) = {}",
            ComparableComplexBigExponentFloatRef(&x).to_binary_string()
        );
    }
}

fn demo_complex_big_exponent_float_to_octal_string(gm: GenMode, config: &GenConfig, limit: usize) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!("to_octal_string({x}) = {}", x.to_octal_string());
    }
}

fn demo_comparable_complex_big_exponent_float_to_octal_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for x in complex_big_exponent_float_gen().get(gm, config).take(limit) {
        println!(
            "to_octal_string({x}) = {}",
            ComparableComplexBigExponentFloatRef(&x).to_octal_string()
        );
    }
}

fn demo_complex_big_exponent_float_to_string_base(gm: GenMode, config: &GenConfig, limit: usize) {
    for (x, base) in complex_big_exponent_float_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        println!("({x}).to_string_base({base}) = {}", x.to_string_base(base));
    }
}

fn demo_complex_big_exponent_float_to_string_base_upper(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (x, base) in complex_big_exponent_float_unsigned_pair_gen_var_1()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "({x}).to_string_base_upper({base}) = {}",
            x.to_string_base_upper(base)
        );
    }
}

fn benchmark_complex_big_exponent_float_to_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_string()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.to_string());
        })],
    );
}

fn benchmark_complex_big_exponent_float_to_debug_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_debug_string()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.to_debug_string());
        })],
    );
}

fn benchmark_complex_big_exponent_float_to_lower_hex_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_lower_hex_string()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.to_lower_hex_string());
        })],
    );
}

fn benchmark_complex_big_exponent_float_to_upper_hex_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_upper_hex_string()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.to_upper_hex_string());
        })],
    );
}

fn benchmark_complex_big_exponent_float_to_binary_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_binary_string()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.to_binary_string());
        })],
    );
}

fn benchmark_complex_big_exponent_float_to_octal_string(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_octal_string()",
        BenchmarkType::Single,
        complex_big_exponent_float_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |x| {
            no_out!(x.to_octal_string());
        })],
    );
}

fn benchmark_complex_big_exponent_float_to_string_base(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_string_base(u8)",
        BenchmarkType::Single,
        complex_big_exponent_float_unsigned_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(x.to_string_base(base));
        })],
    );
}

fn benchmark_complex_big_exponent_float_to_string_base_upper(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "ComplexBigExponentFloat.to_string_base_upper(u8)",
        BenchmarkType::Single,
        complex_big_exponent_float_unsigned_pair_gen_var_1().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_complex_big_exponent_float_complexity_bucketer("x"),
        &mut [("Malachite", &mut |(x, base)| {
            no_out!(x.to_string_base_upper(base));
        })],
    );
}
