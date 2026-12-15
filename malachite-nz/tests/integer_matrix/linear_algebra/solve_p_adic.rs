// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::Square;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::solve::solve_fflu;
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::integer_matrix_pair_gen_var_7;
use std::panic::catch_unwind;

fn format_result(r: &Option<(NaturalMatrix, Natural)>) -> String {
    r.as_ref()
        .map_or_else(|| "None".to_string(), |(x, m)| format!("Some(({x}, {m}))"))
}

// Checks the solution modulo M against the exact solution and the reconstruction bound, and returns
// it.
fn verify(a: &IntegerMatrix, b: &IntegerMatrix) -> Option<(NaturalMatrix, Natural)> {
    let result = a.solve_p_adic(b);
    let exact = solve_fflu(a, b);
    assert_eq!(result.is_some(), exact.is_some());
    if let (Some((x, m)), Some((x_exact, den))) = (&result, &exact) {
        assert_eq!(x.height(), a.width());
        assert_eq!(x.width(), b.width());
        // Every element of X is less than M.
        assert!(x.elements_ref().iter().all(|e| e < m));
        if a.height() != 0 && b.width() != 0 {
            // X den = X_exact modulo M, where A X_exact = den B.
            let m_integer = Integer::from(m);
            for (e, f) in x.elements_ref().iter().zip(x_exact.elements_ref()) {
                assert!((Integer::from(e) * den - f).divisible_by(&m_integer));
            }
            // M exceeds the bound that rational reconstruction needs.
            let (n_bound, d_bound) = a.solve_bounds(b);
            let bound = if n_bound < d_bound { d_bound } else { n_bound }.square() << 1u32;
            assert!(*m > bound);
        } else {
            assert_eq!(*m, 1u32);
        }
    }
    result
}

#[test]
fn test_solve_p_adic() {
    let test = |a, b, out| {
        let a = IntegerMatrix::from_str(a).unwrap();
        let b = IntegerMatrix::from_str(b).unwrap();
        assert_eq!(format_result(&verify(&a, &b)), out);
    };
    // - empty
    test("[]_{0,0}", "[]_{0,0}", "Some(([]_{0,0}, 1))");
    test("[]_{0,0}", "[]_{0,3}", "Some(([]_{0,3}, 1))");
    test("[1, 2; 3, 4]", "[]_{2,0}", "Some(([]_{2,0}, 1))");
    // - singular
    test("[0]", "[1]", "None");
    test("[1, 2; 2, 4]", "[1; 2]", "None");
    // - nonsingular
    test(
        "[2]",
        "[1]",
        "Some(([288230376151711810], 576460752303423619))",
    );
    test(
        "[2, 1; 1, 3]",
        "[1; 2]",
        "Some(([115292150460684724; 345876451382054172], 576460752303423619))",
    );
    test(
        "[1, 2; 3, 4]",
        "[5, 6; 7, 8]",
        "Some(([576460752303423616, 576460752303423615; 4, 5], 576460752303423619))",
    );
}

#[cfg(feature = "oracle")]
#[test]
fn oracle_rows_solve_p_adic_examples() {
    for (a, b) in [
        ("[2]", "[1]"),
        ("[2, 1; 1, 3]", "[1; 2]"),
        ("[1, 2; 3, 4]", "[5, 6; 7, 8]"),
        ("[1, 2; 2, 4]", "[1; 2]"),
    ] {
        let a = IntegerMatrix::from_str(a).unwrap();
        let b = IntegerMatrix::from_str(b).unwrap();
        malachite_base::oracle_row!(
            "flint",
            "fmpz_mat_solve_dixon",
            "{a}.solve_p_adic(&{b}) = {}",
            format_result(&a.solve_p_adic(&b))
        );
    }
}

#[test]
fn solve_p_adic_fail() {
    let a = IntegerMatrix::from_str("[1, 2]").unwrap();
    let b = IntegerMatrix::from_str("[1]").unwrap();
    assert_panic!(a.solve_p_adic(&b));
    let a = IntegerMatrix::from_str("[1, 2; 3, 4]").unwrap();
    let b = IntegerMatrix::from_str("[1]").unwrap();
    assert_panic!(a.solve_p_adic(&b));
}

#[test]
fn solve_p_adic_properties() {
    integer_matrix_pair_gen_var_7().test_properties(|(a, b)| {
        verify(&a, &b);
    });
}
