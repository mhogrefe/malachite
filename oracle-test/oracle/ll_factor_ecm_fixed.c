/*
    Copyright (C) 2026 Fredrik Johansson

    Developed using Claude Opus 5

    This file is part of FLINT.

    FLINT is free software: you can redistribute it and/or modify it under
    the terms of the GNU Lesser General Public License (LGPL) as published
    by the Free Software Foundation; either version 3 of the License, or
    (at your option) any later version.  See <https://www.gnu.org/licenses/>.
*/

/*
    A copy of n_ll_factor_ecm from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev (with the macros
    of ulong_extras/ll_mont2.h, which FLINT does not install), as oracle_n_ll_factor_ecm, with two
    fixes in the inversion of the curve's denominator:
    - _flint_mpn_gcdext_inplace destroys both of its inputs, but FLINT's code then negates the
      cofactor modulo nvec, the destroyed copy of n; whenever the cofactor is negative, the
      "inverse" and so the curve's a24 are wrong. The copy restores nvec before negating.
    - _flint_mpn_gcdext_inplace needs room for an + 1 limbs in its first input, which FLINT
      declares with 2; the copy gives it 3.
    The negation itself is written with sub_ddmmss instead of flint_mpn_negmod_n, whose inline
    body calls GMP's mpn_sub_n, which the oracle does not link. Malachite's u128_factor_ecm agrees
    with the corrected version. See
    pending-bug-reports/flint-ll-factor-ecm-gcdext-destroys-modulus.md.
*/

#include <flint/longlong.h>
#include <flint/mpn_extras.h>
#include <flint/ulong_extras.h>

#include "oracle.h"

#if FLINT_BITS == 64

/*
   Products are computed with the existing mpn_extras macros:
   FLINT_MPN_MUL_2X2 for a general 2x2 product and FLINT_MPN_SQR_2X2 for a
   square, which saves one multiplication.
*/

/*
   Montgomery reduction of {p3,p2,p1,p0} modulo {n1,n0}.  A fifth
   accumulator word is carried because the intermediate sum can exceed
   four words.  The result is reduced to [0, n).
*/
#define LL_REDC_2(r1, r0, p3, p2, p1, p0, n1, n0, np)                       \
    do {                                                                    \
        ulong __T4 = 0, __T3 = (p3), __T2 = (p2), __T1 = (p1), __T0 = (p0); \
        ulong __m, __h, __l, __cy;                                          \
                                                                            \
        __m = __T0 * (np);                                                  \
        umul_ppmm(__h, __l, __m, (n0));                                     \
        add_ssaaaa(__cy, __T0, 0, __T0, __h, __l);   /* __T0 becomes 0 */   \
        umul_ppmm(__h, __l, __m, (n1));                                     \
        add_ssaaaa(__h, __l, __h, __l, 0, __cy);                            \
        add_ssssaaaaaaaa(__T4, __T3, __T2, __T1,                            \
                         __T4, __T3, __T2, __T1, 0, 0, __h, __l);           \
                                                                            \
        __m = __T1 * (np);                                                  \
        umul_ppmm(__h, __l, __m, (n0));                                     \
        add_ssaaaa(__cy, __T1, 0, __T1, __h, __l);   /* __T1 becomes 0 */   \
        umul_ppmm(__h, __l, __m, (n1));                                     \
        add_ssaaaa(__h, __l, __h, __l, 0, __cy);                            \
        add_sssaaaaaa(__T4, __T3, __T2, __T4, __T3, __T2, 0, __h, __l);     \
                                                                            \
        if (__T4 || __T3 > (n1) || (__T3 == (n1) && __T2 >= (n0)))          \
            sub_ddmmss(__T3, __T2, __T3, __T2, (n1), (n0));                 \
                                                                            \
        (r1) = __T3;                                                        \
        (r0) = __T2;                                                        \
    } while (0)

#define LL_MULMOD(r1, r0, a1, a0, b1, b0, n1, n0, np)                       \
    do {                                                                    \
        ulong __q3, __q2, __q1, __q0;                                       \
        FLINT_MPN_MUL_2X2(__q3, __q2, __q1, __q0, a1, a0, b1, b0);          \
        LL_REDC_2(r1, r0, __q3, __q2, __q1, __q0, n1, n0, np);              \
    } while (0)

