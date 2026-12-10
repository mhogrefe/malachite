// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Pow, PowerOf2};
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::{ExpressAsPower, IsPrime};
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::qsieve::factor::natural_qsieve_factor;
use malachite_nz::natural::factorization::qsieve::stages::{
    natural_qsieve_polynomials, natural_qsieve_relations,
};
use malachite_nz::test_util::generators::natural_gen_var_2;

#[test]
fn test_natural_qsieve_factor() {
    let test = |n: &str, out: &[(&str, u64)]| {
        let mut factors = natural_qsieve_factor(&Natural::from_str(n).unwrap());
        factors.sort_unstable();
        let factors: Vec<(String, u64)> =
            factors.iter().map(|(f, e)| (f.to_string(), *e)).collect();
        let out: Vec<(String, u64)> = out.iter().map(|&(f, e)| (f.to_string(), e)).collect();
        assert_eq!(factors, out);
    };
    // - in natural_qsieve_factor
    // - let Ok(n) = u128::try_from(n) in natural_qsieve_factor
    test("15", &[("3", 1), ("5", 1)]);
    // - in knuth_schroeppel
    // - Ok(k) in knuth_schroeppel
    // - in compute_factor_base
    // - num == 0 in compute_factor_base
    // - fb_prime < num_primes in compute_factor_base
    // - a.even() in compute_factor_base
    // - p % 8 == 3 || p % 8 == 5 in compute_factor_base
    // - kron * a.jacobi_symbol(p) == 1 in compute_factor_base
    // - in compute_target_a
    // - in primes_init
    // - in sieve_init
    // - lp < num_primes && fb[lp].p < QS_SMALL_BOUND in sieve_init
    // - bp < num_primes && fb[bp].p < BLOCK_SIZE in sieve_init
    // - !self.use_buckets in sieve_init
    // - in poly_init
    // - in mul_mod
    // - in inv_mod
    // - in fb_p
    // - in a_is_new
    // - in init_a
    // - size != j in init_a
    // - !(bits > 180) in init_a
    // - i > 7 in init_a
    // - i - rem <= num_factors in init_a
    // - fbi(i + 1) > 0 && fbi(i - 1 - below) > 0 in init_a
    // - i64::exact_from(low) != self.low || i64::exact_from(high) != self.high in init_a
    // - !(s <= 3) in init_a
    // - lo < hi in init_a
    // - !(temp > upper_bound) in init_a
    // - let Some(f) = found in init_a
    // - s > 3 in init_a
    // - in next_a
    // - !(s <= 3) in next_a
    // - (n1 << 2) / 3 + 1 < span in next_a
    // - n1 >= s_i - 1 && n4 >= 1 in next_a
    // - w <= 0 || w > n1 in next_a
    // - !self.curr_subset[..j].contains(&t) in next_a
    // - lo <= hi in next_a
    // - temp > self.upp_bound in next_a
    // - !(temp > self.upp_bound) in next_a
    // - lo > hi in next_a
    // - lo == 0 in next_a
    // - ret in next_a
    // - in init_poly_first
    // - b0 > (p >> 1) in init_poly_first
    // - temp >= p in init_poly_first
    // - temp2 >= p in init_poly_first
    // - temp2 > temp in init_poly_first
    // - !(temp2 > temp) in init_poly_first
    // - in init_poly_next
    // - v < self.s && (i >> v).even() in init_poly_next
    // - sign in init_poly_next
    // - !(sign) in init_poly_next
    // - s1 < 0 in init_poly_next
    // - s2 < 0 in init_poly_next
    // - s1 >= pp in init_poly_next
    // - s2 >= pp in init_poly_next
    // - in compute_c
    // - in bucket_alloc
    // - !self.use_buckets in bucket_alloc
    // - in sieve
    // - !(self.use_buckets) in sieve
    // - in integer_mod_u64
    // - in new
    // - in significant_bits
    // - in remove_odd
    // - in remove_twos
    // - Self::Word(r) in remove_twos
    // - in to_u64
    // - in evaluate_candidate
    // - !self.poly.c_valid in evaluate_candidate
    // - self.poly.small[0] = if self.factor_base[0].p == 1 in evaluate_candidate
    // - self.poly.small[j] = if modp == self.soln1[j] as u64 || modp == self.soln2[j] as u64 in
    //   evaluate_candidate
    // - exp != 0 in evaluate_candidate
    // - !(self.poly.small[j] = if modp == self.soln1[j] as u64 || modp == self.soln2[j] as u64) in
    //   evaluate_candidate
    // - extra_bits + i64::from(sieve[i]) > bits in evaluate_candidate
    // - i as u64 % p == self.poly.a_root[k] in evaluate_candidate
    // - !(i as u64 % p == self.poly.a_root[k]) in evaluate_candidate
    // - j < top && extra_bits < i64::from(sieve[i]) in evaluate_candidate
    // - hit[t - j] && self.soln2[t] != 0 in evaluate_candidate
    // - r == Some(1) in evaluate_candidate
    // - !(r == Some(1)) in evaluate_candidate
    // - r != 0 && r < self.lp_bound && r.coprime_with(self.k) in evaluate_candidate
    // - in evaluate_sieve
    // - j < nwords in evaluate_sieve
    // - j + 4 <= nwords && (word(sieve, j) | word(sieve, j + 1) | word(sieve, j + 2) | word(sieve,
    //   j + 3)) & QS_SCAN_MASK == 0 in evaluate_sieve
    // - word(sieve, j) & QS_SCAN_MASK == 0 in evaluate_sieve
    // - i < ((j + 1) << 3) && i < self.sieve_size in evaluate_sieve
    // - sieve[i] > bits in evaluate_sieve
    // - in collect_relations
    // - j > 0 in collect_relations
    // - in compare_relation
    // - c != Equal in compare_relation
    // - in remove_duplicates
    // - in combine_relations
    // - len != 0 && factor[len - 1].ind == factor[k].ind in combine_relations
    // - !(len != 0 && factor[len - 1].ind == factor[k].ind) in combine_relations
    // - in add_relation
    // - in add_partial
    // - *count > 1 in add_partial
    // - in process_relation
    // - p != rels.lp[list[first]] in process_relation
    // - !(rlist.len() < num_relations2) in process_relation
    // - in insert_relation
    // - e.odd() in insert_relation
    // - e != 0 in insert_relation
    // - f.exp.odd() in insert_relation
    // - in reset_partials
    // - in linalg_init
    // - in square_root
    // - get_null_entry(nullrows, i, l) in square_root
    // - !(orig == 0) in square_root
    // - self.factor_base[i].p < 0 && half.odd() in square_root
    // - self.factor_base[i].p.unsigned_abs() > 1 && half > maxexp in square_root
    // - ((self.prime_count[i] >> 1) >> k).odd() in square_root
    // - p > 1 in square_root
    // - neg && x != 0u32 in square_root
    // - in refine
    // - k < factors.len() in refine
    // - temp != 1u32 && temp != factors[k].0 in refine
    // - temp2 != 1u32 in refine
    // - in refine_is_complete
    // - qs.init_a() in natural_qsieve_factor
    // - i64::exact_from(qs.full_relation) + qs.num_cycles >= i64::exact_from(qs.num_primes +
    //   qs.extra_rels) in natural_qsieve_factor
    // - ok == 1 in natural_qsieve_factor
    // - let Some(x) = block_lanczos(&mut state, nrows, ncols, &qs.matrix) in natural_qsieve_factor
    // - mask.get_bit(i) in natural_qsieve_factor
    // - g != qs.n && g != 1u32 in natural_qsieve_factor
    // - refine_is_complete(&qs.n, &facs) in natural_qsieve_factor
    // - !facs.is_empty() in natural_qsieve_factor
    // - in small
    // - in factor
    // - in push
    // - in push_from
    // - in natural_mod_u64
    // - in init_with_tune
    // - in init
    // - in compute_second_prime
    // - j < self.num_primes && self.factor_base[j].p <= BLOCK_SIZE in compute_second_prime
    test(
        "572831535951060959293113436357475735521",
        &[("19534915247527427947", 1), ("29323471778233865443", 1)],
    );
    // - rlist.len() < num_relations2 in process_relation
    // - orig == 0 in square_root
    test(
        "806644543281693517842895737214483223779",
        &[("23193811802988039121", 1), ("34778437892549174899", 1)],
    );
    // - kn_mod == 0 in compute_factor_base
    // - rem <= num_factors in init_a
    // - num_factors > 2 && fbi(i + 2) > 0 && fbi(i - below) > 0 in init_a
    // - i64::exact_from(low) != self.low || i64::exact_from(high) != self.high in init_a
    // - lower_bound > temp in init_a
    // - in remove
    // - !(self.poly.small[0] = if self.factor_base[0].p == 1) in evaluate_candidate
    // - exp != 0 in evaluate_candidate
    test(
        "735688035596542727413934339733143244781603",
        &[("706251602111048718763", 1), ("1041679811270524408681", 1)],
    );
    // - !(((m + h + 1) << 2) / 3 >= span) in init_a
    // - self.low_bound > temp in next_a
    test(
        "848284513713256644967248402428360863551671107",
        &[("26236292982610574332439", 1), ("32332483643001698674613", 1)],
    );
    // - in sieve_block
    // - soln2[pind] == 0 in sieve_block
    // - isize::exact_from(pos) < bound in sieve_block
    // - pos + d1 < end in sieve_block
    // - pos < end in sieve_block
    // - !(pos < end) in sieve_block
    // - in do_sieving_buckets
    // - big < sieve_size in do_sieving_buckets
    // - b * QS_L1_SIZE < bigend in do_sieving_buckets
    // - self.use_buckets in sieve
    // - self.use_buckets in evaluate_candidate
    test(
        "920740586909693110234571568617668959819559093813",
        &[("935256179496900304218473", 1), ("984479554473496742457581", 1)],
    );
    test(
        "777258988751595237487165715062535628219183593947937",
        &[("21668395885441487397092221", 1), ("35870628950148462126452597", 1)],
    );
    // - rem == 0 && num_factors > 2 && fbi(i + 1) > 0 && fbi(i - 1 - below) > 0 in init_a
    // - i64::exact_from(low) != self.low || i64::exact_from(high) != self.high in init_a
    // - ((m + h + 1) << 2) / 3 >= span in init_a
    // - !(lo == 0) in next_a
    test(
        "1149481015142279848248970039252407786955230015284973943",
        &[("1026112973067268511348719057", 1), ("1120228518021985619580748999", 1)],
    );
    test(
        "1354182069045337618486128489124568634703627724111841554473",
        &[("34885231870021929383973955589", 1), ("38818204622828736244021843157", 1)],
    );
    test(
        "973919115617838510369156761885470167647891606205236625526463",
        &[("805054764729003474135358420229", 1), ("1209755110195115660707914383347", 1)],
    );
    // - in small_factor_result
    // - cofactor != 1u32 in small_factor_result
    // - small_factor != 0 in natural_qsieve_factor
    test(
        "3474165942546539493236185149306194639406362439",
        &[("3", 1), ("1158055314182179831078728383102064879802120813", 1)],
    );
    test(
        "104368413288834298532587939466955775585188670830257",
        &[("104729", 1), ("996556954509584723740205095694179984390079833", 1)],
    );
    test(
        "845817349044828109077433016503068557624256316587655651",
        &[("745024003197055999", 1), ("1025244453355283257", 1), ("1107334664512881157", 1)],
    );
    test(
        "833604440348892340001567021045147672267114104271",
        &[("1115599860210103031", 1), ("747225300110649027518195480041", 1)],
    );
    // - n_mod == 0 in compute_factor_base
    // - small_factor != 0 in primes_init
    // - small_factor != 0 in natural_qsieve_factor
    test(
        "9698468023882875343643170415235310130145867992287217",
        &[("7919", 1), ("1224708678353690534618407679660981200927625709343", 1)],
    );
    // - temp > upper_bound in init_a
    test(
        "892166113425814194308272581559716843853697864717",
        &[("7387496419925549113", 1), ("120767045114155927799067617909", 1)],
    );
    // - self.a_used.contains(a) in a_is_new
    // - !self.a_is_new(&temp) in next_a
    test(
        "624079761009595601069098054523290077747778114103",
        &[("654839", 1), ("1151304799", 1), ("827780605770950213911316396601823", 1)],
    );
    // - let Err(small_factor) = combine_relations(&mut rlist, &self.n, rels, list[k], list[first],
    //   p) in process_relation
    // - small_factor != 0 in process_relation
    // - ok == -1 in natural_qsieve_factor
    test(
        "910554627349862213593898438472131135910916202491",
        &[("42719", 1), ("21314979923450038942716319166462958775039589", 1)],
    );
}

