/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
    Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Oracles for Malachite's LLL reduction of `IntegerMatrix`es.

    Every line contains `LllParams::new(D, E)`, the parameters delta and eta, which are read with
    strtod; Rust prints an f64 so that it reads back exactly. The input matrix A starts the line,
    after an optional `(&` or `a := `, and the result follows the last ` = `.

    The `fmpz_mat_lll_original` mode reads `a := A; a.lll_reduce_original_assign(...); a = B` and
    requires B to equal the result of `fmpz_mat_lll_original` with delta and eta converted exactly
    to rationals.

    The `fmpz_mat_lll_storjohann` mode reads
    `a := A; a.lll_reduce_storjohann_assign(...); a = B` and compares B with the result of
    `fmpz_mat_lll_storjohann` in the same way. FLINT computes Storjohann's modulus in double
    precision and fails when the Gram determinants do not fit in a double, so such lines are
    skipped, and counted.

    The `fmpz_lll_storjohann_ulll` mode reads
    `a := A; a.lll_reduce_storjohann_ulll_assign(LllParams::new(D, E), S); a = B` and compares B
    with the result of `fmpz_lll_storjohann_ulll` with truncation size S, for a basis. It reduces
    with `fmpz_mat_lll_storjohann`, both the truncated matrices and the final one, so a line is
    skipped, and counted, unless every matrix that it passes to that function is feasible in the
    sense above; to find out, the loop of `fmpz_lll_storjohann_ulll` is first replayed on a copy.

    The `fmpz_lll` mode reads lines ending in `= B`, and the `fmpz_lll_transform` mode lines ending
    in `= (B, U)`. A reduced basis is not unique, so B is checked rather than compared: it must have
    the shape of A, begin with as many zero rows as A has rows beyond its rank, have the Hermite
    normal form of A (so that its rows generate the same lattice), and be reduced according to
    `fmpz_lll_is_reduced`. With a transform, U must be square with determinant 1 or -1, and UA must
    equal B.

    The `fmpz_lll_is_reduced` mode reads `A.is_lll_reduced(...) = b` and recomputes b with
    `fmpz_lll_is_reduced`, for a basis, which ignores leading zero rows.

    The `fmpz_lll_is_reduced_d` mode reads `A.is_lll_reduced_d(...) = b`, the answer of Malachite's
    floating-point certificate, which may be false for a reduced basis but must never be true for
    one that is not. After stripping leading zero rows, b = true is checked against the exact
    `fmpz_mat_is_reduced`, and b is compared with FLINT's certificate `fmpz_lll_is_reduced_d`. The
    two certificates round differently, so they are not required to agree; the counts of agreement
    and disagreement are printed.

    The `fmpz_lll_is_reduced_mpfr` mode reads `A.is_lll_reduced_mpf(LllParams::new(..), prec) = b`,
    the answer of Malachite's multiprecision certificate with `prec` bits, and checks it in the same
    way against `fmpz_mat_is_reduced`, comparing it with FLINT's `fmpz_lll_is_reduced_mpfr` at the
    same precision.

    The `fmpz_lll_with_removal` mode reads
    `(&A).lll_reduce_with_removal(LllParams::new(D, E), &G) = (B, n)`, and the
    `fmpz_lll_with_removal_transform` mode `... = (B, U, n)`. B is checked as in the `fmpz_lll`
    mode, except that only its first n rows need to be reduced: after its leading zero rows are
    stripped, and n reduced by their number, FLINT's exact `fmpz_mat_is_reduced_with_removal` must
    accept it with bound G. Malachite's contract is stronger than that test (the removed rows'
    squared Gram–Schmidt lengths must exceed G, not merely reach it, and n must be as small as
    possible), so it implies it. When the rows of A are linearly independent, A is also reduced by
    `fmpz_lll_with_removal`, whose number of rows kept is compared with n; FLINT keeps a row unless
    half its squared Gram–Schmidt length exceeds G, so its count is usually at least n, and the
    counts are printed. FLINT's reduction is skipped for dependent rows, on which its multiprecision
    strategy does not terminate, and for a matrix with no rows, on which FLINT's LLL functions crash
    (they read the first row before checking the number of rows).

    The `fmpz_mat_is_reduced_with_removal` mode reads
    `A.is_lll_reduced_with_removal(LllParams::new(D, E), &G, n) = b`. If b is true, then after
    stripping the leading zero rows of A, and reducing n by their number, FLINT's
    `fmpz_mat_is_reduced_with_removal` must also be true; the converse need not hold, since
    FLINT accepts a squared length equal to G and does not require n to be as small as possible.
    The counts of agreement and disagreement are printed. FLINT's test may not terminate when the
    rows after the leading zero rows are linearly dependent: with a bound of 0, a removed row of
    Gram–Schmidt length 0 passes its check, the division by that length for the next row fails, and
    the answer stays unknown while the precision is doubled forever. Lines with dependent rows are
    therefore not passed to it; b must then be false, since a dependent row can be neither kept nor
    removed, and they are counted as skipped.

    Matrices are read by fmpz_mat_init_set_str_malachite in util.c. Any other nonempty line is an
    error, and so is an input with no lines at all.
