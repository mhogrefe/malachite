// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::factorization::traits::{Factor, IsSquarefree, Radical, SquarefreePart};
use malachite_base::num::modular::traits::{DivisibleBy, ModPowerOf2};
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::natural_gen;

#[test]
fn test_radical() {
    let test = |n: &str, out: &str| {
        let n = Natural::from_str(n).unwrap();
        assert_eq!(n.radical().to_string(), out);
        if n != 0u32 {
            assert_eq!(n.factor().radical().to_string(), out);
        }
    };
    test("0", "1");
    test("1", "1");
    test("2", "2");
    test("3", "3");
    test("4", "2");
    test("8", "2");
    test("12", "6");
    test("18", "6");
    test("36", "6");
    test("72", "6");
    test("97", "97");
    test("100", "10");
    test("210", "210");
    test("243", "3");
    test("250", "10");
    test("255", "255");
    test("256", "2");
    test("720", "30");
    test("1024", "2");
    test("65535", "65535");
    test("65536", "2");
    test("65537", "65537");
    test("1000000007", "1000000007");
    test("4294967295", "4294967295");
    test("4294967296", "2");
    test("3486784401", "3");
    test("9999999967", "9999999967");
    test("9223372036854775808", "2");
    test("18446744073709551615", "18446744073709551615");
    test("18446744073709551557", "18446744073709551557");
    test("12157665459056928801", "3");
    test("18446744073709551617", "18446744073709551617");
    test("170141183460469231731687303715884105728", "2");
    test(
        "340282366920938463463374607431768211455",
        "340282366920938463463374607431768211455",
    );
    test("147808829414345923316083210206383297601", "3");
    test(
        "340282366920938463463374607431768211457",
        "340282366920938463463374607431768211457",
    );
    test("1000000000000000000000000000000", "10");
    test("2535301200456458802993406410752", "2");
    test(
        "30414093201713378043612608166064768844377641568960512000000000000",
        "614889782588491410",
    );
    test("48873677980689257489322752273774603865660850176", "6");
    test(
        "2730131445000644931998275582602769897478145780976975872",
        "6",
    );
}

#[test]
fn radical_properties() {
    natural_gen().test_properties(|n| {
        // At most 100 bits, so that factoring is quick.
        let n = n.mod_power_of_2(100);
        let x = n.radical();
        assert_ne!(x, 0u32);
        assert!(x.is_squarefree());
        assert_eq!(x.radical(), x);
        if n == 0u32 {
            assert_eq!(x, 1u32);
        } else {
            assert_eq!(n.factor().radical(), x);
            assert!((&n).divisible_by(&x));
            assert!((&x).divisible_by(n.squarefree_part()));
        }
        assert_eq!(x == n, n.is_squarefree());
        if let Ok(m) = u128::try_from(&n) {
            assert_eq!(x, m.radical());
        }
    });
}
