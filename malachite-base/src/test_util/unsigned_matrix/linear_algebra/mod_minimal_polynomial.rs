// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::matrix::Matrix;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::ExactFrom;
use crate::num::linear_algebra::traits::ModNullspace;
use crate::num::modular::traits::ModMul;
use crate::polynomial::Polynomial;
use crate::polynomial::modular::traits::ModLcm;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_polynomial::UnsignedPolynomial;
use crate::unsigned_vector::UnsignedVector;
use alloc::vec;
use alloc::vec::Vec;

// The minimal polynomial of the vector `v` with respect to `a` modulo the prime `p`, from the first
// linear relation among v, Av, A^2v, ..., found as the nullspace of the matrix whose columns are
// these vectors.
fn vector_mod_minimal_polynomial<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    v: UnsignedVector<T>,
    p: T,
) -> UnsignedPolynomial<T> {
    let n = usize::exact_from(a.height());
    let mut krylov: Vec<UnsignedVector<T>> = vec![v];
    loop {
        let next = a.mod_mul(krylov.last().unwrap(), p);
        krylov.push(next);
        let k = krylov.len();
        let elements = (0..n)
            .flat_map(|i| krylov.iter().map(move |w| w.elements[i]))
            .collect();
        let m =
            UnsignedMatrix::from_owned_elements(u64::exact_from(n), u64::exact_from(k), elements);
        let nullspace = m.mod_nullspace(p);
        if nullspace.width() != 0 {
            let relation: Vec<T> = (0..u64::exact_from(k))
                .map(|j| *nullspace.get(j, 0).unwrap())
                .collect();
            let inverse = relation.last().unwrap().mod_inverse(p).unwrap();
            return UnsignedPolynomial::from_coefficients_asc(
                relation
                    .into_iter()
                    .map(|c| c.mod_mul(inverse, p))
                    .collect(),
            );
        }
    }
}

// The minimal polynomial of the square matrix `a` modulo the prime `p`, as the least common
// multiple of the minimal polynomials of the standard basis vectors.
pub fn unsigned_matrix_mod_minimal_polynomial_naive<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    p: T,
) -> UnsignedPolynomial<T> {
    let n = usize::exact_from(a.height());
    let mut f = UnsignedPolynomial::from_coefficients_asc(vec![T::ONE]);
    for i in 0..n {
        let mut v = vec![T::ZERO; n];
        v[i] = T::ONE;
        f = f.mod_lcm(
            vector_mod_minimal_polynomial(a, UnsignedVector { elements: v }, p),
            p,
        );
    }
    f
}
