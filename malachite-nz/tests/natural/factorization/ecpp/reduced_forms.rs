// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::number_theory::traits::Gcd;
use malachite_base::oracle_row;
use malachite_base::strings::ToDebugString;
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::class_group_forms;
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::test_util::generators::ecpp_form_discriminant_gen;

#[test]
fn test_reduced_forms() {
    let test = |d: i64, out: &str| {
        let forms = reduced_forms(d);
        oracle_row!(
            "flint",
            "ecpp_reduced_forms",
            "ecpp_reduced_forms({d}) = {}",
            forms.to_debug_string()
        );
        assert_eq!(forms.to_debug_string(), out);
    };
    // - d = 1 or 2 mod 4
    test(-1, "[]");
    test(-2, "[]");
    // - a <= c && b <= a
    // - a == c, so (a, b, c) has no partner
    // - b != 0 (gcd of a, b, and c)
    // - g == 1
    test(-3, "[(1, 1, 1)]");
    // - b == 0 (gcd of a and c)
    // - b == 0, so (a, b, c) has no partner
    test(-4, "[(1, 0, 1)]");
    test(-5, "[]");
    test(-6, "[]");
    // - !(a <= c && b <= a)
    // - a carry in the divisor counter
    // - b == a, so (a, b, c) has no partner
    // - n even
    test(-7, "[(1, 1, 2)]");
    // - n == 1 before the sieving primes run out
    test(-8, "[(1, 0, 2)]");
    test(-9, "[]");
    test(-10, "[]");
    // - a prime cofactor at most sieve_bound
    test(-11, "[(1, 1, 3)]");
    // - g != 1
    test(-12, "[(1, 0, 3)]");
    test(-13, "[]");
    test(-14, "[]");
    test(-15, "[(1, 1, 4), (2, 1, 2)]");
    // - a prime cofactor above sieve_bound
    // - leftover != 1
    test(-16, "[(1, 0, 4)]");
    test(-17, "[]");
    test(-18, "[]");
    test(-19, "[(1, 1, 5)]");
    test(-20, "[(1, 0, 5), (2, 2, 3)]");
    test(-21, "[]");
    test(-22, "[]");
    // - (a, -b, c) is also reduced
    test(-23, "[(1, 1, 6), (2, 1, 3), (2, -1, 3)]");
    test(-24, "[(1, 0, 6), (2, 0, 3)]");
    test(-25, "[]");
    test(-26, "[]");
    // - an odd prime factor
    test(-27, "[(1, 1, 7)]");
    test(-28, "[(1, 0, 7)]");
    test(-29, "[]");
    test(-30, "[]");
    test(
        -6387,
        "[(1, 1, 1597), (3, 3, 533), (13, 3, 123), (13, -3, 123), (39, 3, 41), (39, -3, 41), (7, \
        5, 229), (7, -5, 229), (21, 9, 77), (21, -9, 77), (11, 9, 147), (11, -9, 147), (33, 9, \
        49), (33, -9, 49), (19, 15, 87), (19, -15, 87), (29, 15, 57), (29, -15, 57)]",
    );
    test(
        -4819,
        "[(1, 1, 1205), (5, 1, 241), (5, -1, 241), (17, 3, 71), (17, -3, 71), (7, 5, 173), (7, -5, \
        173), (25, 9, 49), (25, -9, 49), (35, 9, 35), (13, 11, 95), (13, -11, 95), (19, 11, 65), \
        (19, -11, 65), (29, 13, 43), (29, -13, 43), (35, 19, 37), (35, -19, 37)]",
    );
    test(
        -8428,
        "[(1, 0, 2107), (43, 0, 49), (17, 2, 124), (17, -2, 124), (31, 2, 68), (31, -2, 68), (4, \
        2, 527), (4, -2, 527), (23, 6, 92), (23, -6, 92), (11, 8, 193), (11, -8, 193), (13, 10, \
        164), (13, -10, 164), (41, 10, 52), (41, -10, 52), (44, 14, 49), (44, -14, 49), (47, 28, \
        49), (47, -28, 49), (44, 30, 53), (44, -30, 53), (49, 42, 52), (49, -42, 52)]",
    );
    test(
        -5772,
        "[(1, 0, 1443), (3, 0, 481), (13, 0, 111), (37, 0, 39), (19, 2, 76), (19, -2, 76), (4, 2, \
        361), (4, -2, 361), (11, 6, 132), (11, -6, 132), (33, 6, 44), (33, -6, 44), (12, 6, 121), \
        (12, -6, 121), (17, 12, 87), (17, -12, 87), (29, 12, 51), (29, -12, 51), (23, 22, 68), \
        (23, -22, 68), (31, 26, 52), (31, -26, 52), (41, 38, 44), (41, -38, 44)]",
    );
    test(-6962, "[]");
    test(-1054, "[]");
}

#[test]
fn reduced_forms_properties() {
    ecpp_form_discriminant_gen().test_properties_with_limit(2000, |d| {
        let forms = reduced_forms(d);
        if !matches!(d.unsigned_abs() % 4, 0 | 3) {
            assert!(forms.is_empty());
            return;
        }
        for &(a, b, c) in &forms {
            // reduced, primitive, of discriminant d
            assert_eq!(b * b - 4 * a * c, d);
            assert!(b.abs() <= a && a <= c);
            if b.abs() == a || a == c {
                assert!(b >= 0);
            }
            assert_eq!(
                a.unsigned_abs().gcd(b.unsigned_abs()).gcd(c.unsigned_abs()),
                1
            );
        }
        // the same forms as `class_group_forms`, with the pairs written out
        let mut expanded: Vec<(i64, i64, i64)> = class_group_forms(d)
            .into_iter()
            .flat_map(|(a, b, c)| {
                if b < 0 {
                    vec![(a, -b, c), (a, b, c)]
                } else {
                    vec![(a, b, c)]
                }
            })
            .collect();
        let mut sorted = forms;
        sorted.sort_unstable();
        expanded.sort_unstable();
        assert_eq!(sorted, expanded);
    });
}
