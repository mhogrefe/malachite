// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::modular::traits::{ModAdd, ModMul};
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::natural::factorization::ecpp::root_quartic::root_quartic;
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
fn test_root_quartic() {
    // values from a run checked to be roots
    let test = |c3: &str, c2: &str, c1: &str, c0: &str, n: &str, seed: u64, out: &str| {
        let c3 = Natural::from_str(c3).unwrap();
        let c2 = Natural::from_str(c2).unwrap();
        let c1 = Natural::from_str(c1).unwrap();
        let c0 = Natural::from_str(c0).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = root_quartic(&c3, &c2, &c1, &c0, &n, &mut EcppRng::new(seed));
        if let Some(x) = &result {
            assert_eq!(eval(&[&c3, &c2, &c1, &c0], x, &n), 0u32);
        }
        assert_eq!(format!("{result:?}"), out);
    };
    // - q == 0: biquadratic
    // - a biquadratic root
    test(
        "0",
        "340282366920938463463374607431768211502",
        "0",
        "4",
        "340282366920938463463374607431768211507",
        0,
        "Some(2)",
    );
    // - the first quadratic factor has a root
    // - the root checks
    test("2", "2", "4", "4", "13", 0, "Some(3)");
    test(
        "18446744073709551529",
        "3500",
        "18446744073709501629",
        "240000",
        "18446744073709551629",
        0,
        "Some(40)",
    );
    test(
        "340275981398123967422764454088533258079",
        "30505420418853427410805611811707087881",
        "115960047387433114907944614871089303553",
        "168711419452251886126426705098051542460",
        "340282366920938463463374607431768211507",
        0,
        "Some(6366805760909027985741435139224001)",
    );
    // - the quadratic in y^2 has no root
    test("0", "0", "0", "2", "13", 0, "None");
    test("0", "7", "0", "9", "13", 0, "Some(4)");
    // - 2 m is not a square
    test("2", "10", "0", "12", "19", 0, "None");
    // - the first quadratic factor has no root
    // - the other factor has a root (FLINT's version of this fallback misses it)
    test("2", "4", "10", "0", "11", 0, "Some(0)");
    // (x - a)^2 times an irreducible quadratic, which FLINT's fallback misses
    test("4", "6", "8", "8", "13", 0, "Some(11)");
    // - neither quadratic factor has a root
    test("29", "32", "25", "10", "37", 0, "None");
    // - y^2 is not a square
    test("1", "4", "10", "0", "13", 0, "None");
    // - the resolvent cubic has no root
    test("0", "4", "2", "0", "5", 0, "None");
}

// The coefficients c3, c2, c1, c0 of (x - r1)(x - r2)(x - r3)(x - r4) modulo n.
fn from_roots(rs: &[Natural; 4], n: &Natural) -> [Natural; 4] {
    // (x - r) times the monic polynomial with coefficients cs (highest first, leading 1 left out)
    let mut cs: Vec<Natural> = Vec::new();
    for r in rs {
        let mut next = Vec::with_capacity(cs.len() + 1);
        let mut prev = Natural::ONE;
        for c in cs.iter().chain(std::iter::once(&Natural::ZERO)) {
            next.push(c.mod_add((n - prev.mod_mul(r, n)) % n, n));
            prev = c.clone();
        }
        cs = next;
    }
    [cs[0].clone(), cs[1].clone(), cs[2].clone(), cs[3].clone()]
}

#[test]
fn root_quartic_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(r1, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let rs = [r1, rng.random_mod(&n), rng.random_mod(&n), rng.random_mod(&n)];
        let [c3, c2, c1, c0] = from_roots(&rs, &n);
        assert_eq!(eval(&[&c3, &c2, &c1, &c0], &rs[1], &n), 0u32);
        let result = root_quartic(&c3, &c2, &c1, &c0, &n, &mut rng);
        if let Some(x) = &result {
            assert!(rs.contains(x));
        }
        let random: Vec<Natural> = (0..4).map(|_| rng.random_mod(&n)).collect();
        if let Some(x) = root_quartic(&random[0], &random[1], &random[2], &random[3], &n, &mut rng)
        {
            assert_eq!(
                eval(&[&random[0], &random[1], &random[2], &random[3]], &x, &n),
                0u32
            );
        }
    });
}
