/*
    Copyright © 2026 Mikhail Hogrefe

    Uses code adopted from the FLINT Library (_nsystem_entry and _weber_value, which are static in
    ecpp/tower.c, FLINT 3.7.0-dev).

         Copyright © 2026 Fredrik Johansson

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs the fixed-point class polynomial numerics of Malachite's ECPP prover against FLINT's
    complex ball arithmetic. A Malachite value at precision p is a pair of integer mantissas (re,
    im) standing for (re + im i) / 2^p; a line passes if each mantissa is within 1 of 2^p times the
    corresponding part of FLINT's value, computed with enough precision that its radius is
    negligible (and counted against the tolerance).

    - ecpp_fixed_pi: `ecpp_fixed_pi(p) = m` against arb_const_pi.
    - ecpp_complex_exp: `ecpp_complex_exp(re, im, p) = (re', im')` against acb_exp.
    - ecpp_eta: `ecpp_eta(a, b, d, p) = (re, im)` against acb_modular_eta at (-b + sqrt(d)) / (2a).
    - ecpp_j: `ecpp_j(a, b, d, p) = (re, im)` against acb_modular_j at the same point.
    - ecpp_weber_value: `ecpp_weber_value(a, b, d, p) = (re, im)` against _weber_value, copied
      below from ecpp/tower.c.
    - ecpp_hilbert_class_poly: `ecpp_hilbert_class_poly(d) = <degree> 0x<hash>` against
      acb_modular_hilbert_class_poly: the degree (-1 for the zero polynomial) and an FNV-1a hash of
      the decimal strings of the coefficients, in ascending order, each followed by a comma, as
      Malachite's test_util integer_polynomial_summary writes them. This mode compares exactly.
    - ecpp_class_poly_genus: `ecpp_class_poly_genus(D, [p_1^*, ...], [sqrt_1, ...], n) = None` or
      `= [c_0, ..., c_o]` against ecpp_class_poly_genus modulo the prime n, compared exactly.
      ecpp_class_poly_genus passes 2^{g+1} and the products of the |p_i^*| to fmpz_mod_inv without
      reducing them modulo n, which gives wrong inverses (or crashes) when they are not below n; the
      prover's n are far larger than |D|, but for n <= max(|D|, 2^{g+1}) the line is checked
      instead by the defining properties: F is monic of degree h / 2^{g-1} and divides the Hilbert
      class polynomial (acb_modular_hilbert_class_poly) modulo n. See
      pending-bug-reports/flint-ecpp-class-poly-genus-unreduced-inverse.md.

    All seven modes are strict: a nonempty line of any other shape is an error, and so is an input in
    which no line was checked.
*/

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpq.h>
#include <flint/ulong_extras.h>
#include <flint/arb.h>
#include <flint/acb.h>
#include <flint/acb_modular.h>
#include <flint/fmpz_poly.h>
#include <flint/fmpz_vec.h>
#include <flint/fmpz_mod.h>
#include <flint/fmpz_mod_poly.h>
#include <flint/ecpp.h>
#include <stdint.h>

#include "oracle.h"

static long numerics_checked = 0;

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
read_slong_at(slong * x, const char ** p)
{
    fmpz_t y;
    fmpz_init(y);
    int ok = read_fmpz_at(y, p) && fmpz_fits_si(y);
    if (ok)
    {
        *x = fmpz_get_si(y);
    }
    fmpz_clear(y);
    return ok;
}

/* Reads "(re, im)" followed by the end of the line. */
static int
read_pair_at(fmpz_t re, fmpz_t im, const char ** p)
{
    return expect(p, "(") && read_fmpz_at(re, p) && expect(p, ", ") && read_fmpz_at(im, p)
        && strcmp(*p, ")") == 0;
}

/* Whether |x 2^p - m| <= 1, counting the radius of x. */
static int
mantissa_ok(const fmpz_t m, const arb_t x, slong p, slong prec)
{
    arb_t t;
    arf_t bound;
    arb_init(t);
    arf_init(bound);
    arb_mul_2exp_si(t, x, p);
    arb_sub_fmpz(t, t, m, prec);
    arb_get_abs_ubound_arf(bound, t, 30);
    int ok = arf_cmp_si(bound, 1) <= 0;
    arb_clear(t);
    arf_clear(bound);
    return ok;
}

