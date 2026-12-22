// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::linear_algebra::traits::ModSolveLowerTriangularRight;
use malachite_base::num::modular::traits::{ModIsReduced, ModMul};
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::natural_matrix_natural_matrix_natural_triple_gen_var_4;

// The lower triangular part of `a`, with ones on the diagonal if `unit_diagonal`; the ones are
// reduced modulo `m`.
fn triangular_part(a: &NaturalMatrix, m: &Natural, unit_diagonal: bool) -> NaturalMatrix {
    let n = a.height();
    let mut elements = Vec::new();
    for i in 0..n {
        for j in 0..n {
            elements.push(if i == j && unit_diagonal {
                if *m == 1u32 {
                    Natural::ZERO
                } else {
                    Natural::ONE
                }
            } else if j <= i {
                a.get(i, j).unwrap().clone()
            } else {
                Natural::ZERO
            });
        }
    }
    NaturalMatrix::from_owned_elements(n, n, elements)
}

fn test_helper(
    a: &NaturalMatrix,
    b: &NaturalMatrix,
    m: &Natural,
    unit_diagonal: bool,
) -> NaturalMatrix {
    let x = a.mod_solve_lower_triangular_right(b, m, unit_diagonal);
    assert!(x.is_valid());
    assert_eq!(
        a.clone()
            .mod_solve_lower_triangular_right(b.clone(), m.clone(), unit_diagonal),
        x
    );
    assert_eq!(
        a.clone()
            .mod_solve_lower_triangular_right(b.clone(), m, unit_diagonal),
        x
    );
    assert_eq!(
        a.clone()
            .mod_solve_lower_triangular_right(b, m.clone(), unit_diagonal),
        x
    );
    assert_eq!(
        a.clone()
            .mod_solve_lower_triangular_right(b, m, unit_diagonal),
        x
    );
    assert_eq!(
        a.mod_solve_lower_triangular_right(b.clone(), m.clone(), unit_diagonal),
        x
    );
    assert_eq!(
        a.mod_solve_lower_triangular_right(b.clone(), m, unit_diagonal),
        x
    );
    assert_eq!(
        a.mod_solve_lower_triangular_right(b, m.clone(), unit_diagonal),
        x
    );
    x
}

fn test(a: &str, b: &str, m: &str, unit_diagonal: bool, out: &str) {
    let a = NaturalMatrix::from_str(a).unwrap();
    let b = NaturalMatrix::from_str(b).unwrap();
    let m = Natural::from_str(m).unwrap();
    let x = test_helper(&a, &b, &m, unit_diagonal);
    assert_eq!(x.to_string(), out);
    assert_eq!(x.mod_mul(triangular_part(&a, &m, unit_diagonal), &m), b);
}

#[test]
fn test_mod_solve_lower_triangular_right() {
    test("[]_{0,0}", "[]_{3,0}", "7", false, "[]_{3,0}");
    test("[3]", "[1; 2]", "7", false, "[5; 3]");
    test("[3]", "[1; 2]", "7", true, "[1; 2]");
    test("[2, 9; 3, 4]", "[1, 2]", "11", false, "[8, 6]");
    test("[2, 9; 3, 4]", "[1, 2]", "11", true, "[6, 2]");
    test("[0]", "[0]", "1", false, "[0]");
    test(
        "[2, 0; 3, 4]",
        "[1, 18446744073709551616; 5, 6]",
        "1000000000000000000000000000057",
        false,
        "[499999999993082470972358918173, 4611686018427387904; 750000000000000000000000000043, 500\
        000000000000000000000000030]",
    );
    test(
        "[2, 0; 3, 4]",
        "[1, 18446744073709551616; 5, 6]",
        "1000000000000000000000000000057",
        true,
        "[999999999944659767778871345210, 18446744073709551616; 1000000000000000000000000000044, 6\
        ]",
    );
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_1() {
    // The modulus is zero.
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    a.mod_solve_lower_triangular_right(b, Natural::ZERO, false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_2() {
    // The triangular matrix is not square.
    let a = NaturalMatrix::from_str("[1, 0]").unwrap();
    let b = NaturalMatrix::from_str("[1, 0]").unwrap();
    a.mod_solve_lower_triangular_right(b, Natural::from(5u32), false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_3() {
    // The widths differ.
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    a.mod_solve_lower_triangular_right(b, Natural::from(5u32), false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_4() {
    // The triangular matrix is not reduced.
    let a = NaturalMatrix::from_str("[5]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    a.mod_solve_lower_triangular_right(b, Natural::from(5u32), false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_5() {
    // The right-hand side is not reduced.
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[5]").unwrap();
    a.mod_solve_lower_triangular_right(b, Natural::from(5u32), false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_6() {
    // A diagonal element is not invertible, with a modulus larger than a limb.
    let a = NaturalMatrix::from_str("[2]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    a.mod_solve_lower_triangular_right(
        b,
        Natural::from_str("100000000000000000000000000000").unwrap(),
        false,
    );
}

#[test]
fn mod_solve_lower_triangular_right_properties() {
    natural_matrix_natural_matrix_natural_triple_gen_var_4().test_properties(|(a, b, m)| {
        let b = b.transpose();
        for unit_diagonal in [false, true] {
            let x = test_helper(&a, &b, &m, unit_diagonal);
            assert!(x.mod_is_reduced(&m));
            assert_eq!((x.height(), x.width()), (b.height(), b.width()));
            assert_eq!((&x).mod_mul(triangular_part(&a, &m, unit_diagonal), &m), b);
            assert_eq!(
                triangular_part(&a, &m, unit_diagonal)
                    .mod_solve_lower_triangular_right(&b, &m, false),
                x
            );
        }
    });
}
