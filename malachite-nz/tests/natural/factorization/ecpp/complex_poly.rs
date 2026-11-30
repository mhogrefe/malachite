// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::calculus::traits::Derivative;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::natural::factorization::ecpp::complex_poly::{
    ComplexPolynomial, complex_poly_mul, complex_poly_product_roots, complex_poly_round_to_integer,
    complex_poly_round_to_k,
};
use malachite_nz::natural::factorization::ecpp::fixed::{real_shr_round, real_sqrt};
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly;
use malachite_nz::natural::factorization::ecpp::j_invariant::j_invariant;
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::test_util::generators::ecpp_hilbert_class_poly_gen;
use std::str::FromStr;

fn gaussian(re: &str, im: &str) -> GaussianInteger {
    GaussianInteger {
        real: Integer::from_str(re).unwrap(),
        imaginary: Integer::from_str(im).unwrap(),
    }
}

#[test]
fn test_complex_poly_product_roots() {
    // at precision 0 the arithmetic is exact
    let test = |roots: &[(&str, &str)], re: &str, im: &str| {
        let ys: Vec<GaussianInteger> = roots.iter().map(|&(a, b)| gaussian(a, b)).collect();
        let f = complex_poly_product_roots(&ys, 0);
        assert_eq!(f.re.to_string(), re);
        assert_eq!(f.im.to_string(), im);
    };
    // - no roots
    test(&[], "1", "0");
    // - one root
    // - more than one root
    test(&[("1", "0"), ("2", "0")], "x^2-3*x+2", "0");
    test(
        &[("1", "0"), ("2", "0"), ("0", "1")],
        "x^3-3*x^2+2*x",
        "-x^2+3*x-2",
    );
    test(
        &[("1", "2"), ("0", "-3"), ("2", "-1"), ("4", "0")],
        "x^4-7*x^3+19*x^2-37*x+36",
        "2*x^3-14*x^2+36*x-48",
    );
}

#[test]
fn test_complex_poly_round_to_integer() {
    let test = |re: &[&str], im: &[&str], p: u64, out: &str| {
        let f = ComplexPolynomial {
            re: IntegerPolynomial::from_coefficients_asc(
                re.iter().map(|c| Integer::from_str(c).unwrap()).collect(),
            ),
            im: IntegerPolynomial::from_coefficients_asc(
                im.iter().map(|c| Integer::from_str(c).unwrap()).collect(),
            ),
        };
        let r = complex_poly_round_to_integer(&f, p);
        assert_eq!(r.map_or_else(|| "None".to_string(), |g| g.to_string()), out);
    };
    // - every coefficient near an integer
    test(
        &["3298534883328", "-1099511627776"],
        &["0", "0"],
        40,
        "-x+3",
    );
    test(&["5497558139008"], &["0"], 40, "5");
    // - a real part not near an integer
    test(&["5497558139136"], &["0"], 40, "None");
    // - an imaginary part not near 0 (a fraction)
    test(&["3298534883328"], &["549755813889"], 40, "None");
    // - an imaginary part not near 0 (a nonzero integer)
    test(&["3298534883328"], &["1099511627776"], 40, "None");
    test(&["3848290697217"], &["0"], 40, "None");
}

#[test]
fn test_complex_poly_round_to_k() {
    let test = |re: &[&str], im: &[&str], d: i64, p: u64, out: &str| {
        let f = ComplexPolynomial {
            re: IntegerPolynomial::from_coefficients_asc(
                re.iter().map(|c| Integer::from_str(c).unwrap()).collect(),
            ),
            im: IntegerPolynomial::from_coefficients_asc(
                im.iter().map(|c| Integer::from_str(c).unwrap()).collect(),
            ),
        };
        let sqrt_abs_d = real_sqrt(&(Integer::from(-d) << p), p);
        let r = complex_poly_round_to_k(&f, &sqrt_abs_d, p);
        assert_eq!(
            r.map_or_else(|| "None".to_string(), |(u, v)| format!("({u}, {v})")),
            out
        );
    };
    // - every coefficient identified
    test(
        &["549755813888", "-1099511627776", "2199023255552"],
        &["4363551496078", "0", "-1454517165360"],
        -7,
        40,
        "(4*x^2-2*x+1, -x^2+3)",
    );
    // - a u coefficient not near an integer
    test(&["274877906945"], &["0"], -7, 40, "None");
    // - a v coefficient not near an integer
    test(&["0"], &["969678110239"], -7, 40, "None");
}

// The j-invariants at the reduced forms of d, at a precision at which their product rounds to the
// Hilbert class polynomial h; or None if d is not a discriminant.
fn j_values(d: i64) -> Option<(IntegerPolynomial, Vec<GaussianInteger>, u64)> {
    if d >= 0 {
        return None;
    }
    let forms = reduced_forms(d);
    if forms.is_empty() {
        return None;
    }
    let h = hilbert_class_poly(d);
    let height = h
        .coefficients_asc()
        .iter()
        .map(SignificantBits::significant_bits)
        .max()
        .unwrap();
    let p = height + 64 + u64::exact_from(forms.len()).significant_bits();
    let js = forms
        .iter()
        .map(|&(a, b, _)| j_invariant(a, b, d, p))
        .collect();
    Some((h, js, p))
}

fn poly_eq(x: &ComplexPolynomial, y: &ComplexPolynomial) -> bool {
    x.re == y.re && x.im == y.im
}

#[test]
fn complex_poly_properties() {
    ecpp_hilbert_class_poly_gen().test_properties_with_limit(100, |d| {
        let Some((h, js, p)) = j_values(d) else {
            return;
        };
        let f = complex_poly_product_roots(&js, p);
        assert_eq!(complex_poly_round_to_integer(&f, p).as_ref(), Some(&h));
        // multiplication is commutative, exactly
        let mid = js.len() >> 1;
        let x = complex_poly_product_roots(&js[..mid], p);
        let y = complex_poly_product_roots(&js[mid..], p);
        assert!(poly_eq(
            &complex_poly_mul(&x, &y, p),
            &complex_poly_mul(&y, &x, p)
        ));
        // a coefficient half an integer away from one, in either part, is not identified
        let half = Integer::power_of_2(p - 1);
        let mut g = f.clone();
        g.im = &g.im + IntegerPolynomial::from(half.clone());
        assert!(complex_poly_round_to_integer(&g, p).is_none());
        let mut g = f.clone();
        g.re = &g.re + IntegerPolynomial::from(half);
        assert!(complex_poly_round_to_integer(&g, p).is_none());
        // (u + v sqrt(d)) / 2 with u = h and v = h' is identified as (h, h')
        let u = h.clone();
        let v = h.clone().derivative();
        let sqrt_abs_d = real_sqrt(&(Integer::from(-d) << p), p);
        let k = ComplexPolynomial {
            re: IntegerPolynomial::from_coefficients_asc(
                u.coefficients_asc().iter().map(|c| c << (p - 1)).collect(),
            ),
            im: IntegerPolynomial::from_coefficients_asc(
                v.coefficients_asc()
                    .iter()
                    .map(|c| real_shr_round(&(c * &sqrt_abs_d), 1))
                    .collect(),
            ),
        };
        assert_eq!(complex_poly_round_to_k(&k, &sqrt_abs_d, p), Some((u, v)));
    });
}
