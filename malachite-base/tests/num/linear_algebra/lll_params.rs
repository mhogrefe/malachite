// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::linear_algebra::lll::LllParams;
use std::panic::catch_unwind;

#[test]
fn test_lll_params() {
    let test = |delta: f64, eta: f64| {
        let params = LllParams::new(delta, eta);
        assert_eq!(params.delta(), delta);
        assert_eq!(params.eta(), eta);
    };
    test(0.99, 0.51);
    test(0.75, 0.5);
    test(0.3, 0.5);
    test(0.999, 0.999);
    // - 0.9 * 0.9 rounds to 0.81, but the exact square is less than 0.81
    test(0.81, 0.9);
    test(0.3, 0.5477225575051661);

    let params = LllParams::default();
    assert_eq!(params.delta(), 0.99);
    assert_eq!(params.eta(), 0.51);
    assert_eq!(params, LllParams::new(0.99, 0.51));
}

#[test]
fn lll_params_fail() {
    for (delta, eta) in [
        (0.25, 0.5),
        (1.0, 0.5),
        (0.2, 0.5),
        (1.5, 0.5),
        (0.99, 0.49),
        (0.99, 0.995),
        // - eta^2 = delta exactly
        (0.5625, 0.75),
        // - 0.99498743710662^2 rounds to 0.99, but the exact square is greater than 0.99
        (0.99, 0.99498743710662),
        (f64::NAN, 0.5),
        (0.99, f64::NAN),
        (0.99, f64::INFINITY),
        (f64::INFINITY, 0.5),
    ] {
        assert_panic!(LllParams::new(delta, eta));
    }
}
