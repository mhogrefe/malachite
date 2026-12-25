// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{
    Conjugate, ProjectToRiemannSphere, ProjectToRiemannSphereAssign,
};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

#[test]
fn test_project_to_riemann_sphere() {
    let test = |s, out: &str| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.project_to_riemann_sphere_assign();
        for z in [(&x).project_to_riemann_sphere(), x.project_to_riemann_sphere(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        }
    };
    test("0.0", "0.0");
    test("-0.0-0.0i", "0.0");
    test("0.33333333-2.7182818i", "0.333333328-2.71828181i");
    test("NaN", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "1.0+NaN*i");
    test("Infinity", "Infinity");
    test("-Infinity", "Infinity");
    test("-Infinity-0.0i", "Infinity");
    test("Infinity-1.5i", "Infinity");
    test("Infinity*i", "Infinity");
    test("-Infinity*i", "Infinity");
    test("2.0-Infinity*i", "Infinity");
    test("Infinity+NaN*i", "Infinity");
    test("NaN+Infinity*i", "Infinity");
    test("NaN-Infinity*i", "Infinity");
    test("-Infinity-Infinity*i", "Infinity");
}

#[test]
fn project_to_riemann_sphere_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        let z = (&x).project_to_riemann_sphere();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().project_to_riemann_sphere()),
            ComparableComplexBigExponentFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.project_to_riemann_sphere_assign();
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        // - idempotent
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&z).project_to_riemann_sphere()),
            ComparableComplexBigExponentFloatRef(&z)
        );
        if x.real.is_infinite() || x.imaginary.is_infinite() {
            assert!(z.real.is_infinite() && z.real.is_sign_positive());
            assert_eq!(z.imaginary, 0u32);
        } else {
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&x)
            );
        }
        // - the conjugate's projection is the projection's conjugate
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).conjugate().project_to_riemann_sphere()),
            ComparableComplexBigExponentFloatRef(&z.conjugate())
        );
    });
}
