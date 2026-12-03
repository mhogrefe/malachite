// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_nz::natural::factorization::ecpp::tune::ecpp_tune;
use malachite_nz::test_util::generators::ecpp_tune_gen;

#[test]
fn test_ecpp_tune() {
    // values from the demo, checked against FLINT by the oracle
    let test = |bits: i64, out: &str| {
        let result = ecpp_tune(bits);
        oracle_row!("flint", "ecpp_tune", "ecpp_tune({bits}) = {result:?}");
        assert_eq!(format!("{result:?}"), out);
    };
    // - in the first row
    test(1, "(100, 4, 16)");
    // - at the end of the first row
    test(300, "(100, 4, 16)");
    // - in the second row
    test(301, "(120, 5, 17)");
    test(999, "(350, 14, 21)");
    // - at the end of the last row for which the minimum gain is 1
    test(1000, "(350, 14, 21)");
    test(1001, "(400, 16, 21)");
    test(2000, "(450, 22, 23)");
    test(2001, "(500, 26, 24)");
    test(9999, "(1100, 116, 30)");
    // - at the end of the table
    test(10000, "(1100, 116, 30)");
    // - beyond the table
    test(10001, "(1100, 116, 30)");
    test(10002, "(1100, 116, 30)");
    test(10079, "(1131, 116, 30)");
    test(10080, "(1132, 117, 30)");
    test(10081, "(1132, 117, 30)");
    // - tdivexp capped at 30
    test(14000, "(2700, 166, 30)");
    test(14001, "(2700, 166, 30)");
    test(50000, "(17100, 616, 30)");
    test(100000, "(37100, 1241, 30)");
    test(1000000, "(397100, 12491, 30)");
}

#[test]
fn ecpp_tune_properties() {
    ecpp_tune_gen().test_properties(|bits| {
        let (pmax, hmax, tdivexp) = ecpp_tune(bits);
        assert!(pmax >= 100);
        assert!(hmax >= 4);
        assert!((16..=30).contains(&tdivexp));
        // the parameters grow with the size
        let (pmax_2, hmax_2, tdivexp_2) = ecpp_tune(bits + 1);
        assert!(pmax <= pmax_2);
        assert!(hmax <= hmax_2);
        assert!(tdivexp <= tdivexp_2);
    });
}
