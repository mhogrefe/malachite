// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::Zero;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::gaussian_integer_natural_pair_gen_var_1;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::str::FromStr;

#[test]
fn test_from_numerator_and_denominator() {
    let test = |n, d, out, d_out| {
        let x = GaussianRational::from_numerator_and_denominator(
            GaussianInteger::from_str(n).unwrap(),
            Natural::from_str(d).unwrap(),
        );
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(x.denominator_ref().to_string(), d_out);
    };
    test("0", "5", "0", "1");
    test("3", "1", "3", "1");
    test("-4", "6", "-2/3", "3");
    test("4i", "2", "2i", "1");
    test("3+2i", "6", "1/2+i/3", "6");
    test("6+4i", "12", "1/2+i/3", "6");
    test("2+4i", "6", "1/3+2i/3", "3");
}

#[test]
#[should_panic]
fn from_numerator_and_denominator_fail() {
    GaussianRational::from_numerator_and_denominator(GaussianInteger::from(3), Natural::ZERO);
}

#[test]
fn from_numerator_and_denominator_properties() {
    gaussian_integer_natural_pair_gen_var_1().test_properties(|(n, d)| {
        let x = GaussianRational::from_numerator_and_denominator(n.clone(), d.clone());
        assert!(x.is_valid());
        assert_eq!(x.real(), Rational::from(&n.real) / Rational::from(&d));
        assert_eq!(
            x.imaginary(),
            Rational::from(&n.imaginary) / Rational::from(&d)
        );
        // scaling the numerator and the denominator by the same factor changes nothing
        assert_eq!(
            GaussianRational::from_numerator_and_denominator(
                &n * GaussianInteger::from(&d),
                &d * &d
            ),
            x
        );
        if d == 1u32 {
            assert_eq!(x, GaussianRational::from(n));
        }
    });
}
