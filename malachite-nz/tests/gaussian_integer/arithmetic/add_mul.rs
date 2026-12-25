// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{
    AddMul, AddMulAssign, Conjugate, PowerOf2, Square, SubMul,
};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::test_util::gaussian_integer::arithmetic::mul::gaussian_integer_mul_naive;
use malachite_nz::test_util::generators::{
    gaussian_integer_pair_gen, gaussian_integer_triple_gen, integer_triple_gen,
};
use std::str::FromStr;

#[test]
fn test_add_mul() {
    fn test(x: &str, y: &str, z: &str, out: &str) {
        let x = GaussianInteger::from_str(x).unwrap();
        let y = GaussianInteger::from_str(y).unwrap();
        let z = GaussianInteger::from_str(z).unwrap();

        let r = x.clone().add_mul(y.clone(), z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().add_mul(y.clone(), &z);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().add_mul(&y, z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = x.clone().add_mul(&y, &z);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let r = (&x).add_mul(&y, &z);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.add_mul_assign(y.clone(), z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.add_mul_assign(y.clone(), &z);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.add_mul_assign(&y, z.clone());
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        let mut r = x.clone();
        r.add_mul_assign(&y, &z);
        assert_eq!(r.to_string(), out);
        assert!(r.real.is_valid());
        assert!(r.imaginary.is_valid());

        // The last two arguments may be the same object, which is then squared.
        if y == z {
            assert_eq!((&x).add_mul(&y, &y).to_string(), out);
            let mut r = x;
            r.add_mul_assign(&y, &y);
            assert_eq!(r.to_string(), out);
        }
    }
    // - zeros
    test("0", "0", "0", "0");
    test("2-3i", "0", "-1+4i", "2-3i");
    test("2-3i", "-1+4i", "0", "2-3i");
    test("0", "2-3i", "-1+4i", "10+11i");
    // - a real product, and an imaginary one
    test("1", "i", "i", "0");
    test("5", "2-3i", "2+3i", "18");
    test("i", "1+i", "1+i", "3i");
    // - parts of y and z that fit in signed words
    test("2-3i", "-1+4i", "5+2i", "-11+15i");
    test("-13+18i", "-1+4i", "5+2i", "-26+36i");
    test("13-18i", "-1+4i", "5+2i", "0");
    test(
        "1+i",
        "-9223372036854775808-9223372036854775808i",
        "-9223372036854775808-9223372036854775808i",
        "1+170141183460469231731687303715884105729i",
    );
    test(
        "-1",
        "-9223372036854775808-9223372036854775808i",
        "9223372036854775807-9223372036854775808i",
        "-170141183460469231722463931679029329921+9223372036854775808i",
    );
    test(
        "123456789012345678901234567890-987654321098765432109876543210i",
        "9223372036854775807-9223372036854775808i",
        "2-3i",
        "123456789003122306864379792080-987654321144882292294150422247i",
    );
    // - a part of y or z that does not
    test(
        "2-3i",
        "1000000000000000000000+i",
        "2-3i",
        "2000000000000000000005-3000000000000000000001i",
    );
    test(
        "2-3i",
        "2-3i",
        "-3+1000000000000000000001i",
        "2999999999999999999999+2000000000000000000008i",
    );
    test(
        "123456789012345678901234567890-987654321098765432109876543210i",
        "1000000000000000000000+i",
        "-3+1000000000000000000001i",
        "123456785012345678901234567889+999999999999012345679901234567890123456787i",
    );
    test(
        "0",
        "-3+1000000000000000000001i",
        "123456789012345678901234567890-987654321098765432109876543210i",
        "987654321098765432110493827164061728395406172839540\
        +123456789012345678904320987642308641975230864197520i",
    );
    // - the same, with y equal to z
    test(
        "2-3i",
        "1000000000000000000000+i",
        "1000000000000000000000+i",
        "1000000000000000000000000000000000000000001+1999999999999999999997i",
    );
    test(
        "123456789012345678901234567890-987654321098765432109876543210i",
        "-3+1000000000000000000001i",
        "-3+1000000000000000000001i",
        "-999999999999876543212987654321098765432102-987654327098765432109876543216i",
    );
}

fn add_mul_properties_helper(x: &GaussianInteger, y: &GaussianInteger, z: &GaussianInteger) {
    let r = x.add_mul(y, z);
    assert!(r.real.is_valid());
    assert!(r.imaginary.is_valid());
    assert_eq!(r, x + gaussian_integer_mul_naive(y, z));
    assert_eq!(x.clone().add_mul(y.clone(), z.clone()), r);
    assert_eq!(x.clone().add_mul(y.clone(), z), r);
    assert_eq!(x.clone().add_mul(y, z.clone()), r);
    assert_eq!(x.clone().add_mul(y, z), r);
    let mut a = x.clone();
    a.add_mul_assign(y.clone(), z.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.add_mul_assign(y.clone(), z);
    assert_eq!(a, r);
    let mut a = x.clone();
    a.add_mul_assign(y, z.clone());
    assert_eq!(a, r);
    let mut a = x.clone();
    a.add_mul_assign(y, z);
    assert_eq!(a, r);

    assert_eq!(x.add_mul(z, y), r);
    assert_eq!((-x).add_mul(&-y, z), -&r);
    assert_eq!(x.sub_mul(&-y, z), r);
    assert_eq!(
        x.conjugate().add_mul(&y.conjugate(), &z.conjugate()),
        (&r).conjugate()
    );
    // Undoing the operation
    assert_eq!((&r).sub_mul(y, z), *x);
    // The last two arguments are the same object.
    assert_eq!(x.add_mul(y, y), x + y.square());
    let mut a = x.clone();
    a.add_mul_assign(y, y);
    assert_eq!(a, x + y.square());
}

#[test]
fn add_mul_properties() {
    gaussian_integer_triple_gen().test_properties(|(x, y, z)| {
        add_mul_properties_helper(&x, &y, &z);
    });

    gaussian_integer_pair_gen().test_properties(|(x, y)| {
        assert_eq!((&x).add_mul(&y, &GaussianInteger::ZERO), x);
        assert_eq!((&x).add_mul(&y, &GaussianInteger::ONE), &x + &y);
        assert_eq!((&GaussianInteger::ZERO).add_mul(&x, &y), &x * &y);
    });

    integer_triple_gen().test_properties(|(x, y, z)| {
        assert_eq!(
            GaussianInteger::from(x.clone()).add_mul(
                GaussianInteger::from(y.clone()),
                GaussianInteger::from(z.clone())
            ),
            GaussianInteger::from(x.add_mul(y, z))
        );
    });
}

#[test]
fn add_mul_large_properties() {
    // Large inputs make the products use the Karatsuba method, which the default configuration
    // rarely reaches.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 2048);
    gaussian_integer_triple_gen().test_properties_with_config(&config, |(x, y, z)| {
        add_mul_properties_helper(&x, &y, &z);
    });
}

#[test]
fn test_add_mul_karatsuba() {
    let gi = |real, imaginary| GaussianInteger { real, imaginary };
    let big = |bits: u64, tweak: i64| Integer::power_of_2(bits) + Integer::from(tweak);
    let x = gi(big(1000, 7), big(300, -9));
    let y = gi(big(900, 3), -big(901, 17));
    // - y and z are both large and balanced, so their product uses the Karatsuba method
    add_mul_properties_helper(&x, &y, &gi(big(950, -1), big(949, 12345)));
    // - z is large but unbalanced, so the four products are accumulated
    add_mul_properties_helper(&x, &y, &gi(big(950, -1), Integer::from(-2)));
}
