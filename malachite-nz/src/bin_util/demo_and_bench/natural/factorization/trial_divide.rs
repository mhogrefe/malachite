// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::bucketers::vec_len_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_vec_gen_var_1;
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::trial_divide::limbs_trial_divide;
use malachite_nz::platform::Limb;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_limbs_trial_divide);
    register_bench!(runner, benchmark_limbs_trial_divide);
}

fn demo_limbs_trial_divide(gm: GenMode, config: &GenConfig, limit: usize) {
    for xs in unsigned_vec_gen_var_1::<Limb>().get(gm, config).take(limit) {
        for nprimes in [100, 500, 1000] {
            let mut where_ = 0;
            let factor = limbs_trial_divide(&xs, nprimes, &mut where_);
            println!(
                "limbs_trial_divide({xs:?}, {nprimes}, &mut where_) = {factor}; where_ = {where_}"
            );
        }
    }
}

fn benchmark_limbs_trial_divide(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "limbs_trial_divide(&[Limb], usize, &mut usize)",
        BenchmarkType::Single,
        unsigned_vec_gen_var_1::<Limb>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &vec_len_bucketer(),
        &mut [("Malachite", &mut |xs| {
            let mut where_ = 0;
            no_out!(limbs_trial_divide(&xs, 1000, &mut where_));
        })],
    );
}
