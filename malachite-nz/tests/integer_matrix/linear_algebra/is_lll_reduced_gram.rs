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
    Gram, IsLllReduced, IsLllReducedGram, LllReduce,
};
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::is_lll_reduced_gram::{
    is_lll_reduced_gram_d, is_lll_reduced_gram_mpf,
};
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

// Checks the Gram matrix of `a` against `a` itself: it is the Gram matrix of a reduced basis
// exactly when `a` is reduced, and the floating-point certificates never accept it when it is not.
fn verify(a: &IntegerMatrix, p: LllParams) -> bool {
    let g = a.gram();
    let reduced = g.is_lll_reduced_gram(p);
    assert_eq!(reduced, a.is_lll_reduced(p));
    if is_lll_reduced_gram_d(&g, p) {
        assert!(reduced);
    }
    for prec in [64, 128, 256] {
        if is_lll_reduced_gram_mpf(&g, p, prec) {
            assert!(reduced);
        }
    }
    reduced
}

#[test]
fn test_is_lll_reduced_gram() {
    // Each row gives a basis; the test is applied to its Gram matrix.
    let test = |s, delta, eta, out: bool| {
        let a = IntegerMatrix::from_str(s).unwrap();
        assert_eq!(verify(&a, LllParams::new(delta, eta)), out);
    };
    test("[]_{0,0}", 0.99, 0.51, true);
    test("[]_{0,3}", 0.99, 0.51, true);
    test("[]_{2,0}", 0.99, 0.51, true);
    test("[0]", 0.99, 0.51, true);
    test("[5]", 0.99, 0.51, true);
    test("[-5]", 0.99, 0.51, true);
    test("[0, 0]", 0.99, 0.51, true);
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
    test("[1, 0; 0, 0]", 0.99, 0.51, false);
    test("[0, 0; 0, 0; 3, 4]", 0.99, 0.51, true);
    test("[2, 0; 1, 2]", 0.75, 0.5, true);
    test("[2, 0; 3, 2]", 0.75, 0.5, false);
    test("[2, 0, 0; 1, 1, 1]", 0.75, 0.5, true);
    test("[2, 0, 0; 1, 1, 1]", 0.99, 0.51, false);
}

#[test]
fn is_lll_reduced_gram_certificates() {
    // Reduced bases with large elements, whose Gram matrices the certificates accept.
    let p = LllParams::default();
    let mut seed = 1u64;
    for (d, bits) in [(3, 200), (5, 300), (8, 150)] {
        let mut elements = Vec::new();
        for _ in 0..d * d {
            let mut x = Integer::ZERO;
            for _ in 0..=bits / 64 {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                x = (x << 64u32) + Integer::from(seed >> 1);
            }
            elements.push(x);
        }
        let b = IntegerMatrix::from_owned_elements(d, d, elements).lll_reduce(p);
        let g = b.gram();
        assert!(g.is_lll_reduced_gram(p));
        assert!(is_lll_reduced_gram_mpf(&g, p, 128));
    }
}

#[test]
#[should_panic]
fn is_lll_reduced_gram_fail_1() {
    // The matrix is not square.
    IntegerMatrix::from_str("[1, 0]")
        .unwrap()
        .is_lll_reduced_gram(LllParams::default());
}

#[test]
#[should_panic]
fn is_lll_reduced_gram_fail_2() {
    // The matrix is not symmetric.
    IntegerMatrix::from_str("[1, 0; 1, 1]")
        .unwrap()
        .is_lll_reduced_gram(LllParams::default());
}

#[test]
fn is_lll_reduced_gram_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let reduced = verify(&a, p);
        assert!(verify(&(&a).lll_reduce(p), p));
        // Adding a zero vector at the start changes nothing.
        let mut elements = vec![Integer::ZERO; usize::try_from(a.width()).unwrap()];
        elements.extend(a.elements_ref().iter().cloned());
        let b = IntegerMatrix::from_owned_elements(a.height() + 1, a.width(), elements);
        assert_eq!(b.gram().is_lll_reduced_gram(p), reduced);
        i += 1;
    });
}
