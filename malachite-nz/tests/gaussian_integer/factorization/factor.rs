// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{
    AbsSquared, CanonicalUnitIPow, MulIPow, Pow, UnsignedAbs,
};
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::{Factor, IsPrime};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::gaussian_integer::{GaussianInteger, PolarComparableGaussianIntegerRef};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::gaussian_integer_gen_var_3;
use std::panic::catch_unwind;
use std::str::FromStr;

#[test]
fn test_factor() {
    let test = |s, out| {
        assert_eq!(
            GaussianInteger::from_str(s).unwrap().factor().to_string(),
            out
        );
    };
    test("1", "1");
    test("i", "i");
    test("-1", "-1");
    test("-i", "-i");
    test("2", "-i×(1+i)^2");
    test("3", "3");
    test("-3", "-1×3");
    test("3i", "i×3");
    test("5", "(2-i)×(2+i)");
    test("1+i", "(1+i)");
    test("1-i", "-i×(1+i)");
    test("2+i", "(2+i)");
    test("1+2i", "i×(2-i)");
    test("6", "-i×(1+i)^2×3");
    test("100", "-1×(1+i)^4×(2-i)^2×(2+i)^2");
    test("-7+24i", "(2+i)^4");
    test("1000000007", "1000000007");
    // a prime in both the content and the primitive part
    test("10+5i", "(2-i)×(2+i)^2");
    test("4+2i", "-i×(1+i)^2×(2+i)");
    test(
        "123456789+987654321i",
        "(1+i)×3^2×(13+8i)×(551-366i)×(5945+4964i)",
    );
}

#[test]
fn factor_fail() {
    assert_panic!(GaussianInteger::from_str("0").unwrap().factor());
}

fn factor_properties_helper(n: &GaussianInteger) {
    let factors = n.factor();
    let k = factors.unit_i_pow();
    assert!(k < 4);
    let mut product = GaussianInteger::from(Integer::ONE).mul_i_pow(u64::from(k));
    let mut norm_product = Natural::ONE;
    let mut previous: Option<(Natural, GaussianInteger)> = None;
    for (p, e) in &factors {
        assert!(p.is_prime());
        assert_eq!(p.canonical_unit_i_pow(), 0);
        assert_ne!(*e, 0);
        let norm = p.abs_squared().unsigned_abs();
        if let Some((previous_norm, previous_p)) = previous {
            assert!((&previous_norm, &previous_p.imaginary) < (&norm, &p.imaginary));
            assert!(
                PolarComparableGaussianIntegerRef(&previous_p)
                    < PolarComparableGaussianIntegerRef(p)
            );
        }
        norm_product *= (&norm).pow(*e);
        previous = Some((norm, p.clone()));
        product *= p.pow(*e);
    }
    assert_eq!(product, *n);
    assert_eq!(norm_product, n.abs_squared().unsigned_abs());
    assert_eq!(factors.len(), (&factors).into_iter().count());
    assert_eq!(factors.is_empty(), factors.iter().next().is_none());
    assert_eq!(
        factors.clone().into_iter().collect::<Vec<_>>(),
        factors.iter().cloned().collect::<Vec<_>>()
    );
}

#[test]
fn factor_properties() {
    // Small parts, so that the norms factor quickly in debug builds.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 16);
    gaussian_integer_gen_var_3()
        .test_properties_with_config(&config, |n| factor_properties_helper(&n));

    for a in -30i32..=30 {
        for b in -30i32..=30 {
            if a != 0 || b != 0 {
                factor_properties_helper(&GaussianInteger {
                    real: Integer::from(a),
                    imaginary: Integer::from(b),
                });
            }
        }
    }
}
