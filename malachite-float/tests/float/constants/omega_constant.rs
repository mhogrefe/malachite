// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::OmegaConstant;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::{
    unsigned_gen_var_11, unsigned_rounding_mode_pair_gen_var_4,
};
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, test_constant, to_hex_string,
};
use malachite_float::test_util::float::constants::omega_constant::*;
use malachite_float::{ComparableFloat, ComparableFloatRef, Float};
use std::cmp::Ordering::{self, *};
use std::panic::catch_unwind;

fn test_omega_constant_prec_helper(prec: u64, out: &str, out_hex: &str, out_o: Ordering) {
    let (x, o) = Float::omega_constant_prec(prec);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = omega_constant_prec_round_simple(prec, Nearest);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_omega_constant_prec() {
    test_omega_constant_prec_helper(1, "0.50", "0x0.8#1", Less);
    test_omega_constant_prec_helper(2, "0.50", "0x0.8#2", Less);
    test_omega_constant_prec_helper(3, "0.62", "0x0.a#3", Greater);
    test_omega_constant_prec_helper(4, "0.562", "0x0.9#4", Less);
    test_omega_constant_prec_helper(5, "0.562", "0x0.90#5", Less);
    test_omega_constant_prec_helper(6, "0.562", "0x0.90#6", Less);
    test_omega_constant_prec_helper(7, "0.5703", "0x0.92#7", Greater);
    test_omega_constant_prec_helper(8, "0.5664", "0x0.91#8", Less);
    test_omega_constant_prec_helper(9, "0.5664", "0x0.910#9", Less);
    test_omega_constant_prec_helper(10, "0.56738", "0x0.914#10", Greater);
    test_omega_constant_prec_helper(
        100,
        "0.56714329040978387299996866221002",
        "0x0.91304d7c74b2ba5eafddaa628#100",
        Less,
    );
    test_omega_constant_prec_helper(
        1000,
        "0.567143290409783872999968662210355549753815787186512508135131079223045793086684566693219\
        446961752294557638024972866789785452358465940072995608516439289994614311571492959803594376\
        698474635606134226846135698957045397762485570786587733706356633301238430455635429786085090\
        154290819208560557523748196584659511",
        "0x0.91304d7c74b2ba5eafddaa6286dc28e16e86ece8571a880c93f703528e3783922fda0accf013a14d76cb5\
        afa7061a63758fcd908eea0852599703a85d83803577d5cce8a5eeca2c8d88275153e5b3989652054f6bc1e144\
        38447191f097b5f3ae7a235873c730586a96e6622902ac71b46ac3386842e8e8e49af6aea72#1000",
        Greater,
    );
    test_omega_constant_prec_helper(
        10000,
        "0.567143290409783872999968662210355549753815787186512508135131079223045793086684566693219\
        446961752294557638024972866789785452358465940072995608516439289994614311571492959803594376\
        698474635606134226846135698957045397762485570786587733706356633301238430455635429786085090\
        154290819208560557523748196584659508072730890501573361831596070667108039283918360149499646\
        349348448317465915933636893368097149085698371751009354679216674755288973147558892503057282\
        246048651248541096883184487704334677270165744647652006270133604948057883875774914635983034\
        808686985627342099151198306130250270223729283872721654242657269843069389068587482964216782\
        342550420030719667952208955909369133439500511549495427167687894947024438303378784002606637\
        609098563645828787818795338304237475555696975428665613548054009011047712373247301680884200\
        933425919337430193546623530765672709757612188413859944428280026352506844475255962250611387\
        848128978427693880472920268889238516484753423844953902789609971106054784221206136198311197\
        337622797609649101177108813740704973246110624174626423712288448363316122377672323956720449\
        417124820781245464060742399329777936936214173421717037950028338827445320850648163710222858\
        181359053292530882159083164994821506543087658878487000934714830569260323723000849775036826\
        488476045812278811745625465394708504777426193950540674699714326681509296038176699443690407\
        997569519915908818823895932670754807450929422587088498331216288395533864814166377327685873\
        381865192560945204768628475007098819606477671077249628785536364253190958075300502207261296\
        738786302800231081311573207045834899879066794994748124724953815352957345965108492073750004\
        283889272761655578856543090895404753642942568630518750562049278681356571806745332224130301\
        705929233615012078899398447444484913773096638538036840131569778948817740237523328131057347\
        650791192087509179295280784232260232025249228695677260539090140237025826981700779498870363\
        552655878252098182991668660953324884830817656188844887731884579649629844915140984625642962\
        465501509819478596018201970309391316374117088977007649409977390650728526816201929917893028\
        524637994766724392044424277888170768261235369970105916848154882344003978804694382534112776\
        768414777983159255066775636049149552551557434185816480671645714700780886165192313277265160\
        260005500662560470094304683166652426181998248025932150825766309669457874259397190807289358\
        490179706624415615157315105468724199217658009141129153951277310847242107317226514545093830\
        872293929343825498848613251654755577390207576295178987052349029278297149253915079423249531\
        678028110610277502409581280366649606653666740916848786370292395380727277269738661831802289\
        266854585228393260981975884171560241801858594013764457108372878085530417917226285477852477\
        878405210858070271723947341596605309405038524892051590110770306135349706376298554464122442\
        464601784708372698206171048269545831594092465891227565771286470508683924912846831837488074\
        551901316163136856124902664670934680546060108015498638687672064810118536014170246820136849\
        462979493009086595108954729098602130460531884",
        "0x0.91304d7c74b2ba5eafddaa6286dc28e16e86ece8571a880c93f703528e3783922fda0accf013a14d76cb5\
        afa7061a63758fcd908eea0852599703a85d83803577d5cce8a5eeca2c8d88275153e5b3989652054f6bc1e144\
        38447191f097b5f3ae7a235873c730586a96e6622902ac71b46ac3386842e8e8e49af6aea71f801b0910637064\
        07f8b03bdc572cbc9062ae7a1c4e38aac6a1899cbcfb8c0ed7585e9c7b673acb793a2b88c78975c66946db0aef\
        ce4621bcab1a15bca97787dfaf146d11cc1c055764457c805a1dfbfc95c80d215e5e40b3176100553a4e20e8fb\
        08f2dc48e31de22273e4ea5a4f6ddc2216071052ba2ef9c8696d8282ac9a977e02d6a071868b78cd46e4539680\
        476cd20c99d65550088a1448cd007982cd99c553cf95a89c988ff68a89105bd1b43d11141cd95bf9b42714386f\
        3ff0c8e97fe2c58e7ffbeab08cf5e95099eafbb58f50d3857f70ab60934ae0b01402a0eccd7a60d0cf086552b8\
        42e95211db7d0f22b887c956b53c3d68ef638bb67136c85e888b60739ab2b169c8fb4cc7bdcc47551b9cad9143\
        3f92d93385180e9d4b4df0002e19dd57423e545952c463e249c02ea8d2d7f85cdb28334e5de30afa18fcbcc77f\
        87981608492aae5d3bb82703b26c41df3ba21b26015b5bd714ff222415b4ba47568617dbe1de10f11ef16c5ffa\
        a3444fac530ad97b98693e40bdc6d4cd7e3dbe81676e8839fa24ff76ce328239804d51d7488db8677db047a1a4\
        d35c601c6ecf163dd435466c0f45d1a9b5f140d26a7fa08cdbeda7d9f5a47be1e6c1ec96366a68f0f3967e0602\
        07329b4d723299265bbfb3808e046d9dda664df6fd16c71b8588ef0293ac479b2826bf7ff04440fce66ba9260b\
        dfd1585e9b8bb0d4aa9c81922a0d247bbc246c9e6f769786c2dfa9d8903a144af21f2e70824f38dff2ea9864eb\
        fd5fb2218179a0fd6ce0b711a42a46f22f812c6e34be8c06d9f88c1c140d69902f5334e6a264654ced3eccfc90\
        9e6d3335abdf4ccafbc3b5b50cc0a752669c81488d78aceb56a85ce1850aaa7720dab301ed88af987c7bc6dede\
        76bcd38452d90feac9f91e61ad8b79348fa8d4735c2fb36a7261697424e64ee1a556980187c86c25a7b639ab73\
        c02972fd83cd2ec834786fad3900b33beda7710ba7fe6a7261058cb45b9a69879a4a8333216f361284290cad5d\
        db2db8945d260be0b6dc16db15a16f06c8158885584626b5692b957c0ff6c7ccde6939533ab879b56b2908d997\
        7843fae7bd60e17be00d0ffc2a50eff774bfc72523d832fe27210a43f2cfb5aae7247aaa63f09edee2c01df848\
        495a814344fbe11fbe7e2c635cd325e5d6fd33aa043ead08869201f0d82bc409347a39ebf2624621b2c80c9acd\
        338136f5bc366f0e44f10bc01098d7f25f9a2aad04cb634aff990a46f124411874306f4f4c5287187e60a958aa\
        e41bb794a1b7b731e141edebf5a92ce396245c6d859d9341bf3ec3f73f44ec34ff51c14b19a1e52e42acecc8ca\
        d7252824fa4a4e88e3d165c58d647593848cbff8b39fb558c4bbc219e50d5987f7b6ecc7c1054183a49e126a46\
        18b746b7e699f28210c76741ab847d53a6b2ee4a459c5ab183676c463a89f04aa107a2363cedea217f2b7a0f73\
        69e8219a865e062cb83447a1208f6ee016088209a093ec47b30b4447eed5b56eed9fcc04f381f96df0790dd7a9\
        705b02661f164e3537ed9bedcd6d0c4e921425ff00b5f40c84b2b1f7ecfdf369b0fb258cc05#10000",
        Less,
    );

    let omega_constant_f32 = Float::omega_constant_prec(u64::from(f32::MANTISSA_DIGITS)).0;
    assert_eq!(omega_constant_f32.to_string(), "0.567143261");
    assert_eq!(to_hex_string(&omega_constant_f32), "0x0.91304d#24");
    assert_eq!(omega_constant_f32, f32::OMEGA_CONSTANT);

    let omega_constant_f64 = Float::omega_constant_prec(u64::from(f64::MANTISSA_DIGITS)).0;
    assert_eq!(omega_constant_f64.to_string(), "0.56714329040978384");
    assert_eq!(to_hex_string(&omega_constant_f64), "0x0.91304d7c74b2b8#53");
    assert_eq!(omega_constant_f64, f64::OMEGA_CONSTANT);
}

#[test]
#[should_panic]
fn omega_constant_prec_fail_1() {
    Float::omega_constant_prec(0);
}

fn test_omega_constant_prec_round_helper(
    prec: u64,
    rm: RoundingMode,
    out: &str,
    out_hex: &str,
    out_o: Ordering,
) {
    let (x, o) = Float::omega_constant_prec_round(prec, rm);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = omega_constant_prec_round_simple(prec, rm);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_omega_constant_prec_round() {
    test_omega_constant_prec_round_helper(1, Floor, "0.50", "0x0.8#1", Less);
    test_omega_constant_prec_round_helper(1, Ceiling, "1.0", "0x1.0#1", Greater);
    test_omega_constant_prec_round_helper(1, Down, "0.50", "0x0.8#1", Less);
    test_omega_constant_prec_round_helper(1, Up, "1.0", "0x1.0#1", Greater);
    test_omega_constant_prec_round_helper(1, Nearest, "0.50", "0x0.8#1", Less);

    test_omega_constant_prec_round_helper(2, Floor, "0.50", "0x0.8#2", Less);
    test_omega_constant_prec_round_helper(2, Ceiling, "0.75", "0x0.c#2", Greater);
    test_omega_constant_prec_round_helper(2, Down, "0.50", "0x0.8#2", Less);
    test_omega_constant_prec_round_helper(2, Up, "0.75", "0x0.c#2", Greater);
    test_omega_constant_prec_round_helper(2, Nearest, "0.50", "0x0.8#2", Less);

    test_omega_constant_prec_round_helper(3, Floor, "0.50", "0x0.8#3", Less);
    test_omega_constant_prec_round_helper(3, Ceiling, "0.62", "0x0.a#3", Greater);
    test_omega_constant_prec_round_helper(3, Down, "0.50", "0x0.8#3", Less);
    test_omega_constant_prec_round_helper(3, Up, "0.62", "0x0.a#3", Greater);
    test_omega_constant_prec_round_helper(3, Nearest, "0.62", "0x0.a#3", Greater);

    test_omega_constant_prec_round_helper(4, Floor, "0.562", "0x0.9#4", Less);
    test_omega_constant_prec_round_helper(4, Ceiling, "0.625", "0x0.a#4", Greater);
    test_omega_constant_prec_round_helper(4, Down, "0.562", "0x0.9#4", Less);
    test_omega_constant_prec_round_helper(4, Up, "0.625", "0x0.a#4", Greater);
    test_omega_constant_prec_round_helper(4, Nearest, "0.562", "0x0.9#4", Less);

    test_omega_constant_prec_round_helper(5, Floor, "0.562", "0x0.90#5", Less);
    test_omega_constant_prec_round_helper(5, Ceiling, "0.594", "0x0.98#5", Greater);
    test_omega_constant_prec_round_helper(5, Down, "0.562", "0x0.90#5", Less);
    test_omega_constant_prec_round_helper(5, Up, "0.594", "0x0.98#5", Greater);
    test_omega_constant_prec_round_helper(5, Nearest, "0.562", "0x0.90#5", Less);

    test_omega_constant_prec_round_helper(6, Floor, "0.562", "0x0.90#6", Less);
    test_omega_constant_prec_round_helper(6, Ceiling, "0.578", "0x0.94#6", Greater);
    test_omega_constant_prec_round_helper(6, Down, "0.562", "0x0.90#6", Less);
    test_omega_constant_prec_round_helper(6, Up, "0.578", "0x0.94#6", Greater);
    test_omega_constant_prec_round_helper(6, Nearest, "0.562", "0x0.90#6", Less);

    test_omega_constant_prec_round_helper(7, Floor, "0.5625", "0x0.90#7", Less);
    test_omega_constant_prec_round_helper(7, Ceiling, "0.5703", "0x0.92#7", Greater);
    test_omega_constant_prec_round_helper(7, Down, "0.5625", "0x0.90#7", Less);
    test_omega_constant_prec_round_helper(7, Up, "0.5703", "0x0.92#7", Greater);
    test_omega_constant_prec_round_helper(7, Nearest, "0.5703", "0x0.92#7", Greater);

    test_omega_constant_prec_round_helper(8, Floor, "0.5664", "0x0.91#8", Less);
    test_omega_constant_prec_round_helper(8, Ceiling, "0.5703", "0x0.92#8", Greater);
    test_omega_constant_prec_round_helper(8, Down, "0.5664", "0x0.91#8", Less);
    test_omega_constant_prec_round_helper(8, Up, "0.5703", "0x0.92#8", Greater);
    test_omega_constant_prec_round_helper(8, Nearest, "0.5664", "0x0.91#8", Less);

    test_omega_constant_prec_round_helper(9, Floor, "0.5664", "0x0.910#9", Less);
    test_omega_constant_prec_round_helper(9, Ceiling, "0.5684", "0x0.918#9", Greater);
    test_omega_constant_prec_round_helper(9, Down, "0.5664", "0x0.910#9", Less);
    test_omega_constant_prec_round_helper(9, Up, "0.5684", "0x0.918#9", Greater);
    test_omega_constant_prec_round_helper(9, Nearest, "0.5664", "0x0.910#9", Less);

    test_omega_constant_prec_round_helper(10, Floor, "0.56641", "0x0.910#10", Less);
    test_omega_constant_prec_round_helper(10, Ceiling, "0.56738", "0x0.914#10", Greater);
    test_omega_constant_prec_round_helper(10, Down, "0.56641", "0x0.910#10", Less);
    test_omega_constant_prec_round_helper(10, Up, "0.56738", "0x0.914#10", Greater);
    test_omega_constant_prec_round_helper(10, Nearest, "0.56738", "0x0.914#10", Greater);

    test_omega_constant_prec_round_helper(
        100,
        Floor,
        "0.56714329040978387299996866221002",
        "0x0.91304d7c74b2ba5eafddaa628#100",
        Less,
    );
    test_omega_constant_prec_round_helper(
        100,
        Ceiling,
        "0.56714329040978387299996866221081",
        "0x0.91304d7c74b2ba5eafddaa629#100",
        Greater,
    );
    test_omega_constant_prec_round_helper(
        100,
        Down,
        "0.56714329040978387299996866221002",
        "0x0.91304d7c74b2ba5eafddaa628#100",
        Less,
    );
    test_omega_constant_prec_round_helper(
        100,
        Up,
        "0.56714329040978387299996866221081",
        "0x0.91304d7c74b2ba5eafddaa629#100",
        Greater,
    );
    test_omega_constant_prec_round_helper(
        100,
        Nearest,
        "0.56714329040978387299996866221002",
        "0x0.91304d7c74b2ba5eafddaa628#100",
        Less,
    );
}

#[test]
#[should_panic]
fn omega_constant_prec_round_fail_1() {
    Float::omega_constant_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn omega_constant_prec_round_fail_2() {
    Float::omega_constant_prec_round(1, Exact);
}

#[test]
#[should_panic]
fn omega_constant_prec_round_fail_3() {
    Float::omega_constant_prec_round(1000, Exact);
}

#[test]
fn omega_constant_prec_properties() {
    unsigned_gen_var_11().test_properties(|prec| {
        let (omega_constant, o) = Float::omega_constant_prec(prec);
        assert!(omega_constant.is_valid());
        assert_rounding_ordering_consistent(&omega_constant, Nearest, o);
        assert_eq!(omega_constant.get_prec(), Some(prec));
        assert_eq!(omega_constant.get_exponent(), Some(0));
        assert_ne!(o, Equal);
        if o == Less {
            let (omega_constant_alt, o_alt) = Float::omega_constant_prec_round(prec, Ceiling);
            let mut next_upper = omega_constant.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(omega_constant_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (omega_constant_alt, o_alt) = Float::omega_constant_prec_round(prec, Floor);
            let mut next_lower = omega_constant.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(omega_constant_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }
        let (omega_constant_alt, o_alt) = Float::omega_constant_prec_round(prec, Nearest);
        assert_eq!(
            ComparableFloatRef(&omega_constant_alt),
            ComparableFloatRef(&omega_constant)
        );
        assert_eq!(o_alt, o);

        let (omega_constant_alt, o_alt) = omega_constant_prec_round_simple(prec, Nearest);
        assert_eq!(
            ComparableFloatRef(&omega_constant_alt),
            ComparableFloatRef(&omega_constant)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn omega_constant_prec_round_properties() {
    unsigned_rounding_mode_pair_gen_var_4().test_properties(|(prec, rm)| {
        let (omega_constant, o) = Float::omega_constant_prec_round(prec, rm);
        assert!(omega_constant.is_valid());
        assert_rounding_ordering_consistent(&omega_constant, rm, o);
        assert_eq!(omega_constant.get_prec(), Some(prec));
        assert_eq!(
            omega_constant.get_exponent(),
            Some(if prec == 1 && (rm == Ceiling || rm == Up) {
                1
            } else {
                0
            })
        );
        assert_ne!(o, Equal);
        if o == Less {
            let (omega_constant_alt, o_alt) = Float::omega_constant_prec_round(prec, Ceiling);
            let mut next_upper = omega_constant.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(omega_constant_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (omega_constant_alt, o_alt) = Float::omega_constant_prec_round(prec, Floor);
            let mut next_lower = omega_constant.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(omega_constant_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }

        let (omega_constant_alt, o_alt) = omega_constant_prec_round_simple(prec, rm);
        assert_eq!(
            ComparableFloatRef(&omega_constant_alt),
            ComparableFloatRef(&omega_constant)
        );
        assert_eq!(o_alt, o);
    });

    unsigned_gen_var_11().test_properties(|prec| {
        assert_panic!(Float::omega_constant_prec_round(prec, Exact));
    });

    test_constant(Float::omega_constant_prec_round, 10000);
}
