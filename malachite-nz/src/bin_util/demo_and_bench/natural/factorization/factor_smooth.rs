// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bin_util::demo_and_bench::natural::factorization::factor::factor_inputs;
use crate::bin_util::demo_and_bench::natural::factorization::factor_trial::factors_string;
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::factor::{
    CofactorPrimality, FactorList, natural_factor_smooth, natural_factor_smooth_adaptive,
};
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_factor_smooth);
    register_demo!(runner, demo_natural_factor_smooth_adaptive);
    register_bench!(runner, benchmark_natural_factor_smooth);
}

const BITS_AND_PRIMALITY: [(u64, CofactorPrimality); 6] = [
    (1, CofactorPrimality::Proven),
    (10, CofactorPrimality::Probable),
    (15, CofactorPrimality::ProvenAfterEcm),
    (16, CofactorPrimality::Proven),
    (24, CofactorPrimality::Probable),
    (40, CofactorPrimality::ProvenAfterEcm),
];

// FLINT's `proved` argument for `primality`, as the oracle reads it.
const fn flint_proved(primality: CofactorPrimality) -> i8 {
    match primality {
        CofactorPrimality::Proven => 1,
        CofactorPrimality::Probable => 0,
        CofactorPrimality::ProvenAfterEcm => -1,
    }
}

// The factor list sorted, except that the cofactor of an incomplete factorization stays last, as
// the oracle prints FLINT's.
fn normalized_string(mut factors: FactorList, complete: bool) -> String {
    let len = factors.factors.len();
    let sorted_len = if complete { len } else { len - 1 };
    factors.factors[..sorted_len].sort_unstable_by(|x, y| x.0.cmp(&y.0));
    factors_string(&factors)
}

fn demo_natural_factor_smooth(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        for (bits, primality) in BITS_AND_PRIMALITY {
            let (factors, complete) = natural_factor_smooth(&n, bits, primality);
            let proved = flint_proved(primality);
            println!(
                "natural_factor_smooth({n}, {bits}, {proved}) = ({}, {complete})",
                normalized_string(factors, complete)
            );
        }
    }
}

fn demo_natural_factor_smooth_adaptive(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in factor_inputs(gm, config).take(limit) {
        for (bits, primality) in BITS_AND_PRIMALITY {
            let (factors, complete) = natural_factor_smooth_adaptive(&n, bits, primality);
            let proved = flint_proved(primality);
            println!(
                "natural_factor_smooth_adaptive({n}, {bits}, {proved}) = ({}, {complete})",
                normalized_string(factors, complete)
            );
        }
    }
}

fn benchmark_natural_factor_smooth(gm: GenMode, config: &GenConfig, limit: usize, file_name: &str) {
    run_benchmark(
        "natural_factor_smooth(&Natural, 32, CofactorPrimality::Proven)",
        BenchmarkType::Single,
        factor_inputs(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| {
            no_out!(natural_factor_smooth(&n, 32, CofactorPrimality::Proven));
        })],
    );
}
