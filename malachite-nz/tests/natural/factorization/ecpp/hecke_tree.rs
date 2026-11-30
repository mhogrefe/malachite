// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::calculus::traits::Derivative;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::natural::factorization::ecpp::complex_poly::complex_poly_round_to_integer;
use malachite_nz::natural::factorization::ecpp::hecke_tree::hecke_tree;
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
fn test_hecke_tree() {
    // at precision 0 the arithmetic is exact
    let test = |ys: &[(&str, &str)],
                cs: &[&[(&str, &str)]],
                v_out: (&str, &str),
                ws_out: &[(&str, &str)]| {
        let ys: Vec<GaussianInteger> = ys.iter().map(|&(a, b)| gaussian(a, b)).collect();
        let cs: Vec<Vec<GaussianInteger>> = cs
            .iter()
            .map(|c| c.iter().map(|&(a, b)| gaussian(a, b)).collect())
            .collect();
        let (v, ws) = hecke_tree(&ys, &cs, 0, ys.len(), 0);
        assert_eq!(
            (v.re.to_string().as_str(), v.im.to_string().as_str()),
            v_out
        );
        assert_eq!(ws.len(), ws_out.len());
        for (w, &out) in ws.iter().zip(ws_out) {
            assert_eq!((w.re.to_string().as_str(), w.im.to_string().as_str()), out);
        }
    };
    // - hi - lo == 1
    // - hi - lo > 1
    test(
        &[("1", "0"), ("2", "0"), ("0", "1")],
        &[
            &[("1", "0"), ("1", "0"), ("1", "0")],
            &[("1", "0"), ("2", "0"), ("0", "1")],
            &[("0", "2"), ("0", "0"), ("-1", "0")],
        ],
        ("x^3-3*x^2+2*x", "-x^2+3*x-2"),
        &[("3*x^2-6*x+2", "-2*x+3"), ("3*x^2-4*x", "x^2-6*x+6"), ("-x^2+5*x-6", "2*x^2-4*x")],
    );
}

#[test]
fn hecke_tree_properties() {
    ecpp_hilbert_class_poly_gen().test_properties_with_limit(100, |d| {
        if d >= 0 {
            return;
        }
        let forms = reduced_forms(d);
        if forms.is_empty() {
            return;
        }
        let h = hilbert_class_poly(d);
        let height = h
            .coefficients_asc()
            .iter()
            .map(SignificantBits::significant_bits)
            .max()
            .unwrap();
        let n = forms.len();
        let p = height + 64 + 2 * u64::exact_from(n).significant_bits();
        let ys: Vec<GaussianInteger> = forms
            .iter()
            .map(|&(a, b, _)| j_invariant(a, b, d, p))
            .collect();
        let one = GaussianInteger {
            real: Integer::power_of_2(p),
            imaginary: Integer::ZERO,
        };
        // with c = 1, W = V'; with c = y, W = sum_k y_k prod_{l != k} (x - y_l) = x V' - n V
        let cs = [vec![one; n], ys.clone()];
        let (v, ws) = hecke_tree(&ys, &cs, 0, n, p);
        assert_eq!(complex_poly_round_to_integer(&v, p).as_ref(), Some(&h));
        let h_prime = h.clone().derivative();
        assert_eq!(
            complex_poly_round_to_integer(&ws[0], p).as_ref(),
            Some(&h_prime)
        );
        let x = IntegerPolynomial::from_coefficients_asc(vec![Integer::ZERO, Integer::ONE]);
        let expected = x * h_prime - IntegerPolynomial::from(Integer::from(n)) * h;
        assert_eq!(complex_poly_round_to_integer(&ws[1], p), Some(expected));
    });
}
