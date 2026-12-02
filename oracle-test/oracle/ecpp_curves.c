/*
    Copyright © 2026 Mikhail Hogrefe

    Uses code adopted from the FLINT Library.

         Copyright © 2026 Fredrik Johansson

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Checks the curve construction of Malachite's ECPP prover against FLINT's ecpp module. The
    FLINT functions are static in ecpp/prove.c, FLINT 3.7.0-dev, and are copied below (without the
    profiling, and without _ecpp_realise's two-thread path, which FLINT takes only with two or more
    threads). A candidate is written `D, h, o, use_tower, d_tower, [pstar], [sqrts], m, q`.

    - ecpp_curve_from_j: `ecpp_curve_from_j(j, n) = Some((a, b))` or `= None`, compared exactly
      with a = 3k, b = 2k for k = j / (1728 - j) and, for n > 1728, with _ecpp_curve_from_j (which
      subtracts j from an unreduced 1728, and crashes for some smaller n); None is expected exactly
      when j = 1728 mod n, where FLINT would abort.
    - ecpp_random_point: `ecpp_random_point(a, b, n, seed) = Some((x, y))` or `= None`: (x, y) is
      on the curve. None is accepted only for n < 2^16 when a brute-force count of the x with
      (x^3 + a x + b | n) = 1 makes 200 misses plausible (probability > 10^-9).
    - ecpp_find_point: `ecpp_find_point(a, b, q, k, n, seed) = Found((x, y))`, `NotFound`, or
      `Composite`: a found point is on the curve, with (k q) P = O and k P != O; and
      _ecpp_find_point must give the same outcome.
    - ecpp_class_poly_root: `ecpp_class_poly_root(candidate, n, seed) = Some(j)` or `= None`:
      H_D(j) = 0 mod n (H_D from acb_modular_hilbert_class_poly; or H_{4D} for a tower on 4D, whose
      curves have the same orders), and _ecpp_class_poly_root must
      succeed exactly when Malachite does (FLINT is not run for n in {5, 11, 17}, where its
      _root_cubic inverts 18 unreduced).
    - ecpp_realise: `ecpp_realise(candidate, n, seed) = Found(a, b, x, y)`, `NotFound`, or
      `Composite`: a found step (n, D, a, b, m, q, x, y) passes ecpp_verify_step, and
      _ecpp_realise must give the same outcome.

    The randomized modes cannot compare values, since the two libraries use different random
    generators. All modes are strict: a nonempty line of any other shape is an error, and so is an
    input in which no line was checked.
*/

#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_mod.h>
#include <flint/fmpz_mod_poly.h>
#include <flint/fmpz_poly.h>
#include <flint/acb_modular.h>
#include <flint/ecpp.h>

#include "oracle.h"

static long curves_checked = 0;

static void
chomp(char * line)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
}

static int
cut_prefix(char ** line, const char * prefix)
{
    size_t len = strlen(prefix);
    if (strncmp(*line, prefix, len) != 0)
    {
        return 0;
    }
    *line += len;
    return 1;
}

static int
fail_line(const char * mode, int line_number, const char * what, const char * line)
{
    flint_printf("error in %s test, line %d: %s\n  %s\n", mode, line_number, what, line);
    return 1;
}

/* Reads an optionally negative decimal integer at *p into an fmpz, advancing *p. */
static int
read_fmpz_at(fmpz_t x, const char ** p)
{
    const char * q = *p;
    if (*q == '-')
    {
        q++;
    }
    if (*q < '0' || *q > '9')
    {
        return 0;
    }
    while (*q >= '0' && *q <= '9')
    {
        q++;
    }
    size_t l = q - *p;
    char * buf = malloc(l + 1);
    memcpy(buf, *p, l);
    buf[l] = '\0';
    int ok = fmpz_set_str(x, buf, 10) == 0;
    free(buf);
    *p = q;
    return ok;
}

static int
expect(const char ** p, const char * s)
{
    size_t len = strlen(s);
    if (strncmp(*p, s, len) != 0)
    {
        return 0;
    }
    *p += len;
    return 1;
}



