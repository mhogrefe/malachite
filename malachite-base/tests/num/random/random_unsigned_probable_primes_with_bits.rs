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
use malachite_base::num::random::random_unsigned_probable_primes_with_bits;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::stats::common_values_map::common_values_map;
use std::panic::catch_unwind;

fn random_unsigned_probable_primes_with_bits_helper<T: IsProbablePrime + PrimitiveUnsigned>(
    bits: u64,
    expected_values: &[T],
) {
    assert_eq!(
        random_unsigned_probable_primes_with_bits::<T>(EXAMPLE_SEED, bits)
            .take(20)
            .collect_vec()
            .as_slice(),
        expected_values
    );
}

fn random_unsigned_probable_primes_with_bits_common_values_helper<
    T: IsProbablePrime + PrimitiveUnsigned,
>(
    bits: u64,
    expected_common_values: &[(T, usize)],
) {
    assert_eq!(
        common_values_map(
            100000,
            10,
            random_unsigned_probable_primes_with_bits::<T>(EXAMPLE_SEED, bits)
        )
        .as_slice(),
        expected_common_values
    );
}

#[test]
fn test_random_unsigned_probable_primes_with_bits() {
    random_unsigned_probable_primes_with_bits_helper::<u8>(
        2,
        &[3, 3, 3, 2, 2, 2, 2, 3, 3, 2, 2, 3, 2, 2, 3, 2, 3, 2, 3, 3],
    );
    random_unsigned_probable_primes_with_bits_helper::<u8>(
        6,
        &[47, 37, 37, 41, 47, 61, 47, 61, 41, 53, 61, 53, 41, 53, 41, 41, 47, 41, 41, 43],
    );
    random_unsigned_probable_primes_with_bits_helper::<u8>(
        8,
        &[
            241, 239, 197, 229, 211, 239, 211, 163, 239, 149, 149, 151, 167, 241, 233, 167, 233,
            229, 229, 251,
        ],
    );
    random_unsigned_probable_primes_with_bits_helper::<u16>(
        16,
        &[
            61297, 41047, 38333, 51673, 37493, 65353, 64613, 50539, 59887, 56009, 44279, 58727,
            41597, 63659, 64627, 56767, 37049, 56359, 37561, 52517,
        ],
    );
    random_unsigned_probable_primes_with_bits_helper::<u32>(
        32,
        &[
            2381873899, 2461602587, 3441745031, 3156494423, 3008075069, 4104739867, 4158981097,
            2243260091, 3173155549, 4029612073, 3262431643, 3664058753, 3607270493, 3327300287,
            3930973621, 3502958383, 2202830711, 3364413851, 3589096657, 3303262819,
        ],
    );
    random_unsigned_probable_primes_with_bits_helper::<u64>(
        64,
        &[
            15878285358581546099,
            17703201532397579963,
            12456272409894032413,
            15160681727928509519,
            12657560109596622397,
            10881304982357105371,
            13198508750997674543,
            13714749941812750043,
            15645499470919893241,
            12723030951683454461,
            15455033058440548141,
            11660712569286977461,
            17275121897902943029,
            16978036436968170679,
            14069614136695050113,
            12412019105536307717,
            12323014500078767819,
            18441918072901088911,
            14329444774116034349,
            12566677936463681803,
        ],
    );
    random_unsigned_probable_primes_with_bits_helper::<u128>(
        100,
        &[
            834112884250571316017711689193,
            1096064561690550858427390195543,
            1247194096045807604465004471959,
            704568598090055117872122270247,
            1015301622876522270733791140083,
            837689367656030439844792993393,
            1084747957861011199390295105429,
            973314731021488404028939111787,
            1196002048768531218173852199859,
            761456303139220649117641483387,
            912703878478929577244925656963,
            1023938240778067871722149243583,
            949633684361128073400362932457,
            730023101729100520668994806637,
            926272810872677849098111895281,
            704234766730353372342648006107,
            1119228559306138216150444832651,
            719747437799214095436613928059,
            680816444994959604672833230031,
            1069490373657887965672092445091,
        ],
    );
    random_unsigned_probable_primes_with_bits_helper::<u128>(
        128,
        &[
            176513034234447748079620219745795774369,
            261154401773929965174808889004025783319,
            234956440773028018813589826011036574361,
            334502899793709895018586095372962982823,
            299258428872956456540508381325061040187,
            325180843831437853699422182573409891713,
            181274154434525412417565324559803782593,
            228961339877821614069105499766312431789,
            186931620884914304349824050473427888927,
            245816474330760973421675123906554969999,
            276408277152717705790855533132341217191,
            275372319071624557711945120208104051253,
            263217046952470922704536843299003642867,
            190324731386895125462189151502241265439,
            301843933689563692278198236095202437943,
            304319785592724285371544240816518172439,
            332101246489676236143691423026595948819,
            307940403011667894070260347602941466223,
            205016829336441188286335372362389201773,
            281822310817111647302791089277492111267,
        ],
    );

    // The 2-bit primes are 2 and 3, each with probability 1/2.
    random_unsigned_probable_primes_with_bits_common_values_helper::<u8>(
        2,
        &[(3, 50026), (2, 49974)],
    );
    // The 6-bit primes are 37, 41, 43, 47, 53, 59, and 61, each with probability 1/7.
    random_unsigned_probable_primes_with_bits_common_values_helper::<u8>(
        6,
        &[
            (43, 14419),
            (61, 14402),
            (59, 14355),
            (37, 14226),
            (41, 14222),
            (47, 14216),
            (53, 14160),
        ],
    );
    random_unsigned_probable_primes_with_bits_common_values_helper::<u16>(
        10,
        &[
            (719, 1434),
            (557, 1426),
            (853, 1411),
            (941, 1400),
            (823, 1390),
            (523, 1386),
            (727, 1383),
            (733, 1381),
            (751, 1379),
            (569, 1372),
        ],
    );
}

fn random_unsigned_probable_primes_with_bits_fail_helper<T: IsProbablePrime + PrimitiveUnsigned>() {
    assert_panic!(random_unsigned_probable_primes_with_bits::<T>(
        EXAMPLE_SEED,
        0
    ));
    assert_panic!(random_unsigned_probable_primes_with_bits::<T>(
        EXAMPLE_SEED,
        1
    ));
    assert_panic!(random_unsigned_probable_primes_with_bits::<T>(
        EXAMPLE_SEED,
        T::WIDTH + 1
    ));
}

#[test]
fn random_unsigned_probable_primes_with_bits_fail() {
    apply_fn_to_unsigneds!(random_unsigned_probable_primes_with_bits_fail_helper);
}

fn random_unsigned_probable_primes_with_bits_properties_helper<
    T: IsProbablePrime + PrimitiveUnsigned,
>() {
    for bits in 2..=T::WIDTH {
        for p in random_unsigned_probable_primes_with_bits::<T>(EXAMPLE_SEED, bits).take(20) {
            assert!(p.is_probable_prime());
            assert_eq!(p.significant_bits(), bits);
        }
    }
}

#[test]
fn random_unsigned_probable_primes_with_bits_properties() {
    apply_fn_to_unsigneds!(random_unsigned_probable_primes_with_bits_properties_helper);
}
