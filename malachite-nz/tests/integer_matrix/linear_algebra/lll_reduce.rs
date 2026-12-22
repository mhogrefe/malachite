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
use malachite_base::num::linear_algebra::traits::{
    HermiteNormalForm, IsLllReduced, LllReduce, LllReduceAssign, Rank,
};
use malachite_base::oracle_row;
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::{
    integer_matrix_gen, integer_matrix_gen_var_6, integer_matrix_gen_var_7,
    integer_matrix_pair_gen_var_4,
};
use malachite_nz::test_util::integer_matrix::lll::{is_lll_reduced_naive, lll_params_for_index};

// The number of leading zero rows.
fn leading_zero_rows(a: &IntegerMatrix) -> u64 {
    (0..a.height())
        .take_while(|&i| a.row_iter(i).all(|x| *x == 0u32))
        .fold(0, |n, _| n + 1)
}

// Checks what lll_reduce promises, and returns the result.
fn verify_lll_reduce(a: &IntegerMatrix, params: LllParams) -> IntegerMatrix {
    let b = a.lll_reduce(params);
    assert!(b.is_valid());
    assert_eq!(a.clone().lll_reduce(params), b);
    let mut c = a.clone();
    c.lll_reduce_assign(params);
    assert_eq!(c, b);
    assert_eq!((b.height(), b.width()), (a.height(), a.width()));
    assert_eq!(leading_zero_rows(&b), a.height() - a.rank());
    assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
    assert!(b.is_lll_reduced(params));
    assert!(is_lll_reduced_naive(&b, params));
    // Reducing a reduced matrix changes nothing.
    assert_eq!((&b).lll_reduce(params), b);
    b
}

