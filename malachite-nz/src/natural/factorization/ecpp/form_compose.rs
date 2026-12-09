// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::factorization::ecpp::eta::reduce_form;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::num::number_theory::traits::ExtendedGcd;

// The reduced form in the class of the composition of the primitive positive definite forms f1 and
// f2 of discriminant d (Cohen, Algorithm 5.4.7, followed by reduction). Since the reduced form of a
// class is unique, the result is the same as that of FLINT's `qfb_nucomp` followed by `qfb_reduce`,
// which serve the same purpose with NUCOMP's smaller intermediate values.
//
// Requires -2^30 < d < 0 and |b| <= a <= c for both forms (reduced forms, and their inverses (a,
// -b, c)). Only the range of d and the discriminant of the composition are checked, and only in
// debug builds; other inputs give a meaningless form or a panic. The time is O(log |d|): two
// extended gcds and the reduction.
//
// The arithmetic fits in i64: a1, a2 <= sqrt(|d| / 3) < 2^15 and c2 < 2^29, so the Bezout
// coefficients are below 2^15, y1 y2 n - x2 c2 is below 2^46 in absolute value, a3 = v1 v2 < 2^30,
// |b3| <= a2 + 2 v2 (v1 - 1) < 2^31, and b3^2 < 2^62; then 4 a3 c3 = b3^2 - d < 2^63 as well, which
// keeps the arithmetic of `reduce_form` in range.
pub fn form_compose(f1: (i64, i64, i64), f2: (i64, i64, i64), d: i64) -> (i64, i64, i64) {
    debug_assert!(-(1 << 30) < d && d < 0);
    let (mut f1, mut f2) = (f1, f2);
    if f1.0 > f2.0 {
        core::mem::swap(&mut f1, &mut f2);
    }
    let (a1, b1, _) = f1;
    let (a2, b2, c2) = f2;
    // s = (b1 + b2) / 2, n = b2 - s
    let s = (b1 + b2) >> 1;
    let n = b2 - s;
    // y1 a1 = gcd(a1, a2) mod a2
    let (y1, dd) = if a2.divisible_by(a1) {
        (0, a1)
    } else {
        let (g, u, _) = a2.extended_gcd(a1);
        (u, i64::exact_from(g))
    };
    // d1 = gcd(s, d), d1 = x2 s - y2 d
    let (x2, y2, d1) = if s.divisible_by(dd) {
        (0, -1, dd)
    } else {
        let (g, x, y) = s.extended_gcd(dd);
        (x, -y, i64::exact_from(g))
    };
    let v1 = a1 / d1;
    let v2 = a2 / d1;
    let r = (y1 * y2 * n - x2 * c2).rem_euclid(v1);
    let a3 = v1 * v2;
    let b3 = b2 + ((v2 * r) << 1);
    let c3 = (b3 * b3 - d) / (a3 << 2);
    debug_assert_eq!(b3 * b3 - ((a3 * c3) << 2), d);
    let (a, b, c, _) = reduce_form(a3, b3, c3);
    (a, b, c)
}