/* A working precision for FLINT: the mantissas' bits, plus 64. */
static slong
oracle_prec(const fmpz_t re, const fmpz_t im, slong p)
{
    slong b = FLINT_MAX(fmpz_bits(re), fmpz_bits(im));
    return FLINT_MAX(b, p) + 64;
}

static int
report(const char * mode, int line_number, const acb_t z, const char * line)
{
    flint_printf("error in %s test, line %d. FLINT: ", mode, line_number);
    acb_printn(z, 40, 0);
    flint_printf("\n  %s\n", line);
    return 1;
}

/* tau = (-b + sqrt(d)) / (2a) */
static void
cm_point(acb_t tau, slong a, slong b, slong d, slong prec)
{
    arb_set_si(acb_realref(tau), -b);
    arb_set_si(acb_imagref(tau), -d);
    arb_sqrt(acb_imagref(tau), acb_imagref(tau), prec);
    acb_div_si(tau, tau, 2 * a, prec);
}

/*
    FLINT's n_gcd is inline and calls GMP's mpn_gcd_11, which the oracle does not link directly; the
    copied functions below use this word gcd instead.
*/
static ulong
oracle_n_gcd(ulong x, ulong y)
{
    while (y != 0)
    {
        ulong t = x % y;
        x = y;
        y = t;
    }
    return x;
}

#define n_gcd oracle_n_gcd

/* Copied from ecpp/tower.c, FLINT 3.7.0-dev, where it is static. */
static void
_nsystem_entry(slong * a, slong * b, slong N, slong b0, slong D)
{
    slong c = (*b * *b - D) / (4 * *a);
    slong x, y, ap, bp, u, v, k, r, s;
    ulong g;
    ulong Ninv;

    /* Q(x, y) coprime to N, |x|, |y| small: try (1,0), (0,1), then a grid */
    ap = 0; x = 1; y = 0;
    for (r = 0; r <= 8 && n_gcd(FLINT_UABS(ap), N) != 1; r++)
    {
        for (s = -r; s <= r && (r == 0 || n_gcd(FLINT_UABS(ap), N) != 1); s++)
        {
            x = (r == 0) ? 1 : r;
            y = (r == 0) ? 0 : s;
            if (n_gcd(FLINT_ABS(x), FLINT_ABS(y)) != 1)
                continue;
            ap = *a * x * x + *b * x * y + c * y * y;
            if (n_gcd(FLINT_UABS(ap), N) == 1)
                break;
            x = s; y = r;   /* the pair (s, r) as well */
            if (n_gcd(FLINT_ABS(x), FLINT_ABS(y)) != 1)
                continue;
            ap = *a * x * x + *b * x * y + c * y * y;
        }
    }
    if (n_gcd(FLINT_UABS(ap), N) != 1)
        return;     /* not reached for primitive forms; leave the form alone */

    /* complete (x, y) to [[x, u], [y, v]] with x v - y u = 1 */
    {
        fmpz_t gg, uu, vv, xx, yy;
        fmpz_init(gg); fmpz_init(uu); fmpz_init(vv);
        fmpz_init_set_si(xx, x); fmpz_init_set_si(yy, y);
        fmpz_xgcd(gg, vv, uu, xx, yy);      /* vv x + uu y = 1 */
        v = fmpz_get_si(vv);
        u = -fmpz_get_si(uu);               /* x v - y u = x v + y (-u) */
        fmpz_clear(gg); fmpz_clear(uu); fmpz_clear(vv); fmpz_clear(xx); fmpz_clear(yy);
    }
    /* b' = 2 a x u + b (x v + y u) + 2 c y v */
    bp = 2 * *a * x * u + *b * (x * v + y * u) + 2 * c * y * v;

    /* translate: k = (b0 - b')/2 * a'^{-1} mod N */
    k = (b0 - bp) / 2;
    k %= N;
    if (k < 0)
        k += N;

    Ninv = n_preinvert_limb(N);
    g = n_invmod(n_mod2_preinv(FLINT_UABS(ap), N, Ninv), N);
    if (ap < 0)
        g = n_negmod(g, N);
    k = (slong) n_mulmod2_preinv((ulong) k, g, N, Ninv);

    *a = ap;
    *b = bp + 2 * ap * k;
}

