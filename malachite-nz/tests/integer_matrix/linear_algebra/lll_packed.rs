// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_packed::{PackedRows, packed_limbs};
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2::get_d_vec_2exp;
use malachite_nz::test_util::generators::{
    integer_matrix_gen, integer_matrix_gen_var_6, integer_matrix_gen_var_7,
};

// The rows of `a`, unpacked.
fn unpack(p: &PackedRows, a: &IntegerMatrix) -> IntegerMatrix {
    let mut b = a.clone();
    p.to_matrix(&mut b);
    b
}

#[test]
fn test_packed_rows() {
    let test = |s, op: &dyn Fn(&mut PackedRows), out| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let mut p = PackedRows::from_matrix(&a, packed_limbs(&a));
        op(&mut p);
        assert_eq!(unpack(&p, &a).to_string(), out);
    };
    // - one-limb slots
    test(
        "[1, -2; 3, 4]",
        &|p: &mut PackedRows| p.row_sub(0, 1),
        "[-2, -6; 3, 4]",
    );
    test(
        "[1, -2; 3, 4]",
        &|p: &mut PackedRows| p.row_add(0, 1),
        "[4, 2; 3, 4]",
    );
    test(
        "[1, -2; 3, 4]",
        &|p: &mut PackedRows| p.row_sub_mul_i64(0, 1, -5),
        "[16, 18; 3, 4]",
    );
    // - the shifted multiplier needs wider slots
    test(
        "[1, -2; 3, 4]",
        &|p: &mut PackedRows| p.row_sub_mul_i64_shl(0, 1, 3, 70),
        "[-10625324586456701730815, -14167099448608935641090; 3, 4]",
    );
    // - a multiplier of more than one limb
    test(
        "[1, -2; 3, 4]",
        &|p: &mut PackedRows| {
            p.row_sub_mul(
                0,
                1,
                &Integer::from_str("1267650600228229401496703205377").unwrap(),
            );
        },
        "[-3802951800684688204490109616130, -5070602400912917605986812821510; 3, 4]",
    );
    // - no shift
    test(
        "[1, -2; 3, 4]",
        &|p: &mut PackedRows| p.row_sub_mul_i64_shl(1, 0, -7, 0),
        "[1, -2; 10, -10]",
    );
    test(
        "[1, 2; 3, 4; 5, 6]",
        &|p: &mut PackedRows| p.move_row(0, 1),
        "[3, 4; 1, 2; 5, 6]",
    );
    test(
        "[1, 2; 3, 4; 5, 6]",
        &|p: &mut PackedRows| p.move_row(2, 0),
        "[5, 6; 1, 2; 3, 4]",
    );
}

#[test]
fn test_packed_rows_grow() {
    // Two elements of 2^61 fill one-limb slots on 64-bit platforms; their sum needs a wider slot.
    let a = IntegerMatrix::from_str("[2305843009213693952; 2305843009213693952]").unwrap();
    let mut p = PackedRows::from_matrix(&a, packed_limbs(&a));
    let m = p.limbs();
    p.row_add(0, 1);
    p.row_add(0, 1);
    p.row_add(0, 1);
    assert!(p.limbs() >= m);
    assert_eq!(
        unpack(&p, &a).to_string(),
        "[9223372036854775808; 2305843009213693952]"
    );
}

#[test]
fn test_packed_rows_shrink() {
    // Slots wider than needed shrink by one limb per call.
    let a = IntegerMatrix::from_str("[1, -2; 3, 4]").unwrap();
    let mut p = PackedRows::from_matrix(&a, 3);
    p.maybe_shrink();
    assert_eq!(p.limbs(), 2);
    p.maybe_shrink();
    assert_eq!(p.limbs(), 1);
    p.maybe_shrink();
    assert_eq!(p.limbs(), 1);
    assert_eq!(unpack(&p, &a), a);
}

// The reference: the rows of a matrix as vectors of `Integer`s.
fn rows_of(a: &IntegerMatrix) -> Vec<Vec<Integer>> {
    let n = usize::try_from(a.width()).unwrap();
    if n == 0 {
        return vec![Vec::new(); usize::try_from(a.height()).unwrap()];
    }
    a.elements_ref()
        .chunks_exact(n)
        .map(<[Integer]>::to_vec)
        .collect()
}

