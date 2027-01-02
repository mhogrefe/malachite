/*
    Copyright © 2027 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs BigExponentFloat's gamma functions against FLINT's arb ball arithmetic. The mode
    `arf_gamma` accepts lines of the forms

    - `X.op_prec_round(p, rm) = (Z, O)` and `X.op_prec(p) = (Z, O)`, for op one of gamma,
      reciprocal_gamma, ln_gamma, digamma, trigamma, and barnes_g;
    - `BigExponentFloat::op_prec_round(Q, p, rm) = (Z, O)` and
      `BigExponentFloat::op_prec(Q, p) = (Z, O)`, for op one of gamma_rational,
      reciprocal_gamma_rational, ln_gamma_rational, digamma_rational, trigamma_rational, and
      barnes_g_rational;
    - the same forms with a nonnegative integer N before p, for the ops polygamma and
      polygamma_rational;
    - the same forms with the result `(Z, S, O)`, for the ops ln_abs_gamma and
      ln_abs_gamma_rational;
    - `BigExponentFloat::digamma_zero_prec_round(N, p, rm) = (Z, O)` and
      `BigExponentFloat::digamma_zero_prec(N, p) = (Z, O)`, where N is an integer, and the same with
      gamma_extremum;

    where X and Z are BigExponentFloats in Malachite's exact hexadecimal format, Q is a Rational
    written as `a/b` or `a`, and S is `true` or `false`: whether Gamma is positive.

    Gamma(x) and 1/Gamma(x) are evaluated with arb_gamma and arb_rgamma (arb_gamma_fmpq and its
    reciprocal for a rational x); arb_t exponents are unbounded, like a BigExponentFloat's, so no
    input needs to be reduced. The result is rounded by bracketing f(x) between consecutive numbers
    with one more bit than the target precision (see `round_function`), with the working precision
    doubling while a comparison is undecided.

    The comparisons never decide if the exact result is representable with one more bit than the
    target precision. At a positive integer n, Gamma(n) = (n - 1)! and 1/Gamma(n) = 1/(n - 1)! are
    therefore rounded exactly, with fmpz and fmpq arithmetic. Nothing suggests that Gamma is ever
    dyadic at a non-integer, but this is not known in general; such a line would fail with
    "working precision limit reached".

    The special cases follow Malachite's documentation: Gamma is NaN at 0, at the negative integers,
    and at -infinity, and infinity at infinity; 1/Gamma is 0 at 0, at the negative integers, and at
    infinity, and NaN at -infinity. NaN maps to NaN.

    ln Gamma(x) is evaluated with arb_lgamma for x > 0; it is infinity at 0 and at infinity, exactly
    0 at 1 and 2, and NaN for x < 0 and at -infinity. ln |Gamma(x)| is the same for x >= 0, infinity
    at the negative integers and at -infinity, and for any other x < 0 it is evaluated by the
    reflection formula, as ln(pi / |sin(pi x)|) - ln Gamma(1 - x), with arb_sin_pi or
    arb_sin_pi_fmpq, which reduce their arguments exactly. Its sign S is `false` for a negative x
    that is not an integer and whose truncation is even, and `true` otherwise.

    The digamma function psi(x) is evaluated with arb_digamma, which takes a rational x as a ball.
    It is NaN at 0, at the negative integers, and at -infinity, and infinity at infinity. It isn't
    known to be dyadic anywhere else, so every other value is rounded by bracketing.

    The polygamma function of the order N, the Nth derivative of psi, is evaluated with
    arb_poly_digamma_series; the trigamma function is that of the order 1, and psi that of the order 0. If N >
    0, it is 0 at infinity, and NaN at -infinity. At 0 and at the negative integers it is infinity
    if N is odd, and NaN if N is even.

    The Barnes G-function is evaluated with acb_barnes_g. It is 0 at 0 and at the negative integers,
    infinity at infinity, and NaN at -infinity. At a small positive integer n, G(n) = 1! 2! ... (n - 2)!
    is rounded exactly.

    The zero of psi with the index N is the only one between 1 and 2 if N = 0, and between -N and
    1 - N otherwise. psi is increasing there, so the zero is enclosed by bisection, with the sign of
    arb_digamma at every midpoint. The extremum of Gamma with the index N is arb_gamma of a ball that
    contains this zero.

    Any other nonempty line is an error, as is an input with no lines at all.
*/

#include <stdlib.h>
#include <string.h>

/* mpfr.h comes first, so that arf.h declares its MPFR conversions. */
#include <mpfr.h>

#include <flint/acb.h>
#include <flint/arb.h>
#include <flint/arb_hypgeom.h>
#include <flint/arb_poly.h>
#include <flint/arf.h>
#include <flint/fmpq.h>
#include <flint/fmpz.h>

#include "oracle.h"

#define MAX_ARGS 4
#define MAX_PREC (1L << 26)
/* The largest positive integer at which (n - 1)! is computed exactly. */
#define MAX_FACTORIAL_ARG (1L << 20)
/* The largest positive integer at which the Barnes G-function is computed exactly. */
#define MAX_SUPERFACTORIAL_ARG 1000L

static long checked;

static int
report(int line_number, const char * what)
{
    flint_printf("line %d: %s\n", line_number, what);
    return 1;
}