/* Reads `Some(x)` or `None` at p; returns 1 on success, setting *some. */
static int
read_option_at(const char * p, int * some, fmpz_t x)
{
    if (strcmp(p, "None") == 0)
    {
        *some = 0;
        return 1;
    }
    *some = 1;
    return expect(&p, "Some(") && read_fmpz_at(x, &p) && strcmp(p, ")") == 0;
}

static int
read_bool_at(int * b, const char ** p)
{
    if (expect(p, "true"))
    {
        *b = 1;
        return 1;
    }
    if (expect(p, "false"))
    {
        *b = 0;
        return 1;
    }
    return 0;
}

/* the curve y^2 = x^3 + a x + b with given j-invariant (j != 0, 1728) */
static void
_ecpp_curve_from_j(fmpz_t a, fmpz_t b, const fmpz_t j, const fmpz_mod_ctx_t ctx)
{
    fmpz_t k, t;

    fmpz_init(k);
    fmpz_init(t);

    /* k = j / (1728 - j); a = 3k, b = 2k */
    fmpz_set_ui(t, 1728);
    fmpz_mod_sub(t, t, j, ctx);
    fmpz_mod_inv(t, t, ctx);
    fmpz_mod_mul(k, j, t, ctx);
    fmpz_mod_add(a, k, k, ctx);
    fmpz_mod_add(b, a, k, ctx);     /* b = 3k for the moment */
    fmpz_swap(a, b);                /* a = 3k, b = 2k */

    fmpz_clear(k);
    fmpz_clear(t);
}

/* a random point on y^2 = x^3 + a x + b; returns 0 if none was found */
static int
_ecpp_random_point(fmpz_t x, fmpz_t y, const fmpz_t a, const fmpz_t b,
                                    flint_rand_t state, const fmpz_mod_ctx_t ctx)
{
    const fmpz * n = fmpz_mod_ctx_modulus(ctx);
    fmpz_t rhs, t;
    slong tries;
    int found = 0;

    fmpz_init(rhs);
    fmpz_init(t);

    for (tries = 0; tries < 200 && !found; tries++)
    {
        fmpz_randm(x, state, n);
        fmpz_mod_mul(rhs, x, x, ctx);
        fmpz_mod_add(rhs, rhs, a, ctx);
        fmpz_mod_mul(rhs, rhs, x, ctx);
        fmpz_mod_add(rhs, rhs, b, ctx);

        if (fmpz_jacobi(rhs, n) != 1)
            continue;
        if (!fmpz_sqrtmod(y, rhs, n))
            continue;
        fmpz_mod_mul(t, y, y, ctx);
        found = fmpz_equal(t, rhs);
    }

    fmpz_clear(rhs);
    fmpz_clear(t);
    return found;
}

static int
_ecpp_find_point(fmpz_t x, fmpz_t y, const fmpz_t a, const fmpz_t b,
        const fmpz_t q, const fmpz_t k, flint_rand_t state,
        const fmpz_mod_ctx_t ctx)
{
    const fmpz * n = fmpz_mod_ctx_modulus(ctx);
    ecpp_point_t P, R;
    fmpz_t acc, g, zi;
    slong tries;
    int result = 0;

    ecpp_point_init(P);
    ecpp_point_init(R);
    fmpz_init(acc);
    fmpz_init(g);
    fmpz_init(zi);

    for (tries = 0; tries < 4; tries++)
    {
        if (!_ecpp_random_point(x, y, a, b, state, ctx))
        {
            result = 0;
            break;
        }

        ecpp_point_set_affine(P, x, y);
        fmpz_one(acc);

        /* R = k P; then q R should be O and R != O */
        ecpp_point_mul(R, P, k, a, acc, ctx);
        if (ecpp_point_is_zero(R))
            continue;   /* unlucky point (or wrong order); try another */

        /* affine R = (X / Z^2, Y / Z^3) */
        fmpz_gcd(g, R->Z, n);
        if (!fmpz_is_one(g))
        {
            result = -1;
            break;
        }
        fmpz_mod_inv(zi, R->Z, ctx);
        fmpz_mod_mul(g, zi, zi, ctx);
        fmpz_mod_mul(R->X, R->X, g, ctx);
        fmpz_mod_mul(g, g, zi, ctx);
        fmpz_mod_mul(R->Y, R->Y, g, ctx);
        fmpz_one(R->Z);

        ecpp_point_mul(P, R, q, a, acc, ctx);

        fmpz_gcd(g, acc, n);
        if (!fmpz_is_one(g))
        {
            result = -1;
            break;
        }

        if (!ecpp_point_is_zero(P))
        {
            result = 0;     /* m is not the order of this twist */
            break;
        }

        result = 1;
        break;
    }

    ecpp_point_clear(P);
    ecpp_point_clear(R);
    fmpz_clear(acc);
    fmpz_clear(g);
    fmpz_clear(zi);

    return result;
}