fn check(p: &PackedRows, a: &IntegerMatrix, rows: &[Vec<Integer>]) {
    let b = unpack(p, a);
    assert_eq!(rows_of(&b), rows);
    for (i, row) in rows.iter().enumerate() {
        let bits = row
            .iter()
            .map(SignificantBits::significant_bits)
            .max()
            .unwrap_or(0);
        assert!(p.row_bits(i) >= bits);
    }
}

fn verify_packed_rows(a: &IntegerMatrix, k: usize) {
    let d = usize::try_from(a.height()).unwrap();
    let n = usize::try_from(a.width()).unwrap();
    let m = packed_limbs(a) + (k & 1);
    let mut p = PackedRows::from_matrix(a, m);
    let mut rows = rows_of(a);
    check(&p, a, &rows);
    if d == 0 {
        return;
    }
    // Scalar products and double approximations of the rows.
    for i in 0..d {
        for len in [0, n / 2, n] {
            let mut expected = Integer::ZERO;
            for (x, y) in rows[i][..len].iter().zip(&rows[(i + 1) % d][..len]) {
                expected += x * y;
            }
            assert_eq!(p.dot(i, (i + 1) % d, len), expected);
        }
        let mut out = vec![0.0; n];
        let mut expected_out = vec![0.0; n];
        assert_eq!(
            p.get_d_vec_2exp(&mut out, i),
            get_d_vec_2exp(&mut expected_out, &rows[i])
        );
        assert_eq!(
            out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            expected_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
    }
    if d < 2 {
        return;
    }
    // A sequence of row operations, with multipliers taken from the elements.
    let xs: Vec<Integer> = a.elements_ref().to_vec();
    for step in 0..12 {
        let i = (step + k) % d;
        let j = (i + 1 + step % (d - 1)) % d;
        let x = if xs.is_empty() {
            Integer::from(step)
        } else {
            xs[step % xs.len()].clone()
        };
        let small = i64::try_from(&x).unwrap_or(-3);
        match step % 7 {
            0 => {
                p.row_sub(i, j);
                rows[i] = rows[i].iter().zip(&rows[j]).map(|(a, b)| a - b).collect();
            }
            1 => {
                p.row_add(i, j);
                rows[i] = rows[i].iter().zip(&rows[j]).map(|(a, b)| a + b).collect();
            }
            2 => {
                p.row_sub_mul(i, j, &x);
                rows[i] = rows[i]
                    .iter()
                    .zip(&rows[j])
                    .map(|(a, b)| a - &x * b)
                    .collect();
            }
            3 => {
                p.row_sub_mul_i64(i, j, small);
                let y = Integer::from(small);
                rows[i] = rows[i]
                    .iter()
                    .zip(&rows[j])
                    .map(|(a, b)| a - &y * b)
                    .collect();
            }
            4 => {
                let e = u64::try_from(step * 11 + k % 130).unwrap();
                p.row_sub_mul_i64_shl(i, j, small, e);
                let y = Integer::from(small) << e;
                rows[i] = rows[i]
                    .iter()
                    .zip(&rows[j])
                    .map(|(a, b)| a - &y * b)
                    .collect();
            }
            5 => {
                p.move_row(i, j);
                let r = rows.remove(i);
                rows.insert(j, r);
            }
            _ => {
                p.tighten(i);
                p.maybe_shrink();
            }
        }
        check(&p, a, &rows);
    }
}

#[test]
fn packed_rows_properties() {
    let mut k = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_packed_rows(&a, k);
        k += 1;
    });

    integer_matrix_gen_var_6().test_properties(|a| {
        verify_packed_rows(&a, k);
        k += 1;
    });

    integer_matrix_gen_var_7().test_properties(|a| {
        verify_packed_rows(&a, k);
        k += 1;
    });

    // Elements of hundreds of bits, in slots of more than `PACKED_MAX_LIMBS_MPF` limbs.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 512);
    config.insert("mean_dimension_n", 6);
    integer_matrix_gen_var_7().test_properties_with_config(&config, |a| {
        verify_packed_rows(&a, k);
        k += 1;
    });
}
