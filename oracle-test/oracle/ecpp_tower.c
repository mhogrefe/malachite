/*
    Copyright © 2026 Mikhail Hogrefe

    Uses code adopted from the FLINT Library (_hecke_tree, _level_size, _kummer_values,
    _acb_poly_get_K_poly, _acb_poly_get_fmpz_poly, _weber_ok, _weber_factor, and the numerical part
    of _ecpp_class_poly_tower, which are static in ecpp/tower.c, FLINT 3.7.0-dev).

         Copyright © 2026 Fredrik Johansson

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs the class field tower numerics of Malachite's ECPP prover against FLINT's:

    - ecpp_tower_numerics: `ecpp_tower_numerics(D, kummer, force_j) = None` or `= degs [...],
      weber <bool>, kummer [<bool>, ...], w [[s], [s, ...], ...]` against the numerical part of
      _ecpp_class_poly_tower (copied below, up to the descent modulo n), with the flags
      ECPP_TOWER_KUMMER = kummer and ECPP_TOWER_J = force_j. Each s summarizes one integer
      polynomial of the level data W[lev] as `<degree> 0x<hash>` (the degree, -1 for zero, and an
      FNV-1a hash of the decimal coefficients, ascending, each followed by a comma; Malachite's
      test_util integer_polynomial_summary). Level 0 has the bottom polynomial; a level lev >= 1 of
      degree m has the m Hecke numerators and V', followed by the Kummer data when kummer[lev].
      Compared exactly, except for the Kummer flags: whether a level's Kummer data is identified
      depends on the precision schedule and on how error is bounded, so where Malachite has data
      that FLINT dropped, it must equal FLINT's with up to 4 Kummer retries, and where Malachite
      dropped data that FLINT has, the level is compared without it.

    The mode is strict: a nonempty line of any other shape is an error, and so is an input in which
    no line was checked.
*/

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>

#include <flint/fmpz.h>
#include <flint/fmpz_poly.h>
#include <flint/qfb.h>
#include <flint/arb.h>
#include <flint/acb.h>
#include <flint/acb_poly.h>
#include <flint/acb_mat.h>
#include <flint/acb_modular.h>
#include <flint/ecpp.h>

#include "oracle.h"

/* shared with ecpp_numerics.c and ecpp_forms.c */
void _weber_value(acb_t g, slong a0, slong b0, slong D, slong prec);
slong _classgroup_series(slong * perm, slong * degs, const qfb * forms, slong h, slong D);

static long tower_checked = 0;
/* levels whose Kummer data only Malachite has (verified) or only FLINT has */
static long kummer_only_malachite = 0, kummer_only_flint = 0;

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

static int
read_slong_at(slong * x, const char ** p)
{
    char * end;
    long long v = strtoll(*p, &end, 10);
    if (end == *p)
    {
        return 0;
    }
    *x = (slong) v;
    *p = end;
    return 1;
}

static int
read_bool_at(int * x, const char ** p)
{
    if (expect(p, "true"))
    {
        *x = 1;
        return 1;
    }
    if (expect(p, "false"))
    {
        *x = 0;
        return 1;
    }
    return 0;
}

typedef struct
{
    char * s;
    size_t len, alloc;
}
strbuf;

static void
sb_cat(strbuf * b, const char * t)
{
    size_t l = strlen(t);
    if (b->len + l + 1 > b->alloc)
    {
        b->alloc = 2 * (b->len + l + 1);
        b->s = flint_realloc(b->s, b->alloc);
    }
    memcpy(b->s + b->len, t, l + 1);
    b->len += l;
}

static void
sb_slong(strbuf * b, slong x)
{
    char t[32];
    flint_sprintf(t, "%wd", x);
    sb_cat(b, t);
}

static void
sb_poly_summary(strbuf * b, const fmpz_poly_t f)
{
    uint64_t hash = UINT64_C(0xcbf29ce484222325);
    for (slong i = 0; i < fmpz_poly_length(f); i++)
    {
        char * str = fmpz_get_str(NULL, 10, f->coeffs + i);
        for (char * c = str; ; c++)
        {
            unsigned char byte = (*c == '\0') ? ',' : (unsigned char) *c;
            hash ^= byte;
            hash *= UINT64_C(0x100000001b3);
            if (*c == '\0')
            {
                break;
            }
        }
        flint_free(str);
    }
    char t[64];
    flint_sprintf(t, "%wd 0x%016llx", fmpz_poly_degree(f), (unsigned long long) hash);
    sb_cat(b, t);
}

