// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::bench::{BenchmarkType, run_benchmark};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::factorization::ecpp::{EcppCertificate, EcppProof};
use malachite_nz::test_util::bench::bucketers::natural_bit_bucketer;
use malachite_nz::test_util::generators::ecpp_prove_gen;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_ecpp_certificate_prove);
    register_bench!(runner, benchmark_ecpp_certificate_prove);
}

// The output names FLINT's function, as the FLINT oracle's ecpp_prove mode expects; a certificate
// is written in the Pari format.
fn demo_ecpp_certificate_prove(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in ecpp_prove_gen().get(gm, config).take(limit) {
        match EcppCertificate::prove(&n) {
            EcppProof::Prime(cert) => {
                println!("ecpp_prove({n}) = Prime({})", cert.to_pari_string());
            }
            EcppProof::Composite => println!("ecpp_prove({n}) = Composite"),
            EcppProof::GaveUp => println!("ecpp_prove({n}) = GaveUp"),
        }
    }
}

fn benchmark_ecpp_certificate_prove(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
    file_name: &str,
) {
    run_benchmark(
        "EcppCertificate::prove(&Natural)",
        BenchmarkType::Single,
        ecpp_prove_gen().get(gm, config),
        gm.name(),
        limit,
        file_name,
        &natural_bit_bucketer("n"),
        &mut [("Malachite", &mut |n| {
            std::hint::black_box(EcppCertificate::prove(&n));
        })],
    );
}
