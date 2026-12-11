// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Square;
use malachite_base::num::factorization::traits::{Factor, IsSquarefree, MoebiusMu};
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::natural_gen;

// The inputs are reduced to at most 100 bits, so that factoring them is quick.
fn reduced(n: Natural) -> Natural {
    n.mod_power_of_2(100)
}

#[test]
fn test_is_squarefree() {
    let test = |n: &str, out: bool| {
        let n = Natural::from_str(n).unwrap();
        assert_eq!(n.is_squarefree(), out);
        if n != 0u32 {
            assert_eq!(n.factor().is_squarefree(), out);
        }
    };
    // - self fits in a u64 in Natural::moebius_mu
    test("0", false);
    test("1", true);
    test("2", true);
    test("3", true);
    test("4", false);
    test("6", true);
    test("8", false);
    test("12", false);
    test("30", true);
    test("36", false);
    test("97", true);
    test("210", true);
    test("243", false);
    test("255", true);
    test("256", false);
    test("1023", true);
    test("1025", false);
    test("50519", false);
    test("65535", true);
    test("65536", false);
    test("65537", true);
    test("1000000007", true);
    test("4294967295", true);
    test("4294967296", false);
    test("9999999967", true);
    test("9223372036854775808", false);
    test("18446744073709551557", true);
    test("18446744073709551615", true);
    test("12157665459056928801", false);
    // - self does not fit in a u64 in Natural::moebius_mu
    test("18446744073709551617", true);
    test("193434157622206251566810029741581937417", true);
    test("170141183460469231731687303715884105728", false);
    test("147808829414345923316083210206383297601", false);
    test("340282366920938463463374607431768211297", true);
    test("340282366920938463463374607431768211455", true);
    test(
        "30414093201713378043612608166064768844377641568960512000000000000",
        false,
    );
    test("340282366920938463463374607431768211457", true);
    test("11761118835872066140072258839150893311127", false);
    test(
        "1606938044258990275541962092341162602522202993782792835301376",
        false,
    );
    test("64422190091501416379557641220702659087763440250125", false);
}

#[test]
fn is_squarefree_properties() {
    natural_gen().test_properties(|n| {
        let n = reduced(n);
        let squarefree = n.is_squarefree();
        assert_eq!(squarefree, n.moebius_mu() != 0);
        if n != 0u32 {
            assert_eq!(n.factor().is_squarefree(), squarefree);
        }
        if n > 1u32 {
            assert!(!(&n).square().is_squarefree());
        }
        if let Ok(m) = u128::try_from(&n) {
            assert_eq!(squarefree, m.is_squarefree());
        }
    });
}
