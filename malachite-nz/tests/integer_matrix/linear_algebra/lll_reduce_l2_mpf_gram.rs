// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Determinant, Gram, IsLllReducedGram, IsLllReducedGramWithRemoval,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2_mpf_gram::lll_l2_mpf_gram;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_removal_bound_for_index,
};
use std::str::FromStr;

#[test]
fn test_lll_l2_mpf_gram() {
    let test = |s, delta, eta, prec, bound: Option<&str>, out_result: Option<usize>, out| {
        let g = IntegerMatrix::from_str(s).unwrap();
        let bound = bound.map(|b| Natural::from_str(b).unwrap());
        let p = LllParams::new(delta, eta);
        let mut h = g.clone();
        let mut u = IntegerMatrix::identity(g.height());
        let result = lll_l2_mpf_gram(&mut h, Some(&mut u), p, prec, bound.as_ref());
        assert!(h.is_valid());
        assert_eq!(result, out_result);
        assert_eq!(h.to_string(), out);
        if result.is_some() {
            assert_eq!(h, (&u * &g) * u.transpose());
        }
    };
    // d == 0
    test("[]_{0,0}", 0.99, 0.51, 64, None, Some(0), "[]_{0,0}");
    // - leading zero vectors
    // - all vectors are zero
    test("[0]", 0.99, 0.51, 64, None, Some(1), "[0]");
    // Lovász's condition holds
    test(
        "[1, 0; 0, 1]",
        0.99,
        0.51,
        64,
        None,
        Some(2),
        "[1, 0; 0, 1]",
    );
    // - Lovász's condition fails
    // - r_kk <= 0 after the insertion: a zero vector is moved to the front
    test(
        "[1, 0; 0, 0]",
        0.99,
        0.51,
        64,
        None,
        Some(2),
        "[0, 0; 0, 1]",
    );
    // X = 1
    test(
        "[1, 1; 1, 1]",
        0.99,
        0.51,
        64,
        None,
        Some(2),
        "[0, 0; 0, 1]",
    );
    // X = -1
    test(
        "[1, -1; -1, 1]",
        0.99,
        0.51,
        64,
        None,
        Some(2),
        "[0, 0; 0, 1]",
    );
    // |X| >= 2
    test(
        "[1, 2; 2, 4]",
        0.99,
        0.51,
        64,
        None,
        Some(2),
        "[0, 0; 0, 1]",
    );
    // size reduction stops converging after 20 rounds, and the run fails
    test(
        "[1017454376626243383839804782895860029899278519988930393604352188279284297802999642826874\
        632121194289245868581798562694761160414481659242801614545436189645159078020496405735599997\
        58043673193234079408526253738336035909349377737293996490754, 41305832370265692249858874440\
        331122822778221239444362053469348170541141142127369928355571042425061858747796358488232325\
        121; 4130583237026569224985887444033112282277822123944436205346934817054114114212736992835\
        5571042425061858747796358488232325121, 280376555593729]",
        0.99,
        0.51,
        16,
        None,
        None,
        "[280376555593729, 41305832370265692249858874440331122822778221239444362053469348170541141\
        142127369928355571042425061858747796358488232325121; 87232980680111, 101745431577337413492\
        996724883994201548911112527215492512918987847441380489787988670503256914104884985643462829\
        633572743988066303269768796359793907308021256424335515920608474905236245265457547456553232\
        158154343718434358429311436679904674]",
    );
    // a vector is removed at the end
    test("[2]", 0.99, 0.51, 64, Some("0"), Some(0), "[2]");
    // - the last vector is removed early
    // - kappa >= d after the removal
    test(
        "[3, 0; 0, 2]",
        0.99,
        0.51,
        64,
        Some("1"),
        Some(1),
        "[3, 0; 0, 2]",
    );
}

#[test]
#[should_panic]
fn lll_l2_mpf_gram_fail() {
    let mut g = IntegerMatrix::from_str("[1, 0; 0, 1]").unwrap();
    let mut u = IntegerMatrix::identity(3);
    lll_l2_mpf_gram(&mut g, Some(&mut u), LllParams::new(0.99, 0.51), 64, None);
}

// Runs the algorithm with precision `prec` on the Gram matrix of `a`, tracking the transform, and
// checks that the transform is unimodular and, if the algorithm succeeded, that the output is the
// Gram matrix of the transformed basis. Returns whether the algorithm succeeded and the result is
// reduced.
fn verify(a: &IntegerMatrix, p: LllParams, prec: u64, bound: Option<&Natural>) -> (bool, bool) {
    let g = a.gram();
    let d = g.height();
    let mut h = g.clone();
    let mut u = IntegerMatrix::identity(d);
    let result = lll_l2_mpf_gram(&mut h, Some(&mut u), p, prec, bound);
    assert!(h.is_valid());
    assert_eq!((&u).determinant().abs(), 1u32);
    // As in FLINT, a failed reduction may leave the Gram matrix inconsistent with the transform.
    let Some(newd) = result else {
        return (false, false);
    };
    assert_eq!(h, (&u * &g) * u.transpose());
    let reduced = bound.map_or_else(
        || h.is_lll_reduced_gram(p),
        |bound| h.is_lll_reduced_gram_with_removal(p, bound, u64::exact_from(newd)),
    );
    (true, reduced)
}

#[test]
fn lll_l2_mpf_gram_properties() {
    for prec in [64, 128] {
        let mut i = 0;
        let mut successes = 0;
        let mut reduced = 0;
        integer_matrix_gen().test_properties(|a| {
            let p = lll_params_for_index(i);
            let (ok, red) = verify(&a, p, prec, None);
            successes += usize::from(ok);
            reduced += usize::from(red);
            let bound = lll_removal_bound_for_index(i, &a);
            verify(&a, p, prec, Some(&bound));
            i += 1;
        });
        assert!(reduced * 10 >= i * 9);
    }
}
