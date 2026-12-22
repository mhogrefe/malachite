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
use malachite_base::num::linear_algebra::traits::{
    Determinant, HermiteNormalForm, IsLllReducedWithRemoval, LllReduceWithRemoval,
    LllReduceWithRemovalAndTransform, LllReduceWithRemovalAssign, Rank,
};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{
    integer_matrix_gen, integer_matrix_gen_var_6, integer_matrix_gen_var_7,
    integer_matrix_pair_gen_var_4,
};
use malachite_nz::test_util::integer_matrix::lll::{
    is_lll_reduced_with_removal_naive, lll_params_for_index, lll_removal_bound_for_index,
};

// Checks what lll_reduce_with_removal promises, and returns the result.
fn verify_lll_reduce_with_removal(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    all_forms: bool,
) -> (IntegerMatrix, u64) {
    let (b, u, newd) = a.lll_reduce_with_removal_and_transform(params, bound);
    assert!(b.is_valid());
    if all_forms {
        // The forms by value, by reference, and in place agree.
        assert_eq!(a.lll_reduce_with_removal(params, bound), (b.clone(), newd));
        assert_eq!(
            a.clone().lll_reduce_with_removal(params, bound),
            (b.clone(), newd)
        );
        let mut c = a.clone();
        assert_eq!(c.lll_reduce_with_removal_assign(params, bound), newd);
        assert_eq!(c, b);
        assert_eq!(
            a.clone()
                .lll_reduce_with_removal_and_transform(params, bound),
            (b.clone(), u.clone(), newd)
        );
    }
    assert_eq!(&u * a, b);
    let det = u.determinant();
    assert!(det == 1u32 || det == -1i32);
    assert_eq!((b.height(), b.width()), (a.height(), a.width()));
    assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
    assert!(b.is_lll_reduced_with_removal(params, bound, newd));
    // With a bound of 0, every row after the zero rows is removed.
    if *bound == 0u32 {
        assert_eq!(newd, a.height() - a.rank());
    }
    (b, newd)
}