/* as LL_MULMOD, but squaring {a1,a0} */
#define LL_SQRMOD(r1, r0, a1, a0, n1, n0, np)                               \
    do {                                                                    \
        ulong __q3, __q2, __q1, __q0;                                       \
        FLINT_MPN_SQR_2X2(__q3, __q2, __q1, __q0, a1, a0);                  \
        LL_REDC_2(r1, r0, __q3, __q2, __q1, __q0, n1, n0, np);              \
    } while (0)

/* add {b1,b0} to {a1,a0} modulo {n1,n0}; inputs must be reduced */
#define LL_ADDMOD(r1, r0, a1, a0, b1, b0, n1, n0)                           \
    do {                                                                    \
        ulong __s2 = 0, __s1, __s0;                                         \
        add_sssaaaaaa(__s2, __s1, __s0, 0, a1, a0, 0, b1, b0);              \
        if (__s2 || __s1 > (n1) || (__s1 == (n1) && __s0 >= (n0)))          \
            sub_ddmmss(__s1, __s0, __s1, __s0, (n1), (n0));                 \
        (r1) = __s1;                                                        \
        (r0) = __s0;                                                        \
    } while (0)

/* subtract {b1,b0} from {a1,a0} modulo {n1,n0}; inputs must be reduced */
#define LL_SUBMOD(r1, r0, a1, a0, b1, b0, n1, n0)                           \
    do {                                                                    \
        ulong __d1, __d0;                                                   \
        if ((a1) > (b1) || ((a1) == (b1) && (a0) >= (b0)))                  \
            sub_ddmmss(__d1, __d0, a1, a0, b1, b0);                         \
        else                                                                \
        {                                                                   \
            sub_ddmmss(__d1, __d0, (n1), (n0), b1, b0);                     \
            add_ssaaaa(__d1, __d0, __d1, __d0, a1, a0);                     \
        }                                                                   \
        (r1) = __d1;                                                        \
        (r0) = __d0;                                                        \
    } while (0)

/*
   The Montgomery constant is -n^(-1) mod 2^FLINT_BITS; n_binvert gives
   n^(-1) mod 2^FLINT_BITS (Hurchalla's algorithm with a lookup table).
*/
#define LL_NEG_NINV(n0) (-n_binvert(n0))

#endif


#if FLINT_BITS == 64

typedef struct
{
    ulong n0, n1, np;
    ulong one[2];    /* R mod n */
    ulong R2[2];     /* R^2 mod n */
}
ll_mont_s;

typedef ll_mont_s ll_mont_t[1];

#define MMUL(r, a, b) \
    LL_MULMOD((r)[1], (r)[0], (a)[1], (a)[0], (b)[1], (b)[0], M->n1, M->n0, M->np)
#define MADD(r, a, b) \
    LL_ADDMOD((r)[1], (r)[0], (a)[1], (a)[0], (b)[1], (b)[0], M->n1, M->n0)
#define MSUB(r, a, b) \
    LL_SUBMOD((r)[1], (r)[0], (a)[1], (a)[0], (b)[1], (b)[0], M->n1, M->n0)
#define MSQR(r, a) \
    LL_SQRMOD((r)[1], (r)[0], (a)[1], (a)[0], M->n1, M->n0, M->np)

static void
ll_mont_init(ll_mont_t M, ulong n1, ulong n0)
{
    ulong num[5], quot[4], nvec[2];

    M->n0 = n0;
    M->n1 = n1;
    M->np = LL_NEG_NINV(n0);

    nvec[0] = n0;
    nvec[1] = n1;

    /* R^2 mod n, where R = 2^(2*FLINT_BITS) */
    num[0] = num[1] = num[2] = num[3] = 0;
    num[4] = 1;
    flint_mpn_tdiv_qr(quot, M->R2, num, 5, nvec, 2);

    /* R mod n = R^2 / R */
    LL_MULMOD(M->one[1], M->one[0], M->R2[1], M->R2[0], 0, 1, n1, n0, M->np);
}

/* convert the two-word value {a1,a0} in [0,n) into Montgomery form */
static void
ll_to_mont(nn_ptr r, ulong a1, ulong a0, const ll_mont_t M)
{
    LL_MULMOD(r[1], r[0], a1, a0, M->R2[1], M->R2[0], M->n1, M->n0, M->np);
}

/*
   Montgomery curve arithmetic on (X : Z) coordinates.  In both routines
   every input is consumed before any output is written, so the
   destination may alias the inputs other than the difference point.
*/

