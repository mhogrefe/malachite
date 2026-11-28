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
use malachite_nz::natural::factorization::ecpp::disc_table::disc_table;
use malachite_nz::test_util::generators::ecpp_disc_table_gen;
use malachite_nz::test_util::natural::factorization::ecpp::{disc_table_summary, first_odd_primes};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_disc_table);
    register_bench!(runner, benchmark_ecpp_disc_table);
}

// The output names FLINT's function, as the FLINT oracle's ecpp_disc_table mode expects. The first
// argument is the number of odd primes, starting from 3, that the discriminants may be divisible
// by.
fn demo_ecpp_disc_table(gm: GenMode, config: &GenConfig, limit: usize) {
    for (k, dmax, hmax, omax, costmax) in ecpp_disc_table_gen().get(gm, config).take(limit) {
        println!(
            "ecpp_disc_table({k}, {dmax}, {hmax}, {omax}, {costmax}) = {}",
            disc_table_summary(&disc_table(&first_odd_primes(k), dmax, hmax, omax, costmax))
        );
    }
}

fn benchmark_ecpp_disc_table(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "disc_table(&[u64], i64, i64, i64, f64)",
        BenchmarkType::Single,
        ecpp_disc_table_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|x: &(usize, i64, i64, i64, f64)| usize::exact_from(x.1),
            bucketing_label: "dmax".to_string(),
        },
        &mut [("Malachite", &mut |(k, dmax, hmax, omax, costmax)| {
            std::hint::black_box(disc_table(&first_odd_primes(k), dmax, hmax, omax, costmax));
        })],
    );
}