/* the result of the numerical part of the tower: per level, the summaries of the m Hecke
   numerators and V' (base; the bottom polynomial at level 0) and of the Kummer data (extra,
   each preceded by ", "; empty without Kummer data) */
#define MAX_LEVELS 64
typedef struct
{
    int ok;
    slong levels;
    slong degs[MAX_LEVELS];
    int weber;
    int kummer[MAX_LEVELS];
    char * base[MAX_LEVELS];
    char * extra[MAX_LEVELS];
}
tower_result;

static void
tower_result_clear(tower_result * r)
{
    if (r->ok)
        for (slong lev = 0; lev < r->levels; lev++)
        {
            flint_free(r->base[lev]);
            flint_free(r->extra[lev]);
        }
}

/* the line's right-hand side, as Malachite's test_util tower_numerics_summary writes it */
static void
sb_tower_result(strbuf * b, const tower_result * r)
{
    if (!r->ok)
    {
        sb_cat(b, "None");
        return;
    }
    sb_cat(b, "degs [");
    for (slong lev = 0; lev < r->levels; lev++)
    {
        if (lev > 0)
            sb_cat(b, ", ");
        sb_slong(b, r->degs[lev]);
    }
    sb_cat(b, r->weber ? "], weber true, kummer [" : "], weber false, kummer [");
    for (slong lev = 0; lev < r->levels; lev++)
    {
        if (lev > 0)
            sb_cat(b, ", ");
        sb_cat(b, r->kummer[lev] ? "true" : "false");
    }
    sb_cat(b, "], w [");
    for (slong lev = 0; lev < r->levels; lev++)
    {
        if (lev > 0)
            sb_cat(b, ", ");
        sb_cat(b, "[");
        sb_cat(b, r->base[lev]);
        sb_cat(b, r->extra[lev]);
        sb_cat(b, "]");
    }
    sb_cat(b, "]");
}

/* ---- copied from ecpp/tower.c, FLINT 3.7.0-dev ---- */

/*
    Subproduct tree for P = prod_k (X - y_k) and the Lagrange numerators
    W_j = sum_k c_{j,k} prod_{l != k} (X - y_l), j < m: for a split
    S = S1 u S2, P = P1 P2 and W = W1 P2 + W2 P1. Products only, so the
    error bounds stay tight (synthetic division by X - y_k loses a number
    of bits proportional to the height at each step).
*/
static void
_hecke_tree(acb_poly_t P, acb_poly_struct * W, slong m, acb_srcptr ys,
                        const acb_struct * const * cs, slong lo, slong hi, slong prec)
{
    slong j;

    if (hi - lo == 1)
    {
        acb_t t;
        acb_init(t);
        acb_poly_zero(P);
        acb_poly_set_coeff_si(P, 1, 1);
        acb_neg(t, ys + lo);
        acb_poly_set_coeff_acb(P, 0, t);
        for (j = 0; j < m; j++)
        {
            acb_poly_zero(W + j);
            acb_poly_set_coeff_acb(W + j, 0, cs[j] + lo);
        }
        acb_clear(t);
    }
    else
    {
        slong mid = lo + (hi - lo) / 2;
        acb_poly_t P1, P2, T;
        acb_poly_struct * W1 = flint_malloc(m * sizeof(acb_poly_struct));
        acb_poly_struct * W2 = flint_malloc(m * sizeof(acb_poly_struct));
        acb_poly_init(P1); acb_poly_init(P2); acb_poly_init(T);
        for (j = 0; j < m; j++)
        {
            acb_poly_init(W1 + j);
            acb_poly_init(W2 + j);
        }
        _hecke_tree(P1, W1, m, ys, cs, lo, mid, prec);
        _hecke_tree(P2, W2, m, ys, cs, mid, hi, prec);
        acb_poly_mul(P, P1, P2, prec);
        for (j = 0; j < m; j++)
        {
            acb_poly_mul(W + j, W1 + j, P2, prec);
            acb_poly_mul(T, W2 + j, P1, prec);
            acb_poly_add(W + j, W + j, T, prec);
        }
        for (j = 0; j < m; j++)
        {
            acb_poly_clear(W1 + j);
            acb_poly_clear(W2 + j);
        }
        flint_free(W1); flint_free(W2);
        acb_poly_clear(P1); acb_poly_clear(P2); acb_poly_clear(T);
    }
}

