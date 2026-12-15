// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::Pow;
use malachite_base::num::basic::traits::One;
use malachite_base::num::linear_algebra::traits::{MinimalPolynomial, Rank, SimilarityTransform};
use malachite_base::polynomial::Polynomial;
use malachite_nz::test_util::generators::integer_matrix_gen_var_1;
use malachite_q::Rational;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::rational_polynomial::RationalPolynomial;
use malachite_q::test_util::generators::{
    rational_matrix_gen_var_2, rational_matrix_rational_pair_gen,
    rational_matrix_unsigned_rational_triple_gen_var_2,
};
use malachite_q::test_util::rational_matrix::linear_algebra::characteristic_polynomial::*;
use std::panic::catch_unwind;

// The dimension of the span of I, A, A^2, ..., A^n, which is the degree of the minimal polynomial.
fn power_span_dimension(a: &RationalMatrix) -> u64 {
    let n = a.height();
    let mut power = RationalMatrix::identity(n);
    let mut columns = Vec::new();
    for _ in 0..=n {
        columns.push(power.elements_ref().to_vec());
        power = &power * a;
    }
    let elements = (0..usize::try_from(n * n).unwrap())
        .flat_map(|i| columns.iter().map(move |c| c[i].clone()))
        .collect();
    RationalMatrix::from_owned_elements(n * n, n + 1, elements).rank()
}

// Checks that the minimal polynomial is the monic annihilator of least degree, and returns it.
fn verify(a: &RationalMatrix) -> RationalPolynomial {
    let p = a.minimal_polynomial();
    assert!(p.is_valid());
    assert_eq!(a.clone().minimal_polynomial(), p);
    assert_eq!(p.leading_coefficient(), Rational::ONE);
    let n = a.height();
    if n <= 6 {
        assert!(rational_polynomial_evaluate_at_matrix(&p, a).is_zero());
        assert_eq!(p.degree(), Some(power_span_dimension(a)));
    }
    p
}

#[test]
fn test_minimal_polynomial() {
    let test = |s, out| {
        let a = RationalMatrix::from_str(s).unwrap();
        assert_eq!(verify(&a).to_string(), out);
    };
    test("[]_{0,0}", "1");
    test("[1/2]", "x-1/2");
    test("[0, 0; 0, 0]", "x");
    test("[1/2, 0; 0, 1/2]", "x-1/2");
    // (x - 1/2)^2
    test("[1/2, 1; 0, 1/2]", "x^2-x+1/4");
    test("[0, 1/3; 3, 0]", "x^2-1");
    // (x - 1/2)(x - 1/3)
    test("[1/2, 0; 0, 1/3]", "x^2-5/6*x+1/6");
    test(
        "[1/2, 2, 0, 0; 3, 4, 0, 0; 0, 0, 1/2, 2; 0, 0, 3, 4]",
        "x^2-9/2*x-4",
    );
}

#[test]
fn minimal_polynomial_fail() {
    let a = RationalMatrix::from_str("[1/2, 2]").unwrap();
    assert_panic!(a.minimal_polynomial());
    let a = RationalMatrix::from_str("[1/2, 2]").unwrap();
    assert_panic!((&a).minimal_polynomial());
}

#[test]
fn minimal_polynomial_properties() {
    rational_matrix_gen_var_2().test_properties(|a| {
        let p = verify(&a);
        // A matrix and its transpose have the same minimal polynomial.
        assert_eq!(a.transpose().minimal_polynomial(), p);
    });

    rational_matrix_unsigned_rational_triple_gen_var_2().test_properties(|(a, r, d)| {
        // Similar matrices have the same minimal polynomial.
        assert_eq!(
            (&a).similarity_transform(r, d).minimal_polynomial(),
            a.minimal_polynomial()
        );
    });

    rational_matrix_rational_pair_gen().test_properties(|(a, c)| {
        if !a.is_square() || c == 0u32 {
            return;
        }
        // Scaling the matrix by a nonzero c multiplies the coefficient of x^(d - k) by c^k.
        let p = (&a).minimal_polynomial();
        let q = (&a * &c).minimal_polynomial();
        let d = p.degree().unwrap();
        assert_eq!(q.degree(), Some(d));
        for k in 0..=d {
            assert_eq!(q.coefficient(d - k), p.coefficient(d - k) * (&c).pow(k));
        }
    });

    integer_matrix_gen_var_1().test_properties(|a| {
        // The polynomial agrees with that of the IntegerMatrix.
        assert_eq!(
            RationalMatrix::from(&a).minimal_polynomial(),
            RationalPolynomial::from(a.minimal_polynomial())
        );
    });
}
