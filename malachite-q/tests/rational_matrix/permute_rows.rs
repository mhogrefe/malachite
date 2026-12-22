// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::test_util::generators::rational_matrix_gen;

// A permutation of `0..n` chosen by index: a rotation, reversed for odd indices.
fn permutation_for_index(n: u64, i: u64) -> Vec<u64> {
    let shift = if n == 0 { 0 } else { i % n };
    let mut perm: Vec<u64> = (0..n).map(|j| (j + shift) % n).collect();
    if i & 1 == 1 {
        perm.reverse();
    }
    perm
}

#[test]
fn test_permute_rows() {
    let test = |s, perm: &[u64], out: &str| {
        let mut a = RationalMatrix::from_str(s).unwrap();
        a.permute_rows(perm);
        assert!(a.is_valid());
        assert_eq!(a.to_string(), out);
    };
    test("[]_{0,3}", &[], "[]_{0,3}");
    test("[]_{3,0}", &[2, 0, 1], "[]_{3,0}");
    test("[7]", &[0], "[7]");
    test(
        "[1/2, -2; 3, 4; -5, 6/7]",
        &[1, 2, 0],
        "[3, 4; -5, 6/7; 1/2, -2]",
    );
    test(
        "[1/2, -2; 3, 4; -5, 6/7]",
        &[2, 1, 0],
        "[-5, 6/7; 3, 4; 1/2, -2]",
    );
    test(
        "[1, 2; 3, 4; 5, 6; 7, 8]",
        &[1, 0, 3, 2],
        "[3, 4; 1, 2; 7, 8; 5, 6]",
    );
}

#[test]
#[should_panic]
fn permute_rows_fail_length() {
    let mut a = RationalMatrix::from_str("[1; 2]").unwrap();
    a.permute_rows(&[0]);
}

#[test]
#[should_panic]
fn permute_rows_fail_repeat() {
    let mut a = RationalMatrix::from_str("[1; 2]").unwrap();
    a.permute_rows(&[0, 0]);
}

#[test]
#[should_panic]
fn permute_rows_fail_range() {
    let mut a = RationalMatrix::from_str("[1; 2]").unwrap();
    a.permute_rows(&[0, 2]);
}

#[test]
fn permute_rows_properties() {
    let mut i = 0;
    rational_matrix_gen().test_properties(|a| {
        let height = a.height();
        let perm = permutation_for_index(height, i);
        i += 1;
        let mut b = a.clone();
        b.permute_rows(&perm);
        assert!(b.is_valid());
        assert_eq!((b.height(), b.width()), (a.height(), a.width()));
        // Row r of the result is row perm[r] of the original.
        for (r, &p) in perm.iter().enumerate() {
            assert!(b.row_iter(u64::exact_from(r)).eq(a.row_iter(p)));
        }
        // The inverse permutation restores the matrix.
        let mut inverse = vec![0; perm.len()];
        for (r, &p) in perm.iter().enumerate() {
            inverse[usize::exact_from(p)] = u64::exact_from(r);
        }
        let mut c = b.clone();
        c.permute_rows(&inverse);
        assert_eq!(c, a);
        // The identity permutation changes nothing, and the reversing one reverses the rows.
        let mut c = a.clone();
        c.permute_rows(&(0..height).collect::<Vec<_>>());
        assert_eq!(c, a);
        let mut c = a.clone();
        c.permute_rows(&(0..height).rev().collect::<Vec<_>>());
        let mut d = a.clone();
        d.reverse_rows();
        assert_eq!(c, d);
    });
}