#[test]
fn natural_qsieve_factor_properties() {
    // natural_qsieve_factor requires an odd composite that is not a perfect power. Like FLINT's
    // qsieve_factor, it returns nontrivial factors whose product is n, which need not be prime. The
    // inputs are mapped to odd numbers of 129 to 160 bits, so that the Natural sieve is used and
    // every input is factored quickly.
    natural_gen_var_2().test_properties(|n| {
        let n = n.mod_power_of_2(160) | Natural::power_of_2(128) | Natural::ONE;
        if n.is_prime() || n.express_as_power().is_some() {
            return;
        }
        let factors = natural_qsieve_factor(&n);
        let mut product = Natural::ONE;
        for (f, e) in &factors {
            assert!(*f > 1u32);
            assert_ne!(*e, 0);
            product *= f.pow(*e);
        }
        assert_eq!(product, n);
    });
}

#[test]
fn natural_qsieve_polynomials_small() {
    // For small inputs, the coefficient B can exceed sqrt(kn), so that C is positive.
    // - fbi(i) == 0 || num_factors == 1 in init_a
    // - i == 7 in init_a
    // - s <= 3 in init_a
    // - s <= 3 in next_a
    // - !(i64::exact_from(self.curr_subset[0]) == span - s_i + 1) in next_a
    for n in (3..2000u32).step_by(2) {
        natural_qsieve_polynomials(&Natural::from(n), 2, 4);
    }
}