static void
ll_xz_double(nn_ptr X2, nn_ptr Z2, nn_srcptr X, nn_srcptr Z,
             nn_srcptr a24, const ll_mont_t M)
{
    ulong u[2], v[2], w[2];

    MADD(u, X, Z);  MSQR(u, u);      /* u = (X+Z)^2 */
    MSUB(v, X, Z);  MSQR(v, v);      /* v = (X-Z)^2 */
    MMUL(X2, u, v);                     /* X2 = u*v */
    MSUB(w, u, v);                      /* w = 4*X*Z */
    MMUL(u, w, a24);
    MADD(u, u, v);
    MMUL(Z2, w, u);
}

/* (X3:Z3) = (X1:Z1) + (X2:Z2) where (X0:Z0) is their difference */
static void
ll_xz_add(nn_ptr X3, nn_ptr Z3, nn_srcptr X1, nn_srcptr Z1,
          nn_srcptr X2, nn_srcptr Z2, nn_srcptr X0, nn_srcptr Z0,
          const ll_mont_t M)
{
    ulong u[2], v[2], w[2];

    MSUB(u, X2, Z2);
    MADD(v, X1, Z1);
    MMUL(u, u, v);
    MSUB(v, X1, Z1);
    MADD(w, X2, Z2);
    MMUL(v, v, w);
    MADD(w, u, v);
    MSUB(v, v, u);
    MSQR(w, w);
    MSQR(v, v);
    MMUL(X3, Z0, w);
    MMUL(Z3, X0, v);
}

/* (RX:RZ) = k*(X:Z) by the Montgomery ladder */
static void
ll_xz_mul(nn_ptr RX, nn_ptr RZ, nn_srcptr X, nn_srcptr Z, ulong k,
          nn_srcptr a24, const ll_mont_t M)
{
    ulong x1[2], z1[2], x2[2], z2[2];
    slong i;

    if (k == 0)
    {
        RX[0] = RX[1] = 0;
        RZ[0] = RZ[1] = 0;
        return;
    }

    x1[0] = X[0]; x1[1] = X[1];
    z1[0] = Z[0]; z1[1] = Z[1];

    if (k == 1)
    {
        RX[0] = x1[0]; RX[1] = x1[1];
        RZ[0] = z1[0]; RZ[1] = z1[1];
        return;
    }

    ll_xz_double(x2, z2, X, Z, a24, M);

    /* invariant: (x2:z2) - (x1:z1) = (X:Z) */
    for (i = (slong) FLINT_BIT_COUNT(k) - 2; i >= 0; i--)
    {
        if ((k >> i) & 1)
        {
            ll_xz_add(x1, z1, x1, z1, x2, z2, X, Z, M);
            ll_xz_double(x2, z2, x2, z2, a24, M);
        }
        else
        {
            ll_xz_add(x2, z2, x1, z1, x2, z2, X, Z, M);
            ll_xz_double(x1, z1, x1, z1, a24, M);
        }
    }

    RX[0] = x1[0]; RX[1] = x1[1];
    RZ[0] = z1[0]; RZ[1] = z1[1];
}

/* gcd(v, n); returns 1 and writes a proper divisor to factor */
static int
ll_gcd_factor(nn_ptr factor, nn_srcptr v, ulong n1, ulong n0)
{
    ulong nvec[2], vvec[2], g[2];
    mp_size_t gs;

    if ((v[0] | v[1]) == 0)
        return 0;

    nvec[0] = n0; nvec[1] = n1;
    vvec[0] = v[0]; vvec[1] = v[1];

    gs = flint_mpn_gcd(g, nvec, 2, vvec, v[1] ? 2 : 1);

    if (gs == 1)
    {
        if (g[0] == 1)
            return 0;
        factor[0] = g[0];
        factor[1] = 0;
        return 1;
    }

    if (g[0] == n0 && g[1] == n1)
        return 0;

    factor[0] = g[0];
    factor[1] = g[1];
    return 1;
}

/* stage 2 step; P is a primorial, tab[(i-mmin)*(maxj+1) + j] flags a prime hit */
#define LL_ECM_P 210

