// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{
    Conjugate, MulAddMul, MulSubMul, MulSubMulAssign, Square, SubMul,
};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_nz::test_util::generators::gaussian_integer_quadruple_gen;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::{
    gaussian_rational_pair_gen, gaussian_rational_quadruple_gen, rational_quadruple_gen,
};
use std::str::FromStr;

#[test]
fn test_mul_sub_mul() {
    fn test(x: &str, y: &str, z: &str, w: &str, out: &str) {
        let x = GaussianRational::from_str(x).unwrap();
        let y = GaussianRational::from_str(y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();
        let w = GaussianRational::from_str(w).unwrap();

        let r = x.clone().mul_sub_mul(y.clone(), z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().mul_sub_mul(y.clone(), z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().mul_sub_mul(y.clone(), &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().mul_sub_mul(y.clone(), &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().mul_sub_mul(&y, z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().mul_sub_mul(&y, z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().mul_sub_mul(&y, &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = x.clone().mul_sub_mul(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let r = (&x).mul_sub_mul(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.is_valid());

        // The last two arguments may be the same object, which is then squared.
        if z == w {
            assert_eq!((&x).mul_sub_mul(&y, &z, &z).to_string(), out);
            let mut r = x;
            r.mul_sub_mul_assign(&y, &z, &z);
            assert_eq!(r.to_string(), out);
        }
    }
    // - zeros
    test("0", "0", "0", "0", "0");
    test("1/2+i/2", "0", "2/3-5i/6", "3", "-2+5i/2");
    test("1/2+i/2", "2/3-5i/6", "3", "0", "3/4-i/12");
    // - integers
    test("2-3i", "-1+4i", "5+2i", "1-i", "3+14i");
    // - products with coprime denominators
    test("1/2+i/2", "1/5", "i/3", "1/7-i", "-7/30+11i/210");
    // - products whose denominators share a factor
    test("1/2+i/2", "2/3-5i/6", "3-i/4", "1/3+2i", "-3/4-6i");
    test("1/2+i/2", "1/3-i/3", "1/2-i/2", "1/3+i/3", "0");
    test("i/2", "i/2", "1/2", "1/2", "-1/2");
    // - all four equal
    test("2/3-5i/6", "2/3-5i/6", "2/3-5i/6", "2/3-5i/6", "0");
}

fn mul_sub_mul_properties_helper(
    x: &GaussianRational,
    y: &GaussianRational,
    z: &GaussianRational,
    w: &GaussianRational,
) {
    let r = x.mul_sub_mul(y, z, w);
    assert!(r.is_valid());
    assert_eq!(r, x * y - z * w);
    assert_eq!(x.clone().mul_sub_mul(y.clone(), z.clone(), w.clone()), r);
    assert_eq!(x.clone().mul_sub_mul(y.clone(), z.clone(), w), r);
    assert_eq!(x.clone().mul_sub_mul(y.clone(), z, w.clone()), r);
    assert_eq!(x.clone().mul_sub_mul(y.clone(), z, w), r);
    assert_eq!(x.clone().mul_sub_mul(y, z.clone(), w.clone()), r);
    assert_eq!(x.clone().mul_sub_mul(y, z.clone(), w), r);
    assert_eq!(x.clone().mul_sub_mul(y, z, w.clone()), r);
    assert_eq!(x.clone().mul_sub_mul(y, z, w), r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y.clone(), z.clone(), w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y.clone(), z.clone(), w);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y.clone(), z, w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y.clone(), z, w);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y, z.clone(), w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y, z.clone(), w);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y, z, w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_sub_mul_assign(y, z, w);
    assert_eq!(a, r);

    assert_eq!(y.mul_sub_mul(x, w, z), r);
    assert_eq!(z.mul_sub_mul(w, x, y), -&r);
    assert_eq!(x.mul_add_mul(y, &-z, w), r);
    assert_eq!(
        x.conjugate()
            .mul_sub_mul(&y.conjugate(), &z.conjugate(), &w.conjugate()),
        (&r).conjugate()
    );
    assert_eq!((x * y).sub_mul(z, w), r);
    assert_eq!(x.mul_sub_mul(y, z, z), (x * y) - z.square());
    assert_eq!(x.mul_sub_mul(y, x, y), GaussianRational::ZERO);
}

#[test]
fn mul_sub_mul_properties() {
    gaussian_rational_quadruple_gen().test_properties(|(x, y, z, w)| {
        mul_sub_mul_properties_helper(&x, &y, &z, &w);
    });

    gaussian_rational_pair_gen().test_properties(|(x, y)| {
        assert_eq!(
            (&x).mul_sub_mul(&y, &GaussianRational::ZERO, &GaussianRational::ONE),
            &x * &y
        );
        assert_eq!(
            (&GaussianRational::ZERO).mul_sub_mul(&GaussianRational::ONE, &x, &y),
            -(&x * &y)
        );
        assert_eq!(
            (&x).mul_sub_mul(&GaussianRational::ONE, &y, &GaussianRational::ONE),
            &x - &y
        );
    });

    rational_quadruple_gen().test_properties(|(x, y, z, w)| {
        assert_eq!(
            GaussianRational::from(x.clone()).mul_sub_mul(
                GaussianRational::from(y.clone()),
                GaussianRational::from(z.clone()),
                GaussianRational::from(w.clone())
            ),
            GaussianRational::from(x.mul_sub_mul(y, z, w))
        );
    });

    gaussian_integer_quadruple_gen().test_properties(|(x, y, z, w)| {
        assert_eq!(
            GaussianRational::from(x.clone()).mul_sub_mul(
                GaussianRational::from(y.clone()),
                GaussianRational::from(z.clone()),
                GaussianRational::from(w.clone())
            ),
            GaussianRational::from(x.mul_sub_mul(y, z, w))
        );
    });
}
