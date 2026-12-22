// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{ModIsReduced, ModMul};
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::natural_matrix_natural_pair_gen_var_5;
use malachite_nz::test_util::natural_matrix::linear_algebra::mod_ple_decomposition::*;
use malachite_nz::test_util::natural_matrix::linear_algebra::mod_rank::*;

// `a` with its rows permuted: row `i` of the result is row `p[i]` of `a`.
fn permute_rows(a: &NaturalMatrix, p: &[u64]) -> NaturalMatrix {
    let mut elements = Vec::new();
    for &i in p {
        elements.extend(a.row_iter(i).cloned());
    }
    NaturalMatrix::from_owned_elements(a.height(), a.width(), elements)
}

// The top-left `i` by `j` submatrix of `a`.
fn top_left(a: &NaturalMatrix, i: u64, j: u64) -> NaturalMatrix {
    let mut elements = Vec::new();
    for r in 0..i {
        elements.extend(a.row_iter(r).take(usize::exact_from(j)).cloned());
    }
    NaturalMatrix::from_owned_elements(i, j, elements)
}

// Whether `xs` is a permutation of `0..n` whose elements from position `k` on are increasing.
fn is_permutation_increasing_from(xs: &[u64], n: u64, k: usize) -> bool {
    let mut sorted = xs.to_vec();
    sorted.sort_unstable();
    sorted == (0..n).collect::<Vec<_>>() && xs[k.min(xs.len())..].is_sorted()
}

// Checks that `(p, q, l, e, rank)` is a PLE decomposition of `a` modulo `m` as
// `mod_ple_decomposition` describes, and, for a modulus that fits in a limb, that the classical
// algorithm on `Natural`s gives the same packed decomposition as the limb path.
fn verify_ple(
    a: &NaturalMatrix,
    m: &Natural,
) -> (Vec<u64>, Vec<u64>, NaturalMatrix, NaturalMatrix, u64) {
    let (p, q, l, e, rank) = a.mod_ple_decomposition(m);
    assert_eq!(
        a.clone().mod_ple_decomposition(m),
        (p.clone(), q.clone(), l.clone(), e.clone(), rank)
    );
    assert_eq!(
        a.mod_ple_decomposition(m.clone()),
        (p.clone(), q.clone(), l.clone(), e.clone(), rank)
    );
    assert!(l.is_valid());
    assert!(e.is_valid());
    let (h, w) = (a.height(), a.width());
    let r = usize::exact_from(rank);
    assert_eq!((l.height(), l.width()), (h, rank));
    assert_eq!((e.height(), e.width()), (rank, w));
    assert!(l.mod_is_reduced(m));
    assert!(e.mod_is_reduced(m));
    assert!(is_permutation_increasing_from(&p, h, r));
    assert!(is_permutation_increasing_from(&q, w, r));
    assert!(q[..r].is_sorted());
    for i in 0..h {
        for j in 0..rank {
            let x = l.get(i, j).unwrap();
            if i == j {
                assert_eq!(*x, Natural::ONE);
            } else if j > i {
                assert_eq!(*x, Natural::ZERO);
            }
        }
    }
    for (k, &qk) in q[..r].iter().enumerate() {
        let k = u64::exact_from(k);
        assert!((0..qk).all(|j| *e.get(k, j).unwrap() == 0u32));
        assert_ne!(*e.get(k, qk).unwrap(), 0u32);
    }
    assert_eq!(permute_rows(a, &p), (&l).mod_mul(&e, m));
    assert_eq!(rank, natural_matrix_mod_rank_naive(a, m));
    if h * w <= 64 {
        // The rank profile matrix, from its definition.
        let rank_of = |i, j| {
            if i == 0 || j == 0 {
                0
            } else {
                natural_matrix_mod_rank_naive(&top_left(a, i, j), m)
            }
        };
        let mut naive = Vec::new();
        for j in 0..w {
            for i in 0..h {
                if rank_of(i + 1, j + 1) + rank_of(i, j) != rank_of(i, j + 1) + rank_of(i + 1, j) {
                    naive.push((i, j));
                }
            }
        }
        let mut profile: Vec<(u64, u64)> =
            p[..r].iter().copied().zip(q[..r].iter().copied()).collect();
        profile.sort_unstable_by_key(|&(_, j)| j);
        assert_eq!(profile, naive);
    }
    if m.significant_bits() <= u64::WIDTH {
        let (pq, rank_classical, packed) = natural_matrix_mod_ple_packed_classical(a, m).unwrap();
        assert_eq!(rank_classical, r);
        assert_eq!(
            pq.iter().map(|&x| u64::exact_from(x)).collect::<Vec<_>>(),
            [p.clone(), q.clone()].concat()
        );
        for i in 0..h {
            for j in 0..w {
                let x = packed.get(i, j).unwrap();
                if j < rank.min(i) {
                    assert_eq!(x, l.get(i, j).unwrap());
                } else if i < rank && j >= q[usize::exact_from(i)] {
                    assert_eq!(x, e.get(i, j).unwrap());
                }
            }
        }
    }
    (p, q, l, e, rank)
}

fn test(a: &str, m: &str, out: &str) {
    let a = NaturalMatrix::from_str(a).unwrap();
    let m = Natural::from_str(m).unwrap();
    let (p, q, l, e, rank) = verify_ple(&a, &m);
    assert_eq!(format!("({p:?}, {q:?}, {l}, {e}, {rank})"), out);
}

