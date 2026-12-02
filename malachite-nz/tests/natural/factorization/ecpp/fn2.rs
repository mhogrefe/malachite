// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::modular::traits::{ModAdd, ModMul, ModPow};
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::fn2::{fn2_inv, fn2_mul, fn2_pow};
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_cbrt_mod_gen;
use std::str::FromStr;

fn nat(s: &str) -> Natural {
    Natural::from_str(s).unwrap()
}

#[test]
fn test_fn2_mul() {
    // values from Python
    let test = |a1, b1, a2, b2, c, n, out_a: &str, out_b: &str| {
        let (a, b) = fn2_mul(&nat(a1), &nat(b1), &nat(a2), &nat(b2), &nat(c), &nat(n));
        assert_eq!(
            (a.to_string().as_str(), b.to_string().as_str()),
            (out_a, out_b)
        );
    };
    test("0", "0", "5", "6", "8", "11", "0", "0");
    test("1", "0", "5", "6", "8", "11", "5", "6");
    test("0", "1", "0", "1", "8", "11", "8", "0");
    test("3", "4", "5", "6", "8", "11", "9", "5");
    test("7", "9", "2", "10", "1", "11", "5", "0");
    test(
        "18446744073709551628",
        "18446744073709551627",
        "18446744073709551626",
        "18446744073709551625",
        "18446744073709551626",
        "18446744073709551629",
        "18446744073709551608",
        "10",
    );
    test(
        "12345678901234567890",
        "9876543210987654321",
        "1111111111111111111",
        "2222222222222222222",
        "18446744073709551626",
        "18446744073709551629",
        "10707534648044135836",
        "18299263322029650939",
    );
}

#[test]
fn test_fn2_pow() {
    // values from Python
    let test = |a, b, e, c, n, out_a: &str, out_b: &str| {
        let (x, y) = fn2_pow(&nat(a), &nat(b), &nat(e), &nat(c), &nat(n));
        assert_eq!(
            (x.to_string().as_str(), y.to_string().as_str()),
            (out_a, out_b)
        );
    };
    test("3", "4", "0", "8", "11", "1", "0");
    test("3", "4", "1", "8", "11", "3", "4");
    test("3", "4", "2", "8", "11", "5", "2");
    test("3", "4", "120", "8", "11", "1", "0");
    test("3", "4", "119", "8", "11", "7", "9");
    test(
        "2",
        "1",
        "340282366920938463942989953348216553639",
        "18446744073709551626",
        "18446744073709551629",
        "13176245766935394021",
        "2635249153387078804",
    );
    test(
        "12345678901234567890",
        "1",
        "1000000000000000000000000000000",
        "18446744073709551626",
        "18446744073709551629",
        "5692646491230901337",
        "16754846314140316240",
    );
}

#[test]
fn fn2_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(_, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let mut r = || rng.random_mod(&n);
        let (a1, b1, a2, b2, a3, b3, c) = (r(), r(), r(), r(), r(), r(), r());
        let (pa, pb) = fn2_mul(&a1, &b1, &a2, &b2, &c, &n);
        // the definition
        let expected_a = (&a1)
            .mod_mul(&a2, &n)
            .mod_add((&b1).mod_mul(&b2, &n).mod_mul(&c, &n), &n);
        let expected_b = (&a1).mod_mul(&b2, &n).mod_add((&a2).mod_mul(&b1, &n), &n);
        assert_eq!((&pa, &pb), (&expected_a, &expected_b));
        assert!(pa < n && pb < n);
        // commutative and associative
        assert_eq!(
            fn2_mul(&a2, &b2, &a1, &b1, &c, &n),
            (pa.clone(), pb.clone())
        );
        let q = fn2_mul(&pa, &pb, &a3, &b3, &c, &n);
        let (sa, sb) = fn2_mul(&a2, &b2, &a3, &b3, &c, &n);
        assert_eq!(fn2_mul(&a1, &b1, &sa, &sb, &c, &n), q);
        // (a + b s)^0 = 1, (a + b s)^1 = a + b s, x^(e + f) = x^e x^f
        assert_eq!(
            fn2_pow(&a1, &b1, &Natural::ZERO, &c, &n),
            (Natural::ONE, Natural::ZERO)
        );
        assert_eq!(
            fn2_pow(&a1, &b1, &Natural::ONE, &c, &n),
            (a1.clone(), b1.clone())
        );
        let e = &a2 % Natural::from(1000u32);
        let f = &b2 % Natural::from(1000u32);
        let (ea, eb) = fn2_pow(&a1, &b1, &e, &c, &n);
        let (fa, fb) = fn2_pow(&a1, &b1, &f, &c, &n);
        assert_eq!(
            fn2_pow(&a1, &b1, &(&e + &f), &c, &n),
            fn2_mul(&ea, &eb, &fa, &fb, &c, &n)
        );
        // on F_n, it is ordinary modular powering
        assert_eq!(
            fn2_pow(&a1, &Natural::ZERO, &e, &c, &n),
            ((&a1).mod_pow(&e, &n), Natural::ZERO)
        );
    });
}

#[test]
fn test_fn2_inv() {
    // values from Python
    let test = |a, b, c, n, out: &str| {
        assert_eq!(
            format!("{:?}", fn2_inv(&nat(a), &nat(b), &nat(c), &nat(n))),
            out
        );
    };
    // - the norm is nonzero
    test("1", "0", "3", "7", "Some((1, 0))");
    test("0", "1", "3", "7", "Some((0, 5))");
    test("2", "5", "3", "7", "Some((5, 5))");
    test("3", "4", "8", "11", "Some((7, 9))");
    test(
        "18446744073709551628",
        "5",
        "18446744073709551626",
        "18446744073709551629",
        "Some((10922414254170129254, 17718583123431543012))",
    );
    test(
        "12345678901234567890",
        "987654321",
        "18446744073709551626",
        "18446744073709551629",
        "Some((9170364749928379325, 7826789259471496406))",
    );
    // - the norm is 0
    test("0", "0", "3", "7", "None");
    test("1", "1", "1", "7", "None");
}

#[test]
fn fn2_inv_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(a, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let b = rng.random_mod(&n);
        let c = rng.random_mod(&n);
        if let Some((ia, ib)) = fn2_inv(&a, &b, &c, &n) {
            assert_eq!(
                fn2_mul(&a, &b, &ia, &ib, &c, &n),
                (Natural::ONE, Natural::ZERO)
            );
        }
    });
}
