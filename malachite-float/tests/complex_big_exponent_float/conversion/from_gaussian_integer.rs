// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::test_util::generators::gaussian_integer_gen;
use std::cmp::Ordering::*;
use std::panic::catch_unwind;

#[test]
fn test_from_gaussian_integer() {
    let test = |s, real, imaginary| {
        let x = GaussianInteger::from_str(s).unwrap();
        for z in [ComplexBigExponentFloat::from(&x), ComplexBigExponentFloat::from(x)] {
            assert!(z.is_valid());
            assert_eq!(z.real.to_string(), real);
            assert_eq!(z.imaginary.to_string(), imaginary);
        }
    };
    test("0", "0.0", "0.0");
    test("i", "0.0", "1.0");
    test("-1", "-1.0", "0.0");
    test("123-45i", "123.0", "-45.0");
    test("-45i", "0.0", "-45.0");
}

#[test]
fn from_gaussian_integer_properties() {
    gaussian_integer_gen().test_properties(|x| {
        let z = ComplexBigExponentFloat::from(&x);
        assert!(z.is_valid());
        let real = BigExponentFloat::from(&x.real);
        let imaginary = BigExponentFloat::from(&x.imaginary);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&imaginary)
        );
        assert!(z == x);
        assert_eq!(GaussianInteger::try_from(&z).unwrap(), x);
        let w = ComplexBigExponentFloat::from(x);
        assert_eq!(
            ComparableBigExponentFloatRef(&w.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&w.imaginary),
            ComparableBigExponentFloatRef(&imaginary)
        );
    });
}

#[test]
fn from_gaussian_integer_prec_round_properties() {
    gaussian_integer_gen().test_properties(|x| {
        for (prec_re, prec_im) in [(1, 53), (10, 2), (100, 100)] {
            for (rm_re, rm_im) in
                [(Floor, Ceiling), (Ceiling, Nearest), (Down, Up), (Up, Down), (Nearest, Floor)]
            {
                let (z, o_re, o_im) = ComplexBigExponentFloat::from_gaussian_integer_prec_round_ref(
                    &x, prec_re, prec_im, rm_re, rm_im,
                );
                assert!(z.is_valid());
                let (real, o_re_alt) =
                    BigExponentFloat::from_integer_prec_round_ref(&x.real, prec_re, rm_re);
                let (imaginary, o_im_alt) =
                    BigExponentFloat::from_integer_prec_round_ref(&x.imaginary, prec_im, rm_im);
                assert_eq!(
                    ComparableBigExponentFloatRef(&z.real),
                    ComparableBigExponentFloatRef(&real)
                );
                assert_eq!(
                    ComparableBigExponentFloatRef(&z.imaginary),
                    ComparableBigExponentFloatRef(&imaginary)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
                // - the orderings compare the parts with those of the original value
                assert_eq!(z.real.partial_cmp(&x.real), Some(o_re));
                assert_eq!(z.imaginary.partial_cmp(&x.imaginary), Some(o_im));
                assert_eq!(z == x, o_re == Equal && o_im == Equal);

                let (w, o_re_alt, o_im_alt) =
                    ComplexBigExponentFloat::from_gaussian_integer_prec_round(
                        x.clone(),
                        prec_re,
                        prec_im,
                        rm_re,
                        rm_im,
                    );
                assert_eq!(
                    ComparableBigExponentFloatRef(&w.real),
                    ComparableBigExponentFloatRef(&real)
                );
                assert_eq!(
                    ComparableBigExponentFloatRef(&w.imaginary),
                    ComparableBigExponentFloatRef(&imaginary)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
            }

            // - without rounding modes, both parts are rounded to nearest
            let (z, o_re, o_im) = ComplexBigExponentFloat::from_gaussian_integer_prec_round_ref(
                &x, prec_re, prec_im, Nearest, Nearest,
            );
            for (w, o_re_alt, o_im_alt) in [
                ComplexBigExponentFloat::from_gaussian_integer_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::from_gaussian_integer_prec(x.clone(), prec_re, prec_im),
            ] {
                assert_eq!(
                    ComparableBigExponentFloatRef(&w.real),
                    ComparableBigExponentFloatRef(&z.real)
                );
                assert_eq!(
                    ComparableBigExponentFloatRef(&w.imaginary),
                    ComparableBigExponentFloatRef(&z.imaginary)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
            }
        }
    });
}

#[test]
fn from_gaussian_integer_prec_round_fail() {
    let x = GaussianInteger::from_str("123-45i").unwrap();
    let real_only = GaussianInteger::from_str("123").unwrap();
    // - a precision is zero
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_integer_prec_round_ref(&x, 0, 10, Floor, Floor)
    );
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_integer_prec_round_ref(&x, 10, 0, Floor, Floor)
    );
    assert_panic!(ComplexBigExponentFloat::from_gaussian_integer_prec_round(
        x.clone(),
        0,
        10,
        Floor,
        Floor
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_integer_prec_round(
        x.clone(),
        10,
        0,
        Floor,
        Floor
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_integer_prec_ref(
        &x, 0, 10
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_integer_prec(
        x.clone(),
        10,
        0
    ));
    // - a zero part still needs a positive precision
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_integer_prec_round_ref(
            &real_only, 10, 0, Floor, Floor
        )
    );
    // - a part is not exactly representable
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_integer_prec_round_ref(&x, 1, 100, Exact, Floor)
    );
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_integer_prec_round_ref(&x, 100, 1, Floor, Exact)
    );
    assert_panic!(ComplexBigExponentFloat::from_gaussian_integer_prec_round(
        x.clone(),
        1,
        100,
        Exact,
        Floor
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_integer_prec_round(
        x, 100, 1, Floor, Exact
    ));
}
