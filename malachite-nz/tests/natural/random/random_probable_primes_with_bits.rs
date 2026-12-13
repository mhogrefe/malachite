// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::factorization::traits::IsProbablePrime;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::stats::common_values_map::common_values_map;
use malachite_nz::natural::random::random_probable_primes_with_bits;
use std::panic::catch_unwind;

fn random_probable_primes_with_bits_helper(bits: u64, expected_values: &[&str]) {
    let values = random_probable_primes_with_bits(EXAMPLE_SEED, bits)
        .take(20)
        .map(|p| p.to_string())
        .collect_vec();
    assert_eq!(
        values.iter().map(String::as_str).collect_vec(),
        expected_values
    );
}

fn random_probable_primes_with_bits_common_values_helper(
    bits: u64,
    expected_common_values: &[(&str, usize)],
) {
    let common_values = common_values_map(
        100000,
        10,
        random_probable_primes_with_bits(EXAMPLE_SEED, bits),
    )
    .into_iter()
    .map(|(p, freq)| (p.to_string(), freq))
    .collect_vec();
    assert_eq!(
        common_values
            .iter()
            .map(|(p, freq)| (p.as_str(), *freq))
            .collect_vec(),
        expected_common_values
    );
}

#[test]
fn test_random_probable_primes_with_bits() {
    random_probable_primes_with_bits_helper(
        2,
        &[
            "3", "3", "3", "3", "3", "3", "2", "2", "2", "3", "2", "3", "2", "3", "2", "2", "3",
            "3", "3", "3",
        ],
    );
    random_probable_primes_with_bits_helper(
        10,
        &[
            "881", "599", "727", "641", "647", "797", "839", "647", "599", "593", "857", "829",
            "691", "613", "683", "929", "733", "683", "751", "593",
        ],
    );
    random_probable_primes_with_bits_helper(
        100,
        &[
            "834112884250571316017711689193",
            "1096064561690550858427390195543",
            "1247194096045807604465004471959",
            "704568598090055117872122270247",
            "1015301622876522270733791140083",
            "837689367656030439844792993393",
            "1084747957861011199390295105429",
            "973314731021488404028939111787",
            "1196002048768531218173852199859",
            "761456303139220649117641483387",
            "912703878478929577244925656963",
            "1023938240778067871722149243583",
            "949633684361128073400362932457",
            "730023101729100520668994806637",
            "926272810872677849098111895281",
            "704234766730353372342648006107",
            "1119228559306138216150444832651",
            "719747437799214095436613928059",
            "680816444994959604672833230031",
            "1069490373657887965672092445091",
        ],
    );
    random_probable_primes_with_bits_helper(
        256,
        &[
            "90940578488510162533659490724030586846246437681175877305173649005623339367449",
            "67990936465117988210392646564976218942490357059543934313137551374763765079983",
            "87540175601457768086766371658159478292670441305532749023405437691639766510303",
            "77466830683435135031724370220411805237627946237487253677783708503971360214379",
            "93024543056590674406566586230078693727335088244691638716199323794781973767741",
            "81524880863735000056123110971175992931029398170802610876953696132553559928163",
            "88916356966431923316006030797594101873795801001171667001674341757428740881833",
            "99947697557808860755292991272606134354434711828593503615870466327112614534897",
            "70024653709050864914281687941482475432458848285661383981252602868360840681949",
            "81732792432021921092687049848282907143431701253678816488927847420201872268007",
            "104267269475418671654463803044185558480638125903865717240860139224686175083679",
            "72077921708822984953990711707002499740707208191037115680685956768934285975647",
            "77255694108687435882072791386629915994889131527686006060049837396338393060341",
            "87447886900328341714563840731819807906658731358113033094553347204423293705759",
            "67792641013579585198910477293923959189707071680546669486437405288082844889409",
            "79578894714747941604296230601450068549776866893405666771841690055085397892797",
            "65330171324377569649482699610605178418682416645085862261271046547429573607969",
            "96586626401498903875814630296337542037747672626577542774738439409557353137989",
            "105131277242237232796542532751094473815041456852161804446132470315530466967477",
            "69021285026620527044193775822283531782114378192779075826829119784499422819501",
        ],
    );

    // The 2-bit primes are 2 and 3, each with probability 1/2.
    random_probable_primes_with_bits_common_values_helper(2, &[("3", 50043), ("2", 49957)]);
    // The 6-bit primes are 37, 41, 43, 47, 53, 59, and 61, each with probability 1/7.
    random_probable_primes_with_bits_common_values_helper(
        6,
        &[
            ("59", 14390),
            ("53", 14380),
            ("61", 14306),
            ("43", 14301),
            ("41", 14267),
            ("37", 14225),
            ("47", 14131),
        ],
    );
    random_probable_primes_with_bits_common_values_helper(
        10,
        &[
            ("643", 1419),
            ("941", 1397),
            ("1013", 1387),
            ("661", 1382),
            ("733", 1382),
            ("727", 1375),
            ("991", 1375),
            ("547", 1373),
            ("557", 1370),
            ("563", 1369),
        ],
    );
}

#[test]
fn random_probable_primes_with_bits_fail() {
    assert_panic!(random_probable_primes_with_bits(EXAMPLE_SEED, 0));
    assert_panic!(random_probable_primes_with_bits(EXAMPLE_SEED, 1));
}

#[test]
fn random_probable_primes_with_bits_properties() {
    for bits in [2, 3, 10, 64, 65, 100, 128, 200] {
        for p in random_probable_primes_with_bits(EXAMPLE_SEED, bits).take(10) {
            assert!(p.is_probable_prime());
            assert_eq!(p.significant_bits(), bits);
        }
    }
}
