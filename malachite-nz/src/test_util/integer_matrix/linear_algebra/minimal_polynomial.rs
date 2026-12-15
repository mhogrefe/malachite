// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_polynomial::IntegerPolynomial;
use crate::integer_vector::IntegerVector;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::DivExact;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::Nullspace;
use malachite_base::num::number_theory::traits::Lcm;
use malachite_base::polynomial::Polynomial;

// The minimal polynomial of the vector `v` with respect to `a`: the monic polynomial f of least
// degree with f(A)v = 0, from the first linear relation among v, Av, A^2v, ..., found as the
// nullspace of the matrix whose columns are these vectors.
fn vector_minimal_polynomial(a: &IntegerMatrix, v: IntegerVector) -> IntegerPolynomial {
    let n = usize::exact_from(a.height());
    let mut krylov: Vec<IntegerVector> = vec![v];
    loop {
        let next = a * krylov.last().unwrap();
        krylov.push(next);
        let k = krylov.len();
        let elements = (0..n)
            .flat_map(|i| krylov.iter().map(move |w| w.elements[i].clone()))
            .collect();
        let m =
            IntegerMatrix::from_owned_elements(u64::exact_from(n), u64::exact_from(k), elements);
        let nullspace = m.nullspace();
        if nullspace.width() != 0 {
            let relation: Vec<Integer> = (0..u64::exact_from(k))
                .map(|j| nullspace.get(j, 0).unwrap().clone())
                .collect();
            let lead = relation.last().unwrap().clone();
            // A monic integer polynomial annihilates v, so the relation is a multiple of one.
            return IntegerPolynomial::from_coefficients_asc(
                relation.into_iter().map(|c| c.div_exact(&lead)).collect(),
            );
        }
    }
}

// The minimal polynomial of the square matrix `a`, as the least common multiple of the minimal
// polynomials of the standard basis vectors.
pub fn integer_matrix_minimal_polynomial_naive(a: &IntegerMatrix) -> IntegerPolynomial {
    assert!(a.is_square(), "the matrix must be square");
    let n = usize::exact_from(a.height());
    let mut f = IntegerPolynomial::from_coefficients_asc(vec![Integer::ONE]);
    for i in 0..n {
        let mut v = vec![Integer::ZERO; n];
        v[i] = Integer::ONE;
        f = f.lcm(vector_minimal_polynomial(a, IntegerVector { elements: v }));
    }
    f
}
