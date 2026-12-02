// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::weber_to_j::weber_to_j;
use malachite_nz::test_util::generators::ecpp_weber_to_j_gen;
use std::str::FromStr;

#[test]
fn test_weber_to_j() {
    // values from a Python implementation of FLINT's formula
    let test = |g: &str, d: i64, n: &str, out: &str| {
        let g = Natural::from_str(g).unwrap();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(format!("{:?}", weber_to_j(&g, d, &n)), out);
    };
    // - m = 5 mod 8
    // - m odd
    // - F == 0
    // - 3 does not divide |d|
    test("0", -20, "23", "None");
    // - m = 0, 1, 2, 4, 6 mod 8
    test("1", -4, "7", "Some(6)");
    // - m even
    test("2", -8, "11", "Some(2)");
    // - m = 3 mod 8
    // - 3 divides |d|
    test("3", -12, "13", "Some(11)");
    test("5", -20, "1048583", "Some(195423)");
    test("7", -24, "1048583", "Some(518790)");
    // - m = 7 mod 8
    test(
        "9",
        -28,
        "18446744073709551629",
        "Some(16493588780809065823)",
    );
    test(
        "11",
        -36,
        "18446744073709551629",
        "Some(6438281201488965278)",
    );
    test(
        "123456789",
        -40,
        "18446744073709551629",
        "Some(17881725789405525812)",
    );
    test(
        "987654321",
        -56,
        "340282366920938463463374607431768211507",
        "Some(175698246570743614329165811963134321330)",
    );
    test(
        "2",
        -60,
        "340282366920938463463374607431768211507",
        "Some(333636226942013884098855573229827785522)",
    );
    test(
        "3",
        -84,
        "340282366920938463463374607431768211507",
        "Some(37809151880104273718152734159085661723)",
    );
    test(
        "4",
        -4328,
        "340282366920938463463374607431768211507",
        "Some(86738617096038929242661995359850464013)",
    );
}

#[test]
fn weber_to_j_properties() {
    ecpp_weber_to_j_gen().test_properties(|(g, d, n)| {
        let j = weber_to_j(&g, d, &n);
        // F = 0 exactly when g = 0, for prime n
        assert_eq!(j.is_some(), g != 0u32);
        if let Some(j) = j {
            assert!(j < n);
        }
    });
}