/* Splits `s` at the first occurrence of `sep`, returning the text after it, or NULL. */
static char *
split(char * s, const char * sep)
{
    char * p = strstr(s, sep);
    if (p == NULL)
        return NULL;
    *p = '\0';
    return p + strlen(sep);
}

/* The rounding mode named `s`. `Exact` maps to rounding down and sets `*exact`. Returns 0 on
   success. */
static int
parse_rm(const char * s, arf_rnd_t * rnd, int * exact)
{
    *exact = 0;
    if (strcmp(s, "Floor") == 0)
        *rnd = ARF_RND_FLOOR;
    else if (strcmp(s, "Ceiling") == 0)
        *rnd = ARF_RND_CEIL;
    else if (strcmp(s, "Down") == 0)
        *rnd = ARF_RND_DOWN;
    else if (strcmp(s, "Up") == 0)
        *rnd = ARF_RND_UP;
    else if (strcmp(s, "Nearest") == 0)
        *rnd = ARF_RND_NEAR;
    else if (strcmp(s, "Exact") == 0)
    {
        *rnd = ARF_RND_DOWN;
        *exact = 1;
    }
    else
        return -1;
    return 0;
}

static const char *
ordering_name(int c)
{
    return c < 0 ? "Less" : c > 0 ? "Greater" : "Equal";
}

/* Parses a Rational written as `a/b` or `a`, in lowest terms with b > 0. Returns 0 on success. */
static int
parse_rational(fmpq_t q, const char * s)
{
    char buf[4096];
    size_t n = strlen(s);
    if (n == 0 || n >= sizeof(buf))
        return -1;
    memcpy(buf, s, n + 1);
    char * slash = strchr(buf, '/');
    if (slash != NULL)
        *slash = '\0';
    if (fmpz_set_str(fmpq_numref(q), buf, 10) != 0)
        return -1;
    if (slash == NULL)
        fmpz_one(fmpq_denref(q));
    else if (fmpz_set_str(fmpq_denref(q), slash + 1, 10) != 0 || fmpz_sgn(fmpq_denref(q)) <= 0)
        return -1;
    fmpq_t c;
    fmpq_init(c);
    fmpq_set(c, q);
    fmpq_canonicalise(c);
    int ok = fmpq_equal(c, q);
    fmpq_clear(c);
    return ok ? 0 : -1;
}

/* `ln` marks the logarithm of Gamma, and `abs` (with `ln`) the logarithm of |Gamma|, whose result
   comes with a sign. `digamma` marks the digamma function, and `zero` its zeros, whose index is
   passed like a rational argument. With `zero` but not `digamma`, Gamma is evaluated there.
   `polygamma` marks the polygamma functions: it is 1 if the order is an argument, and 2 if it is 1.
   `barnes` marks the Barnes G-function, which is also marked as `reciprocal`, since it has the
   zeros of 1/Gamma. */
typedef struct
{
    const char * name;
    int reciprocal;
    int rational;
    int ln;
    int abs;
    int digamma;
    int zero;
    int polygamma;
    int barnes;
} op_t;

/* The order of the polygamma function in the current line, if it is positive */
static ulong order;

static const op_t OPS[] = {
    {"gamma", 0, 0, 0, 0, 0, 0, 0, 0},
    {"reciprocal_gamma", 1, 0, 0, 0, 0, 0, 0, 0},
    {"gamma_rational", 0, 1, 0, 0, 0, 0, 0, 0},
    {"reciprocal_gamma_rational", 1, 1, 0, 0, 0, 0, 0, 0},
    {"ln_gamma", 0, 0, 1, 0, 0, 0, 0, 0},
    {"ln_abs_gamma", 0, 0, 1, 1, 0, 0, 0, 0},
    {"ln_gamma_rational", 0, 1, 1, 0, 0, 0, 0, 0},
    {"ln_abs_gamma_rational", 0, 1, 1, 1, 0, 0, 0, 0},
    {"digamma", 0, 0, 0, 0, 1, 0, 0, 0},
    {"digamma_rational", 0, 1, 0, 0, 1, 0, 0, 0},
    {"digamma_zero", 0, 1, 0, 0, 1, 1, 0, 0},
    {"gamma_extremum", 0, 1, 0, 0, 0, 1, 0, 0},
    {"polygamma", 0, 0, 0, 0, 0, 0, 1, 0},
    {"polygamma_rational", 0, 1, 0, 0, 0, 0, 1, 0},
    {"trigamma", 0, 0, 0, 0, 0, 0, 2, 0},
    {"trigamma_rational", 0, 1, 0, 0, 0, 0, 2, 0},
    {"barnes_g", 1, 0, 0, 0, 0, 0, 0, 1},
    {"barnes_g_rational", 1, 1, 0, 0, 0, 0, 0, 1},
};

/* Rounds the exact rational v, which is an integer or 1/k for an integer k > 0, to `prec` bits,
   returning the ordering of the result relative to v, or 2 if v is not dyadic (then
   `round_function` decides it, since it is not a number with prec + 1 bits either). */
