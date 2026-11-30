// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_nz::natural::factorization::ecpp::form_compose::form_compose;
use malachite_nz::natural::factorization::ecpp::form_pow::{form_pow, principal_form};
use malachite_nz::test_util::generators::ecpp_form_compose_gen;

#[test]
fn test_form_compose() {
    let test = |d: i64, f1: (i64, i64, i64), f2: (i64, i64, i64), out: (i64, i64, i64)| {
        let r = form_compose(f1, f2, d);
        oracle_row!(
            "flint",
            "ecpp_form_compose",
            "ecpp_form_compose({d}, {f1:?}, {f2:?}) = {r:?}"
        );
        assert_eq!(r, out);
    };
    // - a1 divides a2
    // - f1.0 <= f2.0
    // - gcd(a1, a2) divides s
    test(-3, (1, 1, 1), (1, 1, 1), (1, 1, 1));
    test(-4, (1, 0, 1), (1, 0, 1), (1, 0, 1));
    test(-7, (1, 1, 2), (1, 1, 2), (1, 1, 2));
    test(-8, (1, 0, 2), (1, 0, 2), (1, 0, 2));
    test(-11, (1, 1, 3), (1, 1, 3), (1, 1, 3));
    test(-12, (1, 0, 3), (1, 0, 3), (1, 0, 3));
    test(-15, (1, 1, 4), (1, 1, 4), (1, 1, 4));
    test(-15, (1, 1, 4), (2, 1, 2), (2, 1, 2));
    // - f1.0 > f2.0
    test(-15, (2, 1, 2), (1, 1, 4), (2, 1, 2));
    // - gcd(a1, a2) does not divide s
    test(-15, (2, 1, 2), (2, 1, 2), (1, 1, 4));
    test(-16, (1, 0, 4), (1, 0, 4), (1, 0, 4));
    test(-19, (1, 1, 5), (1, 1, 5), (1, 1, 5));
    test(-20, (1, 0, 5), (1, 0, 5), (1, 0, 5));
    test(-20, (1, 0, 5), (2, 2, 3), (2, 2, 3));
    test(-20, (2, 2, 3), (1, 0, 5), (2, 2, 3));
    test(-20, (2, 2, 3), (2, 2, 3), (1, 0, 5));
    test(-23, (1, 1, 6), (1, 1, 6), (1, 1, 6));
    test(-23, (1, 1, 6), (2, 1, 3), (2, 1, 3));
    test(-23, (1, 1, 6), (2, -1, 3), (2, -1, 3));
    test(-23, (2, 1, 3), (1, 1, 6), (2, 1, 3));
    test(-23, (2, 1, 3), (2, 1, 3), (2, -1, 3));
    test(-23, (2, 1, 3), (2, -1, 3), (1, 1, 6));
    test(-23, (2, -1, 3), (1, 1, 6), (2, -1, 3));
    test(-23, (2, -1, 3), (2, 1, 3), (1, 1, 6));
    // - a1 does not divide a2
    test(-19352, (29, 22, 171), (38, -16, 129), (18, -4, 269));
    test(-10056, (11, 8, 230), (23, 8, 110), (10, -8, 253));
    test(-6387, (29, 15, 57), (19, -15, 87), (21, 9, 77));
    test(-4819, (7, -5, 173), (35, 9, 35), (5, 1, 241));
    test(-8428, (17, 2, 124), (13, 10, 164), (11, 8, 193));
    test(-19612, (32, -22, 157), (11, 10, 448), (56, 46, 97));
    test(-15823, (46, 45, 97), (14, -5, 283), (28, -9, 142));
    test(-5399, (12, -11, 115), (20, 11, 69), (15, 1, 90));
    test(-925784, (483, 400, 562), (230, -216, 1057), (210, 64, 1107));
    test(-75272, (1, 0, 18818), (86, 8, 219), (86, 8, 219));
    test(-765555, (411, -273, 511), (359, 227, 569), (101, -5, 1895));
    test(-260339, (261, -241, 305), (179, 105, 379), (39, -5, 1669));
}

#[test]
fn form_compose_properties() {
    ecpp_form_compose_gen().test_properties_with_limit(2000, |(d, f1, f2)| {
        let r = form_compose(f1, f2, d);
        // a reduced form of discriminant d
        assert_eq!(r.1 * r.1 - 4 * r.0 * r.2, d);
        assert!(r.1.abs() <= r.0 && r.0 <= r.2);
        // commutative, with the principal form as identity and (a, -b, c) as inverse
        assert_eq!(form_compose(f2, f1, d), r);
        assert_eq!(form_compose(f1, principal_form(d), d), f1);
        assert_eq!(form_compose(f1, (f1.0, -f1.1, f1.2), d), principal_form(d));
        assert_eq!(form_compose(f1, f1, d), form_pow(f1, 2, d));
    });
}
