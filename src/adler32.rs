
//! adler32.c -- compute the Adler-32 checksum of a data stream
//! Copyright (C) 1995-2011, 2016 Mark Adler
//! For conditions of distribution and use, see copyright notice in zlib.h
//! for initializing zalloc, zfree, opaque
macro_rules! DO16 {
    ($buf:expr, $adler:expr, $sum2:expr) => {
        DO8!($buf, 0i32, $adler, $sum2);
        DO8!($buf, 8i32, $adler, $sum2);
    };
}

macro_rules! DO1 {
    ($buf:expr, $i:expr, $adler:expr, $sum2:expr) => {
        $adler = $adler
            .wrapping_add(unsafe { (*$buf.offset(($i) as isize) as i32) as c_ulong });
        $sum2 = $sum2.wrapping_add($adler);
    };
}

macro_rules! DO2 {
    ($buf:expr, $i:expr, $adler:expr, $sum2:expr) => {
        DO1!($buf, $i, $adler, $sum2);
        DO1!($buf, ($i) + 1, $adler, $sum2);
    };
}

macro_rules! DO4 {
    ($buf:expr, $i:expr, $adler:expr, $sum2:expr) => {
        DO2!($buf, $i, $adler, $sum2);
        DO2!($buf, ($i) + 2, $adler, $sum2);
    };
}

macro_rules! DO8 {
    ($buf:expr, $i:expr, $adler:expr, $sum2:expr) => {
        DO4!($buf, $i, $adler, $sum2);
        DO4!($buf, ($i) + 4, $adler, $sum2);
    };
}

macro_rules! MOD28 {
    ($a:expr) => {
        $a %= 65521;
    };
}

macro_rules! MOD63 {
    ($a:expr) => {
        $a %= 65521;
    };
}

macro_rules! MOD {
    ($a:expr) => {
        $a %= 65521;
    };
}

#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

use core::ffi::c_ulong;
#[cfg(target_env = "gnu")]
use slate_support::off64_t;
#[cfg(unix)]
use slate_support::off_t;
use slate_support::size_t;

#[cfg(all(target_arch = "aarch64", target_os = "freebsd"))]
core::arch::global_asm!(".symver __qsort_r_compat, qsort_r@FBSD_1.0");

#[cfg(all(target_arch = "x86_64", target_os = "freebsd"))]
core::arch::global_asm!(
    ".symver __qsort_r_compat, qsort_r@FBSD_1.0",
    options(att_syntax),
);

// @(#) $Id$
// largest prime smaller than 65536
// NMAX is the largest n such that 255n(n+1)/2 + (n+1)(BASE-1) <= 2^32-1
/// use NO_DIVIDE if your processor does not do division in hardware --
/// try it both ways to see which is faster
#[unsafe(no_mangle)]
extern "C-unwind" fn adler32_z(
    mut adler: c_ulong,
    mut buf: *const u8,
    mut len: size_t,
) -> c_ulong {
    let mut sum2: c_ulong = 0;
    let mut n: u32 = 0;
    // split Adler-32 into component sums
    sum2 = adler >> 16i32 & 0xffff;
    adler &= 0xffff;
    // in case user likes doing a byte at a time, keep it fast
    if len == 1 {
        adler = adler.wrapping_add(unsafe { (*buf.add(0) as i32) as c_ulong });
        if adler >= 65521 {
            adler = adler.wrapping_sub(65521);
        }
        sum2 = sum2.wrapping_add(adler);
        if sum2 >= 65521 {
            sum2 = sum2.wrapping_sub(65521);
        }
        return adler | sum2 << 16i32;
    }
    // initial Adler-32 value (deferred check for len == 1 speed)
    if buf.is_null() {
        return 1;
    }
    // in case short lengths are provided, keep it somewhat fast
    if len < 16 {
        loop {
            let __v1: size_t = len;
            len = __v1.wrapping_sub(1);
            if __v1 == 0 {
                break;
            }
            let __v0: *const u8 = buf;
            buf = unsafe { __v0.add(1) };
            adler = adler.wrapping_add(unsafe { (*__v0 as i32) as c_ulong });
            sum2 = sum2.wrapping_add(adler);
        }
        if adler >= 65521 {
            adler = adler.wrapping_sub(65521);
        }
        MOD28!(sum2); // only added so many BASE's
        return adler | sum2 << 16i32;
    }
    // do length NMAX blocks -- requires just one modulo operation
    while len >= 5552 {
        len = len.wrapping_sub(5552);
        n = (5552i32 / 16i32) as u32; // NMAX is divisible by 16
        loop {
            DO16!(buf, adler, sum2); // 16 sums unrolled
            buf = unsafe { buf.add(16) };
            let __v4: u32 = n.wrapping_sub(1);
            n = __v4;
            if __v4 == 0 {
                break;
            }
        }
        MOD!(adler);
        MOD!(sum2);
    }
    // do remaining bytes (less than NMAX, still just one modulo)
    if len != 0 {
        // avoid modulos if none remaining
        while len >= 16 {
            len = len.wrapping_sub(16);
            DO16!(buf, adler, sum2);
            buf = unsafe { buf.add(16) };
        }
        loop {
            let __v8: size_t = len;
            len = __v8.wrapping_sub(1);
            if __v8 == 0 {
                break;
            }
            let __v7: *const u8 = buf;
            buf = unsafe { __v7.add(1) };
            adler = adler.wrapping_add(unsafe { (*__v7 as i32) as c_ulong });
            sum2 = sum2.wrapping_add(adler);
        }
        MOD!(adler);
        MOD!(sum2);
    }
    // return recombined sums
    adler | sum2 << 16i32
}

