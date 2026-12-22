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
use malachite_base::num::linear_algebra::traits::{ModNullspace, ModNullspaceCompact};
use malachite_base::num::modular::traits::ModMul;
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::natural_matrix_natural_pair_gen_var_5;

// The full basis of the right nullspace that `(q, c)` describes: column `k` has 1 in row `q[r + k]`
// and column `k` of `c` in the rows `q[..r]`.
fn expand(q: &[u64], c: &NaturalMatrix) -> NaturalMatrix {
    let r = c.height();
    let w = u64::exact_from(q.len());
    let d = w - r;
    let mut x = NaturalMatrix::zero(w, d);
    for k in 0..d {
        *x.get_mut(q[usize::exact_from(r + k)], k).unwrap() = Natural::ONE;
        for j in 0..r {
            *x.get_mut(q[usize::exact_from(j)], k).unwrap() = c.get(j, k).unwrap().clone();
        }
    }
    x
}

fn verify(a: &NaturalMatrix, m: &Natural) -> (Vec<u64>, NaturalMatrix) {
    let (perm, x) = a.mod_nullspace_compact(m);
    assert_eq!(
        a.clone().mod_nullspace_compact(m),
        (perm.clone(), x.clone())
    );
    assert_eq!(
        a.mod_nullspace_compact(m.clone()),
        (perm.clone(), x.clone())
    );
    assert_eq!(
        a.clone().mod_nullspace_compact(m.clone()),
        (perm.clone(), x.clone())
    );
    assert!(x.is_valid());
    assert_eq!(x.width() + x.height(), a.width());
    let y = expand(&perm, &x);
    assert_eq!(y, a.mod_nullspace(m));
    assert!(a.mod_mul(&y, m).is_zero());
    (perm, x)
}

fn test(a: &str, m: &str, out: &str) {
    let a = NaturalMatrix::from_str(a).unwrap();
    let m = Natural::from_str(m).unwrap();
    let (perm, x) = verify(&a, &m);
    assert_eq!(format!("({perm:?}, {x})"), out);
}

#[test]
fn test_mod_nullspace_compact() {
    test("[]_{0,3}", "7", "([0, 1, 2], []_{0,3})");
    test("[0, 0; 0, 0]", "7", "([0, 1], []_{0,2})");
    test("[1, 2, 3; 2, 4, 6; 1, 0, 1]", "7", "([0, 1, 2], [6; 6])");
    test(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]",
        "5",
        "([1, 0, 2, 3], [0, 3, 2])",
    );
    test("[0, 0; 1, 2; 2, 4; 0, 3]", "5", "([0, 1], []_{2,0})");
    // - the classical algorithm on `Natural`s, with a modulus larger than a limb
    test(
        "[1, 2, 3; 2, 4, 6; 1, 0, 1]",
        "170141183460469231731687303715884105727",
        "([0, 1, 2], [170141183460469231731687303715884105726; 17014118346046923173168730371588410\
        5726])",
    );
    test(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 6, 2]",
        "170141183460469231731687303715884105727",
        "([1, 3, 0, 2], [0, 170141183460469231731687303715884105725; 0, 0])",
    );
    test(
        "[0, 0; 1, 2; 2, 4; 0, 3]",
        "170141183460469231731687303715884105727",
        "([0, 1], []_{2,0})",
    );
    test(
        "[2, 1; 4, 3]",
        "170141183460469231731687303715884105727",
        "([0, 1], []_{2,0})",
    );
    test(
        "[1, 2, 0, 3; 0, 0, 1, 4]",
        "170141183460469231731687303715884105727",
        "([0, 2, 1, 3], [170141183460469231731687303715884105725, 17014118346046923173168730371588\
        4105724; 0, 170141183460469231731687303715884105723])",
    );
}

#[test]
#[should_panic]
fn mod_nullspace_compact_fail_1() {
    NaturalMatrix::from_str("[1]")
        .unwrap()
        .mod_nullspace_compact(Natural::ZERO);
}

#[test]
#[should_panic]
fn mod_nullspace_compact_fail_2() {
    NaturalMatrix::from_str("[5]")
        .unwrap()
        .mod_nullspace_compact(Natural::from(5u32));
}

#[test]
fn mod_nullspace_compact_properties() {
    natural_matrix_natural_pair_gen_var_5().test_properties(|(a, m)| {
        if m != 1u32 {
            verify(&a, &m);
        }
    });
}