typedef struct
{
    slong D;
    slong h;
    slong o;                            /* degree of the genus factor of H_D */
    double cost;                        /* estimated realisation cost */
    int use_tower;
    slong Dtower;                       /* D or 4D */
    int veven;                          /* v even in 4n = t^2 + |D| v^2 */
    slong g;
    slong pstar[ECPP_DISC_MAXFAC + 1];  /* the p_i^* and q0 */
    fmpz sqrts[ECPP_DISC_MAXFAC + 1];   /* their square roots mod n */
    fmpz_t m;
    fmpz_t q;
}
ecpp_cand_struct;

static int
_ecpp_class_poly_root(fmpz_t j, const ecpp_cand_struct * c, flint_rand_t state, const fmpz_mod_ctx_t ctx)
{
    slong D = c->D;
    fmpz_poly_t H;
    fmpz_mod_poly_t f;
    int found = 0;

    fmpz_poly_init(H);
    fmpz_mod_poly_init(f, ctx);

    {
        if (c->use_tower && ecpp_class_poly_tower(j, c->Dtower, state, ctx))
        {
            found = 1;
            goto cleanup;
        }
        if (c->g < 2 || !ecpp_class_poly_genus(f, D, c->pstar, c->g, c->sqrts, ctx))
        {
            if (c->g >= 2 && c->h > 4 * c->o + 8)
            {
                goto cleanup;
            }
            acb_modular_hilbert_class_poly(H, D);
            fmpz_mod_poly_set_fmpz_poly(f, H, ctx);
            fmpz_mod_poly_make_monic(f, f, ctx);
        }
    }

    found = ecpp_poly_root(j, f, state, ctx);

cleanup:
    fmpz_mod_poly_clear(f, ctx);
    fmpz_poly_clear(H);

    return found;
}

/* _ecpp_realise without its two-thread path */
static int
_ecpp_realise(ecpp_step_struct * s, const fmpz_t n, const ecpp_cand_struct * c,
                                flint_rand_t state, const fmpz_mod_ctx_t ctx)
{
    fmpz_t j, a, b, g, k, t, x, y;
    slong twist, ntwists;
    int result = 0;

    fmpz_init(j); fmpz_init(a); fmpz_init(b); fmpz_init(g);
    fmpz_init(k); fmpz_init(t); fmpz_init(x); fmpz_init(y);

    fmpz_divexact(k, c->m, c->q);

    /* a generator of the twists: a non-square (and non-cube for D = -3) */
    fmpz_sub_ui(t, n, 1);
    while (1)
    {
        fmpz_randm(g, state, n);
        if (fmpz_jacobi(g, n) != -1)
            continue;
        if (c->D == -3)
        {
            fmpz_divexact_ui(t, t, 3);
            fmpz_powm(b, g, t, n);
            fmpz_mul_ui(t, t, 3);
            if (fmpz_is_one(b))
                continue;
        }
        break;
    }

    if (c->D == -3)
    {
        /* y^2 = x^3 + g^i, i = 0..5 */
        fmpz_zero(a);
        fmpz_one(b);
        ntwists = 6;
    }
    else if (c->D == -4)
    {
        /* y^2 = x^3 + g^i x, i = 0..3 */
        fmpz_one(a);
        fmpz_zero(b);
        ntwists = 4;
    }
    else
    {
        if (!_ecpp_class_poly_root(j, c, state, ctx))
            goto cleanup;
        _ecpp_curve_from_j(a, b, j, ctx);
        ntwists = 2;
    }

    for (twist = 0; twist < ntwists; twist++)
    {
        int r;

        if (twist > 0)
        {
            if (c->D == -3)
                fmpz_mod_mul(b, b, g, ctx);
            else if (c->D == -4)
                fmpz_mod_mul(a, a, g, ctx);
            else
            {
                /* (a, b) -> (a g^2, b g^3) */
                fmpz_mod_mul(t, g, g, ctx);
                fmpz_mod_mul(a, a, t, ctx);
                fmpz_mod_mul(t, t, g, ctx);
                fmpz_mod_mul(b, b, t, ctx);
            }
        }

        r = _ecpp_find_point(x, y, a, b, c->q, k, state, ctx);
        if (r == -1)
        {
            result = -1;
            goto cleanup;
        }
        if (r == 1)
        {
            fmpz_set(s->n, n);
            s->D = c->D;
            fmpz_set(s->a, a);
            fmpz_set(s->b, b);
            fmpz_set(s->m, c->m);
            fmpz_set(s->q, c->q);
            fmpz_set(s->x, x);
            fmpz_set(s->y, y);
            result = 1;
            goto cleanup;
        }
    }

cleanup:
    fmpz_clear(j); fmpz_clear(a); fmpz_clear(b); fmpz_clear(g);
    fmpz_clear(k); fmpz_clear(t); fmpz_clear(x); fmpz_clear(y);

    return result;
}

