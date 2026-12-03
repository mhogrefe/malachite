// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::{IsPrime, IsProbablePrime};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::{EcppCertificate, EcppProof};
use malachite_nz::test_util::generators::ecpp_prove_gen;
use std::str::FromStr;

fn proof_string(n: &Natural) -> String {
    match EcppCertificate::prove(n) {
        EcppProof::Prime(cert) => {
            assert!(cert.verify(n));
            format!("Prime({})", cert.to_pari_string())
        }
        EcppProof::Composite => "Composite".to_string(),
        EcppProof::GaveUp => "GaveUp".to_string(),
    }
}

#[test]
fn test_prove() {
    // values from a script, checked against FLINT by the oracle: FLINT's ecpp_prove gives the same
    // outcome, and FLINT's ecpp_verify accepts the certificates
    let test = |n: &str, out: &str| {
        let n = Natural::from_str(n).unwrap();
        let result = proof_string(&n);
        oracle_row!("flint", "ecpp_prove", "ecpp_prove({n}) = {result}");
        assert_eq!(result, out);
    };
    // - n = 0
    test("0", "Composite");
    // - n = 1
    test("1", "Composite");
    // - n = 2: a prime of at most 64 bits has the empty certificate
    test("2", "Prime([])");
    test("3", "Prime([])");
    // - n composite, at most 64 bits
    test("4", "Composite");
    test("97", "Prime([])");
    // - the largest prime of 64 bits
    test("18446744073709551557", "Prime([])");
    // - 2^64 - 1, composite
    test("18446744073709551615", "Composite");
    // - 2^64: 65 bits, even, rejected by the probable prime test
    test("18446744073709551616", "Composite");
    // - 2^64 + 13: one step
    test(
        "18446744073709551629",
        "Prime([[18446744073709551629, 4649078064, 89474922, 11163109362732193979, [19003833788465\
        08768, 7775361784301949689]]])",
    );
    // - the first step has D = -3
    test(
        "18446744073709551667",
        "Prime([[18446744073709551667, 4077177725, 457539033, 0, [5932802465273571364, 26295883241\
        47424399]]])",
    );
    // - the first step has D = -4
    test(
        "18446744073709551709",
        "Prime([[18446744073709551709, 2009704106, 200672964, 1, [5761547957232984688, 33195475748\
        42189769]]])",
    );
    // - n = 7 mod 8: no D = -4m or -8m with m = 3 mod 4
    test(
        "633825300114114700748351602943",
        "Prime([[633825300114114700748351602943, 440984772760312, 1007848, 40242876197721568301482\
        6414565, [441411540201309518619911219236, 211693477348294794513603757590]], [6288897731742\
        42802251509, 1472988911131, 298421237, 594414706652972747934828, [215997312509155269679414\
        , 43135954415788852040265]]])",
    );
    // - n composite, without small factors
    test("2417851639291930512195989", "Composite");
    // - n composite, = 1 mod 8 with both factors = 5 mod 8
    test("2417851639676759581934809", "Composite");
    // - 2^89 - 1
    test(
        "618970019642690137449562111",
        "Prime([[618970019642690137449562111, -48295231754575, 3289425903, 57573129702734375373831\
        3328, [545273938244331022922894488, 109140036907382963616050722]]])",
    );
    // - 2^127 - 1: two steps
    test(
        "170141183460469231731687303715884105727",
        "Prime([[170141183460469231731687303715884105727, 6463158235835222539, 37711126033, 0, [16\
        7987827566846146793426150155930821232, 51739875587509343291903688007384459711]], [45116972\
        45836234712605197733, -62588013756718, 108730326996, 3266524515256856260580861994, [878035\
        834935936556536468675, 1389669449991683891018973226]]])",
    );
    // - the first attempt exhausts the pool (no candidate left for some n of the chain): a retry
    test(
        "2484666437483919621407",
        "Prime([[2484666437483919621407, 99659475844, 39119015932, 1381950588188779432641, [234470\
        4297331421187740, 525494150479320207845]]])",
    );
    // - a dead end below a step: its subtree gives up, and the next candidate is tried
    test(
        "1126758670153534521342437651603526920879025739",
        "Prime([[1126758670153534521342437651603526920879025739, -23799197980566451387301, 10717, \
        122950839586599381979691385840678259045981753, [269836189871387598107234172562804973488992\
        991, 99198458328248331196588236306145595794947802]], [105137507712376086716661514491136277\
        627173, 615434886845662461971, 90637107, 65293759741708149282378002967332686621693, [32658\
        898326846002257167988024171429431936, 389263019144940962884250684216011271478]], [11599830\
        48801150357943861553351329, 29234773700414066, 6573803126544, 1082835127850199776030212366\
        302999, [330353501349824701869302082545557, 327553967801420747402526309538733]], [17645539\
        8263650190131, -21554510468, 433408600, 155585956490166879191, [171878285155191703938, 859\
        36724308346501383]]])",
    );
}

#[test]
fn test_prove_mersenne() {
    // the certificates are long, so only their numbers of steps are compared
    let test = |k: u64, steps: usize| {
        let n = Natural::power_of_2(k) - Natural::ONE;
        let EcppProof::Prime(cert) = EcppCertificate::prove(&n) else {
            panic!();
        };
        assert!(cert.verify(&n));
        oracle_row!(
            "flint",
            "ecpp_prove",
            "ecpp_prove({n}) = Prime({})",
            cert.to_pari_string()
        );
        assert_eq!(cert.steps.len(), steps);
    };
    // - 2^521 - 1
    test(521, 15);
    // - 2^607 - 1
    test(607, 19);
}

#[test]
fn prove_properties() {
    ecpp_prove_gen().test_properties_with_limit(100, |n| {
        let proof = EcppCertificate::prove(&n);
        assert_eq!(EcppCertificate::prove(&n), proof);
        match proof {
            EcppProof::Prime(cert) => {
                assert!(cert.verify(&n));
                assert!(n.is_prime());
                assert_eq!(cert.steps.is_empty(), n.significant_bits() <= 64);
            }
            EcppProof::Composite => {
                assert!(!n.is_prime());
            }
            EcppProof::GaveUp => {
                assert!(n.is_probable_prime());
            }
        }
    });
}
