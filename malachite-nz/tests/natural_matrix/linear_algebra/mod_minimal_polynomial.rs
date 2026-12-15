// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::num::linear_algebra::traits::{
    ModCharacteristicPolynomial, ModMinimalPolynomial, ModSimilarityTransform,
};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::{ModDivisibleBy, ModEvaluate};
use malachite_base::test_util::generators::unsigned_matrix_unsigned_pair_gen_var_12;
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::test_util::generators::{
    natural_matrix_natural_pair_gen_var_6,
    natural_matrix_unsigned_natural_natural_quadruple_gen_var_1,
};
use malachite_nz::test_util::natural_matrix::linear_algebra::mod_minimal_polynomial::*;
use std::panic::catch_unwind;

// Checks the minimal polynomial against its definition and the naive algorithm, and returns it.
fn verify(a: &NaturalMatrix, p: &Natural) -> NaturalPolynomial {
    let f = a.mod_minimal_polynomial(p);
    assert!(f.is_valid());
    assert_eq!(a.clone().mod_minimal_polynomial(p), f);
    assert_eq!(a.mod_minimal_polynomial(p.clone()), f);
    assert_eq!(a.clone().mod_minimal_polynomial(p.clone()), f);
    let n = a.height();
    // It is monic, of degree at most n, and it divides the characteristic polynomial.
    assert_eq!(*f.leading_coefficient(), 1u32);
    assert!(f.degree().unwrap() <= n);
    assert!(a.mod_characteristic_polynomial(p).mod_divisible_by(&f, p));
    // It annihilates the matrix.
    assert!((&f).mod_evaluate(a, p).is_zero());
    if n <= 6 {
        assert_eq!(natural_matrix_mod_minimal_polynomial_naive(a, p), f);
    }
    f
}

#[test]
fn test_mod_minimal_polynomial() {
    let test = |s, p, out| {
        let a = NaturalMatrix::from_str(s).unwrap();
        let p = Natural::from_str(p).unwrap();
        assert_eq!(verify(&a, &p).to_string(), out);
    };
    test("[]_{0,0}", "7", "1");
    test("[5]", "7", "x+2");
    test("[0, 0; 0, 0]", "7", "x");
    test("[2, 1; 0, 2]", "7", "x^2+3*x+4");
    test(
        "[1, 2, 0, 0; 3, 4, 0, 0; 0, 0, 1, 2; 0, 0, 3, 4]",
        "7",
        "x^2+2*x+5",
    );
    // A prime of two words, 2^127 - 1
    test(
        "[0, 1; 1, 0]",
        "170141183460469231731687303715884105727",
        "x^2+170141183460469231731687303715884105726",
    );
    // A prime of more than two words, 2^521 - 1
    test(
        "[0, 1; 1, 0]",
        "6864797660130609714981900799081393217269435300143305409394463459185543183397656052122559\
        640661454554977296311391480858037121987999716643812574028291115057151",
        "x^2+68647976601306097149819007990813932172694353001433054093944634591855431833976560521225\
        59640661454554977296311391480858037121987999716643812574028291115057150",
    );
    test(
        "[2, 1; 0, 2]",
        "6864797660130609714981900799081393217269435300143305409394463459185543183397656052122559\
        640661454554977296311391480858037121987999716643812574028291115057151",
        "x^2+68647976601306097149819007990813932172694353001433054093944634591855431833976560521225\
        59640661454554977296311391480858037121987999716643812574028291115057147*x+4",
    );
}

#[test]
fn mod_minimal_polynomial_fail() {
    let five = Natural::from(5u32);
    // - not square
    let a = NaturalMatrix::from_str("[1, 2]").unwrap();
    assert_panic!(a.mod_minimal_polynomial(&five));
    // - not reduced
    let a = NaturalMatrix::from_str("[1, 2; 3, 9]").unwrap();
    assert_panic!(a.mod_minimal_polynomial(&five));
    // - not prime
    let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    assert_panic!(a.mod_minimal_polynomial(Natural::from(6u32)));
    let a = NaturalMatrix::from_str("[]_{0,0}").unwrap();
    assert_panic!(a.mod_minimal_polynomial(Natural::ONE));
}

#[test]
fn mod_minimal_polynomial_properties() {
    natural_matrix_natural_pair_gen_var_6().test_properties(|(a, p)| {
        let f = verify(&a, &p);
        // A matrix and its transpose have the same minimal polynomial.
        assert_eq!(a.transpose().mod_minimal_polynomial(&p), f);
    });

    natural_matrix_unsigned_natural_natural_quadruple_gen_var_1().test_properties(
        |(a, r, d, m)| {
            if !m.is_prime() {
                return;
            }
            // Similar matrices have the same minimal polynomial.
            assert_eq!(
                (&a).mod_similarity_transform(r, &d, &m)
                    .mod_minimal_polynomial(&m),
                verify(&a, &m)
            );
        },
    );

    // Modulo a word, it agrees with the minimal polynomial of an `UnsignedMatrix`.
    unsigned_matrix_unsigned_pair_gen_var_12().test_properties(|(a, p)| {
        let f = (&a).mod_minimal_polynomial(p);
        let b = NaturalMatrix::from(&a);
        assert_eq!(
            b.mod_minimal_polynomial(Natural::from(p)),
            NaturalPolynomial::from(&f)
        );
    });
}
