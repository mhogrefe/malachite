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
use malachite_nz::natural::factorization::ecpp::class_group_series::class_group_series;
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::test_util::generators::ecpp_form_discriminant_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_class_group_series);
    register_bench!(runner, benchmark_ecpp_class_group_series);
}

// The output names FLINT's function, as the FLINT oracle's ecpp_class_group_series mode expects.
fn demo_ecpp_class_group_series(gm: GenMode, config: &GenConfig, limit: usize) {
    for d in ecpp_form_discriminant_gen().get(gm, config).take(limit) {
        let out = class_group_series(&reduced_forms(d), d).map_or_else(
            || "None".to_string(),
            |(perm, degs)| format!("({}, {})", perm.to_debug_string(), degs.to_debug_string()),
        );
        println!("ecpp_class_group_series({d}) = {out}");
    }
}

fn benchmark_ecpp_class_group_series(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "class_group_series(&[(i64, i64, i64)], i64)",
        BenchmarkType::Single,
        ecpp_form_discriminant_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|x| usize::exact_from(x.unsigned_abs()),
            bucketing_label: "|d|".to_string(),
        },
        &mut [("Malachite", &mut |d| {
            std::hint::black_box(class_group_series(&reduced_forms(d), d));
        })],
    );
}
