// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::strings::ToDebugString;
use malachite_base::test_util::bench::bucketers::Bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::ecpp::form_compose::form_compose;
use malachite_nz::test_util::generators::ecpp_form_compose_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_form_compose);
    register_bench!(runner, benchmark_ecpp_form_compose);
}

// The output names FLINT's function, as the FLINT oracle's ecpp_form_compose mode expects.
fn demo_ecpp_form_compose(gm: GenMode, config: &GenConfig, limit: usize) {
    for (d, f1, f2) in ecpp_form_compose_gen().get(gm, config).take(limit) {
        let out = form_compose(f1, f2, d).to_debug_string();
        println!("ecpp_form_compose({d}, {f1:?}, {f2:?}) = {out}");
    }
}

fn benchmark_ecpp_form_compose(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "form_compose((i64, i64, i64), (i64, i64, i64), i64)",
        BenchmarkType::Single,
        ecpp_form_compose_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|x| usize::exact_from(x.0.unsigned_abs()),
            bucketing_label: "|d|".to_string(),
        },
        &mut [("Malachite", &mut |(d, f1, f2)| {
            std::hint::black_box(form_compose(f1, f2, d));
        })],
    );
}