/* Reads `[x, y, ...]` of fmpz values at *p (at most max of them), setting *len. */
static int
read_fmpz_list_at(fmpz * xs, slong max, slong * len, const char ** p)
{
    *len = 0;
    if (!expect(p, "["))
    {
        return 0;
    }
    if (expect(p, "]"))
    {
        return 1;
    }
    while (1)
    {
        if (*len >= max || !read_fmpz_at(xs + *len, p))
        {
            return 0;
        }
        *len += 1;
        if (expect(p, "]"))
        {
            return 1;
        }
        if (!expect(p, ", "))
        {
            return 0;
        }
    }
}

static void
cand_init(ecpp_cand_struct * c)
{
    slong i;
    fmpz_init(c->m);
    fmpz_init(c->q);
    for (i = 0; i <= ECPP_DISC_MAXFAC; i++)
        fmpz_init(c->sqrts + i);
    c->cost = 0.0;
    c->veven = 0;
}

static void
cand_clear(ecpp_cand_struct * c)
{
    slong i;
    fmpz_clear(c->m);
    fmpz_clear(c->q);
    for (i = 0; i <= ECPP_DISC_MAXFAC; i++)
        fmpz_clear(c->sqrts + i);
}

/* Reads a candidate `D, h, o, use_tower, d_tower, [pstar], [sqrts], m, q` at *p. */
static int
read_cand_at(ecpp_cand_struct * c, const char ** p)
{
    fmpz_t t;
    fmpz ps[ECPP_DISC_MAXFAC + 1];
    slong i, np = 0, ns = 0;
    int ok, tower = 0;
    fmpz_init(t);
    for (i = 0; i <= ECPP_DISC_MAXFAC; i++)
        fmpz_init(ps + i);
    ok = read_fmpz_at(t, p) && fmpz_fits_si(t);
    if (ok) c->D = fmpz_get_si(t);
    ok = ok && expect(p, ", ") && read_fmpz_at(t, p) && fmpz_fits_si(t);
    if (ok) c->h = fmpz_get_si(t);
    ok = ok && expect(p, ", ") && read_fmpz_at(t, p) && fmpz_fits_si(t);
    if (ok) c->o = fmpz_get_si(t);
    ok = ok && expect(p, ", ") && read_bool_at(&tower, p);
    c->use_tower = tower;
    ok = ok && expect(p, ", ") && read_fmpz_at(t, p) && fmpz_fits_si(t);
    if (ok) c->Dtower = fmpz_get_si(t);
    ok = ok && expect(p, ", ") && read_fmpz_list_at(ps, ECPP_DISC_MAXFAC + 1, &np, p)
        && expect(p, ", ") && read_fmpz_list_at(c->sqrts, ECPP_DISC_MAXFAC + 1, &ns, p)
        && np == ns && expect(p, ", ") && read_fmpz_at(c->m, p) && expect(p, ", ")
        && read_fmpz_at(c->q, p);
    for (i = 0; ok && i < np; i++)
    {
        ok = fmpz_fits_si(ps + i);
        if (ok) c->pstar[i] = fmpz_get_si(ps + i);
    }
    c->g = np;
    fmpz_clear(t);
    for (i = 0; i <= ECPP_DISC_MAXFAC; i++)
        fmpz_clear(ps + i);
    return ok;
}

