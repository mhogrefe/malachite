// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Pow;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::factorization::traits::{IsPrime, IsProbablePrime};
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor::{
    CofactorPrimality, FactorList, natural_factor_smooth, natural_factor_smooth_adaptive,
};
use malachite_nz::test_util::generators::natural_gen_var_2;

// Writes the factors as `p^e×q×...`, omitting exponents of 1, sorted, except that the cofactor of
// an incomplete factorization stays last.
fn normalized_string(factors: &FactorList, complete: bool) -> String {
    let mut factors = factors.factors.clone();
    let len = factors.len();
    let sorted_len = if complete { len } else { len - 1 };
    factors[..sorted_len].sort_unstable();
    let s: Vec<String> = factors
        .iter()
        .map(|(p, e)| {
            if *e == 1 {
                p.to_string()
            } else {
                format!("{p}^{e}")
            }
        })
        .collect();
    if s.is_empty() {
        "1".to_string()
    } else {
        s.join("×")
    }
}

#[test]
fn test_natural_factor_smooth() {
    let test = |n: &str, bits: u64, primality: CofactorPrimality, out: &str, out_complete: bool| {
        let (factors, complete) =
            natural_factor_smooth(&Natural::from_str(n).unwrap(), bits, primality);
        assert_eq!(normalized_string(&factors, complete), out);
        assert_eq!(complete, out_complete);
    };
    test(
        "11761118835872066140072258839150893311127",
        1,
        CofactorPrimality::Proven,
        "11761118835872066140072258839150893311127",
        false,
    );
    test(
        "28096058391920229284499503824104794097705156348398758657891",
        1,
        CofactorPrimality::Proven,
        "28096058391920229284499503824104794097705156348398758657891",
        false,
    );
    test(
        "14541067507260256125587695783128302193909160900795607",
        1,
        CofactorPrimality::Proven,
        "14541067507260256125587695783128302193909160900795607",
        false,
    );
    // - primality != ProvenAfterEcm && is_prime_with(&n2, primality) in factor_smooth_helper
    test(
        "25729060063423480067",
        1,
        CofactorPrimality::Proven,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        1,
        CofactorPrimality::Proven,
        "803754957437569882567",
        true,
    );
    test(
        "14541067507260256125587695783128302193909160900795607",
        16,
        CofactorPrimality::Proven,
        "10007×1205441656827245837690401^2",
        false,
    );
    test(
        "27197321765118367195207444840776742476912967687896231599962973190493449497927",
        16,
        CofactorPrimality::Proven,
        "15527×1205441656827245837690401^3",
        false,
    );
    test(
        "8539977561827362125512550456383324902499240382499631475686476847",
        16,
        CofactorPrimality::Proven,
        "10007×923796717854957794828275114739^2",
        false,
    );
    test(
        "25729060063423480067",
        16,
        CofactorPrimality::Proven,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        16,
        CofactorPrimality::Proven,
        "803754957437569882567",
        true,
    );
    // - primality == Probable in is_prime_with
    test(
        "14541067507260256125587695783128302193909160900795607",
        30,
        CofactorPrimality::Probable,
        "10007×1205441656827245837690401^2",
        false,
    );
    test(
        "27197321765118367195207444840776742476912967687896231599962973190493449497927",
        30,
        CofactorPrimality::Probable,
        "15527×1205441656827245837690401^3",
        false,
    );
    test(
        "8539977561827362125512550456383324902499240382499631475686476847",
        30,
        CofactorPrimality::Probable,
        "10007×923796717854957794828275114739^2",
        false,
    );
    test(
        "25729060063423480067",
        30,
        CofactorPrimality::Probable,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        30,
        CofactorPrimality::Probable,
        "803754957437569882567",
        true,
    );
    test(
        "25729060063423480067",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "25729060063423480067",
        false,
    );
    test(
        "803754957437569882567",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "803754957437569882567",
        false,
    );
    test(
        "827465940949236891779044855927",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "827465940949236891779044855927",
        false,
    );
    test(
        "1093149648298847539036081",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "1045537970759^2",
        true,
    );
    test(
        "297701083149157834528267658681",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "6677185961^3",
        true,
    );
    test(
        "583515853866205885112988195353380156151",
        60,
        CofactorPrimality::Proven,
        "583515853866205885112988195353380156151",
        false,
    );
    test(
        "600692457558643599098319412703872685686159",
        60,
        CofactorPrimality::Proven,
        "600692457558643599098319412703872685686159",
        false,
    );
    test(
        "686147769177298535164162403888404548453413635573",
        60,
        CofactorPrimality::Proven,
        "686147769177298535164162403888404548453413635573",
        false,
    );
    test(
        "25729060063423480067",
        60,
        CofactorPrimality::Proven,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        60,
        CofactorPrimality::Proven,
        "803754957437569882567",
        true,
    );
    // - exp != 0 in factor_smooth_helper
    test(
        "3168634712053663712218891863863843073288044544",
        20,
        CofactorPrimality::Proven,
        "2^70×3×894645999641032025988877",
        true,
    );
    // - let [x] = xs[..] after trial division in factor_smooth_helper
    // - x != 1 in factor_smooth_helper
    test(
        "36472996632481761043195504821",
        20,
        CofactorPrimality::Proven,
        "3^41×1000000007",
        true,
    );
    test(
        "717897987691852588770249",
        20,
        CofactorPrimality::Proven,
        "3^50",
        true,
    );
    // - n2 == 1 in factor_smooth_helper
    test(
        "7236480619732285074696677",
        40,
        CofactorPrimality::Proven,
        "84317^3×109873^2",
        true,
    );
    // - n2.significant_bits() < bits in factor_smooth_helper
    test(
        "16609635759143237669067127",
        40,
        CofactorPrimality::Proven,
        "103093^2×116047^3",
        true,
    );
}

