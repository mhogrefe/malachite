// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{AbsSquared, Conjugate, MulI};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::{
    GaussianRational, PolarComparableGaussianRational, PolarComparableGaussianRationalRef,
};
use malachite_q::test_util::generators::{
    gaussian_rational_gen, gaussian_rational_pair_gen, gaussian_rational_triple_gen,
};
use std::cmp::Ordering::*;
use std::collections::BTreeSet;
use std::str::FromStr;

#[test]
fn test_ord() {
    // In increasing polar order: by norm, and then by argument in (-pi, pi].
    let strings = &[
        "0",
        // norm 25/144
        "-1/3-i/4",
        "-1/4-i/3",
        "-5i/12",
        "1/4-i/3",
        "1/3-i/4",
        "5/12",
        "1/3+i/4",
        "1/4+i/3",
        "5i/12",
        "-1/4+i/3",
        "-1/3+i/4",
        "-5/12",
        // norm 1
        "-i",
        "1",
        "i",
        "-1",
        // norm 2
        "-1-i",
        "1-i",
        "1+i",
        "-1+i",
        // norm 4
        "-2i",
        "2",
        "2i",
        "-2",
        // norm 5
        "-2-i",
        "-1-2i",
        "1-2i",
        "2-i",
        "2+i",
        "1+2i",
        "-1+2i",
        "-2+i",
        // norm 9
        "-3i",
        "3",
        "3i",
        "-3",
        // norm 10^24 + 1
        "-1000000000000-i",
        "-1-1000000000000i",
        "1000000000000-i",
        "1000000000000+i",
        "-1+1000000000000i",
        "-1000000000000+i",
    ];
    let xs = strings
        .iter()
        .map(|s| GaussianRational::from_str(s).unwrap())
        .collect::<Vec<_>>();
    for (i, x) in xs.iter().enumerate() {
        for (j, y) in xs.iter().enumerate() {
            assert_eq!(
                PolarComparableGaussianRationalRef(x).cmp(&PolarComparableGaussianRationalRef(y)),
                i.cmp(&j),
                "{x} {y}"
            );
            assert_eq!(
                PolarComparableGaussianRational(x.clone())
                    .cmp(&PolarComparableGaussianRational(y.clone())),
                i.cmp(&j)
            );
        }
    }
    let set: BTreeSet<PolarComparableGaussianRational> = xs
        .iter()
        .rev()
        .cloned()
        .map(PolarComparableGaussianRational)
        .collect();
    assert_eq!(
        set.into_iter().map(|x| x.0.to_string()).collect::<Vec<_>>(),
        strings
    );
}

// The argument in (-pi, pi], computed with floating point; exact enough to order small values.
fn argument(x: &GaussianRational) -> f64 {
    let a = i32::try_from(&x.real()).unwrap();
    let b = i32::try_from(&x.imaginary()).unwrap();
    f64::from(b).atan2(f64::from(a))
}

#[test]
fn polar_cmp_properties() {
    gaussian_rational_pair_gen().test_properties(|(x, y)| {
        let ord =
            PolarComparableGaussianRationalRef(&x).cmp(&PolarComparableGaussianRationalRef(&y));
        assert_eq!(
            PolarComparableGaussianRational(x.clone())
                .cmp(&PolarComparableGaussianRational(y.clone())),
            ord
        );
        assert_eq!(
            PolarComparableGaussianRationalRef(&y).cmp(&PolarComparableGaussianRationalRef(&x)),
            ord.reverse()
        );
        assert_eq!(ord == Equal, x == y);
        let norm_ord = (&x).abs_squared().cmp(&(&y).abs_squared());
        if norm_ord != Equal {
            assert_eq!(ord, norm_ord);
        }
    });

    gaussian_rational_gen().test_properties(|x| {
        let r = PolarComparableGaussianRationalRef(&x);
        assert_eq!(r.cmp(&r), Equal);
        // The associates and the conjugate have the same norm, so these exercise the argument
        // comparison; in (-pi, pi], -x comes after x exactly when x's argument is at most 0.
        if x != 0u32 {
            let negative = -&x;
            let upper = x.imaginary() > 0u32 || x.imaginary() == 0u32 && x.real() < 0u32;
            assert_eq!(
                r.cmp(&PolarComparableGaussianRationalRef(&negative)),
                if upper { Greater } else { Less }
            );
            let conjugate = (&x).conjugate();
            let ord = r.cmp(&PolarComparableGaussianRationalRef(&conjugate));
            assert_eq!(ord == Equal, x.imaginary() == 0u32);
            let rotated = (&x).mul_i();
            assert_ne!(r.cmp(&PolarComparableGaussianRationalRef(&rotated)), Equal);
        }
    });

    gaussian_rational_triple_gen().test_properties(|(x, y, z)| {
        let (x, y, z) = (
            PolarComparableGaussianRationalRef(&x),
            PolarComparableGaussianRationalRef(&y),
            PolarComparableGaussianRationalRef(&z),
        );
        if x < y && y < z {
            assert!(x < z);
        } else if x > y && y > z {
            assert!(x > z);
        }
    });

    // Against floating-point arguments, for every pair of values with parts of at most 12 in
    // absolute value.
    let mut xs = Vec::new();
    for a in -12i32..=12 {
        for b in -12i32..=12 {
            xs.push(GaussianRational::from(GaussianInteger {
                real: Integer::from(a),
                imaginary: Integer::from(b),
            }));
        }
    }
    for x in &xs {
        for y in &xs {
            let expected = x.abs_squared().cmp(&y.abs_squared()).then_with(|| {
                if *x == 0u32 {
                    Equal
                } else {
                    argument(x).partial_cmp(&argument(y)).unwrap()
                }
            });
            assert_eq!(
                PolarComparableGaussianRationalRef(x).cmp(&PolarComparableGaussianRationalRef(y)),
                expected,
                "{x} {y}"
            );
        }
    }
}
