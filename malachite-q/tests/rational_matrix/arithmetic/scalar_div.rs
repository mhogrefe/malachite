// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::Reciprocal;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_q::Rational;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::test_util::generators::rational_matrix_rational_pair_gen_var_1;

#[test]
fn test_div_scalar() {
    let test = |s, c, out: &str| {
        let a = RationalMatrix::from_str(s).unwrap();
        let c = Rational::from_str(c).unwrap();
        // All four combinations of value and reference, and in place with both.
        let b = &a / &c;
        assert!(b.is_valid());
        assert_eq!(&a / c.clone(), b);
        assert_eq!(a.clone() / &c, b);
        assert_eq!(a.clone() / c.clone(), b);
        let mut x = a.clone();
        x /= &c;
        assert_eq!(x, b);
        let mut x = a;
        x /= c;
        assert_eq!(x, b);
        assert_eq!(b.to_string(), out);
    };
    test("[]_{0,0}", "5", "[]_{0,0}");
    test("[]_{3,0}", "5", "[]_{3,0}");
    test("[1/2, -2/3; 3, 0]", "3/4", "[2/3, -8/9; 4, 0]");
    test("[1/2, -2/3, 3]", "1", "[1/2, -2/3, 3]");
    test("[1/2, -2/3, 3]", "-1", "[-1/2, 2/3, -3]");
    // Each quotient is in lowest terms.
    test("[2/3, 4/5]", "2/15", "[5, 6]");
}

#[test]
#[should_panic]
fn div_scalar_fail() {
    let _ = RationalMatrix::from_str("[1, 2]").unwrap() / Rational::ZERO;
}

#[test]
#[should_panic]
fn div_scalar_fail_empty() {
    let _ = RationalMatrix::from_str("[]_{2,0}").unwrap() / Rational::ZERO;
}

#[test]
#[should_panic]
fn div_assign_scalar_fail() {
    let mut a = RationalMatrix::from_str("[1, 2]").unwrap();
    a /= Rational::ZERO;
}

#[test]
fn div_scalar_properties() {
    rational_matrix_rational_pair_gen_var_1().test_properties(|(a, c)| {
        let b = &a / &c;
        assert!(b.is_valid());
        // The forms agree.
        assert_eq!(&a / c.clone(), b);
        assert_eq!(a.clone() / &c, b);
        assert_eq!(a.clone() / c.clone(), b);
        let mut x = a.clone();
        x /= &c;
        assert_eq!(x, b);
        let mut x = a.clone();
        x /= c.clone();
        assert_eq!(x, b);

        // Element by element, this is the scalar quotient, and the shape is unchanged.
        assert_eq!((b.height(), b.width()), (a.height(), a.width()));
        for (x, y) in a.elements_ref().iter().zip(b.elements_ref()) {
            assert_eq!(*y, x / &c);
        }
        // Dividing is multiplying by the reciprocal, and multiplying back gives the matrix.
        assert_eq!(&a * (&c).reciprocal(), b);
        assert_eq!(&b * &c, a);
        assert_eq!(&a / Rational::ONE, a);
    });
}