#[test]
fn test_natural_factor_smooth_adaptive() {
    let test = |n: &str, bits: u64, primality: CofactorPrimality, out: &str, out_complete: bool| {
        let (factors, complete) =
            natural_factor_smooth_adaptive(&Natural::from_str(n).unwrap(), bits, primality);
        assert_eq!(normalized_string(&factors, complete), out);
        assert_eq!(complete, out_complete);
    };
    test(
        "11761118835872066140072258839150893311127",
        1,
        CofactorPrimality::Proven,
        "11761118835872066140072258839150893311127",
        false,
    );
    test(
        "28096058391920229284499503824104794097705156348398758657891",
        1,
        CofactorPrimality::Proven,
        "28096058391920229284499503824104794097705156348398758657891",
        false,
    );
    test(
        "14541067507260256125587695783128302193909160900795607",
        1,
        CofactorPrimality::Proven,
        "14541067507260256125587695783128302193909160900795607",
        false,
    );
    test(
        "25729060063423480067",
        1,
        CofactorPrimality::Proven,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        1,
        CofactorPrimality::Proven,
        "803754957437569882567",
        true,
    );
    test(
        "14541067507260256125587695783128302193909160900795607",
        16,
        CofactorPrimality::Proven,
        "10007×1205441656827245837690401^2",
        false,
    );
    test(
        "27197321765118367195207444840776742476912967687896231599962973190493449497927",
        16,
        CofactorPrimality::Proven,
        "15527×1205441656827245837690401^3",
        false,
    );
    test(
        "8539977561827362125512550456383324902499240382499631475686476847",
        16,
        CofactorPrimality::Proven,
        "10007×923796717854957794828275114739^2",
        false,
    );
    test(
        "25729060063423480067",
        16,
        CofactorPrimality::Proven,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        16,
        CofactorPrimality::Proven,
        "803754957437569882567",
        true,
    );
    test(
        "14541067507260256125587695783128302193909160900795607",
        30,
        CofactorPrimality::Probable,
        "10007×1205441656827245837690401^2",
        false,
    );
    test(
        "27197321765118367195207444840776742476912967687896231599962973190493449497927",
        30,
        CofactorPrimality::Probable,
        "15527×1205441656827245837690401^3",
        false,
    );
    test(
        "8539977561827362125512550456383324902499240382499631475686476847",
        30,
        CofactorPrimality::Probable,
        "10007×923796717854957794828275114739^2",
        false,
    );
    test(
        "25729060063423480067",
        30,
        CofactorPrimality::Probable,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        30,
        CofactorPrimality::Probable,
        "803754957437569882567",
        true,
    );
    test(
        "25729060063423480067",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "25729060063423480067",
        false,
    );
    test(
        "803754957437569882567",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "803754957437569882567",
        false,
    );
    test(
        "827465940949236891779044855927",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "827465940949236891779044855927",
        false,
    );
    test(
        "1093149648298847539036081",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "1045537970759^2",
        true,
    );
    test(
        "297701083149157834528267658681",
        40,
        CofactorPrimality::ProvenAfterEcm,
        "6677185961^3",
        true,
    );
    test(
        "14541067507260256125587695783128302193909160900795607",
        60,
        CofactorPrimality::Proven,
        "10007×1205441656827245837690401^2",
        false,
    );
    test(
        "27197321765118367195207444840776742476912967687896231599962973190493449497927",
        60,
        CofactorPrimality::Proven,
        "15527×1205441656827245837690401^3",
        false,
    );
    test(
        "8539977561827362125512550456383324902499240382499631475686476847",
        60,
        CofactorPrimality::Proven,
        "10007×923796717854957794828275114739^2",
        false,
    );
    test(
        "25729060063423480067",
        60,
        CofactorPrimality::Proven,
        "25729060063423480067",
        true,
    );
    test(
        "803754957437569882567",
        60,
        CofactorPrimality::Proven,
        "803754957437569882567",
        true,
    );
}

