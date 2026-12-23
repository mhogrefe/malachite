// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::One;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Gram, IsLllReducedGramWithRemoval, IsLllReducedWithRemoval, LllReduceWithRemoval,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::is_lll_reduced_gram_with_removal::*;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{integer_matrix_gen, integer_matrix_gen_var_6};
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_removal_bound_for_index,
};

// Checks the Gram matrix of `a` against `a` itself, with removal, for every number of vectors to
// keep: the exact answers agree, and the floating-point certificates are sound.
fn verify(a: &IntegerMatrix, p: LllParams, bound: &Natural) {
    let g = a.gram();
    let exact = (0..=a.height()).find(|&newd| a.is_lll_reduced_with_removal(p, bound, newd));
    for newd in 0..=a.height() + 1 {
        let reduced = g.is_lll_reduced_gram_with_removal(p, bound, newd);
        assert_eq!(reduced, a.is_lll_reduced_with_removal(p, bound, newd));
        if let Some(kept) = is_lll_reduced_gram_exact_with_removal(&g, p, bound, newd) {
            assert_eq!(Some(kept), exact);
        }
        if let Some(kept) = is_lll_reduced_gram_d_with_removal(&g, p, bound, newd) {
            assert_eq!(Some(kept), exact);
        }
        if let Some(kept) = is_lll_reduced_gram_mpf_with_removal(&g, p, 128, bound, newd) {
            assert_eq!(Some(kept), exact);
        }
    }
}

#[test]
fn test_is_lll_reduced_gram_with_removal() {
    // Each row gives a basis; the test is applied to its Gram matrix.
    let test = |s, delta, eta, bound, newd, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let bound = Natural::from_str(bound).unwrap();
        verify(&a, p, &bound);
        assert_eq!(
            a.gram()
                .is_lll_reduced_gram_with_removal(p, &bound, newd)
                .to_string(),
            out
        );
    };
    test("[]_{0,0}", 0.99, 0.51, "0", 0, "true");
    test("[]_{0,0}", 0.99, 0.51, "0", 1, "false");
    test("[]_{2,0}", 0.99, 0.51, "0", 2, "true");
    test("[]_{2,0}", 0.99, 0.51, "0", 1, "false");
    test("[0, 0; 3, 4]", 0.99, 0.51, "0", 1, "true");
    // - a zero row cannot be removed
    test("[0, 0; 3, 4]", 0.99, 0.51, "0", 0, "false");
    test("[0, 0; 3, 4]", 0.99, 0.51, "25", 2, "true");
    // - the bound is strict
    test("[0, 0; 3, 4]", 0.99, 0.51, "25", 1, "false");
    test("[0, 0; 3, 4]", 0.99, 0.51, "24", 1, "true");
    // - not minimal
    test("[0, 0; 3, 4]", 0.99, 0.51, "24", 2, "false");
    test("[1, 0; 0, 1]", 0.99, 0.51, "0", 0, "true");
    test("[1, 0; 0, 1]", 0.99, 0.51, "1", 2, "true");
    // - |mu| > eta among the kept rows
    test("[2, 0; 3, 2]", 0.75, 0.5, "4", 2, "false");
    // - |mu| > eta, but the row is removed
    test("[1, 0; 3, 2]", 0.75, 0.5, "2", 1, "true");
    // - Lovász's condition fails among the kept rows
    test("[2, 0, 0; 1, 1, 1]", 0.99, 0.51, "2", 2, "false");
    // - a linearly dependent row among the kept rows
    test("[1, 2; 2, 4]", 0.99, 0.51, "100", 2, "false");
    // - a linearly dependent row among the removed rows
    test("[1, 2; 2, 4]", 0.99, 0.51, "1", 1, "false");
    test("[1, 1, 1; -1, 0, 2; 3, 5, 6]", 0.99, 0.51, "0", 0, "true");
}

#[test]
#[should_panic]
fn is_lll_reduced_gram_with_removal_fail() {
    // The matrix is not symmetric.
    IntegerMatrix::from_str("[1, 0; 1, 1]")
        .unwrap()
        .is_lll_reduced_gram_with_removal(LllParams::default(), &Natural::ONE, 1);
}

#[test]
fn is_lll_reduced_gram_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        verify(&a, p, &lll_removal_bound_for_index(i, &a));
        i += 1;
    });

    integer_matrix_gen_var_6().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let (b, newd) = (&a).lll_reduce_with_removal(p, &bound);
        verify(&b, p, &bound);
        assert!(b.gram().is_lll_reduced_gram_with_removal(p, &bound, newd));
        i += 1;
    });
}
