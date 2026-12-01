// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::modular::traits::{ModMul, ModSquare};
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::cbrt_mod::cbrt_mod;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_cbrt_mod_gen;
use std::str::FromStr;

fn cube(x: &Natural, n: &Natural) -> Natural {
    x.mod_square(n).mod_mul(x, n)
}

#[test]
fn test_cbrt_mod() {
    // values from the demo, checked against FLINT by the oracle
    let test = |z: &str, n: &str, seed: u64, out: &str| {
        let z = Natural::from_str(z).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = cbrt_mod(&z, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_cbrt_mod",
            "ecpp_cbrt_mod({z}, {n}, {seed}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - z == 0
    test("0", "5", 0, "Some(0)");
    // - s == 0: n != 1 mod 3
    test("1", "5", 0, "None");
    test(
        "8007110103792226871",
        "22716206961987724937",
        1079813978994154162,
        "None",
    );
    // - y == 1: z^t = 1
    test("1", "7", 0, "Some(1)");
    test(
        "23797234013351274778",
        "42830797838492836957",
        7422077294585086435,
        "Some(31432719029859015880)",
    );
    test("0", "7", 0, "Some(0)");
    // - k == s and 3 does not divide m
    // - a nonzero digit
    test("2", "7", 0, "None");
    test(
        "7986902216469595858",
        "122499247121167821061",
        2642969498761593,
        "None",
    );
    test("1", "19", 0, "Some(1)");
    // - a digit 0
    // - the cube root checks
    test(
        "19717913316961436031",
        "23399387746280982433",
        6838608538658665295,
        "Some(17199150580213643940)",
    );
    test("0", "19", 0, "Some(0)");
    // - a rejected draw
    test("2", "19", 0, "None");
    test(
        "4496840486180959219",
        "47465675070331050811",
        12276472528829451458,
        "None",
    );
    test("492", "541", 1201402820690038687, "Some(112)");
    // - a candidate G of too small order
    test(
        "17668393247062686673",
        "62183450481535279657",
        6850339078058534951,
        "Some(8584923952143096279)",
    );
    test("85", "541", 16722702583784528914, "None");
    test(
        "35691192162460865622",
        "69954713849940372829",
        959906438980690592,
        "None",
    );
    test(
        "73538879",
        "90961867",
        17228236755194629371,
        "Some(73692275)",
    );
    test(
        "695480242505784416751",
        "751622463932307673627",
        13760557969513153607,
        "Some(275884870061387638828)",
    );
    test("703431", "2276749", 2737279795661844412, "None");
    test(
        "51234144994908727005362",
        "796430706089346941216203",
        5211485894697602025,
        "None",
    );
    test("254", "487", 14233142264001680809, "Some(41)");
    test(
        "19554535933125304900",
        "66636690316786760041",
        2829539023696263307,
        "Some(60098786955945629108)",
    );
    test("82", "487", 12062877942757667083, "None");
    test(
        "40476252005711047697",
        "48442729305659927131",
        15664812667404873819,
        "None",
    );
}

#[test]
fn test_cbrt_mod_composite() {
    // composite moduli, for which FLINT's _cbrtmod may abort, so these rows are not checked against
    // it
    let test = |z: &str, n: &str, seed: u64, out: &str| {
        let z = Natural::from_str(z).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = cbrt_mod(&z, &n, &mut EcppRng::new(seed));
        assert_eq!(format!("{result:?}"), out);
    };
    // - G not invertible
    test("52", "91", 0, "None");
    // - digit == 3: no digit found
    test("69", "91", 1, "None");
}

#[test]
fn cbrt_mod_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(z, n, seed)| {
        let result = cbrt_mod(&z, &n, &mut EcppRng::new(seed));
        assert_eq!(cbrt_mod(&z, &n, &mut EcppRng::new(seed)), result);
        if let Some(w) = &result {
            assert!(*w < n);
            assert_eq!(cube(w, &n), z);
        }
        let n_mod_3 = &n % Natural::from(3u32);
        if n_mod_3 == 1u32 {
            // every cube has a cube root
            let c = cube(&z, &n);
            let w = cbrt_mod(&c, &n, &mut EcppRng::new(seed)).unwrap();
            assert_eq!(cube(&w, &n), c);
        } else {
            // no 3-Sylow subgroup: only 0 is handled
            assert_eq!(result.is_some(), z == 0u32);
        }
    });
}
