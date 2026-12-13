// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::random::random_primitive_ints;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::strings::ToDebugString;
use malachite_nz::natural::random::get_random_prime_with_bits;
use std::panic::catch_unwind;

fn get_random_prime_with_bits_helper(bits: u64, out: &str) {
    let mut xs = random_primitive_ints(EXAMPLE_SEED);
    let ps = (0..10)
        .map(|_| get_random_prime_with_bits(&mut xs, bits))
        .collect_vec();
    assert_eq!(ps.to_debug_string(), out);
}

#[test]
fn test_get_random_prime_with_bits() {
    get_random_prime_with_bits_helper(2, "[3, 3, 3, 3, 3, 3, 2, 2, 2, 3]");
    get_random_prime_with_bits_helper(3, "[5, 7, 5, 5, 7, 5, 7, 5, 7, 7]");
    get_random_prime_with_bits_helper(10, "[881, 599, 727, 641, 647, 797, 839, 647, 599, 593]");
    get_random_prime_with_bits_helper(
        100,
        "[834112884250571316017711689193, 1096064561690550858427390195543, 12471940960458076044650\
        04471959, 704568598090055117872122270247, 1015301622876522270733791140083, 837689367656030\
        439844792993393, 1084747957861011199390295105429, 973314731021488404028939111787, 11960020\
        48768531218173852199859, 761456303139220649117641483387]",
    );
    get_random_prime_with_bits_helper(
        256,
        "[90940578488510162533659490724030586846246437681175877305173649005623339367449, 679909364\
        65117988210392646564976218942490357059543934313137551374763765079983, 87540175601457768086\
        766371658159478292670441305532749023405437691639766510303, 7746683068343513503172437022041\
        1805237627946237487253677783708503971360214379, 930245430565906744065665862300786937273350\
        88244691638716199323794781973767741, 81524880863735000056123110971175992931029398170802610\
        876953696132553559928163, 8891635696643192331600603079759410187379580100117166700167434175\
        7428740881833, 999476975578088607552929912726061343544347118285935036158704663271126145348\
        97, 70024653709050864914281687941482475432458848285661383981252602868360840681949, 8173279\
        2432021921092687049848282907143431701253678816488927847420201872268007]",
    );
}

#[test]
fn get_random_prime_with_bits_fail() {
    assert_panic!(get_random_prime_with_bits(
        &mut random_primitive_ints(EXAMPLE_SEED),
        0
    ));
    assert_panic!(get_random_prime_with_bits(
        &mut random_primitive_ints(EXAMPLE_SEED),
        1
    ));
}

#[test]
fn get_random_prime_with_bits_properties() {
    let mut xs = random_primitive_ints(EXAMPLE_SEED);
    for bits in 2..=200 {
        let p = get_random_prime_with_bits(&mut xs, bits);
        assert!(p.is_prime());
        assert_eq!(p.significant_bits(), bits);
    }
}