static int
round_fmpq(arf_t z, const fmpq_t v, slong prec, arf_rnd_t rnd)
{
    if (fmpz_is_one(fmpq_denref(v)))
    {
        arf_set_round_fmpz(z, fmpq_numref(v), prec, rnd);
        fmpq_t c;
        fmpq_init(c);
        arf_get_fmpq(c, z);
        int o = fmpq_cmp(c, v);
        fmpq_clear(c);
        return o;
    }
    /* v = 1/k for an integer k > 1. If k is a power of 2, v is dyadic. */
    if (fmpz_is_one(fmpq_numref(v)))
    {
        slong k = fmpz_val2(fmpq_denref(v));
        fmpz_t t;
        fmpz_init(t);
        fmpz_one(t);
        fmpz_mul_2exp(t, t, k);
        int dyadic = fmpz_equal(t, fmpq_denref(v));
        fmpz_clear(t);
        if (dyadic)
        {
            arf_one(z);
            arf_mul_2exp_si(z, z, -k);
            return 0;
        }
    }
    /* Not dyadic: round a ball; the bracketing of `round_function` decides it. */
    return 2;
}

/* The exact value of f at the positive integer n, if it is computed exactly: Gamma(n) = (n - 1)!
   or 1/Gamma(n) = 1/(n - 1)!, as a rational. Returns 1 if v was set. */
static int
exact_at_positive_integer(fmpq_t v, const op_t * op, const fmpz_t n)
{
    if (fmpz_cmp_si(n, MAX_FACTORIAL_ARG) > 0)
        return 0;
    if (op->barnes)
    {
        if (fmpz_cmp_si(n, MAX_SUPERFACTORIAL_ARG) > 0)
            return 0;
        fmpz_t f;
        fmpz_init_set_ui(f, 1);
        fmpq_one(v);
        for (ulong k = 2; k + 2 <= fmpz_get_ui(n); k++)
        {
            fmpz_mul_ui(f, f, k);
            fmpz_mul(fmpq_numref(v), fmpq_numref(v), f);
        }
        fmpz_clear(f);
        return 1;
    }
    fmpz_fac_ui(fmpq_numref(v), fmpz_get_ui(n) - 1);
    fmpz_one(fmpq_denref(v));
    if (op->reciprocal)
        fmpq_inv(v, v);
    return 1;
}

/* Whether x is so close to 0 that f(x) is compared with the forms of `sign_near_zero_ball`. The
   logarithms are far from every number that they could be confused with there. */
static int
near_zero(const op_t * op, const arf_t xa, slong wp)
{
    return !op->ln && !op->polygamma && xa != NULL && !arf_is_zero(xa)
           && arf_cmpabs_2exp_si(xa, -wp - 64) < 0;
}

/* Whether |x| is so small or so large that the polygamma function at x is compared with the forms of
   `polygamma_extreme_ball`. */
static int
polygamma_is_extreme(const op_t * op, const arf_t xa, slong wp)
{
    return op->polygamma && xa != NULL && order <= 1000 && arf_is_finite(xa) && !arf_is_zero(xa)
           && (arf_cmpabs_2exp_si(xa, -wp - 64) < 0
               || (arf_sgn(xa) > 0 && arf_cmpabs_2exp_si(xa, wp + 64) > 0));
}

/* For n > 0, sets d to a ball containing psi_n(x) - w, in forms that avoid cancellation between
   psi_n(x) and a nearby w. Let s = (-1)^(n + 1).

   If 0 < |x| <= 1/4, s psi_n(x) = n! / x^(n + 1) + t, where t = s psi_n(x + 1), and by the series
   n! sum_j (x + 1 + j)^(-n - 1), t <= n! (3/4)^(-n - 1) (1 + 3/4 / n) < (n + 1)! 2^(n + 1), and t
   is greater than its first term, which is greater than n! 2^(-n - 1).

   If x >= n, s psi_n(x) = (n - 1)! / x^n (1 + t), where n / (2x) <= t <= n / x: the sum is at most
   the integral of n! / (x + t)^(n + 1) over t >= 0, which is (n - 1)! / x^n, plus its first term, n!
   / x^(n + 1), and at least the integral plus half of the first term, since the function is convex.

   The positive lower bounds for t decide the sign if w is equal to the leading term.

   The numerators n! - s w x^(n + 1) and (n - 1)! - s w x^n are exact. When w is null, psi_n(x)
   itself is enclosed. */
