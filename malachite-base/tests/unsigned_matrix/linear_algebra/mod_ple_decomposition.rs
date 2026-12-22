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
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
use malachite_base::num::modular::traits::{ModIsReduced, ModMul};
use malachite_base::test_util::generators::unsigned_matrix_unsigned_pair_gen_var_10;
use malachite_base::test_util::unsigned_matrix::linear_algebra::mod_ple_decomposition::*;
use malachite_base::test_util::unsigned_matrix::linear_algebra::mod_rank::*;
use malachite_base::unsigned_matrix::UnsignedMatrix;

// `a` with its rows permuted: row `i` of the result is row `p[i]` of `a`.
fn permute_rows<T: PrimitiveUnsigned>(a: &UnsignedMatrix<T>, p: &[u64]) -> UnsignedMatrix<T> {
    let mut elements = Vec::new();
    for &i in p {
        elements.extend(a.row_iter(i).copied());
    }
    UnsignedMatrix::from_owned_elements(a.height(), a.width(), elements)
}

// Whether `xs` is a permutation of `0..n` whose elements from position `k` on are increasing.
fn is_permutation_increasing_from(xs: &[u64], n: u64, k: usize) -> bool {
    let mut sorted = xs.to_vec();
    sorted.sort_unstable();
    sorted == (0..n).collect::<Vec<_>>() && xs[k.min(xs.len())..].is_sorted()
}

// Checks that `(p, q, l, e, rank)` is a PLE decomposition of `a` modulo `m` as
// `mod_ple_decomposition` describes, that it matches the packed decompositions computed by every
// algorithm, and that the rank check stops exactly when the rank is less than the smaller
// dimension.
fn verify_ple<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    m: T,
    p: &[u64],
    q: &[u64],
    l: &UnsignedMatrix<T>,
    e: &UnsignedMatrix<T>,
    rank: u64,
) {
    assert!(l.is_valid());
    assert!(e.is_valid());
    let (h, w) = (a.height(), a.width());
    let r = usize::exact_from(rank);
    assert_eq!((l.height(), l.width()), (h, rank));
    assert_eq!((e.height(), e.width()), (rank, w));
    assert!(l.mod_is_reduced(&m));
    assert!(e.mod_is_reduced(&m));
    // The rows without a pivot and the columns without a pivot are in increasing order, as are the
    // pivot columns.
    assert!(is_permutation_increasing_from(p, h, r));
    assert!(is_permutation_increasing_from(q, w, r));
    assert!(q[..r].is_sorted());
    for i in 0..h {
        for j in 0..rank {
            let x = *l.get(i, j).unwrap();
            if i == j {
                assert_eq!(x, T::ONE);
            } else if j > i {
                assert_eq!(x, T::ZERO);
            }
        }
    }
    for (k, &qk) in q[..r].iter().enumerate() {
        let k = u64::exact_from(k);
        assert!((0..qk).all(|j| *e.get(k, j).unwrap() == T::ZERO));
        assert_ne!(*e.get(k, qk).unwrap(), T::ZERO);
    }
    assert_eq!(permute_rows(a, p), l.mod_mul(e, m));
    assert_eq!(rank, unsigned_matrix_mod_rank_naive(a, m));
    if h * w <= 144 {
        let profile: Vec<(u64, u64)> = p[..r].iter().copied().zip(q[..r].iter().copied()).collect();
        let mut profile_by_column = profile.clone();
        profile_by_column.sort_unstable_by_key(|&(_, j)| j);
        assert_eq!(profile_by_column, unsigned_matrix_rank_profile_naive(a, m));
    }
    let packed = unsigned_matrix_mod_ple_packed(a, m, None);
    assert_eq!(packed.0, Some(r));
    assert_eq!(unsigned_matrix_mod_ple_packed_classical(a, m, None), packed);
    assert_eq!(unsigned_matrix_mod_ple_packed_delayed(a, m, None), packed);
    assert_eq!(unsigned_matrix_mod_ple_packed_crout(a, m, None), packed);
    assert_eq!(unsigned_matrix_mod_ple_packed_recursive(a, m, None), packed);
    for cutoff in [2, 3, 5] {
        assert_eq!(
            unsigned_matrix_mod_ple_packed_recursive_cutoff(a, m, None, cutoff),
            packed
        );
    }
    // With the rank check, the decomposition stops once more columns than the difference of the
    // dimensions have no pivot, which happens exactly when the rank is less than the smaller
    // dimension.
    let max_nonpivots = Some(usize::exact_from(w - h.min(w)));
    let full_rank = rank == h.min(w);
    for checked in [
        unsigned_matrix_mod_ple_packed(a, m, max_nonpivots),
        unsigned_matrix_mod_ple_packed_classical(a, m, max_nonpivots),
        unsigned_matrix_mod_ple_packed_delayed(a, m, max_nonpivots),
        unsigned_matrix_mod_ple_packed_crout(a, m, max_nonpivots),
        unsigned_matrix_mod_ple_packed_recursive(a, m, max_nonpivots),
        unsigned_matrix_mod_ple_packed_recursive_cutoff(a, m, max_nonpivots, 2),
    ] {
        if full_rank {
            assert_eq!(checked, packed);
        } else {
            assert_eq!(checked.0, None);
        }
    }
}

