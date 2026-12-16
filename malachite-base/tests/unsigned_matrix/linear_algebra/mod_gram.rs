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
use malachite_base::num::linear_algebra::traits::ModGram;

use malachite_base::test_util::generators::unsigned_matrix_unsigned_pair_gen_var_5;
use malachite_base::unsigned_matrix::UnsignedMatrix;
use std::panic::catch_unwind;

// The Gram matrix modulo m by dot products of the rows.
fn mod_gram_naive<T: PrimitiveUnsigned>(a: &UnsignedMatrix<T>, m: T) -> UnsignedMatrix<T> {
    let h = a.height();
    let w = a.width();
    let mut elements = Vec::new();
    for i in 0..h {
        for j in 0..h {
            let mut s = T::ZERO;
            for k in 0..w {
                s = s.mod_add(a.get(i, k).unwrap().mod_mul(*a.get(j, k).unwrap(), m), m);
            }
            elements.push(s);
        }
    }
    UnsignedMatrix::from_owned_elements(h, h, elements)
}

#[test]
fn test_mod_gram() {
    fn test<T: PrimitiveUnsigned>(s: &str, m: T, out: &str) {
        let a = UnsignedMatrix::<T>::from_str(s).unwrap();
        let g = (&a).mod_gram(m);
        assert_eq!(a.clone().mod_gram(m), g);
        assert_eq!(mod_gram_naive(&a, m), g);
        assert_eq!(g.to_string(), out);
    }
    test::<u64>("[]_{0,0}", 7, "[]_{0,0}");
    test::<u64>("[]_{2,0}", 7, "[0, 0; 0, 0]");
    test::<u64>("[1, 2; 3, 4]", 7, "[5, 4; 4, 4]");
    test::<u8>("[200, 100]", 251, "[51]");
    test::<u8>("[254, 254]", 255, "[2]");
    test::<u8>("[0, 0, 0]", 1, "[0]");
}

#[test]
fn mod_gram_fail() {
    let a = UnsignedMatrix::<u8>::from_str("[1, 9]").unwrap();
    assert_panic!(a.mod_gram(5));
    let a = UnsignedMatrix::<u8>::from_str("[]_{0,0}").unwrap();
    assert_panic!(a.mod_gram(0));
}

#[test]
fn mod_gram_properties() {
    unsigned_matrix_unsigned_pair_gen_var_5().test_properties(|(a, m)| {
        let g = (&a).mod_gram(m);
        assert_eq!(a.clone().mod_gram(m), g);
        assert_eq!(mod_gram_naive(&a, m), g);
        assert!(g.is_symmetric());
    });
}