static void
polygamma_extreme_ball(arb_t d, const arf_t x, const arf_t w, slong wp)
{
    int tiny = arf_cmpabs_2exp_si(x, 0) < 0;
    ulong k = tiny ? order + 1 : order;
    fmpz_t f;
    arf_t u, power;
    arb_t t, e;
    fmpz_init(f);
    arf_init(u);
    arf_init(power);
    arb_init(t);
    arb_init(e);
    fmpz_fac_ui(f, tiny ? order : order - 1);
    arf_one(power);
    for (ulong i = 0; i < k; i++)
        arf_mul(power, power, x, ARF_PREC_EXACT, ARF_RND_DOWN);
    if (w != NULL)
        arf_mul(u, w, power, ARF_PREC_EXACT, ARF_RND_DOWN);
    else
        arf_zero(u);
    if (order % 2 == 1)
        arf_neg(u, u);
    arf_add_fmpz(u, u, f, ARF_PREC_EXACT, ARF_RND_DOWN);
    arb_set_arf(d, u);
    arb_set_arf(t, power);
    arb_div(d, d, t, wp);
    /* the lower bound in t, and the upper bound in e */
    if (tiny)
    {
        fmpz_mul_ui(f, f, order + 1);
        arb_set_fmpz(e, f);
        arb_mul_2exp_si(e, e, order + 1);
    }
    else
    {
        fmpz_mul_ui(f, f, order);
        arb_set_arf(e, x);
        arb_mul(t, t, e, wp);
        arb_set_fmpz(e, f);
        arb_div(e, e, t, wp);
    }
    if (tiny)
    {
        arb_div_ui(t, e, order + 1, wp);
        arb_mul_2exp_si(t, t, -2 * (slong) order - 2);
    }
    else
        arb_mul_2exp_si(t, e, -1);
    arb_union(e, t, e, wp);
    arb_add(d, d, e, wp);
    if (order % 2 == 0)
        arb_neg(d, d);
    fmpz_clear(f);
    arf_clear(u);
    arf_clear(power);
    arb_clear(t);
    arb_clear(e);
}

/* Sets y to a ball containing ln Gamma(x) for x > 0, or ln |Gamma(x)| for an x < 0 that is not an
   integer, with working precision wp. */
static void
eval_ln(arb_t y, const arf_t xa, const fmpq_t xq, slong wp)
{
    arb_t x;
    arb_init(x);
    int negative;
    if (xa != NULL)
    {
        arb_set_arf(x, xa);
        negative = arf_sgn(xa) < 0;
    }
    else
    {
        arb_set_fmpq(x, xq, wp);
        negative = fmpq_sgn(xq) < 0;
    }
    if (!negative)
        arb_lgamma(y, x, wp);
    else
    {
        arb_t s, t;
        arb_init(s);
        arb_init(t);
        if (xa != NULL)
            arb_sin_pi(s, x, wp);
        else
            arb_sin_pi_fmpq(s, xq, wp);
        arb_abs(s, s);
        arb_const_pi(t, wp);
        arb_div(s, t, s, wp);
        arb_log(s, s, wp);
        arb_sub_ui(t, x, 1, wp);
        arb_neg(t, t);
        arb_lgamma(t, t, wp);
        arb_sub(y, s, t, wp);
        arb_clear(s);
        arb_clear(t);
    }
    arb_clear(x);
}

/* Adds the error bound c * |x|^k to y. */
static void
add_error_power(arb_t y, const arf_t x, int k, int c)
{
    mag_t e, m;
    mag_init(e);
    mag_init(m);
    arf_get_mag(m, x);
    mag_one(e);
    for (int i = 0; i < k; i++)
        mag_mul(e, e, m);
    mag_mul_ui(e, e, c);
    arb_add_error_mag(y, e);
    mag_clear(e);
    mag_clear(m);
}

/* For 0 < |x| <= 1/4, sets d to a ball containing f(x) - w, in forms that avoid cancellation
   between f(x) and a nearby w. Gamma(x) - 1/x is analytic in |x| < 1 with constant term -gamma
   (Euler's constant) and later Taylor coefficients below 1 in absolute value, so Gamma(x) - w =
   (1 - wx)/x - gamma + e with |e| <= |x| / (1 - |x|) <= 2|x|; 1 - wx is exact. Likewise 1/Gamma(x)
   = x + gamma x^2 + ... is entire with later coefficients below 1, so 1/Gamma(x) - w = (x - w) +
   gamma x^2 + e with |e| <= 2|x|^3; x - w is exact. And psi(x) = -1/x - gamma + zeta(2) x - zeta(3)
   x^2 + ..., where zeta(k) <= zeta(2) < 1.65, so psi(x) - w = -(1 + wx)/x - gamma + e with |e| <=
   1.65|x| / (1 - |x|) <= 3|x|; 1 + wx is exact. And the Barnes G-function is x + c x^2 + e with c =
   (ln(2 pi) - 1)/2 + gamma and |e| <= 2|x|^3 for a tiny x. When w is null, f(x) itself is enclosed. arb_gamma
   and arb_digamma would need a working precision of about the size of x's exponent to decide these
   comparisons. */