/* Whether (x, y) is a point of y^2 = x^3 + a x + b modulo n, with x, y reduced. */
static int
on_curve(const fmpz_t x, const fmpz_t y, const fmpz_t a, const fmpz_t b, const fmpz_t n)
{
    fmpz_t l, r;
    int ok;
    if (fmpz_sgn(x) < 0 || fmpz_cmp(x, n) >= 0 || fmpz_sgn(y) < 0 || fmpz_cmp(y, n) >= 0)
        return 0;
    fmpz_init(l); fmpz_init(r);
    fmpz_mul(l, y, y);
    fmpz_mul(r, x, x);
    fmpz_add(r, r, a);
    fmpz_mul(r, r, x);
    fmpz_add(r, r, b);
    fmpz_sub(l, l, r);
    ok = fmpz_divisible(l, n);
    fmpz_clear(l); fmpz_clear(r);
    return ok;
}

static int
check_ecpp_curve_from_j_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_curve_from_j("))
        return fail_line("ecpp_curve_from_j", line_number, "unrecognized line", line);
    fmpz_t j, n, a, b, fa, fb, t;
    fmpz_init(j); fmpz_init(n); fmpz_init(a); fmpz_init(b); fmpz_init(fa); fmpz_init(fb);
    fmpz_init(t);
    const char * q = start;
    int some = 0;
    int ok = read_fmpz_at(j, &q) && expect(&q, ", ") && read_fmpz_at(n, &q)
        && expect(&q, ") = ") && fmpz_cmp_ui(n, 5) >= 0;
    if (ok)
    {
        if (strcmp(q, "None") == 0)
            some = 0;
        else
        {
            some = 1;
            ok = expect(&q, "Some((") && read_fmpz_at(a, &q) && expect(&q, ", ")
                && read_fmpz_at(b, &q) && strcmp(q, "))") == 0;
        }
    }
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_curve_from_j", line_number, "unrecognized line", line);
    else
    {
        curves_checked += 1;
        fmpz_set_ui(t, 1728);
        fmpz_sub(t, t, j);
        if (fmpz_divisible(t, n))
        {
            if (some)
            {
                flint_printf("error in ecpp_curve_from_j test, line %d: expected None\n  %s\n",
                             line_number, line);
                result = 1;
            }
        }
        else
        {
            /* k = j / (1728 - j), a = 3k, b = 2k, independently of FLINT */
            fmpz_t k;
            fmpz_init(k);
            fmpz_mod(t, t, n);
            fmpz_invmod(k, t, n);
            fmpz_mul(k, k, j);
            fmpz_mod(k, k, n);
            fmpz_mul_ui(fa, k, 3);
            fmpz_mod(fa, fa, n);
            fmpz_mul_ui(fb, k, 2);
            fmpz_mod(fb, fb, n);
            fmpz_clear(k);
            fmpz_mod_ctx_t ctx;
            fmpz_mod_ctx_init(ctx, n);
            /* FLINT subtracts j from an unreduced 1728, so it is run only for n > 1728 */
            if (some && fmpz_equal(a, fa) && fmpz_equal(b, fb) && fmpz_cmp_ui(n, 1728) > 0)
                _ecpp_curve_from_j(fa, fb, j, ctx);
            if (!some || !fmpz_equal(a, fa) || !fmpz_equal(b, fb))
            {
                flint_printf("error in ecpp_curve_from_j test, line %d. FLINT: %{fmpz} %{fmpz}\n"
                             "  %s\n", line_number, fa, fb, line);
                result = 1;
            }
            fmpz_mod_ctx_clear(ctx);
        }
    }
    fmpz_clear(j); fmpz_clear(n); fmpz_clear(a); fmpz_clear(b); fmpz_clear(fa); fmpz_clear(fb);
    fmpz_clear(t);
    return result;
}

