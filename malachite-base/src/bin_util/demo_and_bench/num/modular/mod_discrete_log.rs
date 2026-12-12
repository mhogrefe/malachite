// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::test_util::bench::bucketers::triple_3_bit_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::{
    unsigned_triple_gen_var_25, unsigned_triple_gen_var_26,
};
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_mod_discrete_log);
    register_unsigned_demos!(runner, demo_mod_discrete_log_prime_modulus);
    register_unsigned_demos!(runner, demo_mod_discrete_log_precomputed);
    register_unsigned_benches!(runner, benchmark_mod_discrete_log_algorithms);
    register_unsigned_benches!(runner, benchmark_mod_discrete_log_prime_modulus);
}

fn demo_mod_discrete_log<T: PrimitiveUnsigned>(gm: GenMode, config: &GenConfig, limit: usize) {
    for (b, a, n) in unsigned_triple_gen_var_25::<T>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "{b}.mod_discrete_log({a}, {n}) = {:?}",
            b.mod_discrete_log(a, n)
        );
    }
}

fn demo_mod_discrete_log_prime_modulus<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (b, a, p) in unsigned_triple_gen_var_26::<T>()
        .get(gm, config)
        .take(limit)
    {
        println!(
            "{b}.mod_discrete_log({a}, {p}) = {:?}",
            b.mod_discrete_log(a, p)
        );
    }
}

fn demo_mod_discrete_log_precomputed<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for (b, a, n) in unsigned_triple_gen_var_25::<T>()
        .get(gm, config)
        .take(limit)
    {
        let data = T::precompute_mod_discrete_log_data(&n);
        println!(
            "{b}.mod_discrete_log({a}, {n}) = {:?}",
            b.mod_discrete_log_precomputed(a, n, &data)
        );
    }
}

fn benchmark_mod_discrete_log_algorithms<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        &format!("{}.mod_discrete_log({}, {})", T::NAME, T::NAME, T::NAME),
        BenchmarkType::Algorithms,
        unsigned_triple_gen_var_25::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bit_bucketer("n"),
        &mut [
            ("default", &mut |(b, a, n)| {
                no_out!(b.mod_discrete_log(a, n));
            }),
            ("precomputed", &mut |(b, a, n)| {
                let data = T::precompute_mod_discrete_log_data(&n);
                no_out!(b.mod_discrete_log_precomputed(a, n, &data));
            }),
        ],
    );
}

fn benchmark_mod_discrete_log_prime_modulus<T: PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        &format!(
            "{}.mod_discrete_log({}, {}) with a prime modulus",
            T::NAME,
            T::NAME,
            T::NAME
        ),
        BenchmarkType::Single,
        unsigned_triple_gen_var_26::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_bit_bucketer("p"),
        &mut [("Malachite", &mut |(b, a, p)| {
            no_out!(b.mod_discrete_log(a, p));
        })],
    );
}
