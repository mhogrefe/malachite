// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::bucketers::pair_1_vec_len_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::modular::mod_power_of_2_root_inverse::limbs_root_inverse_mod_power_of_2;
use malachite_nz::test_util::generators::unsigned_vec_unsigned_pair_gen_var_35;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_limbs_root_inverse_mod_power_of_2);
    register_bench!(runner, benchmark_limbs_root_inverse_mod_power_of_2);
}

fn demo_limbs_root_inverse_mod_power_of_2(gm: GenMode, config: &GenConfig, limit: usize) {
    for (ys, k) in unsigned_vec_unsigned_pair_gen_var_35()
        .get(gm, config)
        .take(limit)
    {
        let bn = ys.len();
        let mut rs = vec![0; bn];
        let mut scratch = vec![0; 5 * bn];
        limbs_root_inverse_mod_power_of_2(&mut rs, &ys, bn, k, &mut scratch);
        println!(
            "limbs_root_inverse_mod_power_of_2(&mut rs, {ys:?}, {bn}, {k}, &mut scratch); \
            rs = {rs:?}"
        );
    }
}

fn benchmark_limbs_root_inverse_mod_power_of_2(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "limbs_root_inverse_mod_power_of_2(&mut [Limb], &[Limb], usize, Limb, &mut [Limb])",
        BenchmarkType::Single,
        unsigned_vec_unsigned_pair_gen_var_35().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &pair_1_vec_len_bucketer("ys"),
        &mut [("Malachite", &mut |(ys, k)| {
            let bn = ys.len();
            let mut rs = vec![0; bn];
            let mut scratch = vec![0; 5 * bn];
            limbs_root_inverse_mod_power_of_2(&mut rs, &ys, bn, k, &mut scratch);
        })],
    );
}
