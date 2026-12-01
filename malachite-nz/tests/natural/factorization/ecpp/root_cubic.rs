// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::One;
use malachite_base::num::modular::traits::{ModAdd, ModMul};
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::natural::factorization::ecpp::root_cubic::root_cubic;
use malachite_nz::test_util::generators::ecpp_cbrt_mod_gen;
use std::str::FromStr;

// The monic polynomial with the coefficients cs (highest first, leading 1 left out) at x, modulo n.
fn eval(cs: &[&Natural], x: &Natural, n: &Natural) -> Natural {
    let mut acc = Natural::ONE;
    for c in cs {
        acc = acc.mod_mul(x, n).mod_add(*c, n);
    }
    acc
}

#[test]
fn test_root_cubic() {
    // values from a run checked to be roots
    let test = |c2: &str, c1: &str, c0: &str, n: &str, seed: u64, out: &str| {
        let c2 = Natural::from_str(c2).unwrap();
        let c1 = Natural::from_str(c1).unwrap();
        let c0 = Natural::from_str(c0).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = root_cubic(&c2, &c1, &c0, &n, &mut EcppRng::new(seed));
        if let Some(x) = &result {
            assert_eq!(eval(&[&c2, &c1, &c0], x, &n), 0u32);
        }
        assert_eq!(format!("{result:?}"), out);
    };
    // - p == 0 and n = 1 mod 3
    test("0", "0", "6", "7", 0, "Some(1)");
    // - p == 0 and n != 1 mod 3
    test("0", "0", "3", "11", 0, "Some(2)");
    // - p != 0 and n != 1 mod 3
    // - the F_{n^2} root checks
    test("5", "0", "5", "11", 0, "Some(2)");
    // - the root checks
    test("6", "1", "5", "13", 0, "Some(2)");
    // - q^2 + 4 p^3 / 27 is not a square
    test("0", "1", "1", "13", 0, "None");
    test(
        "18446744072596728959",
        "768774782419775",
        "9125810593277362379",
        "18446744073709551629",
        0,
        "Some(12345)",
    );
    test(
        "340282366920938463463374607431768211496",
        "23",
        "35",
        "340282366920938463463374607431768211507",
        0,
        "Some(340282366920938463463374607431768211506)",
    );
    test("4", "1", "12", "13", 0, "Some(3)");
    // - 3 is not invertible modulo n
    test("1", "2", "3", "9", 0, "None");
    // - p == 0 and -q is not a cube
    test("0", "0", "5", "7", 0, "None");
    // - the resolvent is not a cube in F_{n^2}
    test("0", "8", "1", "11", 0, "None");
    // - the F_{n^2} root does not check
    test("46", "7", "63", "65", 5, "None");
    // - the discriminant is not a square
    test("1", "4", "2", "5", 0, "None");
    // - the resolvent is not a cube
    test("2", "4", "2", "7", 0, "None");
}

// The coefficients c2, c1, c0 of (x - r1)(x - r2)(x - r3) modulo n.
fn from_roots(rs: &[Natural; 3], n: &Natural) -> [Natural; 3] {
    let e1 = (&rs[0]).mod_add(&rs[1], n).mod_add(&rs[2], n);
    let e2 = (&rs[0])
        .mod_mul(&rs[1], n)
        .mod_add((&rs[0]).mod_mul(&rs[2], n), n)
        .mod_add((&rs[1]).mod_mul(&rs[2], n), n);
    let e3 = (&rs[0]).mod_mul(&rs[1], n).mod_mul(&rs[2], n);
    [(n - e1) % n, e2, (n - e3) % n]
}

#[test]
fn root_cubic_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(r1, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let rs = [r1, rng.random_mod(&n), rng.random_mod(&n)];
        let [c2, c1, c0] = from_roots(&rs, &n);
        let result = root_cubic(&c2, &c1, &c0, &n, &mut rng);
        if let Some(x) = &result {
            assert!(rs.contains(x));
        }
        // a split cubic has a root by radicals when n = 1 mod 3 or n = 2, 5 mod 9
        let n9 = &n % Natural::from(9u32);
        if n9 != 8u32 && n9 != 0u32 && n9 != 3u32 && n9 != 6u32 {
            assert!(result.is_some());
        }
        let random: Vec<Natural> = (0..3).map(|_| rng.random_mod(&n)).collect();
        if let Some(x) = root_cubic(&random[0], &random[1], &random[2], &n, &mut rng) {
            assert_eq!(eval(&[&random[0], &random[1], &random[2]], &x, &n), 0u32);
        }
    });
}