static int
check_ecpp_random_point_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_random_point("))
        return fail_line("ecpp_random_point", line_number, "unrecognized line", line);
    fmpz_t a, b, n, seed, x, y;
    fmpz_init(a); fmpz_init(b); fmpz_init(n); fmpz_init(seed); fmpz_init(x); fmpz_init(y);
    const char * q = start;
    int some = 0;
    int ok = read_fmpz_at(a, &q) && expect(&q, ", ") && read_fmpz_at(b, &q) && expect(&q, ", ")
        && read_fmpz_at(n, &q) && expect(&q, ", ") && read_fmpz_at(seed, &q)
        && expect(&q, ") = ") && fmpz_cmp_ui(n, 3) >= 0;
    if (ok)
    {
        if (strcmp(q, "None") == 0)
            some = 0;
        else
        {
            some = 1;
            ok = expect(&q, "Some((") && read_fmpz_at(x, &q) && expect(&q, ", ")
                && read_fmpz_at(y, &q) && strcmp(q, "))") == 0;
        }
    }
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_random_point", line_number, "unrecognized line", line);
    else
    {
        curves_checked += 1;
        if (some)
        {
            if (!on_curve(x, y, a, b, n))
            {
                flint_printf("error in ecpp_random_point test, line %d: not on the curve\n"
                             "  %s\n", line_number, line);
                result = 1;
            }
        }
        else if (fmpz_cmp_ui(n, 1 << 16) >= 0)
        {
            flint_printf("error in ecpp_random_point test, line %d: None for large n\n  %s\n",
                         line_number, line);
            result = 1;
        }
        else
        {
            /* the probability of missing all good x in 200 draws */
            ulong nn = fmpz_get_ui(n), xx, good = 0;
            fmpz_t r;
            fmpz_init(r);
            for (xx = 0; xx < nn; xx++)
            {
                fmpz_set_ui(r, xx);
                fmpz_mul_ui(r, r, xx);
                fmpz_add(r, r, a);
                fmpz_mul_ui(r, r, xx);
                fmpz_add(r, r, b);
                fmpz_mod(r, r, n);
                if (fmpz_jacobi(r, n) == 1)
                    good++;
            }
            fmpz_clear(r);
            double miss = pow(1.0 - (double) good / (double) nn, 200.0);
            if (miss <= 1e-9)
            {
                flint_printf("error in ecpp_random_point test, line %d: None with %wu good x "
                             "(miss probability %g)\n  %s\n", line_number, good, miss, line);
                result = 1;
            }
        }
    }
    fmpz_clear(a); fmpz_clear(b); fmpz_clear(n); fmpz_clear(seed); fmpz_clear(x); fmpz_clear(y);
    return result;
}

/* Reads `Found((x, y))`, `NotFound`, or `Composite` at p into *status (1, 0, -1). */
static int
read_search_point_at(const char * p, int * status, fmpz_t x, fmpz_t y)
{
    if (strcmp(p, "NotFound") == 0)
    {
        *status = 0;
        return 1;
    }
    if (strcmp(p, "Composite") == 0)
    {
        *status = -1;
        return 1;
    }
    *status = 1;
    return expect(&p, "Found((") && read_fmpz_at(x, &p) && expect(&p, ", ")
        && read_fmpz_at(y, &p) && strcmp(p, "))") == 0;
}