*/

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpq.h>
#include <flint/fmpz.h>
#include <flint/fmpz_lll.h>
#include <flint/fmpz_mat.h>

#include "oracle.h"

enum
{
    KIND_ORIGINAL,
    KIND_STORJOHANN,
    KIND_STORJOHANN_ULLL,
    KIND_REDUCE,
    KIND_TRANSFORM,
    KIND_IS_REDUCED,
    KIND_IS_REDUCED_D,
    KIND_IS_REDUCED_MPF,
    KIND_WITH_REMOVAL,
    KIND_WITH_REMOVAL_TRANSFORM,
    KIND_IS_REDUCED_WITH_REMOVAL
};

static long checked;
static long skipped;
static long certified_by_both;
static long certified_by_malachite_only;
static long certified_by_flint_only;
static long certified_by_neither;
static long kept_fewer_than_flint;
static long kept_as_many_as_flint;
static long kept_more_than_flint;
static long flint_skipped;
static const char * current_name;
static int current_kind;

static int
error(const char * message, int line_number)
{
    flint_printf("error in %s test, line %d: %s\n", current_name, line_number, message);
    return 1;
}

/* The length of the matrix string at the start of `s`: `[]_{h,w}` or `[...]`. */
static size_t
matrix_length(const char * s)
{
    const char * end = strncmp(s, "[]_{", 4) == 0 ? strchr(s, '}') : strchr(s, ']');
    return end == NULL ? 0 : (size_t) (end - s + 1);
}

/* Sets `q` to the double `x` exactly. */
static void
fmpq_set_d_exact(fmpq_t q, double x)
{
    int e;
    double m = frexp(x, &e);
    /* x = m 2^e with 1/2 <= |m| < 1, so m 2^53 is an integer. */
    fmpz_t num, den;
    fmpz_init(num);
    fmpz_init(den);
    fmpz_set_d(num, ldexp(m, 53));
    fmpz_one(den);
    e -= 53;
    if (e >= 0)
    {
        fmpz_mul_2exp(num, num, e);
    }
    else
    {
        fmpz_mul_2exp(den, den, -e);
    }
    fmpq_set_fmpz_frac(q, num, den);
    fmpz_clear(num);
    fmpz_clear(den);
}

