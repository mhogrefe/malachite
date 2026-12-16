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
use malachite_q::Rational;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::test_util::generators::rational_matrix_gen;

// The Gram matrix by dot products of the rows.
fn gram_naive(a: &RationalMatrix) -> RationalMatrix {
    let h = a.height();
    let w = a.width();
    let mut elements = Vec::new();
    for i in 0..h {
        for j in 0..h {
            let mut s = Rational::ZERO;
            for k in 0..w {
                s += a.get(i, k).unwrap() * a.get(j, k).unwrap();
            }
            elements.push(s);
        }
    }
    RationalMatrix::from_owned_elements(h, h, elements)
}

fn verify(a: &RationalMatrix) -> RationalMatrix {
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
        let a = RationalMatrix::from_str(s).unwrap();
        assert_eq!(verify(&a).to_string(), out);
    };
    test("[]_{0,0}", "[]_{0,0}");
    test("[]_{2,0}", "[0, 0; 0, 0]");
    test("[1/2, 1; 0, 2/3]", "[5/4, 2/3; 2/3, 4/9]");
    test("[-1/2, 3]", "[37/4]");
}

#[test]
fn gram_properties() {
    rational_matrix_gen().test_properties(|a| {
        let g = verify(&a);
        // The Gram matrix of the transpose is AᵀA.
        assert_eq!(a.transpose().gram(), &a.transpose() * &a);
        // Appending a zero column does not change it.
        let z = RationalMatrix::zero(a.height(), 1);
        assert_eq!(a.concat_horizontal(&z).gram(), g);
    });
}
