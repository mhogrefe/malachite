// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{One, Zero};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::natural::Natural;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::{
    gaussian_rational_gaussian_integer_pair_gen, gaussian_rational_natural_pair_gen,
};
use std::str::FromStr;

#[test]
fn test_mutate_numerator() {
    let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    let ret = x.mutate_numerator(|n| {
        *n += GaussianInteger::ONE;
        true
    });
    assert!(x.is_valid());
    assert_eq!(x.to_string(), "2/3+i/3");
    assert!(ret);
}

#[test]
fn test_mutate_denominator() {
    let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    let ret = x.mutate_denominator(|d| {
        *d -= Natural::ONE;
        true
    });
    assert!(x.is_valid());
    assert_eq!(x.to_string(), "3/5+2i/5");
    assert!(ret);
}

#[test]
#[should_panic]
fn mutate_denominator_fail() {
    let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    x.mutate_denominator(|d| {
        *d = Natural::ZERO;
        true
    });
}

#[test]
fn test_mutate_numerator_and_denominator() {
    let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    let ret = x.mutate_numerator_and_denominator(|n, d| {
        *n += GaussianInteger::ONE;
        *d -= Natural::ONE;
        true
    });
    assert!(x.is_valid());
    assert_eq!(x.to_string(), "4/5+2i/5");
    assert!(ret);
}

#[test]
#[should_panic]
fn mutate_numerator_and_denominator_fail() {
    let mut x = GaussianRational::from_str("1/2+i/3").unwrap();
    x.mutate_numerator_and_denominator(|n, d| {
        *n = GaussianInteger::ONE;
        *d = Natural::ZERO;
        true
    });
}

#[test]
fn mutate_numerator_properties() {
    gaussian_rational_gaussian_integer_pair_gen().test_properties(|(x, n)| {
        let mut mut_x = x.clone();
        let old = mut_x.mutate_numerator(|x_n| {
            let old = x_n.clone();
            *x_n = n.clone();
            old
        });
        assert!(mut_x.is_valid());
        assert_eq!(&old, x.numerator_ref());
        assert_eq!(
            mut_x,
            GaussianRational::from_numerator_and_denominator(n, x.denominator_ref().clone())
        );
    });
}

#[test]
fn mutate_denominator_properties() {
    gaussian_rational_natural_pair_gen().test_properties(|(x, d)| {
        let d = d + Natural::ONE;
        let mut mut_x = x.clone();
        let old = mut_x.mutate_denominator(|x_d| {
            let old = x_d.clone();
            *x_d = d.clone();
            old
        });
        assert!(mut_x.is_valid());
        assert_eq!(&old, x.denominator_ref());
        assert_eq!(
            mut_x,
            GaussianRational::from_numerator_and_denominator(x.numerator_ref().clone(), d)
        );
    });
}

#[test]
fn mutate_numerator_and_denominator_properties() {
    gaussian_rational_gaussian_integer_pair_gen().test_properties(|(x, n)| {
        let d = x.denominator_ref() + Natural::ONE;
        let mut mut_x = x.clone();
        let old = mut_x.mutate_numerator_and_denominator(|x_n, x_d| {
            let old = (x_n.clone(), x_d.clone());
            *x_n = n.clone();
            *x_d = d.clone();
            old
        });
        assert!(mut_x.is_valid());
        assert_eq!(old, x.clone().into_numerator_and_denominator());
        assert_eq!(
            mut_x,
            GaussianRational::from_numerator_and_denominator(n, d)
        );
    });
}
