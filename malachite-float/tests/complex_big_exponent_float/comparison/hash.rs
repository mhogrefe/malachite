// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{I, NaN, NegativeI, One, Zero};
use malachite_base::test_util::hash::hash;
use malachite_float::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_hash() {
    let h = |x: &ComplexBigExponentFloat| hash(&ComparableComplexBigExponentFloatRef(x));
    assert_eq!(
        h(&ComplexBigExponentFloat::NAN),
        h(&ComplexBigExponentFloat::NAN)
    );
    assert_eq!(
        h(&ComplexBigExponentFloat::I),
        h(&ComplexBigExponentFloat::I)
    );
    assert_ne!(
        h(&ComplexBigExponentFloat::ONE),
        h(&ComplexBigExponentFloat::ZERO)
    );
    // - the parts are distinguished
    assert_ne!(
        h(&ComplexBigExponentFloat::ONE),
        h(&ComplexBigExponentFloat::I)
    );
    assert_ne!(
        h(&ComplexBigExponentFloat::I),
        h(&ComplexBigExponentFloat::NEGATIVE_I)
    );
    assert_eq!(
        hash(&ComparableComplexBigExponentFloat(
            ComplexBigExponentFloat::I
        )),
        h(&ComplexBigExponentFloat::I)
    );
    let x = ComplexBigExponentFloat {
        real: BigExponentFloat::ONE,
        imaginary: BigExponentFloat::ZERO,
    };
    assert_eq!(h(&x), h(&ComplexBigExponentFloat::ONE));
}

#[test]
fn hash_properties() {
    big_exponent_float_pair_gen().test_properties(|(real, imaginary)| {
        let x = ComplexBigExponentFloat { real, imaginary };
        let h = hash(&ComparableComplexBigExponentFloatRef(&x));
        assert_eq!(hash(&ComparableComplexBigExponentFloatRef(&x.clone())), h);
        assert_eq!(hash(&ComparableComplexBigExponentFloat(x)), h);
    });
}
