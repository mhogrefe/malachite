// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::One;
use malachite_base::num::modular::traits::{ModAdd, ModMul, ModSquare};
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::candidate::EcppSearch;
use malachite_nz::natural::factorization::ecpp::find_point::find_point;
use malachite_nz::natural::factorization::ecpp::point::{EcppPoint, point_mul};
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_find_point_gen;
use std::str::FromStr;

#[test]
fn test_find_point() {
    // values from the demo, checked against FLINT by the oracle
    let test = |a: &str, b: &str, q: &str, k: &str, n: &str, seed: u64, out: &str| {
        let a = Natural::from_str(a).unwrap();
        let b = Natural::from_str(b).unwrap();
        let q = Natural::from_str(q).unwrap();
        let k = Natural::from_str(k).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = find_point(&a, &b, &q, &k, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_find_point",
            "ecpp_find_point({a}, {b}, {q}, {k}, {n}, {seed}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - m P != O: m is not the order of this curve
    test(
        "6390",
        "4260",
        "1",
        "17984",
        "18043",
        7012261337988465337,
        "NotFound",
    );
    // - m P != O: m is not the order of this curve
    test(
        "7517",
        "16037",
        "1",
        "17984",
        "18043",
        16530266845256775666,
        "NotFound",
    );
    test(
        "2",
        "0",
        "4611686044197191717",
        "4",
        "18446744168198832253",
        0,
        "NotFound",
    );
    test(
        "4",
        "0",
        "4611686044197191717",
        "4",
        "18446744168198832253",
        0,
        "NotFound",
    );
    test(
        "0",
        "1",
        "286154352397",
        "64464316",
        "18446744589105630739",
        0,
        "NotFound",
    );
    test(
        "0",
        "2",
        "286154352397",
        "64464316",
        "18446744589105630739",
        0,
        "NotFound",
    );
    // - m P = O and k P != O: a point found
    test(
        "1349147",
        "427409",
        "41719",
        "34",
        "1416067",
        16313070404533371510,
        "Found((464973, 230321))",
    );
    // - m P = O and k P != O: a point found
    test(
        "5336259",
        "10672518",
        "1487573",
        "8",
        "11893711",
        10308584870458861055,
        "Found((2491851, 4343675))",
    );
    test(
        "1",
        "0",
        "4611686044197191717",
        "4",
        "18446744168198832253",
        0,
        "Found((1900383378846508768, 2161273456543768976))",
    );
    test(
        "2",
        "0",
        "73786976672795329",
        "250",
        "18446744168198832253",
        0,
        "Found((1900383378846508768, 6546302593890571867))",
    );
    test(
        "0",
        "8",
        "286154352397",
        "64464316",
        "18446744589105630739",
        0,
        "Found((11091344671253066420, 536694260415653296))",
    );
    test(
        "0",
        "1",
        "4644195513724999",
        "3972",
        "18446744589105630739",
        0,
        "Found((11091344671253066420, 5192013096208692180))",
    );
}

#[test]
fn find_point_properties() {
    ecpp_find_point_gen().test_properties_with_limit(200, |(a, b, q, k, n, seed)| {
        match find_point(&a, &b, &q, &k, &n, &mut EcppRng::new(seed)) {
            EcppSearch::Found((x, y)) => {
                assert!(x < n);
                assert!(y < n);
                let rhs = (&x)
                    .mod_square(&n)
                    .mod_add(&a, &n)
                    .mod_mul(&x, &n)
                    .mod_add(&b, &n);
                assert_eq!((&y).mod_square(&n), rhs);
                let p = EcppPoint::from_affine(x, y);
                let mut acc = Natural::ONE;
                let (r, ok) = point_mul(&p, &(&k * &q), &a, &mut acc, &n);
                assert!(ok);
                assert!(r.is_zero());
                let mut acc = Natural::ONE;
                let (r, ok) = point_mul(&p, &k, &a, &mut acc, &n);
                assert!(ok);
                assert!(!r.is_zero());
            }
            // n is prime
            EcppSearch::Composite => panic!(),
            EcppSearch::NotFound => {}
        }
    });
}

#[test]
fn test_find_point_composite() {
    // composite n, which the prover does not pass; not checked against FLINT
    let test = |a: &str, b: &str, q: &str, k: &str, n: &str, seed: u64, out: &str| {
        let a = Natural::from_str(a).unwrap();
        let b = Natural::from_str(b).unwrap();
        let q = Natural::from_str(q).unwrap();
        let k = Natural::from_str(k).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = find_point(&a, &b, &q, &k, &n, &mut EcppRng::new(seed));
        assert_eq!(format!("{result:?}"), out);
    };
    // - no random point found
    test("1", "1", "1000003", "105", "10403", 0, "NotFound");
    // - the Z of k P is not coprime to n
    test("2", "1", "1000003", "92", "10807", 0, "Composite");
    // - acc is not coprime to n after q (k P)
    test("2", "1", "92", "1", "10807", 0, "Composite");
}
