// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    adjugate::register(runner);
    can_solve_multi_mod::register(runner);
    certify_lu_mod_p::register(runner);
    characteristic_polynomial::register(runner);
    cofactor::register(runner);
    determinant::register(runner);
    determinant_bound::register(runner);
    determinant_divisor::register(runner);
    determinant_sign::register(runner);
    elementary_divisors::register(runner);
    fraction_free_lu_decomposition::register(runner);
    gram::register(runner);
    hermite_normal_form::register(runner);
    hermite_normal_form_and_transform::register(runner);
    inverse::register(runner);
    is_in_hermite_normal_form::register(runner);
    is_in_reduced_row_echelon_form_with_rank::register(runner);
    is_in_smith_normal_form::register(runner);
    is_lll_reduced::register(runner);
    is_lll_reduced_gram::register(runner);
    is_lll_reduced_d::register(runner);
    is_lll_reduced_mpf::register(runner);
    is_lll_reduced_with_removal::register(runner);
    lll_reduce::register(runner);
    lll_reduce_and_transform::register(runner);
    lll_reduce_gram::register(runner);
    lll_reduce_gram_and_transform::register(runner);
    lll_reduce_gram_with_removal::register(runner);
    lll_reduce_gram_with_removal_and_transform::register(runner);
    lll_reduce_l2::register(runner);
    lll_reduce_l2_gram::register(runner);
    lll_reduce_l2_mpf::register(runner);
    lll_reduce_l2_mpf_gram::register(runner);
    lll_reduce_original::register(runner);
    lll_reduce_storjohann::register(runner);
    lll_reduce_storjohann_ulll::register(runner);
    lll_reduce_ulll::register(runner);
    lll_reduce_with_removal::register(runner);
    lll_reduce_with_removal_and_transform::register(runner);
    minimal_polynomial::register(runner);
    minor::register(runner);
    nullspace::register(runner);
    permanent::register(runner);
    rank::register(runner);
    reduced_row_echelon_form::register(runner);
    similarity_transform::register(runner);
    smith_normal_form::register(runner);
    smith_normal_form_and_transforms::register(runner);
    solve::register(runner);
    solve_bounds::register(runner);
    solve_dixon::register(runner);
    solve_multi_mod::register(runner);
    solve_p_adic::register(runner);
    submatrix_determinant_bound::register(runner);
    trace::register(runner);
}

mod adjugate;
mod can_solve_multi_mod;
mod certify_lu_mod_p;
mod characteristic_polynomial;
mod cofactor;
mod determinant;
mod determinant_bound;
mod determinant_divisor;
mod determinant_sign;
mod elementary_divisors;
mod fraction_free_lu_decomposition;
mod gram;
mod hermite_normal_form;
mod hermite_normal_form_and_transform;
mod inverse;
mod is_in_hermite_normal_form;
mod is_in_reduced_row_echelon_form_with_rank;
mod is_in_smith_normal_form;
mod is_lll_reduced;
mod is_lll_reduced_d;
mod is_lll_reduced_gram;
mod is_lll_reduced_mpf;
mod is_lll_reduced_with_removal;
mod lll_reduce;
mod lll_reduce_and_transform;
mod lll_reduce_gram;
mod lll_reduce_gram_and_transform;
mod lll_reduce_gram_with_removal;
mod lll_reduce_gram_with_removal_and_transform;
mod lll_reduce_l2;
mod lll_reduce_l2_gram;
mod lll_reduce_l2_mpf;
mod lll_reduce_l2_mpf_gram;
mod lll_reduce_original;
mod lll_reduce_storjohann;
mod lll_reduce_storjohann_ulll;
mod lll_reduce_ulll;
mod lll_reduce_with_removal;
mod lll_reduce_with_removal_and_transform;
mod minimal_polynomial;
mod minor;
mod nullspace;
mod permanent;
mod rank;
mod reduced_row_echelon_form;
mod similarity_transform;
mod smith_normal_form;
mod smith_normal_form_and_transforms;
mod solve;
mod solve_bounds;
mod solve_dixon;
mod solve_multi_mod;
mod solve_p_adic;
mod submatrix_determinant_bound;
mod trace;