/*
    Whether FLINT's fmpz_mat_lll_storjohann can handle `a`: it computes its modulus from the Gram
    determinants in double precision, and fails if they do not fit in a double. This repeats its
    computation of the fraction-free Gram matrix and of the double-precision modulus.
*/
static int
storjohann_is_feasible(const fmpz_mat_t a)
{
    slong n = fmpz_mat_nrows(a), i, j, k;
    if (n == 0)
    {
        return 1;
    }
    fmpz_mat_t t;
    fmpz_mat_init(t, n, n);
    fmpz_mat_gram(t, a);
    for (i = 0; i < n - 1; i++)
    {
        for (j = i + 1; j < n; j++)
        {
            for (k = i + 1; k < n; k++)
            {
                fmpz_mul(fmpz_mat_entry(t, j, k), fmpz_mat_entry(t, j, k), fmpz_mat_entry(t, i, i));
                fmpz_submul(fmpz_mat_entry(t, j, k), fmpz_mat_entry(t, j, i), fmpz_mat_entry(t, i, k));
                if (i > 0)
                {
                    fmpz_divexact(fmpz_mat_entry(t, j, k), fmpz_mat_entry(t, j, k),
                                  fmpz_mat_entry(t, i - 1, i - 1));
                }
            }
            fmpz_zero(fmpz_mat_entry(t, j, i));
        }
    }
    fmpq_t max, gsn;
    fmpq_init(max);
    fmpq_init(gsn);
    fmpz_set(fmpq_numref(max), fmpz_mat_entry(t, 0, 0));
    fmpz_one(fmpq_denref(max));
    for (i = 1; i < n; i++)
    {
        fmpq_set_fmpz_frac(gsn, fmpz_mat_entry(t, i, i), fmpz_mat_entry(t, i - 1, i - 1));
        if (fmpq_cmp(gsn, max) > 0)
        {
            fmpq_set(max, gsn);
        }
    }
    fmpq_mul_si(max, max, n);
    double e = 2 * ceil(sqrt(n * fmpz_get_d(fmpq_numref(max)) / fmpz_get_d(fmpq_denref(max)))) + 1;
    fmpq_clear(max);
    fmpq_clear(gsn);
    fmpz_mat_clear(t);
    return isfinite(e);
}

/*
    Whether every matrix that `fmpz_lll_storjohann_ulll(a, new_size, fl)` passes to
    `fmpz_mat_lll_storjohann` is feasible, in the sense of `storjohann_is_feasible`. This replays
    the loop of `fmpz_lll_storjohann_ulll` for a basis on a copy of `a`, checking each matrix before
    reducing it.
*/
static int
storjohann_ulll_is_feasible(const fmpz_mat_t a, slong new_size, const fmpq_t delta,
                            const fmpq_t eta)
{
    slong r = fmpz_mat_nrows(a), c = fmpz_mat_ncols(a), i, j;
    int feasible = 1, full_prec, done = 0;
    fmpz_mat_t fm, big_td, trunc_data, u;
    fmpz_mat_init_set(fm, a);
    fmpz_mat_init(big_td, r, c + r);
    fmpz_mat_init(trunc_data, r, c);
    slong mbits = FLINT_ABS(fmpz_mat_max_bits(fm));
    slong prev_mbits = mbits;
    full_prec = mbits <= new_size;
    if (!full_prec)
    {
        fmpz_mat_scalar_tdiv_q_2exp(trunc_data, fm, (ulong) (mbits - new_size));
        for (i = 0; i < r; i++)
        {
            fmpz_one(fmpz_mat_entry(big_td, i, i));
            for (j = r; j < r + c; j++)
            {
                fmpz_set(fmpz_mat_entry(big_td, i, j), fmpz_mat_entry(trunc_data, i, j - r));
            }
        }
    }
    while (!done && feasible)
    {
        if (full_prec)
        {
            feasible = storjohann_is_feasible(fm);
            done = 1;
            continue;
        }
        if (!storjohann_is_feasible(big_td))
        {
            feasible = 0;
            continue;
        }
        fmpz_mat_lll_storjohann(big_td, delta, eta);
        fmpz_mat_window_init(u, big_td, 0, 0, r, r);
        int is_u_i = fmpz_mat_is_one(u);
        if (!is_u_i)
        {
            fmpz_mat_mul(fm, u, fm);
        }
        fmpz_mat_window_clear(u);
        mbits = FLINT_ABS(fmpz_mat_max_bits(fm));
        if (mbits - new_size > 0 && mbits <= prev_mbits - new_size / 4 && !is_u_i)
        {
            fmpz_mat_scalar_tdiv_q_2exp(trunc_data, fm, (ulong) (mbits - new_size));
            for (i = 0; i < r; i++)
            {
                for (j = 0; j < r; j++)
                {
                    if (i == j)
                    {
                        fmpz_one(fmpz_mat_entry(big_td, i, j));
                    }
                    else
                    {
                        fmpz_zero(fmpz_mat_entry(big_td, i, j));
                    }
                }
                for (j = r; j < r + c; j++)
                {
                    fmpz_set(fmpz_mat_entry(big_td, i, j), fmpz_mat_entry(trunc_data, i, j - r));
                }
            }
        }
        else
        {
            full_prec = 1;
        }
        prev_mbits = mbits;
    }
    fmpz_mat_clear(fm);
    fmpz_mat_clear(big_td);
    fmpz_mat_clear(trunc_data);
    return feasible;
}