/*
    Kummer data for a level of prime degree p >= 5. The extension
    L_{i-1} = L_i(x) is cyclic, generated by sigma (the class group element
    of order p), with conjugates x_k = sigma^k(x). For a primitive p-th
    root of unity zeta the Lagrange resolvent theta_zeta = sum_k zeta^k x_k
    satisfies sigma(theta_zeta) = zeta^{-1} theta_zeta, so
    A = theta_zeta^p and, for 2 <= s <= p-1, beta_s = theta_{zeta^s}
    theta_zeta^{p-s} are algebraic integers in L_i(zeta) = L_i + L_i zeta
    + ... + L_i zeta^{p-2}. Their coordinates (times p^{p-1}, to clear the
    denominators of the power basis of zeta) are algebraic integers of
    L_i, hence have Hecke forms like the coefficients of the relative
    polynomial; they are recovered from the values at the p-1 primitive
    roots by solving a small linear system. Modulo n with p | n-1 the
    level is then descended with one p-th root: theta = A^{1/p},
    theta_s = beta_s theta^s / A, and x = (tr + sum_s theta_s)/p where
    tr = theta_1 is the trace, instead of a root of a degree-p polynomial.
    The polynomial is kept for the other n.

    Layout of W[lev]: [0, p) coefficients of the relative polynomial,
    [p] V', then p-1 coordinates of A, then (p-2)(p-1) coordinates of
    b_2, ..., b_{p-1}.
*/
static slong
_level_size(slong p)
{
    if (p < 5)
        return p + 1;
    return p + 1 + 2 * ((p - 1) + (p - 2) * (p - 1));
}

/* the Kummer numerators have coefficients in K = Q(sqrt D), stored as two
   integer polynomials: coefficient = (u + v sqrt D) / 2 */
#define KUMMER_A(p, j) ((p) + 1 + 2 * (j))
#define KUMMER_B(p, s, j) ((p) + 1 + 2 * (((p) - 1) + ((s) - 2) * ((p) - 1) + (j)))

/*
    Given the p roots x_0..x_{p-1} of a block, the values, at the coset,
    of the p-1 coordinates of A and of the b_s (s = 2..p-1): out has
    (p-1) + (p-2)(p-1) entries. Minv is the inverse of the (p-1) x (p-1)
    matrix [zeta^{s j}], s = 1..p-1, j = 0..p-2.
*/
static void
_kummer_values(acb_ptr out, acb_srcptr x, slong p, const acb_mat_t Minv, slong prec)
{
    acb_ptr theta = _acb_vec_init(p), vals = _acb_vec_init(p - 1), zeta = _acb_vec_init(p);
    acb_t t;
    slong u, k, s, j;

    acb_init(t);
    /* zeta[u] = exp(2 pi i u / p) */
    _acb_vec_unit_roots(zeta, p, p, prec);
    /* theta_u = sum_k zeta^{u k} x_k */
    for (u = 0; u < p; u++)
    {
        acb_zero(theta + u);
        for (k = 0; k < p; k++)
            acb_addmul(theta + u, zeta + (u * k) % p, x + k, prec);
    }
    /* A at the primitive roots: theta_u^p, u = 1..p-1 -> coordinates */
    for (u = 1; u < p; u++)
        acb_pow_ui(vals + u - 1, theta + u, p, prec);
    for (j = 0; j < p - 1; j++)
    {
        acb_zero(out + j);
        for (u = 1; u < p; u++)
            acb_addmul(out + j, acb_mat_entry(Minv, j, u - 1), vals + u - 1, prec);
    }
    /* scaled by p^{p-1}: the coordinates in the power basis of zeta have
       denominators dividing a power of p */
    acb_set_si(t, p);
    acb_pow_ui(t, t, p - 1, prec);
    for (j = 0; j < p - 1; j++)
        acb_mul(out + j, out + j, t, prec);
    /* beta_s = theta_{zeta^s} theta_zeta^{p-s} (an algebraic integer, unlike
       theta_{zeta^s} / theta_zeta^s) at the primitive root zeta^u */
    for (s = 2; s < p; s++)
    {
        for (u = 1; u < p; u++)
        {
            acb_pow_ui(vals + u - 1, theta + u, p - s, prec);
            acb_mul(vals + u - 1, vals + u - 1, theta + ((u * s) % p), prec);
        }
        for (j = 0; j < p - 1; j++)
        {
            acb_ptr o = out + (p - 1) + (s - 2) * (p - 1) + j;
            acb_zero(o);
            for (u = 1; u < p; u++)
                acb_addmul(o, acb_mat_entry(Minv, j, u - 1), vals + u - 1, prec);
            acb_mul(o, o, t, prec);
        }
    }
    acb_clear(t);
    _acb_vec_clear(theta, p);
    _acb_vec_clear(vals, p - 1);
    _acb_vec_clear(zeta, p);
}

