// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::modular::traits::{ModDiscreteLog, ModDiscreteLogPrecomputed};
use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::bench::bucketers::triple_3_natural_bit_bucketer;
use malachite_nz::test_util::generators::natural_triple_gen_var_12;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_mod_discrete_log);
    register_demo!(runner, demo_natural_mod_discrete_log_ref_ref_ref);
    register_demo!(runner, demo_natural_mod_discrete_log_precomputed);
    register_bench!(runner, benchmark_natural_mod_discrete_log_algorithms);
}

fn demo_natural_mod_discrete_log(gm: GenMode, config: &GenConfig, limit: usize) {
    for (b, a, m) in natural_triple_gen_var_12().get(gm, config).take(limit) {
        let b_old = b.clone();
        let a_old = a.clone();
        let m_old = m.clone();
        println!(
            "{b_old}.mod_discrete_log({a_old}, {m_old}) = {:?}",
            b.mod_discrete_log(a, m)
        );
    }
}

fn demo_natural_mod_discrete_log_ref_ref_ref(gm: GenMode, config: &GenConfig, limit: usize) {
    for (b, a, m) in natural_triple_gen_var_12().get(gm, config).take(limit) {
        println!(
            "(&{b}).mod_discrete_log(&{a}, &{m}) = {:?}",
            (&b).mod_discrete_log(&a, &m)
        );
    }
}

fn demo_natural_mod_discrete_log_precomputed(gm: GenMode, config: &GenConfig, limit: usize) {
    for (b, a, m) in natural_triple_gen_var_12().get(gm, config).take(limit) {
        let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
        println!(
            "{b}.mod_discrete_log({a}, {m}) = {:?}",
            (&b).mod_discrete_log_precomputed(&a, &m, &data)
        );
    }
}

fn benchmark_natural_mod_discrete_log_algorithms(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "Natural.mod_discrete_log(Natural, Natural)",
        BenchmarkType::Algorithms,
        natural_triple_gen_var_12().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &triple_3_natural_bit_bucketer("m"),
        &mut [
            ("default", &mut |(b, a, m)| {
                no_out!(b.mod_discrete_log(a, m));
            }),
            ("precomputed", &mut |(b, a, m)| {
                let data =
                    ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
                no_out!(b.mod_discrete_log_precomputed(a, m, &data));
            }),
        ],
    );
}
