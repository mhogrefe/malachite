// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::One;
use malachite_base::num::number_theory::traits::Lcm;
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::test_util::generators::rational_matrix_gen;

#[test]
fn test_to_numerators_and_denominators() {
    let test = |s, out: &str| {
        let a = RationalMatrix::from_str(s).unwrap();
        let (ns, ds) = a.to_numerators_and_denominators();
        assert!(ns.is_valid());
        assert!(ds.is_valid());
        assert_eq!(
            a.into_numerators_and_denominators(),
            (ns.clone(), ds.clone())
        );
        assert_eq!(format!("({ns}, {ds})"), out);
    };
    test("[]_{0,0}", "([]_{0,0}, []_{0,0})");
    test("[]_{2,0}", "([]_{2,0}, []_{2,0})");
    test("[1/2, -2/3; 5, 1/4]", "([1, -2; 5, 1], [2, 3; 1, 4])");
    test("[0, -7]", "([0, -7], [1, 1])");
}

#[test]
fn to_numerators_and_denominators_properties() {
    rational_matrix_gen().test_properties(|a| {
        let (ns, ds) = a.to_numerators_and_denominators();
        assert!(ns.is_valid());
        assert!(ds.is_valid());
        assert_eq!(
            a.clone().into_numerators_and_denominators(),
            (ns.clone(), ds.clone())
        );
        assert_eq!((ns.height(), ns.width()), (a.height(), a.width()));
        assert_eq!((ds.height(), ds.width()), (a.height(), a.width()));
        // Each element is its numerator over its denominator, in lowest terms.
        let mut lcm = Natural::ONE;
        for ((x, n), d) in a
            .elements_ref()
            .iter()
            .zip(ns.elements_ref())
            .zip(ds.elements_ref())
        {
            assert_eq!(Rational::from_integers_ref(n, &d.into()), *x);
            assert_eq!(x.denominator_ref(), d);
            lcm = lcm.lcm(d);
        }
        // The least common multiple of the denominators is the common denominator.
        assert_eq!(a.to_numerators_and_denominator().1, lcm);
    });
}
