// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::complex_big_exponent_float_gaussian_integer_pair_gen;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::*;

#[test]
fn test_partial_cmp_abs_gaussian_integer() {
    let test = |s, t, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = GaussianInteger::from_str(t).unwrap();
        assert_eq!(x.partial_cmp_abs(&y), out);
        assert_eq!(y.partial_cmp_abs(&x), out.map(std::cmp::Ordering::reverse));
    };
    test("0.0", "0", Some(Equal));
    test("0.0", "5", Some(Less));
    test("3.0+4.0i", "5", Some(Equal));
    test("-4.0+3.0i", "5", Some(Equal));
    test("3.0-4.0i", "6", Some(Less));
    test("3.0+4.0i", "4", Some(Greater));
    test("5.0", "5", Some(Equal));
    test("-5.0i", "5", Some(Equal));
    test("4.0+4.0i", "5", Some(Greater));
    test("3.0+3.0i", "4", Some(Greater));
    test("2.0+2.0i", "3", Some(Less));
    test("Infinity", "5", Some(Greater));
    test("NaN-Infinity*i", "5", Some(Greater));
    test("NaN", "5", None);
    test("1.0+NaN*i", "0", None);
    test("3.0+4.0i", "-5", Some(Equal));
    test("3.0+4.0i", "-6", Some(Less));
    test("3.0+4.0i", "-4", Some(Greater));
    test("1.0+8.0i", "4+7i", Some(Equal));
    test("1.0+8.0i", "4-7i", Some(Equal));
    test("1.0+8.0i", "5+6i", Some(Greater));
    test("1.0+8.0i", "6+6i", Some(Less));
    test("2.0+3.0i", "-3+2i", Some(Equal));
    test("2.0+3.0i", "3+4i", Some(Less));
}

#[test]
fn partial_cmp_abs_gaussian_integer_properties() {
    complex_big_exponent_float_gaussian_integer_pair_gen().test_properties(|(x, y)| {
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
            Ok::<_, ()>(GaussianRational::from(y.clone())),
        ) {
            assert_eq!(p.partial_cmp_abs(&q), ord);
        }
    });
}
