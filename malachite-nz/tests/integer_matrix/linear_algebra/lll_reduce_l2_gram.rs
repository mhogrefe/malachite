// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Determinant, Gram, IsLllReducedGram, IsLllReducedGramWithRemoval,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2_gram::lll_l2_gram_d;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_removal_bound_for_index,
};

// Runs the algorithm on the Gram matrix of `a`, tracking the transform, and checks that the output
// is the Gram matrix of the transformed basis and that the transform is unimodular. Returns whether
// the algorithm succeeded and the result is reduced.
fn verify(
    a: &IntegerMatrix,
    p: LllParams,
    bound: Option<&malachite_nz::natural::Natural>,
) -> (bool, bool) {
    let g = a.gram();
    let d = g.height();
    let mut h = g.clone();
    let mut u = IntegerMatrix::identity(d);
    let result = lll_l2_gram_d(&mut h, Some(&mut u), p, bound);
    assert!(h.is_valid());
    assert_eq!((&u).determinant().abs(), 1u32);
    // As in FLINT, a failed reduction may leave the Gram matrix inconsistent with the transform:
    // when a vector is wrongly taken to be zero, its scalar products with the vectors that are
    // later size-reduced are not updated.
    let Some(newd) = result else {
        return (false, false);
    };
    // The output is U G U^T.
    assert_eq!(h, (&u * &g) * u.transpose());
    let reduced = match bound {
        None => h.is_lll_reduced_gram(p),
        Some(bound) => h.is_lll_reduced_gram_with_removal(
            p,
            bound,
            malachite_base::num::conversion::traits::ExactFrom::exact_from(newd),
        ),
    };
    (true, reduced)
}

#[test]
fn lll_l2_gram_d_properties() {
    let mut i = 0;
    let mut successes = 0;
    let mut reduced = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let (ok, red) = verify(&a, p, None);
        successes += usize::from(ok);
        reduced += usize::from(red);
        let bound = lll_removal_bound_for_index(i, &a);
        verify(&a, p, Some(&bound));
        i += 1;
    });
    println!("GRAMD successes {successes} reduced {reduced} of {i}");
    assert!(reduced * 10 >= i * 9);
}

