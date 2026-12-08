// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::gaussian_rational_gen;
use std::str::FromStr;

#[test]
fn test_to_real_and_imaginary() {
    let test = |s, re_out, im_out| {
        let x = GaussianRational::from_str(s).unwrap();
        let re = x.real();
        let im = x.imaginary();
        assert!(re.is_valid());
        assert!(im.is_valid());
        assert_eq!(re.to_string(), re_out);
        assert_eq!(im.to_string(), im_out);
        let (re, im) = x.into_real_and_imaginary();
        assert_eq!(re.to_string(), re_out);
        assert_eq!(im.to_string(), im_out);
    };
    test("0", "0", "0");
    test("1", "1", "0");
    test("-5/4", "-5/4", "0");
    test("-i/7", "0", "-1/7");
    test("1/2+i/3", "1/2", "1/3");
    test("2/3-4i/9", "2/3", "-4/9");
}

#[test]
fn to_real_and_imaginary_properties() {
    gaussian_rational_gen().test_properties(|x| {
        let re = x.real();
        let im = x.imaginary();
        assert!(re.is_valid());
        assert!(im.is_valid());
        assert_eq!(
            re,
            Rational::from(&x.numerator_ref().real) / Rational::from(x.denominator_ref())
        );
        assert_eq!(
            im,
            Rational::from(&x.numerator_ref().imaginary) / Rational::from(x.denominator_ref())
        );
        assert_eq!(
            x.clone().into_real_and_imaginary(),
            (re.clone(), im.clone())
        );
        assert_eq!(GaussianRational::from_real_and_imaginary(re, im), x);
    });
}
