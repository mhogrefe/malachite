// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{HermiteNormalForm, IsLllReduced};
use malachite_base::oracle_row;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::integer_matrix_gen_var_6;
use malachite_nz::test_util::integer_matrix::lll::{is_lll_reduced_naive, lll_params_for_index};
use std::panic::catch_unwind;

#[test]
fn test_lll_reduce_original_assign() {
    let test = |s, delta, eta, out| {
        oracle_row!(
            "flint",
            "fmpz_mat_lll_original",
            "a := {s}; a.lll_reduce_original_assign(LllParams::new({delta}, {eta})); a = {out}"
        );
        let mut a = IntegerMatrix::from_str(s).unwrap();
        a.lll_reduce_original_assign(LllParams::new(delta, eta));
        assert!(a.is_valid());
        assert_eq!(a.to_string(), out);
    };
    test("[]_{0,0}", 0.99, 0.51, "[]_{0,0}");
    test("[]_{0,3}", 0.99, 0.51, "[]_{0,3}");
    test("[5]", 0.99, 0.51, "[5]");
    test("[-5]", 0.99, 0.51, "[-5]");
    test("[1, 0; 0, 1]", 0.99, 0.51, "[1, 0; 0, 1]");
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.99,
        0.51,
        "[0, 1, 0; 1, 0, 1; -1, 0, 2]",
    );
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.75,
        0.5,
        "[0, 1, 0; 1, 0, 1; -1, 0, 2]",
    );
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.3,
        0.5,
        "[1, 1, 1; 0, 1, 0; -1, 0, 2]",
    );
    test(
        "[1, 0, 0, 1000; 0, 1, 0, 2001; 0, 0, 1, 2999]",
        0.99,
        0.51,
        "[-2, 1, 0, 1; -1, -1, 1, -2; -23, -390, 268, 342]",
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.99,
        0.51,
        "[88, -171, -229, -314; 269, 312, -142, 186; 76, -338, -317, 172; 519, -299, 470, -73]",
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.999,
        0.999,
        "[-76, 338, 317, -172; 181, 483, 87, 500; 776, -154, 240, 599; 788, 13, 328, 113]",
    );
    test(
        "[1, 0, 0, 0, 0, 1606938044258990275541962092341162602522202993782792835301376; 0, 1, 0, 0\
        , 0, 5055851913356297305383607878687208053164967976338811155657377; 0, 0, 1, 0, 0, 15907046\
        734695866082992627950332441003511671887866875700282319; 0, 0, 0, 1, 0, 50047774372375397580\
        735786714084167110443875739135769222773587; 0, 0, 0, 0, 1, 15746352930269967055438431741098\
        3247432594515884885964167521792]",
        0.99,
        0.51,
        "[1, 0, -10, 0, 1, -22; 483527164887943, -403230227828664, 92454798845091, -536955729135285\
        , 169337183117384, -12349256383898; 797375338449888, -851035622759535, 134394034451802, 102\
        9336291168363, -321550174507354, -39459780935256; 990863403284409, 1926155120637962, 215477\
        904826051, -312354969153605, 5553303487479, -52652833704040; 1024240047156867, 940845020841\
        032, -2044443654536491, -583365908854446, 351284916513542, 991816432228889]",
    );
}

#[test]
fn lll_reduce_original_assign_fail() {
    for s in ["[0]", "[1, 2; 2, 4]", "[2, 4; 3, 6; 1, 1]", "[0, 0; 3, 4]", "[]_{2,0}"] {
        let a = IntegerMatrix::from_str(s).unwrap();
        assert_panic!({
            let mut a = a.clone();
            a.lll_reduce_original_assign(LllParams::default());
        });
    }
}

#[test]
fn lll_reduce_original_assign_properties() {
    let mut i = 0;
    integer_matrix_gen_var_6().test_properties(|a| {
        let p = lll_params_for_index(i);
        let mut b = a.clone();
        b.lll_reduce_original_assign(p);
        assert!(b.is_valid());
        assert!(b.is_lll_reduced(p));
        assert!(is_lll_reduced_naive(&b, p));
        assert_eq!((&a).hermite_normal_form(), (&b).hermite_normal_form());
        i += 1;
    });
}
