/*
    Copyright (C) 2010 Fredrik Johansson
    Copyright (C) 2016 William Hart
    Copyright (C) 2026 Fredrik Johansson

    This file is part of FLINT.

    FLINT is free software: you can redistribute it and/or modify it under
    the terms of the GNU Lesser General Public License (LGPL) as published
    by the Free Software Foundation; either version 3 of the License, or
    (at your option) any later version.  See <https://www.gnu.org/licenses/>.
*/

/*
    Copies of _fmpz_factor_smooth (fmpz_factor/factor_smooth.c), fmpz_factor_no_trial
    (fmpz_factor/factor_no_trial.c), and fmpz_factor (fmpz_factor/factor.c), FLINT 3.7.0-dev, as
    oracle__fmpz_factor_smooth, oracle_fmpz_factor_no_trial, and oracle_fmpz_factor, with three
    changes:

    1. When the cofactor left by trial division is a perfect power, _fmpz_factor_smooth factors
       the root recursively and then reports success whatever the recursive call returned, so
       fmpz_factor can return a composite factor: for n = 10007 (p q)^2 with p and q primes of
       about 60 bits, it returns 10007 (p q)^2. The copy returns the recursive call's result, so
       that the root's remaining cofactor (raised to the power) is the last entry of an incomplete
       factorization, as fmpz_factor_no_trial expects. See
       pending-bug-reports/flint-factor-smooth-perfect-power-composite.md.

    2. fmpz_factor_ecm on a one-limb n calls n_factor_ecm, whose curve selection is wrong for
       n >= 2^63 (see factor_ecm_fixed.c); the copy calls oracle_n_factor_ecm instead.

    3. n_ll_factor_ecm is replaced by oracle_n_ll_factor_ecm (see ll_factor_ecm_fixed.c).

    In addition, mpn_divexact_1 and flint_mpn_divisible_1_odd are replaced by local versions,
    since the oracle does not link GMP.

    Malachite's natural_factor_smooth, natural_factor_no_trial, and Factor for Natural agree with
    the corrected versions.
*/

#include <flint/fmpz.h>
#include <flint/fmpz_factor.h>
#include <flint/mpn_extras.h>
#include <flint/qsieve.h>
#include <flint/ulong_extras.h>

#include "oracle.h"

/* The oracle does not link GMP, so mpn_divexact_1 and flint_mpn_divisible_1_odd (which calls
   mpz_divisible_ui_p) are replaced by these schoolbook versions. */
static void
local_divexact_1(nn_ptr x, slong n, ulong d)
{
    unsigned __int128 r = 0;
    for (slong i = n - 1; i >= 0; i--)
    {
        unsigned __int128 t = (r << 64) | x[i];
        x[i] = (ulong) (t / d);
        r = t % d;
    }
}

static int
local_divisible_1(nn_srcptr x, slong n, ulong d)
{
    unsigned __int128 r = 0;
    for (slong i = n - 1; i >= 0; i--)
    {
        r = ((r << 64) | x[i]) % d;
    }
    return r == 0;
}

static slong trial_cutoff[15] = {4, 4, 4, 6, 11, 18, 31, 54, 97, 172, 309, 564, 1028, 1900, 3512};

