// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::IsProbablePrime;
use malachite_base::num::random::random_unsigned_probable_primes;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::stats::common_values_map::common_values_map;
use std::panic::catch_unwind;

fn random_unsigned_probable_primes_helper<T: IsProbablePrime + PrimitiveUnsigned>(
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    expected_values: &[T],
) {
    assert_eq!(
        random_unsigned_probable_primes::<T>(
            EXAMPLE_SEED,
            mean_bits_numerator,
            mean_bits_denominator
        )
        .take(20)
        .collect_vec()
        .as_slice(),
        expected_values
    );
}

fn random_unsigned_probable_primes_common_values_helper<T: IsProbablePrime + PrimitiveUnsigned>(
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    expected_common_values: &[(T, usize)],
) {
    assert_eq!(
        common_values_map(
            100000,
            10,
            random_unsigned_probable_primes::<T>(
                EXAMPLE_SEED,
                mean_bits_numerator,
                mean_bits_denominator
            )
        )
        .as_slice(),
        expected_common_values
    );
}

#[test]
fn test_random_unsigned_probable_primes() {
    random_unsigned_probable_primes_helper::<u8>(
        3,
        1,
        &[2, 41, 3, 61, 11, 23, 7, 3, 2, 2, 2, 2, 7, 5, 3, 2, 7, 5, 3, 3],
    );
    random_unsigned_probable_primes_helper::<u16>(
        10,
        1,
        &[
            5, 17, 619, 42569, 17, 11, 103, 1949, 733, 16183, 7, 103, 2, 5, 59, 29, 3, 29, 58147,
            613,
        ],
    );
    random_unsigned_probable_primes_helper::<u32>(
        16,
        1,
        &[
            101, 23, 1319, 2113, 29, 53, 2851, 12553, 65407, 27409, 53, 149, 7, 5, 7, 37, 2, 47,
            2884547, 875577553,
        ],
    );
    random_unsigned_probable_primes_helper::<u64>(
        32,
        1,
        &[
            37,
            11,
            271,
            73846032059,
            79026817,
            2080951687795103,
            31,
            1661962675517,
            31,
            9451243183,
            1803677,
            19995347,
            139,
            37,
            11,
            37075665064793,
            911497666021,
            53,
            31,
            737397739091191231,
        ],
    );
    random_unsigned_probable_primes_helper::<u128>(
        64,
        1,
        &[
            320997602107740912804762837776183,
            627618391723,
            285497,
            39962150501687046342111044850127,
            1103,
            378207959704215526876832722369405699,
            3641492479973687,
            163,
            1777,
            158743280253213166817,
            25549613,
            1270301,
            11,
            4651,
            987876467,
            47647566403,
            61670773621463,
            14796490826317154139719,
            1427,
            87211562319018581,
        ],
    );

    random_unsigned_probable_primes_common_values_helper::<u8>(
        3,
        1,
        &[
            (2, 25352),
            (3, 24916),
            (5, 12625),
            (7, 12569),
            (13, 6440),
            (11, 6229),
            (29, 1314),
            (17, 1291),
            (19, 1271),
            (23, 1247),
        ],
    );
    random_unsigned_probable_primes_common_values_helper::<u8>(
        4,
        1,
        &[
            (2, 17826),
            (3, 17566),
            (5, 12030),
            (7, 11772),
            (13, 7866),
            (11, 7857),
            (23, 2111),
            (31, 2091),
            (29, 2090),
            (19, 2084),
        ],
    );
}

fn random_unsigned_probable_primes_fail_helper<T: IsProbablePrime + PrimitiveUnsigned>() {
    assert_panic!(random_unsigned_probable_primes::<T>(EXAMPLE_SEED, 0, 1));
    assert_panic!(random_unsigned_probable_primes::<T>(EXAMPLE_SEED, 1, 0));
    assert_panic!(random_unsigned_probable_primes::<T>(EXAMPLE_SEED, 2, 1));
}

#[test]
fn random_unsigned_probable_primes_fail() {
    apply_fn_to_unsigneds!(random_unsigned_probable_primes_fail_helper);
}

fn random_unsigned_probable_primes_properties_helper<T: IsProbablePrime + PrimitiveUnsigned>() {
    for p in random_unsigned_probable_primes::<T>(EXAMPLE_SEED, 8, 1).take(1000) {
        assert!(p.is_probable_prime());
        assert!(p.significant_bits() >= 2);
    }
}

#[test]
fn random_unsigned_probable_primes_properties() {
    apply_fn_to_unsigneds!(random_unsigned_probable_primes_properties_helper);
}