/* rounds an acb polynomial with coefficients (u + v sqrt D) / 2 in O_K into
   the integer polynomials u, v; sqrtD = i sqrt|D|; 0 if not identified */
static int
_acb_poly_get_K_poly(fmpz_poly_t u, fmpz_poly_t v, const acb_poly_t p, const acb_t sqrtD, slong prec)
{
    slong i, len = acb_poly_length(p);
    fmpz_t c;
    arb_t t;
    int ok = 1;

    fmpz_init(c);
    arb_init(t);
    fmpz_poly_zero(u);
    fmpz_poly_zero(v);
    for (i = 0; i < len && ok; i++)
    {
        const acb_struct * z = acb_poly_get_coeff_ptr((acb_poly_struct *) p, i);
        arb_mul_2exp_si(t, acb_realref(z), 1);
        if (!arb_get_unique_fmpz(c, t))
            ok = 0;
        else
        {
            fmpz_poly_set_coeff_fmpz(u, i, c);
            arb_div(t, acb_imagref(z), acb_imagref(sqrtD), prec);
            arb_mul_2exp_si(t, t, 1);
            if (!arb_get_unique_fmpz(c, t))
                ok = 0;
            else
                fmpz_poly_set_coeff_fmpz(v, i, c);
        }
    }
    fmpz_clear(c);
    arb_clear(t);
    return ok;
}

/* rounds an acb polynomial with integer coefficients; 0 if not identified */
static int
_acb_poly_get_fmpz_poly(fmpz_poly_t r, const acb_poly_t p)
{
    slong i, len = acb_poly_length(p);
    fmpz_t c;
    int ok = 1;

    fmpz_init(c);
    fmpz_poly_zero(r);
    for (i = 0; i < len && ok; i++)
    {
        const acb_struct * z = acb_poly_get_coeff_ptr((acb_poly_struct *) p, i);
        if (!arb_contains_zero(acb_imagref(z)) || !arb_get_unique_fmpz(c, acb_realref(z)))
            ok = 0;
        else
            fmpz_poly_set_coeff_fmpz(r, i, c);
    }
    fmpz_clear(c);
    return ok;
}


/*
    The residue class computations on D below use |D| = -D (a positive
    number) and shifts and masks rather than the division and remainder of
    a negative slong: the 32-bit build with gcc 15.2 on Alpine took the
    Weber path for D = -4047 with the latter (D % 4 != 0 being false),
    which no sanitizer or other compiler reproduces.
*/
static int
_weber_ok(slong D)
{
    ulong m;
    if (D >= 0 || (((ulong) (-D)) & 3) != 0)
        return 0;
    m = (((ulong) (-D)) >> 2) & 7;
    return (m == 1 || m == 2 || m == 3 || m == 5 || m == 6 || m == 7);
}

