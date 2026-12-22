// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::fmt::Debug;
use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::linear_algebra::traits::{
    ModSolveLowerTriangularRight, ModSolveUpperTriangular,
};
use malachite_base::num::modular::traits::{ModIsReduced, ModMul};
use malachite_base::test_util::generators::*;
use malachite_base::unsigned_matrix::UnsignedMatrix;

// The lower triangular part of `a`, with ones on the diagonal if `unit_diagonal`.
fn triangular_part<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    unit_diagonal: bool,
) -> UnsignedMatrix<T> {
    let n = a.height();
    let mut elements = Vec::new();
    for i in 0..n {
        for j in 0..n {
            elements.push(if i == j && unit_diagonal {
                T::ONE
            } else if j <= i {
                *a.get(i, j).unwrap()
            } else {
                T::ZERO
            });
        }
    }
    UnsignedMatrix::from_owned_elements(n, n, elements)
}

fn test_helper<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    b: &UnsignedMatrix<T>,
    m: T,
    unit_diagonal: bool,
) -> UnsignedMatrix<T> {
    let x = a.mod_solve_lower_triangular_right(b, m, unit_diagonal);
    assert!(x.is_valid());
    assert_eq!(
        a.clone()
            .mod_solve_lower_triangular_right(b.clone(), m, unit_diagonal),
        x
    );
    assert_eq!(
        a.clone()
            .mod_solve_lower_triangular_right(b, m, unit_diagonal),
        x
    );
    assert_eq!(
        a.mod_solve_lower_triangular_right(b.clone(), m, unit_diagonal),
        x
    );
    // XA = B exactly when A^T X^T = B^T.
    assert_eq!(
        a.transpose()
            .mod_solve_upper_triangular(b.transpose(), m, unit_diagonal)
            .transpose(),
        x
    );
    x
}

fn test<T: PrimitiveUnsigned>(a: &str, b: &str, m: T, unit_diagonal: bool, out: &str)
where
    <UnsignedMatrix<T> as FromStr>::Err: Debug,
{
    let a = UnsignedMatrix::<T>::from_str(a).unwrap();
    let b = UnsignedMatrix::<T>::from_str(b).unwrap();
    assert_eq!(test_helper(&a, &b, m, unit_diagonal).to_string(), out);
}

#[test]
fn test_mod_solve_lower_triangular_right() {
    test::<u64>("[]_{0,0}", "[]_{3,0}", 7, false, "[]_{3,0}");
    test::<u64>("[3]", "[1; 2]", 7, false, "[5; 3]");
    test::<u64>("[3]", "[1; 2]", 7, true, "[1; 2]");
    test::<u64>("[2, 9; 3, 4]", "[1, 2]", 11, false, "[8, 6]");
    test::<u64>("[2, 9; 3, 4]", "[1, 2]", 11, true, "[6, 2]");
    test::<u64>(
        "[1, 3, 2; 2, 1, 4; 3, 4, 1]",
        "[1, 2, 3; 4, 0, 1]",
        5,
        true,
        "[2, 0, 3; 4, 1, 1]",
    );
    test::<u64>(
        "[2, 4, 4; 2, 3, 4; 3, 4, 4]",
        "[1, 2, 3; 4, 0, 1]",
        5,
        false,
        "[2, 3, 2; 3, 3, 4]",
    );
    test::<u64>("[0]", "[0]", 1, false, "[0]");
    test::<u64>(
        "[18446744073709551556, 1; 5, 18446744073709551550]",
        "[1, 18446744073709551000]",
        18446744073709551557,
        false,
        "[15811494920322473160, 10540996613548315255]",
    );
    test::<u8>(
        "[200, 0; 100, 7]",
        "[1, 2; 3, 4]",
        251,
        false,
        "[151, 72; 238, 144]",
    );
}

// The next output of the SplitMix64 generator with state `seed`.
const fn splitmix64(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

// A matrix with pseudorandom elements less than `m`, from the SplitMix64 generator, with nonzero
// diagonal elements if it is square.
fn pseudorandom_matrix(height: u64, width: u64, m: u64, seed: &mut u64) -> UnsignedMatrix<u64> {
    let mut elements = Vec::new();
    for i in 0..height {
        for j in 0..width {
            let x = splitmix64(seed);
            let mut x = x % m;
            if i == j && height == width && x == 0 {
                x = 1;
            }
            elements.push(x);
        }
    }
    UnsignedMatrix::from_owned_elements(height, width, elements)
}

#[test]
fn test_mod_solve_lower_triangular_right_large() {
    // - classical, with more than one block of 64 columns
    // - recursive, with classical products
    // - recursive, with Strassen products
    let mut seed = 0;
    for (n, k, m) in
        [(130, 5, (1 << 61) - 1), (70, 65, (1 << 61) - 1), (64, 64, 2), (400, 200, (1 << 61) - 1)]
    {
        let a = pseudorandom_matrix(n, n, m, &mut seed);
        let b = pseudorandom_matrix(k, n, m, &mut seed);
        for unit_diagonal in [false, true] {
            let x = test_helper(&a, &b, m, unit_diagonal);
            assert_eq!(x.mod_mul(triangular_part(&a, unit_diagonal), m), b);
        }
    }
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_1() {
    // The modulus is zero.
    let a = UnsignedMatrix::<u64>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u64>::from_str("[1]").unwrap();
    a.mod_solve_lower_triangular_right(b, 0, false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_2() {
    // The triangular matrix is not square.
    let a = UnsignedMatrix::<u64>::from_str("[1, 0]").unwrap();
    let b = UnsignedMatrix::<u64>::from_str("[1, 0]").unwrap();
    a.mod_solve_lower_triangular_right(b, 5, false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_3() {
    // The widths differ.
    let a = UnsignedMatrix::<u64>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u64>::from_str("[1, 2]").unwrap();
    a.mod_solve_lower_triangular_right(b, 5, false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_4() {
    // The triangular matrix is not reduced.
    let a = UnsignedMatrix::<u64>::from_str("[5]").unwrap();
    let b = UnsignedMatrix::<u64>::from_str("[1]").unwrap();
    a.mod_solve_lower_triangular_right(b, 5, false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_5() {
    // The right-hand side is not reduced.
    let a = UnsignedMatrix::<u64>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u64>::from_str("[5]").unwrap();
    a.mod_solve_lower_triangular_right(b, 5, false);
}

#[test]
#[should_panic]
fn mod_solve_lower_triangular_right_fail_6() {
    // A diagonal element is not invertible.
    let a = UnsignedMatrix::<u64>::from_str("[2]").unwrap();
    let b = UnsignedMatrix::<u64>::from_str("[1]").unwrap();
    a.mod_solve_lower_triangular_right(b, 4, false);
}

#[test]
fn mod_solve_lower_triangular_right_properties() {
    unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_7().test_properties(|(a, b, m)| {
        let b = b.transpose();
        for unit_diagonal in [false, true] {
            let x = test_helper(&a, &b, m, unit_diagonal);
            assert!(x.mod_is_reduced(&m));
            assert_eq!((x.height(), x.width()), (b.height(), b.width()));
            assert_eq!((&x).mod_mul(triangular_part(&a, unit_diagonal), m), b);
            assert_eq!(
                triangular_part(&a, unit_diagonal).mod_solve_lower_triangular_right(&b, m, false),
                x
            );
        }
    });
}
