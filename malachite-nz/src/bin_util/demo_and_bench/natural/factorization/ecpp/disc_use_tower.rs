// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::test_util::bench::bucketers::Bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::ecpp::disc::EcppDisc;
use malachite_nz::natural::factorization::ecpp::disc_use_tower::disc_use_tower;
use malachite_nz::test_util::generators::ecpp_disc_cost_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_disc_use_tower);
    register_bench!(runner, benchmark_ecpp_disc_use_tower);
}

// The output names FLINT's function, as the FLINT oracle's ecpp_disc_use_tower mode expects. Only D
// and h of the discriminant matter.
fn demo_ecpp_disc_use_tower(gm: GenMode, config: &GenConfig, limit: usize) {
    for (d, veven, _, _) in ecpp_disc_cost_gen().get(gm, config).take(limit) {
        println!(
            "ecpp_disc_use_tower({}, {}, {}) = {:?}",
            d.d,
            d.h,
            u8::from(veven),
            disc_use_tower(&d, veven)
        );
    }
}

fn benchmark_ecpp_disc_use_tower(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "disc_use_tower(&EcppDisc, bool)",
        BenchmarkType::Single,
        ecpp_disc_cost_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|x: &(EcppDisc, bool, Option<[u64; 4]>, i64)| {
                usize::exact_from(x.0.h)
            },
            bucketing_label: "d.h".to_string(),
        },
        &mut [("Malachite", &mut |(d, veven, _, _)| {
            std::hint::black_box(disc_use_tower(&d, veven));
        })],
    );
}
