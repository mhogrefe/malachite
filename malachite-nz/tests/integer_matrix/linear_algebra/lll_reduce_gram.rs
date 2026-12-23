// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Determinant, Gram, IsLllReduced, IsLllReducedGram, LllReduceGram, LllReduceGramAndTransform,
    LllReduceGramAssign, Rank,
};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_gram::{
    lll_gram_wrapper, lll_mpf_gram,
};
use malachite_nz::test_util::generators::{
    integer_matrix_gen, integer_matrix_gen_var_7, integer_matrix_pair_gen_var_4,
};
use malachite_nz::test_util::integer_matrix::lll::lll_params_for_index;

// The number of leading zero diagonal elements.
fn leading_zero_vectors(g: &IntegerMatrix) -> u64 {
    (0..g.height())
        .take_while(|&i| g[(usize::try_from(i).unwrap(), usize::try_from(i).unwrap())] == 0u32)
        .fold(0, |n, _| n + 1)
}

// Checks what lll_reduce_gram promises for the Gram matrix `g`, and returns the result and the
// transformation matrix.
fn verify_lll_reduce_gram(g: &IntegerMatrix, params: LllParams) -> (IntegerMatrix, IntegerMatrix) {
    let h = g.lll_reduce_gram(params);
    assert!(h.is_valid());
    assert_eq!(g.clone().lll_reduce_gram(params), h);
    let mut c = g.clone();
    c.lll_reduce_gram_assign(params);
    assert_eq!(c, h);
    let (h_alt, u) = g.lll_reduce_gram_and_transform(params);
    assert_eq!(h_alt, h);
    assert_eq!((&u).determinant().unsigned_abs_ref(), &1u32);
    assert_eq!((&u * g) * u.transpose(), h);
    assert_eq!(leading_zero_vectors(&h), g.height() - g.rank());
    assert!(h.is_lll_reduced_gram(params));
    // Reducing a reduced Gram matrix changes nothing.
    assert_eq!((&h).lll_reduce_gram(params), h);
    (h, u)
}

// Checks what lll_reduce_gram promises for the Gram matrix of the rows of `a`: the result is also
// the Gram matrix of a reduced basis of the lattice that they generate.
fn verify_lll_reduce_gram_of_basis(a: &IntegerMatrix, params: LllParams) {
    let (h, u) = verify_lll_reduce_gram(&a.gram(), params);
    let b = &u * a;
    assert_eq!((&b).gram(), h);
    assert!(b.is_lll_reduced(params));
}

#[test]
fn test_lll_reduce_gram() {
    let test = |s, delta, eta, out| {
        let g = IntegerMatrix::from_str(s).unwrap();
        let h = verify_lll_reduce_gram(&g, LllParams::new(delta, eta)).0;
        assert_eq!(h.to_string(), out);
    };
    // the Gram matrix is already reduced
    test("[]_{0,0}", 0.99, 0.51, "[]_{0,0}");
    test("[0]", 0.99, 0.51, "[0]");
    test("[1, 0; 0, 1]", 0.99, 0.51, "[1, 0; 0, 1]");
    // - the double-precision result is reduced
    // - eta is not 1/2
    test("[1, 0; 0, 0]", 0.999, 0.999, "[0, 0; 0, 1]");
    // eta = 1/2, and the exact size reduction of the floating-point result keeps Lovász's
    // condition
    test("[25, 5; 5, 1]", 0.3, 0.5, "[0, 0; 0, 1]");
    // - eta = 1/2, and the exact size reduction of the floating-point result breaks Lovász's
    //   condition
    // - the reduction is finished exactly, and the vectors are linearly independent
    test(
        "[1000000, 504000; 504000, 995337]",
        0.99,
        0.5,
        "[987337, 491337; 491337, 995337]",
    );
    test(
        "[3, 1, 14; 1, 5, 9; 14, 9, 70]",
        0.99,
        0.51,
        "[1, 0, 0; 0, 2, 1; 0, 1, 5]",
    );
    test(
        "[20, 30, 6; 30, 45, 9; 6, 9, 2]",
        0.99,
        0.51,
        "[0, 0, 0; 0, 1, 0; 0, 0, 1]",
    );
}

#[test]
#[should_panic]
fn lll_reduce_gram_fail_1() {
    IntegerMatrix::from_str("[1, 0, 0; 0, 1, 0]")
        .unwrap()
        .lll_reduce_gram(LllParams::default());
}