/* The number of leading zero rows of `a`. */
static slong
leading_zero_rows(const fmpz_mat_t a)
{
    slong i, j;
    for (i = 0; i < fmpz_mat_nrows(a); i++)
    {
        for (j = 0; j < fmpz_mat_ncols(a); j++)
        {
            if (!fmpz_is_zero(fmpz_mat_entry(a, i, j)))
            {
                return i;
            }
        }
    }
    return fmpz_mat_nrows(a);
}

/* Checks that `b` is an LLL reduction of `a`: see the comment at the top. */
static int
check_reduction(const fmpz_mat_t a, const fmpz_mat_t b, double delta, double eta,
                int line_number)
{
    if (fmpz_mat_nrows(b) != fmpz_mat_nrows(a) || fmpz_mat_ncols(b) != fmpz_mat_ncols(a))
    {
        return error("the result has the wrong shape", line_number);
    }
    if (leading_zero_rows(b) != fmpz_mat_nrows(a) - fmpz_mat_rank(a))
    {
        return error("the result has the wrong number of leading zero rows", line_number);
    }
    int result = 0;
    fmpz_mat_t ha, hb;
    fmpz_mat_init(ha, fmpz_mat_nrows(a), fmpz_mat_ncols(a));
    fmpz_mat_init(hb, fmpz_mat_nrows(a), fmpz_mat_ncols(a));
    fmpz_mat_hnf(ha, a);
    fmpz_mat_hnf(hb, b);
    if (!fmpz_mat_equal(ha, hb))
    {
        result = error("the result generates a different lattice", line_number);
    }
    fmpz_mat_clear(ha);
    fmpz_mat_clear(hb);
    if (result == 0)
    {
        fmpz_lll_t fl;
        fmpz_lll_context_init(fl, delta, eta, Z_BASIS, APPROX);
        if (!fmpz_lll_is_reduced(b, fl, 128))
        {
            result = error("the result is not reduced", line_number);
        }
    }
    return result;
}

static int
check_transform(const fmpz_mat_t a, const fmpz_mat_t b, const fmpz_mat_t u, int line_number)
{
    slong m = fmpz_mat_nrows(a);
    if (fmpz_mat_nrows(u) != m || fmpz_mat_ncols(u) != m)
    {
        return error("the transform has the wrong shape", line_number);
    }
    int result = 0;
    fmpz_t det;
    fmpz_init(det);
    fmpz_mat_det(det, u);
    if (!fmpz_is_pm1(det))
    {
        result = error("the transform is not unimodular", line_number);
    }
    fmpz_clear(det);
    if (result == 0)
    {
        fmpz_mat_t ua;
        fmpz_mat_init(ua, m, fmpz_mat_ncols(a));
        fmpz_mat_mul(ua, u, a);
        if (!fmpz_mat_equal(ua, b))
        {
            result = error("UA is not the result", line_number);
        }
        fmpz_mat_clear(ua);
    }
    return result;
}

