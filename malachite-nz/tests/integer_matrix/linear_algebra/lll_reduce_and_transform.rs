// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{Determinant, LllReduce, LllReduceAndTransform};
use malachite_base::oracle_row;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::{integer_matrix_gen, integer_matrix_pair_gen_var_4};
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

fn verify_lll_reduce_and_transform(a: &IntegerMatrix, params: LllParams) -> String {
    let (b, u) = a.lll_reduce_and_transform(params);
    assert!(b.is_valid());
    assert!(u.is_valid());
    assert_eq!(
        a.clone().lll_reduce_and_transform(params),
        (b.clone(), u.clone())
    );
    assert_eq!(a.lll_reduce(params), b);
    assert_eq!((u.height(), u.width()), (a.height(), a.height()));
    assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);
    assert_eq!(&u * a, b);
    format!("({b}, {u})")
}

#[test]
fn test_lll_reduce_and_transform() {
    let test = |s, delta, eta, out| {
        oracle_row!(
            "flint",
            "fmpz_lll_transform",
            "(&{s}).lll_reduce_and_transform(LllParams::new({delta}, {eta})) = {out}"
        );
        let a = IntegerMatrix::from_str(s).unwrap();
        assert_eq!(
            verify_lll_reduce_and_transform(&a, LllParams::new(delta, eta)),
            out
        );
    };
    test("[]_{0,0}", 0.99, 0.51, "([]_{0,0}, []_{0,0})");
    test("[]_{0,3}", 0.99, 0.51, "([]_{0,3}, []_{0,0})");
    test("[]_{2,0}", 0.99, 0.51, "([]_{2,0}, [1, 0; 0, 1])");
    test("[0]", 0.99, 0.51, "([0], [1])");
    test("[5]", 0.99, 0.51, "([5], [1])");
    test("[-5]", 0.99, 0.51, "([-5], [1])");
    test("[0, 0]", 0.99, 0.51, "([0, 0], [1])");
    test("[1, 0; 0, 1]", 0.99, 0.51, "([1, 0; 0, 1], [1, 0; 0, 1])");
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.99,
        0.51,
        "([0, 1, 0; 1, 0, 1; -1, 0, 2], [-4, -1, 1; 5, 1, -1; 0, 1, 0])",
    );
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.75,
        0.5,
        "([0, 1, 0; 1, 0, 1; -1, 0, 2], [-4, -1, 1; 5, 1, -1; 0, 1, 0])",
    );
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.3,
        0.5,
        "([0, 1, 0; 1, 0, 1; -1, 0, 2], [-4, -1, 1; 5, 1, -1; 0, 1, 0])",
    );
    test(
        "[2, 4; 3, 6; 1, 1]",
        0.99,
        0.51,
        "([0, 0; 0, -1; 1, 0], [3, -2, 0; 1, -1, 1; 1, -1, 2])",
    );
    test("[1, 2; 2, 4]", 0.99, 0.51, "([0, 0; 1, 2], [-2, 1; 1, 0])");
    test(
        "[0, 0; 1, 2; 2, 4]",
        0.99,
        0.51,
        "([0, 0; 0, 0; 1, 2], [1, 0, 0; 0, -2, 1; 0, 1, 0])",
    );
    test("[0, 0; 3, 4]", 0.99, 0.51, "([0, 0; 3, 4], [1, 0; 0, 1])");
    test(
        "[1, 0, 0, 1000; 0, 1, 0, 2001; 0, 0, 1, 2999]",
        0.99,
        0.51,
        "([-2, 1, 0, 1; -1, -1, 1, -2; -23, -390, 268, 342], [-2, 1, 0; -1, -1, 1; -23, -390, 268])\
        ",
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.99,
        0.51,
        "([88, -171, -229, -314; 269, 312, -142, 186; 76, -338, -317, 172; 519, -299, 470, -73], [-\
        1, -1, 1, 1; -1, -1, 2, 1; -1, 0, 1, 0; 0, 1, -2, 0])",
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.999,
        0.999,
        "([-88, 171, 229, 314; 269, 312, -142, 186; -76, 338, 317, -172; 519, -299, 470, -73], [1, \
        1, -1, -1; -1, -1, 2, 1; 1, 0, -1, 0; 0, 1, -2, 0])",
    );
    test(
        "[1, 0, 0, 0, 0, 1606938044258990275541962092341162602522202993782792835301376; 0, 1, 0, 0\
        , 0, 5055851913356297305383607878687208053164967976338811155657377; 0, 0, 1, 0, 0, 15907046\
        734695866082992627950332441003511671887866875700282319; 0, 0, 0, 1, 0, 50047774372375397580\
        735786714084167110443875739135769222773587; 0, 0, 0, 0, 1, 15746352930269967055438431741098\
        3247432594515884885964167521792]",
        0.99,
        0.51,
        "([1, 0, -10, 0, 1, -22; 483527164887943, -403230227828664, 92454798845091, -53695572913528\
        5, 169337183117384, -12349256383898; 797375338449888, -851035622759535, 134394034451802, 10\
        29336291168363, -321550174507354, -39459780935256; 990863403284409, 1926155120637962, 21547\
        7904826051, -312354969153605, 5553303487479, -52652833704040; 1024240047156867, 94084502084\
        1032, -2044443654536491, -583365908854446, 351284916513542, 991816432228889], [1, 0, -10, 0\
        , 1; 483527164887943, -403230227828664, 92454798845091, -536955729135285, 169337183117384; \
        797375338449888, -851035622759535, 134394034451802, 1029336291168363, -321550174507354; 990\
        863403284409, 1926155120637962, 215477904826051, -312354969153605, 5553303487479; 102424004\
        7156867, 940845020841032, -2044443654536491, -583365908854446, 351284916513542])",
    );
}

#[test]
fn lll_reduce_and_transform_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_lll_reduce_and_transform(&a, lll_params_for_index(i));
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        verify_lll_reduce_and_transform(&(a * b), lll_params_for_index(i));
        i += 1;
    });
}