/* Copied from ecpp/tower.c, FLINT 3.7.0-dev, where it is static: g at the class of the form (a,
   b). */
/* not static: ecpp_tower.c uses it too */
void
_weber_value(acb_t g, slong a0, slong b0, slong D, slong prec)
{
    slong a = a0, b = b0, m = (slong) (((ulong) (-D)) >> 2);
    acb_t tau, t, e1, e2;
    arb_t s2;

    _nsystem_entry(&a, &b, 48, 0, D);

    acb_init(tau); acb_init(t); acb_init(e1); acb_init(e2);
    arb_init(s2);
    arb_set_si(acb_realref(tau), -b);
    arb_set_si(acb_imagref(tau), -D);
    arb_sqrt(acb_imagref(tau), acb_imagref(tau), prec);
    acb_div_si(tau, tau, 2 * a, prec);
    arb_sqrt_ui(s2, 2, prec);

    acb_modular_eta(e2, tau, prec);
    if (m % 8 == 2 || m % 8 == 6)
    {
        /* f1 = eta(tau/2) / eta(tau) */
        acb_mul_2exp_si(t, tau, -1);
        acb_modular_eta(e1, t, prec);
        acb_div(g, e1, e2, prec);
        acb_mul(g, g, g, prec);
        acb_mul_arb(g, g, s2, prec);
        acb_mul_2exp_si(g, g, -1);
    }
    else
    {
        /* f = zeta_48^{-1} eta((tau+1)/2) / eta(tau) */
        acb_add_ui(t, tau, 1, prec);
        acb_mul_2exp_si(t, t, -1);
        acb_modular_eta(e1, t, prec);
        acb_div(g, e1, e2, prec);
        {
            /* zeta_48^{-1} = exp(-2 pi i / 48) = cos(pi/24) - i sin(pi/24) */
            fmpq_t x;
            fmpq_init(x);
            fmpq_set_si(x, -1, 24);
            arb_sin_cos_pi_fmpq(acb_imagref(t), acb_realref(t), x, prec);
            fmpq_clear(x);
        }
        acb_mul(g, g, t, prec);
        if (m % 8 == 5)
        {
            acb_mul(g, g, g, prec);
            acb_mul(g, g, g, prec);
            acb_mul_2exp_si(g, g, -1);
        }
        else if (m % 8 == 3)
        {
            /* g = f */
        }
        else if (m % 8 == 7)
        {
            acb_mul_arb(g, g, s2, prec);
            acb_mul_2exp_si(g, g, -1);
        }
        else
        {
            acb_mul(g, g, g, prec);
            acb_mul_arb(g, g, s2, prec);
            acb_mul_2exp_si(g, g, -1);
        }
    }
    if (((ulong) (-D)) % 3 == 0)
    {
        acb_mul(t, g, g, prec);
        acb_mul(g, g, t, prec);
    }
    if (m % 8 != 3 && m % 8 != 5 && n_jacobi_unsigned(2, FLINT_ABS(a)) == -1)
        acb_neg(g, g);

    acb_clear(tau); acb_clear(t); acb_clear(e1); acb_clear(e2);
    arb_clear(s2);
}

static int
check_ecpp_fixed_pi_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong prec_p;
    fmpz_t m;
    fmpz_init(m);
    int ok = expect(&p, "ecpp_fixed_pi(") && read_slong_at(&prec_p, &p) && prec_p >= 0
        && expect(&p, ") = ") && read_fmpz_at(m, &p) && *p == '\0';
    if (!ok)
    {
        fmpz_clear(m);
        return fail_line("ecpp_fixed_pi", line_number, "unrecognized line", line);
    }
    slong prec = prec_p + 64;
    arb_t x;
    arb_init(x);
    arb_const_pi(x, prec);
    numerics_checked += 1;
    int good = mantissa_ok(m, x, prec_p, prec);
    if (!good)
    {
        flint_printf("error in ecpp_fixed_pi test, line %d. FLINT: ", line_number);
        arb_printn(x, 40, 0);
        flint_printf("\n  %s\n", line);
    }
    arb_clear(x);
    fmpz_clear(m);
    return !good;
}

