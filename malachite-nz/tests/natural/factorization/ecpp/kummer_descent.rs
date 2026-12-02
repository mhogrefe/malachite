// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::ModNeg;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::ModEvaluate;
use malachite_nz::integer::Integer;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::kummer_descent::{
    eval_integer_poly_mod, kummer_a, kummer_b, kummer_descent,
};
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_class_poly_tower_gen;
use malachite_nz::test_util::natural::factorization::ecpp::first_kummer_level;
use std::str::FromStr;

#[test]
fn test_kummer_index() {
    // values from FLINT's KUMMER_A and KUMMER_B
    assert_eq!(kummer_a(5, 0), 6);
    assert_eq!(kummer_a(5, 3), 12);
    assert_eq!(kummer_a(7, 5), 18);
    assert_eq!(kummer_a(11, 9), 30);
    assert_eq!(kummer_b(5, 2, 0), 14);
    assert_eq!(kummer_b(5, 4, 3), 36);
    assert_eq!(kummer_b(7, 3, 2), 36);
    assert_eq!(kummer_b(11, 10, 9), 210);
}

#[test]
fn test_eval_integer_poly_mod() {
    // values from Python
    let test = |cs: &[&str], x: &str, n: &str, out: &str| {
        let f = IntegerPolynomial::from_coefficients_asc(
            cs.iter().map(|c| Integer::from_str(c).unwrap()).collect(),
        );
        let x = Natural::from_str(x).unwrap();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(eval_integer_poly_mod(&f, &x, &n).to_string(), out);
    };
    test(&[], "3", "7", "0");
    test(&["5"], "3", "7", "5");
    test(&["-5"], "3", "7", "2");
    test(&["1", "2", "3"], "4", "7", "1");
    test(&["-100", "0", "-7", "1"], "10", "13", "5");
    test(
        &["1000000000000000000000000000000", "-10000000000000000000000000", "3"],
        "12345",
        "18446744073709551629",
        "11223839306727103969",
    );
    test(
        &["-1", "-1", "-1", "-1", "-1"],
        "18446744073709551628",
        "18446744073709551629",
        "18446744073709551628",
    );
}

// Kummer levels reached by the descent modulo primes n for which H_D splits, with n = 1 modulo the
// level's degree: the descent there finds a root of the relative polynomial.
#[test]
fn kummer_descent_properties() {
    let exercised = core::cell::Cell::new(0);
    ecpp_class_poly_tower_gen().test_properties_with_limit(40, |(d, n, _, _, seed)| {
        let mut rng = EcppRng::new(seed);
        let Some(level) = first_kummer_level(d, &n, &mut rng) else {
            return;
        };
        let m = Natural::from(u64::exact_from(level.m));
        if &n % &m != 1u32 {
            return;
        }
        let mut found = None;
        for sqrt_d in [level.sqrt_d.clone(), (&level.sqrt_d).mod_neg(&n)] {
            found = kummer_descent(
                &level.w,
                level.m,
                &level.r,
                &level.deninv,
                &sqrt_d,
                &level.f,
                &n,
                &mut rng,
            );
            if found.is_some() {
                break;
            }
        }
        let x = found.unwrap();
        assert!(x < n);
        assert_eq!((&level.f).mod_evaluate(&x, &n), 0u32);
        exercised.set(exercised.get() + 1);
    });
    // the generators include such levels
    assert!(exercised.get() > 0);
}
