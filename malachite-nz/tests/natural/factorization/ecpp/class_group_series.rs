// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_base::strings::ToDebugString;
use malachite_nz::natural::factorization::ecpp::class_group_series::class_group_series;
use malachite_nz::natural::factorization::ecpp::form_compose::form_compose;
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::test_util::generators::ecpp_form_discriminant_gen;

fn series_string(d: i64) -> String {
    class_group_series(&reduced_forms(d), d).map_or_else(
        || "None".to_string(),
        |(perm, degs)| format!("({}, {})", perm.to_debug_string(), degs.to_debug_string()),
    )
}

#[test]
fn test_class_group_series() {
    let test = |d: i64, out: &str| {
        let s = series_string(d);
        oracle_row!(
            "flint",
            "ecpp_class_group_series",
            "ecpp_class_group_series({d}) = {s}"
        );
        assert_eq!(s, out);
    };
    // - no principal form
    test(-1, "None");
    test(-2, "None");
    test(-3, "([0], [])");
    test(-4, "([0], [])");
    test(-5, "None");
    test(-6, "None");
    test(-7, "([0], [])");
    test(-8, "([0], [])");
    test(-9, "None");
    test(-10, "None");
    test(-11, "([0], [])");
    test(-12, "([0], [])");
    test(-13, "None");
    test(-14, "None");
    // - a candidate in the subgroup
    // - a candidate with a larger prime
    // - ord == p
    test(-15, "([0, 1], [2])");
    test(-16, "([0], [])");
    test(-17, "None");
    test(-18, "None");
    test(-19, "([0], [])");
    test(-20, "([0, 1], [2])");
    test(-21, "None");
    test(-22, "None");
    // - a candidate without a larger prime
    test(-23, "([0, 1, 2], [3])");
    test(-24, "([0, 1], [2])");
    test(-25, "None");
    test(-26, "None");
    test(-27, "([0], [])");
    test(-28, "([0], [])");
    test(-29, "None");
    test(-30, "None");
    test(-31, "([0, 1, 2], [3])");
    test(-32, "([0, 1], [2])");
    test(-33, "None");
    test(-34, "None");
    test(-35, "([0, 1], [2])");
    test(-36, "([0, 1], [2])");
    test(-37, "None");
    test(-38, "None");
    // - ord != p
    test(-39, "([0, 3, 1, 2], [2, 2])");
    test(-40, "([0, 1], [2])");
    // - more than 16 candidates
    test(
        -19352,
        "([0, 39, 19, 18, 38, 1, 25, 6, 7, 24, 2, 32, 10, 11, 33, 3, 12, 20, 21, 13, 4, 27, 30, \
        16, 15, 31, 26, 5, 14, 17, 28, 35, 8, 37, 23, 9, 34, 29, 22, 36], [2, 2, 2, 5])",
    );
    test(
        -10056,
        "([0, 14, 28, 29, 15, 1, 34, 21, 20, 35, 2, 8, 22, 23, 9, 3, 32, 27, 26, 33, 4, 6, 19, 37, \
        10, 18, 7, 5, 11, 36, 13, 38, 25, 31, 16, 24, 39, 12, 17, 30], [2, 2, 2, 5])",
    );
    test(
        -6387,
        "([0, 2, 3, 6, 15, 13, 12, 14, 7, 1, 4, 5, 9, 16, 11, 10, 17, 8], [2, 3, 3])",
    );
    test(
        -4819,
        "([0, 10, 11, 1, 13, 7, 8, 12, 2, 3, 5, 17, 15, 9, 14, 16, 6, 4], [2, 3, 3])",
    );
    test(
        -8428,
        "([0, 7, 6, 1, 8, 9, 21, 11, 16, 10, 20, 17, 2, 19, 5, 12, 22, 15, 23, 13, 14, 18, 3, 4], \
        [2, 2, 2, 3])",
    );
    test(
        -19612,
        "([0, 17, 18, 14, 11, 20, 19, 12, 13, 1, 23, 25, 9, 21, 16, 7, 4, 5, 6, 3, 8, 15, 22, 10, \
        26, 24, 2], [3, 3, 3])",
    );
}

#[test]
fn class_group_series_properties() {
    ecpp_form_discriminant_gen().test_properties_with_limit(2000, |d| {
        let forms = reduced_forms(d);
        let Some((perm, degs)) = class_group_series(&forms, d) else {
            assert!(forms.is_empty());
            return;
        };
        let h = forms.len();
        // a permutation of the forms, with the degrees multiplying to h
        let mut sorted = perm.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..h).collect::<Vec<_>>());
        assert_eq!(degs.iter().product::<usize>(), h);
        assert!(degs.iter().all(|&p| p >= 2));
        // the principal form first, and each S_i (the first |S_i| forms) closed under composition;
        // going down from S_L = Cl, the indices are degs[0] = p_L, degs[1] = p_{L-1}, ...
        assert_eq!(forms[perm[0]].0, 1);
        let mut size = h;
        for &p in &degs {
            let members: Vec<(i64, i64, i64)> = perm[..size].iter().map(|&i| forms[i]).collect();
            for &f in members.iter().take(8) {
                for &g in members.iter().take(8) {
                    assert!(members.contains(&form_compose(f, g, d)));
                }
            }
            size /= p;
        }
    });
}

#[test]
fn test_class_group_series_invalid_forms() {
    let test = |forms: &[(i64, i64, i64)], d: i64| {
        assert_eq!(class_group_series(forms, d), None);
    };
    // (2, -1, 3) is missing
    // - ord > h
    test(&[(1, 1, 6), (2, 1, 3)], -23);
    // (2, 1, 3) is listed twice, and (2, -1, 3) is missing
    // - a composition not in forms
    test(&[(1, 1, 6), (2, 1, 3), (2, 1, 3)], -23);
    // (2, 1, 3) is listed twice, so one copy stays outside the subgroup {1, x, x^2} while its
    // lookup finds the other
    // - ord == 1
    test(&[(1, 1, 6), (2, 1, 3), (2, -1, 3), (2, 1, 3)], -23);
}
