constant ulong M52 = 0xffffffffffffful;
constant ulong SIGN = 1ul << 63;

inline ulong sd_from_float(float x) {
    uint u = as_type<uint>(x);
    ulong s = ulong(u >> 31) << 63;
    uint e = (u >> 23) & 0xff;
    return e == 0 ? s : s | (ulong(e + 896) << 52) | (ulong(u & 0x7fffffu) << 29);
}

inline float sd_to_float(ulong d) {
    int e = int((d >> 52) & 0x7ff) - 896;
    if (e <= 0) return as_type<float>(uint(d >> 32) & 0x80000000u);
    ulong m = d & M52;
    ulong r = m >> 29, rem = m & 0x1fffffff;
    r += (rem > 0x10000000 || (rem == 0x10000000 && (r & 1))) ? 1 : 0;
    return as_type<float>(uint(d >> 32) & 0x80000000u | uint((ulong(e) << 23) + r));
}

inline ulong sd_mul(ulong a, ulong b) {
    ulong s = (a ^ b) & SIGN;
    int ea = int((a >> 52) & 0x7ff), eb = int((b >> 52) & 0x7ff);
    if (ea == 0 || eb == 0) return s;
    ulong ma = (a & M52) | (1ul << 52), mb = (b & M52) | (1ul << 52);
    ulong lo = ma * mb, hi = mulhi(ma, mb);
    int e = ea + eb - 1023;
    ulong m, rest;
    if (hi >> 41) {
        m = (hi << 11) | (lo >> 53);
        rest = lo << 11;
        e += 1;
    } else {
        m = (hi << 12) | (lo >> 52);
        rest = lo << 12;
    }
    m += (rest > SIGN || (rest == SIGN && (m & 1))) ? 1 : 0;
    if (m >> 53) {
        m >>= 1;
        e += 1;
    }
    return s | (ulong(e) << 52) | (m & M52);
}

inline ulong sd_add(ulong a, ulong b) {
    if ((a << 1) < (b << 1)) {
        ulong t = a;
        a = b;
        b = t;
    }
    int ea = int((a >> 52) & 0x7ff), eb = int((b >> 52) & 0x7ff);
    if (eb == 0) return a;
    ulong ma = ((a & M52) | (1ul << 52)) << 10, mb = ((b & M52) | (1ul << 52)) << 10;
    int d = ea - eb;
    if (d > 63) {
        mb = 1;
    } else if (d > 0) {
        mb = (mb >> d) | ((mb << (64 - d)) != 0 ? 1ul : 0ul);
    }
    ulong m;
    int e = ea;
    if ((a ^ b) >> 63) {
        m = ma - mb;
        if (m == 0) return 0;
        int sh = int(clz(m)) - 1;
        m <<= sh;
        e -= sh;
    } else {
        m = ma + mb;
        if (m >> 63) {
            m = (m >> 1) | (m & 1);
            e += 1;
        }
    }
    ulong r = m >> 10, rem = m & 0x3ff;
    r += (rem > 0x200 || (rem == 0x200 && (r & 1))) ? 1 : 0;
    if (r >> 53) {
        r >>= 1;
        e += 1;
    }
    return (a & SIGN) | (ulong(e) << 52) | (r & M52);
}

inline ulong sd_mul_add(ulong a, ulong b, ulong c) {
    return sd_add(sd_mul(a, b), c);
}

constant ulong SD_A[4] = {0x3fc921fb54442d17ul, 0xbf54abbce6256a39ul, 0x3ec466bc5a518c16ul, 0xbe232bdc61074ff6ul};
constant ulong SD_B[4] = {0x3f93bd3cc9be45dcul, 0xbf103c1f081b0833ul, 0x3e755d3c6fc9ac1ful, 0xbdce1d3ff281b40dul};
constant ulong SD_TB[32] = {
    0x0000000000000000ul, 0x3fc8f8b83c69a60bul, 0x3fd87de2a6aea963ul, 0x3fe1c73b39ae68c8ul,
    0x3fe6a09e667f3bcdul, 0x3fea9b66290ea1a3ul, 0x3fed906bcf328d46ul, 0x3fef6297cff75cb0ul,
    0x3ff0000000000000ul, 0x3fef6297cff75cb0ul, 0x3fed906bcf328d46ul, 0x3fea9b66290ea1a3ul,
    0x3fe6a09e667f3bcdul, 0x3fe1c73b39ae68c8ul, 0x3fd87de2a6aea963ul, 0x3fc8f8b83c69a60bul,
    0x0000000000000000ul, 0xbfc8f8b83c69a60bul, 0xbfd87de2a6aea963ul, 0xbfe1c73b39ae68c8ul,
    0xbfe6a09e667f3bcdul, 0xbfea9b66290ea1a3ul, 0xbfed906bcf328d46ul, 0xbfef6297cff75cb0ul,
    0xbff0000000000000ul, 0xbfef6297cff75cb0ul, 0xbfed906bcf328d46ul, 0xbfea9b66290ea1a3ul,
    0xbfe6a09e667f3bcdul, 0xbfe1c73b39ae68c8ul, 0xbfd87de2a6aea963ul, 0xbfc8f8b83c69a60bul,
};
constant ulong SD_THIRTY_TWO_OVER_PI = 0x40145f306dc9c883ul;
constant ulong SD_ROUND = 0x4338000000000000ul;

inline float sinf_soft64(float x) {
    ulong xd = sd_from_float(x);
    ulong idh = sd_mul(SD_THIRTY_TWO_OVER_PI, xd);
    ulong t = sd_add(idh, SD_ROUND);
    int ia = int(uint(t));
    ulong z = sd_add(idh, sd_add(t, SD_ROUND ^ SIGN) ^ SIGN);
    ulong z2 = sd_mul(z, z), z4 = sd_mul(z2, z2);
    ulong aa = sd_mul_add(z4, sd_mul_add(z2, SD_A[3], SD_A[2]), sd_mul_add(z2, SD_A[1], SD_A[0]));
    ulong bb = sd_mul_add(z4, sd_mul_add(z2, SD_B[3], SD_B[2]), sd_mul_add(z2, SD_B[1], SD_B[0]));
    ulong s0 = SD_TB[ia & 31], c0 = SD_TB[(ia + 8) & 31];
    ulong r = sd_mul_add(bb ^ SIGN, sd_mul(z2, s0), sd_mul_add(aa, sd_mul(z, c0), s0));
    return sd_to_float(r);
}