static void
sign_near_zero_ball(arb_t d, const op_t * op, const arf_t x, const arf_t w, slong wp)
{
    arb_t t, g;
    arf_t u;
    arb_init(t);
    arb_init(g);
    arf_init(u);
    arb_const_euler(g, wp);
    if (op->digamma)
    {
        /* -(1 + wx) / x - gamma */
        if (w != NULL)
            arf_mul(u, w, x, ARF_PREC_EXACT, ARF_RND_DOWN);
        else
            arf_zero(u);
        arf_add_ui(u, u, 1, ARF_PREC_EXACT, ARF_RND_DOWN);
        arf_neg(u, u);
        arb_set_arf(d, u);
        arb_set_arf(t, x);
        arb_div(d, d, t, wp);
        arb_sub(d, d, g, wp);
        add_error_power(d, x, 1, 3);
    }
    else if (!op->reciprocal)
    {
        /* (1 - wx) / x - gamma */
        if (w != NULL)
            arf_mul(u, w, x, ARF_PREC_EXACT, ARF_RND_DOWN);
        else
            arf_zero(u);
        arf_sub_ui(u, u, 1, ARF_PREC_EXACT, ARF_RND_DOWN);
        arf_neg(u, u);
        arb_set_arf(d, u);
        arb_set_arf(t, x);
        arb_div(d, d, t, wp);
        arb_sub(d, d, g, wp);
        add_error_power(d, x, 1, 2);
    }
    else
    {
        /* (x - w) + gamma x^2, or (x - w) + c x^2 for the Barnes G-function */
        if (op->barnes)
        {
            arb_const_pi(t, wp);
            arb_mul_2exp_si(t, t, 1);
            arb_log(t, t, wp);
            arb_sub_ui(t, t, 1, wp);
            arb_mul_2exp_si(t, t, -1);
            arb_add(g, g, t, wp);
        }
        if (w != NULL)
            arf_sub(u, x, w, ARF_PREC_EXACT, ARF_RND_DOWN);
        else
            arf_set(u, x);
        arb_set_arf(d, u);
        arb_set_arf(t, x);
        arb_sqr(t, t, wp);
        arb_mul(t, t, g, wp);
        arb_add(d, d, t, wp);
        add_error_power(d, x, 3, 2);
    }
    arb_clear(t);
    arb_clear(g);
    arf_clear(u);
}

/* Sets y to a ball of radius at most 2^-wp containing the zero of psi with index n. */
static void
eval_zero(arb_t y, const fmpz_t n, slong wp)
{
    arf_t a, b, m;
    arb_t x, d;
    arf_init(a);
    arf_init(b);
    arf_init(m);
    arb_init(x);
    arb_init(d);
    if (fmpz_is_zero(n))
        arf_one(a);
    else
    {
        arf_set_fmpz(a, n);
        arf_neg(a, a);
    }
    arf_add_ui(b, a, 1, ARF_PREC_EXACT, ARF_RND_DOWN);
    for (slong i = 0; i < wp; i++)
    {
        arf_add(m, a, b, ARF_PREC_EXACT, ARF_RND_DOWN);
        arf_mul_2exp_si(m, m, -1);
        arb_set_arf(x, m);
        /* The precision is enough unless the midpoint is extremely close to the zero. */
        slong dp = i + fmpz_bits(n) + 64;
        do
        {
            arb_digamma(d, x, dp);
            dp *= 2;
        } while (arb_contains_zero(d) && dp <= MAX_PREC);
        if (arb_is_negative(d))
            arf_swap(a, m);
        else if (arb_is_positive(d))
            arf_swap(b, m);
        else
            break;
    }
    arb_set_interval_arf(y, a, b, wp + fmpz_bits(n) + 8);
    arf_clear(a);
    arf_clear(b);
    arf_clear(m);
    arb_clear(x);
    arb_clear(d);
}

/* Sets y to a ball containing the polygamma function of the order n > 0 at x, which is n! times a
   coefficient of the power series of the digamma function at x. */
static void
eval_polygamma(arb_t y, const arb_t x, slong wp)
{
    arb_poly_t h;
    fmpz_t f;
    arb_poly_init(h);
    fmpz_init(f);
    arb_poly_set_coeff_arb(h, 0, x);
    arb_poly_set_coeff_si(h, 1, 1);
    arb_poly_digamma_series(h, h, order + 1, wp);
    arb_poly_get_coeff_arb(y, h, order);
    fmpz_fac_ui(f, order);
    arb_mul_fmpz(y, y, f, wp);
    arb_poly_clear(h);
    fmpz_clear(f);
}

/* Sets y to a ball containing f(x), with working precision wp. */
static void
eval(arb_t y, const op_t * op, const arf_t xa, const fmpq_t xq, slong wp)
{
    if (op->zero)
    {
        eval_zero(y, fmpq_numref(xq), wp);
        if (!op->digamma)
            arb_gamma(y, y, wp + 2 * fmpz_bits(fmpq_numref(xq)));
    }
    else if (op->ln)
        eval_ln(y, xa, xq, wp);
    else if (near_zero(op, xa, wp))
        sign_near_zero_ball(y, op, xa, NULL, wp);
    else if (polygamma_is_extreme(op, xa, wp))
        polygamma_extreme_ball(y, xa, NULL, wp);
    else if (op->digamma || op->polygamma || op->barnes)
    {
        arb_t x;
        arb_init(x);
        if (xa != NULL)
            arb_set_arf(x, xa);
        else
            arb_set_fmpq(x, xq, wp);
        if (op->digamma)
            arb_digamma(y, x, wp);
        else if (op->barnes)
        {
            acb_t z;
            acb_init(z);
            acb_set_arb(z, x);
            acb_barnes_g(z, z, wp);
            arb_set(y, acb_realref(z));
            acb_clear(z);
        }
        else
            eval_polygamma(y, x, wp);
        arb_clear(x);
    }
    else if (xa != NULL)
    {
        arb_t x;
        arb_init(x);
        arb_set_arf(x, xa);
        if (op->reciprocal)
            arb_rgamma(y, x, wp);
        else
            arb_gamma(y, x, wp);
        arb_clear(x);
    }
    else
    {
        arb_gamma_fmpq(y, xq, wp);
        if (op->reciprocal)
            arb_inv(y, y, wp);
    }
}

