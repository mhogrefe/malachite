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
use malachite_base::num::linear_algebra::traits::{ModLeftNullspace, ModLeftNullspaceCompact};
use malachite_base::num::modular::traits::ModMul;
use malachite_base::test_util::generators::unsigned_matrix_unsigned_pair_gen_var_10;
use malachite_base::unsigned_matrix::UnsignedMatrix;

// The full basis of the left nullspace that `(rows, x)` describes: row `k` has 1 in column `rows[r
// + k]` and row `k` of `x` in the columns `rows[..r]`.
fn expand<T: PrimitiveUnsigned>(rows: &[u64], x: &UnsignedMatrix<T>) -> UnsignedMatrix<T> {
    let (d, r) = (x.height(), x.width());
    let h = u64::exact_from(rows.len());
    let mut y = UnsignedMatrix::zero(d, h);
    for k in 0..d {
        *y.get_mut(k, rows[usize::exact_from(r + k)]).unwrap() = T::ONE;
        for t in 0..r {
            *y.get_mut(k, rows[usize::exact_from(t)]).unwrap() = *x.get(k, t).unwrap();
        }
    }
    y
}

fn verify<T: PrimitiveUnsigned>(a: &UnsignedMatrix<T>, m: T) -> (Vec<u64>, UnsignedMatrix<T>) {
    let (rows, x) = a.mod_left_nullspace_compact(m);
    assert_eq!(
        a.clone().mod_left_nullspace_compact(m),
        (rows.clone(), x.clone())
    );
    assert!(x.is_valid());
    assert_eq!(x.width() + x.height(), a.height());
    let r = usize::exact_from(x.width());
    // The rows of the row rank profile, in increasing order, then the others.
    assert!(rows[..r].is_sorted());
    let y = expand(&rows, &x);
    if m != T::ONE {
        // The compact basis is the part of `mod_left_nullspace`'s basis that is not an identity
        // matrix.
        assert_eq!(y, a.mod_left_nullspace(m));
        assert!(y.mod_mul(a, m).is_zero());
    }
    (rows, x)
}

fn test(a: &str, m: u64, out: &str) {
    let a = UnsignedMatrix::<u64>::from_str(a).unwrap();
    let (rows, x) = verify(&a, m);
    assert_eq!(format!("({rows:?}, {x})"), out);
}

#[test]
fn test_mod_left_nullspace_compact() {
    test("[]_{0,0}", 7, "([], []_{0,0})");
    test("[]_{0,3}", 7, "([], []_{0,0})");
    test("[]_{2,0}", 7, "([0, 1], []_{2,0})");
    test("[0, 0; 0, 0]", 7, "([0, 1], []_{2,0})");
    test("[1, 2; 2, 4]", 7, "([0, 1], [5])");
    test("[1, 2, 3; 2, 4, 6; 1, 0, 1]", 7, "([0, 2, 1], [5, 0])");
    test(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]",
        5,
        "([0, 1, 2], [2; 1])",
    );
    test(
        "[0, 0; 1, 2; 2, 4; 0, 3]",
        5,
        "([1, 3, 0, 2], [0, 0; 3, 0])",
    );
    test("[2, 1; 4, 3]", 5, "([0, 1], []_{0,2})");
    test("[1, 2, 0, 3; 0, 0, 1, 4]", 11, "([0, 1], []_{0,2})");
}

#[test]
#[should_panic]
fn mod_left_nullspace_compact_fail_1() {
    UnsignedMatrix::<u64>::from_str("[1]")
        .unwrap()
        .mod_left_nullspace_compact(0);
}

#[test]
#[should_panic]
fn mod_left_nullspace_compact_fail_2() {
    UnsignedMatrix::<u64>::from_str("[5]")
        .unwrap()
        .mod_left_nullspace_compact(5);
}

#[test]
fn mod_left_nullspace_compact_properties() {
    unsigned_matrix_unsigned_pair_gen_var_10().test_properties(|(a, m)| {
        verify(&a, m);
    });
}