static slong ecm_tuning[][3] =
{
    {0, 0, 0}, {2, 1, 1}, {4, 3, 1}, {6, 5, 1}, {8, 7, 1},
    {10, 9, 2}, {12, 11, 2}, {14, 13, 2}, {16, 15, 2}, {18, 17, 2},
    {20, 19, 5}, {22, 25, 8}, {24, 32, 10}, {26, 47, 11}, {28, 67, 13},
    {30, 102, 13}, {32, 126, 13}, {34, 207, 15}, {36, 293, 16}, {38, 415, 17},
    {40, 610, 18}, {42, 920, 18}, {44, 1270, 20}, {46, 1800, 20}, {48, 2650, 20},
    {50, 3850, 21}, {52, 5300, 22}, {54, 8500, 22}, {56, 10000, 26}, {58, 12000, 33},
    {60, 14000, 42}, {62, 15000, 57}, {64, 16500, 72}, {66, 18000, 87}, {68, 22000, 102},
    {70, 26000, 117}, {72, 30000, 131}, {74, 40000, 146}, {76, 50000, 161}, {78, 60000, 175},
    {80, 70000, 190}, {82, 80000, 205}, {84, 100000, 220}, {86, 140000, 240}, {88, 190000, 255},
    {90, 240000, 291}, {92, 280000, 318}, {94, 320000, 345}, {96, 370000, 372}, {98, 420000, 400},
    {100, 470000, 430}
};

/* fmpz_factor_ecm, with one-limb n going to oracle_n_factor_ecm */
static int
fixed_fmpz_factor_ecm(fmpz_t f, ulong curves, ulong B1, ulong B2, flint_rand_t state,
                      const fmpz_t n)
{
    if (fmpz_size(n) == 1)
    {
        ulong g = 0;
        int ret = oracle_n_factor_ecm(&g, curves, B1, B2, state, fmpz_get_ui(n));
        fmpz_set_ui(f, g);
        return ret;
    }
    return fmpz_factor_ecm(f, curves, B1, B2, state, n);
}

static int _is_prime(const fmpz_t n, int proved)
{
    if (proved)
        return fmpz_is_prime(n);
    else
        return fmpz_is_probabprime(n);
}

static void remove_found_factors(fmpz_factor_t factor, fmpz_t n, fmpz_t f)
{
    slong i;
    fmpz_factor_t fac;

    fmpz_tdiv_q(n, n, f);

    fmpz_factor_init(fac);
    oracle_fmpz_factor_no_trial(fac, f);

    for (i = 0; i < fac->num; i++)
        fac->exp[i] += fmpz_remove(n, n, fac->p + i);

    _fmpz_factor_concat(factor, fac, 1);

    fmpz_factor_clear(fac);
}

static slong
_fmpz_factor_qsieve_bound(slong bits)
{
    return FLINT_MAX(bits/3 - 17, 2);
}

