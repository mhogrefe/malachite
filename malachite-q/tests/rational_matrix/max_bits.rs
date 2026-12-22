// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::Height;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::test_util::generators::rational_matrix_gen;

#[test]
fn test_max_bits() {
    let test = |s, out: &str| {
        let a = RationalMatrix::from_str(s).unwrap();
        assert_eq!(format!("{:?}", a.max_bits()), out);
    };
    test("[]_{0,0}", "(0, false)");
    test("[]_{2,0}", "(0, false)");
    test("[0, 0; 0, 0]", "(1, false)");
    test("[1/9, -5; 2, 0]", "(4, true)");
    test("[1/2, 3/4]", "(3, false)");
    test("[-1/1000; 7]", "(10, true)");
}

#[test]
fn max_bits_properties() {
    rational_matrix_gen().test_properties(|a| {
        let (bits, negative) = a.max_bits();
        // The largest bit length of any element, and whether any element is negative.
        assert_eq!(
            bits,
            a.elements_ref()
                .iter()
                .map(Height::height_significant_bits)
                .max()
                .unwrap_or(0)
        );
        assert_eq!(negative, a.elements_ref().iter().any(|x| *x < 0u32));
        // Transposing or permuting the rows changes nothing.
        assert_eq!(a.transpose().max_bits(), (bits, negative));
        let mut b = a.clone();
        b.reverse_rows();
        assert_eq!(b.max_bits(), (bits, negative));
        // The height of 0 is 1, so only a matrix with no elements gives 0.
        assert_eq!(bits == 0, a.elements_ref().is_empty());
    });
}