#[test]
#[should_panic]
fn lll_reduce_gram_fail_2() {
    IntegerMatrix::from_str("[1, 2; 3, 4]")
        .unwrap()
        .lll_reduce_gram(LllParams::default());
}

#[test]
#[should_panic]
fn lll_reduce_gram_assign_fail() {
    let mut g = IntegerMatrix::from_str("[1, 2; 3, 4]").unwrap();
    g.lll_reduce_gram_assign(LllParams::default());
}

#[test]
fn test_lll_mpf_gram() {
    let test = |s, delta, eta, out_result: Option<usize>, out| {
        let g = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let mut h = g.clone();
        let mut u = IntegerMatrix::identity(g.height());
        let result = lll_mpf_gram(&mut h, Some(&mut u), p, None);
        assert!(h.is_valid());
        assert_eq!(result, out_result);
        assert_eq!(h.to_string(), out);
        // Failed runs are undone, so the output is always consistent with the transform.
        assert_eq!((&u * &g) * u.transpose(), h);
        if result.is_some() {
            assert!(h.is_lll_reduced_gram(p));
        }
    };
    test("[1, 5; 5, 26]", 0.99, 0.51, Some(2), "[1, 0; 0, 1]");
    // linearly dependent vectors: no attempt is made
    test("[5, 10; 10, 20]", 0.99, 0.51, None, "[5, 10; 10, 20]");
    // - a run fails and is undone
    // - the precision exceeds the cap: with eta = 1/2, a mu of exactly 1/2 makes the size reduction
    //   oscillate at every precision
    test(
        "[17, 28, 8; 28, 50, 14; 8, 14, 5]",
        0.3,
        0.5,
        None,
        "[17, 28, 8; 28, 50, 14; 8, 14, 5]",
    );
    // more than 20 precision increases: the same basis scaled by 2^230, whose larger elements raise
    // the cap
    test(
        "[5061123405015169900273051539085753173611275522737933117352072554934627490991212419704933\
        5243300784597127015904487526501867881380603695726592, 833596796120145630633208488790594640\
        359504203745071336975635479636291586751493810304341992242601158070327320779794554148412163\
        91582557667328, 23817051317718446589520242536874132581700120107002038199303870846751188192\
        899823151552628349788604516295066307994130118526061826166445047808; 8335967961201456306332\
        084887905946403595042037450713369756354796362915867514938103043419922426011580703273207797\
        9455414841216391582557667328, 148856570735740291184501515855463328635625750668762738745649\
        192792194926205623894697203927186178778226844164424963313240787886413540281548800, 4167983\
        980600728153166042443952973201797521018725356684878177398181457933757469051521709961213005\
        7903516366038989727707420608195791278833664; 238170513177184465895202425368741325817001201\
        070020381993038708467511881928998231515526283497886045162950663079941301185260618261664450\
        47808, 41679839806007281531660424439529732017975210187253566848781773981814579337574690515\
        217099612130057903516366038989727707420608195791278833664, 1488565707357402911845015158554\
        633286356257506687627387456491927921949262056238946972039271861787782268441644249633132407\
        8788641354028154880]",
        0.3,
        0.5,
        None,
        "[5061123405015169900273051539085753173611275522737933117352072554934627490991212419704933\
        5243300784597127015904487526501867881380603695726592, 833596796120145630633208488790594640\
        359504203745071336975635479636291586751493810304341992242601158070327320779794554148412163\
        91582557667328, 23817051317718446589520242536874132581700120107002038199303870846751188192\
        899823151552628349788604516295066307994130118526061826166445047808; 8335967961201456306332\
        084887905946403595042037450713369756354796362915867514938103043419922426011580703273207797\
        9455414841216391582557667328, 148856570735740291184501515855463328635625750668762738745649\
        192792194926205623894697203927186178778226844164424963313240787886413540281548800, 4167983\
        980600728153166042443952973201797521018725356684878177398181457933757469051521709961213005\
        7903516366038989727707420608195791278833664; 238170513177184465895202425368741325817001201\
        070020381993038708467511881928998231515526283497886045162950663079941301185260618261664450\
        47808, 41679839806007281531660424439529732017975210187253566848781773981814579337574690515\
        217099612130057903516366038989727707420608195791278833664, 1488565707357402911845015158554\
        633286356257506687627387456491927921949262056238946972039271861787782268441644249633132407\
        8788641354028154880]",
    );
}