/* the height factor 72 / e */
static double
_weber_factor(slong D)
{
    ulong m8 = (((ulong) (-D)) >> 2) & 7;
    slong e = (m8 == 5) ? 4 : (m8 == 3 || m8 == 7) ? 1 : 2;
    if (((ulong) (-D)) % 3 == 0)
        e *= 3;
    return 72.0 / e;
}


static void
_tower_numerics(tower_result * out, slong D, int flags, int kummer_retry_limit)
{
    qfb * forms;
    slong h, levels, i, k, lev, prec;
    slong * perm, * degs;
    fmpz_poly_struct ** W;      /* W[lev][0..d] : level lev's Hecke forms, W[0][0] bottom */
    int * kummer;               /* level has the Kummer data */
    acb_ptr roots;
    arb_t sqrtD;
    acb_t z;
    double lgh;
    int success = 0, kummer_retries = 0;
    int weber = _weber_ok(D) && !(flags & ECPP_TOWER_J);
    /* the invariant is only a class invariant for D = 0 mod 4 */
    if (weber && (((ulong) (-D)) & 3) != 0)
        weber = 0;
    /* the Kummer data (and its retries) only pay when a powering of a
       degree-p polynomial is expensive, i.e. for large n; the cost model
       in disc.c prices the descents accordingly */
    int want_kummer = (flags & ECPP_TOWER_KUMMER) != 0;

    h = qfb_reduced_forms(&forms, D);
    /* (oracle: no tower for h <= 1; the prover reads j off H_D when h = 1) */
    if (h <= 1)
    {
        out->ok = 0;
        if (h == 1)
            qfb_array_clear(&forms, h);
        return;
    }

    perm = flint_malloc(h * sizeof(slong));
    degs = flint_malloc((FLINT_BIT_COUNT(h) + 2) * sizeof(slong));
#ifdef ECPP_PROFILE
    {
        double t0 = _tnow();
        levels = _classgroup_series(perm, degs, forms, h, D);
        ecpp_tower_prof[0] += _tnow() - t0;
        ecpp_tower_count++; ecpp_tower_hsum += h;
    }
#else
    levels = _classgroup_series(perm, degs, forms, h, D);
#endif
    if (levels == 0)
    {
        out->ok = 0;
        goto cleanup_forms;
    }

    W = flint_malloc(levels * sizeof(fmpz_poly_struct *));
    kummer = flint_calloc(levels, sizeof(int));
    for (lev = 0; lev < levels; lev++)
    {
        slong nd = (lev == 0) ? 1 : _level_size(degs[lev]);
        W[lev] = flint_malloc(nd * sizeof(fmpz_poly_struct));
        for (i = 0; i < nd; i++)
            fmpz_poly_init(W[lev] + i);
        if (lev > 0)
            kummer[lev] = 0;
    }

    /*
        Precision. The Lagrange numerators of the Hecke forms are sums of
        terms of the size of V times the coefficients, with heavy
        cancellation, and this happens at every level: in practice about
        six times the height of H_D is needed (with j as the invariant;
        class invariants of smaller height would reduce this in proportion,
        which is what makes class numbers in the hundreds affordable in
        Enge's CM library).
    */
    lgh = 0.0;
    for (i = 0; i < h; i++)
        lgh += 1.0 / fmpz_get_d(forms[i].a);
    prec = 3.141593 * sqrt((double) -D) * lgh * 1.442696 * 1.5 / (weber ? _weber_factor(D) : 1.0) + 64 + 4 * h;

    roots = _acb_vec_init(h);
    arb_init(sqrtD);
    acb_init(z);

    for (;;)
    {
        slong num = h;      /* number of roots at the current level */
        int kummer_failed = 0;
        acb_ptr ys = _acb_vec_init(h);
        acb_poly_t U, V, T, lin;
        acb_poly_init(U); acb_poly_init(V); acb_poly_init(T); acb_poly_init(lin);

#ifdef ECPP_PROFILE
        double tj0 = _tnow();
#endif
        /* j-values in class group order */
        arb_set_si(sqrtD, -D);
        arb_sqrt(sqrtD, sqrtD, prec);
        for (i = 0; i < h; i++)
        {
            const qfb * f = forms + perm[i];
            if (weber)
                _weber_value(roots + i, fmpz_get_si(f->a), fmpz_get_si(f->b), D, prec);
            else
            {
                arb_set_fmpz(acb_realref(z), f->b);
                arb_neg(acb_realref(z), acb_realref(z));
                arb_set(acb_imagref(z), sqrtD);
                acb_div_fmpz(z, z, f->a, prec);
                acb_mul_2exp_si(z, z, -1);
                acb_modular_j(roots + i, z, prec);
            }
        }

        if (0)
            flint_printf("ecpp: tower for D = %wd, h = %wd, %wd levels, precision %wd (%s)\n",
                    D, h, levels, prec, weber ? "Weber" : "j");
#ifdef ECPP_PROFILE
        ecpp_tower_prof[1] += _tnow() - tj0;
        tj0 = _tnow();
#endif
        success = 1;
        for (lev = levels - 1; lev >= 1 && success; lev--)
        {
            slong m = degs[lev], nn = num / m, jj, found = -1;
            acb_poly_struct * Us = flint_malloc(nn * sizeof(acb_poly_struct));

            for (k = 0; k < nn; k++)
            {
                acb_poly_init(Us + k);
                acb_poly_product_roots(Us + k, roots + m * k, m, prec);
            }
            /* a generator among the coefficients, the trace first */
            for (jj = m - 1; jj >= 0 && found < 0; jj--)
            {
                int distinct = 1;
                for (k = 0; k < nn && distinct; k++)
                    acb_poly_get_coeff_acb(ys + k, Us + k, jj);
                for (k = 1; k < nn && distinct; k++)
                {
                    /* equal up to rounding? compare with a margin */
                    acb_sub(z, ys + 0, ys + k, prec);
                    if (acb_contains_zero(z))
                        distinct = 0;
                }
                if (distinct)
                    found = jj;
            }
            if (found < 0)
            {
                success = 0;
            }
            else
            {
                /* V = prod (X - y_k) and the Hecke numerators of the
                   coefficients c_{jj,k} of the U_k, by a subproduct tree */
                /* Kummer vectors: their numerators are larger than the
                   polynomial ones, so only where the numerics are cheap */
                slong nk = (m >= 5 && (weber || h <= 64) && want_kummer) ? (m - 1) + (m - 2) * (m - 1) : 0;
                slong nv = m + nk;
                acb_ptr * cs = flint_malloc(nv * sizeof(acb_ptr));
                acb_poly_struct * Ws = flint_malloc(nv * sizeof(acb_poly_struct));
                for (jj = 0; jj < nv; jj++)
                {
                    cs[jj] = _acb_vec_init(nn);
                    acb_poly_init(Ws + jj);
                }
                for (jj = 0; jj < m; jj++)
                    for (k = 0; k < nn; k++)
                        acb_poly_get_coeff_acb(cs[jj] + k, Us + k, jj);
                if (nk > 0)
                {
                    acb_mat_t Mz, Minv;
                    acb_ptr vals = _acb_vec_init(nk);
                    acb_t t;
                    slong u;
                    acb_ptr zm = _acb_vec_init(m);
                    acb_init(t);
                    acb_mat_init(Mz, m - 1, m - 1);
                    acb_mat_init(Minv, m - 1, m - 1);
                    /* zm[k] = exp(2 pi i k / m) */
                    _acb_vec_unit_roots(zm, m, m, prec);
                    for (u = 1; u < m; u++)
                        for (jj = 0; jj < m - 1; jj++)
                            acb_set(acb_mat_entry(Mz, u - 1, jj), zm + (u * jj) % m);
                    _acb_vec_clear(zm, m);
                    acb_mat_inv(Minv, Mz, prec);
                    for (k = 0; k < nn; k++)
                    {
                        _kummer_values(vals, roots + m * k, m, Minv, prec);
                        for (jj = 0; jj < nk; jj++)
                            acb_set(cs[m + jj] + k, vals + jj);
                    }
                    acb_clear(t);
                    _acb_vec_clear(vals, nk);
                    acb_mat_clear(Mz);
                    acb_mat_clear(Minv);
                }
                _hecke_tree(V, Ws, nv, ys, (const acb_struct * const *) cs, 0, nn, prec);
                if (!_acb_poly_get_fmpz_poly(W[lev] + m, V))   /* temporarily V */
                    success = 0;
                for (jj = 0; jj < m && success; jj++)
                    if (!_acb_poly_get_fmpz_poly(W[lev] + jj, Ws + jj))
                        success = 0;
                /* the Kummer data may fail to be integral (e.g. zeta in L_i):
                   then only the polynomial is kept */
                kummer[lev] = (nk > 0);
                if (kummer[lev])
                {
                    acb_t sD;
                    acb_init(sD);
                    arb_zero(acb_realref(sD));
                    arb_set(acb_imagref(sD), sqrtD);
                    for (jj = 0; jj < nk && kummer[lev]; jj++)
                        if (!_acb_poly_get_K_poly(W[lev] + m + 1 + 2 * jj, W[lev] + m + 2 + 2 * jj,
                                                    Ws + m + jj, sD, prec))
                        {
                            kummer[lev] = 0;
                            kummer_failed = 1;
                            if (0)
                                flint_printf("ecpp: Kummer data not identified at degree %wd (precision %wd)\n", m, prec);
                        }
                    acb_clear(sD);
                }
                for (jj = 0; jj < nv; jj++)
                {
                    _acb_vec_clear(cs[jj], nn);
                    acb_poly_clear(Ws + jj);
                }
                flint_free(cs);
                flint_free(Ws);
                if (success)
                {
                    /* W[lev][m] = V' */
                    fmpz_poly_derivative(W[lev] + m, W[lev] + m);
                    /* the conjugates of y are the roots of the next level */
                    for (k = 0; k < nn; k++)
                        acb_set(roots + k, ys + k);
                    num = nn;
                }
            }
            for (k = 0; k < nn; k++)
                acb_poly_clear(Us + k);
            flint_free(Us);
        }
        if (success)
        {
            acb_poly_product_roots(V, roots, num, prec);
            if (!_acb_poly_get_fmpz_poly(W[0] + 0, V))
                success = 0;
        }

        acb_poly_clear(U); acb_poly_clear(V); acb_poly_clear(T); acb_poly_clear(lin);
        _acb_vec_clear(ys, h);
#ifdef ECPP_PROFILE
        ecpp_tower_prof[2] += _tnow() - tj0;
        if (!success || kummer_failed) ecpp_tower_retries++;
#endif

        /* the Kummer numerators are larger than the polynomial ones: a
           couple of retries at higher precision before giving them up */
        if (success && (!kummer_failed || kummer_retries >= kummer_retry_limit))
            break;
        if (success)
        {
            kummer_retries++;
            prec = 2 * prec + 64;
            continue;
        }
        if (prec > 40 * (3.141593 * sqrt((double) -D) * lgh * 1.442696 + 1000))
            break;
        prec = prec * 3 / 2 + 64;
    }
    /* (oracle: the descent modulo n is not part of this mode; record the numerical data) */
    out->ok = success;
    if (success)
    {
        out->levels = levels;
        out->weber = weber;
        for (lev = 0; lev < levels; lev++)
        {
            slong nb = (lev == 0) ? 1 : degs[lev] + 1;
            strbuf base = {NULL, 0, 0}, extra = {NULL, 0, 0};
            sb_cat(&base, "");
            sb_cat(&extra, "");
            out->degs[lev] = degs[lev];
            out->kummer[lev] = kummer[lev];
            for (i = 0; i < nb; i++)
            {
                if (i > 0)
                    sb_cat(&base, ", ");
                sb_poly_summary(&base, W[lev] + i);
            }
            if (lev > 0 && kummer[lev])
                for (i = nb; i < _level_size(degs[lev]); i++)
                {
                    sb_cat(&extra, ", ");
                    sb_poly_summary(&extra, W[lev] + i);
                }
            out->base[lev] = base.s;
            out->extra[lev] = extra.s;
        }
    }

    _acb_vec_clear(roots, h);
    arb_clear(sqrtD);
    acb_clear(z);
    for (lev = 0; lev < levels; lev++)
    {
        slong nd = (lev == 0) ? 1 : _level_size(degs[lev]);
        for (i = 0; i < nd; i++)
            fmpz_poly_clear(W[lev] + i);
        flint_free(W[lev]);
    }
    flint_free(W);
    flint_free(kummer);
cleanup_forms:
    flint_free(perm);
    flint_free(degs);
    qfb_array_clear(&forms, h);
}