#[test]
fn natural_qsieve_polynomials_large() {
    // Inputs of more than about 400 bits, whose targets for A have more than 180 bits, start the
    // search for the number of factors of A further up. The expected values were checked against
    // FLINT.
    let test = |n: &str, out: (bool, usize, i64, i64, u64)| {
        assert_eq!(
            natural_qsieve_polynomials(&Natural::from_str(n).unwrap(), 3, 4),
            out
        );
    };
    // - i < num_primes && fb[i].p < i64::exact_from(self.sieve_size) in sieve_init
    // - i == bp || fb[i].size != fb[i - 1].size || i - self.slice_start.last().unwrap() >= 65535 in
    //   sieve_init
    // - bits > 180 in init_a
    test(
        "82182250335449407910557290321049741969953386131154478661340364347933392128986977267815401\
        0406962662701413193545882872856627",
        (true, 15, 270, 921, 0xf61c8782250c4887),
    );
    // - bits > 190 in init_a
    test(
        "18427782494616553153297912375550441796034558102809569237602975678384557666834024989955696\
        49985084818168364566553387952226608089117",
        (true, 15, 516, 1788, 0xd937cab599d7f8b8),
    );
    // - bits > 210 in init_a
    test(
        "18224002166207219930428435332975290110029969908227112601928439239437830455734329897643357\
        14511760519444040429063098412337161005461099843212069",
        (true, 14, 1799, 6190, 0xf37ea5b74866c228),
    );
}