/* The sign of f(x) - w, given a ball y containing f(x), or 2 if it is not decided. Near 0, the
   difference is computed by `sign_near_zero_ball` instead. */
static int
sign_of_difference(const arb_t y, const op_t * op, const arf_t xa, const arf_t w, slong wp)
{
    arb_t d;
    arb_init(d);
    if (near_zero(op, xa, wp))
        sign_near_zero_ball(d, op, xa, w, wp);
    else if (polygamma_is_extreme(op, xa, wp))
        polygamma_extreme_ball(d, xa, w, wp);
    else
    {
        arb_set_arf(d, w);
        arb_sub(d, y, d, wp);
    }
    int s = arb_is_positive(d) ? 1 : arb_is_negative(d) ? -1 : 2;
    arb_clear(d);
    return s;
}

/* The neighbor of the nonzero a, which has at most q bits, among the numbers with q bits: above it
   if `up`, and below it otherwise. */
static void
neighbor(arf_t r, const arf_t a, slong q, int up)
{
    fmpz_t e;
    fmpz_init(e);
    fmpz_set(e, ARF_EXPREF(a));
    fmpz_sub_ui(e, e, q + 10);
    arf_t tiny;
    arf_init(tiny);
    arf_one(tiny);
    arf_mul_2exp_fmpz(tiny, tiny, e);
    if (up)
    {
        arf_add(r, a, tiny, ARF_PREC_EXACT, ARF_RND_DOWN);
        arf_set_round(r, r, q, ARF_RND_CEIL);
    }
    else
    {
        arf_sub(r, a, tiny, ARF_PREC_EXACT, ARF_RND_DOWN);
        arf_set_round(r, r, q, ARF_RND_FLOOR);
    }
    arf_clear(tiny);
    fmpz_clear(e);
}

/* Rounds f(x) to `prec` bits, where x is the arf_t `xa` or, if `xa` is NULL, the fmpq_t `xq`, and
   f(x) is not a number with prec + 1 bits. Consecutive numbers a < b with prec + 1 bits are found
   such that a < f(x) < b, each comparison decided by `sign_of_difference`; every number strictly
   between a and b rounds like their midpoint c, and the rounded value is outside (a, b), so its
   ordering is its comparison with c. The working precision starts at the target precision plus
   twice the size of x's integer part plus 64 bits, since an absolute error in log Gamma(x), which
   is about x log x, becomes a relative error in Gamma(x) (the logarithms themselves and psi(x) need
   no such allowance); it doubles while the comparisons are undecided. Returns the ordering, or 2 if the
   working precision grew too large. */
static int
round_function(arf_t z, const op_t * op, const arf_t xa, const fmpq_t xq, slong prec,
               arf_rnd_t rnd)
{
    /* |x| < 2^e */
    slong e;
    if (xa != NULL)
        e = arf_abs_bound_lt_2exp_si(xa);
    else
    {
        fmpz_t t;
        fmpz_init(t);
        fmpz_cdiv_q(t, fmpq_numref(xq), fmpq_denref(xq));
        fmpz_abs(t, t);
        e = fmpz_bits(t) + 1;
        fmpz_clear(t);
    }
    if (e < 0 || op->ln || op->digamma || op->zero || op->polygamma)
        e = 0;
    if (e > MAX_PREC)
        return 2;
    slong q = prec + 1;
    arb_t y;
    arf_t a, b, c;
    arb_init(y);
    arf_init(a);
    arf_init(b);
    arf_init(c);
    int result = 2;
    for (slong wp = prec + 2 * e + 64; result == 2 && wp <= MAX_PREC + 2 * e; wp *= 2)
    {
        eval(y, op, xa, xq, wp + 64);
        if (!arb_is_finite(y))
            continue;
        arf_set_round(a, arb_midref(y), q, ARF_RND_FLOOR);
        for (int step = 0; step < 8; step++)
        {
            if (arf_is_zero(a))
                break;
            int sa = sign_of_difference(y, op, xa, a, wp);
            if (sa == 2 || sa == 0)
                break;
            if (sa < 0)
            {
                neighbor(a, a, q, 0);
                continue;
            }
            neighbor(b, a, q, 1);
            int sb = sign_of_difference(y, op, xa, b, wp);
            if (sb == 2 || sb == 0)
                break;
            if (sb > 0)
            {
                arf_set(a, b);
                continue;
            }
            arf_add(c, a, b, ARF_PREC_EXACT, ARF_RND_DOWN);
            arf_mul_2exp_si(c, c, -1);
            arf_set_round(z, c, prec, rnd);
            result = arf_cmp(z, c) < 0 ? -1 : 1;
            break;
        }
    }
    arb_clear(y);
    arf_clear(a);
    arf_clear(b);
    arf_clear(c);
    return result;
}

/* Whether Gamma(x) is positive, where x is the arf_t `xa` or, if `xa` is NULL, the fmpq_t `xq`:
   it is negative only at a negative x that is not an integer and whose truncation is even. Where
   Gamma has no sign the answer is 1. */