static int
check_ecpp_complex_exp_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong prec_p;
    fmpz_t zr, zi, re, im;
    fmpz_init(zr); fmpz_init(zi); fmpz_init(re); fmpz_init(im);
    int ok = expect(&p, "ecpp_complex_exp(") && read_fmpz_at(zr, &p) && expect(&p, ", ")
        && read_fmpz_at(zi, &p) && expect(&p, ", ") && read_slong_at(&prec_p, &p)
        && prec_p >= 0 && expect(&p, ") = ") && read_pair_at(re, im, &p);
    int result = 0;
    if (!ok)
    {
        result = fail_line("ecpp_complex_exp", line_number, "unrecognized line", line);
    }
    else
    {
        slong prec = oracle_prec(re, im, prec_p);
        acb_t z;
        acb_init(z);
        arb_set_fmpz(acb_realref(z), zr);
        arb_set_fmpz(acb_imagref(z), zi);
        acb_mul_2exp_si(z, z, -prec_p);
        acb_exp(z, z, prec);
        numerics_checked += 1;
        if (!mantissa_ok(re, acb_realref(z), prec_p, prec)
            || !mantissa_ok(im, acb_imagref(z), prec_p, prec))
        {
            result = report("ecpp_complex_exp", line_number, z, line);
        }
        acb_clear(z);
    }
    fmpz_clear(zr); fmpz_clear(zi); fmpz_clear(re); fmpz_clear(im);
    return result;
}

/* The modes on CM points: 0 = eta, 1 = j, 2 = Weber value. */
static int
check_cm_line(char * line, int line_number, const char * mode, int which)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char prefix[64];
    flint_sprintf(prefix, "%s(", mode);
    const char * p = line;
    slong a, b, d, prec_p;
    fmpz_t re, im;
    fmpz_init(re); fmpz_init(im);
    int ok = expect(&p, prefix) && read_slong_at(&a, &p) && expect(&p, ", ")
        && read_slong_at(&b, &p) && expect(&p, ", ") && read_slong_at(&d, &p)
        && expect(&p, ", ") && read_slong_at(&prec_p, &p) && prec_p >= 0 && expect(&p, ") = ")
        && read_pair_at(re, im, &p) && a > 0 && d < 0 && (b * b - d) % (4 * a) == 0;
    int result = 0;
    if (!ok)
    {
        result = fail_line(mode, line_number, "unrecognized line", line);
    }
    else
    {
        slong prec = oracle_prec(re, im, prec_p);
        acb_t z;
        acb_init(z);
        for (;;)
        {
            if (which == 2)
            {
                _weber_value(z, a, b, d, prec);
            }
            else
            {
                cm_point(z, a, b, d, prec);
                if (which == 0)
                {
                    acb_modular_eta(z, z, prec);
                }
                else
                {
                    acb_modular_j(z, z, prec);
                }
            }
            /* enough precision that the radius is far below an ulp of the mantissas, relatively or
               absolutely (for values near 0, such as j at D = -3) */
            if (acb_rel_accuracy_bits(z) >= (slong) FLINT_MAX(fmpz_bits(re), fmpz_bits(im)) + 40
                || (mag_cmp_2exp_si(arb_radref(acb_realref(z)), -prec_p - 40) <= 0
                    && mag_cmp_2exp_si(arb_radref(acb_imagref(z)), -prec_p - 40) <= 0)
                || prec > 20 * (oracle_prec(re, im, prec_p) + 1000))
            {
                break;
            }
            prec *= 2;
        }
        numerics_checked += 1;
        if (!mantissa_ok(re, acb_realref(z), prec_p, prec)
            || !mantissa_ok(im, acb_imagref(z), prec_p, prec))
        {
            result = report(mode, line_number, z, line);
        }
        acb_clear(z);
    }
    fmpz_clear(re); fmpz_clear(im);
    return result;
}

static int
check_ecpp_eta_line(char * line, int line_number)
{
    return check_cm_line(line, line_number, "ecpp_eta", 0);
}

static int
check_ecpp_j_line(char * line, int line_number)
{
    return check_cm_line(line, line_number, "ecpp_j", 1);
}

static int
check_ecpp_weber_value_line(char * line, int line_number)
{
    return check_cm_line(line, line_number, "ecpp_weber_value", 2);
}

