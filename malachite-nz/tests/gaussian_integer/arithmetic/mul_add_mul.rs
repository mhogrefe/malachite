// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{
    AddMul, Conjugate, MulAddMul, MulAddMulAssign, MulSubMul, Square,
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
fn test_mul_add_mul() {
    fn test(x: &str, y: &str, z: &str, w: &str, out: &str) {
        let x = GaussianInteger::from_str(x).unwrap();
        let y = GaussianInteger::from_str(y).unwrap();
        let z = GaussianInteger::from_str(z).unwrap();
        let w = GaussianInteger::from_str(w).unwrap();

        let r = x.clone().mul_add_mul(y.clone(), z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_add_mul(y.clone(), z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_add_mul(y.clone(), &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_add_mul(y.clone(), &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_add_mul(&y, z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_add_mul(&y, z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_add_mul(&y, &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().mul_add_mul(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = (&x).mul_add_mul(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(&y, z.clone(), w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(&y, z.clone(), &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(&y, &z, w.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.mul_add_mul_assign(&y, &z, &w);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        // The last two arguments may be the same object, which is then squared.
        if z == w {
            assert_eq!((&x).mul_add_mul(&y, &z, &z).to_string(), out);
            let mut r = x;
            r.mul_add_mul_assign(&y, &z, &z);
            assert_eq!(r.to_string(), out);
        }
    }
    // - zeros
    test("0", "0", "0", "0", "0");
    test("2-3i", "0", "-1+4i", "5+2i", "-13+18i");
    test("2-3i", "-1+4i", "0", "5+2i", "10+11i");
    // - parts that fit in signed words
    test("i", "i", "i", "i", "-2");
    test("2-3i", "-1+4i", "5+2i", "1-i", "17+8i");
    test("2-3i", "2+3i", "1+i", "1-i", "15");
    test(
        "-9223372036854775808-9223372036854775808i",
        "-9223372036854775808-9223372036854775808i",
        "-9223372036854775808-9223372036854775808i",
        "9223372036854775807-9223372036854775808i",
        "-170141183460469231722463931679029329920+170141183460469231740910675752738881536i",
    );
    test(
        "-9223372036854775808-9223372036854775808i",
        "9223372036854775807-9223372036854775808i",
        "-9223372036854775808-9223372036854775808i",
        "9223372036854775807-9223372036854775808i",
        "-340282366920938463444927863358058659840+18446744073709551616i",
    );
    // - a part of z or w that does not
    test(
        "2-3i",
        "5+2i",
        "1000000000000000000000+i",
        "2-3i",
        "2000000000000000000019-3000000000000000000009i",
    );
    test(
        "2-3i",
        "5+2i",
        "2-3i",
        "-3+1000000000000000000001i",
        "3000000000000000000013+2000000000000000000000i",
    );
    test(
        "1000000000000000000000+i",
        "-3+1000000000000000000001i",
        "123456789012345678901234567890-987654321098765432109876543210i",
        "2-3i",
        "-2716049389271604938527160493851+999999999997654320991765432099076543209907i",
    );
    // - the same, with z equal to w
    test(
        "2-3i",
        "5+2i",
        "1000000000000000000000+i",
        "1000000000000000000000+i",
        "1000000000000000000000000000000000000000015+1999999999999999999989i",
    );
    test(
        "-3+1000000000000000000001i",
        "-3+1000000000000000000001i",
        "-3+1000000000000000000001i",
        "-3+1000000000000000000001i",
        "-2000000000000000000003999999999999999999984-12000000000000000000012i",
    );
}

fn mul_add_mul_properties_helper(
    x: &GaussianInteger,
    y: &GaussianInteger,
    z: &GaussianInteger,
    w: &GaussianInteger,
) {
    let r = x.mul_add_mul(y, z, w);
    assert!(r.real.is_valid());
    assert!(r.imaginary.is_valid());
    assert_eq!(
        r,
        gaussian_integer_mul_naive(x, y) + gaussian_integer_mul_naive(z, w)
    );
    assert_eq!(x.clone().mul_add_mul(y.clone(), z.clone(), w.clone()), r);
    assert_eq!(x.clone().mul_add_mul(y.clone(), z.clone(), w), r);
    assert_eq!(x.clone().mul_add_mul(y.clone(), z, w.clone()), r);
    assert_eq!(x.clone().mul_add_mul(y.clone(), z, w), r);
    assert_eq!(x.clone().mul_add_mul(y, z.clone(), w.clone()), r);
    assert_eq!(x.clone().mul_add_mul(y, z.clone(), w), r);
    assert_eq!(x.clone().mul_add_mul(y, z, w.clone()), r);
    assert_eq!(x.clone().mul_add_mul(y, z, w), r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y.clone(), z.clone(), w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y.clone(), z.clone(), w);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y.clone(), z, w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y.clone(), z, w);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y, z.clone(), w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y, z.clone(), w);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y, z, w.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.mul_add_mul_assign(y, z, w);
    assert_eq!(a, r);

    assert_eq!(y.mul_add_mul(x, w, z), r);
    assert_eq!(z.mul_add_mul(w, x, y), r);
    assert_eq!(x.mul_sub_mul(y, &-z, w), r);
    assert_eq!(
        x.conjugate()
            .mul_add_mul(&y.conjugate(), &z.conjugate(), &w.conjugate()),
        (&r).conjugate()
    );
    assert_eq!((x * y).add_mul(z, w), r);
    assert_eq!(x.mul_add_mul(y, z, z), (x * y) + z.square());
    assert_eq!(x.mul_add_mul(y, x, y), (x * y) << 1u32);
}

#[test]
fn mul_add_mul_properties() {
    gaussian_integer_quadruple_gen().test_properties(|(x, y, z, w)| {
        mul_add_mul_properties_helper(&x, &y, &z, &w);
    });

    gaussian_integer_pair_gen().test_properties(|(x, y)| {
        assert_eq!(
            (&x).mul_add_mul(&y, &GaussianInteger::ZERO, &GaussianInteger::ONE),
            &x * &y
        );
        assert_eq!(
            (&GaussianInteger::ZERO).mul_add_mul(&GaussianInteger::ONE, &x, &y),
            &x * &y
        );
        assert_eq!(
            (&x).mul_add_mul(&GaussianInteger::ONE, &y, &GaussianInteger::ONE),
            &x + &y
        );
    });

    integer_quadruple_gen().test_properties(|(x, y, z, w)| {
        assert_eq!(
            GaussianInteger::from(x.clone()).mul_add_mul(
                GaussianInteger::from(y.clone()),
                GaussianInteger::from(z.clone()),
                GaussianInteger::from(w.clone())
            ),
            GaussianInteger::from(x.mul_add_mul(y, z, w))
        );
    });
}

#[test]
fn mul_add_mul_large_properties() {
    // Large inputs make the products use the Karatsuba method, which the default configuration
    // rarely reaches.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 2048);
    gaussian_integer_quadruple_gen().test_properties_with_config(&config, |(x, y, z, w)| {
        mul_add_mul_properties_helper(&x, &y, &z, &w);
    });
}
