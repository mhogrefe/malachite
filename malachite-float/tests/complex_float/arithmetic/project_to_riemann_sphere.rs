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
use malachite_float::test_util::generators::complex_float_gen;
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

#[test]
fn test_project_to_riemann_sphere() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.project_to_riemann_sphere_assign();
        for z in [(&x).project_to_riemann_sphere(), x.project_to_riemann_sphere(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.0", "0.0");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("0.33333333-2.7182818i", "0.3333333284#27-2.718281806#27i");
    test("NaN", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "1.0#1+NaN*i");
    test("Infinity", "Infinity");
    test("-Infinity", "Infinity");
    test("-Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-1.5i", "Infinity-0.0i");
    test("Infinity*i", "Infinity");
    test("-Infinity*i", "Infinity-0.0i");
    test("2.0-Infinity*i", "Infinity-0.0i");
    test("Infinity+NaN*i", "Infinity");
    test("NaN+Infinity*i", "Infinity");
    test("NaN-Infinity*i", "Infinity-0.0i");
    test("-Infinity-Infinity*i", "Infinity-0.0i");
}

#[test]
fn project_to_riemann_sphere_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).project_to_riemann_sphere();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().project_to_riemann_sphere()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.project_to_riemann_sphere_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        // - idempotent
        assert_eq!(
            ComparableComplexFloatRef(&(&z).project_to_riemann_sphere()),
            ComparableComplexFloatRef(&z)
        );
        if x.real.is_infinite() || x.imaginary.is_infinite() {
            assert!(z.real.is_infinite() && z.real.is_sign_positive());
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(
                z.imaginary.is_sign_negative(),
                x.imaginary.is_sign_negative()
            );
        } else {
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&x));
        }
        // - the conjugate's projection is the projection's conjugate
        if !x.imaginary.is_nan() {
            assert_eq!(
                ComparableComplexFloatRef(&(&x).conjugate().project_to_riemann_sphere()),
                ComparableComplexFloatRef(&z.conjugate())
            );
        }
    });
}
