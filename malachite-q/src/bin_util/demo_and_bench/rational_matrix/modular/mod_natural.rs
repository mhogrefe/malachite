// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_q::test_util::bench::bucketers::rational_matrix_bit_bucketer;
use malachite_q::test_util::generators::rational_matrix_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_rational_matrix_mod_natural);
    register_bench!(runner, benchmark_rational_matrix_mod_natural);
}

// Moduli chosen by index: 1, a small composite, a small prime, a word-sized prime, and 2^64.
fn modulus_for_index(i: usize) -> Natural {
    Natural::from_str(["1", "6", "7", "1000000007", "18446744073709551616"][i % 5]).unwrap()
}

fn demo_rational_matrix_mod_natural(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, a) in rational_matrix_gen()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        let m = modulus_for_index(i);
        println!("{a}.mod_natural(&{m}) = {:?}", a.mod_natural(&m));
    }
}

fn benchmark_rational_matrix_mod_natural(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    let m = modulus_for_index(3);
    run_benchmark(
        "RationalMatrix.mod_natural(&Natural)",
        BenchmarkType::Single,
        rational_matrix_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &rational_matrix_bit_bucketer("a"),
        &mut [("Malachite", &mut |a| {
            no_out!(a.mod_natural(&m));
        })],
    );
}
