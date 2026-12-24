// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::comparison::traits::OrdAbs;
use malachite_base::strings::ToDebugString;
use malachite_base::test_util::hash::hash;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::{
    ComparableComplexBigExponentFloatRef, PolarComparableComplexBigExponentFloat,
    PolarComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_pair_gen,
    complex_big_exponent_float_triple_gen,
};
use std::cmp::Ordering::*;
use std::collections::BTreeSet;

#[test]
fn test_polar_cmp() {
    // - in increasing order
    let strings = [
        "-1.0+NaN*i",
        "NaN+NaN*i",
        "NaN",
        "NaN+1.0i",
        "0.0",
        "-1.0i",
        "1.0",
        "1.0i",
        "-1.0",
        "-4.0-3.0i",
        "-3.0-4.0i",
        "-5.0i",
        "3.0-4.0i",
        "4.0-3.0i",
        "5.0",
        "4.0+3.0i",
        "3.0+4.0i",
        "5.0i",
        "-3.0+4.0i",
        "-4.0+3.0i",
        "-5.0",
        "-Infinity+NaN*i",
        "NaN-Infinity*i",
        "NaN+Infinity*i",
        "Infinity+NaN*i",
        "-Infinity-1.0i",
        "-Infinity-Infinity*i",
        "-1.0-Infinity*i",
        "-Infinity*i",
        "Infinity-Infinity*i",
        "Infinity-1.0i",
        "Infinity",
        "Infinity+1.0i",
        "Infinity+Infinity*i",
        "-1.0+Infinity*i",
        "Infinity*i",
        "-Infinity+Infinity*i",
        "-Infinity",
        "-Infinity+1.0i",
    ];
    let xs = strings.map(|s| ComplexBigExponentFloat::from_str(s).unwrap());
    for (i, x) in xs.iter().enumerate() {
        for (j, y) in xs.iter().enumerate() {
            let o = i.cmp(&j);
            let (rx, ry) = (
                PolarComparableComplexBigExponentFloatRef(x),
                PolarComparableComplexBigExponentFloatRef(y),
            );
            assert_eq!(rx.cmp(&ry), o, "{x} {y}");
            assert_eq!(rx.partial_cmp(&ry), Some(o));
            assert_eq!(rx == ry, o == Equal);
            let (cx, cy) = (
                PolarComparableComplexBigExponentFloat(x.clone()),
                PolarComparableComplexBigExponentFloat(y.clone()),
            );
            assert_eq!(cx.cmp(&cy), o);
            assert_eq!(cx.partial_cmp(&cy), Some(o));
            assert_eq!(cx == cy, o == Equal);
        }
    }
    let set: BTreeSet<PolarComparableComplexBigExponentFloat> = xs
        .iter()
        .rev()
        .cloned()
        .map(PolarComparableComplexBigExponentFloat)
        .collect();
    assert_eq!(
        set.into_iter()
            .map(|x| ComparableComplexBigExponentFloatRef(&x).to_debug_string())
            .collect::<Vec<_>>(),
        xs.iter()
            .map(|x| ComparableComplexBigExponentFloatRef(x).to_debug_string())
            .collect::<Vec<_>>()
    );
}

#[test]
fn polar_cmp_properties() {
    complex_big_exponent_float_pair_gen().test_properties(|(x, y)| {
        let (rx, ry) = (
            PolarComparableComplexBigExponentFloatRef(&x),
            PolarComparableComplexBigExponentFloatRef(&y),
        );
        let ord = rx.cmp(&ry);
        assert_eq!(ry.cmp(&rx), ord.reverse());
        // - the order agrees with equality, which is that of the other wrapper
        assert_eq!(rx == ry, ord == Equal);
        assert_eq!(
            rx == ry,
            ComparableComplexBigExponentFloatRef(&x) == ComparableComplexBigExponentFloatRef(&y)
        );
        // - the absolute values are compared first
        let abs_ord = ComparableComplexBigExponentFloatRef(&x)
            .cmp_abs(&ComparableComplexBigExponentFloatRef(&y));
        if abs_ord != Equal {
            assert_eq!(ord, abs_ord);
        }
        let (cx, cy) = (
            PolarComparableComplexBigExponentFloat(x.clone()),
            PolarComparableComplexBigExponentFloat(y.clone()),
        );
        assert_eq!(cx.cmp(&cy), ord);
        assert_eq!(cx == cy, rx == ry);
    });

    complex_big_exponent_float_gen().test_properties(|x| {
        let r = PolarComparableComplexBigExponentFloatRef(&x);
        assert_eq!(r.cmp(&r), Equal);
        assert_eq!(hash(&r), hash(&ComparableComplexBigExponentFloatRef(&x)));
        assert_eq!(
            hash(&PolarComparableComplexBigExponentFloat(x.clone())),
            hash(&r)
        );
        assert_eq!(
            r.to_debug_string(),
            ComparableComplexBigExponentFloatRef(&x).to_debug_string()
        );
        assert_eq!(
            PolarComparableComplexBigExponentFloat(x.clone()).to_debug_string(),
            r.to_debug_string()
        );
        // - The negative has the same absolute value, so this exercises the comparison of
        //   arguments:
        // -x comes after x exactly when x is below the real axis.
        let negative = ComplexBigExponentFloat {
            real: -&x.real,
            imaginary: -&x.imaginary,
        };
        if !x.real.is_nan() && !x.imaginary.is_nan() && x.imaginary != 0u32 {
            assert_eq!(
                r.cmp(&PolarComparableComplexBigExponentFloatRef(&negative)),
                if x.imaginary < 0u32 { Less } else { Greater }
            );
        }
    });

    complex_big_exponent_float_triple_gen().test_properties(|(x, y, z)| {
        let (x, y, z) = (
            PolarComparableComplexBigExponentFloat(x),
            PolarComparableComplexBigExponentFloat(y),
            PolarComparableComplexBigExponentFloat(z),
        );
        if x < y && y < z {
            assert!(x < z);
        } else if x > y && y > z {
            assert!(x > z);
        }
    });
}

// The order of the arguments, against floating point, for every pair of values with parts of at
// most 8 in absolute value.
#[test]
fn polar_cmp_against_atan2() {
    let mut xs = Vec::new();
    for a in -8i32..=8 {
        for b in -8i32..=8 {
            if (a, b) != (0, 0) {
                let z =
                    ComplexBigExponentFloat::from_str(&format!("{a}.0+{b}.0i").replace("+-", "-"))
                        .unwrap();
                xs.push((a * a + b * b, f64::from(b).atan2(f64::from(a)), z));
            }
        }
    }
    for (n, s, x) in &xs {
        for (m, t, y) in &xs {
            assert_eq!(
                PolarComparableComplexBigExponentFloatRef(x)
                    .cmp(&PolarComparableComplexBigExponentFloatRef(y)),
                n.cmp(m).then(s.partial_cmp(t).unwrap()),
                "{x} {y}"
            );
        }
    }
}
