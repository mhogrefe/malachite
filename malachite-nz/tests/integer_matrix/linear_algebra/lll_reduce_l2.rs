// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Determinant, HermiteNormalForm, IsLllReducedWithRemoval,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2::{
    L2Strategy, lll_l2_d, lll_l2_d_with_packing, lll_l2_d_with_removal,
};
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{
    integer_matrix_gen, integer_matrix_gen_var_7, integer_matrix_pair_gen_var_4,
};
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_removal_bound_for_index,
};

#[test]
fn test_lll_l2_d_knapsack() {
    let test = |s, delta, eta, out_ok, out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let mut b = a.clone();
        let ok = lll_l2_d(&mut b, None, p, L2Strategy::Knapsack);
        assert!(b.is_valid());
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        assert_eq!(ok, out_ok);
        assert_eq!(b.to_string(), out);
    };
    // - no advance size reduction: too few rows
    test("[0, 1, 0; 0, 0, 1]", 0.75, 0.5, true, "[0, 1, 0; 0, 0, 1]");
    // - advance size reduction, which changes nothing
    test(
        "[0, 1, 0, 0, 0; 0, 0, 1, 0, 0; 0, 0, 0, 1, 0; 0, 0, 0, 0, 1]",
        0.999,
        0.999,
        true,
        "[0, 1, 0, 0, 0; 0, 0, 1, 0, 0; 0, 0, 0, 1, 0; 0, 0, 0, 0, 1]",
    );
    // - advance size reduction, which changes a later row
    test(
        "[0, 1, 0, 0, 0, 0; 0, 0, 1, 0, 0, 0; 1, 0, 0, 1, 0, 0; 0, 0, 0, 0, 1, 0; 2, 0, 0, 0, 0, 1\
        ]",
        0.999,
        0.999,
        true,
        "[0, 1, 0, 0, 0, 0; 0, 0, 1, 0, 0, 0; 0, 0, 0, 0, 1, 0; 1, 0, 0, 1, 0, 0; 1, 0, 0, -1, 0, 1\
        ]",
    );
    // - fast size reduction fails and the heuristic one succeeds
    test(
        "[72057594037927967, 1, 0; 1, 0, 1]",
        0.99,
        0.51,
        true,
        "[1, 0, 1; 36028797018963983, 1, -36028797018963984]",
    );
    // - fast advance size reduction fails and the heuristic one succeeds
    test(
        "[-25, 1, 0, 0, 0, 0; 107, 0, 1, 0, 0, 0; 0, 0, 0, 1, 0, 0; -89498, 0, 0, 0, 1, 0; 47345602\
        544805450464719234, 0, 0, 0, 0, 1]",
        0.999,
        0.999,
        true,
        "[0, 0, 0, 1, 0, 0; 7, 4, 1, 0, 0, 0; -4, 13, 3, 0, 0, 0; -4, -190, 792, 0, 1, 0; 591088258\
        7087898, 147772064677197466, -632464436818405058, 0, 529012169779192958260, 1]",
    );
    // - heuristic size reduction fails
    test(
        "[-144115188075859967, 1, 0, 0, 0; -356811944444135367522025002364483755174789120, 0, 1, 0\
        , 0; -11694822992542238204145312162232617850797213876231, 0, 0, 1, 0; -4398046642160, 0, 0\
        , 0, 1]",
        0.3,
        0.5,
        false,
        "[-4398046642160, 0, 0, 0, 1; 1623337669941, -7775746231631651, 7599820663422534, -23187240\
        9704, -1768; 1651780578308, -8197958696697623, -12859891907559890, 392358485443, -1865; -81\
        3816054427, 3887873115815825, -3799910331711267, 115936204852, 17268]",
    );
}

// Whether or not it succeeds, the L^2 algorithm only applies unimodular row operations, so the
// lattice is unchanged and U A = B. Success does not guarantee that the result is reduced, which is
// why lll_reduce checks it.
fn verify_lll_l2_d(a: &IntegerMatrix, i: usize) {
    let p = lll_params_for_index(i);
    for strategy in [L2Strategy::Plain, L2Strategy::Heuristic, L2Strategy::Knapsack] {
        let mut b = a.clone();
        let mut u = IntegerMatrix::identity(a.height());
        let ok = lll_l2_d(&mut b, Some(&mut u), p, strategy);
        assert!(b.is_valid());
        assert!(u.is_valid());
        assert_eq!(&u * a, b);
        assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        let mut c = a.clone();
        assert_eq!(lll_l2_d(&mut c, None, p, strategy), ok);
        assert_eq!(c, b);
        // Packing the rows does not change the result.
        let mut c = a.clone();
        let mut v = IntegerMatrix::identity(a.height());
        assert_eq!(
            lll_l2_d_with_packing(&mut c, Some(&mut v), p, strategy, false),
            ok
        );
        assert_eq!(c, b);
        assert_eq!(v, u);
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

    integer_matrix_gen_var_7().test_properties(|a| {
        verify_lll_l2_d(&a, i);
        i += 1;
    });
}

#[test]
fn test_lll_l2_d_with_removal() {
    let test = |s, delta, eta, strategy, bound, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let bound = Natural::from_str(bound).unwrap();
        let mut b = a.clone();
        let newd = lll_l2_d_with_removal(&mut b, None, p, strategy, &bound);
        assert!(b.is_valid());
        assert_eq!(a.hermite_normal_form(), (&b).hermite_normal_form());
        assert_eq!(format!("({b}, {newd:?})"), out);
    };
    // - the last row is removed early
    test(
        "[426922, 10; -75, 51]",
        0.99,
        0.51,
        L2Strategy::Plain,
        "0",
        "([-75, 51; 135022, 198502], Some(0))",
    );
    // - the last row is not removed early
    test(
        "[98, 1, -1; 1, 1, -1; 3, -2, 0]",
        0.99,
        0.51,
        L2Strategy::Plain,
        "0",
        "([1, 1, -1; 3, -2, 0; 11, 14, 26], Some(0))",
    );
    // - rows are removed at the end
    test(
        "[51, -3; -1, 1702]",
        0.99,
        0.51,
        L2Strategy::Plain,
        "0",
        "([51, -3; 101, 1696], Some(0))",
    );
    test(
        "[51, -3; -1, 1702]",
        0.99,
        0.51,
        L2Strategy::Heuristic,
        "4096",
        "([51, -3; 101, 1696], Some(1))",
    );
    test(
        "[51, -3; -1, 1702]",
        0.99,
        0.51,
        L2Strategy::Knapsack,
        "100000000",
        "([51, -3; 101, 1696], Some(2))",
    );
}

#[test]
fn lll_l2_d_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        for strategy in [L2Strategy::Plain, L2Strategy::Heuristic, L2Strategy::Knapsack] {
            let mut b = a.clone();
            let mut u = IntegerMatrix::identity(a.height());
            let newd = lll_l2_d_with_removal(&mut b, Some(&mut u), p, strategy, &bound);
            assert!(b.is_valid());
            assert_eq!(&u * &a, b);
            assert_eq!((&a).hermite_normal_form(), (&b).hermite_normal_form());
            if let Some(newd) = newd {
                assert!(u64::exact_from(newd) <= b.height());
                // The result is not necessarily reduced with removal, but if it is, the number of
                // rows kept can only be lowered.
                assert!(
                    (u64::exact_from(newd) + 1..=b.height())
                        .all(|k| !b.is_lll_reduced_with_removal(p, &bound, k))
                );
            }
        }
        i += 1;
    });
}