static int
check_ecpp_find_point_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_find_point("))
        return fail_line("ecpp_find_point", line_number, "unrecognized line", line);
    fmpz_t a, b, qq, k, n, seed, x, y, fx, fy, m, acc;
    fmpz_init(a); fmpz_init(b); fmpz_init(qq); fmpz_init(k); fmpz_init(n); fmpz_init(seed);
    fmpz_init(x); fmpz_init(y); fmpz_init(fx); fmpz_init(fy); fmpz_init(m); fmpz_init(acc);
    const char * q = start;
    int status = 0;
    int ok = read_fmpz_at(a, &q) && expect(&q, ", ") && read_fmpz_at(b, &q) && expect(&q, ", ")
        && read_fmpz_at(qq, &q) && expect(&q, ", ") && read_fmpz_at(k, &q) && expect(&q, ", ")
        && read_fmpz_at(n, &q) && expect(&q, ", ") && read_fmpz_at(seed, &q)
        && expect(&q, ") = ") && read_search_point_at(q, &status, x, y)
        && fmpz_cmp_ui(n, 5) >= 0;
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_find_point", line_number, "unrecognized line", line);
    else
    {
        fmpz_mod_ctx_t ctx;
        flint_rand_t state;
        fmpz_mod_ctx_init(ctx, n);
        flint_rand_init(state);
        int valid = 1;
        if (status == 1)
        {
            ecpp_point_t P, R;
            ecpp_point_init(P); ecpp_point_init(R);
            valid = on_curve(x, y, a, b, n);
            if (valid)
            {
                ecpp_point_set_affine(P, x, y);
                fmpz_mul(m, k, qq);
                fmpz_one(acc);
                ecpp_point_mul(R, P, m, a, acc, ctx);
                valid = ecpp_point_is_zero(R);
                fmpz_one(acc);
                ecpp_point_mul(R, P, k, a, acc, ctx);
                valid = valid && !ecpp_point_is_zero(R);
            }
            ecpp_point_clear(P); ecpp_point_clear(R);
        }
        int flint_status = _ecpp_find_point(fx, fy, a, b, qq, k, state, ctx);
        curves_checked += 1;
        if (!valid || flint_status != status)
        {
            flint_printf("error in ecpp_find_point test, line %d (%s). FLINT: %d\n  %s\n",
                         line_number, valid ? "status" : "invalid point", flint_status, line);
            result = 1;
        }
        flint_rand_clear(state);
        fmpz_mod_ctx_clear(ctx);
    }
    fmpz_clear(a); fmpz_clear(b); fmpz_clear(qq); fmpz_clear(k); fmpz_clear(n); fmpz_clear(seed);
    fmpz_clear(x); fmpz_clear(y); fmpz_clear(fx); fmpz_clear(fy); fmpz_clear(m); fmpz_clear(acc);
    return result;
}

static int
check_ecpp_class_poly_root_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_class_poly_root("))
        return fail_line("ecpp_class_poly_root", line_number, "unrecognized line", line);
    ecpp_cand_struct c;
    cand_init(&c);
    fmpz_t n, seed, x, y, t;
    fmpz_init(n); fmpz_init(seed); fmpz_init(x); fmpz_init(y); fmpz_init(t);
    const char * q = start;
    int some = 0;
    int ok = read_cand_at(&c, &q) && expect(&q, ", ") && read_fmpz_at(n, &q) && expect(&q, ", ")
        && read_fmpz_at(seed, &q) && expect(&q, ") = ") && read_option_at(q, &some, x)
        && fmpz_cmp_ui(n, 3) >= 0;
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_class_poly_root", line_number, "unrecognized line", line);
    else
    {
        fmpz_mod_ctx_t ctx;
        flint_rand_t state;
        fmpz_mod_ctx_init(ctx, n);
        flint_rand_init(state);
        int valid = 1;
        if (some)
        {
            fmpz_poly_t h;
            fmpz_mod_poly_t hm;
            fmpz_poly_init(h);
            fmpz_mod_poly_init(hm, ctx);
            acb_modular_hilbert_class_poly(h, c.D);
            fmpz_mod_poly_set_fmpz_poly(hm, h, ctx);
            fmpz_mod_poly_evaluate_fmpz(t, hm, x, ctx);
            valid = fmpz_is_zero(t);
            if (!valid && c.use_tower && c.Dtower != c.D)
            {
                acb_modular_hilbert_class_poly(h, c.Dtower);
                fmpz_mod_poly_set_fmpz_poly(hm, h, ctx);
                fmpz_mod_poly_evaluate_fmpz(t, hm, x, ctx);
                valid = fmpz_is_zero(t);
            }
            valid = valid && fmpz_sgn(x) >= 0 && fmpz_cmp(x, n) < 0;
            fmpz_mod_poly_clear(hm, ctx);
            fmpz_poly_clear(h);
        }
        int skip = fmpz_equal_ui(n, 5) || fmpz_equal_ui(n, 11) || fmpz_equal_ui(n, 17);
        int flint_some = skip ? some : _ecpp_class_poly_root(y, &c, state, ctx);
        curves_checked += 1;
        if (!valid || flint_some != some)
        {
            flint_printf("error in ecpp_class_poly_root test, line %d (%s). FLINT: %d %{fmpz}\n"
                         "  %s\n", line_number, valid ? "status" : "not a root", flint_some, y,
                         line);
            result = 1;
        }
        flint_rand_clear(state);
        fmpz_mod_ctx_clear(ctx);
    }
    cand_clear(&c);
    fmpz_clear(n); fmpz_clear(seed); fmpz_clear(x); fmpz_clear(y); fmpz_clear(t);
    return result;
}

