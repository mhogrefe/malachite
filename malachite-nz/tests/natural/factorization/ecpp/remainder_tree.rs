// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::modular::traits::Mod;
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::remainder_tree::remainder_tree;
use malachite_nz::test_util::generators::ecpp_remainder_tree_gen;
use std::str::FromStr;

#[test]
fn test_remainder_tree() {
    // values from the demo, checked against FLINT by the oracle
    let test = |x: &str, ms: &[&str], out: &str| {
        let x = Natural::from_str(x).unwrap();
        let ms: Vec<Natural> = ms.iter().map(|m| Natural::from_str(m).unwrap()).collect();
        let result = remainder_tree(&x, &ms);
        oracle_row!(
            "flint",
            "ecpp_remainder_tree",
            "ecpp_remainder_tree({x}, {ms:?}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - one modulus
    test("0", &["1"], "[0]");
    test("5", &["7"], "[5]");
    // - moduli 1
    test("100", &["1", "1", "1"], "[0, 0, 0]");
    // - an odd number of moduli
    test("1000", &["3", "5", "7"], "[1, 0, 6]");
    // - a lone modulus at two levels
    test("1000", &["3", "5", "7", "11", "13"], "[1, 0, 6, 10, 12]");
    test(
        "123456789012345678901234567890",
        &["1000", "1001", "1002", "1003", "1004", "1005", "1006"],
        "[890, 546, 936, 648, 514, 945, 744]",
    );
    // - x below every modulus
    test("6", &["7", "8", "9"], "[6, 6, 6]");
    // - multi-limb moduli
    test(
        "340282366920938463463374607431768211457",
        &["18446744073709551616", "18446744073709551617", "4294967296"],
        "[1, 2, 1]",
    );
    // - equal moduli dividing x
    test("17", &["17", "17"], "[0, 0]");
}

#[test]
fn remainder_tree_properties() {
    ecpp_remainder_tree_gen().test_properties(|(x, ms)| {
        let rs = remainder_tree(&x, &ms);
        assert_eq!(rs.len(), ms.len());
        for (r, m) in rs.iter().zip(ms.iter()) {
            assert_eq!(*r, (&x).mod_op(m));
        }
        // the remainders depend only on x modulo the product of the moduli
        let p: Natural = ms.iter().product();
        assert_eq!(remainder_tree(&(&x + &p), &ms), rs);
    });
}