static int
gamma_is_positive(const arf_t xa, const fmpq_t xq)
{
    if (xa != NULL ? !arf_is_finite(xa) || arf_sgn(xa) >= 0 || arf_is_int(xa)
                   : fmpq_sgn(xq) >= 0 || fmpz_is_one(fmpq_denref(xq)))
        return 1;
    fmpz_t n;
    fmpz_init(n);
    if (xa != NULL)
        arf_get_fmpz(n, xa, ARF_RND_DOWN);
    else
        fmpz_tdiv_q(n, fmpq_numref(xq), fmpq_denref(xq));
    int positive = fmpz_is_odd(n);
    fmpz_clear(n);
    return positive;
}

/* The expected result of ln Gamma or ln |Gamma| at x where it is exact: see the comment at the top
   of the file. Returns 0 if z was set, and 2 otherwise. */
static int
expected_ln_special(arf_t z, const op_t * op, const arf_t xa, const fmpq_t xq)
{
    int sign, integer, one_or_two;
    if (xa != NULL)
    {
        if (arf_is_nan(xa) || (arf_is_neg_inf(xa) && !op->abs))
        {
            arf_nan(z);
            return 0;
        }
        if (arf_is_inf(xa))
        {
            arf_pos_inf(z);
            return 0;
        }
        sign = arf_sgn(xa);
        integer = arf_is_int(xa);
        one_or_two = arf_cmp_si(xa, 1) == 0 || arf_cmp_si(xa, 2) == 0;
    }
    else
    {
        sign = fmpq_sgn(xq);
        integer = fmpz_is_one(fmpq_denref(xq));
        one_or_two = integer
                     && (fmpz_equal_si(fmpq_numref(xq), 1) || fmpz_equal_si(fmpq_numref(xq), 2));
    }
    if (sign == 0 || (sign < 0 && op->abs && integer))
        arf_pos_inf(z);
    else if (sign < 0 && !op->abs)
        arf_nan(z);
    else if (one_or_two)
        arf_zero(z);
    else
        return 2;
    return 0;
}

/* Computes the expected result of `op` at x, which is the arf_t `xa` or, if `xa` is NULL, the
   fmpq_t `xq`. Returns the ordering, or 2 if it could not be determined. */
static int
expected(arf_t z, const op_t * op, const arf_t xa, const fmpq_t xq, slong prec, arf_rnd_t rnd)
{
    if (op->zero)
    {
        /* The zeros and the extrema are not known to be dyadic. */
        if (!fmpz_is_one(fmpq_denref(xq)) || fmpq_sgn(xq) < 0)
            return 2;
        return round_function(z, op, xa, xq, prec, rnd);
    }
    if (op->ln)
    {
        int special = expected_ln_special(z, op, xa, xq);
        return special != 2 ? special : round_function(z, op, xa, xq, prec, rnd);
    }
    if (xa != NULL)
    {
        if (arf_is_nan(xa))
        {
            arf_nan(z);
            return 0;
        }
        if (arf_is_pos_inf(xa))
        {
            if ((op->reciprocal && !op->barnes) || op->polygamma)
                arf_zero(z);
            else
                arf_pos_inf(z);
            return 0;
        }
        if (arf_is_neg_inf(xa))
        {
            arf_nan(z);
            return 0;
        }
    }
    fmpz_t n;
    fmpz_init(n);
    int integer = xa != NULL ? arf_is_int(xa) : fmpz_is_one(fmpq_denref(xq));
    int sign = xa != NULL ? arf_sgn(xa) : fmpq_sgn(xq);
    int result = 2;
    if (integer && sign <= 0)
    {
        /* a pole of Gamma, of psi, and of its derivatives */
        if (op->reciprocal)
            arf_zero(z);
        else if (op->polygamma && order % 2 == 1)
            arf_pos_inf(z);
        else
            arf_nan(z);
        result = 0;
    }
    else if (integer && !op->digamma && !op->polygamma)
    {
        if (xa != NULL)
            arf_get_fmpz(n, xa, ARF_RND_DOWN);
        else
            fmpz_set(n, fmpq_numref(xq));
        fmpq_t v;
        fmpq_init(v);
        if (exact_at_positive_integer(v, op, n))
            result = round_fmpq(z, v, prec, rnd);
        fmpq_clear(v);
    }
    fmpz_clear(n);
    if (result != 2)
        return result;
    return round_function(z, op, xa, xq, prec, rnd);
}