int oracle__fmpz_factor_smooth(fmpz_factor_t factor, const fmpz_t n,
                               slong bits, int proved, int adaptive)
{
    ulong exp;
    ulong p;
    mpz_ptr xsrc;
    nn_ptr xd;
    slong xsize;
    slong found;
    slong trial_stop;
    slong * idx;
    slong i, b, bits2, istride;
    const ulong * primes;
    int ret = 0;

    TMP_INIT;

    if (!COEFF_IS_MPZ(*n))
    {
        fmpz_factor_si(factor, *n);
        return 1;
    }

    _fmpz_factor_set_length(factor, 0);

    xsrc = COEFF_TO_PTR(*n);
    if (xsrc->_mp_size < 0)
    {
        xsize = -(xsrc->_mp_size);
        factor->sign = -1;
    }
    else
    {
        xsize = xsrc->_mp_size;
        factor->sign = 1;
    }

    if (xsize == 1)
    {
        _fmpz_factor_extend_factor_ui(factor, xsrc->_mp_d[0]);
        return 1;
    }

    TMP_START;
    xd = TMP_ALLOC(xsize * sizeof(ulong));
    flint_mpn_copyi(xd, xsrc->_mp_d, xsize);

    xsize = flint_mpn_remove_2exp(xd, xsize, &exp);
    if (exp != 0)
        _fmpz_factor_append_ui(factor, UWORD(2), exp);

    if (bits <= 0)
    {
        flint_throw(FLINT_ERROR, "(fmpz_factor_smooth) Number of bits must be at least 1\n");
    }

    if (bits <= 15)
       trial_stop = trial_cutoff[bits - 1];
    else
       trial_stop = 3512;

    b = fmpz_sizeinbase(n, 2) - exp;
    idx = (slong *) flint_malloc((5 + b/4)*sizeof(slong));

    found = flint_mpn_factor_trial_tree(idx, xd, xsize, trial_stop);

    if (found)
    {
        primes = n_primes_arr_readonly(trial_stop);

        for (i = 0; i < found; i++)
        {
            p = primes[idx[i]];

            if (p == 2)
                continue;

            exp = 1;
            local_divexact_1(xd, xsize, p);
            xsize -= (xd[xsize - 1] == 0);

            if (local_divisible_1(xd, xsize, p))
            {
                local_divexact_1(xd, xsize, p);
                xsize -= (xd[xsize - 1] == 0);
                exp = 2;
            }

            if (exp == 2 && local_divisible_1(xd, xsize, p))
            {
                local_divexact_1(xd, xsize, p);
                xsize -= (xd[xsize - 1] == 0);
                xsize = flint_mpn_remove_power_ascending(xd, xsize, &p, 1, &exp);
                exp += 3;
            }

            _fmpz_factor_append_ui(factor, p, exp);
        }
    }

    if (xsize == 1)
    {
        if (xd[0] != 1)
            _fmpz_factor_extend_factor_ui(factor, xd[0]);

        ret = 1;
    }
    else
    {
        fmpz_t n2, f;

        fmpz_init(n2);

        fmpz_set_ui_array(n2, xd, xsize);

        if (adaptive)
            bits = FLINT_MIN(bits, _fmpz_factor_qsieve_bound(fmpz_bits(n2)));

        if (proved != -1 && _is_prime(n2, proved))
        {
            _fmpz_factor_append(factor, n2, 1);
            ret = 1;
        }
        else
        {
            fmpz_t root;

            fmpz_init(root);

            exp = fmpz_is_perfect_power(root, n2);

            if (exp != 0)
            {
                fmpz_factor_t fac;

                fmpz_factor_init(fac);

                ret = oracle__fmpz_factor_smooth(fac, root, bits, proved, adaptive);
                fmpz_set_ui(n2, 1);

                _fmpz_factor_concat(factor, fac, exp);

                fmpz_factor_clear(fac);

                /* change 1: keep the recursive call's result */
                if (ret != 1)
                    ret = 2;
            }
            else if (bits >= 16)
            {
                int found;
                flint_rand_t state;

                fmpz_init(f);
                flint_rand_init(state);

                bits = FLINT_MIN(bits, 100);
                bits2 = (bits + 1)/2;

                istride = 3;
                for (i = 9 + (bits2 % 3); i <= bits2; i += istride)
                {
                    found = fixed_fmpz_factor_ecm(f, ecm_tuning[i][2],
                            ecm_tuning[i][1], ecm_tuning[i][1]*100, state, n2);

                    if (found != 0)
                    {
                        remove_found_factors(factor, n2, f);

                        if (fmpz_is_one(n2))
                        {
                            ret = 1;

                            break;
                        }

                        if (fmpz_sizeinbase(n2, 2) < (ulong) bits)
                        {
                            oracle_fmpz_factor_no_trial(factor, n2);

                            ret = 1;

                            break;
                        }

                        if (_is_prime(n2, proved))
                        {
                            _fmpz_factor_append(factor, n2, 1);

                            ret = 1;

                            break;
                        }

                        if (adaptive)
                        {
                            bits = FLINT_MIN(bits,
                                     _fmpz_factor_qsieve_bound(fmpz_bits(n2)));
                            bits2 = (bits + 1)/2;
                        }

                        i -= istride;
                    }
                }

                flint_rand_clear(state);
                fmpz_clear(f);
            }

            fmpz_clear(root);
        }

        if (ret == 2)
           ret = 0; /* change 1: the root's cofactor is already in the list */
        else if (ret != 1 && !fmpz_is_one(n2))
           _fmpz_factor_append(factor, n2, 1);
        else
           ret = 1;

        fmpz_clear(n2);
    }

    flint_free(idx);

    TMP_END;
    return ret;
}

