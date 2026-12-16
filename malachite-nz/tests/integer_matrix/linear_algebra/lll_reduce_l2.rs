// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::linear_algebra::traits::{Determinant, HermiteNormalForm};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2::lll_l2_d;
use malachite_nz::test_util::generators::{integer_matrix_gen, integer_matrix_pair_gen_var_4};
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

// Whether or not it succeeds, the L^2 algorithm only applies unimodular row operations, so the
// lattice is unchanged and U A = B. Success does not guarantee that the result is reduced, which is
// why lll_reduce checks it.
fn verify_lll_l2_d(a: &IntegerMatrix, i: usize) {
    let p = lll_params_for_index(i);
    for heuristic in [false, true] {
        let mut b = a.clone();
        let mut u = IntegerMatrix::identity(a.height());
        let ok = lll_l2_d(&mut b, Some(&mut u), p, heuristic);
        assert!(b.is_valid());
        assert!(u.is_valid());
        assert_eq!(&u * a, b);
        assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        let mut c = a.clone();
        assert_eq!(lll_l2_d(&mut c, None, p, heuristic), ok);
        assert_eq!(c, b);
    }
}

#[test]
fn lll_l2_d_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_lll_l2_d(&a, i);
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        verify_lll_l2_d(&(a * b), i);
        i += 1;
    });
}
