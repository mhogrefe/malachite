// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::GammaOneQuarter;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::{
    unsigned_gen_var_11, unsigned_rounding_mode_pair_gen_var_4,
};
use malachite_float::big_exponent_float::gamma::gamma::gamma_rational_prec_round_enclosures;
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, test_constant, to_hex_string,
};
use malachite_float::test_util::float::constants::gamma_one_quarter::*;
use malachite_float::{BigExponentFloat, ComparableFloat, ComparableFloatRef, Float};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};
use std::panic::catch_unwind;

fn test_gamma_one_quarter_prec_helper(prec: u64, out: &str, out_hex: &str, out_o: Ordering) {
    let (x, o) = Float::gamma_one_quarter_prec(prec);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = gamma_one_quarter_prec_round_simple(prec, Nearest);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_gamma_one_quarter_prec() {
    test_gamma_one_quarter_prec_helper(1, "4.0", "0x4.0#1", Greater);
    test_gamma_one_quarter_prec_helper(2, "4.0", "0x4.0#2", Greater);
    test_gamma_one_quarter_prec_helper(3, "3.5", "0x3.8#3", Less);
    test_gamma_one_quarter_prec_helper(4, "3.75", "0x3.c#4", Greater);
    test_gamma_one_quarter_prec_helper(5, "3.62", "0x3.a#5", Less);
    test_gamma_one_quarter_prec_helper(6, "3.62", "0x3.a#6", Less);
    test_gamma_one_quarter_prec_helper(7, "3.625", "0x3.a0#7", Less);
    test_gamma_one_quarter_prec_helper(8, "3.625", "0x3.a0#8", Less);
    test_gamma_one_quarter_prec_helper(9, "3.625", "0x3.a0#9", Less);
    test_gamma_one_quarter_prec_helper(10, "3.6250", "0x3.a0#10", Less);
    test_gamma_one_quarter_prec_helper(
        100,
        "3.6256099082219083119306851558673",
        "0x3.a027f88fdddd479b38a50a514#100",
        Less,
    );
    test_gamma_one_quarter_prec_helper(
        1000,
        "3.625609908221908311930685155867672002995167682880065467433377999569919243538729121618360\
        136723384300361471751392420719965891524094022559977426458890361450606413744896854194999201\
        926773037994630892212412318323707992084397369907093905620929232342870274191448603957136835\
        03686548799596836847647585148909052",
        "0x3.a027f88fdddd479b38a50a5146a98ffde263f75466ec0db04b9b6d8bc9f6949e5401c57361c8d1df8b30c\
        d89cd5579ce046f1680d90dc2de534dc42fc25456158fdb76fa967808aa20a8b01501b626e3c60e0a6324c94e6\
        1cf7a42a5d8345b580bd0bfd1e53a65bc626de374a22b10d7097b4af83d69b0e64c0c376690#1000",
        Greater,
    );
    test_gamma_one_quarter_prec_helper(
        10000,
        "3.625609908221908311930685155867672002995167682880065467433377999569919243538729121618360\
        136723384300361471751392420719965891524094022559977426458890361450606413744896854194999201\
        926773037994630892212412318323707992084397369907093905620929232342870274191448603957136835\
        036865487995968368476475851489090404166340763033971806680595773423790855908071457831297635\
        636882558792881119063516815850849474881502788673107310524879825166366128793164184417443827\
        645754800919914776801922815092611994322997837835363459554341947437074808522816474923822077\
        657582641847682292256241891347859206591567565638755073281668962824741547859323937873824512\
        967444345182030510717506638783739964620649824832415366809549742188444104542517616390719195\
        772790177561545430550198884153746538735521438600990812313957075153354272265510485453061086\
        748867327751735416497990321399127155406140554147556238226733862174580271536601039153045330\
        021598857203353692212326863867707806740962847052759308384506011601006786695182464214028010\
        555298639275530217923887495863642452587493405687610198282003563627943630657245141388082036\
        355649074868162236377425265108830159005818184311848295319608843439910411131560701124011507\
        836648458271619294530183380020424988835354833092984179551285060757100689971855832713803965\
        031578273000725816721788255029972812040424103549216681656284159244173950278393931092146301\
        194441458884502895811262557272744214065754478066453933772986624192259624784659889222317583\
        980745469786577439266251221128419470283181113688337115889265105349144756547041027533760742\
        620697881651061590235375480729400582883658227354074577835235658667753210715376771076801696\
        548345799149941056223501403798478629658351941925261009650709618108786181253631204236087277\
        155390122628246549206180242012684389864576034981321482779710087736548321792462708165263622\
        059257818384889414429409052085539784250015766513944847533790570212349197285531999799772272\
        887996697671344594889349739468449185709849706038559054660031642671196374419207952045170597\
        365667011506186716567234678842563495398838799209525633248953028663617674849156748542709884\
        731938710680345483089452388480308535124059099031101093957936486300286470774280237312833909\
        359007344425354086513380294039260901873201265889885349219431467801482424865073158461375636\
        032314666744712156193734618449628318165282554218582156878731864649171446745595832610515360\
        482694615884620246141106994925194248989339259626258883457123812129217725947229417079859345\
        044055138042878895021516672081807196978957451732487673353627172585000164838101685996914506\
        133791650269178399409524107290996452113408007153061443402082321271044480996509464357326568\
        929250597666482462665304493422934120867567604561063624146191642460441682228802023247704375\
        156692761323068427685003528244118955885815198217218514606139882244324168840722748737181763\
        700657732444934096017905399734029607647566052402658370457200043564268864324497797588307476\
        096946778659085563738461167106430507925331123503979140563242128754861164888320585107620417\
        12479382343134344223062954251754533735414689",
        "0x3.a027f88fdddd479b38a50a5146a98ffde263f75466ec0db04b9b6d8bc9f6949e5401c57361c8d1df8b30c\
        d89cd5579ce046f1680d90dc2de534dc42fc25456158fdb76fa967808aa20a8b01501b626e3c60e0a6324c94e6\
        1cf7a42a5d8345b580bd0bfd1e53a65bc626de374a22b10d7097b4af83d69b0e64c0c37668eb7046f43873f9fe\
        a8e99ccbbea7f69185cb599fb6fc3a970dac53acac09d5a9bd44374ae208a7e7acc88da2037f3463b937d093fd\
        c5f17763cf6359a07dacd3d1d7aba3186ec27c8aab8cf8546dcfa52c937bdcb9568842c7398c964adb98395804\
        f3e5e2c86282a39c5e1f4283879a631deb16f1dae96286c24a2c03108a463f4778ca825b5c455001f606ed31ce\
        c68fb461d1a0b2f81723d82198c1fb0d9c4dc8b87eb3827802c331dd1b02e3020f6ef9313f01303b241caa228a\
        3fcc304e7bc0da36b10d408a761e15f2efd01adc21331c5ff6390babcc8ddb38847fa518feb65957c26dd62ba0\
        2232a94f7a0d0addd7d72af17eb38e03ad93689ccb5191c9f67cb1fb9f40bccbe243371c9a10779535fdfc5aab\
        b59435603ac40eb23d6b4707cde15f19cdb216e86150c85c0620fe85bce91fd2df2acf9366c99f912a29e44a71\
        5fa7a59fb85a4318b777406ffe51a4e03e6b61aa92df8465e96a5fc2c55f525fc74c4997ae994b971649a9e1b9\
        cdef343d20d35f97ca2cfe38f17380ab8afce7f43e22b98fe67b4ce94f39c55ff77c42c55c14676b376923d6df\
        74e6ca75b15d2f3600dfb195519d192ba164192cf1a3c280f9e20ec9e7c3557edfec26916fe2ba32e7504d4d95\
        441bf0071071ed1f932692c9c40f7407babded231b1d4768acbdf4fff5a1e921f8439af4a693644baeeab35cc5\
        f0bbadefe668515b4d179eb98434cfe06b6717bb9d56f5e6641f14dc37cf2a58599ac6fc4dd7c580530049acfd\
        21d4739f261fd49395c97ac2cf17c0f8ab4e62bea22cc3612d7d56fa57c596acb91c4beaf2716f1e0c66da9d0e\
        11a3f8eb3e08f919a87cdbb98f9264cf4165b50f2d446410d811bf27cb1b95e6b0057058c7e03939ceee2f4f0c\
        880dfa2f1d9e37e8a88eb3c4fdafbaec661eb532f90ea5b55658437f3e5a8e239f865a6827dd27394031dd979a\
        16e18e13f3ec9c2af446e8b1b2e39f8004fd34030bc3168cb25d03d82984782c6ee5be3faec93d15159d633e5a\
        2d26cbf13d8700035d71488ee0e475f86db6177ce2b60432c6b74982c88ad7472e2d9520f2ef90ae4a9ce410bd\
        640db8a32968d6dd8728cf569404626c1ad4d06fad00de556734e6687c4fb63d46fec8db6e02bbe94e6ca87821\
        3f3dcb5f9c36feb448eb35098bfd8df7836d87d05b70b83ea7f07d211a11358aa4dcef947aab78bc0f3fb98343\
        63ff1c12e0f179fe0fde0356b8740b0a867e1cd0d192f894e71785cf6124ae4c31872c0b5e899679f88481b276\
        00331c6213c20cd48a2bb9dc18aef0f4b4d249dcd548e9d1b413992c51ef64d512cf33579c2c3bb84a8ee5a012\
        552c7fa8baf2611383baf63a08747123a391f6609ff6e66a28cfc6fddf9e35c96ae43d6b748db2a876c8311f1e\
        5243477946afc9e13c780acd844710d83af680dc760f98e24a3e5042584bcc5371c3cb9ebc853d1576c6310392\
        0a0180210923fa48d6f70a69143ac2a6e26b468bd03ae8d7836659bb96d0102c1fda5d101242a66e2ed2c5c759\
        676726ed386ce443d0dd0d5a91f3fa977db9e29c6fe748e82f517a2394a9ac20fcdc6ba8b70#10000",
        Greater,
    );

    let gamma_one_quarter_f32 = Float::gamma_one_quarter_prec(u64::from(f32::MANTISSA_DIGITS)).0;
    assert_eq!(gamma_one_quarter_f32.to_string(), "3.62560987");
    assert_eq!(to_hex_string(&gamma_one_quarter_f32), "0x3.a027f8#24");
    assert_eq!(gamma_one_quarter_f32, f32::GAMMA_ONE_QUARTER);

    let gamma_one_quarter_f64 = Float::gamma_one_quarter_prec(u64::from(f64::MANTISSA_DIGITS)).0;
    assert_eq!(gamma_one_quarter_f64.to_string(), "3.6256099082219082");
    assert_eq!(
        to_hex_string(&gamma_one_quarter_f64),
        "0x3.a027f88fdddd4#53"
    );
    assert_eq!(gamma_one_quarter_f64, f64::GAMMA_ONE_QUARTER);
}

#[test]
#[should_panic]
fn gamma_one_quarter_prec_fail_1() {
    Float::gamma_one_quarter_prec(0);
}

fn test_gamma_one_quarter_prec_round_helper(
    prec: u64,
    rm: RoundingMode,
    out: &str,
    out_hex: &str,
    out_o: Ordering,
) {
    let (x, o) = Float::gamma_one_quarter_prec_round(prec, rm);
    assert!(x.is_valid());
    assert_eq!(x.to_string(), out);
    assert_eq!(to_hex_string(&x), out_hex);
    assert_eq!(o, out_o);

    let (x_alt, o_alt) = gamma_one_quarter_prec_round_simple(prec, rm);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
}

#[test]
pub fn test_gamma_one_quarter_prec_round() {
    test_gamma_one_quarter_prec_round_helper(1, Floor, "2.0", "0x2.0#1", Less);
    test_gamma_one_quarter_prec_round_helper(1, Ceiling, "4.0", "0x4.0#1", Greater);
    test_gamma_one_quarter_prec_round_helper(1, Down, "2.0", "0x2.0#1", Less);
    test_gamma_one_quarter_prec_round_helper(1, Up, "4.0", "0x4.0#1", Greater);
    test_gamma_one_quarter_prec_round_helper(1, Nearest, "4.0", "0x4.0#1", Greater);

    test_gamma_one_quarter_prec_round_helper(2, Floor, "3.0", "0x3.0#2", Less);
    test_gamma_one_quarter_prec_round_helper(2, Ceiling, "4.0", "0x4.0#2", Greater);
    test_gamma_one_quarter_prec_round_helper(2, Down, "3.0", "0x3.0#2", Less);
    test_gamma_one_quarter_prec_round_helper(2, Up, "4.0", "0x4.0#2", Greater);
    test_gamma_one_quarter_prec_round_helper(2, Nearest, "4.0", "0x4.0#2", Greater);

    test_gamma_one_quarter_prec_round_helper(3, Floor, "3.5", "0x3.8#3", Less);
    test_gamma_one_quarter_prec_round_helper(3, Ceiling, "4.0", "0x4.0#3", Greater);
    test_gamma_one_quarter_prec_round_helper(3, Down, "3.5", "0x3.8#3", Less);
    test_gamma_one_quarter_prec_round_helper(3, Up, "4.0", "0x4.0#3", Greater);
    test_gamma_one_quarter_prec_round_helper(3, Nearest, "3.5", "0x3.8#3", Less);

    test_gamma_one_quarter_prec_round_helper(4, Floor, "3.50", "0x3.8#4", Less);
    test_gamma_one_quarter_prec_round_helper(4, Ceiling, "3.75", "0x3.c#4", Greater);
    test_gamma_one_quarter_prec_round_helper(4, Down, "3.50", "0x3.8#4", Less);
    test_gamma_one_quarter_prec_round_helper(4, Up, "3.75", "0x3.c#4", Greater);
    test_gamma_one_quarter_prec_round_helper(4, Nearest, "3.75", "0x3.c#4", Greater);

    test_gamma_one_quarter_prec_round_helper(5, Floor, "3.62", "0x3.a#5", Less);
    test_gamma_one_quarter_prec_round_helper(5, Ceiling, "3.75", "0x3.c#5", Greater);
    test_gamma_one_quarter_prec_round_helper(5, Down, "3.62", "0x3.a#5", Less);
    test_gamma_one_quarter_prec_round_helper(5, Up, "3.75", "0x3.c#5", Greater);
    test_gamma_one_quarter_prec_round_helper(5, Nearest, "3.62", "0x3.a#5", Less);

    test_gamma_one_quarter_prec_round_helper(6, Floor, "3.62", "0x3.a#6", Less);
    test_gamma_one_quarter_prec_round_helper(6, Ceiling, "3.69", "0x3.b#6", Greater);
    test_gamma_one_quarter_prec_round_helper(6, Down, "3.62", "0x3.a#6", Less);
    test_gamma_one_quarter_prec_round_helper(6, Up, "3.69", "0x3.b#6", Greater);
    test_gamma_one_quarter_prec_round_helper(6, Nearest, "3.62", "0x3.a#6", Less);

    test_gamma_one_quarter_prec_round_helper(7, Floor, "3.625", "0x3.a0#7", Less);
    test_gamma_one_quarter_prec_round_helper(7, Ceiling, "3.656", "0x3.a8#7", Greater);
    test_gamma_one_quarter_prec_round_helper(7, Down, "3.625", "0x3.a0#7", Less);
    test_gamma_one_quarter_prec_round_helper(7, Up, "3.656", "0x3.a8#7", Greater);
    test_gamma_one_quarter_prec_round_helper(7, Nearest, "3.625", "0x3.a0#7", Less);

    test_gamma_one_quarter_prec_round_helper(8, Floor, "3.625", "0x3.a0#8", Less);
    test_gamma_one_quarter_prec_round_helper(8, Ceiling, "3.641", "0x3.a4#8", Greater);
    test_gamma_one_quarter_prec_round_helper(8, Down, "3.625", "0x3.a0#8", Less);
    test_gamma_one_quarter_prec_round_helper(8, Up, "3.641", "0x3.a4#8", Greater);
    test_gamma_one_quarter_prec_round_helper(8, Nearest, "3.625", "0x3.a0#8", Less);

    test_gamma_one_quarter_prec_round_helper(9, Floor, "3.625", "0x3.a0#9", Less);
    test_gamma_one_quarter_prec_round_helper(9, Ceiling, "3.633", "0x3.a2#9", Greater);
    test_gamma_one_quarter_prec_round_helper(9, Down, "3.625", "0x3.a0#9", Less);
    test_gamma_one_quarter_prec_round_helper(9, Up, "3.633", "0x3.a2#9", Greater);
    test_gamma_one_quarter_prec_round_helper(9, Nearest, "3.625", "0x3.a0#9", Less);

    test_gamma_one_quarter_prec_round_helper(10, Floor, "3.6250", "0x3.a0#10", Less);
    test_gamma_one_quarter_prec_round_helper(10, Ceiling, "3.6289", "0x3.a1#10", Greater);
    test_gamma_one_quarter_prec_round_helper(10, Down, "3.6250", "0x3.a0#10", Less);
    test_gamma_one_quarter_prec_round_helper(10, Up, "3.6289", "0x3.a1#10", Greater);
    test_gamma_one_quarter_prec_round_helper(10, Nearest, "3.6250", "0x3.a0#10", Less);

    test_gamma_one_quarter_prec_round_helper(
        100,
        Floor,
        "3.6256099082219083119306851558673",
        "0x3.a027f88fdddd479b38a50a514#100",
        Less,
    );
    test_gamma_one_quarter_prec_round_helper(
        100,
        Ceiling,
        "3.6256099082219083119306851558705",
        "0x3.a027f88fdddd479b38a50a518#100",
        Greater,
    );
    test_gamma_one_quarter_prec_round_helper(
        100,
        Down,
        "3.6256099082219083119306851558673",
        "0x3.a027f88fdddd479b38a50a514#100",
        Less,
    );
    test_gamma_one_quarter_prec_round_helper(
        100,
        Up,
        "3.6256099082219083119306851558705",
        "0x3.a027f88fdddd479b38a50a518#100",
        Greater,
    );
    test_gamma_one_quarter_prec_round_helper(
        100,
        Nearest,
        "3.6256099082219083119306851558673",
        "0x3.a027f88fdddd479b38a50a514#100",
        Less,
    );
}

#[test]
#[should_panic]
fn gamma_one_quarter_prec_round_fail_1() {
    Float::gamma_one_quarter_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn gamma_one_quarter_prec_round_fail_2() {
    Float::gamma_one_quarter_prec_round(1, Exact);
}

#[test]
#[should_panic]
fn gamma_one_quarter_prec_round_fail_3() {
    Float::gamma_one_quarter_prec_round(1000, Exact);
}

#[test]
fn gamma_one_quarter_prec_properties() {
    unsigned_gen_var_11().test_properties(|prec| {
        let (gamma_one_quarter, o) = Float::gamma_one_quarter_prec(prec);
        assert!(gamma_one_quarter.is_valid());
        assert_rounding_ordering_consistent(&gamma_one_quarter, Nearest, o);
        assert_eq!(gamma_one_quarter.get_prec(), Some(prec));
        assert_eq!(
            gamma_one_quarter.get_exponent(),
            Some(if prec <= 2 { 3 } else { 2 })
        );
        assert_ne!(o, Equal);
        if o == Less {
            let (gamma_one_quarter_alt, o_alt) = Float::gamma_one_quarter_prec_round(prec, Ceiling);
            let mut next_upper = gamma_one_quarter.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(gamma_one_quarter_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (gamma_one_quarter_alt, o_alt) = Float::gamma_one_quarter_prec_round(prec, Floor);
            let mut next_lower = gamma_one_quarter.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(gamma_one_quarter_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }
        let (gamma_one_quarter_alt, o_alt) = Float::gamma_one_quarter_prec_round(prec, Nearest);
        assert_eq!(
            ComparableFloatRef(&gamma_one_quarter_alt),
            ComparableFloatRef(&gamma_one_quarter)
        );
        assert_eq!(o_alt, o);

        let (gamma_one_quarter_alt, o_alt) = gamma_one_quarter_prec_round_simple(prec, Nearest);
        assert_eq!(
            ComparableFloatRef(&gamma_one_quarter_alt),
            ComparableFloatRef(&gamma_one_quarter)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn gamma_one_quarter_prec_round_properties() {
    unsigned_rounding_mode_pair_gen_var_4().test_properties(|(prec, rm)| {
        let (gamma_one_quarter, o) = Float::gamma_one_quarter_prec_round(prec, rm);
        assert!(gamma_one_quarter.is_valid());
        assert_rounding_ordering_consistent(&gamma_one_quarter, rm, o);
        assert_eq!(gamma_one_quarter.get_prec(), Some(prec));
        assert_eq!(
            gamma_one_quarter.get_exponent(),
            Some(
                if prec <= 2 && rm == Nearest || prec <= 3 && (rm == Ceiling || rm == Up) {
                    3
                } else {
                    2
                }
            )
        );
        assert_ne!(o, Equal);
        if o == Less {
            let (gamma_one_quarter_alt, o_alt) = Float::gamma_one_quarter_prec_round(prec, Ceiling);
            let mut next_upper = gamma_one_quarter.clone();
            next_upper.increment();
            assert_eq!(
                ComparableFloat(gamma_one_quarter_alt),
                ComparableFloat(next_upper)
            );
            assert_eq!(o_alt, Greater);
        } else {
            let (gamma_one_quarter_alt, o_alt) = Float::gamma_one_quarter_prec_round(prec, Floor);
            let mut next_lower = gamma_one_quarter.clone();
            next_lower.decrement();
            assert_eq!(
                ComparableFloat(gamma_one_quarter_alt),
                ComparableFloat(next_lower)
            );
            assert_eq!(o_alt, Less);
        }

        let (gamma_one_quarter_alt, o_alt) = gamma_one_quarter_prec_round_simple(prec, rm);
        assert_eq!(
            ComparableFloatRef(&gamma_one_quarter_alt),
            ComparableFloatRef(&gamma_one_quarter)
        );
        assert_eq!(o_alt, o);

        // the general method, without the shortcut through this constant
        let (gamma_one_quarter_alt, o_alt) = gamma_rational_prec_round_enclosures(
            false,
            &Rational::from_unsigneds(1u32, 4),
            prec,
            rm,
        );
        assert_eq!(
            gamma_one_quarter_alt,
            BigExponentFloat::from(gamma_one_quarter)
        );
        assert_eq!(o_alt, o);
    });

    unsigned_gen_var_11().test_properties(|prec| {
        assert_panic!(Float::gamma_one_quarter_prec_round(prec, Exact));
    });

    test_constant(Float::gamma_one_quarter_prec_round, 10000);
}
