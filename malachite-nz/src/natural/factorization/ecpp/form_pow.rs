// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::factorization::ecpp::eta::reduce_form;
use crate::natural::factorization::ecpp::form_compose::form_compose;
use malachite_base::num::arithmetic::traits::Parity;

// The principal form of discriminant d: (1, 0, -d / 4) or (1, 1, (1 - d) / 4).
pub fn principal_form(d: i64) -> (i64, i64, i64) {
    if d.even() {
        (1, 0, -d >> 2)
    } else {
        (1, 1, (1 - d) >> 2)
    }
}

// The reduced form in the class of f^e, for a primitive positive definite form f of discriminant d,
// by left-to-right binary powering with `form_compose`. The class is unique, so the result is that
// of FLINT's `qfb_pow_ui` followed by `qfb_reduce`.
//
// Requires -2^30 < d < 0, and a, |b|, and c below 2^28 (the range of `reduce_form`, which reduces f
// first). Panics if a <= 0 and e > 0. The time is O(log e log |d|): O(log e) compositions.
pub fn form_pow(f: (i64, i64, i64), e: u64, d: i64) -> (i64, i64, i64) {
    if e == 0 {
        return principal_form(d);
    }
    let (a, b, c, _) = reduce_form(f.0, f.1, f.2);
    let f = (a, b, c);
    let mut r = f;
    for i in (0..e.ilog2()).rev() {
        r = form_compose(r, r, d);
        if (e >> i).odd() {
            r = form_compose(r, f, d);
        }
    }
    r
}
