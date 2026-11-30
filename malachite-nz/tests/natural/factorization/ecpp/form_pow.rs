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
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::test_util::generators::ecpp_form_pow_gen;

#[test]
fn test_form_pow() {
    let test = |d: i64, f: (i64, i64, i64), e: u64, out: (i64, i64, i64)| {
        let r = form_pow(f, e, d);
        oracle_row!(
            "flint",
            "ecpp_form_pow",
            "ecpp_form_pow({d}, {f:?}, {e}) = {r:?}"
        );
        assert_eq!(r, out);
    };
    // - e == 0
    test(-3, (1, 1, 1), 0, (1, 1, 1));
    // - e == 1
    test(-3, (1, 1, 1), 1, (1, 1, 1));
    // - a 0 bit after the leading bit
    test(-3, (1, 1, 1), 2, (1, 1, 1));
    // - a 1 bit after the leading bit
    test(-3, (1, 1, 1), 3, (1, 1, 1));
    test(-3, (1, 1, 1), 4, (1, 1, 1));
    test(-4, (1, 0, 1), 0, (1, 0, 1));
    test(-4, (1, 0, 1), 1, (1, 0, 1));
    test(-4, (1, 0, 1), 2, (1, 0, 1));
    test(-4, (1, 0, 1), 3, (1, 0, 1));
    test(-4, (1, 0, 1), 4, (1, 0, 1));
    test(-7, (1, 1, 2), 0, (1, 1, 2));
    test(-7, (1, 1, 2), 1, (1, 1, 2));
    test(-7, (1, 1, 2), 2, (1, 1, 2));
    test(-7, (1, 1, 2), 3, (1, 1, 2));
    test(-7, (1, 1, 2), 4, (1, 1, 2));
    test(-8, (1, 0, 2), 0, (1, 0, 2));
    test(-8, (1, 0, 2), 1, (1, 0, 2));
    test(-8, (1, 0, 2), 2, (1, 0, 2));
    test(-8, (1, 0, 2), 3, (1, 0, 2));
    test(-8, (1, 0, 2), 4, (1, 0, 2));
    test(-19352, (29, 22, 171), 263, (29, -22, 171));
    test(-10056, (11, 8, 230), 730, (1, 0, 2514));
    test(-6387, (29, 15, 57), 775, (29, 15, 57));
    test(-4819, (7, -5, 173), 667, (7, -5, 173));
    test(-8428, (17, 2, 124), 900, (43, 0, 49));
    test(-19612, (32, -22, 157), 760, (56, 18, 89));
    test(-15823, (46, 45, 97), 330, (49, 47, 92));
    test(-5399, (12, -11, 115), 64, (13, 3, 104));
    test(
        -925784,
        (483, 400, 562),
        7941657114264771263,
        (498, 424, 555),
    );
    test(-75272, (1, 0, 18818), 13997058978125692730, (1, 0, 18818));
    test(
        -765555,
        (411, -273, 511),
        32623274472503775,
        (355, -315, 609),
    );
    test(
        -260339,
        (261, -241, 305),
        4564016576231768667,
        (11, 3, 5917),
    );
}

#[test]
fn form_pow_properties() {
    ecpp_form_pow_gen().test_properties_with_limit(2000, |(d, f, e)| {
        let r = form_pow(f, e, d);
        assert_eq!(r.1 * r.1 - 4 * r.0 * r.2, d);
        // f^(e + 1) = f^e f, and f^h = 1 for the class number h
        if let Some(e1) = e.checked_add(1) {
            assert_eq!(form_pow(f, e1, d), form_compose(r, f, d));
        }
        let h = u64::try_from(reduced_forms(d).len()).unwrap();
        assert_eq!(form_pow(f, h, d), principal_form(d));
    });
}
