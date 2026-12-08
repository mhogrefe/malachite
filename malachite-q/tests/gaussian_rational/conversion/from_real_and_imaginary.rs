// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::rational_pair_gen;
use std::str::FromStr;

#[test]
fn test_from_real_and_imaginary() {
    let test = |re, im, out| {
        let x = GaussianRational::from_real_and_imaginary(
            Rational::from_str(re).unwrap(),
            Rational::from_str(im).unwrap(),
        );
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
    };
    test("0", "0", "0");
    test("3", "2", "3+2i");
    test("-5/4", "0", "-5/4");
    test("0", "-1/7", "-i/7");
    test("1/2", "1/3", "1/2+i/3");
    test("2/3", "-4/9", "2/3-4i/9");
}

#[test]
fn from_real_and_imaginary_properties() {
    rational_pair_gen().test_properties(|(re, im)| {
        let x = GaussianRational::from_real_and_imaginary(re.clone(), im.clone());
        assert!(x.is_valid());
        assert_eq!(x.real(), re);
        assert_eq!(x.imaginary(), im);
        if im == 0u32 {
            assert_eq!(x, GaussianRational::from(re));
        }
    });
}