#[test]
fn test_lll_gram_wrapper() {
    let test = |s, delta, eta, out_result: Option<usize>, out| {
        let g = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let mut h = g.clone();
        let mut u = IntegerMatrix::identity(g.height());
        let result = lll_gram_wrapper(&mut h, Some(&mut u), p, None);
        assert!(h.is_valid());
        assert_eq!(result, out_result);
        assert_eq!(h.to_string(), out);
        assert_eq!((&u * &g) * u.transpose(), h);
        if result.is_some() {
            assert!(h.is_lll_reduced_gram(p));
        }
    };
    test("[1, 5; 5, 26]", 0.99, 0.51, Some(2), "[1, 0; 0, 1]");
    // the double-precision run fails and is undone, and the vectors are linearly dependent
    test(
        "[18446744067267035138, 565391060729082982033865174083128142388429570004245441324239320829\
        34185985, 170114898096399279417298445707960614911, 4503595343937026, -16885349380023832682\
        4791359560360165120; 565391060729082982033865174083128142388429570004245441324239320829341\
        85985, 29771314147148057875385318699784597226112097555488965069370283860096381212452841050\
        93374825634933067052873333427082763646866514280093507586, 88169809580249451485194812782874\
        6711787442655332472644088192452876332544, -21913044651060039892059593844164139886587310922\
        9718172211103812778749824, 455164952481275775782420404023999543175194201331038997385615426\
        62387485774006185985; 170114898096399279417298445707960614911, 881698095802494514851948127\
        828746711787442655332472644088192452876332544, 2695336505222494990717785746777287594753720\
        1556925739408709862554626, 2652939730832071638320427008036635262, 297050208340805013831260\
        2374960019081392748289326593; 4503595343937026, -21913044651060039892059593844164139886587\
        3109229718172211103812778749824, 2652939730832071638320427008036635262, 1099509807875, -41\
        223958205154366272211879702167169; -168853493800238326824791359560360165120, 4551649524812\
        7577578242040402399954317519420133103899738561542662387485774006185985, 297050208340805013\
        8312602374960019081392748289326593, -41223958205154366272211879702167169, 1545611641159951\
        313502197504631248063814130117306174472193]",
        0.75,
        0.5,
        None,
        "[18446744067267035138, 565391060729082982033865174083128142388429570004245441324239320829\
        34185985, 170114898096399279417298445707960614911, 4503595343937026, -16885349380023832682\
        4791359560360165120; 565391060729082982033865174083128142388429570004245441324239320829341\
        85985, 29771314147148057875385318699784597226112097555488965069370283860096381212452841050\
        93374825634933067052873333427082763646866514280093507586, 88169809580249451485194812782874\
        6711787442655332472644088192452876332544, -21913044651060039892059593844164139886587310922\
        9718172211103812778749824, 455164952481275775782420404023999543175194201331038997385615426\
        62387485774006185985; 170114898096399279417298445707960614911, 881698095802494514851948127\
        828746711787442655332472644088192452876332544, 2695336505222494990717785746777287594753720\
        1556925739408709862554626, 2652939730832071638320427008036635262, 297050208340805013831260\
        2374960019081392748289326593; 4503595343937026, -21913044651060039892059593844164139886587\
        3109229718172211103812778749824, 2652939730832071638320427008036635262, 1099509807875, -41\
        223958205154366272211879702167169; -168853493800238326824791359560360165120, 4551649524812\
        7577578242040402399954317519420133103899738561542662387485774006185985, 297050208340805013\
        8312602374960019081392748289326593, -41223958205154366272211879702167169, 1545611641159951\
        313502197504631248063814130117306174472193]",
    );
}

#[test]
fn lll_reduce_gram_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        verify_lll_reduce_gram_of_basis(&a, lll_params_for_index(i));
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        verify_lll_reduce_gram_of_basis(&(a * b), lll_params_for_index(i));
        i += 1;
    });

    // Large elements.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 512);
    config.insert("mean_dimension_n", 6);
    integer_matrix_gen_var_7().test_properties_with_config(&config, |a| {
        verify_lll_reduce_gram_of_basis(&a, lll_params_for_index(i));
        i += 1;
    });
}