void
oracle_fmpz_factor_no_trial(fmpz_factor_t factor, const fmpz_t n)
{
    int exp, i;
    fmpz_t root;

    if (fmpz_is_prime(n))
    {
        _fmpz_factor_append(factor, n, 1);
        return;
    }

    fmpz_init(root);

    exp = fmpz_is_perfect_power(root, n);

    if (exp != 0)
    {
        fmpz_factor_t fac;

        fmpz_factor_init(fac);
        oracle_fmpz_factor_no_trial(fac, root);
        _fmpz_factor_concat(factor, fac, exp);
        fmpz_factor_clear(fac);
    }
    else
    {
        fmpz_factor_t fac, fac2, fac3;
        slong bits = fmpz_sizeinbase(n, 2);
        int done;

        fmpz_factor_init(fac3);

        done = oracle__fmpz_factor_smooth(fac3, n, FLINT_MAX(bits/3 - 17, 2), 1, 1);

        if (!done)
        {
            fmpz_t n2;
            slong exp2;

            fmpz_init(n2);

            fmpz_set(n2, fac3->p + fac3->num - 1);
            exp = fac3->exp[fac3->num - 1];
            fac3->exp[fac3->num - 1] = 0;
            fac3->num--;

            fmpz_factor_init(fac);

            exp2 = fmpz_is_perfect_power(root, n2);

            if (exp2)
            {
                _fmpz_factor_append(fac, root, exp2);
            }
            else
            {
                slong bits = fmpz_bits(n2);

                if (bits <= 2 * FLINT_BITS)
                {
                    ulong nhi, nlo, rfac[2];
                    ulong rho_iters;
                    int found;

                    if (bits <= 72)
                        rho_iters = 2048;
                    else
                        rho_iters = 8192;

                    fmpz_get_uiui(&nhi, &nlo, n2);

                    found = n_ll_factor_rho(rfac, nhi, nlo, 1, rho_iters);

                    if (!found && bits >= 118)
                    {
                        flint_rand_t state;
                        flint_rand_init(state);
                        /* change 3 */
                        found = oracle_n_ll_factor_ecm(rfac, nhi, nlo, 4,
                                                       1000, 100000, state);
                        flint_rand_clear(state);
                    }

                    if (found)
                    {
                        fmpz_t t, f, g;
                        ulong expf;

                        fmpz_init(t);
                        fmpz_init(f);
                        fmpz_init(g);
                        fmpz_set_uiui(f, rfac[1], rfac[0]);
                        expf = fmpz_remove(t, n2, f);
                        FLINT_ASSERT(expf >= 1);

                        fmpz_gcd(g, f, t);

                        if (fmpz_is_one(g))
                        {
                            _fmpz_factor_append(fac, f, expf);
                            if (!fmpz_is_one(t))
                                _fmpz_factor_append(fac, t, 1);
                            found = 1;
                        }
                        else
                            found = 0;

                        fmpz_clear(g);
                        fmpz_clear(t);
                        fmpz_clear(f);

                        if (found)
                            goto factored;
                    }
                }

                if (bits <= 72)
                {
                    slong squfof_iters;
                    ulong nhi, nlo, f1 = 0;

                    if (bits <= 69)
                        squfof_iters = 50000;
                    else
                        squfof_iters = 150000;

                    fmpz_get_uiui(&nhi, &nlo, n2);

                    f1 = n_ll_factor_SQUFOF(nhi, nlo, squfof_iters);

                    if (f1 == 0)
                    {
                        qsieve_factor(fac, n2);
                    }
                    else
                    {
                        fmpz_t t, f, g;
                        ulong expf;
                        fmpz_init(t);
                        fmpz_init(g);
                        fmpz_init_set_ui(f, f1);
                        expf = fmpz_remove(t, n2, f);
                        FLINT_ASSERT(expf >= 1);

                        fmpz_gcd(g, f, t);

                        if (fmpz_is_one(g))
                        {
                            _fmpz_factor_append(fac, f, expf);
                            _fmpz_factor_append(fac, t, 1);
                        }
                        else
                            qsieve_factor(fac, n2);

                        fmpz_clear(g);
                        fmpz_clear(t);
                        fmpz_clear(f);
                    }
                }
                else
                {
                    qsieve_factor(fac, n2);
                }

factored: ;
            }

            for (i = 0; i < fac->num; i++)
            {
                fmpz_factor_init(fac2);
                oracle_fmpz_factor_no_trial(fac2, fac->p + i);
                _fmpz_factor_concat(fac3, fac2, exp*fac->exp[i]);
                fmpz_factor_clear(fac2);
            }

            fmpz_factor_clear(fac);

            fmpz_clear(n2);
        }

        _fmpz_factor_concat(factor, fac3, 1);

        fmpz_factor_clear(fac3);
    }

    fmpz_clear(root);
}

