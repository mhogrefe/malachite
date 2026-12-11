// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::factorization::traits::{Factor, MoebiusMu};
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{natural_gen, natural_pair_gen};

// The inputs are reduced to at most 100 bits, so that factoring them is quick.
fn reduced(n: Natural) -> Natural {
    n.mod_power_of_2(100)
}

#[test]
fn test_moebius_mu() {
    let test = |n: &str, out: i8| {
        let n = Natural::from_str(n).unwrap();
        assert_eq!(n.moebius_mu(), out);
        if n != 0u32 {
            assert_eq!(n.factor().moebius_mu(), out);
        }
    };
    // - self fits in a u64 in Natural::moebius_mu
    test("0", 0);
    // - in NaturalFactors::moebius_mu
    // - in NaturalFactors::is_squarefree
    test("1", 1);
    test("2", -1);
    test("3", -1);
    // - !self.is_squarefree() in NaturalFactors::moebius_mu
    test("4", 0);
    test("6", 1);
    test("8", 0);
    test("12", 0);
    test("30", -1);
    test("36", 0);
    test("97", -1);
    test("210", 1);
    test("243", 0);
    test("255", -1);
    test("256", 0);
    test("1023", -1);
    test("1025", 0);
    test("50519", 0);
    test("65535", 1);
    test("65536", 0);
    test("65537", -1);
    test("1000000007", -1);
    test("4294967295", -1);
    test("4294967296", 0);
    test("9999999967", -1);
    test("9223372036854775808", 0);
    test("18446744073709551557", -1);
    test("18446744073709551615", -1);
    test("12157665459056928801", 0);
    // - self does not fit in a u64 in Natural::moebius_mu
    test("18446744073709551617", 1);
    test("193434157622206251566810029741581937417", 1);
    test("170141183460469231731687303715884105728", 0);
    test("147808829414345923316083210206383297601", 0);
    test("340282366920938463463374607431768211297", -1);
    test("340282366920938463463374607431768211455", -1);
    test(
        "30414093201713378043612608166064768844377641568960512000000000000",
        0,
    );
    test("340282366920938463463374607431768211457", 1);
    test("11761118835872066140072258839150893311127", 0);
    test(
        "1606938044258990275541962092341162602522202993782792835301376",
        0,
    );
    test("64422190091501416379557641220702659087763440250125", 0);
}

#[test]
fn moebius_mu_properties() {
    natural_gen().test_properties(|n| {
        let n = reduced(n);
        let mu = n.moebius_mu();
        assert!((-1..=1).contains(&mu));
        if n != 0u32 {
            let factors = n.factor();
            assert_eq!(factors.moebius_mu(), mu);
            let expected = if factors.iter().any(|(_, e)| *e > 1) {
                0
            } else if factors.len().is_multiple_of(2) {
                1
            } else {
                -1
            };
            assert_eq!(mu, expected);
        }
        if let Ok(m) = u128::try_from(&n) {
            assert_eq!(mu, m.moebius_mu());
        }
    });

    natural_pair_gen().test_properties(|(m, n)| {
        let m = m.mod_power_of_2(50);
        let n = n.mod_power_of_2(50);
        if (&m).coprime_with(&n) {
            assert_eq!((&m * &n).moebius_mu(), m.moebius_mu() * n.moebius_mu());
        }
    });
}
