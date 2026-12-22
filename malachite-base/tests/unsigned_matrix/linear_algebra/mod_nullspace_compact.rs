// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::{ModNullspace, ModNullspaceCompact};
use malachite_base::num::modular::traits::ModMul;
use malachite_base::test_util::generators::unsigned_matrix_unsigned_pair_gen_var_10;
use malachite_base::unsigned_matrix::UnsignedMatrix;

// The full basis of the right nullspace that `(q, c)` describes: column `k` has 1 in row `q[r + k]`
// and column `k` of `c` in the rows `q[..r]`.
fn expand<T: PrimitiveUnsigned>(q: &[u64], c: &UnsignedMatrix<T>) -> UnsignedMatrix<T> {
    let r = c.height();
    let w = u64::exact_from(q.len());
    let d = w - r;
    let mut x = UnsignedMatrix::zero(w, d);
    for k in 0..d {
        *x.get_mut(q[usize::exact_from(r + k)], k).unwrap() = T::ONE;
        for j in 0..r {
            *x.get_mut(q[usize::exact_from(j)], k).unwrap() = *c.get(j, k).unwrap();
        }
    }
    x
}

fn verify<T: PrimitiveUnsigned>(a: &UnsignedMatrix<T>, m: T) -> (Vec<u64>, UnsignedMatrix<T>) {
    let (q, c) = a.mod_nullspace_compact(m);
    assert_eq!(a.clone().mod_nullspace_compact(m), (q.clone(), c.clone()));
    assert!(c.is_valid());
    assert_eq!(c.width() + c.height(), a.width());
    let x = expand(&q, &c);
    if m != T::ONE {
        // The compact basis is the part of `mod_nullspace`'s basis that is not an identity matrix.
        assert_eq!(x, a.mod_nullspace(m));
        assert!(a.mod_mul(&x, m).is_zero());
    }
    (q, c)
}

fn test(a: &str, m: u64, out: &str) {
    let a = UnsignedMatrix::<u64>::from_str(a).unwrap();
    let (q, c) = verify(&a, m);
    assert_eq!(format!("({q:?}, {c})"), out);
}

#[test]
fn test_mod_nullspace_compact() {
    test("[]_{0,0}", 7, "([], []_{0,0})");
    test("[]_{0,3}", 7, "([0, 1, 2], []_{0,3})");
    test("[]_{2,0}", 7, "([], []_{0,0})");
    test("[0, 0; 0, 0]", 7, "([0, 1], []_{0,2})");
    test("[1, 2; 2, 4]", 7, "([0, 1], [5])");
    test("[1, 2, 3; 2, 4, 6; 1, 0, 1]", 7, "([0, 1, 2], [6; 6])");
    test(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]",
        5,
        "([1, 0, 2, 3], [0, 3, 2])",
    );
    test("[0, 0; 1, 2; 2, 4; 0, 3]", 5, "([0, 1], []_{2,0})");
    test("[2, 1; 4, 3]", 5, "([0, 1], []_{2,0})");
    test(
        "[1, 2, 0, 3; 0, 0, 1, 4]",
        11,
        "([0, 2, 1, 3], [9, 8; 0, 7])",
    );
}

#[test]
#[should_panic]
fn mod_nullspace_compact_fail_1() {
    UnsignedMatrix::<u64>::from_str("[1]")
        .unwrap()
        .mod_nullspace_compact(0);
}

#[test]
#[should_panic]
fn mod_nullspace_compact_fail_2() {
    UnsignedMatrix::<u64>::from_str("[5]")
        .unwrap()
        .mod_nullspace_compact(5);
}

#[test]
fn mod_nullspace_compact_properties() {
    unsigned_matrix_unsigned_pair_gen_var_10().test_properties(|(a, m)| {
        verify(&a, m);
    });
}
