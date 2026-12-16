// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::integer_matrix_gen;

// Whether the Paley constructions with doubling give a Hadamard matrix of order n.
fn constructible(n: u64) -> bool {
    let is_prime_power = |q: u64| {
        if q < 2 {
            return false;
        }
        let mut q = q;
        let mut f = 2;
        while f * f <= q {
            if q.is_multiple_of(f) {
                while q.is_multiple_of(f) {
                    q /= f;
                }
                return q == 1;
            }
            f += 1;
        }
        true
    };
    if n <= 2 || n.is_power_of_two() {
        return true;
    }
    if !n.is_multiple_of(4) {
        return false;
    }
    let v = n.trailing_zeros();
    (0..v).any(|i| is_prime_power((n >> i) - 1))
}

#[test]
fn test_hadamard() {
    assert_eq!(IntegerMatrix::hadamard(0).unwrap().to_string(), "[]_{0,0}");
    assert_eq!(IntegerMatrix::hadamard(1).unwrap().to_string(), "[1]");
    assert_eq!(
        IntegerMatrix::hadamard(2).unwrap().to_string(),
        "[1, 1; 1, -1]"
    );
    assert_eq!(
        IntegerMatrix::hadamard(4).unwrap().to_string(),
        "[1, 1, 1, 1; 1, -1, 1, -1; 1, 1, -1, -1; 1, -1, -1, 1]"
    );
    assert_eq!(IntegerMatrix::hadamard(3), None);
    assert_eq!(IntegerMatrix::hadamard(6), None);
    assert_eq!(IntegerMatrix::hadamard(92), None);
    // Every order up to 400 that the construction covers, including those that need a prime-power
    // field: 20 (q = 9), 28 (q = 27), 52 (q = 25), 100 (q = 49), 244 (q = 243), and 340 (q = 169).
    for n in 0..=400 {
        let h = IntegerMatrix::hadamard(n);
        assert_eq!(h.is_some(), constructible(n), "{n}");
        if let Some(h) = h {
            assert_eq!(h.height(), n);
            assert!(h.is_hadamard(), "{n}");
        }
    }
}

#[test]
fn test_is_hadamard() {
    let test = |s, out| {
        assert_eq!(IntegerMatrix::from_str(s).unwrap().is_hadamard(), out);
    };
    test("[]_{0,0}", true);
    test("[1]", true);
    test("[-1]", true);
    test("[1, 1; 1, -1]", true);
    test("[1, 1; 1, 1]", false);
    test("[1, 2; 2, -1]", false);
    test("[1, 1]", false);
    // - order 3, never Hadamard
    test("[1, 1, 1; 1, -1, 1; 1, 1, -1]", false);
    // - entries are not all ±1
    test("[2]", false);
    test("[0, 0; 0, 0]", false);
}

#[test]
fn is_hadamard_properties() {
    integer_matrix_gen().test_properties(|a| {
        let h = a.is_hadamard();
        if h {
            let n = a.height();
            assert_eq!(a.width(), n);
            // A Hadamard matrix stays one when transposed or negated.
            assert!(a.transpose().is_hadamard());
            assert!((-&a).is_hadamard());
            assert!(n <= 2 || n.is_multiple_of(4));
        }
    });
    for n in [1u64, 2, 4, 8, 12, 20, 28] {
        let h = IntegerMatrix::hadamard(n).unwrap();
        assert!(h.transpose().is_hadamard());
        assert!((-&h).is_hadamard());
        // Changing one entry breaks it.
        let mut elements = h.elements_ref().to_vec();
        elements[0] = -elements[0].clone();
        let b = IntegerMatrix::from_owned_elements(n, n, elements);
        assert_eq!(b.is_hadamard(), n == 1);
    }
}
