// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::mod_n::{
    mod_cube, mod_inverse_small, mod_mul_small,
};
use std::str::FromStr;

#[test]
fn test_mod_mul_small() {
    let test = |x: &str, k: u64, n: &str, out: &str| {
        let x = Natural::from_str(x).unwrap();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(mod_mul_small(&x, k, &n).to_string(), out);
    };
    test("0", 4, "7", "0");
    test("5", 4, "7", "6");
    test("6", 27, "7", "1");
    test(
        "18446744073709551628",
        6,
        "18446744073709551629",
        "18446744073709551623",
    );
    test(
        "123456789123456789",
        18,
        "18446744073709551629",
        "2222222204222222202",
    );
}

#[test]
fn test_mod_inverse_small() {
    let test = |k: u64, n: &str, out: &str| {
        let n = Natural::from_str(n).unwrap();
        assert_eq!(format!("{:?}", mod_inverse_small(k, &n)), out);
    };
    test(2, "5", "Some(3)");
    test(3, "7", "Some(5)");
    test(18, "11", "Some(8)");
    test(18, "19", "Some(18)");
    test(3, "9", "None");
    test(6, "18446744073709551629", "Some(3074457345618258605)");
    test(
        2,
        "340282366920938463463374607431768211507",
        "Some(170141183460469231731687303715884105754)",
    );
}

#[test]
fn test_mod_cube() {
    let test = |x: &str, n: &str, out: &str| {
        let x = Natural::from_str(x).unwrap();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(mod_cube(&x, &n).to_string(), out);
    };
    test("0", "5", "0");
    test("2", "5", "3");
    test("3", "7", "6");
    test(
        "18446744073709551628",
        "18446744073709551629",
        "18446744073709551628",
    );
    test(
        "1000000000000000000",
        "18446744073709551629",
        "10869345096175654911",
    );
}
