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
    Determinant, Gram, LllReduceGram, LllReduceGramAndTransform,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::{integer_matrix_gen, integer_matrix_pair_gen_var_4};
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

// Checks what lll_reduce_gram_and_transform promises for the Gram matrix `g`.
fn verify_lll_reduce_gram_and_transform(g: &IntegerMatrix, params: LllParams) -> String {
    let (h, u) = g.lll_reduce_gram_and_transform(params);
    assert!(h.is_valid());
    assert!(u.is_valid());
    assert_eq!(
        g.clone().lll_reduce_gram_and_transform(params),
        (h.clone(), u.clone())
    );
    assert_eq!(g.lll_reduce_gram(params), h);
    assert_eq!((u.height(), u.width()), (g.height(), g.height()));
    assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);
    assert_eq!((&u * g) * u.transpose(), h);
    format!("({h}, {u})")
}

#[test]
fn test_lll_reduce_gram_and_transform() {
    let test = |s, delta, eta, out| {
        let g = IntegerMatrix::from_str(s).unwrap();
        assert_eq!(
            verify_lll_reduce_gram_and_transform(&g, LllParams::new(delta, eta)),
            out
        );
    };
    test("[]_{0,0}", 0.99, 0.51, "([]_{0,0}, []_{0,0})");
    test("[0]", 0.99, 0.51, "([0], [1])");
    test("[1, 0; 0, 1]", 0.99, 0.51, "([1, 0; 0, 1], [1, 0; 0, 1])");
    test(
        "[3, 1, 14; 1, 5, 9; 14, 9, 70]",
        0.99,
        0.51,
        "([1, 0, 0; 0, 2, 1; 0, 1, 5], [-4, -1, 1; 5, 1, -1; 0, 1, 0])",
    );
    test(
        "[20, 30, 6; 30, 45, 9; 6, 9, 2]",
        0.99,
        0.51,
        "([0, 0, 0; 0, 1, 0; 0, 0, 1], [3, -2, 0; 1, -1, 1; 1, -1, 2])",
    );
}

#[test]
fn lll_reduce_gram_and_transform_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_lll_reduce_gram_and_transform(&a.gram(), lll_params_for_index(i));
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        verify_lll_reduce_gram_and_transform(&(a * b).gram(), lll_params_for_index(i));
        i += 1;
    });
}
