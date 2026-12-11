// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::{CheckedDivisorSigma, DivisorSigma};
use malachite_base::oracle_row;
use malachite_base::test_util::generators::unsigned_gen;
use std::panic::catch_unwind;

fn divisor_sigma_helper<
    T: CheckedDivisorSigma<Output = T> + DivisorSigma<Output = T> + PrimitiveUnsigned,
>() {
    let test = |n: &str, k: u64, out: &str| {
        oracle_row!(
            "flint",
            "fmpz_divisor_sigma",
            "divisor_sigma({n}, {k}) = {out}"
        );
        if let Ok(n) = T::from_str(n) {
            let out = T::from_str(out).ok();
            assert_eq!(n.checked_divisor_sigma(k), out);
            if let Some(out) = out {
                assert_eq!(n.divisor_sigma(k), out);
            }
        }
    };
    // - in checked_divisor_sigma
    // - n == 0 in checked_divisor_sigma
    test("0", 0, "0");
    test("0", 1, "0");
    test("0", 2, "0");
    test("0", 3, "0");
    test("1", 0, "1");
    test("1", 1, "1");
    test("1", 2, "1");
    test("1", 3, "1");
    // - k == 0 in checked_divisor_sigma
    test("2", 0, "2");
    // - k != 0 in checked_divisor_sigma
    test("2", 1, "3");
    test("2", 2, "5");
    test("2", 3, "9");
    test("3", 0, "2");
    test("3", 1, "4");
    test("3", 2, "10");
    test("3", 3, "28");
    test("4", 0, "3");
    test("4", 1, "7");
    test("4", 2, "21");
    test("4", 3, "73");
    test("6", 0, "4");
    test("6", 1, "12");
    test("6", 2, "50");
    test("6", 3, "252");
    test("8", 0, "4");
    test("8", 1, "15");
    test("8", 2, "85");
    // - sum * q overflows in checked_divisor_sigma
    test("8", 3, "585");
    test("12", 0, "6");
    test("12", 1, "28");
    test("12", 2, "210");
    // - the product overflows in checked_divisor_sigma
    test("12", 3, "2044");
    test("30", 0, "8");
    test("30", 1, "72");
    test("30", 2, "1300");
    test("30", 3, "31752");
    test("36", 0, "9");
    test("36", 1, "91");
    test("36", 2, "1911");
    test("36", 3, "55261");
    test("97", 0, "2");
    test("97", 1, "98");
    // - p^k overflows in checked_divisor_sigma
    test("97", 2, "9410");
    test("97", 3, "912674");
    test("210", 0, "16");
    test("210", 1, "576");
    test("210", 2, "65000");
    test("210", 3, "10922688");
    test("243", 0, "6");
    test("243", 1, "364");
    test("243", 2, "66430");
    test("243", 3, "14900788");
    test("255", 0, "8");
    test("255", 1, "432");
    test("255", 2, "75400");
    test("255", 3, "17336592");
    test("256", 0, "9");
    test("256", 1, "511");
    test("256", 2, "87381");
    test("256", 3, "19173961");
    test("1023", 0, "8");
    test("1023", 1, "1536");
    test("1023", 2, "1173640");
    test("1023", 3, "1111122432");
    test("1025", 0, "6");
    test("1025", 1, "1302");
    test("1025", 2, "1094982");
    test("1025", 3, "1085590422");
    test("50519", 0, "6");
    test("50519", 1, "58824");
    test("50519", 2, "2605319862");
    test("50519", 3, "129310038066456");
    test("65535", 0, "16");
    test("65535", 1, "111456");
    test("65535", 2, "4980170000");
    test("65535", 3, "294281610543648");
    test("65536", 0, "17");
    test("65536", 1, "131071");
    test("65536", 2, "5726623061");
    test("65536", 3, "321685687669321");
    test("65537", 0, "2");
    test("65537", 1, "65538");
    test("65537", 2, "4295098370");
    test("65537", 3, "281487861809154");
    test("1000000007", 0, "2");
    test("1000000007", 1, "1000000008");
    test("1000000007", 2, "1000000014000000050");
    test("1000000007", 3, "1000000021000000147000000344");
    test("4294967295", 0, "32");
    test("4294967295", 1, "7304603328");
    test("4294967295", 2, "21390320049322900000");
    test("4294967295", 3, "82836701321685664954762953792");
    test("4294967296", 0, "33");
    test("4294967296", 1, "8589934591");
    test("4294967296", 2, "24595658764946068821");
    test("4294967296", 3, "90546471444873528678335943241");
    test("9999999967", 0, "2");
    test("9999999967", 1, "9999999968");
    test("9999999967", 2, "99999999340000001090");
    test("9999999967", 3, "999999990100000032669999964064");
    test("9223372036854775808", 0, "64");
    test("9223372036854775808", 1, "18446744073709551615");
    test(
        "9223372036854775808",
        2,
        "113427455640312821154458202477256070485",
    );
    test(
        "9223372036854775808",
        3,
        "896728819340954394833684203315380916586050777780576358985",
    );
    test("18446744073709551557", 0, "2");
    test("18446744073709551557", 1, "18446744073709551558");
    test(
        "18446744073709551557",
        2,
        "340282366920938461286658806734041124250",
    );
    test(
        "18446744073709551557",
        3,
        "6277101735386680703605810478201558575724398290789908405694",
    );
    test("18446744073709551615", 0, "128");
    test("18446744073709551615", 1, "31421980989189888768");
    test(
        "18446744073709551615",
        2,
        "394582720119343612458379271559442000000",
    );
    test(
        "18446744073709551615",
        3,
        "6562999663963156580498976583164496958739615059396145582336",
    );
    test("12157665459056928801", 0, "41");
    test("12157665459056928801", 1, "18236498188585393201");
    test(
        "12157665459056928801",
        2,
        "166284933091139163730593611482181209801",
    );
    test(
        "12157665459056928801",
        3,
        "1866126080680370872352148284490743695105763151673922302801",
    );
    test("18446744073709551617", 0, "4");
    test("18446744073709551617", 1, "18446811354131136516");
    test(
        "18446744073709551617",
        2,
        "340282366925465118592016216137989881860",
    );
    test(
        "18446744073709551617",
        3,
        "6277101735386681069411898225104450666934633442302891720708",
    );
    test("193434157622206251566810029741581937417", 0, "4");
    test(
        "193434157622206251566810029741581937417",
        1,
        "193434157622206251595707411973781933380",
    );
    test(
        "193434157622206251566810029741581937417",
        2,
        "37416773335012532891052274053236148412506497317378843308563641122420957062500",
    );
    test(
        "193434157622206251566810029741581937417",
        3,
        "72376820309991781667185870094290181187141573954837462710437864361326395585964325676062098\
        95058290923949476568977380",
    );
    test("170141183460469231731687303715884105728", 0, "128");
    test(
        "170141183460469231731687303715884105728",
        1,
        "340282366920938463463374607431768211455",
    );
    test(
        "170141183460469231731687303715884105728",
        2,
        "38597363079105398474523661669562635951089994888546854679819194669304376546645",
    );
    test(
        "170141183460469231731687303715884105728",
        3,
        "56288580280563541731827200143062305435828198957807780954211847720351031102138872302020380\
        36412130805829518284329545",
    );
    test("147808829414345923316083210206383297601", 0, "81");
    test(
        "147808829414345923316083210206383297601",
        1,
        "221713244121518884974124815309574946401",
    );
    test(
        "147808829414345923316083210206383297601",
        2,
        "24578381309444114202259488565864014535387931368026845865914426942245798899601",
    );
    test(
        "147808829414345923316083210206383297601",
        3,
        "33534477879215753154965796379177219883447720155666057725202007476150371959124399978259826\
        88724295504491963662525601",
    );
    test("340282366920938463463374607431768211297", 0, "2");
    test(
        "340282366920938463463374607431768211297",
        1,
        "340282366920938463463374607431768211298",
    );
    test(
        "340282366920938463463374607431768211297",
        2,
        "115792089237316195423570985008687907745060191984782132658104458844610838422210",
    );
    test(
        "340282366920938463463374607431768211297",
        3,
        "39402006196394479212279040100143613749846912704265621450904933555101589751295463480288453\
        092516368420479661609495074",
    );
    test("340282366920938463463374607431768211455", 0, "512");
    test(
        "340282366920938463463374607431768211455",
        1,
        "579635355680680760500280067547463052288",
    );
    test(
        "340282366920938463463374607431768211455",
        2,
        "134269541950098590683933054356432972826930858569490651761032259547522120000000",
    );
    test(
        "340282366920938463463374607431768211455",
        3,
        "41196616580005334876137995152015494821588001130400385285002907633044182627180378069874281\
        907193838239368623730213888",
    );
}

