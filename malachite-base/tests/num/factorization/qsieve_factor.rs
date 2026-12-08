// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::qsieve::factor::u128_qsieve_factor;
use malachite_base::num::factorization::qsieve::stages::{
    u128_qsieve_polynomials, u128_qsieve_relations,
};
use malachite_base::num::factorization::traits::{ExpressAsPower, IsPrime};
use malachite_base::test_util::generators::unsigned_gen_var_1;

#[test]
fn test_u128_qsieve_factor() {
    let test = |n: u128, out: &[(u128, u64)]| {
        let mut factors = u128_qsieve_factor(n);
        factors.sort_unstable();
        assert_eq!(factors, out);
    };
    // - in knuth_schroeppel
    // - mod_8 == 1 in knuth_schroeppel
    // - mod_8 == 5 in knuth_schroeppel
    // - n_mod == 0 in knuth_schroeppel
    // - in small_factor_result
    // - cofactor != 1 in small_factor_result
    // - in u128_qsieve_factor
    // - small_factor != 0 in u128_qsieve_factor
    // - in init_with_tune
    // - in init
    // - QSIEVE_TUNE[i][0] > bits in init
    test(15, &[(3, 1), (5, 1)]);
    // - in kronecker_with_twos
    // - p % 8 == 3 || p % 8 == 5 in kronecker_with_twos
    // - mult == 0 in knuth_schroeppel
    // - kron * kronecker_with_twos(mult, p) == 1 in knuth_schroeppel
    test(35, &[(5, 1), (7, 1)]);
    // - weight > best_weight in knuth_schroeppel
    // - in compute_factor_base
    // - num == 0 in compute_factor_base
    // - n_mod == 0 in compute_factor_base
    // - kn_mod == 0 in compute_factor_base
    // - p % 8 == 3 || p % 8 == 5 in compute_factor_base
    // - kron * a.jacobi_symbol(p) == 1 in compute_factor_base
    // - in primes_init
    // - small_factor != 0 in primes_init
    // - small_factor != 0 in u128_qsieve_factor
    // - in wide_rem_u64
    // - in wide_significant_bits
    // - hi == 0 in wide_significant_bits
    // - in wide_mul_u64
    test(368413, &[(601, 1), (613, 1)]);
    // - in compute_target_a
    // - in sieve_init
    // - in poly_init
    // - in mul_mod
    // - in inv_mod
    // - in fb_p
    // - in a_is_new
    // - in init_a
    // - size != j in init_a
    // - fbi(i) == 0 || num_factors == 1 in init_a
    // - i == 7 in init_a
    // - s <= 3 in init_a
    // - in next_a
    // - s <= 3 in next_a
    // - !(i64::exact_from(self.curr_subset[0]) == span - s_i + 1) in next_a
    // - ret in next_a
    // - in init_poly_first
    // - b0 > p / 2 in init_poly_first
    // - temp >= p in init_poly_first
    // - temp2 >= p in init_poly_first
    // - temp2 > temp in init_poly_first
    // - !(temp2 > temp) in init_poly_first
    // - in init_poly_next
    // - !(sign) in init_poly_next
    // - !(s2 < 0) in init_poly_next
    // - s1 >= pp in init_poly_next
    // - s2 >= pp in init_poly_next
    // - in compute_c
    // - !(b_squared >= self.kn) in compute_c
    // - in remove
    // - in do_sieving
    // - self.soln2[pind] == 0 in do_sieving
    // - end - pos1 > 0 in do_sieving
    // - in evaluate_candidate
    // - !self.poly.c_valid in evaluate_candidate
    // - !(self.factor_base[0].p == 1) in evaluate_candidate
    // - exp != 0 in evaluate_candidate
    // - modp == self.soln1[j] as u64 || modp == self.soln2[j] as u64 in evaluate_candidate
    // - !(exp != 0) in evaluate_candidate
    // - extra_bits + i64::from(sieve[i]) > bits in evaluate_candidate
    // - i as u64 % p == self.poly.a_root[k] in evaluate_candidate
    // - !(i as u64 % p == self.poly.a_root[k]) in evaluate_candidate
    // - hit[t - j] && self.soln2[t] != 0 in evaluate_candidate
    // - r == 1 in evaluate_candidate
    // - in evaluate_sieve
    // - sieve[i] > bits in evaluate_sieve
    // - in collect_relations
    // - j > 0 in collect_relations
    // - in compare_relation
    // - c != Equal in compare_relation
    // - in remove_duplicates
    // - in mul_mod_u128
    // - in add_relation
    // - in process_relation
    // - !(rlist.len() < num_relations2) in process_relation
    // - in insert_relation
    // - e & 1 != 0 in insert_relation
    // - e != 0 in insert_relation
    // - f.exp & 1 != 0 in insert_relation
    // - in insert_entry
    // - in clear
    // - in reset_partials
    // - in linalg_init
    // - in reduce_matrix
    // - cols[i].data.iter().any(|&row| counts[row] < 2) in reduce_matrix
    // - !(cols[i].data.iter().any(|&row| counts[row] < 2)) in reduce_matrix
    // - c == reduced_cols in reduce_matrix
    // - reduced_cols > reduced_rows + extra_rels in reduce_matrix
    // - r == reduced_rows in reduce_matrix
    // - *c > 0 in reduce_matrix
    // - in mul_64x64_64x64
    // - ai & 1 != 0 in mul_64x64_64x64
    // - in precompute_nx64_64x64
    // - index & 1 != 0 in precompute_nx64_64x64
    // - in mul_nx64_64x64_acc
    // - in mul_64xn_nx64
    // - (j >> i) & 1 != 0 in mul_64xn_nx64
    // - in find_nonsingular_sub
    // - mask & (1 << i) == 0 in find_nonsingular_sub
    // - m[cj][0] & mask != 0 in find_nonsingular_sub
    // - found.is_some() in find_nonsingular_sub
    // - cj != ci && m[cj][0] & mask != 0 in find_nonsingular_sub
    // - m[cj][1] & mask != 0 in find_nonsingular_sub
    // - in mul_mxn_nx64
    // - in mul_trans_mxn_nx64
    // - in transpose_vector
    // - word & 1 != 0 in transpose_vector
    // - in combine_cols
    // - let Some(j) = (i..num_deps).find(|&j| amatrix[j][col] & mask != 0) in combine_cols
    // - amatrix[j][col] & mask != 0 in combine_cols
    // - row[col] & mask != 0 in combine_cols
    // - in block_lanczos
    // - vt_a_v[0].iter().all(|&w| w == 0) in block_lanczos
    // - in square_root
    // - get_null_entry(nullrows, i, l) in square_root
    // - self.factor_base[i].p.unsigned_abs() > 1 && half > maxexp in square_root
    // - ((self.prime_count[i] >> 1) >> k) & 1 != 0 in square_root
    // - p > 1 in square_root
    // - in refine
    // - temp != 1 && temp != p in refine
    // - temp2 != 1 in refine
    // - in refine_is_complete
    // - qs.init_a() in u128_qsieve_factor
    // - full_relation + num_cycles >= num_primes + extra_rels in u128_qsieve_factor
    // - ok == 1 in u128_qsieve_factor
    // - let Some(x) = block_lanczos(&mut state, nrows, ncols, &qs.matrix) in u128_qsieve_factor
    // - mask & (1 << i) != 0 in u128_qsieve_factor
    // - g != qs.n && g != 1 in u128_qsieve_factor
    // - refine_is_complete(qs.n, &facs) in u128_qsieve_factor
    // - !facs.is_empty() in u128_qsieve_factor
    // - in wide_floor_sqrt
    // - hi == 0 in wide_floor_sqrt
    // - in wide_sub
    // - in compute_second_prime
    test(7785119, &[(2411, 1), (3229, 1)]);
    // - self.factor_base[0].p == 1 in evaluate_candidate
    // - rlist.len() < num_relations2 in process_relation
    test(8929153, &[(2671, 1), (3343, 1)]);
    // - !(r == 1) in evaluate_candidate
    // - r != 0 && r < self.lp_bound && r.gcd(self.k) == 1 in evaluate_candidate
    // - in add_partial
    // - *count > 1 in add_partial
    // - in combine_relations
    // - let Some(t) = (u128::from(p) % n).mod_inverse(n) in combine_relations
    // - p != rel_list[first].lp in process_relation
    test(3740729087, &[(60611, 1), (61717, 1)]);
    // - self.factor_base[i].p < 0 && half & 1 != 0 in square_root
    // - neg && x != 0 in square_root
    test(2721079807, &[(43987, 1), (61861, 1)]);
    // - sign in init_poly_next
    // - s1 < 0 in init_poly_next
    // - s2 < 0 in init_poly_next
    test(142112290653881, &[(10250941, 1), (13863341, 1)]);
    // - rem <= num_factors in init_a
    test(2035860810919823, &[(42953993, 1), (47396311, 1)]);
    // - i - rem <= num_factors in init_a
    // - fbi(i + 1) > 0 && fbi(i - 1 - below) > 0 in init_a
    // - i64::exact_from(low) != self.low || i64::exact_from(high) != self.high in init_a
    test(10333017304128801371, &[(2987310043, 1), (3458970497, 1)]);
    // - rem == 0 && num_factors > 2 && fbi(i + 1) > 0 && fbi(i - 1 - below) > 0 in init_a
    // - i64::exact_from(low) != self.low || i64::exact_from(high) != self.high in init_a
    test(
        1831334136944462524069,
        &[(42325765591, 1), (43267596259, 1)],
    );
    // - !(s <= 3) in init_a
    // - lower_bound > temp in init_a
    // - !(temp > upper_bound) in init_a
    // - let Some(f) = found in init_a
    // - !(4 * (m + h + 1) / 3 >= span) in init_a
    // - s > 3 in init_a
    // - !(i64::exact_from(self.curr_subset[0]) == span - s_i + 1) in next_a
    // - n1 >= s_i - 1 && n4 >= 1 in next_a
    // - w <= 0 || w > n1 in next_a
    // - !self.curr_subset[..j].contains(&t) in next_a
    // - self.low_bound > temp in next_a
    // - !(temp > self.upp_bound) in next_a
    test(
        10335039139188216595488371,
        &[(2843760262529, 1), (3634286362099, 1)],
    );
    // - 4 * (m + h + 1) / 3 >= span in init_a
    // - temp > self.upp_bound in next_a
    // - lo > hi in next_a
    // - !(lo == 0) in next_a
    test(
        162919319524625204420872609,
        &[(10442082944581, 1), (15602185922989, 1)],
    );
    // - lo == 0 in next_a
    test(
        126373279689736625009983907,
        &[(9070679549453, 1), (13932063083119, 1)],
    );
    test(
        2466246330681633928115028681817597,
        &[(47150595626348309, 1), (52305730138082633, 1)],
    );
    // - y >= x in wide_floor_sqrt
    // - !(hi == 0) in wide_significant_bits
    test(
        162293355026849981814508314745798066931,
        &[(10624135994345076661, 1), (15275910917672184071, 1)],
    );
    // - num_factors > 2 && fbi(i + 2) > 0 && fbi(i - below) > 0 in init_a
    // - i64::exact_from(low) != self.low || i64::exact_from(high) != self.high in init_a
    test(433910868031239010043, &[(10687, 1), (40601746798094789, 1)]);
    // - mask != u64::MAX in find_nonsingular_sub
    // - dim0 == 0 in block_lanczos
    test(
        118626212105076055694354963447321,
        &[(117163, 1), (1012488687598269553479809867, 1)],
    );
    // - temp > upper_bound in init_a
    test(
        41621239184924886357672664851087804689,
        &[(2381363, 1), (5091339787, 1), (26126390011, 1), (131394720979, 1)],
    );
    // - self.a_used.contains(&a) in a_is_new
    // - !self.a_is_new(temp) in next_a
    test(
        30321471510367737226152935798835741679,
        &[(122579, 1), (247362692715454826896555982662901, 1)],
    );
    // - !(let Some(t) = (u128::from(p) % n).mod_inverse(n)) in combine_relations
    // - n.is_multiple_of(u128::from(p)) in combine_relations
    // - ok == -1 in u128_qsieve_factor
    test(
        37595717744465683762232883409844620669,
        &[(5581, 1), (6736376589225171790401878410651249, 1)],
    );
}

