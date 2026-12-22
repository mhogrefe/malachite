// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::generators::unsigned_matrix_gen;
use malachite_base::unsigned_matrix::UnsignedMatrix;

#[test]
fn test_max_bits() {
    let test = |s, out: &str| {
        let a = UnsignedMatrix::<u64>::from_str(s).unwrap();
        assert_eq!(format!("{:?}", a.max_bits()), out);
    };
    test("[]_{0,0}", "(0, false)");
    test("[]_{2,0}", "(0, false)");
    test("[0, 0; 0, 0]", "(0, false)");
    test("[1, 5; 2, 0]", "(3, false)");
    test("[18446744073709551615]", "(64, false)");
    test("[4; 3]", "(3, false)");
}

#[test]
fn max_bits_properties() {
    unsigned_matrix_gen().test_properties(|a| {
        let (bits, negative) = a.max_bits();
        // The largest bit length of any element, and whether any element is negative.
        assert_eq!(
            bits,
            a.elements_ref()
                .iter()
                .map(|x| x.significant_bits())
                .max()
                .unwrap_or(0)
        );
        assert!(!negative);
        // Transposing or permuting the rows changes nothing.
        assert_eq!(a.transpose().max_bits(), (bits, negative));
        let mut b = a.clone();
        b.reverse_rows();
        assert_eq!(b.max_bits(), (bits, negative));
        assert_eq!(bits == 0, a.is_zero());
    });
}