#[test]
fn test_lll_reduce() {
    let test = |s, delta, eta, out| {
        oracle_row!(
            "flint",
            "fmpz_lll",
            "(&{s}).lll_reduce(LllParams::new({delta}, {eta})) = {out}"
        );
        let a = IntegerMatrix::from_str(s).unwrap();
        let b = verify_lll_reduce(&a, LllParams::new(delta, eta));
        assert_eq!(b.to_string(), out);
    };
    test("[]_{0,0}", 0.99, 0.51, "[]_{0,0}");
    test("[]_{0,3}", 0.99, 0.51, "[]_{0,3}");
    test("[]_{2,0}", 0.99, 0.51, "[]_{2,0}");
    test("[0]", 0.99, 0.51, "[0]");
    test("[5]", 0.99, 0.51, "[5]");
    test("[-5]", 0.99, 0.51, "[-5]");
    test("[0, 0]", 0.99, 0.51, "[0, 0]");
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
        "[0, 1, 0; 1, 0, 1; -1, 0, 2]",
    );
    test("[2, 4; 3, 6; 1, 1]", 0.99, 0.51, "[0, 0; 0, -1; 1, 0]");
    test("[1, 2; 2, 4]", 0.99, 0.51, "[0, 0; 1, 2]");
    test("[0, 0; 1, 2; 2, 4]", 0.99, 0.51, "[0, 0; 0, 0; 1, 2]");
    test("[0, 0; 3, 4]", 0.99, 0.51, "[0, 0; 3, 4]");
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
        "[-88, 171, 229, 314; 269, 312, -142, 186; -76, 338, 317, -172; 519, -299, 470, -73]",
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
    // - eta = 1/2: the floating-point reduction uses a larger eta
    test(
        "[4, 1, 0, 0; 7, 0, 1, 0; 2, 0, 0, 1]",
        0.3,
        0.5,
        "[-1, -2, 1, 0; -1, 1, -1, 1; 2, 0, 0, 1]",
    );
    test(
        "[4, 1, 0, 0; 7, 0, 1, 0; 2, 0, 0, 1]",
        0.75,
        0.5,
        "[-1, 1, -1, 1; -1, -2, 1, 0; 2, 0, 0, 1]",
    );
    // - eta = 1/2, and delta is too close to 1/4 for a larger eta
    test(
        "[4, 1, 0, 0; 7, 0, 1, 0; 2, 0, 0, 1]",
        0.2500000000009095,
        0.5,
        "[-1, -2, 1, 0; -1, 1, -1, 1; 2, 0, 0, 1]",
    );
    // - eta = 1/2, and the exact size reduction changes the floating-point result
    test(
        "[68702699520, -2100224; 0, -4195327]",
        0.3,
        0.5,
        "[0, -4195327; 68702699520, 2095103]",
    );
    // - eta = 1/2, and the exact size reduction of the floating-point result breaks Lovász's
    //   condition, so the reduction is finished exactly
    test("[1000, 0; 504, 861]", 0.99, 0.5, "[-496, 861; 504, 861]");
    // - elements of more than 250 bits, reduced by ULLL
    test(
        "[20859580312218865646897778306815225303422708886741152208540651887199299480215273267990894\
        89, 1, 0, 0, 0; 252101299203696149463780498047987153938497703214383303029520245690251725421\
        6025927898613127, 0, 1, 0, 0; 3041238279190178169214582107428975884275991504643695372167032\
        640660128396205466553647212513, 0, 0, 1, 0; 22193458553087219574259160709464880093647369294\
        94088578224426126335195719409971041277832823, 0, 0, 0, 1]",
        0.99,
        0.51,
        "[0, -2401, 2408, -350, 1; 0, 13034, 11967, -18900, 55; 64826897935205588901965579554011491\
        034746, 26661087777959044995039508391046848187325, 3222041196432310001646943964374179042669\
        2, 38454645604562711425244483576881603726219, -114354293613408807732981763318187549255670; \
        372563647942900420149149579873897297574977, -28501819596797355023069158784264064633269, -34\
        444970017345958650251424530017943769927, -41109626914252095799024824442179618353064, 122249\
        529870385489757691472502322989570073]",
    );
    test(
        "[20859580312218865646897778306815225303422708886741152208540651887199299480215273267990894\
        89, 1, 0, 0, 0; 252101299203696149463780498047987153938497703214383303029520245690251725421\
        6025927898613127, 0, 1, 0, 0; 3041238279190178169214582107428975884275991504643695372167032\
        640660128396205466553647212513, 0, 0, 1, 0; 22193458553087219574259160709464880093647369294\
        94088578224426126335195719409971041277832823, 0, 0, 0, 1]",
        0.75,
        0.5,
        "[0, -2401, 2408, -350, 1; 0, 13034, 11967, -18900, 55; 64826897935205588901965579554011491\
        034746, 26661087777959044995039508391046848187325, 3222041196432310001646943964374179042669\
        2, 38454645604562711425244483576881603726219, -114354293613408807732981763318187549255670; \
        372563647942900420149149579873897297574977, -28501819596797355023069158784264064633269, -34\
        444970017345958650251424530017943769927, -41109626914252095799024824442179618353064, 122249\
        529870385489757691472502322989570073]",
    );
}

#[test]
fn lll_reduce_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_lll_reduce(&a, lll_params_for_index(i));
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        verify_lll_reduce(&(a * b), lll_params_for_index(i));
        i += 1;
    });

    integer_matrix_gen_var_6().test_properties(|a| {
        let p = lll_params_for_index(i);
        let mut b = a.clone();
        b.lll_reduce_original_assign(p);
        // Both are reduced bases of the same lattice, though not necessarily the same basis.
        let c = (&a).lll_reduce(p);
        assert!(b.is_lll_reduced(p));
        assert_eq!(c.hermite_normal_form(), b.hermite_normal_form());
        i += 1;
    });

    // Elements of more than 250 bits, which are reduced by ULLL.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 512);
    config.insert("mean_dimension_n", 6);
    integer_matrix_gen_var_7().test_properties_with_config(&config, |a| {
        verify_lll_reduce(&a, lll_params_for_index(i));
        i += 1;
    });
}
