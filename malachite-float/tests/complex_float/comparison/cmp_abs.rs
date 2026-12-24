// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::comparison::traits::{OrdAbs, PartialOrdAbs};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_pair_gen, complex_float_triple_gen,
};
use malachite_float::{ComparableComplexFloat, ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::*;

#[test]
fn test_partial_cmp_abs() {
    let test = |s, t, out| {
        let x = ComplexFloat::from_str(s).unwrap();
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
fn test_cmp_abs() {
    // - groups of values with the same absolute value, in increasing order
    let groups: &[&[&str]] = &[
        &["NaN", "NaN*i", "1.0+NaN*i", "NaN+NaN*i"],
        &["0.0", "-0.0", "-0.0-0.0i"],
        &["1.0", "-1.0i", "1.0#100"],
        &["5.0", "3.0+4.0i", "-4.0+3.0i"],
        &["1.0+8.0i", "4.0-7.0i"],
        &["Infinity", "-Infinity*i", "NaN+Infinity*i", "Infinity-Infinity*i"],
    ];
    let xs = groups
        .iter()
        .enumerate()
        .flat_map(|(i, g)| {
            g.iter()
                .map(move |s| (i, ComplexFloat::from_str(s).unwrap()))
        })
        .collect::<Vec<_>>();
    for (i, x) in &xs {
        for (j, y) in &xs {
            let o = i.cmp(j);
            assert_eq!(
                ComparableComplexFloatRef(x).cmp_abs(&ComparableComplexFloatRef(y)),
                o
            );
            assert_eq!(
                ComparableComplexFloatRef(x).partial_cmp_abs(&ComparableComplexFloatRef(y)),
                Some(o)
            );
            assert_eq!(
                ComparableComplexFloat(x.clone()).cmp_abs(&ComparableComplexFloat(y.clone())),
                o
            );
            assert_eq!(
                ComparableComplexFloat(x.clone())
                    .partial_cmp_abs(&ComparableComplexFloat(y.clone())),
                Some(o)
            );
        }
    }
}

#[test]
fn cmp_abs_properties() {
    complex_float_pair_gen().test_properties(|(x, y)| {
        let ord = x.partial_cmp_abs(&y);
        assert_eq!(y.partial_cmp_abs(&x), ord.map(std::cmp::Ordering::reverse));
        let comparable_ord = ComparableComplexFloatRef(&x).cmp_abs(&ComparableComplexFloatRef(&y));
        if let Some(o) = ord {
            assert_eq!(comparable_ord, o);
        }
        assert_eq!(
            ComparableComplexFloat(x.clone()).cmp_abs(&ComparableComplexFloat(y.clone())),
            comparable_ord
        );
        // - finite values are compared as `GaussianRational`s are
        if let (Ok(p), Ok(q)) = (
            GaussianRational::try_from(&x),
            GaussianRational::try_from(&y),
        ) {
            assert_eq!(p.partial_cmp_abs(&q), ord);
        }
    });

    // - rotations and reflections do not change the absolute value
    complex_float_gen().test_properties(|x| {
        let y = ComplexFloat {
            real: -&x.imaginary,
            imaginary: x.real.clone(),
        };
        let expected = x.partial_cmp_abs(&x);
        assert_eq!(x.partial_cmp_abs(&y), expected);
        assert!(expected.is_none_or(|o| o == Equal));
        assert_eq!(
            ComparableComplexFloatRef(&x).cmp_abs(&ComparableComplexFloatRef(&y)),
            Equal
        );
    });

    complex_float_triple_gen().test_properties(|(x, y, z)| {
        let (x, y, z) = (
            ComparableComplexFloat(x),
            ComparableComplexFloat(y),
            ComparableComplexFloat(z),
        );
        if x.le_abs(&y) && y.le_abs(&z) {
            assert!(x.le_abs(&z));
        } else if x.ge_abs(&y) && y.ge_abs(&z) {
            assert!(x.ge_abs(&z));
        }
    });
}
