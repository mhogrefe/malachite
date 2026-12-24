// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::gaussian_rational_gen;
use std::cmp::Ordering::*;
use std::panic::catch_unwind;

#[test]
fn test_try_from_gaussian_rational() {
    let test = |s, out: Option<(&str, &str)>| {
        let x = GaussianRational::from_str(s).unwrap();
        assert_eq!(ComplexBigExponentFloat::convertible_from(&x), out.is_some());
        for z in [ComplexBigExponentFloat::try_from(&x), ComplexBigExponentFloat::try_from(x)] {
            let z = z.ok();
            assert!(z.as_ref().is_none_or(ComplexBigExponentFloat::is_valid));
            let strings = z.map(|z| (z.real.to_string(), z.imaginary.to_string()));
            assert_eq!(strings.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), out);
        }
    };
    test("0", Some(("0.0", "0.0")));
    test("i", Some(("0.0", "1.0")));
    test("1/2-3i/4", Some(("0.50", "-0.75")));
    test("-45i", Some(("0.0", "-45.0")));
    test("1/3+i", None);
    test("1+i/3", None);
    test("1/3", None);
}

#[test]
fn try_from_gaussian_rational_properties() {
    gaussian_rational_gen().test_properties(|x| {
        let expected = BigExponentFloat::try_from(x.real())
            .ok()
            .zip(BigExponentFloat::try_from(x.imaginary()).ok());
        assert_eq!(
            ComplexBigExponentFloat::convertible_from(&x),
            expected.is_some()
        );
        let z = ComplexBigExponentFloat::try_from(&x).ok();
        let w = ComplexBigExponentFloat::try_from(x.clone()).ok();
        assert_eq!(z.is_some(), expected.is_some());
        assert_eq!(w.is_some(), expected.is_some());
        if let (Some(z), Some(w), Some((real, imaginary))) = (z, w, expected) {
            assert!(z.is_valid());
            assert_eq!(
                ComparableBigExponentFloatRef(&z.real),
                ComparableBigExponentFloatRef(&real)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&z.imaginary),
                ComparableBigExponentFloatRef(&imaginary)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&w.real),
                ComparableBigExponentFloatRef(&real)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&w.imaginary),
                ComparableBigExponentFloatRef(&imaginary)
            );
            assert!(z == x);
            assert_eq!(GaussianRational::try_from(&z).unwrap(), x);
        }
    });
}

#[test]
fn from_gaussian_rational_prec_round_properties() {
    gaussian_rational_gen().test_properties(|x| {
        for (prec_re, prec_im) in [(1, 53), (10, 2), (100, 100)] {
            for (rm_re, rm_im) in
                [(Floor, Ceiling), (Ceiling, Nearest), (Down, Up), (Up, Down), (Nearest, Floor)]
            {
                let (z, o_re, o_im) =
                    ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im,
                    );
                assert!(z.is_valid());
                let (real, o_re_alt) =
                    BigExponentFloat::from_rational_prec_round_ref(&x.real(), prec_re, rm_re);
                let (imaginary, o_im_alt) =
                    BigExponentFloat::from_rational_prec_round_ref(&x.imaginary(), prec_im, rm_im);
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
                assert_eq!(z.real.partial_cmp(&x.real()), Some(o_re));
                assert_eq!(z.imaginary.partial_cmp(&x.imaginary()), Some(o_im));
                assert_eq!(z == x, o_re == Equal && o_im == Equal);

                let (w, o_re_alt, o_im_alt) =
                    ComplexBigExponentFloat::from_gaussian_rational_prec_round(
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
            let (z, o_re, o_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, Nearest, Nearest,
            );
            for (w, o_re_alt, o_im_alt) in [
                ComplexBigExponentFloat::from_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::from_gaussian_rational_prec(x.clone(), prec_re, prec_im),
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
fn from_gaussian_rational_prec_round_fail() {
    let x = GaussianRational::from_str("1/3-i/7").unwrap();
    let real_only = GaussianRational::from_str("1/3").unwrap();
    // - a precision is zero
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor)
    );
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor)
    );
    assert_panic!(ComplexBigExponentFloat::from_gaussian_rational_prec_round(
        x.clone(),
        0,
        10,
        Floor,
        Floor
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_rational_prec_round(
        x.clone(),
        10,
        0,
        Floor,
        Floor
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_rational_prec_ref(
        &x, 0, 10
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_rational_prec(
        x.clone(),
        10,
        0
    ));
    // - a zero part still needs a positive precision
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(
            &real_only, 10, 0, Floor, Floor
        )
    );
    // - a part is not exactly representable
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(&x, 1, 100, Exact, Floor)
    );
    assert_panic!(
        ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(&x, 100, 1, Floor, Exact)
    );
    assert_panic!(ComplexBigExponentFloat::from_gaussian_rational_prec_round(
        x.clone(),
        1,
        100,
        Exact,
        Floor
    ));
    assert_panic!(ComplexBigExponentFloat::from_gaussian_rational_prec_round(
        x, 100, 1, Floor, Exact
    ));
}