static int
check_line(char * line, int line_number)
{
    size_t len = strlen(line);
    if (len != 0 && line[len - 1] == '\n')
        line[len - 1] = '\0';
    if (line[0] == '\0')
        return 0;
    char * result = split(line, " = ");
    if (result == NULL)
        return report(line_number, "unrecognized line");
    /* `X.name(args)` or `BigExponentFloat::name(args)` */
    char * name;
    char * xtext = NULL;
    const char * prefix = "BigExponentFloat::";
    if (strncmp(line, prefix, strlen(prefix)) == 0)
        name = line + strlen(prefix);
    else
    {
        /* The `.` that begins the method call: one followed by an identifier and a `(`. The `.`
           inside a hexadecimal value is followed by hex digits that do not reach a `(`. */
        char * dot = NULL;
        for (char * p = strchr(line, '.'); p != NULL && dot == NULL; p = strchr(p + 1, '.'))
        {
            char * r = p + 1;
            while ((*r >= 'a' && *r <= 'z') || *r == '_' || (*r >= '0' && *r <= '9'))
                r++;
            if (r > p + 1 && *r == '(')
                dot = p;
        }
        if (dot == NULL)
            return report(line_number, "unrecognized line");
        *dot = '\0';
        xtext = line;
        name = dot + 1;
    }
    char * args = split(name, "(");
    size_t al = args == NULL ? 0 : strlen(args);
    if (args == NULL || al == 0 || args[al - 1] != ')')
        return report(line_number, "unrecognized line");
    args[al - 1] = '\0';
    char * suffix = strstr(name, "_prec");
    if (suffix == NULL || (strcmp(suffix, "_prec_round") != 0 && strcmp(suffix, "_prec") != 0))
        return report(line_number, "missing precision");
    int with_rm = strcmp(suffix, "_prec_round") == 0;
    *suffix = '\0';
    const op_t * op = NULL;
    for (size_t i = 0; i < sizeof(OPS) / sizeof(OPS[0]); i++)
        if (strcmp(OPS[i].name, name) == 0)
            op = &OPS[i];
    if (op == NULL || (xtext != NULL) == op->rational)
        return report(line_number, "unrecognized function");
    char * items[MAX_ARGS];
    int n_items = 0;
    for (char * p = args; *p != '\0' && n_items < MAX_ARGS;)
    {
        items[n_items++] = p;
        char * next = split(p, ", ");
        if (next == NULL)
            break;
        p = next;
    }
    int order_index = op->rational ? 1 : 0;
    int prec_index = order_index + (op->polygamma == 1 ? 1 : 0);
    if (n_items != prec_index + 1 + with_rm)
        return report(line_number, "wrong number of arguments");
    if (op->rational)
        xtext = items[0];
    char * end = NULL;
    if (op->polygamma == 1)
    {
        order = strtoull(items[order_index], &end, 10);
        if (*end != '\0' || order > 1000000)
            return report(line_number, "unreadable order");
        if (order == 0)
        {
            /* the digamma function */
            const char * digamma = op->rational ? "digamma_rational" : "digamma";
            for (size_t i = 0; i < sizeof(OPS) / sizeof(OPS[0]); i++)
                if (strcmp(OPS[i].name, digamma) == 0)
                    op = &OPS[i];
        }
    }
    else
        order = 1;
    long long prec = strtoll(items[prec_index], &end, 10);
    arf_rnd_t rnd = ARF_RND_NEAR;
    int exact = 0;
    arf_t x, z, got;
    fmpq_t q;
    arf_init(x);
    arf_init(z);
    arf_init(got);
    fmpq_init(q);
    int res = 0;
    if (op->rational ? parse_rational(q, xtext) != 0 : arf_parse_base(xtext, 4, x) != 0)
        res = report(line_number, "unreadable argument");
    else if (*end != '\0' || prec <= 0)
        res = report(line_number, "unreadable precision");
    else if (with_rm && parse_rm(items[n_items - 1], &rnd, &exact) != 0)
        res = report(line_number, "unreadable rounding mode");
    if (res == 0)
    {
        int o = expected(z, op, op->rational ? NULL : x, q, prec, rnd);
        /* `(Z, O)`, or `(Z, S, O)` for ln_abs_gamma */
        char * value = result;
        char * ordering = NULL;
        char * sign = NULL;
        size_t rl = strlen(value);
        if (rl < 2 || value[0] != '(' || value[rl - 1] != ')')
            res = report(line_number, "unrecognized result");
        else
        {
            value[rl - 1] = '\0';
            value++;
            ordering = split(value, ", ");
            if (op->abs && ordering != NULL)
            {
                sign = ordering;
                ordering = split(sign, ", ");
            }
        }
        if (res != 0)
            ;
        else if (op->abs && (ordering == NULL
                             || (strcmp(sign, "true") != 0 && strcmp(sign, "false") != 0)))
            res = report(line_number, "unreadable sign");
        else if (op->abs
                 && (strcmp(sign, "true") == 0) != gamma_is_positive(op->rational ? NULL : x, q))
            res = report(line_number, "wrong sign");
        else if (o == 2)
            res = report(line_number, "working precision limit reached");
        else if (exact && o != 0)
            res = report(line_number, "Exact rounding of an inexact result");
        else if (ordering == NULL || arf_parse_base(value, 4, got) != 0)
            res = report(line_number, "unreadable result");
        else if (!arf_equal(got, z))
            res = report(line_number, "wrong value");
        else if (strcmp(ordering, ordering_name(o)) != 0)
            res = report(line_number, "wrong ordering");
    }
    arf_clear(x);
    arf_clear(z);
    arf_clear(got);
    fmpq_clear(q);
    if (res == 0)
        checked++;
    return res;
}

int
run_arf_gamma(const char * arg)
{
    checked = 0;
    int result = arf_for_each_line(arg, check_line);
    return result != 0 ? result : require_some_lines("arf_gamma", checked);
}