static int
ll_ecm_curve(nn_ptr factor, ulong n1, ulong n0, ulong sigma, ulong B1,
             const ll_mont_t M, const unsigned char * tab, ulong mmin, ulong mmax)
{
    ulong X[2], Z[2], a24[2];
    ulong sig[2], u[2], v[2], t[2], num[2], den[2], c5[2], c3[2], c16[2];
    int ret = 0;

    /*
       Suyama's parametrisation, in Montgomery form throughout:
           u = sigma^2 - 5,  v = 4*sigma,
           x0 = u^3,  z0 = v^3,
           a24 = (A+2)/4 = (v-u)^3 * (3u+v) / (16 * u^3 * v).
       Only the final division needs an inversion.
    */
    ll_to_mont(sig, 0, sigma, M);
    ll_to_mont(c5, 0, 5, M);
    ll_to_mont(c3, 0, 3, M);
    ll_to_mont(c16, 0, 16, M);

    MSQR(u, sig);
    MSUB(u, u, c5);                       /* u = sigma^2 - 5 */

    MADD(v, sig, sig);
    MADD(v, v, v);                        /* v = 4*sigma */

    MSQR(X, u);  MMUL(X, X, u);           /* x0 = u^3 */
    MSQR(Z, v);  MMUL(Z, Z, v);           /* z0 = v^3 */

    MSUB(t, v, u);
    MSQR(num, t);  MMUL(num, num, t);     /* (v-u)^3 */
    MMUL(t, u, c3);
    MADD(t, t, v);                        /* 3u + v */
    MMUL(num, num, t);

    MMUL(den, c16, X);
    MMUL(den, den, v);                    /* 16 * u^3 * v */

    /*
       Invert den.  _flint_mpn_gcdext_inplace wants both operands given as exactly
       n limbs with the modulus normalised, as in mpn_mod_inv; the gcd it
       returns is the factor of n when the inverse does not exist.
    */
    {
        ulong dord[2], nvec[2], tmp[3], one_ord[2], g[4], sv[4];
        mp_size_t gsize, ssize;

        /* leave Montgomery form: den * 1 / R gives the ordinary residue */
        one_ord[0] = 1; one_ord[1] = 0;
        MMUL(dord, den, one_ord);

        if ((dord[0] | dord[1]) == 0)
            goto cleanup;                 /* degenerate curve, skip it */

        nvec[0] = M->n0; nvec[1] = M->n1;
        tmp[0] = dord[0]; tmp[1] = dord[1];

        gsize = _flint_mpn_gcdext_inplace(g, sv, &ssize, tmp, 2, nvec, 2);

        if (!(gsize == 1 && g[0] == 1))
        {
            /* den shares a factor with n */
            if (!(gsize == 2 && g[0] == M->n0 && g[1] == M->n1))
            {
                factor[0] = g[0];
                factor[1] = (gsize > 1) ? g[1] : 0;
                ret = 1;
            }
            goto cleanup;
        }

        flint_mpn_zero(sv + FLINT_ABS(ssize), 2 - FLINT_ABS(ssize));
        /* the gcdext call destroyed nvec */
        nvec[0] = M->n0;
        nvec[1] = M->n1;
        if (ssize < 0 && (sv[0] | sv[1]) != 0)
            sub_ddmmss(sv[1], sv[0], nvec[1], nvec[0], sv[1], sv[0]);

        /* back into Montgomery form and combine */
        ll_to_mont(t, sv[1], sv[0], M);
        MMUL(a24, num, t);
    }

    /* ---------------- stage 1 ---------------- */
    {
        n_primes_t iter;
        ulong p;

        n_primes_init(iter);
        while ((p = n_primes_next(iter)) <= B1)
        {
            ulong q = p;
            while (q <= B1 / p)
                q *= p;
            ll_xz_mul(X, Z, X, Z, q, a24, M);
        }
        n_primes_clear(iter);
    }

    if (ll_gcd_factor(factor, Z, n1, n0))
    {
        ret = 1;
        goto cleanup;
    }

    if ((Z[0] | Z[1]) == 0)     /* point at infinity, nothing more to learn */
        goto cleanup;

    /* ---------------- stage 2 ---------------- */
    {
        const ulong P = LL_ECM_P;
        ulong maxj = (P + 1) / 2;
        ulong nj = (maxj >> 1) + 1;
        ulong row = maxj + 1;
        nn_ptr arrx, arrz;
        ulong Q0x2[2], Q0z2[2];
        ulong Qx[2], Qz[2], Rx[2], Rz[2], Qdx[2], Qdz[2];
        ulong g[4][2], a[2], b[2], sx[2], sz[2];
        ulong i, j;
        int gi = 0;

        arrx = flint_malloc(2 * nj * sizeof(ulong));
        arrz = flint_malloc(2 * nj * sizeof(ulong));

        /* arr[j>>1] = j*Q0 for odd j */
        arrx[0] = X[0]; arrx[1] = X[1];
        arrz[0] = Z[0]; arrz[1] = Z[1];
        ll_xz_double(Q0x2, Q0z2, X, Z, a24, M);
        ll_xz_add(arrx + 2, arrz + 2, Q0x2, Q0z2, arrx, arrz, arrx, arrz, M);
        for (j = 2; j < nj; j++)
            ll_xz_add(arrx + 2*j, arrz + 2*j, arrx + 2*(j-1), arrz + 2*(j-1),
                      Q0x2, Q0z2, arrx + 2*(j-2), arrz + 2*(j-2), M);

        ll_xz_mul(Qx, Qz, X, Z, P, a24, M);
        ll_xz_mul(Rx, Rz, Qx, Qz, mmin, a24, M);
        ll_xz_mul(Qdx, Qdz, Qx, Qz, mmin - 1, a24, M);

        for (j = 0; j < 4; j++)
        {
            g[j][0] = M->one[0];
            g[j][1] = M->one[1];
        }

        for (i = mmin; i <= mmax; i++)
        {
            const unsigned char * trow = tab + (i - mmin) * row;

            for (j = 1; j <= maxj; j += 2)
            {
                if (!trow[j])
                    continue;

                MMUL(a, Rx, arrz + 2*(j >> 1));
                MMUL(b, Rz, arrx + 2*(j >> 1));
                MSUB(a, a, b);
                MMUL(g[gi], g[gi], a);
                gi = (gi + 1) & 3;
            }

            sx[0] = Rx[0]; sx[1] = Rx[1];
            sz[0] = Rz[0]; sz[1] = Rz[1];
            ll_xz_add(Rx, Rz, Rx, Rz, Qx, Qz, Qdx, Qdz, M);
            Qdx[0] = sx[0]; Qdx[1] = sx[1];
            Qdz[0] = sz[0]; Qdz[1] = sz[1];
        }

        MMUL(g[0], g[0], g[1]);
        MMUL(g[2], g[2], g[3]);
        MMUL(g[0], g[0], g[2]);

        if (ll_gcd_factor(factor, g[0], n1, n0))
            ret = 1;

        flint_free(arrx);
        flint_free(arrz);
    }

cleanup:
    return ret;
}

