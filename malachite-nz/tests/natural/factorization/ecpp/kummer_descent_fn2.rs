// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::ModNeg;
use malachite_base::polynomial::modular::traits::ModEvaluate;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::kummer_descent_fn2::kummer_descent_fn2;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_class_poly_tower_gen;
use malachite_nz::test_util::natural::factorization::ecpp::first_kummer_level;

// Kummer levels reached by the descent modulo primes n for which H_D splits, with n = -1 modulo the
// level's degree: the descent there finds a root of the relative polynomial.
#[test]
fn kummer_descent_fn2_properties() {
    let exercised = core::cell::Cell::new(0);
    ecpp_class_poly_tower_gen().test_properties_with_limit(40, |(d, n, _, _, seed)| {
        let mut rng = EcppRng::new(seed);
        let Some(level) = first_kummer_level(d, &n, &mut rng) else {
            return;
        };
        let m = Natural::from(u64::exact_from(level.m));
        if &n % &m != &m - Natural::ONE {
            return;
        }
        let mut found = None;
        for sqrt_d in [level.sqrt_d.clone(), (&level.sqrt_d).mod_neg(&n)] {
            found = kummer_descent_fn2(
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
