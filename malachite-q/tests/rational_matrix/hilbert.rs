// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_q::Rational;
use malachite_q::rational_matrix::RationalMatrix;

#[test]
fn test_hilbert() {
    let test = |height, width, out: &str| {
        let h = RationalMatrix::hilbert(height, width);
        assert!(h.is_valid());
        assert_eq!(h.to_string(), out);
    };
    test(0, 0, "[]_{0,0}");
    test(0, 3, "[]_{0,3}");
    test(2, 0, "[]_{2,0}");
    test(1, 1, "[1]");
    test(3, 3, "[1, 1/2, 1/3; 1/2, 1/3, 1/4; 1/3, 1/4, 1/5]");
    test(2, 4, "[1, 1/2, 1/3, 1/4; 1/2, 1/3, 1/4, 1/5]");
    test(4, 1, "[1; 1/2; 1/3; 1/4]");
}

#[test]
fn hilbert_properties() {
    let big = RationalMatrix::hilbert(12, 12);
    for height in 0..12 {
        for width in 0..12 {
            let h = RationalMatrix::hilbert(height, width);
            assert!(h.is_valid());
            assert_eq!((h.height(), h.width()), (height, width));
            for i in 0..height {
                for j in 0..width {
                    assert_eq!(
                        h[(usize::exact_from(i), usize::exact_from(j))],
                        Rational::from_unsigneds(1u64, i + j + 1)
                    );
                }
            }
            // Every Hilbert matrix is a window of a larger one, and its transpose is the Hilbert
            // matrix of the transposed shape.
            assert_eq!(big.window(0..height, 0..width), h);
            assert_eq!(h.transpose(), RationalMatrix::hilbert(width, height));
        }
    }
}
