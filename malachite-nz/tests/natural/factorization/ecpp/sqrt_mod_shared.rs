// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::One;
use malachite_base::num::modular::traits::{ModPow, ModSqrt, ModSquare};
use malachite_base::num::number_theory::traits::JacobiSymbol;
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::sqrt_mod_shared::{TonelliShanks, sqrt_mod_shared};
use malachite_nz::test_util::generators::ecpp_sqrt_mod_shared_gen;
use std::str::FromStr;

#[test]
fn test_sqrt_mod_shared() {
    // values from the demo, checked against FLINT by the oracle
    let test = |a: &str, n: &str, out: &str| {
        let a = Natural::from_str(a).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = sqrt_mod_shared(&a, &TonelliShanks::new(&n), &n);
        oracle_row!(
            "flint",
            "ecpp_sqrt_mod_shared",
            "ecpp_sqrt_mod_shared({a}, {n}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - n - 1 = 2^1 r
    test("2", "7", "Some(4)");
    test("3", "7", "None");
    // - n - 1 = 2^4 r
    test("4", "17", "Some(2)");
    test("3", "17", "None");
    test("2", "17", "Some(6)");
    // - n - 1 = 2^16 r
    test("9", "65537", "Some(65534)");
    test("3", "65537", "None");
    test("2", "65537", "Some(4080)");
    test("65536", "65537", "Some(256)");
    test("4", "65537", "Some(2)");
    // - n - 1 = 2^32 r, n composite
    test("2", "4294967297", "None");
    // - n composite
    test("1", "15", "Some(1)");
    test("4", "15", "None");
    test("2", "15", "None");
    // - n - 1 = 2^2 r, n composite
    test("4", "21", "None");
    // - n - 1 = 2^6 r, n composite
    test("16", "65", "None");
    // - n composite
    test("4", "65", "None");
    test("1", "21", "Some(1)");
    test("16", "21", "None");
    test("2", "21", "None");
    // - n - 1 = 2^33 r
    test("2", "77309411329", "Some(17207801277)");
    test("3", "77309411329", "Some(36761197600)");
    test("5", "77309411329", "Some(6970739543)");
    test("6", "77309411329", "Some(62734758060)");
    test("7", "77309411329", "None");
    test("10", "77309411329", "Some(17799923449)");
    // - n - 1 = 2^66 r
    test("2", "221360928884514619393", "Some(152491107813268071495)");
    test("3", "221360928884514619393", "Some(9591344035248551309)");
    test("5", "221360928884514619393", "None");
    test("6", "221360928884514619393", "Some(167693536800037822749)");
    test("7", "221360928884514619393", "Some(103904078758246419796)");
    test("10", "221360928884514619393", "None");
    // - n - 1 = 2^100 r
    test(
        "2",
        "209162349037657851246956028887041",
        "Some(2708877323875654048997667164873)",
    );
    test(
        "3",
        "209162349037657851246956028887041",
        "Some(169857832006085367204299339296446)",
    );
    test(
        "5",
        "209162349037657851246956028887041",
        "Some(56555591427546998057219144724620)",
    );
    test(
        "6",
        "209162349037657851246956028887041",
        "Some(78555358849902667495820612672636)",
    );
    test(
        "7",
        "209162349037657851246956028887041",
        "Some(149223616333493516175139065001594)",
    );
    test(
        "10",
        "209162349037657851246956028887041",
        "Some(29104090626815607440187261735802)",
    );
}

#[test]
fn test_sqrt_mod_shared_not_checked() {
    // a not invertible modulo the composite n, for which FLINT aborts; not checked against it
    let test = |a: &str, n: &str, out: &str| {
        let a = Natural::from_str(a).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = sqrt_mod_shared(&a, &TonelliShanks::new(&n), &n);
        assert_eq!(format!("{result:?}"), out);
    };
    test("3", "15", "None");
    test("5", "15", "None");
}

#[test]
fn sqrt_mod_shared_properties() {
    ecpp_sqrt_mod_shared_gen().test_properties(|(a, n)| {
        let ts = TonelliShanks::new(&n);
        // n - 1 = 2^e r with r odd, and g has order 2^e
        assert!(ts.r.odd());
        assert_eq!((&ts.r << ts.e) + Natural::ONE, n);
        assert_eq!(
            (&ts.g).mod_pow(&(Natural::ONE << (ts.e - 1)), &n),
            &n - Natural::ONE
        );
        let result = sqrt_mod_shared(&a, &ts, &n);
        // n is prime: a root exactly when a is a square
        assert_eq!(result.is_some(), (&a).jacobi_symbol(&n) == 1);
        assert_eq!(result.is_some(), (&a).mod_sqrt(&n).is_some());
        if let Some(x) = result {
            assert!(x < n);
            assert_eq!(x.mod_square(&n), a);
        }
    });
}