/*
    Checks that `b`, with `newd` rows kept, is an LLL reduction with removal of `a`, with bound
    `bound`: see the comment at the top. Also compares `newd` with the number of rows that
    fmpz_lll_with_removal keeps.
*/
static int
check_reduction_with_removal(const fmpz_mat_t a, const fmpz_mat_t b, double delta, double eta,
                             const fmpz_t bound, slong newd, int line_number)
{
    slong m = fmpz_mat_nrows(a);
    if (fmpz_mat_nrows(b) != m || fmpz_mat_ncols(b) != fmpz_mat_ncols(a))
    {
        return error("the result has the wrong shape", line_number);
    }
    slong rank = fmpz_mat_rank(a);
    slong zeros = leading_zero_rows(b);
    if (zeros != m - rank)
    {
        return error("the result has the wrong number of leading zero rows", line_number);
    }
    if (newd < zeros || newd > m)
    {
        return error("the number of rows kept is out of range", line_number);
    }
    int result = 0;
    fmpz_mat_t ha, hb;
    fmpz_mat_init(ha, m, fmpz_mat_ncols(a));
    fmpz_mat_init(hb, m, fmpz_mat_ncols(a));
    fmpz_mat_hnf(ha, a);
    fmpz_mat_hnf(hb, b);
    if (!fmpz_mat_equal(ha, hb))
    {
        result = error("the result generates a different lattice", line_number);
    }
    fmpz_mat_clear(ha);
    fmpz_mat_clear(hb);
    if (result == 0)
    {
        fmpz_mat_t stripped;
        _fmpz_mat_window_readonly_init_strip_initial_zero_rows(stripped, b);
        if (!fmpz_mat_is_reduced_with_removal(stripped, delta, eta, bound, newd - zeros))
        {
            result = error("FLINT's exact test rejects the result", line_number);
        }
        _fmpz_mat_window_readonly_clear(stripped);
    }
    if (result == 0)
    {
        if (rank == m && m != 0)
        {
            fmpz_lll_t fl;
            fmpz_lll_context_init(fl, delta, eta, Z_BASIS, APPROX);
            fmpz_mat_t c;
            fmpz_mat_init_set(c, a);
            slong flint_newd = fmpz_lll_with_removal(c, NULL, bound, fl);
            if (newd < flint_newd)
            {
                kept_fewer_than_flint++;
            }
            else if (newd == flint_newd)
            {
                kept_as_many_as_flint++;
            }
            else
            {
                kept_more_than_flint++;
            }
            fmpz_mat_clear(c);
        }
        else
        {
            flint_skipped++;
        }
    }
    return result;
}

