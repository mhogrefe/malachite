// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::complex_big_exponent_float_complex_float_pair_gen;
use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::*;

#[test]
fn test_partial_cmp_abs_complex_float() {
    let test = |s, t, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        assert_eq!(x.partial_cmp_abs(&y), out);
        assert_eq!(y.partial_cmp_abs(&x), out.map(std::cmp::Ordering::reverse));
    };
    test("0.0", "0.0", Some(Equal));
    test("0.0", "5.0", Some(Less));
    test("3.0+4.0i", "5.0", Some(Equal));
    test("-4.0+3.0i", "5.0", Some(Equal));
    test("3.0-4.0i", "6.0", Some(Less));
    test("3.0+4.0i", "4.0", Some(Greater));
    test("5.0", "5.0", Some(Equal));
    test("-5.0i", "5.0", Some(Equal));
    test("4.0+4.0i", "5.0", Some(Greater));
    test("3.0+3.0i", "4.0", Some(Greater));
    test("2.0+2.0i", "3.0", Some(Less));
    test("Infinity", "5.0", Some(Greater));
    test("NaN-Infinity*i", "5.0", Some(Greater));
    test("NaN", "5.0", None);
    test("1.0+NaN*i", "0.0", None);
    test("3.0+4.0i", "-5.0", Some(Equal));
    test("3.0+4.0i", "-6.0", Some(Less));
    test("3.0+4.0i", "-4.0", Some(Greater));
    test("1.0+8.0i", "4.0+7.0i", Some(Equal));
    test("1.0+8.0i", "4.0-7.0i", Some(Equal));
    test("1.0+8.0i", "5.0+6.0i", Some(Greater));
    test("1.0+8.0i", "6.0+6.0i", Some(Less));
    test("2.0+3.0i", "-3.0+2.0i", Some(Equal));
    test("2.0+3.0i", "3.0+4.0i", Some(Less));
    test("2.0+3.0i", "2.0+4.0i", Some(Less));
    test("Infinity", "-Infinity+NaN*i", Some(Equal));
    test("Infinity", "NaN+1.0i", None);
    test("NaN", "NaN", None);
    test("0.0", "NaN", None);
    test("3.0+4.0i", "NaN+Infinity*i", Some(Less));
}

#[test]
fn partial_cmp_abs_complex_float_properties() {
    complex_big_exponent_float_complex_float_pair_gen().test_properties(|(x, y)| {
        let ord = x.partial_cmp_abs(&y);
        assert_eq!(y.partial_cmp_abs(&x), ord.map(std::cmp::Ordering::reverse));
        assert_eq!(x.lt_abs(&y), ord == Some(Less));
        assert_eq!(x.gt_abs(&y), ord == Some(Greater));
        assert_eq!(x.le_abs(&y), matches!(ord, Some(Less | Equal)));
        assert_eq!(x.ge_abs(&y), matches!(ord, Some(Greater | Equal)));
        // The exact squares are only computed for small exponents.
        if !big_exponent_float_exponent_is_small(&x.real)
            || !big_exponent_float_exponent_is_small(&x.imaginary)
        {
            return;
        }
        // - finite values are compared as `GaussianRational`s are
        if let (Ok(p), Ok(q)) = (
            GaussianRational::try_from(&x),
            GaussianRational::try_from(&y),
        ) {
            assert_eq!(p.partial_cmp_abs(&q), ord);
        }
    });
}