#[unsafe(no_mangle)]
extern "C-unwind" fn adler32(adler: c_ulong, buf: *const u8, len: u32) -> c_ulong {
    adler32_z(adler, buf, len as size_t)
}

#[cfg(all(not(target_env = "gnu"), unix))]
type __SlateHoist_adler32_combine_ = off_t;

#[cfg(target_env = "gnu")]
type __SlateHoist_adler32_combine_ = off64_t;

#[cfg(windows)]
type __SlateHoist_adler32_combine_ = i64;

fn adler32_combine_(
    adler1: c_ulong,
    adler2: c_ulong,
    mut len2: __SlateHoist_adler32_combine_,
) -> c_ulong {
    let mut sum1: c_ulong = 0;
    let mut sum2: c_ulong = 0;
    // for negative len, return invalid adler32 as a clue for debugging
    if len2 < 0 {
        return 0xffffffff;
    }
    // the derivation of this formula is left as an exercise for the reader
    MOD63!(len2); // assumes len2 >= 0
    let rem: u32 = len2 as u32;
    sum1 = adler1 & 0xffff;
    sum2 = (rem as c_ulong).wrapping_mul(sum1);
    MOD!(sum2);
    sum1 = sum1.wrapping_add((adler2 & 0xffff).wrapping_add(65521).wrapping_sub(1));
    sum2 = sum2
        .wrapping_add(
            (adler1 >> 16i32 & 0xffff)
                .wrapping_add(adler2 >> 16i32 & 0xffff)
                .wrapping_add(65521)
                .wrapping_sub(rem as c_ulong),
        );
    if sum1 >= 65521 {
        sum1 = sum1.wrapping_sub(65521);
    }
    if sum1 >= 65521 {
        sum1 = sum1.wrapping_sub(65521);
    }
    if sum2 >= (65521u32 as c_ulong) << 1i32 {
        sum2 = sum2.wrapping_sub((65521u32 as c_ulong) << 1i32);
    }
    if sum2 >= 65521 {
        sum2 = sum2.wrapping_sub(65521);
    }
    sum1 | sum2 << 16i32
}

#[cfg(unix)]
type __SlateParam_adler32_combine_2 = off_t;

#[cfg(windows)]
type __SlateParam_adler32_combine_2 = i64;

#[unsafe(no_mangle)]
extern "C-unwind" fn adler32_combine(
    adler1: c_ulong,
    adler2: c_ulong,
    len2: __SlateParam_adler32_combine_2,
) -> c_ulong {
    #[cfg(not(target_env = "gnu"))]
    {
        return adler32_combine_(adler1, adler2, len2);
    }
    #[cfg(target_env = "gnu")]
    {
        return adler32_combine_(adler1, adler2, len2 as off64_t);
    }
}

#[cfg(all(not(target_env = "gnu"), unix))]
type __SlateHoist_adler32_combine64 = off_t;

#[cfg(target_env = "gnu")]
type __SlateHoist_adler32_combine64 = off64_t;

#[cfg(windows)]
type __SlateHoist_adler32_combine64 = i64;

#[unsafe(no_mangle)]
extern "C-unwind" fn adler32_combine64(
    adler1: c_ulong,
    adler2: c_ulong,
    len2: __SlateHoist_adler32_combine64,
) -> c_ulong {
    adler32_combine_(adler1, adler2, len2)
}