fn test<T: PrimitiveUnsigned>(a: &str, m: T, out: &str)
where
    <UnsignedMatrix<T> as FromStr>::Err: Debug,
{
    let a = UnsignedMatrix::<T>::from_str(a).unwrap();
    let (p, q, l, e, rank) = (&a).mod_ple_decomposition(m);
    verify_ple(&a, m, &p, &q, &l, &e, rank);
    assert_eq!(
        a.clone().mod_ple_decomposition(m),
        (p.clone(), q.clone(), l.clone(), e.clone(), rank)
    );
    assert_eq!(format!("({p:?}, {q:?}, {l}, {e}, {rank})"), out);
}

#[test]
fn test_mod_ple_decomposition() {
    test::<u64>("[]_{0,0}", 7, "([], [], []_{0,0}, []_{0,0}, 0)");
    test::<u64>("[]_{0,3}", 7, "([], [0, 1, 2], []_{0,0}, []_{0,3}, 0)");
    test::<u64>("[]_{2,0}", 7, "([0, 1], [], []_{2,0}, []_{0,0}, 0)");
    test::<u64>("[0, 0; 0, 0]", 7, "([0, 1], [0, 1], []_{2,0}, []_{0,2}, 0)");
    test::<u64>("[5]", 7, "([0], [0], [1], [5], 1)");
    test::<u64>(
        "[1, 2; 3, 4]",
        7,
        "([0, 1], [0, 1], [1, 0; 3, 1], [1, 2; 0, 5], 2)",
    );
    test::<u64>(
        "[0, 1; 1, 0]",
        7,
        "([1, 0], [0, 1], [1, 0; 0, 1], [1, 0; 0, 1], 2)",
    );
    test::<u64>(
        "[0, 0, 1; 0, 1, 0; 1, 0, 0]",
        5,
        "([2, 1, 0], [0, 1, 2], [1, 0, 0; 0, 1, 0; 0, 0, 1], [1, 0, 0; 0, 1, 0; 0, 0, 1], 3)",
    );
    test::<u64>(
        "[1, 2, 3; 2, 4, 6; 1, 0, 1]",
        7,
        "([0, 2, 1], [0, 1, 2], [1, 0; 1, 1; 2, 0], [1, 2, 3; 0, 5, 5], 2)",
    );
    test::<u64>(
        "[0, 2, 4, 1; 0, 1, 2, 3; 0, 3, 1, 4]",
        5,
        "([0, 1, 2], [1, 0, 2, 3], [1; 3; 4], [0, 2, 4, 1], 1)",
    );
    test::<u64>(
        "[0, 0; 1, 2; 2, 4; 0, 3]",
        5,
        "([1, 3, 0, 2], [0, 1], [1, 0; 0, 1; 0, 0; 2, 0], [1, 2; 0, 3], 2)",
    );
    test::<u64>(
        "[0, 0, 0; 0, 0, 0]",
        1,
        "([0, 1], [0, 1, 2], []_{2,0}, []_{0,3}, 0)",
    );
    // - the inversion-free classical algorithm, with a zero multiplier: e == 0 and d != 1
    test::<u64>(
        "[2, 1, 1; 0, 1, 1; 1, 0, 1]",
        65521,
        "([0, 1, 2], [0, 1, 2], [1, 0, 0; 0, 1, 0; 32761, 32760, 1], [2, 1, 1; 0, 1, 1; 0, 0, 1], \
        3)",
    );
    test::<u8>(
        "[200, 100, 7; 13, 250, 1]",
        251,
        "([0, 1], [0, 1, 2], [1, 0; 172, 1], [200, 100, 7; 0, 118, 52], 2)",
    );
    test::<u64>(
        "[18446744073709551556, 1; 5, 18446744073709551550]",
        18446744073709551557,
        "([0, 1], [0, 1], [1, 0; 18446744073709551552, 1], [18446744073709551556, 1; 0, 1844674407\
        3709551555], 2)",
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

// A matrix with pseudorandom elements less than `m`, from the SplitMix64 generator.
fn pseudorandom_matrix(height: u64, width: u64, m: u64, seed: &mut u64) -> UnsignedMatrix<u64> {
    let mut elements = Vec::new();
    for _ in 0..height * width {
        let x = splitmix64(seed);
        elements.push(x % m);
    }
    UnsignedMatrix::from_owned_elements(height, width, elements)
}

// A pseudorandom `height` by `width` matrix modulo `m` with rank at most `rank`: a product of
// `height` by `rank` and `rank` by `width` matrices.
fn pseudorandom_matrix_with_rank(
    height: u64,
    width: u64,
    rank: u64,
    m: u64,
    seed: &mut u64,
) -> UnsignedMatrix<u64> {
    let b = pseudorandom_matrix(height, rank, m, seed);
    let c = pseudorandom_matrix(rank, width, m, seed);
    b.mod_mul(c, m)
}

// A pseudorandom `n` by `n` matrix modulo `m` whose bottom-left `n - k` by `k` block is zero, so
// that the rows below the first `k` have at least `k` leading zero multipliers.
fn pseudorandom_block_upper_matrix(n: u64, k: u64, m: u64, seed: &mut u64) -> UnsignedMatrix<u64> {
    let mut a = pseudorandom_matrix(n, n, m, seed);
    for i in k..n {
        for j in 0..k {
            *a.get_mut(i, j).unwrap() = 0;
        }
    }
    a
}

fn verify_default<T: PrimitiveUnsigned>(a: &UnsignedMatrix<T>, m: T) {
    let (p, q, l, e, rank) = a.mod_ple_decomposition(m);
    verify_ple(a, m, &p, &q, &l, &e, rank);
}

#[test]
fn test_mod_ple_decomposition_large() {
    let mut seed = 0;
    for (h, w, r, m) in [
        (40, 40, 40, 2),
        (100, 100, 100, 2),
        (100, 100, 40, 2),
        (100, 100, 10, 2),
        (100, 100, 70, 2),
        (30, 70, 30, 2),
        (8, 8, 8, 65521),
        (8, 6, 5, 16777259),
        (5, 8, 5, 4294967311),
        (20, 8, 8, 9223372036854775837),
        (100, 80, 50, 1099511627791),
        (40, 30, 30, 1099511627791),
        (20, 20, 20, 9223372036854775837),
        (20, 20, 9, 9223372036854775837),
        (130, 130, 40, 18446744073709551557),
        (140, 140, 140, 1099511627791),
        (60, 300, 60, 1099511627791),
        (120, 140, 140, 4611686018427388039),
        (60, 60, 60, 2305843009213693951),
    ] {
        let a = pseudorandom_matrix_with_rank(h, w, r, m, &mut seed);
        verify_default(&a, m);
    }
    // - Crout, with rows whose leading zero multipliers are skipped
    for (n, k, m) in [(60, 20, 1099511627791), (60, 40, 4611686018427388039)] {
        let a = pseudorandom_block_upper_matrix(n, k, m, &mut seed);
        verify_default(&a, m);
    }
    // - three words with too many terms for narrow types, which falls back to the classical
    //   algorithm
    // - three words with few enough terms
    for n in [200, 100] {
        let b = pseudorandom_matrix(n, n, 251, &mut seed);
        let a = UnsignedMatrix::<u8>::from_owned_elements(
            n,
            n,
            b.elements_ref()
                .iter()
                .map(|&x| u8::exact_from(x))
                .collect(),
        );
        verify_default(&a, 251);
    }
    // - two words, accumulated in a `u64` for narrow types
    // - three words, accumulated in a `u128` for narrow types
    let narrow = |a: &UnsignedMatrix<u64>| {
        UnsignedMatrix::<u32>::from_owned_elements(
            a.height(),
            a.width(),
            a.elements_ref()
                .iter()
                .map(|&x| u32::exact_from(x))
                .collect(),
        )
    };
    for (n, r, m) in [(60, 60, 1048573), (60, 30, 4294967291), (100, 100, 536870909)] {
        let b = pseudorandom_matrix_with_rank(n, n, r, m, &mut seed);
        let a = narrow(&b);
        let m_32 = u32::exact_from(m);
        verify_default(&a, m_32);
        let (p, q, l, e, rank) = (&a).mod_ple_decomposition(m_32);
        let (p_64, q_64, l_64, e_64, rank_64) = (&b).mod_ple_decomposition(m);
        assert_eq!((p, q, rank), (p_64, q_64, rank_64));
        assert_eq!(l, narrow(&l_64));
        assert_eq!(e, narrow(&e_64));
    }
}

#[test]
#[should_panic]
fn mod_ple_decomposition_fail_1() {
    // The modulus is zero.
    let a = UnsignedMatrix::<u64>::from_str("[1]").unwrap();
    a.mod_ple_decomposition(0);
}

#[test]
#[should_panic]
fn mod_ple_decomposition_fail_2() {
    // The matrix is not reduced.
    let a = UnsignedMatrix::<u64>::from_str("[5]").unwrap();
    a.mod_ple_decomposition(5);
}

#[test]
#[should_panic]
fn mod_ple_decomposition_fail_3() {
    // A pivot is not invertible.
    let a = UnsignedMatrix::<u64>::from_str("[2, 1; 1, 1]").unwrap();
    a.mod_ple_decomposition(4);
}

#[test]
fn mod_ple_decomposition_properties() {
    unsigned_matrix_unsigned_pair_gen_var_10().test_properties(|(a, m)| {
        verify_default(&a, m);
        let (p, q, l, e, rank) = (&a).mod_ple_decomposition(m);
        // The decomposition of the transpose has the same rank, and the pivots of the rank profile
        // matrix transposed.
        let (pt, qt, _, _, rank_t) = a.transpose().mod_ple_decomposition(m);
        assert_eq!(rank_t, rank);
        let r = usize::exact_from(rank);
        let mut profile: Vec<(u64, u64)> =
            p[..r].iter().copied().zip(q[..r].iter().copied()).collect();
        let mut profile_t: Vec<(u64, u64)> = qt[..r]
            .iter()
            .copied()
            .zip(pt[..r].iter().copied())
            .collect();
        profile.sort_unstable();
        profile_t.sort_unstable();
        assert_eq!(profile, profile_t);
        assert_eq!(a.mod_ple_decomposition(m), (p, q, l, e, rank));
    });
}