#[test]
fn test_divisor_sigma() {
    divisor_sigma_helper::<u8>();
    divisor_sigma_helper::<u16>();
    divisor_sigma_helper::<u32>();
    divisor_sigma_helper::<u64>();
    divisor_sigma_helper::<usize>();
    divisor_sigma_helper::<u128>();
}

fn divisor_sigma_fail_helper<T: DivisorSigma<Output = T> + PrimitiveUnsigned>() {
    assert_panic!(T::MAX.divisor_sigma(1));
}

#[test]
fn divisor_sigma_fail() {
    divisor_sigma_fail_helper::<u8>();
    divisor_sigma_fail_helper::<u16>();
    divisor_sigma_fail_helper::<u32>();
    divisor_sigma_fail_helper::<u64>();
    divisor_sigma_fail_helper::<usize>();
    divisor_sigma_fail_helper::<u128>();
}

fn divisor_sigma_properties_helper<
    T: CheckedDivisorSigma<Output = T> + DivisorSigma<Output = T> + PrimitiveUnsigned,
>() {
    unsigned_gen::<T>().test_properties(|n| {
        // u128 inputs are reduced to 100 bits, so that factoring them is quick
        let n = n >> T::WIDTH.saturating_sub(100);
        for k in 0..4u64 {
            let sigma = n.checked_divisor_sigma(k);
            // the same value computed in 128 bits, where it is representable
            let n_128: u128 = n.wrapping_into();
            if let Some(sigma_128) = n_128.checked_divisor_sigma(k) {
                let expected = if T::convertible_from(sigma_128) {
                    Some(T::wrapping_from(sigma_128))
                } else {
                    None
                };
                assert_eq!(sigma, expected);
            }
            if let Some(sigma) = sigma {
                assert_eq!(n.divisor_sigma(k), sigma);
                if n.is_prime() {
                    assert_eq!(
                        Some(sigma),
                        n.checked_pow(k).and_then(|p| p.checked_add(T::ONE))
                    );
                }
            }
        }
        if n != T::ZERO {
            assert_eq!(
                n.divisor_sigma(0),
                T::wrapping_from(
                    n.factor()
                        .into_iter()
                        .map(|(_, e)| u64::from(e) + 1)
                        .product::<u64>()
                )
            );
        }
    });
}

#[test]
fn divisor_sigma_properties() {
    divisor_sigma_properties_helper::<u8>();
    divisor_sigma_properties_helper::<u16>();
    divisor_sigma_properties_helper::<u32>();
    divisor_sigma_properties_helper::<u64>();
    divisor_sigma_properties_helper::<usize>();
    divisor_sigma_properties_helper::<u128>();

    // compare with a direct sum for small n
    for n in 1u64..2000 {
        for k in 0..4u32 {
            let sum: u64 = (1..=n).filter(|d| n % d == 0).map(|d| d.pow(k)).sum();
            assert_eq!(n.divisor_sigma(u64::from(k)), sum);
        }
    }
}