/* ---- end of the copy ---- */

/* Reads the Kummer flags "kummer [<bool>, ...]" of a Malachite line; returns the count, or -1. */
static slong
read_kummer_flags(int * flags, slong max, const char * line)
{
    const char * p = strstr(line, ", kummer [");
    if (p == NULL)
        return -1;
    p += strlen(", kummer [");
    slong n = 0;
    while (*p != ']')
    {
        if (n > 0 && !expect(&p, ", "))
            return -1;
        if (n == max || !read_bool_at(flags + n, &p))
            return -1;
        n++;
    }
    return n;
}

/*
    Whether a level's Kummer data is identified depends on the precision schedule and on how
    error is bounded (FLINT's balls, Malachite's fixed point with a 2^-32 margin), so the flags may
    differ. Everything else is compared exactly. Where Malachite has data and FLINT dropped it, the
    data must equal FLINT's with up to 4 Kummer retries at doubled precision; where Malachite
    dropped data that FLINT has, the level is compared without it.
*/
static int
check_ecpp_tower_numerics_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong d;
    int kummer, force_j;
    if (!(expect(&p, "ecpp_tower_numerics(") && read_slong_at(&d, &p) && d < 0
        && expect(&p, ", ") && read_bool_at(&kummer, &p) && expect(&p, ", ")
        && read_bool_at(&force_j, &p) && expect(&p, ") = ")))
    {
        flint_printf("error in ecpp_tower_numerics test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    int flags = (kummer ? ECPP_TOWER_KUMMER : 0) | (force_j ? ECPP_TOWER_J : 0);
    tower_result r1, r4;
    r1.ok = 0;
    r4.ok = 0;
    _tower_numerics(&r1, d, flags, 1);
    int ours[MAX_LEVELS];
    slong nf = read_kummer_flags(ours, MAX_LEVELS, p);
    int need_r4 = 0;
    if (r1.ok && nf == r1.levels)
        for (slong lev = 0; lev < nf; lev++)
            if (ours[lev] && !r1.kummer[lev])
                need_r4 = 1;
    if (need_r4)
        _tower_numerics(&r4, d, flags, 4);
    /* the expected line: FLINT's, with each level's Kummer data taken from the side that has it */
    tower_result e = r1;
    char * empty = "";
    if (r1.ok && nf == r1.levels)
        for (slong lev = 0; lev < nf; lev++)
        {
            if (!ours[lev] && r1.kummer[lev])
            {
                kummer_only_flint += 1;
                e.kummer[lev] = 0;
                e.extra[lev] = empty;
            }
            else if (ours[lev] && !r1.kummer[lev] && r4.ok && r4.kummer[lev])
            {
                kummer_only_malachite += 1;
                e.kummer[lev] = 1;
                e.extra[lev] = r4.extra[lev];
            }
        }
    strbuf b = {NULL, 0, 0};
    sb_cat(&b, "");
    sb_tower_result(&b, &e);
    tower_checked += 1;
    int result = 0;
    if (strcmp(p, b.s) != 0)
    {
        flint_printf("error in ecpp_tower_numerics test, line %d. FLINT: %s\n  %s\n", line_number,
            b.s, line);
        result = 1;
    }
    flint_free(b.s);
    tower_result_clear(&r1);
    tower_result_clear(&r4);
    return result;
}

int
run_ecpp_tower_numerics(const char * arg)
{
    tower_checked = 0;
    kummer_only_malachite = 0;
    kummer_only_flint = 0;
    int result = for_each_line(arg, check_ecpp_tower_numerics_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("ecpp_tower_numerics", tower_checked))
    {
        return 1;
    }
    flint_printf("ecpp_tower_numerics: %ld lines (Kummer data only in Malachite, verified: %ld "
        "levels; only in FLINT: %ld levels)\n", tower_checked, kummer_only_malachite,
        kummer_only_flint);
    return 0;
}