static int
check_ecpp_realise_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_realise("))
        return fail_line("ecpp_realise", line_number, "unrecognized line", line);
    ecpp_cand_struct c;
    cand_init(&c);
    ecpp_step_struct st, fst;
    fmpz_init(st.n); fmpz_init(st.a); fmpz_init(st.b); fmpz_init(st.m); fmpz_init(st.q);
    fmpz_init(st.x); fmpz_init(st.y);
    fmpz_init(fst.n); fmpz_init(fst.a); fmpz_init(fst.b); fmpz_init(fst.m); fmpz_init(fst.q);
    fmpz_init(fst.x); fmpz_init(fst.y);
    fmpz_t n, seed;
    fmpz_init(n); fmpz_init(seed);
    const char * q = start;
    int status = 0;
    int ok = read_cand_at(&c, &q) && expect(&q, ", ") && read_fmpz_at(n, &q) && expect(&q, ", ")
        && read_fmpz_at(seed, &q) && expect(&q, ") = ");
    if (ok)
    {
        if (strcmp(q, "NotFound") == 0)
            status = 0;
        else if (strcmp(q, "Composite") == 0)
            status = -1;
        else
        {
            status = 1;
            ok = expect(&q, "Found(") && read_fmpz_at(st.a, &q) && expect(&q, ", ")
                && read_fmpz_at(st.b, &q) && expect(&q, ", ") && read_fmpz_at(st.x, &q)
                && expect(&q, ", ") && read_fmpz_at(st.y, &q) && strcmp(q, ")") == 0;
        }
    }
    ok = ok && fmpz_cmp_ui(n, 5) >= 0;
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_realise", line_number, "unrecognized line", line);
    else
    {
        fmpz_mod_ctx_t ctx;
        flint_rand_t state;
        fmpz_mod_ctx_init(ctx, n);
        flint_rand_init(state);
        int valid = 1;
        if (status == 1)
        {
            fmpz_set(st.n, n);
            st.D = c.D;
            fmpz_set(st.m, c.m);
            fmpz_set(st.q, c.q);
            valid = ecpp_verify_step(&st);
        }
        int flint_status = _ecpp_realise(&fst, n, &c, state, ctx);
        curves_checked += 1;
        if (!valid || flint_status != status)
        {
            flint_printf("error in ecpp_realise test, line %d (%s). FLINT: %d\n  %s\n",
                         line_number, valid ? "status" : "step does not verify", flint_status,
                         line);
            result = 1;
        }
        flint_rand_clear(state);
        fmpz_mod_ctx_clear(ctx);
    }
    cand_clear(&c);
    fmpz_clear(st.n); fmpz_clear(st.a); fmpz_clear(st.b); fmpz_clear(st.m); fmpz_clear(st.q);
    fmpz_clear(st.x); fmpz_clear(st.y);
    fmpz_clear(fst.n); fmpz_clear(fst.a); fmpz_clear(fst.b); fmpz_clear(fst.m);
    fmpz_clear(fst.q); fmpz_clear(fst.x); fmpz_clear(fst.y);
    fmpz_clear(n); fmpz_clear(seed);
    return result;
}

#define CURVES_RUNNER(name, checker) \
    int \
    run_##name(const char * arg) \
    { \
        curves_checked = 0; \
        int result = for_each_line(arg, checker); \
        if (result != 0) \
        { \
            return result; \
        } \
        if (require_some_lines(#name, curves_checked)) \
        { \
            return 1; \
        } \
        flint_printf(#name ": %ld lines\n", curves_checked); \
        return 0; \
    }

CURVES_RUNNER(ecpp_curve_from_j, check_ecpp_curve_from_j_line)
CURVES_RUNNER(ecpp_random_point, check_ecpp_random_point_line)
CURVES_RUNNER(ecpp_find_point, check_ecpp_find_point_line)
CURVES_RUNNER(ecpp_class_poly_root, check_ecpp_class_poly_root_line)
CURVES_RUNNER(ecpp_realise, check_ecpp_realise_line)
