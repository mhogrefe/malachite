// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::linear_algebra::traits::Gram;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::integer_matrix_gen;

// The Gram matrix by dot products of the rows.
fn gram_naive(a: &IntegerMatrix) -> IntegerMatrix {
    let h = a.height();
    let w = a.width();
    let mut elements = Vec::new();
    for i in 0..h {
        for j in 0..h {
            let mut s = Integer::ZERO;
            for k in 0..w {
                s += a.get(i, k).unwrap() * a.get(j, k).unwrap();
            }
            elements.push(s);
        }
    }
    IntegerMatrix::from_owned_elements(h, h, elements)
}

fn verify(a: &IntegerMatrix) -> IntegerMatrix {
    let g = a.gram();
    assert!(g.is_valid());
    assert_eq!(a.clone().gram(), g);
    assert_eq!(gram_naive(a), g);
    assert_eq!(g.height(), a.height());
    assert!(g.is_symmetric());
    g
}

#[test]
fn test_gram() {
    let test = |s, out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        assert_eq!(verify(&a).to_string(), out);
    };
    test("[]_{0,0}", "[]_{0,0}");
    test("[]_{0,3}", "[]_{0,0}");
    test("[]_{2,0}", "[0, 0; 0, 0]");
    test("[5]", "[25]");
    test("[1, 2; 3, 4]", "[5, 11; 11, 25]");
    test("[1, -1, 2]", "[6]");
    test("[1, 0; 0, 1; 1, 1]", "[1, 0, 1; 0, 1, 1; 1, 1, 2]");
}

#[test]
fn gram_properties() {
    integer_matrix_gen().test_properties(|a| {
        let g = verify(&a);
        // The Gram matrix of the transpose is AᵀA.
        assert_eq!(a.transpose().gram(), &a.transpose() * &a);
        // Appending a zero column does not change it.
        let z = IntegerMatrix::zero(a.height(), 1);
        assert_eq!(a.concat_horizontal(&z).gram(), g);
    });
}