#[test]
fn test_factor_smooth() {
    let test = |n: &str, bits: u64, out: &str, out_cofactor: Option<(&str, u64)>| {
        let (factors, cofactor) = Natural::from_str(n).unwrap().factor_smooth(bits);
        assert_eq!(factors.to_string(), out);
        assert_eq!(
            cofactor.map(|(c, e)| (c.to_string(), e)),
            out_cofactor.map(|(c, e)| (c.to_string(), e))
        );
    };
    test("1", 10, "1", None);
    test("12", 10, "2^2×3", None);
    test(
        "14541067507260256125587695783128302193909160900795607",
        16,
        "10007",
        Some(("1205441656827245837690401", 2)),
    );
    test(
        "8539977561827362125512550456383324902499240382499631475686476847",
        16,
        "10007",
        Some(("923796717854957794828275114739", 2)),
    );
    test(
        "1001629690871122944391428166844025028835686424679790567026076409",
        16,
        "19141×30871",
        Some(("1695086513910046121675244225717942551432942595398122019", 1)),
    );
    test(
        "251474340976709422369069308609304203191605058342662053842357051",
        16,
        "15077×15361",
        Some(("1085823545103537501995622646658008595788176078128506783", 1)),
    );
    test(
        "11761118835872066140072258839150893311127",
        16,
        "10007×863573771^2×1255373411^2",
        None,
    );
    test(
        "28096058391920229284499503824104794097705156348398758657891",
        16,
        "22051×863573771^3×1255373411^3",
        None,
    );
    test(
        "30414093201713378043612608166064768844377641568960512000000000000",
        16,
        "2^47×3^22×5^12×7^8×11^4×13^3×17^2×19^2×23^2×29×31×37×41×43×47",
        None,
    );
}

#[test]
#[should_panic]
fn natural_factor_smooth_fail_1() {
    natural_factor_smooth(&Natural::ZERO, 10, CofactorPrimality::Proven);
}

#[test]
#[should_panic]
fn natural_factor_smooth_fail_2() {
    natural_factor_smooth(
        &Natural::from_str("340282366920938463463374607431768211457").unwrap(),
        0,
        CofactorPrimality::Proven,
    );
}

// Checks a partial factorization of `n`: the product is `n`, every factor except the cofactor of an
// incomplete factorization is prime, and that cofactor is composite unless `primality` is
// `ProvenAfterEcm`.
fn verify_partial_factorization(
    n: &Natural,
    factors: &FactorList,
    complete: bool,
    primality: CofactorPrimality,
) {
    let product: Natural = factors.factors.iter().map(|(p, e)| p.pow(*e)).product();
    assert_eq!(product, *n);
    let len = factors.factors.len();
    let prime_len = if complete { len } else { len - 1 };
    for (p, e) in &factors.factors[..prime_len] {
        assert_ne!(*e, 0);
        assert!(p.is_prime());
    }
    if !complete {
        let (c, e) = factors.factors.last().unwrap();
        assert_ne!(*e, 0);
        assert!(*c > 1u32);
        if primality != CofactorPrimality::ProvenAfterEcm {
            assert!(!c.is_probable_prime());
        }
    }
}

#[test]
fn natural_factor_smooth_properties() {
    // The inputs are reduced to at most 200 bits.
    natural_gen_var_2().test_properties(|n| {
        let n = n.mod_power_of_2(200);
        if n == 0u32 {
            return;
        }
        for (bits, primality) in [
            (1, CofactorPrimality::Proven),
            (12, CofactorPrimality::Probable),
            (16, CofactorPrimality::ProvenAfterEcm),
            (24, CofactorPrimality::Proven),
            (32, CofactorPrimality::Probable),
        ] {
            let (factors, complete) = natural_factor_smooth(&n, bits, primality);
            verify_partial_factorization(&n, &factors, complete, primality);
            let (factors, complete) = natural_factor_smooth_adaptive(&n, bits, primality);
            verify_partial_factorization(&n, &factors, complete, primality);
        }
        for bits in [1, 16, 32] {
            let (factors, cofactor) = n.factor_smooth(bits);
            let (list, complete) = natural_factor_smooth(&n, bits, CofactorPrimality::Proven);
            assert_eq!(cofactor.is_none(), complete);
            let mut product: Natural = factors.iter().map(|(p, e)| p.pow(*e)).product();
            for w in factors.iter().collect::<Vec<_>>().windows(2) {
                assert!(w[0].0 < w[1].0);
            }
            if let Some((c, e)) = cofactor {
                assert_eq!(list.factors.last(), Some(&(c.clone(), e)));
                product *= c.pow(e);
            }
            assert_eq!(product, n);
        }
    });
}
