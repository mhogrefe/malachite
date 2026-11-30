// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Pow;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::fixed::{complex_mul, complex_pow};
use malachite_nz::natural::factorization::ecpp::fixed_exp::{
    complex_mul_integer, exp_pi_i_rational,
};
use malachite_nz::natural::factorization::ecpp::fixed_pi::PiCache;
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly;
use malachite_nz::natural::factorization::ecpp::j_invariant::j_invariant;
use malachite_nz::natural::factorization::ecpp::kummer_values::{kummer_values, level_size};
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::test_util::generators::ecpp_hilbert_class_poly_gen;

#[test]
fn test_level_size() {
    let test = |p: usize, out: usize| {
        assert_eq!(level_size(p), out);
    };
    test(2, 3);
    test(3, 4);
    test(5, 38);
    test(7, 80);
    test(11, 212);
    test(13, 302);
}

fn bits(z: &GaussianInteger) -> u64 {
    z.real
        .significant_bits()
        .max(z.imaginary.significant_bits())
}

fn zetas(q: usize, p: u64) -> Vec<GaussianInteger> {
    let mut pi = PiCache::default();
    (0..q)
        .map(|u| exp_pi_i_rational(i64::exact_from(u << 1), u64::exact_from(q), p, &mut pi))
        .collect()
}

#[test]
fn kummer_values_properties() {
    ecpp_hilbert_class_poly_gen().test_properties_with_limit(40, |d| {
        if d >= 0 {
            return;
        }
        let forms = reduced_forms(d);
        let h = hilbert_class_poly(d);
        let height = h
            .coefficients_asc()
            .iter()
            .map(SignificantBits::significant_bits)
            .max()
            .unwrap_or(0);
        let p = height + 128;
        for q in [5usize, 7] {
            if forms.len() < q {
                continue;
            }
            let x: Vec<GaussianInteger> = forms[..q]
                .iter()
                .map(|&(a, b, _)| j_invariant(a, b, d, p))
                .collect();
            let zeta = zetas(q, p);
            let out = kummer_values(&x, &zeta, p);
            assert_eq!(out.len(), (q - 1) + (q - 2) * (q - 1));
            // the coordinates give back p^{p - 1} A and p^{p - 1} beta_s at each primitive root
            let theta: Vec<GaussianInteger> = (0..q)
                .map(|u| {
                    let mut t = GaussianInteger::default();
                    for (k, xk) in x.iter().enumerate() {
                        t += complex_mul(&zeta[(u * k) % q], xk, p);
                    }
                    t
                })
                .collect();
            let scale = Integer::from(q).pow(u64::exact_from(q - 1));
            for s in 1..q {
                let coordinates = &out[(s - 1) * (q - 1)..s * (q - 1)];
                for u in 1..q {
                    let mut lhs = GaussianInteger::default();
                    for (j, c) in coordinates.iter().enumerate() {
                        lhs += complex_mul(c, &zeta[(u * j) % q], p);
                    }
                    let value = if s == 1 {
                        complex_pow(&theta[u], u64::exact_from(q), p)
                    } else {
                        complex_mul(
                            &complex_pow(&theta[u], u64::exact_from(q - s), p),
                            &theta[(u * s) % q],
                            p,
                        )
                    };
                    let rhs = complex_mul_integer(&value, &scale);
                    let diff = &lhs - &rhs;
                    assert!(bits(&diff) + p / 2 <= bits(&rhs).max(p));
                }
            }
            // equal x: every resolvent but the trace vanishes, and so does all the data
            let same = vec![x[0].clone(); q];
            for c in kummer_values(&same, &zeta, p) {
                assert!(bits(&c) <= 32);
            }
        }
    });
}
