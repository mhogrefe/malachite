// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{Mod, ModSquare};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::context::EcppContext;
use malachite_nz::natural::factorization::ecpp::scan::EcppScan;
use malachite_nz::test_util::generators::ecpp_scan_gen;
use std::str::FromStr;

#[test]
fn test_ecpp_scan_new() {
    // values from a script: the characters (-4 / n), (8 / n), (-8 / n), n mod 5, 7, 11, 13, the
    // minimum gain, qmin, qmax, and the Tonelli-Shanks data e, r, g
    let test = |n: &str, out: &str| {
        let n = Natural::from_str(n).unwrap();
        let ctx = EcppContext::for_bits(i64::exact_from(n.significant_bits()), 0, 0);
        let s = EcppScan::new(&n, &ctx);
        assert_eq!(s.sym.len(), ctx.primes.len());
        assert_eq!(s.used.len(), ctx.discs.len());
        assert_eq!(
            format!(
                "{:?} {:?} {} {} {} {} {} {}",
                s.sym2, s.nmodp, s.delta, s.qmin, s.qmax, s.ts.e, s.ts.r, s.ts.g
            ),
            out
        );
    };
    // - n = 5 mod 8
    test(
        "18446744073709551629",
        "[1, -1, -1] [4, 1, 7, 3] 1 4295229444 9223372036854775814 2 4611686018427387907 1607622599\
        8153441233",
    );
    // - n = 7 mod 8
    test(
        "633825300114114700748351602943",
        "[-1, 1, -1] [3, 4, 8, 3] 1 796131538934809 316912650057057350374175801471 1 31691265005705\
        7350374175801471 633825300114114700748351602942",
    );
    // - n composite
    test(
        "2417851639291930512195989",
        "[1, -1, -1] [4, 2, 2, 9] 1 1554949144576 1208925819645965256097994 2 604462909822982628048\
        997 180354215607355206269145",
    );
    // - 1000 bits: a minimum gain of tdivexp / 2 + 1 bits
    test(
        "535754303593133660474212524530000905280702405852766803721875194185175525562468061246599189\
        4078479290637973364587765734125935726428461570217992288787349287401967283887412115492710537\
        3025311855709389770910765232374917909706336993837795827719730385314572855982388432710838302\
        14915826312193418602834035927",
        "[-1, 1, -1] [2, 1, 2, 12] 11 2314636696315716974324347279211952944356577574226398892527451\
        986096350660033695444445650689752389272096274352089616306075383258073079663352378014355600 \
        2615987810513347951534240842431645045315929716077962908798218721607302370910488580305660104\
        5305074661318229319276199873661795539201472510830040472594478942392418378356504470179250670\
        4225155545456004740775220861205653855987973602723612440037746022043812773351506019095890147\
        2126868316500692677165056 1 267877151796566830237106262265000452640351202926383401860937597\
        0925877627812340306232995947039239645318986682293882867062967863214230785108996144393674643\
        7009836419437060577463552686512655927854694885455382616187458954853168496918897913859865192\
        65728642799119421635541915107457913156096709301417017963 5357543035931336604742125245300009\
        0528070240585276680372187519418517552556246806124659918940784792906379733645877657341259357\
        2642846157021799228878734928740196728388741211549271053730253118557093897709107652323749179\
        0970633699383779582771973038531457285598238843271083830214915826312193418602834035926",
    );
}

#[test]
fn disc_roots_properties() {
    ecpp_scan_gen().test_properties_with_limit(50, |(n, _)| {
        let ctx = EcppContext::for_bits(i64::exact_from(n.significant_bits()), 0, 0);
        let mut scan = EcppScan::new(&n, &ctx);
        let idx: Vec<usize> = (0..ctx.discs.len()).collect();
        scan.sqrt_prefetch(&ctx, &idx);
        let n_i = Integer::from(&n);
        for d in &ctx.discs {
            let Some(roots) = scan.disc_roots(&ctx.primes, d) else {
                assert!(scan.sqrt_disc(&ctx.primes, d).is_none());
                continue;
            };
            // D is the product of the p^*, each with a square root
            assert_eq!(roots.iter().map(|(p, _)| p).product::<i64>(), d.d);
            assert_eq!(roots.len(), d.nfac + usize::from(d.q0 != 1));
            for (p, x) in &roots {
                assert!(*x < n);
                assert_eq!(
                    Integer::from(x.mod_square(&n)),
                    Integer::from(*p).mod_op(&n_i)
                );
            }
        }
    });
}
