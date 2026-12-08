// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::UnsignedAbs;
use malachite_base::num::number_theory::traits::Gcd;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::gaussian_rational_gen;
use std::str::FromStr;

#[test]
fn test_to_numerator_and_denominator() {
    let test = |s, n_out, d_out| {
        let x = GaussianRational::from_str(s).unwrap();
        assert_eq!(x.numerator_ref().to_string(), n_out);
        assert_eq!(x.denominator_ref().to_string(), d_out);
        let (n, d) = x.into_numerator_and_denominator();
        assert_eq!(n.to_string(), n_out);
        assert_eq!(d.to_string(), d_out);
    };
    test("0", "0", "1");
    test("1", "1", "1");
    test("-5/4", "-5", "4");
    test("i/7", "i", "7");
    test("1/2+i/3", "3+2i", "6");
    test("2/3-4i/9", "6-4i", "9");
    test("2/3+2i/3", "2+2i", "3");
}

#[test]
fn to_numerator_and_denominator_properties() {
    gaussian_rational_gen().test_properties(|x| {
        let n = x.numerator_ref();
        let d = x.denominator_ref();
        assert!(*d > 0u32);
        // no factor is shared by the denominator and both parts of the numerator
        assert_eq!(
            (&n.real)
                .unsigned_abs()
                .gcd((&n.imaginary).unsigned_abs())
                .gcd(d),
            1u32
        );
        assert_eq!(
            GaussianRational::from_numerator_and_denominator(n.clone(), d.clone()),
            x
        );
        assert_eq!(x.real(), Rational::from(&n.real) / Rational::from(d));
        assert_eq!(
            x.imaginary(),
            Rational::from(&n.imaginary) / Rational::from(d)
        );
        let (n_alt, d_alt) = x.clone().into_numerator_and_denominator();
        assert_eq!(&n_alt, n);
        assert_eq!(&d_alt, d);
    });
}
