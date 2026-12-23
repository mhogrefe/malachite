// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Determinant, Gram, IsLllReducedGramWithRemoval, IsLllReducedWithRemoval,
    LllReduceGramWithRemoval, LllReduceGramWithRemovalAndTransform, LllReduceGramWithRemovalAssign,
    Rank,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{
    integer_matrix_gen, integer_matrix_gen_var_6, integer_matrix_pair_gen_var_4,
};
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_removal_bound_for_index,
};

// Checks what lll_reduce_gram_with_removal promises for the Gram matrix `g`, and returns the
// result, the transformation matrix, and the number of vectors kept.
fn verify_lll_reduce_gram_with_removal(
    g: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
) -> (IntegerMatrix, IntegerMatrix, u64) {
    let (h, u, newd) = g.lll_reduce_gram_with_removal_and_transform(params, bound);
    assert!(h.is_valid());
    // The forms by value, by reference, and in place agree.
    assert_eq!(
        g.lll_reduce_gram_with_removal(params, bound),
        (h.clone(), newd)
    );
    assert_eq!(
        g.clone().lll_reduce_gram_with_removal(params, bound),
        (h.clone(), newd)
    );
    let mut c = g.clone();
    assert_eq!(c.lll_reduce_gram_with_removal_assign(params, bound), newd);
    assert_eq!(c, h);
    assert_eq!(
        g.clone()
            .lll_reduce_gram_with_removal_and_transform(params, bound),
        (h.clone(), u.clone(), newd)
    );
    let det = (&u).determinant();
    assert!(det == 1u32 || det == -1i32);
    assert_eq!((&u * g) * u.transpose(), h);
    assert!(h.is_lll_reduced_gram_with_removal(params, bound, newd));
    // With a bound of 0, every vector after the zero vectors is removed.
    if *bound == 0u32 {
        assert_eq!(newd, g.height() - g.rank());
    }
    (h, u, newd)
}

// Checks what lll_reduce_gram_with_removal promises for the Gram matrix of the rows of `a`: the
// result is also the Gram matrix of a basis of the lattice that they generate that is reduced with
// removal.
fn verify_lll_reduce_gram_with_removal_of_basis(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
) {
    let (h, u, newd) = verify_lll_reduce_gram_with_removal(&a.gram(), params, bound);
    let b = &u * a;
    assert_eq!((&b).gram(), h);
    assert!(b.is_lll_reduced_with_removal(params, bound, newd));
}

#[test]
fn test_lll_reduce_gram_with_removal() {
    let test = |s, delta, eta, bound, out| {
        let g = IntegerMatrix::from_str(s).unwrap();
        let bound = Natural::from_str(bound).unwrap();
        let (h, _, newd) =
            verify_lll_reduce_gram_with_removal(&g, LllParams::new(delta, eta), &bound);
        assert_eq!(format!("({h}, {newd})"), out);
    };
    // the double-precision result is reduced with removal
    test("[1, 0; 0, 0]", 0.999, 0.999, "1", "([0, 0; 0, 1], 2)");
    // - the double-precision result is not reduced
    // - the vectors are linearly dependent, so the multiprecision strategy gives up
    // - the reduction is finished exactly, using the Hermite normal form
    test(
        "[118746888164917490690091415355605, -1246530748769007858876729992003035143407714104384753\
        5014795, -10613050974115879510178056167586239; -124653074876900785887672999200303514340771\
        41043847535014795, 13085302121505939565162750715388728813802583241192063213942154104109835\
        74911771769850, 1114091879116444030100079936736003649011411450244762741437347; -1061305097\
        4115879510178056167586239, 1114091879116444030100079936736003649011411450244762741437347, \
        948545706922022589614236567353153457]",
        0.999,
        0.999,
        "1",
        "([0, 0, 0; 0, 1, 0; 0, 0, 1], 3)",
    );
    // the multiprecision result is reduced with removal
    test(
        "[131841863762708237673020360346014876405866907832609326099851714478, -1258012327526472810\
        14772704014275552540003435365440055178130264592609261433232211, 78484284285668882344641698\
        32610639647694014199858480255450626; -1258012327526472810147727040142755525400034353654400\
        55178130264592609261433232211, 92737504972614023266706897831550829197465610710635746301652\
        6271523505367387664058258089623842433707039505197063106208937689523027775656953, -66486603\
        294612641427769458254182251779806233450178536929793840770189528039167; 7848428428566888234\
        464169832610639647694014199858480255450626, -664866032946126414277694582541822517798062334\
        50178536929793840770189528039167, 46720993651304857056567077949264915859869059612606184269\
        9]",
        0.99,
        0.51,
        "41538374868278621028243970633760768",
        "([9761576764931064057714839023919369489069, 685554672461829519576240528348037463691, -248\
        6202105196351081473552452256293673756; 685554672461829519576240528348037463691, 5146766567\
        3609590554861607884488731795083, 8390465187541150766095104388009211785473; -24862021051963\
        51081473552452256293673756, 8390465187541150766095104388009211785473, 13100743266217059709\
        792805507307106216306951961605936819391716918833708239386634945027931356904914782106109162\
        062598030691164453876937701], 0)",
    );
    test("[2]", 0.99, 0.51, "0", "([2], 0)");
    test("[3, 0; 0, 2]", 0.99, 0.51, "1", "([3, 0; 0, 2], 0)");
    test(
        "[3, 1, 14; 1, 5, 9; 14, 9, 70]",
        0.99,
        0.51,
        "1",
        "([1, 0, 0; 0, 2, 1; 0, 1, 5], 1)",
    );
}

#[test]
fn lll_reduce_gram_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let bound = lll_removal_bound_for_index(i, &a);
        verify_lll_reduce_gram_with_removal_of_basis(&a, lll_params_for_index(i), &bound);
        i += 1;
    });

    integer_matrix_pair_gen_var_4().test_properties(|(a, b)| {
        let a = a * b;
        let bound = lll_removal_bound_for_index(i, &a);
        verify_lll_reduce_gram_with_removal_of_basis(&a, lll_params_for_index(i), &bound);
        i += 1;
    });

    integer_matrix_gen_var_6().test_properties(|a| {
        let p = lll_params_for_index(i);
        verify_lll_reduce_gram_with_removal_of_basis(&a, p, &Natural::ZERO);
        i += 1;
    });
}