#[test]
fn natural_qsieve_relations_one() {
    // For n = 1, the multiplier is 1, kn is a square, and some polynomial values are zero.
    // - res == 0u32 in evaluate_candidate
    assert!(natural_qsieve_relations(&Natural::ONE, 2).0);
}

#[test]
fn natural_qsieve_relations_buckets() {
    // Inputs of at least about 250 bits have factor base primes of at least BLOCK_SIZE, which are
    // sieved with buckets. The expected values were checked against FLINT.
    let test = |n: &str, out: (bool, usize, i64, usize, usize, u64)| {
        assert_eq!(
            natural_qsieve_relations(&Natural::from_str(n).unwrap(), 1),
            out
        );
    };
    // - j < j1 in do_sieving_buckets
    // - j >= self.huge_prime || m <= 4 in do_sieving_buckets
    // - r1 < size32 in do_sieving_buckets
    // - !(r1 < size32) in do_sieving_buckets
    // - r2 < size32 in do_sieving_buckets
    // - !(r2 < size32) in do_sieving_buckets
    // - Self::Big(x) in remove
    // - natural_mod_u64(x, p) == 0 in remove
    // - Self::Big(x) in remove_twos
    // - t < stop in evaluate_candidate
    // - e[t..tend].iter().any(|&x| x as u16 == off) in evaluate_candidate
    // - x as u16 == off in evaluate_candidate
    test(
        "3547460758780443971714345477826908749707007827501045081518676523673319428629",
        (true, 334, 2, 2188, 2187, 0x72e064586122920f),
    );
    // - j >= self.huge_prime in do_sieving_buckets
    test(
        "5712121940018583198881227950135329335093132386365275137523333540358973849499823",
        (true, 263, 3, 1994, 1992, 0xdb9336a2cd9082aa),
    );
}
