// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural_matrix::NaturalMatrix;
use crate::natural_polynomial::NaturalPolynomial;
use crate::natural_vector::NaturalVector;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::ModNullspace;
use malachite_base::num::modular::traits::{ModInverse, ModMul};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::ModLcm;

// The minimal polynomial of the vector `v` with respect to `a` modulo the prime `p`, from the first
// linear relation among v, Av, A^2v, ..., found as the nullspace of the matrix whose columns are
// these vectors.
fn vector_mod_minimal_polynomial(
    a: &NaturalMatrix,
    v: NaturalVector,
    p: &Natural,
) -> NaturalPolynomial {
    let n = usize::exact_from(a.height());
    let mut krylov: Vec<NaturalVector> = vec![v];
    loop {
        let next = a.mod_mul(krylov.last().unwrap(), p);
        krylov.push(next);
        let k = krylov.len();
        let elements = (0..n)
            .flat_map(|i| krylov.iter().map(move |w| w.elements[i].clone()))
            .collect();
        let m =
            NaturalMatrix::from_owned_elements(u64::exact_from(n), u64::exact_from(k), elements);
        let nullspace = m.mod_nullspace(p);
        if nullspace.width() != 0 {
            let relation: Vec<Natural> = (0..u64::exact_from(k))
                .map(|j| nullspace.get(j, 0).unwrap().clone())
                .collect();
            let inverse = relation.last().unwrap().mod_inverse(p).unwrap();
            return NaturalPolynomial::from_coefficients_asc(
                relation
                    .into_iter()
                    .map(|c| c.mod_mul(&inverse, p))
                    .collect(),
            );
        }
    }
}

// The minimal polynomial of the square matrix `a` modulo the prime `p`, as the least common
// multiple of the minimal polynomials of the standard basis vectors.
pub fn natural_matrix_mod_minimal_polynomial_naive(
    a: &NaturalMatrix,
    p: &Natural,
) -> NaturalPolynomial {
    let n = usize::exact_from(a.height());
    let mut f = NaturalPolynomial::from_coefficients_asc(vec![Natural::ONE]);
    for i in 0..n {
        let mut v = vec![Natural::ZERO; n];
        v[i] = Natural::ONE;
        f = f.mod_lcm(
            vector_mod_minimal_polynomial(a, NaturalVector { elements: v }, p),
            p,
        );
    }
    f
}
