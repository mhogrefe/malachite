// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::One;
use malachite_base::num::modular::traits::ModMul;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::mod_polynomial::traits::ModPowModPolynomial;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::pow_mod_polynomial::pow_mod_polynomial;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::test_util::generators::*;

// The polynomial whose coefficients are those of p times s modulo n, except that, if `monic`, the
// leading one is 1.
fn scaled(p: &NaturalPolynomial, s: &Natural, n: &Natural, monic: bool) -> NaturalPolynomial {
    let mut cs: Vec<Natural> = p
        .coefficients_asc()
        .iter()
        .map(|c| c.mod_mul(s, n))
        .collect();
    if monic {
        *cs.last_mut().unwrap() = Natural::ONE;
    }
    NaturalPolynomial::from_coefficients_asc(cs)
}

#[test]
fn pow_mod_polynomial_properties() {
    // The power is compared with that of the general polynomial arithmetic. The moduli of the
    // generator are mostly small, and are also tried with 192 bits added, an odd modulus with more
    // than two limbs, which is where `pow_mod_polynomial` uses Montgomery arithmetic; the
    // coefficients are then scaled to be of the size of the modulus.
    natural_polynomial_unsigned_natural_polynomial_natural_quadruple_gen_var_1().test_properties(
        |(a, exp, f, m)| {
            if exp == 0 || f.degree().is_none_or(|d| d < 2) {
                return;
            }
            let e = Natural::from(exp);
            for n in [m.clone(), (&m << 192u32) | Natural::ONE] {
                if n == 1u32 {
                    continue;
                }
                let s = if n.even() {
                    Natural::ONE
                } else {
                    (&n >> 1u32) | Natural::ONE
                };
                let f = scaled(&f, &s, &n, true);
                let a = scaled(&a, &s, &n, false);
                // scaling can lower the degree of a, but cannot raise it
                let result = pow_mod_polynomial(&a, &e, &f, &n);
                assert!(result.is_valid());
                assert_eq!(result, (&a).mod_pow_mod_polynomial(exp, &f, &n));
            }
        },
    );
}