static int
check_line(char * line, int line_number)
{
    line[strcspn(line, "\r\n")] = '\0';
    if (line[0] == '\0')
    {
        return 0;
    }
    checked++;
    char * params = strstr(line, "LllParams::new(");
    char * rest = NULL;
    for (char * p = strstr(line, " = "); p != NULL; p = strstr(p + 1, " = "))
    {
        rest = p + 3;
    }
    if (params == NULL || rest == NULL)
    {
        return error("unrecognized line", line_number);
    }
    char * end;
    double delta = strtod(params + strlen("LllParams::new("), &end);
    if (strncmp(end, ", ", 2) != 0)
    {
        return error("unreadable delta", line_number);
    }
    double eta = strtod(end + 2, &end);
    if (*end != ')')
    {
        return error("unreadable eta", line_number);
    }
    long prec = 0;
    fmpz_t bound;
    fmpz_init(bound);
    slong checked_newd = 0;
    int removal = current_kind == KIND_WITH_REMOVAL || current_kind == KIND_WITH_REMOVAL_TRANSFORM
                  || current_kind == KIND_IS_REDUCED_WITH_REMOVAL;
    if (removal)
    {
        if (strncmp(end, "), &", 4) != 0)
        {
            fmpz_clear(bound);
            return error("unreadable bound", line_number);
        }
        char * b_start = end + 4;
        char * b_end = b_start + strspn(b_start, "0123456789");
        char saved = *b_end;
        *b_end = '\0';
        int ok = b_end != b_start && fmpz_set_str(bound, b_start, 10) == 0;
        *b_end = saved;
        end = b_end;
        if (ok && current_kind == KIND_IS_REDUCED_WITH_REMOVAL)
        {
            ok = strncmp(end, ", ", 2) == 0;
            if (ok)
            {
                checked_newd = strtol(end + 2, &end, 10);
            }
        }
        if (!ok || *end != ')')
        {
            fmpz_clear(bound);
            return error("unreadable bound or number of rows", line_number);
        }
    }
    long new_size = 0;
    if (current_kind == KIND_STORJOHANN_ULLL)
    {
        if (strncmp(end, "), ", 3) != 0)
        {
            return error("unreadable truncation size", line_number);
        }
        new_size = strtol(end + 3, &end, 10);
        if (new_size < 0 || *end != ')')
        {
            return error("unreadable truncation size", line_number);
        }
    }
    if (current_kind == KIND_IS_REDUCED_MPF)
    {
        if (strncmp(end, "), ", 3) != 0)
        {
            return error("unreadable precision", line_number);
        }
        prec = strtol(end + 3, &end, 10);
        if (prec <= 0 || *end != ')')
        {
            return error("unreadable precision", line_number);
        }
    }
    char * input = line;
    if (strncmp(input, "a := ", 5) == 0)
    {
        input += 5;
    }
    else if (strncmp(input, "(&", 2) == 0)
    {
        input += 2;
    }
    size_t input_length = matrix_length(input);
    if (input_length == 0)
    {
        return error("unreadable input", line_number);
    }
    input[input_length] = '\0';
    fmpz_mat_t a;
    if (!fmpz_mat_init_set_str_malachite(a, input))
    {
        return error("unreadable input", line_number);
    }
    int result = 0;
    if (current_kind == KIND_IS_REDUCED_WITH_REMOVAL)
    {
        int expected;
        if (strcmp(rest, "true") == 0)
        {
            expected = 1;
        }
        else if (strcmp(rest, "false") == 0)
        {
            expected = 0;
        }
        else
        {
            fmpz_mat_clear(a);
            fmpz_clear(bound);
            return error("unreadable result", line_number);
        }
        slong zeros = leading_zero_rows(a);
        int flint = 0;
        if (fmpz_mat_rank(a) != fmpz_mat_nrows(a) - zeros)
        {
            if (expected)
            {
                result = error("Malachite accepts linearly dependent rows", line_number);
            }
            skipped++;
            fmpz_mat_clear(a);
            fmpz_clear(bound);
            return result;
        }
        if (checked_newd >= zeros && checked_newd <= fmpz_mat_nrows(a))
        {
            fmpz_mat_t stripped;
            _fmpz_mat_window_readonly_init_strip_initial_zero_rows(stripped, a);
            flint = fmpz_mat_is_reduced_with_removal(stripped, delta, eta, bound,
                                                     checked_newd - zeros);
            _fmpz_mat_window_readonly_clear(stripped);
        }
        if (expected && !flint)
        {
            result = error("FLINT's exact test rejects a matrix that Malachite accepts",
                           line_number);
        }
        if (expected && flint)
        {
            certified_by_both++;
        }
        else if (expected)
        {
            certified_by_malachite_only++;
        }
        else if (flint)
        {
            certified_by_flint_only++;
        }
        else
        {
            certified_by_neither++;
        }
        fmpz_mat_clear(a);
        fmpz_clear(bound);
        return result;
    }
    if (current_kind == KIND_IS_REDUCED || current_kind == KIND_IS_REDUCED_D
        || current_kind == KIND_IS_REDUCED_MPF)
    {
        int expected;
        if (strcmp(rest, "true") == 0)
        {
            expected = 1;
        }
        else if (strcmp(rest, "false") == 0)
        {
            expected = 0;
        }
        else
        {
            fmpz_mat_clear(a);
            return error("unreadable result", line_number);
        }
        fmpz_lll_t fl;
        fmpz_lll_context_init(fl, delta, eta, Z_BASIS, APPROX);
        if (current_kind == KIND_IS_REDUCED)
        {
            if (fmpz_lll_is_reduced(a, fl, 128) != expected)
            {
                result = error("the answers differ", line_number);
            }
        }
        else
        {
            fmpz_mat_t stripped;
            _fmpz_mat_window_readonly_init_strip_initial_zero_rows(stripped, a);
            if (expected && !fmpz_mat_is_reduced(stripped, delta, eta))
            {
                result = error("a basis that is not reduced was certified", line_number);
            }
            int flint = current_kind == KIND_IS_REDUCED_D
                            ? fmpz_lll_is_reduced_d(stripped, fl)
                            : fmpz_lll_is_reduced_mpfr(stripped, fl, prec);
            if (expected && flint)
            {
                certified_by_both++;
            }
            else if (expected)
            {
                certified_by_malachite_only++;
            }
            else if (flint)
            {
                certified_by_flint_only++;
            }
            else
            {
                certified_by_neither++;
            }
            _fmpz_mat_window_readonly_clear(stripped);
        }
        fmpz_mat_clear(a);
        return result;
    }
    char * b_str = rest;
    char * u_str = NULL;
    slong newd = 0;
    if (removal)
    {
        size_t len = strlen(rest);
        char * comma = strrchr(rest, ',');
        if (len < 2 || rest[0] != '(' || rest[len - 1] != ')' || comma == NULL)
        {
            fmpz_mat_clear(a);
            fmpz_clear(bound);
            return error("expected (B, n) or (B, U, n)", line_number);
        }
        rest[len - 1] = '\0';
        newd = strtol(comma + 2, NULL, 10);
        *comma = '\0';
        b_str = rest + 1;
        if (current_kind == KIND_WITH_REMOVAL_TRANSFORM)
        {
            size_t b_length = matrix_length(b_str);
            if (b_length == 0 || strncmp(b_str + b_length, ", ", 2) != 0)
            {
                fmpz_mat_clear(a);
                fmpz_clear(bound);
                return error("expected (B, U, n)", line_number);
            }
            b_str[b_length] = '\0';
            u_str = b_str + b_length + 2;
        }
    }
    else if (current_kind == KIND_TRANSFORM)
    {
        size_t len = strlen(rest);
        if (len < 2 || rest[0] != '(' || rest[len - 1] != ')')
        {
            fmpz_mat_clear(a);
            return error("expected (B, U)", line_number);
        }
        rest[len - 1] = '\0';
        b_str = rest + 1;
        size_t b_length = matrix_length(b_str);
        if (b_length == 0 || strncmp(b_str + b_length, ", ", 2) != 0)
        {
            fmpz_mat_clear(a);
            return error("expected (B, U)", line_number);
        }
        b_str[b_length] = '\0';
        u_str = b_str + b_length + 2;
    }
    fmpz_mat_t b;
    if (!fmpz_mat_init_set_str_malachite(b, b_str))
    {
        fmpz_mat_clear(a);
        fmpz_clear(bound);
        return error("unreadable result", line_number);
    }
    if (current_kind == KIND_STORJOHANN && !storjohann_is_feasible(a))
    {
        skipped++;
    }
    else if (current_kind == KIND_STORJOHANN_ULLL)
    {
        fmpq_t q_delta, q_eta;
        fmpq_init(q_delta);
        fmpq_init(q_eta);
        fmpq_set_d_exact(q_delta, delta);
        fmpq_set_d_exact(q_eta, eta);
        if (!storjohann_ulll_is_feasible(a, new_size, q_delta, q_eta))
        {
            skipped++;
        }
        else
        {
            fmpz_lll_t fl;
            fmpz_lll_context_init(fl, delta, eta, Z_BASIS, APPROX);
            fmpz_mat_t c;
            fmpz_mat_init_set(c, a);
            fmpz_lll_storjohann_ulll(c, new_size, fl);
            if (fmpz_mat_nrows(b) != fmpz_mat_nrows(c) || fmpz_mat_ncols(b) != fmpz_mat_ncols(c)
                || !fmpz_mat_equal(b, c))
            {
                result = error("the reduced matrices differ", line_number);
            }
            fmpz_mat_clear(c);
        }
        fmpq_clear(q_delta);
        fmpq_clear(q_eta);
    }
    else if (current_kind == KIND_ORIGINAL || current_kind == KIND_STORJOHANN)
    {
        fmpq_t q_delta, q_eta;
        fmpq_init(q_delta);
        fmpq_init(q_eta);
        fmpq_set_d_exact(q_delta, delta);
        fmpq_set_d_exact(q_eta, eta);
        fmpz_mat_t c;
        fmpz_mat_init_set(c, a);
        if (current_kind == KIND_ORIGINAL)
        {
            fmpz_mat_lll_original(c, q_delta, q_eta);
        }
        else
        {
            fmpz_mat_lll_storjohann(c, q_delta, q_eta);
        }
        if (fmpz_mat_nrows(b) != fmpz_mat_nrows(c) || fmpz_mat_ncols(b) != fmpz_mat_ncols(c)
            || !fmpz_mat_equal(b, c))
        {
            result = error("the reduced matrices differ", line_number);
        }
        fmpz_mat_clear(c);
        fmpq_clear(q_delta);
        fmpq_clear(q_eta);
    }
    else
    {
        result = removal ? check_reduction_with_removal(a, b, delta, eta, bound, newd, line_number)
                         : check_reduction(a, b, delta, eta, line_number);
        if (result == 0 && u_str != NULL)
        {
            fmpz_mat_t u;
            if (!fmpz_mat_init_set_str_malachite(u, u_str))
            {
                result = error("unreadable transform", line_number);
            }
            else
            {
                result = check_transform(a, b, u, line_number);
                fmpz_mat_clear(u);
            }
        }
    }
    fmpz_mat_clear(b);
    fmpz_mat_clear(a);
    fmpz_clear(bound);
    return result;
}