#[test]
fn test_mod_ple_decomposition() {
    test("[]_{0,0}", "7", "([], [], []_{0,0}, []_{0,0}, 0)");
    test("[]_{0,3}", "7", "([], [0, 1, 2], []_{0,0}, []_{0,3}, 0)");
    test("[]_{2,0}", "7", "([0, 1], [], []_{2,0}, []_{0,0}, 0)");
    test(
        "[0, 0; 0, 0]",
        "7",
        "([0, 1], [0, 1], []_{2,0}, []_{0,2}, 0)",
    );
    test(
        "[0, 1; 1, 0]",
        "7",
        "([1, 0], [0, 1], [1, 0; 0, 1], [1, 0; 0, 1], 2)",
    );
    test(
        "[1, 2, 3; 2, 4, 6; 1, 0, 1]",
        "7",
        "([0, 2, 1], [0, 1, 2], [1, 0; 1, 1; 2, 0], [1, 2, 3; 0, 5, 5], 2)",
    );
    test(
        "[0, 0; 1, 2; 2, 4; 0, 3]",
        "5",
        "([1, 3, 0, 2], [0, 1], [1, 0; 0, 1; 0, 0; 2, 0], [1, 2; 0, 3], 2)",
    );
    // - the classical algorithm on `Natural`s, with a modulus larger than a limb
    test(
        "[0, 1; 1, 0]",
        "170141183460469231731687303715884105727",
        "([1, 0], [0, 1], [1, 0; 0, 1], [1, 0; 0, 1], 2)",
    );
    test(
        "[1, 2, 3; 2, 4, 6; 1, 0, 1]",
        "170141183460469231731687303715884105727",
        "([0, 2, 1], [0, 1, 2], [1, 0; 1, 1; 2, 0], [1, 2, 3; 0, 170141183460469231731687303715884\
        105725, 170141183460469231731687303715884105725], 2)",
    );
    test(
        "[0, 0; 18446744073709551616, 2; 36893488147419103232, 4; 0, 3]",
        "170141183460469231731687303715884105727",
        "([1, 3, 0, 2], [0, 1], [1, 0; 0, 1; 0, 0; 2, 0], [18446744073709551616, 2; 0, 3], 2)",
    );
    test(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 6, 4]",
        "170141183460469231731687303715884105727",
        "([0, 1, 2], [1, 3, 0, 2], [1, 0; 85070591730234615865843651857942052864, 1; 8507059173023\
        4615865843651857942052865, 1], [0, 2, 4, 1; 0, 0, 0, 8507059173023461586584365185794205286\
        6], 2)",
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

// A pseudorandom element less than `m`.
fn pseudorandom_natural(m: &Natural, seed: &mut u64) -> Natural {
    (0..3).fold(Natural::ZERO, |x, _| {
        (x << 64u32) + Natural::from(splitmix64(seed))
    }) % m
}

// A matrix with pseudorandom elements less than `m`.
fn pseudorandom_matrix(height: u64, width: u64, m: &Natural, seed: &mut u64) -> NaturalMatrix {
    let elements = (0..height * width)
        .map(|_| pseudorandom_natural(m, seed))
        .collect();
    NaturalMatrix::from_owned_elements(height, width, elements)
}

// A pseudorandom `height` by `width` matrix modulo `m` with rank at most `rank`: a product of
// `height` by `rank` and `rank` by `width` matrices.
fn pseudorandom_matrix_with_rank(
    height: u64,
    width: u64,
    rank: u64,
    m: &Natural,
    seed: &mut u64,
) -> NaturalMatrix {
    let b = pseudorandom_matrix(height, rank, m, seed);
    let c = pseudorandom_matrix(rank, width, m, seed);
    b.mod_mul(c, m)
}

#[test]
fn test_mod_ple_decomposition_large() {
    let mut seed = 0;
    for (h, w, r, m) in [
        (20, 20, 20, "170141183460469231731687303715884105727"),
        (20, 20, 6, "170141183460469231731687303715884105727"),
        (20, 20, 15, "36893488147419103363"),
        (25, 18, 18, "36893488147419103363"),
        (
            12,
            30,
            12,
            "1606938044258990275541962092341162602522202993782792835301611",
        ),
        (20, 20, 7, "18446744073709551557"),
        (30, 12, 12, "1099511627791"),
    ] {
        let m = Natural::from_str(m).unwrap();
        let a = pseudorandom_matrix_with_rank(h, w, r, &m, &mut seed);
        verify_ple(&a, &m);
    }
}

#[test]
#[should_panic]
fn mod_ple_decomposition_fail_1() {
    // The modulus is zero.
    let a = NaturalMatrix::from_str("[1]").unwrap();
    a.mod_ple_decomposition(Natural::ZERO);
}

#[test]
#[should_panic]
fn mod_ple_decomposition_fail_2() {
    // The matrix is not reduced.
    let a = NaturalMatrix::from_str("[5]").unwrap();
    a.mod_ple_decomposition(Natural::from(5u32));
}

#[test]
#[should_panic]
fn mod_ple_decomposition_fail_3() {
    // A pivot is not invertible, with a modulus larger than a limb.
    let a = NaturalMatrix::from_str("[2, 1; 1, 1]").unwrap();
    a.mod_ple_decomposition(Natural::from_str("100000000000000000000000000000").unwrap());
}

#[test]
fn mod_ple_decomposition_properties() {
    natural_matrix_natural_pair_gen_var_5().test_properties(|(a, m)| {
        verify_ple(&a, &m);
    });
}