static int
check_ecpp_hilbert_class_poly_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong d;
    int ok = expect(&p, "ecpp_hilbert_class_poly(") && read_slong_at(&d, &p) && expect(&p, ") = ");
    if (!ok)
    {
        return fail_line("ecpp_hilbert_class_poly", line_number, "unrecognized line", line);
    }
    fmpz_poly_t h;
    fmpz_poly_init(h);
    acb_modular_hilbert_class_poly(h, d);
    uint64_t hash = UINT64_C(0xcbf29ce484222325);
    for (slong i = 0; i < fmpz_poly_length(h); i++)
    {
        char * str = fmpz_get_str(NULL, 10, h->coeffs + i);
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
    char expected[64];
    flint_sprintf(expected, "%wd 0x%016llx", fmpz_poly_degree(h), (unsigned long long) hash);
    fmpz_poly_clear(h);
    numerics_checked += 1;
    if (strcmp(p, expected) != 0)
    {
        flint_printf("error in ecpp_hilbert_class_poly test, line %d. FLINT: %s\n  %s\n",
            line_number, expected, line);
        return 1;
    }
    return 0;
}

/* Reads "[x, y, ...]" (possibly empty) of up to max slongs; returns the count, or -1. */
static slong
read_slong_list(slong * xs, slong max, const char ** p)
{
    slong k = 0;
    if (!expect(p, "["))
    {
        return -1;
    }
    if (expect(p, "]"))
    {
        return 0;
    }
    for (;;)
    {
        if (k == max || !read_slong_at(xs + k, p))
        {
            return -1;
        }
        k++;
        if (expect(p, "]"))
        {
            return k;
        }
        if (!expect(p, ", "))
        {
            return -1;
        }
    }
}

/* Reads "[x, y, ...]" (possibly empty) of up to max fmpzs; returns the count, or -1. */
static slong
read_fmpz_list(fmpz * xs, slong max, const char ** p)
{
    slong k = 0;
    if (!expect(p, "["))
    {
        return -1;
    }
    if (expect(p, "]"))
    {
        return 0;
    }
    for (;;)
    {
        if (k == max || !read_fmpz_at(xs + k, p))
        {
            return -1;
        }
        k++;
        if (expect(p, "]"))
        {
            return k;
        }
        if (!expect(p, ", "))
        {
            return -1;
        }
    }
}

#define GENUS_MAX 16
#define GENUS_COEFFS_MAX 4096