static int
run(const char * arg, const char * name, int kind)
{
    checked = 0;
    skipped = 0;
    certified_by_both = 0;
    certified_by_malachite_only = 0;
    certified_by_flint_only = 0;
    certified_by_neither = 0;
    kept_fewer_than_flint = 0;
    kept_as_many_as_flint = 0;
    kept_more_than_flint = 0;
    flint_skipped = 0;
    current_name = name;
    current_kind = kind;
    int result = for_each_line(arg, check_line);
    if (skipped != 0 && kind == KIND_IS_REDUCED_WITH_REMOVAL)
    {
        flint_printf("%s: skipped %ld of %ld lines with linearly dependent rows\n", name, skipped,
                     checked);
    }
    else if (skipped != 0)
    {
        flint_printf("%s: skipped %ld of %ld lines whose Gram determinants are too large for "
                     "fmpz_mat_lll_storjohann\n", name, skipped, checked);
    }
    if (kind == KIND_WITH_REMOVAL || kind == KIND_WITH_REMOVAL_TRANSFORM)
    {
        flint_printf("%s: Malachite keeps fewer rows than FLINT %ld, as many %ld, more %ld; FLINT "
                     "skipped for dependent or no rows %ld\n", name, kept_fewer_than_flint,
                     kept_as_many_as_flint, kept_more_than_flint, flint_skipped);
    }
    if (kind == KIND_IS_REDUCED_D || kind == KIND_IS_REDUCED_MPF
        || kind == KIND_IS_REDUCED_WITH_REMOVAL)
    {
        flint_printf("%s: certified by both %ld, Malachite only %ld, FLINT only %ld, neither %ld\n",
                     name, certified_by_both, certified_by_malachite_only, certified_by_flint_only,
                     certified_by_neither);
    }
    return result != 0 ? result
                       : require_some_lines(name, kind == KIND_IS_REDUCED_WITH_REMOVAL
                                                      ? checked
                                                      : checked - skipped);
}

