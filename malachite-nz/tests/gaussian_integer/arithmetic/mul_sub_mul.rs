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
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::test_util::gaussian_integer::arithmetic::mul::gaussian_integer_mul_naive;
use malachite_nz::test_util::generators::{
    gaussian_integer_pair_gen, gaussian_integer_quadruple_gen, integer_quadruple_gen,
};
use std::str::FromStr;

#[test]
fn test_mul_sub_mul() {
    fn test(x: &str, y: &str, z: &str, w: &str, out: &str) {
        let x = GaussianInteger::from_str(x).unwrap();
        let y = GaussianInteger::from_str(y).unwrap();
        let z = GaussianInteger::from_str(z).unwrap();
        let w = GaussianInteger::from_str(w).unwrap();

        let r = x.clone().mul_sub_mul(y.clone(), z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_sub_mul(y.clone(), z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_sub_mul(y.clone(), &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_sub_mul(y.clone(), &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_sub_mul(&y, z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_sub_mul(&y, z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_sub_mul(&y, &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_sub_mul(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = (&x).mul_sub_mul(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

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
    test("2-3i", "0", "-1+4i", "5+2i", "13-18i");
    test("2-3i", "-1+4i", "0", "5+2i", "10+11i");
    // - parts that fit in signed words
    test("i", "i", "i", "i", "0");
    test("2-3i", "-1+4i", "5+2i", "1-i", "3+14i");
    test("2-3i", "2+3i", "1+i", "1-i", "11");
    test(
        "-9223372036854775808-9223372036854775808i",
        "-9223372036854775808-9223372036854775808i",
        "-9223372036854775808-9223372036854775808i",
        "9223372036854775807-9223372036854775808i",
        "170141183460469231722463931679029329920+170141183460469231722463931679029329920i",
    );
    test(
        "-9223372036854775808-9223372036854775808i",
        "9223372036854775807-9223372036854775808i",
        "-9223372036854775808-9223372036854775808i",
        "9223372036854775807-9223372036854775808i",
        "0",
    );
    // - a part of z or w that does not
    test(
        "2-3i",
        "5+2i",
        "1000000000000000000000+i",
        "2-3i",
        "-1999999999999999999987+2999999999999999999987i",
    );
    test(
        "2-3i",
        "5+2i",
        "2-3i",
        "-3+1000000000000000000001i",
        "-2999999999999999999981-2000000000000000000022i",
    );
    test(
        "1000000000000000000000+i",
        "-3+1000000000000000000001i",
        "123456789012345678901234567890-987654321098765432109876543210i",
        "2-3i",
        "2716049381271604938527160493849+1000000000002345679010234567900923456790087i",
    );
    // - the same, with z equal to w
    test(
        "2-3i",
        "5+2i",
        "1000000000000000000000+i",
        "1000000000000000000000+i",
        "-999999999999999999999999999999999999999983-2000000000000000000011i",
    );
    test(
        "-3+1000000000000000000001i",
        "-3+1000000000000000000001i",
        "-3+1000000000000000000001i",
        "-3+1000000000000000000001i",
        "0",
    );
}

fn mul_sub_mul_properties_helper(
    x: &GaussianInteger,
    y: &GaussianInteger,
    z: &GaussianInteger,
    w: &GaussianInteger,
) {
    let r = x.mul_sub_mul(y, z, w);
    assert!(r.real.is_valid());
    assert!(r.imaginary.is_valid());
    assert_eq!(
        r,
        gaussian_integer_mul_naive(x, y) - gaussian_integer_mul_naive(z, w)
    );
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
    assert_eq!(x.mul_sub_mul(y, x, y), GaussianInteger::ZERO);
}

#[test]
fn mul_sub_mul_properties() {
    gaussian_integer_quadruple_gen().test_properties(|(x, y, z, w)| {
        mul_sub_mul_properties_helper(&x, &y, &z, &w);
    });

    gaussian_integer_pair_gen().test_properties(|(x, y)| {
        assert_eq!(
            (&x).mul_sub_mul(&y, &GaussianInteger::ZERO, &GaussianInteger::ONE),
            &x * &y
        );
        assert_eq!(
            (&GaussianInteger::ZERO).mul_sub_mul(&GaussianInteger::ONE, &x, &y),
            -(&x * &y)
        );
        assert_eq!(
            (&x).mul_sub_mul(&GaussianInteger::ONE, &y, &GaussianInteger::ONE),
            &x - &y
        );
    });

    integer_quadruple_gen().test_properties(|(x, y, z, w)| {
        assert_eq!(
            GaussianInteger::from(x.clone()).mul_sub_mul(
                GaussianInteger::from(y.clone()),
                GaussianInteger::from(z.clone()),
                GaussianInteger::from(w.clone())
            ),
            GaussianInteger::from(x.mul_sub_mul(y, z, w))
        );
    });
}

#[test]
fn mul_sub_mul_large_properties() {
    // Large inputs make the products use the Karatsuba method, which the default configuration
    // rarely reaches.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 2048);
    gaussian_integer_quadruple_gen().test_properties_with_config(&config, |(x, y, z, w)| {
        mul_sub_mul_properties_helper(&x, &y, &z, &w);
    });
}
