// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::num::linear_algebra::traits::{
    ModCharacteristicPolynomial, ModMinimalPolynomial, ModSimilarityTransform,
};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::{ModDivisibleBy, ModEvaluate};
use malachite_base::test_util::generators::{
    unsigned_matrix_unsigned_pair_gen_var_12,
    unsigned_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1,
};
use malachite_base::test_util::unsigned_matrix::linear_algebra::mod_minimal_polynomial::*;
use malachite_base::unsigned_matrix::UnsignedMatrix;
use malachite_base::unsigned_polynomial::UnsignedPolynomial;
use std::panic::catch_unwind;

// Checks the minimal polynomial against its definition and the naive algorithm, and returns it.
fn verify<T: PrimitiveUnsigned>(a: &UnsignedMatrix<T>, p: T) -> UnsignedPolynomial<T>
where
    UnsignedMatrix<T>: ModMinimalPolynomial<T, Output = UnsignedPolynomial<T>>,
    for<'a> &'a UnsignedMatrix<T>: ModMinimalPolynomial<T, Output = UnsignedPolynomial<T>>,
{
    let f = a.mod_minimal_polynomial(p);
    assert!(f.is_valid());
    assert_eq!(a.clone().mod_minimal_polynomial(p), f);
    let n = a.height();
    // It is monic, of degree at most n, and it divides the characteristic polynomial.
    assert_eq!(f.leading_coefficient(), T::ONE);
    assert!(f.degree().unwrap() <= n);
    assert!(a.mod_characteristic_polynomial(p).mod_divisible_by(&f, p));
    // It annihilates the matrix.
    assert!((&f).mod_evaluate(a, p).is_zero());
    if n <= 8 {
        assert_eq!(unsigned_matrix_mod_minimal_polynomial_naive(a, p), f);
    }
    f
}

#[test]
fn test_mod_minimal_polynomial() {
    fn test<T: PrimitiveUnsigned>(s: &str, p: T, out: &str)
    where
        UnsignedMatrix<T>: ModMinimalPolynomial<T, Output = UnsignedPolynomial<T>>,
        for<'a> &'a UnsignedMatrix<T>: ModMinimalPolynomial<T, Output = UnsignedPolynomial<T>>,
    {
        let a = UnsignedMatrix::<T>::from_str(s).unwrap();
        assert_eq!(verify(&a, p).to_string(), out);
    }
    test::<u64>("[]_{0,0}", 7, "1");
    test::<u64>("[5]", 7, "x+2");
    test::<u64>("[0, 0; 0, 0]", 7, "x");
    test::<u64>("[3, 0; 0, 3]", 7, "x+4");
    // A Jordan block: (x - 2)^2
    test::<u64>("[2, 1; 0, 2]", 7, "x^2+3*x+4");
    // Two copies of the same block: x^2 - 5x - 2
    test::<u64>(
        "[1, 2, 0, 0; 3, 4, 0, 0; 0, 0, 1, 2; 0, 0, 3, 4]",
        7,
        "x^2+2*x+5",
    );
    // A cyclic permutation: x^3 - 1
    test::<u8>("[0, 1, 0; 0, 0, 1; 1, 0, 0]", 3, "x^3+2");
    test::<u8>("[0, 1, 0; 0, 0, 1; 1, 0, 0]", 2, "x^3+1");
    // (x - 1)^2
    test::<u8>("[1, 1; 0, 1]", 2, "x^2+1");
    // x^2 - 1 modulo the prime 2^127 - 1
    test::<u128>(
        "[0, 1; 1, 0]",
        170141183460469231731687303715884105727,
        "x^2+170141183460469231731687303715884105726",
    );
}

#[test]
fn mod_minimal_polynomial_fail() {
    // - not square
    let a = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    assert_panic!(a.mod_minimal_polynomial(5));
    let a = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    assert_panic!((&a).mod_minimal_polynomial(5));
    // - not reduced
    let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 9]").unwrap();
    assert_panic!(a.mod_minimal_polynomial(5));
    // - not prime
    let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    assert_panic!(a.mod_minimal_polynomial(6));
    let a = UnsignedMatrix::<u8>::from_str("[]_{0,0}").unwrap();
    assert_panic!(a.mod_minimal_polynomial(1));
    let a = UnsignedMatrix::<u8>::from_str("[]_{0,0}").unwrap();
    assert_panic!(a.mod_minimal_polynomial(0));
}

#[test]
fn mod_minimal_polynomial_properties() {
    unsigned_matrix_unsigned_pair_gen_var_12().test_properties(|(a, p)| {
        let f = verify(&a, p);
        // A matrix and its transpose have the same minimal polynomial.
        assert_eq!(a.transpose().mod_minimal_polynomial(p), f);
    });

    fn similarity_properties_helper<T: PrimitiveUnsigned + IsPrime>()
    where
        UnsignedMatrix<T>: ModMinimalPolynomial<T, Output = UnsignedPolynomial<T>>,
        for<'a> &'a UnsignedMatrix<T>: ModMinimalPolynomial<T, Output = UnsignedPolynomial<T>>,
    {
        unsigned_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1::<T>().test_properties(
            |(a, r, d, m)| {
                if !m.is_prime() {
                    return;
                }
                // Similar matrices have the same minimal polynomial.
                assert_eq!(
                    (&a).mod_similarity_transform(r, d, m)
                        .mod_minimal_polynomial(m),
                    verify(&a, m)
                );
            },
        );
    }
    similarity_properties_helper::<u8>();
    similarity_properties_helper::<u64>();
}
