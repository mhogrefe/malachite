// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::{CheckedDivisorSigma, DivisorSigma};
use malachite_base::test_util::bench::bucketers::unsigned_bit_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_divisor_sigma);
    register_unsigned_demos!(runner, demo_checked_divisor_sigma);
    register_unsigned_benches!(runner, benchmark_checked_divisor_sigma);
}

// The exponents k tried for each n.
const KS: [u64; 4] = [0, 1, 2, 3];

fn demo_divisor_sigma<
    T: CheckedDivisorSigma<Output = T> + DivisorSigma<Output = T> + PrimitiveUnsigned,
>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for n in unsigned_gen::<T>().get(gm, config).take(limit) {
        for k in KS {
            // divisor_sigma panics on overflow
            if n.checked_divisor_sigma(k).is_some() {
                println!("divisor_sigma({n}, {k}) = {}", n.divisor_sigma(k));
            }
        }
    }
}

fn demo_checked_divisor_sigma<T: CheckedDivisorSigma<Output = T> + PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for n in unsigned_gen::<T>().get(gm, config).take(limit) {
        for k in KS {
            println!(
                "checked_divisor_sigma::<{}>({n}, {k}) = {:?}",
                T::NAME,
                n.checked_divisor_sigma(k)
            );
        }
    }
}

fn benchmark_checked_divisor_sigma<T: CheckedDivisorSigma<Output = T> + PrimitiveUnsigned>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        &format!("{}.checked_divisor_sigma(1)", T::NAME),
        BenchmarkType::Single,
        unsigned_gen::<T>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_bit_bucketer(),
        &mut [("Malachite", &mut |n| no_out!(n.checked_divisor_sigma(1)))],
    );
}
