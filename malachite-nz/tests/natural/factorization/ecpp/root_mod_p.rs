// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::Zero;
use malachite_base::num::modular::traits::ModPow;
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::cbrt_mod::cbrt_mod;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::natural::factorization::ecpp::root_mod_p::root_mod_p;
use malachite_nz::test_util::generators::ecpp_root_mod_p_gen;
use std::str::FromStr;

#[test]
fn test_root_mod_p() {
    // values from the demo, checked against FLINT by the oracle
    let test = |z: &str, p: u64, n: &str, seed: u64, out: &str| {
        let z = Natural::from_str(z).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = root_mod_p(&z, p, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_root_mod_p",
            "ecpp_root_mod_p({z}, {p}, {n}, {seed}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - s == 0: n != 1 mod p
    test("1", 11, "13", 0, "None");
    // - y == 1: z^t = 1
    test("1", 11, "23", 0, "Some(1)");
    // - a nonzero digit
    // - k == s and p does not divide m
    test("2", 11, "23", 0, "None");
    // - a digit 0
    // - the root checks
    test("26138", 17, "50287", 14598635344251037907, "Some(29806)");
    test("3274", 13, "42589", 3245842999027381426, "None");
    test(
        "329325",
        17,
        "1129991",
        12108827100462548981,
        "Some(304373)",
    );
    test("3549", 13, "303187", 9161950192794193116, "None");
    // - z == 0
    test("0", 3, "5", 0, "Some(0)");
    // - t == 1: n - 1 a power of p
    test("4", 2, "5", 0, "Some(2)");
    test("2", 2, "17", 0, "Some(6)");
    test("13", 2, "17", 0, "Some(9)");
    test("3", 2, "17", 0, "None");
    test("2", 2, "257", 0, "Some(60)");
    test("3", 2, "65537", 0, "None");
    test("9", 2, "65537", 0, "Some(65534)");
    test("1", 3, "5", 0, "None");
    test("1", 3, "7", 0, "Some(1)");
    test("2", 3, "7", 0, "None");
    test("1", 3, "19", 0, "Some(1)");
    test("2", 3, "19", 0, "None");
    test("617", 3, "13933", 3644932094853480128, "Some(860)");
    test("5", 3, "345547", 14381397642190435534, "None");
    test("1", 5, "7", 0, "None");
    test("1", 5, "11", 0, "Some(1)");
    test("2", 5, "11", 0, "None");
    test(
        "28853212",
        5,
        "89600351",
        15907561692607041621,
        "Some(21330701)",
    );
    // - a candidate G of too small order
    test(
        "1386272541443812276827247694378",
        5,
        "2523661224631377081184463022401",
        8612228764030828561,
        "None",
    );
    test("5945", 5, "27751", 8417406350756637261, "Some(5045)");
    test("14554", 5, "29501", 1348361546485807698, "None");
    test("1", 7, "11", 0, "None");
    test("1", 7, "29", 0, "Some(1)");
    test("2", 7, "29", 0, "None");
    test(
        "42358772596",
        7,
        "78283110991",
        2856515629801615976,
        "Some(17448721881)",
    );
    test("78", 7, "197", 12639806870575943889, "None");
    test(
        "2828",
        7,
        "192709063",
        3228403589691564576,
        "Some(131207072)",
    );
    test(
        "172540587533",
        7,
        "1029343101529",
        1314200829095578295,
        "None",
    );
}

#[test]
fn test_root_mod_p_composite() {
    // composite moduli, for which FLINT's _rootmod_p may abort, so these rows are not checked
    // against it
    let test = |z: &str, p: u64, n: &str, seed: u64, out: &str| {
        let z = Natural::from_str(z).unwrap();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(
            format!("{:?}", root_mod_p(&z, p, &n, &mut EcppRng::new(seed))),
            out
        );
    };
    // - G not invertible (n composite)
    test("2", 3, "91", 0, "None");
    // - no digit found (n composite)
    test("2", 3, "91", 1, "None");
}

#[test]
fn root_mod_p_properties() {
    ecpp_root_mod_p_gen().test_properties(|(z, p, n, seed)| {
        let p_n = Natural::from(p);
        let result = root_mod_p(&z, p, &n, &mut EcppRng::new(seed));
        assert_eq!(root_mod_p(&z, p, &n, &mut EcppRng::new(seed)), result);
        if let Some(w) = &result {
            assert!(*w < n);
            assert_eq!(w.mod_pow(&p_n, &n), z);
        }
        if p == 3 {
            assert_eq!(cbrt_mod(&z, &n, &mut EcppRng::new(seed)), result);
        }
        if &n % &p_n == 1u32 {
            // every p-th power has a p-th root
            let c = (&z).mod_pow(&p_n, &n);
            let w = root_mod_p(&c, p, &n, &mut EcppRng::new(seed)).unwrap();
            assert_eq!(w.mod_pow(&p_n, &n), c);
        } else {
            // no p-Sylow subgroup: only 0 is handled
            assert_eq!(result.is_some(), z == 0u32);
        }
        assert_eq!(
            root_mod_p(&Natural::ZERO, p, &n, &mut EcppRng::new(seed)),
            Some(Natural::ZERO)
        );
    });
}
