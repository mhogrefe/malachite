// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{AddMul, Conjugate, Square, SubMul, SubMulAssign};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_nz::test_util::generators::gaussian_integer_triple_gen;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::{
    gaussian_rational_pair_gen, gaussian_rational_triple_gen, rational_triple_gen,
};
use std::str::FromStr;

#[test]
fn test_sub_mul() {
    fn test(x: &str, y: &str, z: &str, out: &str) {
        let x = GaussianRational::from_str(x).unwrap();
        let y = GaussianRational::from_str(y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();

        let r = x.clone().sub_mul(y.clone(), z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().sub_mul(y.clone(), &z);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().sub_mul(&y, z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().sub_mul(&y, &z);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = (&x).sub_mul(&y, &z);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.sub_mul_assign(y.clone(), z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.sub_mul_assign(y.clone(), &z);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.sub_mul_assign(&y, z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.sub_mul_assign(&y, &z);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        // The last two arguments may be the same object, which is then squared.
        if y == z {
            assert_eq!((&x).sub_mul(&y, &y).to_string(), out);
            let mut r = x;
            r.sub_mul_assign(&y, &y);
            assert_eq!(r.to_string(), out);
        }
    }
    // - zeros
    test("0", "0", "0", "0");
    test("1/2+i/2", "0", "2/3-5i/6", "1/2+i/2");
    test("1/2+i/2", "2/3-5i/6", "0", "1/2+i/2");
    test("0", "1/2+i/2", "1/3-i/3", "-1/3");
    // - integers
    test("2-3i", "-1+4i", "5+2i", "15-21i");
    // - coprime denominators
    test("1/2+i/2", "2/3-5i/7", "3-i/5", "-19/14+583i/210");
    test("1/7", "i/2", "i/2", "11/28");
    // - denominators that share a factor
    test("1/2+i/2", "2/3-5i/6", "3-i/4", "-31/24+19i/6");
    test("1/4", "i/2", "i/2", "1/2");
    test("-1/4", "i/2", "i/2", "0");
    test("5/6-i/6", "1/2+i/2", "1/3-i/3", "1/2-i/6");
    test("-1/3", "1/2+i/2", "1/3-i/3", "-2/3");
    test("1/3", "1/2+i/2", "1/3-i/3", "0");
    // - y equal to z
    test("1/2+i/3", "2/3-5i/6", "2/3-5i/6", "3/4+13i/9");
}

fn sub_mul_properties_helper(x: &GaussianRational, y: &GaussianRational, z: &GaussianRational) {
    let r = x.sub_mul(y, z);
    assert!(r.is_valid());
    assert_eq!(r, x - y * z);
    assert_eq!(x.clone().sub_mul(y.clone(), z.clone()), r);
    assert_eq!(x.clone().sub_mul(y.clone(), z), r);
    assert_eq!(x.clone().sub_mul(y, z.clone()), r);
    assert_eq!(x.clone().sub_mul(y, z), r);
    let mut a = x.clone();
    a.sub_mul_assign(y.clone(), z.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.sub_mul_assign(y.clone(), z);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.sub_mul_assign(y, z.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.sub_mul_assign(y, z);
    assert_eq!(a, r);

    assert_eq!(x.sub_mul(z, y), r);
    assert_eq!((-x).sub_mul(&-y, z), -&r);
    assert_eq!(x.add_mul(&-y, z), r);
    assert_eq!(
        x.conjugate().sub_mul(&y.conjugate(), &z.conjugate()),
        (&r).conjugate()
    );
    // Undoing the operation
    assert_eq!((&r).add_mul(y, z), *x);
    // The last two arguments are the same object.
    assert_eq!(x.sub_mul(y, y), x - y.square());
    let mut a = x.clone();
    a.sub_mul_assign(y, y);
    assert_eq!(a, x - y.square());
}

#[test]
fn sub_mul_properties() {
    gaussian_rational_triple_gen().test_properties(|(x, y, z)| {
        sub_mul_properties_helper(&x, &y, &z);
    });

    gaussian_rational_pair_gen().test_properties(|(x, y)| {
        assert_eq!((&x).sub_mul(&y, &GaussianRational::ZERO), x);
        assert_eq!((&x).sub_mul(&y, &GaussianRational::ONE), &x - &y);
        assert_eq!((&GaussianRational::ZERO).sub_mul(&x, &y), -(&x * &y));
    });

    rational_triple_gen().test_properties(|(x, y, z)| {
        assert_eq!(
            GaussianRational::from(x.clone()).sub_mul(
                GaussianRational::from(y.clone()),
                GaussianRational::from(z.clone())
            ),
            GaussianRational::from(x.sub_mul(y, z))
        );
    });

    gaussian_integer_triple_gen().test_properties(|(x, y, z)| {
        assert_eq!(
            GaussianRational::from(x.clone()).sub_mul(
                GaussianRational::from(y.clone()),
                GaussianRational::from(z.clone())
            ),
            GaussianRational::from(x.sub_mul(y, z))
        );
    });
}
