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
use malachite_base::num::linear_algebra::traits::{
    CharacteristicPolynomial, MinimalPolynomial, SimilarityTransform,
};
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::polynomial::Polynomial;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::test_util::generators::{
    integer_matrix_gen_var_1, integer_matrix_integer_pair_gen,
    integer_matrix_unsigned_integer_triple_gen_var_1,
};
use malachite_nz::test_util::integer_matrix::linear_algebra::characteristic_polynomial::*;
use malachite_nz::test_util::integer_matrix::linear_algebra::minimal_polynomial::*;
use std::panic::catch_unwind;

// Checks the minimal polynomial against its definition and the naive algorithm, and returns it.
fn verify(a: &IntegerMatrix) -> IntegerPolynomial {
    let p = a.minimal_polynomial();
    assert!(p.is_valid());
    assert_eq!(a.clone().minimal_polynomial(), p);
    let n = a.height();
    // It is monic, of degree at most n, and it divides the characteristic polynomial.
    assert_eq!(*p.leading_coefficient(), 1u32);
    assert!(p.degree().unwrap() <= n);
    assert!(a.characteristic_polynomial().divisible_by(&p));
    if n <= 8 {
        // It annihilates the matrix.
        assert!(integer_polynomial_evaluate_at_matrix(&p, a).is_zero());
    }
    if n <= 6 {
        assert_eq!(integer_matrix_minimal_polynomial_naive(a), p);
    }
    p
}

#[test]
fn test_minimal_polynomial() {
    let test = |s, out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        assert_eq!(verify(&a).to_string(), out);
    };
    test("[]_{0,0}", "1");
    test("[5]", "x-5");
    test("[0, 0; 0, 0]", "x");
    test("[3, 0; 0, 3]", "x-3");
    test("[1, 0; 0, 2]", "x^2-3*x+2");
    // A Jordan block
    test("[2, 1; 0, 2]", "x^2-4*x+4");
    test("[0, 1; 0, 0]", "x^2");
    test("[0, -1; 1, 0]", "x^2+1");
    test("[1, 0, 0; 0, 1, 0; 0, 0, 2]", "x^2-3*x+2");
    // A cyclic permutation
    test("[0, 1, 0; 0, 0, 1; 1, 0, 0]", "x^3-1");
    // Two copies of the same block
    test(
        "[1, 2, 0, 0; 3, 4, 0, 0; 0, 0, 1, 2; 0, 0, 3, 4]",
        "x^2-5*x-2",
    );
    // FLINT 3.6.0 and 3.7.0-dev return x^2+3985729650688*x, since their coefficient bound is too
    // small.
    test(
        "[1267650600228229401496703205376, 0; 0, 0]",
        "x^2-1267650600228229401496703205376*x",
    );
    // The first prime used, the least prime above 2^63, divides the last element, so the minimal
    // polynomial modulo it has degree 1, and the result from it is discarded when the second prime
    // gives degree 2. FLINT 3.6.0 and 3.7.0-dev return a polynomial that is not monic, since they
    // never record the degree from the first prime.
    test(
        "[0, 0; 0, 9223372036854775837]",
        "x^2-9223372036854775837*x",
    );
    // The second prime divides the last element, and its result is skipped.
    test(
        "[0, 0; 0, 9223372036854775907]",
        "x^2-9223372036854775907*x",
    );
    // The first two primes divide the last element, so the polynomial x from them stabilizes, but
    // it does not annihilate the second basis vector, and the third prime gives degree 2.
    test(
        "[0, 0; 0, 85070591730234617046435272575353359159]",
        "x^2-85070591730234617046435272575353359159*x",
    );
}

#[cfg(feature = "oracle")]
#[test]
fn oracle_rows_minimal_polynomial_examples() {
    for s in [
        "[]_{0,0}",
        "[3, 0; 0, 3]",
        "[2, 1; 0, 2]",
        "[1, 2, 0, 0; 3, 4, 0, 0; 0, 0, 1, 2; 0, 0, 3, 4]",
        "[1267650600228229401496703205376, 0; 0, 0]",
        "[0, 0; 0, 9223372036854775837]",
        "[0, 0; 0, 9223372036854775907]",
        "[0, 0; 0, 85070591730234617046435272575353359159]",
    ] {
        let a = IntegerMatrix::from_str(s).unwrap();
        malachite_base::oracle_row!(
            "flint",
            "fmpz_mat_minpoly",
            "{a}.minimal_polynomial() = {}",
            (&a).minimal_polynomial()
        );
    }
}

#[test]
fn minimal_polynomial_fail() {
    let a = IntegerMatrix::from_str("[1, 2]").unwrap();
    assert_panic!(a.minimal_polynomial());
    let a = IntegerMatrix::from_str("[1, 2]").unwrap();
    assert_panic!((&a).minimal_polynomial());
}

#[test]
fn minimal_polynomial_properties() {
    integer_matrix_gen_var_1().test_properties(|a| {
        let p = verify(&a);
        // A matrix and its transpose have the same minimal polynomial.
        assert_eq!(a.transpose().minimal_polynomial(), p);
    });

    integer_matrix_unsigned_integer_triple_gen_var_1().test_properties(|(a, r, d)| {
        // Similar matrices have the same minimal polynomial.
        assert_eq!(
            (&a).similarity_transform(r, d).minimal_polynomial(),
            a.minimal_polynomial()
        );
    });

    integer_matrix_integer_pair_gen().test_properties(|(a, c)| {
        if !a.is_square() || c == 0u32 {
            return;
        }
        // Scaling the matrix by a nonzero c multiplies the coefficient of x^(d - k) by c^k.
        let p = (&a).minimal_polynomial();
        let q = (&a * &c).minimal_polynomial();
        let d = p.degree().unwrap();
        assert_eq!(q.degree(), Some(d));
        for k in 0..=d {
            assert_eq!(*q.coefficient(d - k), p.coefficient(d - k) * (&c).pow(k));
        }
    });
}