int
run_fmpz_mat_lll_original(const char * arg)
{
    return run(arg, "fmpz_mat_lll_original", KIND_ORIGINAL);
}

int
run_fmpz_mat_lll_storjohann(const char * arg)
{
    return run(arg, "fmpz_mat_lll_storjohann", KIND_STORJOHANN);
}

int
run_fmpz_lll_storjohann_ulll(const char * arg)
{
    return run(arg, "fmpz_lll_storjohann_ulll", KIND_STORJOHANN_ULLL);
}

int
run_fmpz_lll(const char * arg)
{
    return run(arg, "fmpz_lll", KIND_REDUCE);
}

int
run_fmpz_lll_transform(const char * arg)
{
    return run(arg, "fmpz_lll_transform", KIND_TRANSFORM);
}

int
run_fmpz_lll_is_reduced(const char * arg)
{
    return run(arg, "fmpz_lll_is_reduced", KIND_IS_REDUCED);
}

int
run_fmpz_lll_is_reduced_d(const char * arg)
{
    return run(arg, "fmpz_lll_is_reduced_d", KIND_IS_REDUCED_D);
}

int
run_fmpz_lll_is_reduced_mpfr(const char * arg)
{
    return run(arg, "fmpz_lll_is_reduced_mpfr", KIND_IS_REDUCED_MPF);
}

int
run_fmpz_lll_with_removal(const char * arg)
{
    return run(arg, "fmpz_lll_with_removal", KIND_WITH_REMOVAL);
}

int
run_fmpz_lll_with_removal_transform(const char * arg)
{
    return run(arg, "fmpz_lll_with_removal_transform", KIND_WITH_REMOVAL_TRANSFORM);
}

int
run_fmpz_mat_is_reduced_with_removal(const char * arg)
{
    return run(arg, "fmpz_mat_is_reduced_with_removal", KIND_IS_REDUCED_WITH_REMOVAL);
}
