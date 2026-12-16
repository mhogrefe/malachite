// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::test_util::bench::bucketers::unsigned_direct_bucketer;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_base::test_util::runner::Runner;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::bench::bucketers::integer_matrix_bit_bucketer;
use malachite_nz::test_util::generators::integer_matrix_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_integer_matrix_hadamard);
    register_demo!(runner, demo_integer_matrix_is_hadamard);
    register_demo!(runner, demo_integer_matrix_is_hadamard_of_hadamard);
    register_bench!(runner, benchmark_integer_matrix_hadamard);
    register_bench!(runner, benchmark_integer_matrix_is_hadamard);
}

fn demo_integer_matrix_hadamard(gm: GenMode, config: &GenConfig, limit: usize) {
    // Orders stay at u8 scale: a matrix of order 255 already has 65025 elements.
    for n in unsigned_gen_var_5::<u8>().get(gm, config).take(limit) {
        println!(
            "IntegerMatrix::hadamard({n}) = {}",
            IntegerMatrix::hadamard(u64::from(n))
                .map_or_else(|| "None".to_string(), |h| format!("Some({h})"))
        );
    }
}

fn demo_integer_matrix_is_hadamard(gm: GenMode, config: &GenConfig, limit: usize) {
    for a in integer_matrix_gen().get(gm, config).take(limit) {
        println!("{a}.is_hadamard() = {}", a.is_hadamard());
    }
}

// Hadamard matrices, with one element negated in about half of them, so that the answers are not
// all false.
fn demo_integer_matrix_is_hadamard_of_hadamard(gm: GenMode, config: &GenConfig, limit: usize) {
    for (i, n) in unsigned_gen_var_5::<u8>()
        .get(gm, config)
        .take(limit)
        .enumerate()
    {
        if let Some(h) = IntegerMatrix::hadamard(u64::from(n)) {
            let h = if i % 2 == 1 && n > 1 {
                let mut elements = h.elements_ref().to_vec();
                elements[0] = -elements[0].clone();
                IntegerMatrix::from_owned_elements(h.height(), h.width(), elements)
            } else {
                h
            };
            println!("{h}.is_hadamard() = {}", h.is_hadamard());
        }
    }
}

fn benchmark_integer_matrix_hadamard(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix::hadamard(u64)",
        BenchmarkType::Single,
        unsigned_gen_var_5::<u8>().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &unsigned_direct_bucketer(),
        &mut [("Malachite", &mut |n| {
            no_out!(IntegerMatrix::hadamard(u64::from(n)));
        })],
    );
}

fn benchmark_integer_matrix_is_hadamard(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "IntegerMatrix.is_hadamard()",
        BenchmarkType::Single,
        integer_matrix_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &integer_matrix_bit_bucketer("a"),
        &mut [("Malachite", &mut |a| no_out!(a.is_hadamard()))],
    );
}