#[test]
fn u128_qsieve_factor_properties() {
    // u128_qsieve_factor requires an odd composite that is not a perfect power. Like FLINT's
    // qsieve_factor, it returns nontrivial factors whose product is n, which need not be prime; the
    // properties of Factor for u128, which uses it, check the primality of the full factorization.
    unsigned_gen_var_1::<u128>().test_properties(|n| {
        let n = n | 1;
        if n == 1 || n.is_prime() || n.express_as_power().is_some() {
            return;
        }
        let factors = u128_qsieve_factor(n);
        let mut product = 1u128;
        for &(f, e) in &factors {
            assert!(f > 1);
            assert_ne!(e, 0);
            product *= f.pow(u32::try_from(e).unwrap());
        }
        assert_eq!(product, n);
    });
}

#[test]
fn u128_qsieve_polynomials_small() {
    // For small inputs, the coefficient B can exceed sqrt(kn), so that C is positive.
    // - B^2 >= kn in compute_c
    for n in (3..2000u128).step_by(2) {
        u128_qsieve_polynomials(n, 2, 4);
    }
}

#[test]
fn u128_qsieve_relations_one() {
    // For n = 1, the multiplier is 1, kn is a square, and some polynomial values are zero.
    // - r == 0 in evaluate_candidate
    assert!(u128_qsieve_relations(1, 2).0);
}
