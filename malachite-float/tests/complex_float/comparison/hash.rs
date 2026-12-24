// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{I, NaN, NegativeI, One, Zero};
use malachite_base::test_util::hash::hash;
use malachite_float::test_util::generators::float_pair_gen;
use malachite_float::{ComparableComplexFloat, ComparableComplexFloatRef, ComplexFloat, Float};

#[test]
fn test_hash() {
    let h = |x: &ComplexFloat| hash(&ComparableComplexFloatRef(x));
    assert_eq!(h(&ComplexFloat::NAN), h(&ComplexFloat::NAN));
    assert_eq!(h(&ComplexFloat::I), h(&ComplexFloat::I));
    assert_ne!(h(&ComplexFloat::ONE), h(&ComplexFloat::ZERO));
    // - the parts are distinguished
    assert_ne!(h(&ComplexFloat::ONE), h(&ComplexFloat::I));
    assert_ne!(h(&ComplexFloat::I), h(&ComplexFloat::NEGATIVE_I));
    assert_eq!(
        hash(&ComparableComplexFloat(ComplexFloat::I)),
        h(&ComplexFloat::I)
    );
    let x = ComplexFloat {
        real: Float::ONE,
        imaginary: Float::ZERO,
    };
    assert_eq!(h(&x), h(&ComplexFloat::ONE));
}

#[test]
fn hash_properties() {
    float_pair_gen().test_properties(|(real, imaginary)| {
        let x = ComplexFloat { real, imaginary };
        let h = hash(&ComparableComplexFloatRef(&x));
        assert_eq!(hash(&ComparableComplexFloatRef(&x.clone())), h);
        assert_eq!(hash(&ComparableComplexFloat(x)), h);
    });
}
