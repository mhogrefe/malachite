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
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::genus_poly::class_poly_genus;
use malachite_nz::test_util::generators::ecpp_class_poly_genus_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_class_poly_genus);
    register_bench!(runner, benchmark_ecpp_class_poly_genus);
}

// The output names FLINT's function, as the FLINT oracle's ecpp_class_poly_genus mode expects:
// None, or the coefficients of F_0 modulo n in ascending order.
fn demo_ecpp_class_poly_genus(gm: GenMode, config: &GenConfig, limit: usize) {
    for (d, pstar, sqrts, n) in ecpp_class_poly_genus_gen().get(gm, config).take(limit) {
        let f = class_poly_genus(d, &pstar, &sqrts, &n);
        let out = f.map_or_else(
            || "None".to_string(),
            |f| f.coefficients_asc().to_debug_string(),
        );
        println!("ecpp_class_poly_genus({d}, {pstar:?}, {sqrts:?}, {n}) = {out}");
    }
}

fn benchmark_ecpp_class_poly_genus(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "class_poly_genus(i64, &[i64], &[Natural], &Natural)",
        BenchmarkType::Single,
        ecpp_class_poly_genus_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &Bucketer {
            bucketing_function: &|x: &(i64, Vec<i64>, Vec<Natural>, Natural)| {
                usize::exact_from(x.0.unsigned_abs())
            },
            bucketing_label: "|d|".to_string(),
        },
        &mut [("Malachite", &mut |(d, pstar, sqrts, n)| {
            std::hint::black_box(class_poly_genus(d, &pstar, &sqrts, &n));
        })],
    );
}