void
oracle_fmpz_factor(fmpz_factor_t factor, const fmpz_t n)
{
    ulong exp;
    ulong p;
    mpz_ptr xsrc;
    nn_ptr xd;
    slong xsize;
    slong found;
    slong trial_start, trial_stop;
    TMP_INIT;

    if (!COEFF_IS_MPZ(*n))
    {
        fmpz_factor_si(factor, *n);
        return;
    }

    _fmpz_factor_set_length(factor, 0);

    xsrc = COEFF_TO_PTR(*n);
    if (xsrc->_mp_size < 0)
    {
        xsize = -(xsrc->_mp_size);
        factor->sign = -1;
    }
    else
    {
        xsize = xsrc->_mp_size;
        factor->sign = 1;
    }

    if (xsize == 1)
    {
        _fmpz_factor_extend_factor_ui(factor, xsrc->_mp_d[0]);
        return;
    }

    TMP_START;
    xd = TMP_ALLOC(xsize * sizeof(ulong));
    flint_mpn_copyi(xd, xsrc->_mp_d, xsize);

    xsize = flint_mpn_remove_2exp(xd, xsize, &exp);
    if (exp != 0)
        _fmpz_factor_append_ui(factor, UWORD(2), exp);

    trial_start = 1;
    trial_stop = 1000;

    while (xsize > 1)
    {
        found = flint_mpn_factor_trial(xd, xsize, trial_start, trial_stop);

        if (found)
        {
            p = n_primes_arr_readonly(found+1)[found];
            exp = 1;
            local_divexact_1(xd, xsize, p);
            xsize -= (xd[xsize - 1] == 0);

            if (local_divisible_1(xd, xsize, p))
            {
                local_divexact_1(xd, xsize, p);
                xsize -= (xd[xsize - 1] == 0);
                exp = 2;
            }

            if (exp == 2 && local_divisible_1(xd, xsize, p))
            {
                local_divexact_1(xd, xsize, p);
                xsize -= (xd[xsize - 1] == 0);
                xsize = flint_mpn_remove_power_ascending(xd, xsize, &p, 1, &exp);
                exp += 3;
            }

            _fmpz_factor_append_ui(factor, p, exp);

            trial_start = found + 1;
            trial_stop = trial_start + 1000;
            continue;
        }
        else
        {
            fmpz_t n2;

            fmpz_init(n2);

            fmpz_set_ui_array(n2, xd, xsize);

            oracle_fmpz_factor_no_trial(factor, n2);

            fmpz_clear(n2);

            goto cleanup;
        }
    }

    if (xd[0] != 1)
        _fmpz_factor_extend_factor_ui(factor, xd[0]);

cleanup:

    TMP_END;
    return;
}