#[test]
fn test_lll_reduce_with_removal() {
    let test = |s, delta, eta, bound, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let bound = Natural::from_str(bound).unwrap();
        let p = LllParams::new(delta, eta);
        let (b, newd) = verify_lll_reduce_with_removal(&a, p, &bound, true);
        assert!(is_lll_reduced_with_removal_naive(&b, p, &bound, newd));
        assert_eq!(format!("({b}, {newd})"), out);
    };
    test("[]_{0,0}", 0.99, 0.51, "0", "([]_{0,0}, 0)");
    test("[]_{2,0}", 0.99, 0.51, "0", "([]_{2,0}, 2)");
    test("[0, 0]", 0.99, 0.51, "0", "([0, 0], 1)");
    test("[5]", 0.99, 0.51, "0", "([5], 0)");
    test("[5]", 0.99, 0.51, "24", "([5], 0)");
    test("[5]", 0.99, 0.51, "25", "([5], 1)");
    test("[1, 0; 0, 1]", 0.99, 0.51, "0", "([1, 0; 0, 1], 0)");
    test("[1, 0; 0, 1]", 0.99, 0.51, "1", "([1, 0; 0, 1], 2)");
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.99,
        0.51,
        "1",
        "([0, 1, 0; 1, 0, 1; -1, 0, 2], 1)",
    );
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.99,
        0.51,
        "2",
        "([0, 1, 0; 1, 0, 1; -1, 0, 2], 2)",
    );
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.99,
        0.51,
        "4",
        "([0, 1, 0; 1, 0, 1; -1, 0, 2], 2)",
    );
    test(
        "[1, 1, 1; -1, 0, 2; 3, 5, 6]",
        0.75,
        0.5,
        "1",
        "([0, 1, 0; 1, 0, 1; -1, 0, 2], 1)",
    );
    // - linearly dependent rows
    test(
        "[1, 2; 2, 4; 3, 7]",
        0.99,
        0.51,
        "0",
        "([0, 0; 0, 1; 1, 0], 1)",
    );
    test(
        "[1, 2; 2, 4; 3, 7]",
        0.99,
        0.51,
        "1",
        "([0, 0; 0, 1; 1, 0], 3)",
    );
    // - eta = 1/2, and the exact size reduction of the floating-point result breaks Lovász's
    //   condition among the kept rows, so the reduction is finished exactly
    test(
        "[1000, 0; 504, 861]",
        0.99,
        0.5,
        "800000",
        "([-496, 861; 504, 861], 2)",
    );
    // - eta = 1/2, and the exact size reduction of the floating-point result would break Lovász's
    //   condition, but no rows are kept
    test(
        "[1000, 0; 504, 861]",
        0.99,
        0.5,
        "0",
        "([1000, 0; -496, 861], 0)",
    );
    test(
        "[1, 0, 0, 0, 0, 1606938044258990275541962092341162602522202993782792835301376; 0, 1, 0, 0\
        , 0, 5055851913356297305383607878687208053164967976338811155657377; 0, 0, 1, 0, 0, 15907046\
        734695866082992627950332441003511671887866875700282319; 0, 0, 0, 1, 0, 50047774372375397580\
        735786714084167110443875739135769222773587; 0, 0, 0, 0, 1, 15746352930269967055438431741098\
        3247432594515884885964167521792]",
        0.99,
        0.51,
        "1000000000000000000000000000000",
        "([1, 0, -10, 0, 1, -22; 483527164887943, -403230227828664, 92454798845091, -5369557291352\
        85, 169337183117384, -12349256383898; 797375338449888, -851035622759535, 134394034451802, \
        1029336291168363, -321550174507354, -39459780935256; 990863403284409, 1926155120637962, 21\
        5477904826051, -312354969153605, 5553303487479, -52652833704040; 1024240047156867, 9408450\
        20841032, -2044443654536491, -583365908854446, 351284916513542, 991816432228889], 2)",
    );
    // - elements of more than 250 bits, reduced by ULLL
    test(
        "[20859580312218865646897778306815225303422708886741152208540651887199299480215273267990894\
        89, 1, 0, 0, 0; 252101299203696149463780498047987153938497703214383303029520245690251725421\
        6025927898613127, 0, 1, 0, 0; 3041238279190178169214582107428975884275991504643695372167032\
        640660128396205466553647212513, 0, 0, 1, 0; 22193458553087219574259160709464880093647369294\
        94088578224426126335195719409971041277832823, 0, 0, 0, 1]",
        0.99,
        0.51,
        "1000000000",
        "([0, -2401, 2408, -350, 1; 0, 13034, 11967, -18900, 55; 437390545878106009051115159427908\
        788609723, -1840731818838310028029650393217216432910, -22245580530228586337819848862761533\
        31268, -2654981309689384373780340865298014645745, 7895236256976682024709709184135440314458\
        ; 64826897935205588901965579554011491034746, 26661087777959044995039508391046848187325, 32\
        220411964323100016469439643741790426692, 38454645604562711425244483576881603726219, -11435\
        4293613408807732981763318187549255670], 2)",
    );
}

#[test]
fn lll_reduce_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let (b, newd) = verify_lll_reduce_with_removal(&a, p, &bound, true);
        assert!(is_lll_reduced_with_removal_naive(&b, p, &bound, newd));
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        let a = a * b;
        let bound = lll_removal_bound_for_index(i, &a);
        verify_lll_reduce_with_removal(&a, lll_params_for_index(i), &bound, false);
        i += 1;
    });

    integer_matrix_gen_var_6().test_properties(|a| {
        let p = lll_params_for_index(i);
        verify_lll_reduce_with_removal(&a, p, &Natural::ZERO, false);
        let bound = lll_removal_bound_for_index(i, &a);
        verify_lll_reduce_with_removal(&a, p, &bound, false);
        i += 1;
    });

    // Elements of more than 250 bits, which are reduced by ULLL.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 512);
    config.insert("mean_dimension_n", 6);
    integer_matrix_gen_var_7().test_properties_with_config(&config, |a| {
        let bound = lll_removal_bound_for_index(i, &a);
        verify_lll_reduce_with_removal(&a, lll_params_for_index(i), &bound, false);
        i += 1;
    });
}