int
oracle_n_ll_factor_ecm(nn_ptr factor, ulong nhi, ulong nlo, ulong curves,
                ulong B1, ulong B2, flint_rand_t state)
{
    ll_mont_t M;
    unsigned char * tab;
    ulong mmin, mmax, maxj, row, c;
    int ret = 0;

    if (nhi == 0 || (nlo & 1) == 0 || B1 < 2)
        return 0;

    if (B2 < B1)
        B2 = 100 * B1;

    mmin = (B1 + LL_ECM_P / 2) / LL_ECM_P;
    if (mmin == 0)
        mmin = 1;
    mmax = ((B2 - LL_ECM_P / 2) + LL_ECM_P - 1) / LL_ECM_P;
    if (mmax < mmin)
        mmax = mmin;
    maxj = (LL_ECM_P + 1) / 2;
    row = maxj + 1;

    /*
       Mark the (i,j) pairs for which i*P-j or i*P+j is a prime in (B1,B2].
       Walking the primes is cheaper than sieving to B2, and the table is
       built once for all curves.
    */
    tab = flint_calloc((mmax - mmin + 1) * row, sizeof(unsigned char));
    {
        n_primes_t iter;
        ulong p;

        n_primes_init(iter);
        while ((p = n_primes_next(iter)) <= B2)
        {
            ulong i, j;

            if (p <= B1)
                continue;

            i = (p + LL_ECM_P / 2) / LL_ECM_P;   /* nearest multiple of P */
            if (i < mmin || i > mmax)
                continue;
            j = (p > i * LL_ECM_P) ? (p - i * LL_ECM_P) : (i * LL_ECM_P - p);
            if (j <= maxj && (j & 1))
                tab[(i - mmin) * row + j] = 1;
        }
        n_primes_clear(iter);
    }

    ll_mont_init(M, nhi, nlo);

    for (c = 0; c < curves; c++)
    {
        ulong sigma = 6 + n_randint(state, UWORD(1) << 30);

        if (ll_ecm_curve(factor, nhi, nlo, sigma, B1, M, tab, mmin, mmax))
        {
            ret = 1;
            break;
        }
    }

    flint_free(tab);
    return ret;
}

#endif