static int
check_ecpp_class_poly_genus_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong d, pstar[GENUS_MAX];
    fmpz sqrts[GENUS_MAX];
    fmpz * coeffs = _fmpz_vec_init(GENUS_COEFFS_MAX);
    fmpz_t n;
    fmpz_init(n);
    for (slong i = 0; i < GENUS_MAX; i++)
    {
        fmpz_init(sqrts + i);
    }
    slong g = -1, gs = -1, ncoeffs = -1;
    int expect_none = 0;
    int ok = expect(&p, "ecpp_class_poly_genus(") && read_slong_at(&d, &p) && expect(&p, ", ");
    if (ok)
    {
        g = read_slong_list(pstar, GENUS_MAX, &p);
        ok = g >= 0 && expect(&p, ", ");
    }
    if (ok)
    {
        gs = read_fmpz_list(sqrts, GENUS_MAX, &p);
        ok = gs == g && expect(&p, ", ") && read_fmpz_at(n, &p) && expect(&p, ") = ");
    }
    if (ok)
    {
        if (strcmp(p, "None") == 0)
        {
            expect_none = 1;
        }
        else
        {
            ncoeffs = read_fmpz_list(coeffs, GENUS_COEFFS_MAX, &p);
            ok = ncoeffs >= 0 && *p == '\0';
        }
    }
    int result = 0;
    if (!ok || fmpz_cmp_ui(n, 2) <= 0)
    {
        result = fail_line("ecpp_class_poly_genus", line_number, "unrecognized line", line);
    }
    else
    {
        fmpz_mod_ctx_t ctx;
        fmpz_mod_poly_t f;
        fmpz_mod_ctx_init(ctx, n);
        fmpz_mod_poly_init(f, ctx);
        numerics_checked += 1;
        int good;
        int found = 0;
        int small_n = fmpz_cmp_ui(n, FLINT_MAX((ulong) FLINT_ABS(d), UWORD(1) << (g + 1))) <= 0;
        if (small_n)
        {
            /* the defining properties instead of FLINT's function (see above) */
            fmpz_poly_t h;
            fmpz_mod_poly_t hm, r;
            fmpz_poly_init(h);
            fmpz_mod_poly_init(hm, ctx);
            fmpz_mod_poly_init(r, ctx);
            acb_modular_hilbert_class_poly(h, d);
            fmpz_mod_poly_set_fmpz_poly(hm, h, ctx);
            good = !expect_none && ncoeffs >= 1 && fmpz_is_one(coeffs + ncoeffs - 1)
                && (ncoeffs - 1) << (g - 1) == fmpz_poly_degree(h);
            for (slong i = 0; i < ncoeffs && good; i++)
            {
                good = fmpz_sgn(coeffs + i) >= 0 && fmpz_cmp(coeffs + i, n) < 0;
                if (good)
                {
                    fmpz_mod_poly_set_coeff_fmpz(f, i, coeffs + i, ctx);
                }
            }
            if (good)
            {
                fmpz_mod_poly_rem(r, hm, f, ctx);
                good = fmpz_mod_poly_is_zero(r, ctx);
            }
            if (!good)
            {
                flint_printf("error in ecpp_class_poly_genus test, line %d: F is not a monic factor"
                    " of degree h / 2^(g - 1) of H_D modulo n\n  %s\n", line_number, line);
                result = 1;
            }
            fmpz_poly_clear(h);
            fmpz_mod_poly_clear(hm, ctx);
            fmpz_mod_poly_clear(r, ctx);
        }
        else
        {
            found = ecpp_class_poly_genus(f, d, pstar, g, sqrts, ctx);
            if (!found)
            {
                good = expect_none;
            }
            else if (expect_none || fmpz_mod_poly_length(f, ctx) != ncoeffs)
            {
                good = 0;
            }
            else
            {
                good = 1;
                fmpz_t c;
                fmpz_init(c);
                for (slong i = 0; i < ncoeffs && good; i++)
                {
                    fmpz_mod_poly_get_coeff_fmpz(c, f, i, ctx);
                    good = fmpz_equal(c, coeffs + i);
                }
                fmpz_clear(c);
            }
            if (!good)
            {
                flint_printf("error in ecpp_class_poly_genus test, line %d. FLINT: ", line_number);
                if (found)
                {
                    fmpz_mod_poly_print(f, ctx);
                }
                else
                {
                    flint_printf("None");
                }
                flint_printf("\n  %s\n", line);
                result = 1;
            }
        }
        fmpz_mod_poly_clear(f, ctx);
        fmpz_mod_ctx_clear(ctx);
    }
    for (slong i = 0; i < GENUS_MAX; i++)
    {
        fmpz_clear(sqrts + i);
    }
    _fmpz_vec_clear(coeffs, GENUS_COEFFS_MAX);
    fmpz_clear(n);
    return result;
}

#define NUMERICS_RUNNER(name, checker) \
    int \
    run_##name(const char * arg) \
    { \
        numerics_checked = 0; \
        int result = for_each_line(arg, checker); \
        if (result != 0) \
        { \
            return result; \
        } \
        if (require_some_lines(#name, numerics_checked)) \
        { \
            return 1; \
        } \
        flint_printf(#name ": %ld lines\n", numerics_checked); \
        return 0; \
    }

NUMERICS_RUNNER(ecpp_fixed_pi, check_ecpp_fixed_pi_line)
NUMERICS_RUNNER(ecpp_complex_exp, check_ecpp_complex_exp_line)
NUMERICS_RUNNER(ecpp_eta, check_ecpp_eta_line)
NUMERICS_RUNNER(ecpp_j, check_ecpp_j_line)
NUMERICS_RUNNER(ecpp_weber_value, check_ecpp_weber_value_line)
NUMERICS_RUNNER(ecpp_hilbert_class_poly, check_ecpp_hilbert_class_poly_line)
NUMERICS_RUNNER(ecpp_class_poly_genus, check_ecpp_class_poly_genus_line)
