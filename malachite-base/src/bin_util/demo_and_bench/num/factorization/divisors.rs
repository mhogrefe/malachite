// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::{Divisors, UnorderedDivisors};
use malachite_base::test_util::bench::bucketers::unsigned_bit_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_divisors);
    register_unsigned_demos!(runner, demo_unordered_divisors);
    register_unsigned_benches!(runner, benchmark_divisors_algorithms);
}

fn demo_divisors<T: Divisors + PrimitiveUnsigned>(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in unsigned_gen::<T>().get(gm, config).take(limit) {
        println!("divisors({n}) = {:?}", n.divisors());
    }
}

fn demo_unordered_divisors<T: PrimitiveUnsigned + UnorderedDivisors>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for n in unsigned_gen::<T>().get(gm, config).take(limit) {
        println!(
            "unordered_divisors({n}) = {:?}",
            n.unordered_divisors().collect::<Vec<T>>()
        );
    }
}

fn benchmark_divisors_algorithms<T: Divisors + PrimitiveUnsigned + UnorderedDivisors>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        &format!("{}.divisors()", T::NAME),
        BenchmarkType::Algorithms,
        unsigned_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_bit_bucketer(),
        &mut [
            ("divisors", &mut |n| no_out!(n.divisors())),
            ("unordered_divisors", &mut |n| {
                no_out!(n.unordered_divisors().count());
            }),
        ],
    );
}
