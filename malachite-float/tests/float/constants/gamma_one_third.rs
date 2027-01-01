// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::GammaOneThird;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::{
    unsigned_gen_var_11, unsigned_rounding_mode_pair_gen_var_4,
};
use malachite_float::big_exponent_float::gamma::gamma::gamma_rational_prec_round_enclosures;
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, test_constant, to_hex_string,
};
use malachite_float::test_util::float::constants::gamma_one_third::*;
use malachite_float::{BigExponentFloat, ComparableFloat, ComparableFloatRef, Float};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};
use std::panic::catch_unwind;

fn test_gamma_one_third_prec_helper(prec: u64, out: &str, out_hex: &str, out_o: Ordering) {
    let (x, o) = Float::gamma_one_third_prec(prec);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = gamma_one_third_prec_round_simple(prec, Nearest);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_gamma_one_third_prec() {
    test_gamma_one_third_prec_helper(1, "2.0", "0x2.0#1", Less);
    test_gamma_one_third_prec_helper(2, "3.0", "0x3.0#2", Greater);
    test_gamma_one_third_prec_helper(3, "2.5", "0x2.8#3", Less);
    test_gamma_one_third_prec_helper(4, "2.75", "0x2.c#4", Greater);
    test_gamma_one_third_prec_helper(5, "2.62", "0x2.a#5", Less);
    test_gamma_one_third_prec_helper(6, "2.69", "0x2.b#6", Greater);
    test_gamma_one_third_prec_helper(7, "2.688", "0x2.b0#7", Greater);
    test_gamma_one_third_prec_helper(8, "2.672", "0x2.ac#8", Less);
    test_gamma_one_third_prec_helper(9, "2.680", "0x2.ae#9", Greater);
    test_gamma_one_third_prec_helper(10, "2.6797", "0x2.ae#10", Greater);
    test_gamma_one_third_prec_helper(
        100,
        "2.6789385347077476336556929409736",
        "0x2.adceea72905e2ceec8d3e92cc#100",
        Less,
    );
    test_gamma_one_third_prec_helper(
        1000,
        "2.678938534707747633655692940974677644128689377957301100950428327590417610167743819540982\
        889041188789419159049200072263335719084569504472259977713367708469768167289823050003218342\
        550322247156941817555449952728784394779441305765828401612319141596466526033727584020580635\
        51394324103201583941538270085524066",
        "0x2.adceea72905e2ceec8d3e92cd58046d84b46a6b2ed5b94301b7936769e5c95914f4f8c1caf9fad727162c\
        4b282703fed488cb1813e246e7ba271d46e508ccef667470b87c67d0c409a241ffb811bf1bebd4aa63684415a1\
        9fc7448f3e90ce688c016f36f864c957c34935630003b0637895117817c22d7dfcbecc93284#1000",
        Greater,
    );
    test_gamma_one_third_prec_helper(
        10000,
        "2.678938534707747633655692940974677644128689377957301100950428327590417610167743819540982\
        889041188789419159049200072263335719084569504472259977713367708469768167289823050003218342\
        550322247156941817555449952728784394779441305765828401612319141596466526033727584020580635\
        513943241032015839415382700855240521032338798955069363892638683916707281691542309627331881\
        186477496522291055644409078009634164635327401956301528398600212506929968705710068645447544\
        970671212164354741292862624425305534516751066369888795702949499999822904875405769873494540\
        359448646618127601125501081007135774850918287888928269081113039650830061839903018389028486\
        793869523981565003431209735672534362092110409736081492886690329999391997635072458474437104\
        285356678934671568905898214478412139995499409361676925569163290046593575829471952836892596\
        342706528426029714811514667312340900520399929293380822039330227609582331037109976015726326\
        523291117863225086641935513712999210649476215788241742366595738378860132965855031655988545\
        306600969729099444554354707915163298124372729257708652237831802429278925773486532917947044\
        876815441175001188294209577432051271907128351488190707887473803540239337627125253795044068\
        470151644412261871083151165660954608804624943342486276882859709611625300644588639641913573\
        965493685828389283110418010240761240851156406776430169449030108977354258565012017947261522\
        528307326110290692972329835364010403918026280783838023544683174758908359809586945052728176\
        229997633279122241441655732250307453088312171534167261227179810776798242975795403856651850\
        273700885062867544779377296307369900923656598811477568169397461922220886447123715222554143\
        501392791108605224640370429586765495624346565449450746465189740476466650404720080282849009\
        887608953729652750784231325231201625123100356759341846345039636256936532283793409340973104\
        811641993220067089314540117470547062033412743515769782054499267182208021717405943808731585\
        973642697951294333124931421869343366610067231598555431312794035848325146662140882523993153\
        384760254823462125067745519798257506003034972681235997168748849346905556363650110600986216\
        527260145447449986829485600657665787370629350552835306154834406199295119677643140356698190\
        604046210209444611847932660746497770236838237913573224329294398465158606456583765428741839\
        589567893923086332621884685989902542696926770305353305703861038834896208045960109585512835\
        582671811656013815234398431550662687337596894120521283405127787364198852437586751692399254\
        065212750658868232908464665047716075014851353788137270999486454186890029566938904266480681\
        011429413858100151120589396291928913056594271937941055132021276992848948725253956510306984\
        466053215420591500762808488255343613751670006053581456374126736989239204798827876198691129\
        325801526456460933696712919159419407799718181248089215464590441539406689310864126896347302\
        818362866064536384324159227240755044965241283940594558531963934959462443870036581987139756\
        283478723788265950932315044692356159367259683083197689882139124620675535150081109028901815\
        54914632072921060380984927221517707067677381",
        "0x2.adceea72905e2ceec8d3e92cd58046d84b46a6b2ed5b94301b7936769e5c95914f4f8c1caf9fad727162c\
        4b282703fed488cb1813e246e7ba271d46e508ccef667470b87c67d0c409a241ffb811bf1bebd4aa63684415a1\
        9fc7448f3e90ce688c016f36f864c957c34935630003b0637895117817c22d7dfcbecc9328287e856faefa8fc9\
        e50ad3e579d69044e6c68cffe1f222763148d573f3b7309a39be21b03ea983e10cc8231358b5ca485023b82116\
        9e79eb38ca5fc44241fcfecb1166ccb7c0ea316f1c8cec9e2bd736c90448c431849d476b15606b9ee21a725109\
        584b9a5f1170342ed36bc6e71785afc11fa0e6904de9ea9a22ac33e85b029dd0cb912c0e89eca21d6612377352\
        3178ad621c8660af6dacfc48843a9172fcbb97282bcb5dd340b7c11b47779e1f3cad32c4d9258f1e3a2c7aeb1b\
        22f6e0ca9bfb445a0a4949a9e9428f3219459932746077c03512c1d5993b7a918e5085ed4b6226164f64518e43\
        62b396103ed52eeff8b174f4c14cee010239209d32cf13b2bd587dc5c600b71fbc6ce7dbbbf270683ec7355c8f\
        53b2f803b2dd7bb7f0fde5cd150cb9d563ffb6f68afe90f2f05350d91a3e0f892884ec4202447285da9de7e180\
        237374b986e8df747d3f7de3cc8b49ca7858c2f3dd6e4c342d0b013097f16e59af43721b46c5e50d01354f37bd\
        faa67608cb6092bcd2902b7c0243811f12c798b7e0f21d625da883c2dfc35ec81ccc44bf6629fada002646d584\
        5742ee90ab33e94abd172eb83f091cbf245f3adf1c0139a2766e57d4e5f0ec7b0e47a0248b7332c392620ee3f2\
        73d5e50c1d7575b87edd8e187deb8421a664f6e3b866266a39ff7f9db4efed6ecab8a60a979992faf520da27d7\
        ebbe3161851357e048923586139a567915ad87f16aa7962c7faf047c8f7db0dcce5910e3d216ac8f1ce3187a8b\
        bcebf680a65179f12810174fa1d9e09d125078c4e86887d9a2da18c30682ed2990672a7ec80cacdf7ab7a39865\
        306b31cc5e7d89a0c7008eb1cd94e070072434cc08aca683b398c0911fec943cd2893c78820ef1426161e5e345\
        d9af63bea69517e7e60295417ca61dff6c799e70259633156bd40ecdb0bf91063fec6cc1a157d02a8db4e08409\
        293113d4668d5f6c95e68cf7de85142120781fc98ced5e4e1fe9b01ed2ff0e7e116766999e9984ea483a772313\
        d8ce4ac1cb5d26547590fa675f68c233e21f33ea483ddc0230d42a720cd49a51e13fb39f3ba28b737442475d2a\
        c33d1867b5838ec41f3773e74f2f9fdc1ad6c7e52494dc4f3159eed2c6f11148a5f15e7a4919303b598922a447\
        7983ac9dc9261e04aca2aad4f6005766184ccd686e8e9b638b45ebcd2fa7d526a3f7817ef15d2fc23437419b04\
        08e968318236967d6d549a8ebf16e580bf6f8842dc45c2730c9cc8e136962626483a124e2739eef03f0d56ccc1\
        33d9cac20469942b8e053f37f32012dab1697e4c1cc6f6802c6362bfd30a40135c51b699472d04018b442876cc\
        c03ef6dba7a7d8f3846f52751dc402976fac0e1b84bcff1c79215ff25096913d01f029ec8f242ae3d7b4047301\
        93b4b21febf1103bad2650371cf931d63e6960ae09f620b5d11312a78e40a19ed106ca493c9ea50126881c3eb3\
        6ee15de1d1db4711364b0f72be3bec3b42f54ddea7b1f959f9d398bf3bed70a95ea7ebcc72d8adfb4a1ffbf2f8\
        b7c71bbeb3bee129230e5a721f665e4c0c21736bb11197b19b925e80b79d3dae262a31d28cc#10000",
        Greater,
    );

    let gamma_one_third_f32 = Float::gamma_one_third_prec(u64::from(f32::MANTISSA_DIGITS)).0;
    assert_eq!(gamma_one_third_f32.to_string(), "2.67893863");
    assert_eq!(to_hex_string(&gamma_one_third_f32), "0x2.adceec#24");
    assert_eq!(gamma_one_third_f32, f32::GAMMA_ONE_THIRD);

    let gamma_one_third_f64 = Float::gamma_one_third_prec(u64::from(f64::MANTISSA_DIGITS)).0;
    assert_eq!(gamma_one_third_f64.to_string(), "2.6789385347077475");
    assert_eq!(to_hex_string(&gamma_one_third_f64), "0x2.adceea72905e2#53");
    assert_eq!(gamma_one_third_f64, f64::GAMMA_ONE_THIRD);
}

#[test]
#[should_panic]
fn gamma_one_third_prec_fail_1() {
    Float::gamma_one_third_prec(0);
}

fn test_gamma_one_third_prec_round_helper(
    prec: u64,
    rm: RoundingMode,
    out: &str,
    out_hex: &str,
    out_o: Ordering,
) {
    let (x, o) = Float::gamma_one_third_prec_round(prec, rm);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = gamma_one_third_prec_round_simple(prec, rm);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_gamma_one_third_prec_round() {
    test_gamma_one_third_prec_round_helper(1, Floor, "2.0", "0x2.0#1", Less);
    test_gamma_one_third_prec_round_helper(1, Ceiling, "4.0", "0x4.0#1", Greater);
    test_gamma_one_third_prec_round_helper(1, Down, "2.0", "0x2.0#1", Less);
    test_gamma_one_third_prec_round_helper(1, Up, "4.0", "0x4.0#1", Greater);
    test_gamma_one_third_prec_round_helper(1, Nearest, "2.0", "0x2.0#1", Less);

    test_gamma_one_third_prec_round_helper(2, Floor, "2.0", "0x2.0#2", Less);
    test_gamma_one_third_prec_round_helper(2, Ceiling, "3.0", "0x3.0#2", Greater);
    test_gamma_one_third_prec_round_helper(2, Down, "2.0", "0x2.0#2", Less);
    test_gamma_one_third_prec_round_helper(2, Up, "3.0", "0x3.0#2", Greater);
    test_gamma_one_third_prec_round_helper(2, Nearest, "3.0", "0x3.0#2", Greater);

    test_gamma_one_third_prec_round_helper(3, Floor, "2.5", "0x2.8#3", Less);
    test_gamma_one_third_prec_round_helper(3, Ceiling, "3.0", "0x3.0#3", Greater);
    test_gamma_one_third_prec_round_helper(3, Down, "2.5", "0x2.8#3", Less);
    test_gamma_one_third_prec_round_helper(3, Up, "3.0", "0x3.0#3", Greater);
    test_gamma_one_third_prec_round_helper(3, Nearest, "2.5", "0x2.8#3", Less);

    test_gamma_one_third_prec_round_helper(4, Floor, "2.50", "0x2.8#4", Less);
    test_gamma_one_third_prec_round_helper(4, Ceiling, "2.75", "0x2.c#4", Greater);
    test_gamma_one_third_prec_round_helper(4, Down, "2.50", "0x2.8#4", Less);
    test_gamma_one_third_prec_round_helper(4, Up, "2.75", "0x2.c#4", Greater);
    test_gamma_one_third_prec_round_helper(4, Nearest, "2.75", "0x2.c#4", Greater);

    test_gamma_one_third_prec_round_helper(5, Floor, "2.62", "0x2.a#5", Less);
    test_gamma_one_third_prec_round_helper(5, Ceiling, "2.75", "0x2.c#5", Greater);
    test_gamma_one_third_prec_round_helper(5, Down, "2.62", "0x2.a#5", Less);
    test_gamma_one_third_prec_round_helper(5, Up, "2.75", "0x2.c#5", Greater);
    test_gamma_one_third_prec_round_helper(5, Nearest, "2.62", "0x2.a#5", Less);

    test_gamma_one_third_prec_round_helper(6, Floor, "2.62", "0x2.a#6", Less);
    test_gamma_one_third_prec_round_helper(6, Ceiling, "2.69", "0x2.b#6", Greater);
    test_gamma_one_third_prec_round_helper(6, Down, "2.62", "0x2.a#6", Less);
    test_gamma_one_third_prec_round_helper(6, Up, "2.69", "0x2.b#6", Greater);
    test_gamma_one_third_prec_round_helper(6, Nearest, "2.69", "0x2.b#6", Greater);

    test_gamma_one_third_prec_round_helper(7, Floor, "2.656", "0x2.a8#7", Less);
    test_gamma_one_third_prec_round_helper(7, Ceiling, "2.688", "0x2.b0#7", Greater);
    test_gamma_one_third_prec_round_helper(7, Down, "2.656", "0x2.a8#7", Less);
    test_gamma_one_third_prec_round_helper(7, Up, "2.688", "0x2.b0#7", Greater);
    test_gamma_one_third_prec_round_helper(7, Nearest, "2.688", "0x2.b0#7", Greater);

    test_gamma_one_third_prec_round_helper(8, Floor, "2.672", "0x2.ac#8", Less);
    test_gamma_one_third_prec_round_helper(8, Ceiling, "2.688", "0x2.b0#8", Greater);
    test_gamma_one_third_prec_round_helper(8, Down, "2.672", "0x2.ac#8", Less);
    test_gamma_one_third_prec_round_helper(8, Up, "2.688", "0x2.b0#8", Greater);
    test_gamma_one_third_prec_round_helper(8, Nearest, "2.672", "0x2.ac#8", Less);

    test_gamma_one_third_prec_round_helper(9, Floor, "2.672", "0x2.ac#9", Less);
    test_gamma_one_third_prec_round_helper(9, Ceiling, "2.680", "0x2.ae#9", Greater);
    test_gamma_one_third_prec_round_helper(9, Down, "2.672", "0x2.ac#9", Less);
    test_gamma_one_third_prec_round_helper(9, Up, "2.680", "0x2.ae#9", Greater);
    test_gamma_one_third_prec_round_helper(9, Nearest, "2.680", "0x2.ae#9", Greater);

    test_gamma_one_third_prec_round_helper(10, Floor, "2.6758", "0x2.ad#10", Less);
    test_gamma_one_third_prec_round_helper(10, Ceiling, "2.6797", "0x2.ae#10", Greater);
    test_gamma_one_third_prec_round_helper(10, Down, "2.6758", "0x2.ad#10", Less);
    test_gamma_one_third_prec_round_helper(10, Up, "2.6797", "0x2.ae#10", Greater);
    test_gamma_one_third_prec_round_helper(10, Nearest, "2.6797", "0x2.ae#10", Greater);

    test_gamma_one_third_prec_round_helper(
        100,
        Floor,
        "2.6789385347077476336556929409736",
        "0x2.adceea72905e2ceec8d3e92cc#100",
        Less,
    );
    test_gamma_one_third_prec_round_helper(
        100,
        Ceiling,
        "2.6789385347077476336556929409768",
        "0x2.adceea72905e2ceec8d3e92d0#100",
        Greater,
    );
    test_gamma_one_third_prec_round_helper(
        100,
        Down,
        "2.6789385347077476336556929409736",
        "0x2.adceea72905e2ceec8d3e92cc#100",
        Less,
    );
    test_gamma_one_third_prec_round_helper(
        100,
        Up,
        "2.6789385347077476336556929409768",
        "0x2.adceea72905e2ceec8d3e92d0#100",
        Greater,
    );
    test_gamma_one_third_prec_round_helper(
        100,
        Nearest,
        "2.6789385347077476336556929409736",
        "0x2.adceea72905e2ceec8d3e92cc#100",
        Less,
    );
}

#[test]
#[should_panic]
fn gamma_one_third_prec_round_fail_1() {
    Float::gamma_one_third_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn gamma_one_third_prec_round_fail_2() {
    Float::gamma_one_third_prec_round(1, Exact);
}

#[test]
#[should_panic]
fn gamma_one_third_prec_round_fail_3() {
    Float::gamma_one_third_prec_round(1000, Exact);
}

#[test]
fn gamma_one_third_prec_properties() {
    unsigned_gen_var_11().test_properties(|prec| {
        let (gamma_one_third, o) = Float::gamma_one_third_prec(prec);
        assert!(gamma_one_third.is_valid());
        assert_rounding_ordering_consistent(&gamma_one_third, Nearest, o);
        assert_eq!(gamma_one_third.get_prec(), Some(prec));
        assert_eq!(gamma_one_third.get_exponent(), Some(2));
        assert_ne!(o, Equal);
        if o == Less {
            let (gamma_one_third_alt, o_alt) = Float::gamma_one_third_prec_round(prec, Ceiling);
            let mut next_upper = gamma_one_third.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(gamma_one_third_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (gamma_one_third_alt, o_alt) = Float::gamma_one_third_prec_round(prec, Floor);
            let mut next_lower = gamma_one_third.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(gamma_one_third_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }
        let (gamma_one_third_alt, o_alt) = Float::gamma_one_third_prec_round(prec, Nearest);
        assert_eq!(
            ComparableFloatRef(&gamma_one_third_alt),
            ComparableFloatRef(&gamma_one_third)
        );
        assert_eq!(o_alt, o);

        let (gamma_one_third_alt, o_alt) = gamma_one_third_prec_round_simple(prec, Nearest);
        assert_eq!(
            ComparableFloatRef(&gamma_one_third_alt),
            ComparableFloatRef(&gamma_one_third)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn gamma_one_third_prec_round_properties() {
    unsigned_rounding_mode_pair_gen_var_4().test_properties(|(prec, rm)| {
        let (gamma_one_third, o) = Float::gamma_one_third_prec_round(prec, rm);
        assert!(gamma_one_third.is_valid());
        assert_rounding_ordering_consistent(&gamma_one_third, rm, o);
        assert_eq!(gamma_one_third.get_prec(), Some(prec));
        assert_eq!(
            gamma_one_third.get_exponent(),
            Some(if prec == 1 && (rm == Ceiling || rm == Up) {
                3
            } else {
                2
            })
        );
        assert_ne!(o, Equal);
        if o == Less {
            let (gamma_one_third_alt, o_alt) = Float::gamma_one_third_prec_round(prec, Ceiling);
            let mut next_upper = gamma_one_third.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(gamma_one_third_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (gamma_one_third_alt, o_alt) = Float::gamma_one_third_prec_round(prec, Floor);
            let mut next_lower = gamma_one_third.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(gamma_one_third_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }

        let (gamma_one_third_alt, o_alt) = gamma_one_third_prec_round_simple(prec, rm);
        assert_eq!(
            ComparableFloatRef(&gamma_one_third_alt),
            ComparableFloatRef(&gamma_one_third)
        );
        assert_eq!(o_alt, o);

        // the general method, without the shortcut through this constant
        let (gamma_one_third_alt, o_alt) = gamma_rational_prec_round_enclosures(
            false,
            &Rational::from_unsigneds(1u32, 3),
            prec,
            rm,
        );
        assert_eq!(gamma_one_third_alt, BigExponentFloat::from(gamma_one_third));
        assert_eq!(o_alt, o);
    });

    unsigned_gen_var_11().test_properties(|prec| {
        assert_panic!(Float::gamma_one_third_prec_round(prec, Exact));
    });

    test_constant(Float::gamma_one_third_prec_round, 10000);
}
