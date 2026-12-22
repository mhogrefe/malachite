// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::{ModLeftNullspace, ModLeftNullspaceCompact};
use malachite_base::num::modular::traits::ModMul;
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::natural_matrix_natural_pair_gen_var_5;

// The full basis of the left nullspace that `(rows, x)` describes: row `k` has 1 in column `rows[r
// + k]` and row `k` of `x` in the columns `rows[..r]`.
fn expand(rows: &[u64], x: &NaturalMatrix) -> NaturalMatrix {
    let (d, r) = (x.height(), x.width());
    let h = u64::exact_from(rows.len());
    let mut y = NaturalMatrix::zero(d, h);
    for k in 0..d {
        *y.get_mut(k, rows[usize::exact_from(r + k)]).unwrap() = Natural::ONE;
        for t in 0..r {
            *y.get_mut(k, rows[usize::exact_from(t)]).unwrap() = x.get(k, t).unwrap().clone();
        }
    }
    y
}

fn verify(a: &NaturalMatrix, m: &Natural) -> (Vec<u64>, NaturalMatrix) {
    let (perm, x) = a.mod_left_nullspace_compact(m);
    assert_eq!(
        a.clone().mod_left_nullspace_compact(m),
        (perm.clone(), x.clone())
    );
    assert_eq!(
        a.mod_left_nullspace_compact(m.clone()),
        (perm.clone(), x.clone())
    );
    assert_eq!(
        a.clone().mod_left_nullspace_compact(m.clone()),
        (perm.clone(), x.clone())
    );
    assert!(x.is_valid());
    assert_eq!(x.width() + x.height(), a.height());
    let y = expand(&perm, &x);
    assert_eq!(y, a.mod_left_nullspace(m));
    assert!((&y).mod_mul(a, m).is_zero());
    (perm, x)
}

fn test(a: &str, m: &str, out: &str) {
    let a = NaturalMatrix::from_str(a).unwrap();
    let m = Natural::from_str(m).unwrap();
    let (perm, x) = verify(&a, &m);
    assert_eq!(format!("({perm:?}, {x})"), out);
}

#[test]
fn test_mod_left_nullspace_compact() {
    test("[]_{0,3}", "7", "([], []_{0,0})");
    test("[0, 0; 0, 0]", "7", "([0, 1], []_{2,0})");
    test("[1, 2, 3; 2, 4, 6; 1, 0, 1]", "7", "([0, 2, 1], [5, 0])");
    test(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]",
        "5",
        "([0, 1, 2], [2; 1])",
    );
    test(
        "[0, 0; 1, 2; 2, 4; 0, 3]",
        "5",
        "([1, 3, 0, 2], [0, 0; 3, 0])",
    );
    // - the classical algorithm on `Natural`s, with a modulus larger than a limb
    test(
        "[1, 2, 3; 2, 4, 6; 1, 0, 1]",
        "170141183460469231731687303715884105727",
        "([0, 2, 1], [170141183460469231731687303715884105725, 0])",
    );
    test(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 6, 2]",
        "170141183460469231731687303715884105727",
        "([0, 1, 2], [34028236692093846346337460743176821144, 102084710076281539039012382229530463\
        436])",
    );
    test(
        "[0, 0; 1, 2; 2, 4; 0, 3]",
        "170141183460469231731687303715884105727",
        "([1, 3, 0, 2], [0, 0; 170141183460469231731687303715884105725, 0])",
    );
    test(
        "[2, 1; 4, 3]",
        "170141183460469231731687303715884105727",
        "([0, 1], []_{0,2})",
    );
    test(
        "[1, 2, 0, 3; 0, 0, 1, 4]",
        "170141183460469231731687303715884105727",
        "([0, 1], []_{0,2})",
    );
}

#[test]
#[should_panic]
fn mod_left_nullspace_compact_fail_1() {
    NaturalMatrix::from_str("[1]")
        .unwrap()
        .mod_left_nullspace_compact(Natural::ZERO);
}

#[test]
#[should_panic]
fn mod_left_nullspace_compact_fail_2() {
    NaturalMatrix::from_str("[5]")
        .unwrap()
        .mod_left_nullspace_compact(Natural::from(5u32));
}

#[test]
fn mod_left_nullspace_compact_properties() {
    natural_matrix_natural_pair_gen_var_5().test_properties(|(a, m)| {
        if m != 1u32 {
            verify(&a, &m);
        }
    });
}
