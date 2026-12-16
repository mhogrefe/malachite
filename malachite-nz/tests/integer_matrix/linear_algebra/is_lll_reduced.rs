// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{IsLllReduced, LllReduce};
use malachite_base::oracle_row;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{is_lll_reduced_naive, lll_params_for_index};

#[test]
fn test_is_lll_reduced() {
    let test = |s, delta, eta, out: bool| {
        oracle_row!(
            "flint",
            "fmpz_lll_is_reduced",
            "{s}.is_lll_reduced(LllParams::new({delta}, {eta})) = {out}"
        );
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        assert_eq!(a.is_lll_reduced(p), out);
        assert_eq!(is_lll_reduced_naive(&a, p), out);
    };
    test("[]_{0,0}", 0.99, 0.51, true);
    test("[]_{0,0}", 0.99, 0.51, true);
    test("[]_{0,3}", 0.99, 0.51, true);
    test("[]_{0,3}", 0.99, 0.51, true);
    test("[]_{2,0}", 0.99, 0.51, true);
    test("[]_{2,0}", 0.99, 0.51, true);
    test("[0]", 0.99, 0.51, true);
    test("[0]", 0.99, 0.51, true);
    test("[5]", 0.99, 0.51, true);
    test("[5]", 0.99, 0.51, true);
    test("[-5]", 0.99, 0.51, true);
    test("[-5]", 0.99, 0.51, true);
    test("[0, 0]", 0.99, 0.51, true);
    test("[0, 0]", 0.99, 0.51, true);
    test("[1, 0; 0, 1]", 0.99, 0.51, true);
    test("[1, 0; 0, 1]", 0.99, 0.51, true);
    test("[1, 1, 1; -1, 0, 2; 3, 5, 6]", 0.99, 0.51, false);
    test("[0, 1, 0; 1, 0, 1; -1, 0, 2]", 0.99, 0.51, true);
    test("[1, 1, 1; -1, 0, 2; 3, 5, 6]", 0.75, 0.5, false);
    test("[0, 1, 0; 1, 0, 1; -1, 0, 2]", 0.75, 0.5, true);
    test("[1, 1, 1; -1, 0, 2; 3, 5, 6]", 0.3, 0.5, false);
    test("[0, 1, 0; 1, 0, 1; -1, 0, 2]", 0.3, 0.5, true);
    test("[2, 4; 3, 6; 1, 1]", 0.99, 0.51, false);
    test("[0, 0; 0, -1; 1, 0]", 0.99, 0.51, true);
    test("[1, 2; 2, 4]", 0.99, 0.51, false);
    test("[0, 0; 1, 2]", 0.99, 0.51, true);
    test("[0, 0; 1, 2; 2, 4]", 0.99, 0.51, false);
    test("[0, 0; 0, 0; 1, 2]", 0.99, 0.51, true);
    test("[0, 0; 3, 4]", 0.99, 0.51, true);
    test("[0, 0; 3, 4]", 0.99, 0.51, true);
    test(
        "[1, 0, 0, 1000; 0, 1, 0, 2001; 0, 0, 1, 2999]",
        0.99,
        0.51,
        false,
    );
    test(
        "[-2, 1, 0, 1; -1, -1, 1, -2; -23, -390, 268, 342]",
        0.99,
        0.51,
        true,
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.99,
        0.51,
        false,
    );
    test(
        "[88, -171, -229, -314; 269, 312, -142, 186; 76, -338, -317, 172; 519, -299, 470, -73]",
        0.99,
        0.51,
        true,
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.999,
        0.999,
        false,
    );
    test(
        "[-88, 171, 229, 314; 269, 312, -142, 186; -76, 338, 317, -172; 519, -299, 470, -73]",
        0.999,
        0.999,
        true,
    );
    test(
        "[1, 0, 0, 0, 0, 1606938044258990275541962092341162602522202993782792835301376; 0, 1, 0, 0\
        , 0, 5055851913356297305383607878687208053164967976338811155657377; 0, 0, 1, 0, 0, 15907046\
        734695866082992627950332441003511671887866875700282319; 0, 0, 0, 1, 0, 50047774372375397580\
        735786714084167110443875739135769222773587; 0, 0, 0, 0, 1, 15746352930269967055438431741098\
        3247432594515884885964167521792]",
        0.99,
        0.51,
        false,
    );
    test(
        "[1, 0, -10, 0, 1, -22; 483527164887943, -403230227828664, 92454798845091, -536955729135285\
        , 169337183117384, -12349256383898; 797375338449888, -851035622759535, 134394034451802, 102\
        9336291168363, -321550174507354, -39459780935256; 990863403284409, 1926155120637962, 215477\
        904826051, -312354969153605, 5553303487479, -52652833704040; 1024240047156867, 940845020841\
        032, -2044443654536491, -583365908854446, 351284916513542, 991816432228889]",
        0.99,
        0.51,
        true,
    );
    // - a zero row after a nonzero one
    test("[1, 0; 0, 0]", 0.99, 0.51, false);
    // - one nonzero row after zero rows
    test("[0, 0; 0, 0; 3, 4]", 0.99, 0.51, true);
    // - |mu| = eta exactly is allowed
    test("[2, 0; 1, 2]", 0.75, 0.5, true);
    // - |mu| > eta
    test("[2, 0; 3, 2]", 0.75, 0.5, false);
    // - Lovász's condition with equality: mu = 1/2, B_1 = 2 = (3/4 - 1/4) 4
    test("[2, 0, 0; 1, 1, 1]", 0.75, 0.5, true);
    // - Lovász's condition fails
    test("[2, 0, 0; 1, 1, 1]", 0.99, 0.51, false);
}

#[test]
fn is_lll_reduced_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let reduced = a.is_lll_reduced(p);
        assert_eq!(is_lll_reduced_naive(&a, p), reduced);
        assert!((&a).lll_reduce(p).is_lll_reduced(p));
        // Adding a zero row at the top changes nothing.
        let mut elements = vec![Integer::ZERO; usize::try_from(a.width()).unwrap()];
        elements.extend(a.elements_ref().iter().cloned());
        let b = IntegerMatrix::from_owned_elements(a.height() + 1, a.width(), elements);
        assert_eq!(b.is_lll_reduced(p), reduced);
        i += 1;
    });
}
