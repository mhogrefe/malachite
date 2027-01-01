// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::GlaisherKinkelinConstant;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::{
    unsigned_gen_var_11, unsigned_rounding_mode_pair_gen_var_4,
};
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, test_constant, to_hex_string,
};
use malachite_float::test_util::float::constants::glaisher_kinkelin_constant::*;
use malachite_float::{ComparableFloat, ComparableFloatRef, Float};
use std::cmp::Ordering::{self, *};
use std::panic::catch_unwind;

fn test_glaisher_kinkelin_constant_prec_helper(
    prec: u64,
    out: &str,
    out_hex: &str,
    out_o: Ordering,
) {
    let (x, o) = Float::glaisher_kinkelin_constant_prec(prec);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = glaisher_kinkelin_constant_prec_round_simple(prec, Nearest);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_glaisher_kinkelin_constant_prec() {
    test_glaisher_kinkelin_constant_prec_helper(1, "1.0", "0x1.0#1", Less);
    test_glaisher_kinkelin_constant_prec_helper(2, "1.5", "0x1.8#2", Greater);
    test_glaisher_kinkelin_constant_prec_helper(3, "1.2", "0x1.4#3", Less);
    test_glaisher_kinkelin_constant_prec_helper(4, "1.25", "0x1.4#4", Less);
    test_glaisher_kinkelin_constant_prec_helper(5, "1.31", "0x1.5#5", Greater);
    test_glaisher_kinkelin_constant_prec_helper(6, "1.28", "0x1.48#6", Less);
    test_glaisher_kinkelin_constant_prec_helper(7, "1.281", "0x1.48#7", Less);
    test_glaisher_kinkelin_constant_prec_helper(8, "1.281", "0x1.48#8", Less);
    test_glaisher_kinkelin_constant_prec_helper(9, "1.281", "0x1.48#9", Less);
    test_glaisher_kinkelin_constant_prec_helper(10, "1.2832", "0x1.488#10", Greater);
    test_glaisher_kinkelin_constant_prec_helper(
        100,
        "1.2824271291006226368753425688699",
        "0x1.484d24f2fd8731313ed56e344#100",
        Greater,
    );
    test_glaisher_kinkelin_constant_prec_helper(
        1000,
        "1.282427129100622636875342568869791727767688927325001192063740021740406308858826461129736\
        491958202374394206461203990007489331577913627752804041590725738617275221433432714343978733\
        506791525736685690787656114668644999778496275451817431239465276128213808180219264516851546\
        14391990108357373070350490388812337",
        "0x1.484d24f2fd8731313ed56e343da775794768e0cabd1a57f64185e87606793b86ed92e2208eddc71810d32\
        3a0fb6eced612d87b558ca1aa006726dd0312190a7343a41b18a875edc931d8983ae9d58b8efd7e87112947f56\
        b40400d70799ea8ca9b672a1cccfa4f0f48aefca31832029ec43845e72c7d367d73bc1e35ce#1000",
        Less,
    );
    test_glaisher_kinkelin_constant_prec_helper(
        10000,
        "1.282427129100622636875342568869791727767688927325001192063740021740406308858826461129736\
        491958202374394206461203990007489331577913627752804041590725738617275221433432714343978733\
        506791525736685690787656114668644999778496275451817431239465276128213808180219264516851546\
        143919901083573730703504903888123418813674978133050937708336822224941158748373480643999788\
        300701255670012869941577054320539275854058173158815548176297038474325046777514737460003161\
        602304661329634299155809587929336343887288701988953460725233184702489001091776941712153569\
        193674967261270398013526526688689782188974017293758407501674721148952888159966687431645138\
        903069626455987046954374025309960680084244741755406149018944413938619608912968217352879862\
        988434220366989900606980888785849587494085307347117090132667567503310523405221054141767761\
        563081919199971852370477613123153741353047258198147974517610275408349431438496523413945337\
        306583232567395495760169225642773692635882169215987077585827469575162841550648585890834128\
        227556209547002918593263079373376942077522290940187086951957378071130966735177030019976191\
        628410262375272681637822903373436258049442868053403273204290084638839112144326864590769532\
        215986136634444203355493459547382171159174560410100293049262511276051143616882261783870652\
        005254769631120797365703572826638445789928063169424245195498815132536669216125200170810611\
        601861067100423241841751337740434811769956378082721495002650739796914415950826791401381635\
        589264795001229480477096481671446294713585988310136346175694514927202352832895930381592395\
        542187601929162562738323158490169331039265184899679790321481691023154969803693210911729522\
        488474305055025280949700732256747711039659541713554869284559792934109873753765251251266122\
        540365488003226600293326253795916347346827175861816915046920074083811431586031953317603861\
        712607612298682736641023804848727932173173544629167314474073557595769307525500277628727581\
        209719010080178736211891238992025496631023303097906188395750176089318779507323548959362359\
        103833847624091895330031123168953945418733121648289643965312552093877762254532941606017157\
        712674009170269571240156793965982486586833481140798149758640794458316434323658634146924368\
        448803814065578988951341885002341080896966901590011047007070950605583818018156529994999382\
        028654447621915533350983842411051482131130917219574820398808288782856348017338875272264065\
        716367579702834883697771855457661058074360772814351560513217331897498661310100065204275929\
        574867203518648161553722061422830375499280076776183296706946369850774614438583788773578303\
        321752721360402340494497701722904609781258827300484720613100080714117978323497756641290218\
        867523598028108525201906173947357368448671908706883236986555952303150350142354606784582433\
        405949577567363227782617904939495523428220053851006127743564558694487696960758709697520295\
        078992392832603114112154328546822470560803101865971570598094390063953118587338500412913129\
        513973863255066827761763460538056820327337768292330498370420518417951010443872942378029247\
        90539839903006916690206999324910372304792595",
        "0x1.484d24f2fd8731313ed56e343da775794768e0cabd1a57f64185e87606793b86ed92e2208eddc71810d32\
        3a0fb6eced612d87b558ca1aa006726dd0312190a7343a41b18a875edc931d8983ae9d58b8efd7e87112947f56\
        b40400d70799ea8ca9b672a1cccfa4f0f48aefca31832029ec43845e72c7d367d73bc1e35ce8e71f2fabe6cc56\
        1476cc4514d0a5133ab4d8c5ce30351cd1e48676e26fab5b5b1b221f629b995dcea0301cd1bc3c831f59bcd105\
        07378e7842f4535080684b8f80670ba3f9f1e106826237deaaa392a75bd789c1195f1767e5f34d7ceda4345203\
        af1d97d1a935958fa9f6ed40628d4a3b1db7bb7aa14d15bf801eabc34e3eae2c0bcbdc60d289614a1f38d19e6d\
        716da14952523576c7645b02706c35e83c8766794629de73c27251de1d4ed5144342162bd51641fdb145c1a28d\
        74f553030458d2c4f73026f23bf43fc8de3ef7986520861f849389c68f5632303192f77363972b2903a47c2ef1\
        42f77f67d5af916559ab907b43915c1a888d52fb43cabaa5a9617b0ad499c3ff75c01ba116783bb6e456a34b59\
        5e1048a8fb83c452496c1e982008fb8e2f7eb99f79e316a9bcaf969b54cf6c0f528e4024a3648c28b256b4cccf\
        2270a023a70b35981bfcc2002a5ea2ab3647f239cb99c115cb79298bdbc10ce2136a367c3d5065283d68a1d790\
        5ee95646fc8ee2ba3e6b152fa971122969c257f5c6edd28417d33c4e45912af92214954e9ccdc98cb248117979\
        59935b96c49baf1707116fc0db7e28187c861eaba0d2ecfc68f274ebe5c6b10a19ad4dfb0d1ddd5dac22549709\
        bd068f89af07a9d6ebdf09d94456a27f72ab6300a8b19cb81e9898f2ab4e92944cce9a3b1c6b8332fc1dcc05e0\
        0d36c057a4eb05b203f2a4a8a5822162d647dd7fc5bc8bbb3d8f08f5d47c2bc0683bdd082d3649ca6a79b116b5\
        991b280a7f0421a5a61835b733911c406c05b7db7223a5e9b145a7d3ad4a91fb5b412b7ae99d7b1eef2c45ac51\
        359b6854e054d9fa94a386ffb939c7195cf49c21326d075354b5fb31976ee16078ef82820cccb39e9cf4249876\
        54ce7ce1d3306e0c8709c2d8ae49ba7bf2928b6881219ee3d9b0cad81648c0b939e8ca2102071ec29bee12a5d9\
        9f7912382f72cbb39cbd70c72e47fe080d9de1522e8f0554296619a1d139f73fecce9b6e5ffff7acfbecc96c69\
        5eef8ad3208d554bb69e4a1a982720739f152cd9c3f43c3c5804a87a6023ec337c21b8102f4c1511a82ec6dc72\
        d2bc8560387672851f9626c5d99828f215772c07135647320e99f71b9e1429813c9b45b70a0587ac68b4b61668\
        95202bd1cb0cc692de59fccfea424e190e61badbc464dc5140d19382423d8130b9ca6e7a88cc60809f7abedc6b\
        4b4af5445066b5bfb79ae012f529dd444d8fa4f93d519419f775d12ad38718a2b05c94447826dff0605effd4f0\
        f92ffdb9800f4b7d5dc2955c48fd4c223c4f2e91e890f4bf1d4aab700671dbe0623e7397066bfad8c8166ba487\
        f49450ee4e6a16c0509f3e3fabeb01592573cb4d89c1dfaae8aecd3d0af46d52f32fc795b112028b566b4f52d2\
        0333994f49a67e57bf70666b5e12f62ece61d33b4e4ebdd2428a26a356fa3785f9406d8e9610fd2e10f610bae4\
        480ec1b10cf40528e1ecfc85cceb4c4f703bb329cef747515ba1711f6c79a9a37ddc7d702645c5302817b96d08\
        32ec7fd8b05b387f6b720ab63110295daa4448a2361540da642cf247f1b5ce7bc251725ca38#10000",
        Less,
    );

    let glaisher_kinkelin_constant_f32 =
        Float::glaisher_kinkelin_constant_prec(u64::from(f32::MANTISSA_DIGITS)).0;
    assert_eq!(glaisher_kinkelin_constant_f32.to_string(), "1.28242707");
    assert_eq!(
        to_hex_string(&glaisher_kinkelin_constant_f32),
        "0x1.484d24#24"
    );
    assert_eq!(
        glaisher_kinkelin_constant_f32,
        f32::GLAISHER_KINKELIN_CONSTANT
    );

    let glaisher_kinkelin_constant_f64 =
        Float::glaisher_kinkelin_constant_prec(u64::from(f64::MANTISSA_DIGITS)).0;
    assert_eq!(
        glaisher_kinkelin_constant_f64.to_string(),
        "1.2824271291006226"
    );
    assert_eq!(
        to_hex_string(&glaisher_kinkelin_constant_f64),
        "0x1.484d24f2fd873#53"
    );
    assert_eq!(
        glaisher_kinkelin_constant_f64,
        f64::GLAISHER_KINKELIN_CONSTANT
    );
}

#[test]
#[should_panic]
fn glaisher_kinkelin_constant_prec_fail_1() {
    Float::glaisher_kinkelin_constant_prec(0);
}

fn test_glaisher_kinkelin_constant_prec_round_helper(
    prec: u64,
    rm: RoundingMode,
    out: &str,
    out_hex: &str,
    out_o: Ordering,
) {
    let (x, o) = Float::glaisher_kinkelin_constant_prec_round(prec, rm);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = glaisher_kinkelin_constant_prec_round_simple(prec, rm);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_glaisher_kinkelin_constant_prec_round() {
    test_glaisher_kinkelin_constant_prec_round_helper(1, Floor, "1.0", "0x1.0#1", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(1, Ceiling, "2.0", "0x2.0#1", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(1, Down, "1.0", "0x1.0#1", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(1, Up, "2.0", "0x2.0#1", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(1, Nearest, "1.0", "0x1.0#1", Less);

    test_glaisher_kinkelin_constant_prec_round_helper(2, Floor, "1.0", "0x1.0#2", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(2, Ceiling, "1.5", "0x1.8#2", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(2, Down, "1.0", "0x1.0#2", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(2, Up, "1.5", "0x1.8#2", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(2, Nearest, "1.5", "0x1.8#2", Greater);

    test_glaisher_kinkelin_constant_prec_round_helper(3, Floor, "1.2", "0x1.4#3", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(3, Ceiling, "1.5", "0x1.8#3", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(3, Down, "1.2", "0x1.4#3", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(3, Up, "1.5", "0x1.8#3", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(3, Nearest, "1.2", "0x1.4#3", Less);

    test_glaisher_kinkelin_constant_prec_round_helper(4, Floor, "1.25", "0x1.4#4", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(4, Ceiling, "1.38", "0x1.6#4", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(4, Down, "1.25", "0x1.4#4", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(4, Up, "1.38", "0x1.6#4", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(4, Nearest, "1.25", "0x1.4#4", Less);

    test_glaisher_kinkelin_constant_prec_round_helper(5, Floor, "1.25", "0x1.4#5", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(5, Ceiling, "1.31", "0x1.5#5", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(5, Down, "1.25", "0x1.4#5", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(5, Up, "1.31", "0x1.5#5", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(5, Nearest, "1.31", "0x1.5#5", Greater);

    test_glaisher_kinkelin_constant_prec_round_helper(6, Floor, "1.28", "0x1.48#6", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(6, Ceiling, "1.31", "0x1.50#6", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(6, Down, "1.28", "0x1.48#6", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(6, Up, "1.31", "0x1.50#6", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(6, Nearest, "1.28", "0x1.48#6", Less);

    test_glaisher_kinkelin_constant_prec_round_helper(7, Floor, "1.281", "0x1.48#7", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(7, Ceiling, "1.297", "0x1.4c#7", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(7, Down, "1.281", "0x1.48#7", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(7, Up, "1.297", "0x1.4c#7", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(7, Nearest, "1.281", "0x1.48#7", Less);

    test_glaisher_kinkelin_constant_prec_round_helper(8, Floor, "1.281", "0x1.48#8", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(8, Ceiling, "1.289", "0x1.4a#8", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(8, Down, "1.281", "0x1.48#8", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(8, Up, "1.289", "0x1.4a#8", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(8, Nearest, "1.281", "0x1.48#8", Less);

    test_glaisher_kinkelin_constant_prec_round_helper(9, Floor, "1.281", "0x1.48#9", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(9, Ceiling, "1.285", "0x1.49#9", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(9, Down, "1.281", "0x1.48#9", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(9, Up, "1.285", "0x1.49#9", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(9, Nearest, "1.281", "0x1.48#9", Less);

    test_glaisher_kinkelin_constant_prec_round_helper(10, Floor, "1.2812", "0x1.480#10", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(10, Ceiling, "1.2832", "0x1.488#10", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(10, Down, "1.2812", "0x1.480#10", Less);
    test_glaisher_kinkelin_constant_prec_round_helper(10, Up, "1.2832", "0x1.488#10", Greater);
    test_glaisher_kinkelin_constant_prec_round_helper(10, Nearest, "1.2832", "0x1.488#10", Greater);

    test_glaisher_kinkelin_constant_prec_round_helper(
        100,
        Floor,
        "1.2824271291006226368753425688683",
        "0x1.484d24f2fd8731313ed56e342#100",
        Less,
    );
    test_glaisher_kinkelin_constant_prec_round_helper(
        100,
        Ceiling,
        "1.2824271291006226368753425688699",
        "0x1.484d24f2fd8731313ed56e344#100",
        Greater,
    );
    test_glaisher_kinkelin_constant_prec_round_helper(
        100,
        Down,
        "1.2824271291006226368753425688683",
        "0x1.484d24f2fd8731313ed56e342#100",
        Less,
    );
    test_glaisher_kinkelin_constant_prec_round_helper(
        100,
        Up,
        "1.2824271291006226368753425688699",
        "0x1.484d24f2fd8731313ed56e344#100",
        Greater,
    );
    test_glaisher_kinkelin_constant_prec_round_helper(
        100,
        Nearest,
        "1.2824271291006226368753425688699",
        "0x1.484d24f2fd8731313ed56e344#100",
        Greater,
    );
}

#[test]
#[should_panic]
fn glaisher_kinkelin_constant_prec_round_fail_1() {
    Float::glaisher_kinkelin_constant_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn glaisher_kinkelin_constant_prec_round_fail_2() {
    Float::glaisher_kinkelin_constant_prec_round(1, Exact);
}

#[test]
#[should_panic]
fn glaisher_kinkelin_constant_prec_round_fail_3() {
    Float::glaisher_kinkelin_constant_prec_round(1000, Exact);
}

#[test]
fn glaisher_kinkelin_constant_prec_properties() {
    unsigned_gen_var_11().test_properties(|prec| {
        let (glaisher_kinkelin_constant, o) = Float::glaisher_kinkelin_constant_prec(prec);
        assert!(glaisher_kinkelin_constant.is_valid());
        assert_rounding_ordering_consistent(&glaisher_kinkelin_constant, Nearest, o);
        assert_eq!(glaisher_kinkelin_constant.get_prec(), Some(prec));
        assert_eq!(glaisher_kinkelin_constant.get_exponent(), Some(1));
        assert_ne!(o, Equal);
        if o == Less {
            let (glaisher_kinkelin_constant_alt, o_alt) =
                Float::glaisher_kinkelin_constant_prec_round(prec, Ceiling);
            let mut next_upper = glaisher_kinkelin_constant.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(glaisher_kinkelin_constant_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (glaisher_kinkelin_constant_alt, o_alt) =
                Float::glaisher_kinkelin_constant_prec_round(prec, Floor);
            let mut next_lower = glaisher_kinkelin_constant.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(glaisher_kinkelin_constant_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }
        let (glaisher_kinkelin_constant_alt, o_alt) =
            Float::glaisher_kinkelin_constant_prec_round(prec, Nearest);
        assert_eq!(
            ComparableFloatRef(&glaisher_kinkelin_constant_alt),
            ComparableFloatRef(&glaisher_kinkelin_constant)
        );
        assert_eq!(o_alt, o);

        // The simple version is very slow at a high precision.
        if prec <= 1000 {
            let (glaisher_kinkelin_constant_alt, o_alt) =
                glaisher_kinkelin_constant_prec_round_simple(prec, Nearest);
            assert_eq!(
                ComparableFloatRef(&glaisher_kinkelin_constant_alt),
                ComparableFloatRef(&glaisher_kinkelin_constant)
            );
            assert_eq!(o_alt, o);
        }
    });
}

#[test]
fn glaisher_kinkelin_constant_prec_round_properties() {
    unsigned_rounding_mode_pair_gen_var_4().test_properties(|(prec, rm)| {
        let (glaisher_kinkelin_constant, o) =
            Float::glaisher_kinkelin_constant_prec_round(prec, rm);
        assert!(glaisher_kinkelin_constant.is_valid());
        assert_rounding_ordering_consistent(&glaisher_kinkelin_constant, rm, o);
        assert_eq!(glaisher_kinkelin_constant.get_prec(), Some(prec));
        assert_eq!(
            glaisher_kinkelin_constant.get_exponent(),
            Some(if prec == 1 && (rm == Ceiling || rm == Up) {
                2
            } else {
                1
            })
        );
        assert_ne!(o, Equal);
        if o == Less {
            let (glaisher_kinkelin_constant_alt, o_alt) =
                Float::glaisher_kinkelin_constant_prec_round(prec, Ceiling);
            let mut next_upper = glaisher_kinkelin_constant.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(glaisher_kinkelin_constant_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (glaisher_kinkelin_constant_alt, o_alt) =
                Float::glaisher_kinkelin_constant_prec_round(prec, Floor);
            let mut next_lower = glaisher_kinkelin_constant.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(glaisher_kinkelin_constant_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }

        let (glaisher_kinkelin_constant_alt, o_alt) =
            glaisher_kinkelin_constant_prec_round_simple(prec, rm);
        assert_eq!(
            ComparableFloatRef(&glaisher_kinkelin_constant_alt),
            ComparableFloatRef(&glaisher_kinkelin_constant)
        );
        assert_eq!(o_alt, o);
    });

    unsigned_gen_var_11().test_properties(|prec| {
        assert_panic!(Float::glaisher_kinkelin_constant_prec_round(prec, Exact));
    });

    test_constant(Float::glaisher_kinkelin_constant_prec_round, 10000);
}
