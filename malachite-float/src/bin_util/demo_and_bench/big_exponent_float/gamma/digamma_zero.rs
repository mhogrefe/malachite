// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::bucketers::{pair_2_bucketer, triple_2_bucketer};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_float::BigExponentFloat;
use malachite_float::test_util::generators::{
    unsigned_pair_gen_var_57, unsigned_unsigned_rounding_mode_triple_gen_var_12,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_big_exponent_float_digamma_zero_prec_round);
    register_demo!(
        runner,
        demo_big_exponent_float_digamma_zero_prec_round_debug
    );
    register_demo!(runner, demo_big_exponent_float_digamma_zero_prec);
    register_demo!(runner, demo_big_exponent_float_digamma_zero_prec_debug);

    register_bench!(runner, benchmark_big_exponent_float_digamma_zero_prec_round);
    register_bench!(runner, benchmark_big_exponent_float_digamma_zero_prec);
}

fn demo_big_exponent_float_digamma_zero_prec_round(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p, rm) in unsigned_unsigned_rounding_mode_triple_gen_var_12()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "BigExponentFloat::digamma_zero_prec_round({}, {}, {}) = {:?}",
            n,
            p,
            rm,
            BigExponentFloat::digamma_zero_prec_round(n, p, rm)
        );
    }
}

fn demo_big_exponent_float_digamma_zero_prec_round_debug(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (n, p, rm) in unsigned_unsigned_rounding_mode_triple_gen_var_12()
        .get(gm, config)
        .take(limit)
    {
        let (x, o) = BigExponentFloat::digamma_zero_prec_round(n, p, rm);
        println!("BigExponentFloat::digamma_zero_prec_round({n}, {p}, {rm}) = ({x:#x}, {o:?})");
    }
}

fn demo_big_exponent_float_digamma_zero_prec(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in unsigned_pair_gen_var_57().get(gm, config).take(limit) {
        println!(
            "BigExponentFloat::digamma_zero_prec({}, {}) = {:?}",
            n,
            p,
            BigExponentFloat::digamma_zero_prec(n, p)
        );
    }
}

fn demo_big_exponent_float_digamma_zero_prec_debug(gm: GenMode, config: &GenConfig, limit: usize) {
    for (n, p) in unsigned_pair_gen_var_57().get(gm, config).take(limit) {
        let (x, o) = BigExponentFloat::digamma_zero_prec(n, p);
        println!("BigExponentFloat::digamma_zero_prec({n}, {p}) = ({x:#x}, {o:?})");
    }
}

fn benchmark_big_exponent_float_digamma_zero_prec_round(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::digamma_zero_prec_round(u64, u64, RoundingMode)",
        BenchmarkType::Single,
        unsigned_unsigned_rounding_mode_triple_gen_var_12().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_2_bucketer("prec"),
        &mut [("Malachite", &mut |(n, p, rm)| {
            no_out!(BigExponentFloat::digamma_zero_prec_round(n, p, rm));
        })],
    );
}

fn benchmark_big_exponent_float_digamma_zero_prec(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "BigExponentFloat::digamma_zero_prec(u64, u64)",
        BenchmarkType::Single,
        unsigned_pair_gen_var_57().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_2_bucketer("prec"),
        &mut [("Malachite", &mut |(n, p)| {
            no_out!(BigExponentFloat::digamma_zero_prec(n, p));
        })],
    );
}
