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
    IsLllReduced, IsLllReducedWithRemoval, LllReduce, LllReduceWithRemoval,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{integer_matrix_gen, integer_matrix_gen_var_6};
use malachite_nz::test_util::integer_matrix::lll::{
    is_lll_reduced_with_removal_naive, lll_params_for_index, lll_removal_bound_for_index,
};

#[test]
fn test_is_lll_reduced_with_removal() {
    let test = |s, delta, eta, bound, newd, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let bound = Natural::from_str(bound).unwrap();
        let result = a.is_lll_reduced_with_removal(p, &bound, newd);
        assert_eq!(
            result,
            is_lll_reduced_with_removal_naive(&a, p, &bound, newd)
        );
        assert_eq!(result.to_string(), out);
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
fn is_lll_reduced_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        // At most one number of rows to keep satisfies the definition.
        let valid: Vec<u64> = (0..=a.height() + 1)
            .filter(|&newd| a.is_lll_reduced_with_removal(p, &bound, newd))
            .collect();
        assert!(valid.len() <= 1);
        let newd = valid
            .first()
            .copied()
            .unwrap_or(u64::exact_from(i) % (a.height() + 1));
        assert_eq!(
            a.is_lll_reduced_with_removal(p, &bound, newd),
            is_lll_reduced_with_removal_naive(&a, p, &bound, newd)
        );
        // A reduced basis is reduced with removal for some number of rows.
        let b = (&a).lll_reduce(p);
        assert!(b.is_lll_reduced(p));
        assert!((0..=b.height()).any(|newd| b.is_lll_reduced_with_removal(p, &bound, newd)));
        i += 1;
    });

    integer_matrix_gen_var_6().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let (b, newd) = (&a).lll_reduce_with_removal(p, &bound);
        assert!(b.is_lll_reduced_with_removal(p, &bound, newd));
        if newd != 0 {
            assert!(!b.is_lll_reduced_with_removal(p, &bound, newd - 1));
        }
        assert!(!b.is_lll_reduced_with_removal(p, &bound, newd + 1));
        // The kept rows are reduced.
        assert!(b.window(0..newd, 0..b.width()).is_lll_reduced(p));
        i += 1;
    });
}
