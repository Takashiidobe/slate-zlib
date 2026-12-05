
//! infback.c -- inflate using a call-back interface
//! Copyright (C) 1995-2026 Mark Adler
//! For conditions of distribution and use, see copyright notice in zlib.h
/// Load returned state from inflate_fast()
macro_rules! LOAD {
    ($put:expr, $strm:expr, $left:expr, $next:expr, $have:expr, $hold:expr, $state:expr, $bits:expr) => {
        $put = unsafe { (*$strm).next_out };
        $left = unsafe { (*$strm).avail_out };
        $next = unsafe { (*$strm).next_in };
        $have = unsafe { (*$strm).avail_in };
        $hold = unsafe { (*$state).hold };
        $bits = unsafe { (*$state).bits };
    };
}

/// Set state from registers for inflate_fast()
macro_rules! RESTORE {
    ($strm:expr, $put:expr, $left:expr, $next:expr, $have:expr, $state:expr, $hold:expr, $bits:expr) => {
        unsafe {
            (*$strm).next_out = $put;
            (*$strm).avail_out = $left;
            (*$strm).next_in = $next;
            (*$strm).avail_in = $have;
            (*$state).hold = $hold;
            (*$state).bits = $bits;
        }
    };
}

#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

#[cfg(all(target_arch = "arm", windows, not(feature = "zlib-debug")))]
unsafe extern "C" {
    fn memcpy(arg0: *mut (), arg1: *const (), arg2: size_t) -> *mut ();
}

#[cfg(all(target_os = "freebsd", feature = "zlib-debug"))]
unsafe extern "C" {
    static mut __stderrp: *mut slate_support::FILE;
}

#[cfg(feature = "zlib-debug")]
unsafe extern "C" {
    static mut z_verbose: i32;
}

unsafe extern "C" {
    fn zcalloc(arg0: *mut (), arg1: u32, arg2: u32) -> *mut ();
    fn zcfree(arg0: *mut (), arg1: *mut ());
    fn inflate_table(
        arg0: u32,
        arg1: *mut u16,
        arg2: u32,
        arg3: *mut *mut __SlateRecord_inftrees_h_24,
        arg4: *mut u32,
        arg5: *mut u16,
    ) -> i32;
    fn inflate_fixed(arg0: *mut inflate_state);
    fn inflate_fast(arg0: *mut z_stream_s, arg1: u32);
}

use core::ffi::c_char;
use core::ffi::c_ulong;
use slate_support::size_t;

#[repr(C)]
#[derive(Clone, Copy)]
struct internal_state {}

#[repr(C)]
#[derive(Clone, Copy)]
struct z_stream_s {
    next_in: *mut u8,
    avail_in: u32,
    total_in: c_ulong,
    next_out: *mut u8,
    avail_out: u32,
    total_out: c_ulong,
    msg: *mut c_char,
    state: *mut internal_state,
    zalloc: Option<unsafe extern "C-unwind" fn(*mut (), u32, u32) -> *mut ()>,
    zfree: Option<unsafe extern "C-unwind" fn(*mut (), *mut ())>,
    opaque: *mut (),
    data_type: i32,
    adler: c_ulong,
    reserved: c_ulong,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct gz_header_s {
    text: i32,
    time: c_ulong,
    xflags: i32,
    os: i32,
    extra: *mut u8,
    extra_len: u32,
    extra_max: u32,
    name: *mut u8,
    name_max: u32,
    comment: *mut u8,
    comm_max: u32,
    hcrc: i32,
    done: i32,
}

// for initializing zalloc, zfree, opaque
#[repr(C)]
#[derive(Clone, Copy)]
struct __SlateRecord_inftrees_h_24 {
    op: u8,
    bits: u8,
    val: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct inflate_state {
    strm: *mut z_stream_s,
    mode: u32,
    last: i32,
    wrap: i32,
    havedict: i32,
    flags: i32,
    dmax: u32,
    check: c_ulong,
    total: c_ulong,
    head: *mut gz_header_s,
    wbits: u32,
    wsize: u32,
    whave: u32,
    wnext: u32,
    window: *mut u8,
    hold: c_ulong,
    bits: u32,
    length: u32,
    offset: u32,
    extra: u32,
    lencode: *const __SlateRecord_inftrees_h_24,
    distcode: *const __SlateRecord_inftrees_h_24,
    lenbits: u32,
    distbits: u32,
    ncode: u32,
    nlen: u32,
    ndist: u32,
    have: u32,
    next: *mut __SlateRecord_inftrees_h_24,
    lens: [u16; 320],
    work: [u16; 288],
    #[cfg(not(feature = "pkzip-bug"))]
    codes: [__SlateRecord_inftrees_h_24; 1444],
    #[cfg(feature = "pkzip-bug")]
    codes: [__SlateRecord_inftrees_h_24; 1448],
    sane: i32,
    back: i32,
    was: u32,
}

const CODES: u32 = 0;

const LENS: u32 = 1;

const DISTS: u32 = 2;

const TYPE: u32 = 16191;

const STORED: u32 = 16193;

const TABLE: u32 = 16196;

const LEN: u32 = 16200;

const DONE: u32 = 16208;

const BAD: u32 = 16209;

#[cfg(not(target_arch = "x86_64"))]
#[repr(C)]
struct __SlateAlignLargeArray<T>(T);

#[cfg(target_arch = "x86_64")]
#[repr(C, align(16))]
struct __SlateAlignLargeArray<T>(T);

unsafe impl<T> Sync for __SlateAlignLargeArray<T> {}

// This code is largely copied from inflate.c.  Normally either infback.o or
// inflate.o would be linked into an application--not both.  The interface
// with inffast.c is retained so that optimized assembler-coded versions of
// inflate_fast() can be used with either inflate.c or infback.c.
/// strm provides memory allocation functions in zalloc and zfree, or
/// Z_NULL to use the library memory allocation functions.
///
/// windowBits is in the range 8..15, and window is a user-supplied
/// window and output buffer that is 2**windowBits bytes.
#[unsafe(no_mangle)]
extern "C-unwind" fn inflateBackInit_(
    strm: *mut z_stream_s,
    windowBits: i32,
    window: *mut u8,
    version: *const c_char,
    stream_size: i32,
) -> i32 {
    if version.is_null()
        || unsafe {
            (*version.add(0) as i32)
                != (*(c"1.3.2.1-motley".as_ptr() as *mut c_char).add(0) as i32)
        } || stream_size != (core::mem::size_of::<z_stream_s>() as i32) {
        return -6;
    }
    if strm.is_null() || window.is_null() || windowBits < 8 || windowBits > 15 {
        return -2;
    }
    unsafe {
        (*strm).msg = core::ptr::null_mut::<c_char>();
    } // in case we return an error
    if (unsafe { (*strm).zalloc }) == None {
        unsafe {
            (*strm).zalloc = core::mem::transmute::<*const (), Option<unsafe extern "C-unwind" fn(*mut (), u32, u32) -> *mut ()>>(
                zcalloc as *const (),
            );
            (*strm).opaque = core::ptr::null_mut::<()>();
        }
    }
    if (unsafe { (*strm).zfree }) == None {
        unsafe {
            (*strm).zfree = core::mem::transmute::<*const (), Option<unsafe extern "C-unwind" fn(*mut (), *mut ())>>(
                zcfree as *const (),
            );
        }
    }
    let state: *mut inflate_state = ZALLOC__2!(
        strm,
        1i32,
        core::mem::size_of::<inflate_state>() as size_t
    ) as *mut inflate_state;
    if state.is_null() {
        return -4;
    }
    Tracev!(slate_support::stderr(), c"inflate: allocated\n".as_ptr() as *mut c_char);
    unsafe {
        (*strm).state = state as *mut internal_state;
        (*state).dmax = 32768;
        (*state).wbits = windowBits as u32;
        (*state).wsize = 1u32 << windowBits;
        (*state).window = window;
        (*state).wnext = 0;
        (*state).whave = 0;
        (*state).sane = 1;
    }
    0
}

#[cfg(any(target_os = "freebsd", all(not(any(target_os = "freebsd", all(target_arch = "arm", windows))), not(feature = "zlib-debug"))))]
use slate_support::memcpy;

#[cfg(all(target_arch = "aarch64", target_os = "freebsd"))]
core::arch::global_asm!(".symver __qsort_r_compat, qsort_r@FBSD_1.0");

#[cfg(all(target_arch = "x86_64", target_os = "freebsd"))]
core::arch::global_asm!(
    ".symver __qsort_r_compat, qsort_r@FBSD_1.0",
    options(att_syntax),
);

// Macros for inflateBack():
// Assure that some input is available.  If input is requested, but denied,
// then return a Z_BUF_ERROR from inflateBack().
// Get a byte of input into the bit accumulator, or return from inflateBack()
// with an error if there is no input available.
// Assure that there are at least n bits in the bit accumulator.  If there is
// not enough available input to do that, then return from inflateBack() with
// an error.
// Assure that some output space is available, by writing out the window
// if it's full.  If the write fails, return from inflateBack() with a
// Z_BUF_ERROR.
/// strm provides the memory allocation functions and window buffer on input,
/// and provides information on the unused input on return.  For Z_DATA_ERROR
/// returns, strm will also provide an error message.
///
/// in() and out() are the call-back input and output functions.  When
/// inflateBack() needs more input, it calls in().  When inflateBack() has
/// filled the window with output, or when it completes with data in the
/// window, it calls out() to write out the data.  The application must not
/// change the provided input until in() is called again or inflateBack()
/// returns.  The application must not change the window/output buffer until
/// inflateBack() returns.
///
/// in() and out() are called with a descriptor parameter provided in the
/// inflateBack() call.  This parameter can be a structure that provides the
/// information required to do the read or write, as well as accumulated
/// information on the input and output such as totals and check values.
///
/// in() should return zero on failure.  out() should return non-zero on
/// failure.  If either in() or out() fails, than inflateBack() returns a
/// Z_BUF_ERROR.  strm->next_in can be checked for Z_NULL to see whether it
/// was in() or out() that caused in the error.  Otherwise,  inflateBack()
/// returns Z_STREAM_END on success, Z_DATA_ERROR for an deflate format
/// error, or Z_MEM_ERROR if it could not allocate memory for the state.
/// inflateBack() can also return Z_STREAM_ERROR if the input parameters
/// are not correct, i.e. strm is Z_NULL or the state was not initialized.
#[unsafe(no_mangle)]
extern "C-unwind" fn inflateBack(
    mut strm: *mut z_stream_s,
    r#in: Option<unsafe extern "C-unwind" fn(*mut (), *mut *mut u8) -> u32>,
    in_desc: *mut (),
    out: Option<unsafe extern "C-unwind" fn(*mut (), *mut u8, u32) -> i32>,
    out_desc: *mut (),
) -> i32 {
    let mut state: *mut inflate_state = unsafe { core::mem::zeroed() };
    let mut next: *mut u8 = unsafe { core::mem::zeroed() }; // next input
    let mut put: *mut u8 = unsafe { core::mem::zeroed() }; // next output
    let mut have: u32 = 0;
    let mut left: u32 = 0; // available input and output
    let mut hold: c_ulong = 0; // bit buffer
    let mut bits: u32 = 0; // bits in bit buffer
    let mut copy: u32 = 0; // number of stored or match bytes to copy
    let mut from: *mut u8 = unsafe {
        core::mem::zeroed()
    }; // where to copy match bytes from
    let mut here: __SlateRecord_inftrees_h_24 = unsafe {
        core::mem::zeroed()
    }; // current decoding table entry
    let mut last: __SlateRecord_inftrees_h_24 = unsafe {
        core::mem::zeroed()
    }; // parent table entry
    let mut len: u32 = 0; // length to copy for repeats, bits to drop
    let mut ret: i32 = 0; // return code
    // permutation of code lengths
    // Check that the strm exists and that the state was initialized
    if strm.is_null() || unsafe { (*strm).state.is_null() } {
        return -2;
    }
    state = unsafe { (*strm).state as *mut inflate_state };
    // Reset the state
    unsafe {
        (*strm).msg = core::ptr::null_mut::<c_char>();
        (*state).mode = TYPE;
        (*state).last = 0;
        (*state).whave = 0;
    }
    next = unsafe { (*strm).next_in };
    have = if !next.is_null() { unsafe { (*strm).avail_in } } else { 0 };
    hold = 0;
    bits = 0;
    put = unsafe { (*state).window };
    left = unsafe { (*state).wsize };
    // Inflate until end of block marked as last
    '__slate_break_0: {
        loop {
            '__slate_break_1: {
                match unsafe { (*state).mode } {
                    TYPE => {
                        if (unsafe { (*state).last }) != 0 {
                            BYTEBITS!(hold, bits);
                            unsafe {
                                (*state).mode = DONE;
                            }
                        } else {
                            // determine and dispatch block type
                            while bits < (3i32 as u32) {
                                if have == 0 {
                                    have = unsafe {
                                        r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                    };
                                    if have == 0 {
                                        next = core::ptr::null_mut::<u8>();
                                        ret = -5;
                                        break '__slate_break_0;
                                    }
                                }
                                have = have.wrapping_sub(1);
                                let __v2: *mut u8 = next;
                                next = unsafe { __v2.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v2 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            unsafe {
                                (*state).last = BITS!(1i32, hold) as i32;
                            }
                            DROPBITS!(1i32, hold, bits);
                            match BITS!(2i32, hold) {
                                0 => {
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     stored block%s\n".as_ptr() as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    } // stored block
                                    unsafe {
                                        (*state).mode = STORED;
                                    }
                                }
                                1 => {
                                    unsafe { inflate_fixed(state) }; // fixed block
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     fixed codes block%s\n".as_ptr()
                                                as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    }
                                    unsafe {
                                        (*state).mode = LEN;
                                    } // decode codes
                                }
                                2 => {
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     dynamic codes block%s\n".as_ptr()
                                                as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    } // dynamic block
                                    unsafe {
                                        (*state).mode = TABLE;
                                    }
                                }
                                _ => {
                                    unsafe {
                                        (*strm).msg = c"invalid block type".as_ptr() as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                }
                            }
                            DROPBITS!(2i32, hold, bits);
                        }
                    }
                    STORED => {
                        BYTEBITS!(hold, bits); // get and verify stored block length
                        // go to byte boundary
                        while bits < (32i32 as u32) {
                            if have == 0 {
                                have = unsafe {
                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                };
                                if have == 0 {
                                    next = core::ptr::null_mut::<u8>();
                                    ret = -5;
                                    break '__slate_break_0;
                                }
                            }
                            have = have.wrapping_sub(1);
                            let __v5: *mut u8 = next;
                            next = unsafe { __v5.add(1) };
                            hold = hold
                                .wrapping_add((unsafe { *__v5 as c_ulong }) << bits);
                            bits = bits.wrapping_add(8);
                        }
                        if hold & 0xffff != hold >> 16i32 ^ 0xffff {
                            unsafe {
                                (*strm).msg = c"invalid stored block lengths".as_ptr()
                                    as *mut c_char;
                                (*state).mode = BAD;
                            }
                        } else {
                            unsafe {
                                (*state).length = (hold as u32) & 0xffff;
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:       stored length %u\n".as_ptr()
                                            as *mut c_char,
                                        (*state).length
                                    );
                                }
                            }
                            INITBITS!(hold, bits);
                            // copy stored block from input to output
                            while (unsafe { (*state).length }) != 0 {
                                copy = unsafe { (*state).length };
                                if have == 0 {
                                    have = unsafe {
                                        r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                    };
                                    if have == 0 {
                                        next = core::ptr::null_mut::<u8>();
                                        ret = -5;
                                        break '__slate_break_0;
                                    }
                                }
                                if left == 0 {
                                    put = unsafe { (*state).window };
                                    left = unsafe { (*state).wsize };
                                    unsafe {
                                        (*state).whave = left;
                                    }
                                    if (unsafe { out.unwrap()(out_desc, put, left) }) != 0 {
                                        ret = -5;
                                        break '__slate_break_0;
                                    }
                                }
                                if copy > have {
                                    copy = have;
                                }
                                if copy > left {
                                    copy = left;
                                }
                                #[cfg(any(unix, not(target_arch = "arm")))]
                                {
                                    unsafe {
                                        core::ptr::copy_nonoverlapping(
                                            ((next as *const ()) as *const core::ffi::c_void)
                                                as *const u8,
                                            ((put as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                                            ((copy as size_t) as usize) as usize,
                                        )
                                    };
                                }
                                #[cfg(all(target_arch = "arm", windows))]
                                {
                                    unsafe {
                                        core::ptr::copy_nonoverlapping(
                                            (next as *const ()) as *const u8,
                                            (put as *mut ()) as *mut u8,
                                            (copy as size_t) as usize,
                                        )
                                    };
                                }
                                have = have.wrapping_sub(copy);
                                next = unsafe { next.add(copy as usize) };
                                left = left.wrapping_sub(copy);
                                put = unsafe { put.add(copy as usize) };
                                unsafe {
                                    (*state).length = (*state).length.wrapping_sub(copy);
                                }
                            }
                            #[cfg(feature = "zlib-debug")]
                            {
                                Tracev!(
                                    slate_support::stderr(),
                                    c"inflate:       stored end\n".as_ptr() as *mut c_char
                                );
                            }
                            unsafe {
                                (*state).mode = TYPE;
                            }
                        }
                    }
                    TABLE => {
                        while bits < (14i32 as u32) {
                            if have == 0 {
                                have = unsafe {
                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                };
                                if have == 0 {
                                    next = core::ptr::null_mut::<u8>();
                                    ret = -5;
                                    break '__slate_break_0;
                                }
                            }
                            have = have.wrapping_sub(1);
                            let __v8: *mut u8 = next;
                            next = unsafe { __v8.add(1) };
                            hold = hold
                                .wrapping_add((unsafe { *__v8 as c_ulong }) << bits);
                            bits = bits.wrapping_add(8);
                        } // get dynamic table entries descriptor
                        unsafe {
                            (*state).nlen = BITS!(5i32, hold).wrapping_add(257);
                        }
                        DROPBITS!(5i32, hold, bits);
                        unsafe {
                            (*state).ndist = BITS!(5i32, hold).wrapping_add(1);
                        }
                        DROPBITS!(5i32, hold, bits);
                        unsafe {
                            (*state).ncode = BITS!(4i32, hold).wrapping_add(4);
                        }
                        DROPBITS!(4i32, hold, bits);
                        #[cfg(not(feature = "pkzip-bug"))]
                        {
                            if (unsafe { (*state).nlen }) > 286
                                || (unsafe { (*state).ndist }) > 30 {
                                unsafe {
                                    (*strm).msg = c"too many length or distance symbols"
                                        .as_ptr() as *mut c_char;
                                    (*state).mode = BAD;
                                }
                            } else {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:       table sizes ok\n".as_ptr() as *mut c_char
                                    );
                                }
                                // get code length code lengths (not a typo)
                                unsafe {
                                    (*state).have = 0;
                                }
                                while unsafe { (*state).have < (*state).ncode } {
                                    while bits < (3i32 as u32) {
                                        if have == 0 {
                                            have = unsafe {
                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                            };
                                            if have == 0 {
                                                next = core::ptr::null_mut::<u8>();
                                                ret = -5;
                                                break '__slate_break_0;
                                            }
                                        }
                                        have = have.wrapping_sub(1);
                                        let __v10: *mut u8 = next;
                                        next = unsafe { __v10.add(1) };
                                        hold = hold
                                            .wrapping_add((unsafe { *__v10 as c_ulong }) << bits);
                                        bits = bits.wrapping_add(8);
                                    }
                                    let __v12: *mut inflate_state = state;
                                    let __v13: u32 = unsafe { (*__v12).have };
                                    unsafe {
                                        (*__v12).have = __v13.wrapping_add(1);
                                        *(*state).lens
                                            .as_mut_ptr()
                                            .offset((order.0[__v13 as usize] as i32) as isize) = BITS!(
                                            3i32,
                                            hold
                                        ) as u16;
                                    }
                                    DROPBITS!(3i32, hold, bits);
                                }
                                while (unsafe { (*state).have }) < 19 {
                                    let __v15: *mut inflate_state = state;
                                    let __v16: u32 = unsafe { (*__v15).have };
                                    unsafe {
                                        (*__v15).have = __v16.wrapping_add(1);
                                        *(*state).lens
                                            .as_mut_ptr()
                                            .offset((order.0[__v16 as usize] as i32) as isize) = 0;
                                    }
                                }
                                unsafe {
                                    (*state).next = (*state).codes.as_mut_ptr();
                                    (*state).lencode = (*state).next
                                        as *const __SlateRecord_inftrees_h_24;
                                    (*state).lenbits = 7;
                                }
                                ret = unsafe {
                                    inflate_table(
                                        CODES,
                                        (*state).lens.as_mut_ptr(),
                                        19u32,
                                        core::ptr::addr_of_mut!((*state).next),
                                        core::ptr::addr_of_mut!((*state).lenbits),
                                        (*state).work.as_mut_ptr(),
                                    )
                                };
                                if ret != 0 {
                                    unsafe {
                                        (*strm).msg = c"invalid code lengths set".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                } else {
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:       code lengths ok\n".as_ptr() as *mut c_char
                                        );
                                    }
                                    // get length and distance code code lengths
                                    unsafe {
                                        (*state).have = 0;
                                    }
                                    while unsafe {
                                        (*state).have < (*state).nlen.wrapping_add((*state).ndist)
                                    } {
                                        loop {
                                            here = unsafe {
                                                *(*state).lencode
                                                    .add(BITS!((*state).lenbits, hold) as usize)
                                            };
                                            if (here.bits as u32) <= bits {
                                                break;
                                            }
                                            if have == 0 {
                                                have = unsafe {
                                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                };
                                                if have == 0 {
                                                    next = core::ptr::null_mut::<u8>();
                                                    ret = -5;
                                                    break '__slate_break_0;
                                                }
                                            }
                                            have = have.wrapping_sub(1);
                                            let __v19: *mut u8 = next;
                                            next = unsafe { __v19.add(1) };
                                            hold = hold
                                                .wrapping_add((unsafe { *__v19 as c_ulong }) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                        if (here.val as i32) < 16 {
                                            DROPBITS__2!(here.bits, hold, bits);
                                            let __v20: *mut inflate_state = state;
                                            let __v21: u32 = unsafe { (*__v20).have };
                                            unsafe {
                                                (*__v20).have = __v21.wrapping_add(1);
                                                *(*state).lens.as_mut_ptr().add(__v21 as usize) = here.val;
                                            }
                                        } else {
                                            if (here.val as i32) == 16 {
                                                while bits < (((here.bits as i32) + 2) as u32) {
                                                    if have == 0 {
                                                        have = unsafe {
                                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                        };
                                                        if have == 0 {
                                                            next = core::ptr::null_mut::<u8>();
                                                            ret = -5;
                                                            break '__slate_break_0;
                                                        }
                                                    }
                                                    have = have.wrapping_sub(1);
                                                    let __v22: *mut u8 = next;
                                                    next = unsafe { __v22.add(1) };
                                                    hold = hold
                                                        .wrapping_add((unsafe { *__v22 as c_ulong }) << bits);
                                                    bits = bits.wrapping_add(8);
                                                }
                                                DROPBITS__2!(here.bits, hold, bits);
                                                if (unsafe { (*state).have }) == 0 {
                                                    unsafe {
                                                        (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                            as *mut c_char;
                                                        (*state).mode = BAD;
                                                    }
                                                    break;
                                                }
                                                len = unsafe {
                                                    *(*state).lens
                                                        .as_mut_ptr()
                                                        .add((*state).have.wrapping_sub(1) as usize) as u32
                                                };
                                                copy = 3u32.wrapping_add(BITS!(2i32, hold));
                                                DROPBITS!(2i32, hold, bits);
                                            } else {
                                                if (here.val as i32) == 17 {
                                                    while bits < (((here.bits as i32) + 3) as u32) {
                                                        if have == 0 {
                                                            have = unsafe {
                                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                            };
                                                            if have == 0 {
                                                                next = core::ptr::null_mut::<u8>();
                                                                ret = -5;
                                                                break '__slate_break_0;
                                                            }
                                                        }
                                                        have = have.wrapping_sub(1);
                                                        let __v25: *mut u8 = next;
                                                        next = unsafe { __v25.add(1) };
                                                        hold = hold
                                                            .wrapping_add((unsafe { *__v25 as c_ulong }) << bits);
                                                        bits = bits.wrapping_add(8);
                                                    }
                                                    DROPBITS__2!(here.bits, hold, bits);
                                                    len = 0;
                                                    copy = 3u32.wrapping_add(BITS!(3i32, hold));
                                                    DROPBITS!(3i32, hold, bits);
                                                } else {
                                                    while bits < (((here.bits as i32) + 7) as u32) {
                                                        if have == 0 {
                                                            have = unsafe {
                                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                            };
                                                            if have == 0 {
                                                                next = core::ptr::null_mut::<u8>();
                                                                ret = -5;
                                                                break '__slate_break_0;
                                                            }
                                                        }
                                                        have = have.wrapping_sub(1);
                                                        let __v27: *mut u8 = next;
                                                        next = unsafe { __v27.add(1) };
                                                        hold = hold
                                                            .wrapping_add((unsafe { *__v27 as c_ulong }) << bits);
                                                        bits = bits.wrapping_add(8);
                                                    }
                                                    DROPBITS__2!(here.bits, hold, bits);
                                                    len = 0;
                                                    copy = 11u32.wrapping_add(BITS!(7i32, hold));
                                                    DROPBITS!(7i32, hold, bits);
                                                }
                                            }
                                            if unsafe {
                                                (*state).have.wrapping_add(copy)
                                                    > (*state).nlen.wrapping_add((*state).ndist)
                                            } {
                                                unsafe {
                                                    (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                        as *mut c_char;
                                                    (*state).mode = BAD;
                                                }
                                                break;
                                            }
                                            loop {
                                                let __v31: u32 = copy;
                                                copy = __v31.wrapping_sub(1);
                                                if __v31 == 0 {
                                                    break;
                                                }
                                                let __v29: *mut inflate_state = state;
                                                let __v30: u32 = unsafe { (*__v29).have };
                                                unsafe {
                                                    (*__v29).have = __v30.wrapping_add(1);
                                                    *(*state).lens.as_mut_ptr().add(__v30 as usize) = len
                                                        as u16;
                                                }
                                            }
                                        }
                                    }
                                    // handle error breaks in while
                                    if (unsafe { (*state).mode }) != BAD {
                                        // check for end-of-block code (better have one)
                                        if (unsafe { *(*state).lens.as_mut_ptr().add(256) as i32 })
                                            == 0 {
                                            unsafe {
                                                (*strm).msg = c"invalid code -- missing end-of-block"
                                                    .as_ptr() as *mut c_char;
                                                (*state).mode = BAD;
                                            }
                                        } else {
                                            // build code tables -- note: do not change the lenbits or distbits
                                            // values here (9 and 6) without reading the comments in inftrees.h
                                            // concerning the ENOUGH constants, which depend on those values
                                            unsafe {
                                                (*state).next = (*state).codes.as_mut_ptr();
                                                (*state).lencode = (*state).next
                                                    as *const __SlateRecord_inftrees_h_24;
                                                (*state).lenbits = 9;
                                            }
                                            ret = unsafe {
                                                inflate_table(
                                                    LENS,
                                                    (*state).lens.as_mut_ptr(),
                                                    (*state).nlen,
                                                    core::ptr::addr_of_mut!((*state).next),
                                                    core::ptr::addr_of_mut!((*state).lenbits),
                                                    (*state).work.as_mut_ptr(),
                                                )
                                            };
                                            if ret != 0 {
                                                unsafe {
                                                    (*strm).msg = c"invalid literal/lengths set".as_ptr()
                                                        as *mut c_char;
                                                    (*state).mode = BAD;
                                                }
                                            } else {
                                                unsafe {
                                                    (*state).distcode = (*state).next
                                                        as *const __SlateRecord_inftrees_h_24;
                                                    (*state).distbits = 6;
                                                }
                                                ret = unsafe {
                                                    inflate_table(
                                                        DISTS,
                                                        (*state).lens.as_mut_ptr().add((*state).nlen as usize),
                                                        (*state).ndist,
                                                        core::ptr::addr_of_mut!((*state).next),
                                                        core::ptr::addr_of_mut!((*state).distbits),
                                                        (*state).work.as_mut_ptr(),
                                                    )
                                                };
                                                if ret != 0 {
                                                    unsafe {
                                                        (*strm).msg = c"invalid distances set".as_ptr()
                                                            as *mut c_char;
                                                        (*state).mode = BAD;
                                                    }
                                                } else {
                                                    #[cfg(feature = "zlib-debug")]
                                                    {
                                                        Tracev!(
                                                            slate_support::stderr(),
                                                            c"inflate:       codes ok\n".as_ptr() as *mut c_char
                                                        );
                                                    }
                                                    unsafe {
                                                        (*state).mode = LEN;
                                                    }
                                                    // fallthrough
                                                    if have >= 6 && left >= 258 {
                                                        RESTORE!(strm, put, left, next, have, state, hold, bits);
                                                        unsafe { inflate_fast(strm, (*state).wsize) };
                                                        LOAD!(put, strm, left, next, have, hold, state, bits);
                                                    } else {
                                                        // use inflate_fast() if we have enough input and output
                                                        // get a literal, length, or end-of-block code
                                                        loop {
                                                            here = unsafe {
                                                                *(*state).lencode
                                                                    .add(BITS!((*state).lenbits, hold) as usize)
                                                            };
                                                            if (here.bits as u32) <= bits {
                                                                break;
                                                            }
                                                            if have == 0 {
                                                                have = unsafe {
                                                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                };
                                                                if have == 0 {
                                                                    next = core::ptr::null_mut::<u8>();
                                                                    ret = -5;
                                                                    break '__slate_break_0;
                                                                }
                                                            }
                                                            have = have.wrapping_sub(1);
                                                            let __t1: *mut u8 = next;
                                                            next = unsafe { __t1.add(1) };
                                                            hold = hold
                                                                .wrapping_add((unsafe { *__t1 as c_ulong }) << bits);
                                                            bits = bits.wrapping_add(8);
                                                        }
                                                        if here.op != 0 && (here.op as i32) & 0xf0 == 0 {
                                                            last = here;
                                                            loop {
                                                                here = unsafe {
                                                                    *(*state).lencode
                                                                        .add(
                                                                            ((last.val as i32) as u32)
                                                                                .wrapping_add(
                                                                                    BITS!((last.bits as i32) + (last.op as i32), hold)
                                                                                        >> (last.bits as i32),
                                                                                ) as usize,
                                                                        )
                                                                };
                                                                if (((last.bits as i32) + (here.bits as i32)) as u32)
                                                                    <= bits {
                                                                    break;
                                                                }
                                                                if have == 0 {
                                                                    have = unsafe {
                                                                        r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                    };
                                                                    if have == 0 {
                                                                        next = core::ptr::null_mut::<u8>();
                                                                        ret = -5;
                                                                        break '__slate_break_0;
                                                                    }
                                                                }
                                                                have = have.wrapping_sub(1);
                                                                let __t2: *mut u8 = next;
                                                                next = unsafe { __t2.add(1) };
                                                                hold = hold
                                                                    .wrapping_add((unsafe { *__t2 as c_ulong }) << bits);
                                                                bits = bits.wrapping_add(8);
                                                            }
                                                            DROPBITS__2!(last.bits, hold, bits);
                                                        }
                                                        DROPBITS__2!(here.bits, hold, bits);
                                                        unsafe {
                                                            (*state).length = here.val as u32;
                                                        }
                                                        // process literal
                                                        if (here.op as i32) == 0 {
                                                            #[cfg(feature = "zlib-debug")]
                                                            {
                                                                Tracevv!(
                                                                    slate_support::stderr(),
                                                                    if (here.val as i32) >= 0x20 && (here.val as i32) < 0x7f {
                                                                        c"inflate:         literal '%c'\n".as_ptr() as *mut c_char
                                                                    } else {
                                                                        c"inflate:         literal 0x%02x\n".as_ptr() as *mut c_char
                                                                    },
                                                                    here.val as i32
                                                                );
                                                            }
                                                            if left == 0 {
                                                                put = unsafe { (*state).window };
                                                                left = unsafe { (*state).wsize };
                                                                unsafe {
                                                                    (*state).whave = left;
                                                                }
                                                                if (unsafe { out.unwrap()(out_desc, put, left) }) != 0 {
                                                                    ret = -5;
                                                                    break '__slate_break_0;
                                                                }
                                                            }
                                                            let __t3: *mut u8 = put;
                                                            put = unsafe { __t3.add(1) };
                                                            unsafe {
                                                                *__t3 = (*state).length as u8;
                                                            }
                                                            left = left.wrapping_sub(1);
                                                            unsafe {
                                                                (*state).mode = LEN;
                                                            }
                                                            break '__slate_break_1;
                                                        }
                                                        // process end of block
                                                        if (here.op as i32) & 32 != 0 {
                                                            #[cfg(feature = "zlib-debug")]
                                                            {
                                                                Tracevv!(
                                                                    slate_support::stderr(),
                                                                    c"inflate:         end of block\n".as_ptr() as *mut c_char
                                                                );
                                                            }
                                                            unsafe {
                                                                (*state).mode = TYPE;
                                                            }
                                                        } else {
                                                            // invalid code
                                                            if (here.op as i32) & 64 != 0 {
                                                                unsafe {
                                                                    (*strm).msg = c"invalid literal/length code".as_ptr()
                                                                        as *mut c_char;
                                                                    (*state).mode = BAD;
                                                                }
                                                            } else {
                                                                // length code -- get extra bits, if any
                                                                unsafe {
                                                                    (*state).extra = (here.op as u32) & 15;
                                                                }
                                                                if (unsafe { (*state).extra }) != 0 {
                                                                    while bits < unsafe { (*state).extra } {
                                                                        if have == 0 {
                                                                            have = unsafe {
                                                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                            };
                                                                            if have == 0 {
                                                                                next = core::ptr::null_mut::<u8>();
                                                                                ret = -5;
                                                                                break '__slate_break_0;
                                                                            }
                                                                        }
                                                                        have = have.wrapping_sub(1);
                                                                        let __t4: *mut u8 = next;
                                                                        next = unsafe { __t4.add(1) };
                                                                        hold = hold
                                                                            .wrapping_add((unsafe { *__t4 as c_ulong }) << bits);
                                                                        bits = bits.wrapping_add(8);
                                                                    }
                                                                    unsafe {
                                                                        (*state).length = (*state).length
                                                                            .wrapping_add(BITS!((*state).extra, hold));
                                                                        DROPBITS!((*state).extra, hold, bits);
                                                                    }
                                                                }
                                                                #[cfg(feature = "zlib-debug")]
                                                                {
                                                                    unsafe {
                                                                        Tracevv!(
                                                                            slate_support::stderr(),
                                                                            c"inflate:         length %u\n".as_ptr() as *mut c_char,
                                                                            (*state).length
                                                                        );
                                                                    }
                                                                }
                                                                // get distance code
                                                                loop {
                                                                    here = unsafe {
                                                                        *(*state).distcode
                                                                            .add(BITS!((*state).distbits, hold) as usize)
                                                                    };
                                                                    if (here.bits as u32) <= bits {
                                                                        break;
                                                                    }
                                                                    if have == 0 {
                                                                        have = unsafe {
                                                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                        };
                                                                        if have == 0 {
                                                                            next = core::ptr::null_mut::<u8>();
                                                                            ret = -5;
                                                                            break '__slate_break_0;
                                                                        }
                                                                    }
                                                                    have = have.wrapping_sub(1);
                                                                    let __t5: *mut u8 = next;
                                                                    next = unsafe { __t5.add(1) };
                                                                    hold = hold
                                                                        .wrapping_add((unsafe { *__t5 as c_ulong }) << bits);
                                                                    bits = bits.wrapping_add(8);
                                                                }
                                                                if (here.op as i32) & 0xf0 == 0 {
                                                                    last = here;
                                                                    loop {
                                                                        here = unsafe {
                                                                            *(*state).distcode
                                                                                .add(
                                                                                    ((last.val as i32) as u32)
                                                                                        .wrapping_add(
                                                                                            BITS!((last.bits as i32) + (last.op as i32), hold)
                                                                                                >> (last.bits as i32),
                                                                                        ) as usize,
                                                                                )
                                                                        };
                                                                        if (((last.bits as i32) + (here.bits as i32)) as u32)
                                                                            <= bits {
                                                                            break;
                                                                        }
                                                                        if have == 0 {
                                                                            have = unsafe {
                                                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                            };
                                                                            if have == 0 {
                                                                                next = core::ptr::null_mut::<u8>();
                                                                                ret = -5;
                                                                                break '__slate_break_0;
                                                                            }
                                                                        }
                                                                        have = have.wrapping_sub(1);
                                                                        let __t6: *mut u8 = next;
                                                                        next = unsafe { __t6.add(1) };
                                                                        hold = hold
                                                                            .wrapping_add((unsafe { *__t6 as c_ulong }) << bits);
                                                                        bits = bits.wrapping_add(8);
                                                                    }
                                                                    DROPBITS__2!(last.bits, hold, bits);
                                                                }
                                                                DROPBITS__2!(here.bits, hold, bits);
                                                                if (here.op as i32) & 64 != 0 {
                                                                    unsafe {
                                                                        (*strm).msg = c"invalid distance code".as_ptr()
                                                                            as *mut c_char;
                                                                        (*state).mode = BAD;
                                                                    }
                                                                } else {
                                                                    unsafe {
                                                                        (*state).offset = here.val as u32;
                                                                    }
                                                                    // get distance extra bits, if any
                                                                    unsafe {
                                                                        (*state).extra = (here.op as u32) & 15;
                                                                    }
                                                                    if (unsafe { (*state).extra }) != 0 {
                                                                        while bits < unsafe { (*state).extra } {
                                                                            if have == 0 {
                                                                                have = unsafe {
                                                                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                                };
                                                                                if have == 0 {
                                                                                    next = core::ptr::null_mut::<u8>();
                                                                                    ret = -5;
                                                                                    break '__slate_break_0;
                                                                                }
                                                                            }
                                                                            have = have.wrapping_sub(1);
                                                                            let __t7: *mut u8 = next;
                                                                            next = unsafe { __t7.add(1) };
                                                                            hold = hold
                                                                                .wrapping_add((unsafe { *__t7 as c_ulong }) << bits);
                                                                            bits = bits.wrapping_add(8);
                                                                        }
                                                                        unsafe {
                                                                            (*state).offset = (*state).offset
                                                                                .wrapping_add(BITS!((*state).extra, hold));
                                                                            DROPBITS!((*state).extra, hold, bits);
                                                                        }
                                                                    }
                                                                    if unsafe {
                                                                        (*state).offset
                                                                            > (*state).wsize
                                                                                .wrapping_sub(
                                                                                    if (*state).whave < (*state).wsize { left } else { 0 },
                                                                                )
                                                                    } {
                                                                        unsafe {
                                                                            (*strm).msg = c"invalid distance too far back".as_ptr()
                                                                                as *mut c_char;
                                                                            (*state).mode = BAD;
                                                                        }
                                                                    } else {
                                                                        #[cfg(feature = "zlib-debug")]
                                                                        {
                                                                            unsafe {
                                                                                Tracevv!(
                                                                                    slate_support::stderr(),
                                                                                    c"inflate:         distance %u\n".as_ptr() as *mut c_char,
                                                                                    (*state).offset
                                                                                );
                                                                            }
                                                                        }
                                                                        // copy match from window to output
                                                                        loop {
                                                                            if left == 0 {
                                                                                put = unsafe { (*state).window };
                                                                                left = unsafe { (*state).wsize };
                                                                                unsafe {
                                                                                    (*state).whave = left;
                                                                                }
                                                                                if (unsafe { out.unwrap()(out_desc, put, left) }) != 0 {
                                                                                    ret = -5;
                                                                                    break '__slate_break_0;
                                                                                }
                                                                            }
                                                                            copy = unsafe {
                                                                                (*state).wsize.wrapping_sub((*state).offset)
                                                                            };
                                                                            if copy < left {
                                                                                from = unsafe { put.add(copy as usize) };
                                                                                copy = left.wrapping_sub(copy);
                                                                            } else {
                                                                                from = unsafe { put.sub((*state).offset as usize) };
                                                                                copy = left;
                                                                            }
                                                                            if copy > unsafe { (*state).length } {
                                                                                copy = unsafe { (*state).length };
                                                                            }
                                                                            unsafe {
                                                                                (*state).length = (*state).length.wrapping_sub(copy);
                                                                            }
                                                                            left = left.wrapping_sub(copy);
                                                                            loop {
                                                                                let __t8: *mut u8 = from;
                                                                                from = unsafe { __t8.add(1) };
                                                                                let __t9: *mut u8 = put;
                                                                                put = unsafe { __t9.add(1) };
                                                                                unsafe {
                                                                                    *__t9 = *__t8;
                                                                                }
                                                                                let __t10: u32 = copy.wrapping_sub(1);
                                                                                copy = __t10;
                                                                                if __t10 == 0 {
                                                                                    break;
                                                                                }
                                                                            }
                                                                            if (unsafe { (*state).length }) == 0 {
                                                                                break;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        #[cfg(all(feature = "pkzip-bug", feature = "zlib-debug"))]
                        {
                            Tracev!(
                                slate_support::stderr(),
                                c"inflate:       table sizes ok\n".as_ptr() as *mut c_char
                            );
                        }
                        #[cfg(feature = "pkzip-bug")]
                        {
                            unsafe {
                                (*state).have = 0;
                            }
                            while unsafe { (*state).have < (*state).ncode } {
                                while bits < (3i32 as u32) {
                                    if have == 0 {
                                        have = unsafe {
                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                        };
                                        if have == 0 {
                                            next = core::ptr::null_mut::<u8>();
                                            ret = -5;
                                            break '__slate_break_0;
                                        }
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v1: *mut u8 = next;
                                    next = unsafe { __v1.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v1 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                let __v3: *mut inflate_state = state;
                                let __v4: u32 = unsafe { (*__v3).have };
                                unsafe {
                                    (*__v3).have = __v4.wrapping_add(1);
                                    *(*state).lens
                                        .as_mut_ptr()
                                        .offset((order.0[__v4 as usize] as i32) as isize) = BITS!(
                                        3i32,
                                        hold
                                    ) as u16;
                                }
                                DROPBITS!(3i32, hold, bits);
                            }
                            while (unsafe { (*state).have }) < 19 {
                                let __v6: *mut inflate_state = state;
                                let __v7: u32 = unsafe { (*__v6).have };
                                unsafe {
                                    (*__v6).have = __v7.wrapping_add(1);
                                    *(*state).lens
                                        .as_mut_ptr()
                                        .offset((order.0[__v7 as usize] as i32) as isize) = 0;
                                }
                            }
                            unsafe {
                                (*state).next = (*state).codes.as_mut_ptr();
                                (*state).lencode = (*state).next
                                    as *const __SlateRecord_inftrees_h_24;
                                (*state).lenbits = 7;
                            }
                            ret = unsafe {
                                inflate_table(
                                    CODES,
                                    (*state).lens.as_mut_ptr(),
                                    19u32,
                                    core::ptr::addr_of_mut!((*state).next),
                                    core::ptr::addr_of_mut!((*state).lenbits),
                                    (*state).work.as_mut_ptr(),
                                )
                            };
                            if ret != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid code lengths set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                            } else {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:       code lengths ok\n".as_ptr() as *mut c_char
                                    );
                                }
                                // get length and distance code code lengths
                                unsafe {
                                    (*state).have = 0;
                                }
                                while unsafe {
                                    (*state).have < (*state).nlen.wrapping_add((*state).ndist)
                                } {
                                    loop {
                                        here = unsafe {
                                            *(*state).lencode
                                                .add(BITS!((*state).lenbits, hold) as usize)
                                        };
                                        if (here.bits as u32) <= bits {
                                            break;
                                        }
                                        if have == 0 {
                                            have = unsafe {
                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                            };
                                            if have == 0 {
                                                next = core::ptr::null_mut::<u8>();
                                                ret = -5;
                                                break '__slate_break_0;
                                            }
                                        }
                                        have = have.wrapping_sub(1);
                                        let __v9: *mut u8 = next;
                                        next = unsafe { __v9.add(1) };
                                        hold = hold
                                            .wrapping_add((unsafe { *__v9 as c_ulong }) << bits);
                                        bits = bits.wrapping_add(8);
                                    }
                                    if (here.val as i32) < 16 {
                                        DROPBITS__2!(here.bits, hold, bits);
                                        let __v11: *mut inflate_state = state;
                                        let __v14: u32 = unsafe { (*__v11).have };
                                        unsafe {
                                            (*__v11).have = __v14.wrapping_add(1);
                                            *(*state).lens.as_mut_ptr().add(__v14 as usize) = here.val;
                                        }
                                    } else {
                                        if (here.val as i32) == 16 {
                                            while bits < (((here.bits as i32) + 2) as u32) {
                                                if have == 0 {
                                                    have = unsafe {
                                                        r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                    };
                                                    if have == 0 {
                                                        next = core::ptr::null_mut::<u8>();
                                                        ret = -5;
                                                        break '__slate_break_0;
                                                    }
                                                }
                                                have = have.wrapping_sub(1);
                                                let __v17: *mut u8 = next;
                                                next = unsafe { __v17.add(1) };
                                                hold = hold
                                                    .wrapping_add((unsafe { *__v17 as c_ulong }) << bits);
                                                bits = bits.wrapping_add(8);
                                            }
                                            DROPBITS__2!(here.bits, hold, bits);
                                            if (unsafe { (*state).have }) == 0 {
                                                unsafe {
                                                    (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                        as *mut c_char;
                                                    (*state).mode = BAD;
                                                }
                                                break;
                                            }
                                            len = unsafe {
                                                *(*state).lens
                                                    .as_mut_ptr()
                                                    .add((*state).have.wrapping_sub(1) as usize) as u32
                                            };
                                            copy = 3u32.wrapping_add(BITS!(2i32, hold));
                                            DROPBITS!(2i32, hold, bits);
                                        } else {
                                            if (here.val as i32) == 17 {
                                                while bits < (((here.bits as i32) + 3) as u32) {
                                                    if have == 0 {
                                                        have = unsafe {
                                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                        };
                                                        if have == 0 {
                                                            next = core::ptr::null_mut::<u8>();
                                                            ret = -5;
                                                            break '__slate_break_0;
                                                        }
                                                    }
                                                    have = have.wrapping_sub(1);
                                                    let __v18: *mut u8 = next;
                                                    next = unsafe { __v18.add(1) };
                                                    hold = hold
                                                        .wrapping_add((unsafe { *__v18 as c_ulong }) << bits);
                                                    bits = bits.wrapping_add(8);
                                                }
                                                DROPBITS__2!(here.bits, hold, bits);
                                                len = 0;
                                                copy = 3u32.wrapping_add(BITS!(3i32, hold));
                                                DROPBITS!(3i32, hold, bits);
                                            } else {
                                                while bits < (((here.bits as i32) + 7) as u32) {
                                                    if have == 0 {
                                                        have = unsafe {
                                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                        };
                                                        if have == 0 {
                                                            next = core::ptr::null_mut::<u8>();
                                                            ret = -5;
                                                            break '__slate_break_0;
                                                        }
                                                    }
                                                    have = have.wrapping_sub(1);
                                                    let __v23: *mut u8 = next;
                                                    next = unsafe { __v23.add(1) };
                                                    hold = hold
                                                        .wrapping_add((unsafe { *__v23 as c_ulong }) << bits);
                                                    bits = bits.wrapping_add(8);
                                                }
                                                DROPBITS__2!(here.bits, hold, bits);
                                                len = 0;
                                                copy = 11u32.wrapping_add(BITS!(7i32, hold));
                                                DROPBITS!(7i32, hold, bits);
                                            }
                                        }
                                        if unsafe {
                                            (*state).have.wrapping_add(copy)
                                                > (*state).nlen.wrapping_add((*state).ndist)
                                        } {
                                            unsafe {
                                                (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                    as *mut c_char;
                                                (*state).mode = BAD;
                                            }
                                            break;
                                        }
                                        loop {
                                            let __v24: u32 = copy;
                                            copy = __v24.wrapping_sub(1);
                                            if __v24 == 0 {
                                                break;
                                            }
                                            let __v26: *mut inflate_state = state;
                                            let __v28: u32 = unsafe { (*__v26).have };
                                            unsafe {
                                                (*__v26).have = __v28.wrapping_add(1);
                                                *(*state).lens.as_mut_ptr().add(__v28 as usize) = len
                                                    as u16;
                                            }
                                        }
                                    }
                                }
                                // handle error breaks in while
                                if (unsafe { (*state).mode }) != BAD {
                                    // check for end-of-block code (better have one)
                                    if (unsafe { *(*state).lens.as_mut_ptr().add(256) as i32 })
                                        == 0 {
                                        unsafe {
                                            (*strm).msg = c"invalid code -- missing end-of-block"
                                                .as_ptr() as *mut c_char;
                                            (*state).mode = BAD;
                                        }
                                    } else {
                                        // build code tables -- note: do not change the lenbits or distbits
                                        // values here (9 and 6) without reading the comments in inftrees.h
                                        // concerning the ENOUGH constants, which depend on those values
                                        unsafe {
                                            (*state).next = (*state).codes.as_mut_ptr();
                                            (*state).lencode = (*state).next
                                                as *const __SlateRecord_inftrees_h_24;
                                            (*state).lenbits = 9;
                                        }
                                        ret = unsafe {
                                            inflate_table(
                                                LENS,
                                                (*state).lens.as_mut_ptr(),
                                                (*state).nlen,
                                                core::ptr::addr_of_mut!((*state).next),
                                                core::ptr::addr_of_mut!((*state).lenbits),
                                                (*state).work.as_mut_ptr(),
                                            )
                                        };
                                        if ret != 0 {
                                            unsafe {
                                                (*strm).msg = c"invalid literal/lengths set".as_ptr()
                                                    as *mut c_char;
                                                (*state).mode = BAD;
                                            }
                                        } else {
                                            unsafe {
                                                (*state).distcode = (*state).next
                                                    as *const __SlateRecord_inftrees_h_24;
                                                (*state).distbits = 6;
                                            }
                                            ret = unsafe {
                                                inflate_table(
                                                    DISTS,
                                                    (*state).lens.as_mut_ptr().add((*state).nlen as usize),
                                                    (*state).ndist,
                                                    core::ptr::addr_of_mut!((*state).next),
                                                    core::ptr::addr_of_mut!((*state).distbits),
                                                    (*state).work.as_mut_ptr(),
                                                )
                                            };
                                            if ret != 0 {
                                                unsafe {
                                                    (*strm).msg = c"invalid distances set".as_ptr()
                                                        as *mut c_char;
                                                    (*state).mode = BAD;
                                                }
                                            } else {
                                                #[cfg(feature = "zlib-debug")]
                                                {
                                                    Tracev!(
                                                        slate_support::stderr(),
                                                        c"inflate:       codes ok\n".as_ptr() as *mut c_char
                                                    );
                                                }
                                                unsafe {
                                                    (*state).mode = LEN;
                                                }
                                                // fallthrough
                                                if have >= 6 && left >= 258 {
                                                    RESTORE!(strm, put, left, next, have, state, hold, bits);
                                                    unsafe { inflate_fast(strm, (*state).wsize) };
                                                    LOAD!(put, strm, left, next, have, hold, state, bits);
                                                } else {
                                                    // use inflate_fast() if we have enough input and output
                                                    // get a literal, length, or end-of-block code
                                                    loop {
                                                        here = unsafe {
                                                            *(*state).lencode
                                                                .add(BITS!((*state).lenbits, hold) as usize)
                                                        };
                                                        if (here.bits as u32) <= bits {
                                                            break;
                                                        }
                                                        if have == 0 {
                                                            have = unsafe {
                                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                            };
                                                            if have == 0 {
                                                                next = core::ptr::null_mut::<u8>();
                                                                ret = -5;
                                                                break '__slate_break_0;
                                                            }
                                                        }
                                                        have = have.wrapping_sub(1);
                                                        let __t29: *mut u8 = next;
                                                        next = unsafe { __t29.add(1) };
                                                        hold = hold
                                                            .wrapping_add((unsafe { *__t29 as c_ulong }) << bits);
                                                        bits = bits.wrapping_add(8);
                                                    }
                                                    if here.op != 0 && (here.op as i32) & 0xf0 == 0 {
                                                        last = here;
                                                        loop {
                                                            here = unsafe {
                                                                *(*state).lencode
                                                                    .add(
                                                                        ((last.val as i32) as u32)
                                                                            .wrapping_add(
                                                                                BITS!((last.bits as i32) + (last.op as i32), hold)
                                                                                    >> (last.bits as i32),
                                                                            ) as usize,
                                                                    )
                                                            };
                                                            if (((last.bits as i32) + (here.bits as i32)) as u32)
                                                                <= bits {
                                                                break;
                                                            }
                                                            if have == 0 {
                                                                have = unsafe {
                                                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                };
                                                                if have == 0 {
                                                                    next = core::ptr::null_mut::<u8>();
                                                                    ret = -5;
                                                                    break '__slate_break_0;
                                                                }
                                                            }
                                                            have = have.wrapping_sub(1);
                                                            let __t30: *mut u8 = next;
                                                            next = unsafe { __t30.add(1) };
                                                            hold = hold
                                                                .wrapping_add((unsafe { *__t30 as c_ulong }) << bits);
                                                            bits = bits.wrapping_add(8);
                                                        }
                                                        DROPBITS__2!(last.bits, hold, bits);
                                                    }
                                                    DROPBITS__2!(here.bits, hold, bits);
                                                    unsafe {
                                                        (*state).length = here.val as u32;
                                                    }
                                                    // process literal
                                                    if (here.op as i32) == 0 {
                                                        #[cfg(feature = "zlib-debug")]
                                                        {
                                                            Tracevv!(
                                                                slate_support::stderr(),
                                                                if (here.val as i32) >= 0x20 && (here.val as i32) < 0x7f {
                                                                    c"inflate:         literal '%c'\n".as_ptr() as *mut c_char
                                                                } else {
                                                                    c"inflate:         literal 0x%02x\n".as_ptr() as *mut c_char
                                                                },
                                                                here.val as i32
                                                            );
                                                        }
                                                        if left == 0 {
                                                            put = unsafe { (*state).window };
                                                            left = unsafe { (*state).wsize };
                                                            unsafe {
                                                                (*state).whave = left;
                                                            }
                                                            if (unsafe { out.unwrap()(out_desc, put, left) }) != 0 {
                                                                ret = -5;
                                                                break '__slate_break_0;
                                                            }
                                                        }
                                                        let __t31: *mut u8 = put;
                                                        put = unsafe { __t31.add(1) };
                                                        unsafe {
                                                            *__t31 = (*state).length as u8;
                                                        }
                                                        left = left.wrapping_sub(1);
                                                        unsafe {
                                                            (*state).mode = LEN;
                                                        }
                                                        break '__slate_break_1;
                                                    }
                                                    // process end of block
                                                    if (here.op as i32) & 32 != 0 {
                                                        #[cfg(feature = "zlib-debug")]
                                                        {
                                                            Tracevv!(
                                                                slate_support::stderr(),
                                                                c"inflate:         end of block\n".as_ptr() as *mut c_char
                                                            );
                                                        }
                                                        unsafe {
                                                            (*state).mode = TYPE;
                                                        }
                                                    } else {
                                                        // invalid code
                                                        if (here.op as i32) & 64 != 0 {
                                                            unsafe {
                                                                (*strm).msg = c"invalid literal/length code".as_ptr()
                                                                    as *mut c_char;
                                                                (*state).mode = BAD;
                                                            }
                                                        } else {
                                                            // length code -- get extra bits, if any
                                                            unsafe {
                                                                (*state).extra = (here.op as u32) & 15;
                                                            }
                                                            if (unsafe { (*state).extra }) != 0 {
                                                                while bits < unsafe { (*state).extra } {
                                                                    if have == 0 {
                                                                        have = unsafe {
                                                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                        };
                                                                        if have == 0 {
                                                                            next = core::ptr::null_mut::<u8>();
                                                                            ret = -5;
                                                                            break '__slate_break_0;
                                                                        }
                                                                    }
                                                                    have = have.wrapping_sub(1);
                                                                    let __t32: *mut u8 = next;
                                                                    next = unsafe { __t32.add(1) };
                                                                    hold = hold
                                                                        .wrapping_add((unsafe { *__t32 as c_ulong }) << bits);
                                                                    bits = bits.wrapping_add(8);
                                                                }
                                                                unsafe {
                                                                    (*state).length = (*state).length
                                                                        .wrapping_add(BITS!((*state).extra, hold));
                                                                    DROPBITS!((*state).extra, hold, bits);
                                                                }
                                                            }
                                                            #[cfg(feature = "zlib-debug")]
                                                            {
                                                                unsafe {
                                                                    Tracevv!(
                                                                        slate_support::stderr(),
                                                                        c"inflate:         length %u\n".as_ptr() as *mut c_char,
                                                                        (*state).length
                                                                    );
                                                                }
                                                            }
                                                            // get distance code
                                                            loop {
                                                                here = unsafe {
                                                                    *(*state).distcode
                                                                        .add(BITS!((*state).distbits, hold) as usize)
                                                                };
                                                                if (here.bits as u32) <= bits {
                                                                    break;
                                                                }
                                                                if have == 0 {
                                                                    have = unsafe {
                                                                        r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                    };
                                                                    if have == 0 {
                                                                        next = core::ptr::null_mut::<u8>();
                                                                        ret = -5;
                                                                        break '__slate_break_0;
                                                                    }
                                                                }
                                                                have = have.wrapping_sub(1);
                                                                let __t33: *mut u8 = next;
                                                                next = unsafe { __t33.add(1) };
                                                                hold = hold
                                                                    .wrapping_add((unsafe { *__t33 as c_ulong }) << bits);
                                                                bits = bits.wrapping_add(8);
                                                            }
                                                            if (here.op as i32) & 0xf0 == 0 {
                                                                last = here;
                                                                loop {
                                                                    here = unsafe {
                                                                        *(*state).distcode
                                                                            .add(
                                                                                ((last.val as i32) as u32)
                                                                                    .wrapping_add(
                                                                                        BITS!((last.bits as i32) + (last.op as i32), hold)
                                                                                            >> (last.bits as i32),
                                                                                    ) as usize,
                                                                            )
                                                                    };
                                                                    if (((last.bits as i32) + (here.bits as i32)) as u32)
                                                                        <= bits {
                                                                        break;
                                                                    }
                                                                    if have == 0 {
                                                                        have = unsafe {
                                                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                        };
                                                                        if have == 0 {
                                                                            next = core::ptr::null_mut::<u8>();
                                                                            ret = -5;
                                                                            break '__slate_break_0;
                                                                        }
                                                                    }
                                                                    have = have.wrapping_sub(1);
                                                                    let __t34: *mut u8 = next;
                                                                    next = unsafe { __t34.add(1) };
                                                                    hold = hold
                                                                        .wrapping_add((unsafe { *__t34 as c_ulong }) << bits);
                                                                    bits = bits.wrapping_add(8);
                                                                }
                                                                DROPBITS__2!(last.bits, hold, bits);
                                                            }
                                                            DROPBITS__2!(here.bits, hold, bits);
                                                            if (here.op as i32) & 64 != 0 {
                                                                unsafe {
                                                                    (*strm).msg = c"invalid distance code".as_ptr()
                                                                        as *mut c_char;
                                                                    (*state).mode = BAD;
                                                                }
                                                            } else {
                                                                unsafe {
                                                                    (*state).offset = here.val as u32;
                                                                }
                                                                // get distance extra bits, if any
                                                                unsafe {
                                                                    (*state).extra = (here.op as u32) & 15;
                                                                }
                                                                if (unsafe { (*state).extra }) != 0 {
                                                                    while bits < unsafe { (*state).extra } {
                                                                        if have == 0 {
                                                                            have = unsafe {
                                                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                                            };
                                                                            if have == 0 {
                                                                                next = core::ptr::null_mut::<u8>();
                                                                                ret = -5;
                                                                                break '__slate_break_0;
                                                                            }
                                                                        }
                                                                        have = have.wrapping_sub(1);
                                                                        let __t35: *mut u8 = next;
                                                                        next = unsafe { __t35.add(1) };
                                                                        hold = hold
                                                                            .wrapping_add((unsafe { *__t35 as c_ulong }) << bits);
                                                                        bits = bits.wrapping_add(8);
                                                                    }
                                                                    unsafe {
                                                                        (*state).offset = (*state).offset
                                                                            .wrapping_add(BITS!((*state).extra, hold));
                                                                        DROPBITS!((*state).extra, hold, bits);
                                                                    }
                                                                }
                                                                if unsafe {
                                                                    (*state).offset
                                                                        > (*state).wsize
                                                                            .wrapping_sub(
                                                                                if (*state).whave < (*state).wsize { left } else { 0 },
                                                                            )
                                                                } {
                                                                    unsafe {
                                                                        (*strm).msg = c"invalid distance too far back".as_ptr()
                                                                            as *mut c_char;
                                                                        (*state).mode = BAD;
                                                                    }
                                                                } else {
                                                                    #[cfg(feature = "zlib-debug")]
                                                                    {
                                                                        unsafe {
                                                                            Tracevv!(
                                                                                slate_support::stderr(),
                                                                                c"inflate:         distance %u\n".as_ptr() as *mut c_char,
                                                                                (*state).offset
                                                                            );
                                                                        }
                                                                    }
                                                                    // copy match from window to output
                                                                    loop {
                                                                        if left == 0 {
                                                                            put = unsafe { (*state).window };
                                                                            left = unsafe { (*state).wsize };
                                                                            unsafe {
                                                                                (*state).whave = left;
                                                                            }
                                                                            if (unsafe { out.unwrap()(out_desc, put, left) }) != 0 {
                                                                                ret = -5;
                                                                                break '__slate_break_0;
                                                                            }
                                                                        }
                                                                        copy = unsafe {
                                                                            (*state).wsize.wrapping_sub((*state).offset)
                                                                        };
                                                                        if copy < left {
                                                                            from = unsafe { put.add(copy as usize) };
                                                                            copy = left.wrapping_sub(copy);
                                                                        } else {
                                                                            from = unsafe { put.sub((*state).offset as usize) };
                                                                            copy = left;
                                                                        }
                                                                        if copy > unsafe { (*state).length } {
                                                                            copy = unsafe { (*state).length };
                                                                        }
                                                                        unsafe {
                                                                            (*state).length = (*state).length.wrapping_sub(copy);
                                                                        }
                                                                        left = left.wrapping_sub(copy);
                                                                        loop {
                                                                            let __t36: *mut u8 = from;
                                                                            from = unsafe { __t36.add(1) };
                                                                            let __t37: *mut u8 = put;
                                                                            put = unsafe { __t37.add(1) };
                                                                            unsafe {
                                                                                *__t37 = *__t36;
                                                                            }
                                                                            let __t38: u32 = copy.wrapping_sub(1);
                                                                            copy = __t38;
                                                                            if __t38 == 0 {
                                                                                break;
                                                                            }
                                                                        }
                                                                        if (unsafe { (*state).length }) == 0 {
                                                                            break;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    LEN => {
                        if have >= 6 && left >= 258 {
                            RESTORE!(strm, put, left, next, have, state, hold, bits);
                            unsafe { inflate_fast(strm, (*state).wsize) };
                            LOAD!(put, strm, left, next, have, hold, state, bits);
                        } else {
                            // use inflate_fast() if we have enough input and output
                            // get a literal, length, or end-of-block code
                            loop {
                                here = unsafe {
                                    *(*state).lencode
                                        .add(BITS!((*state).lenbits, hold) as usize)
                                };
                                if (here.bits as u32) <= bits {
                                    break;
                                }
                                if have == 0 {
                                    have = unsafe {
                                        r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                    };
                                    if have == 0 {
                                        next = core::ptr::null_mut::<u8>();
                                        ret = -5;
                                        break '__slate_break_0;
                                    }
                                }
                                have = have.wrapping_sub(1);
                                let __v34: *mut u8 = next;
                                next = unsafe { __v34.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v34 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if here.op != 0 && (here.op as i32) & 0xf0 == 0 {
                                last = here;
                                loop {
                                    here = unsafe {
                                        *(*state).lencode
                                            .add(
                                                ((last.val as i32) as u32)
                                                    .wrapping_add(
                                                        BITS!((last.bits as i32) + (last.op as i32), hold)
                                                            >> (last.bits as i32),
                                                    ) as usize,
                                            )
                                    };
                                    if (((last.bits as i32) + (here.bits as i32)) as u32)
                                        <= bits {
                                        break;
                                    }
                                    if have == 0 {
                                        have = unsafe {
                                            r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                        };
                                        if have == 0 {
                                            next = core::ptr::null_mut::<u8>();
                                            ret = -5;
                                            break '__slate_break_0;
                                        }
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v36: *mut u8 = next;
                                    next = unsafe { __v36.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v36 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                DROPBITS__2!(last.bits, hold, bits);
                            }
                            DROPBITS__2!(here.bits, hold, bits);
                            unsafe {
                                (*state).length = here.val as u32;
                            }
                            // process literal
                            if (here.op as i32) == 0 {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        if (here.val as i32) >= 0x20 && (here.val as i32) < 0x7f {
                                            c"inflate:         literal '%c'\n".as_ptr() as *mut c_char
                                        } else {
                                            c"inflate:         literal 0x%02x\n".as_ptr() as *mut c_char
                                        },
                                        here.val as i32
                                    );
                                }
                                if left == 0 {
                                    put = unsafe { (*state).window };
                                    left = unsafe { (*state).wsize };
                                    unsafe {
                                        (*state).whave = left;
                                    }
                                    if (unsafe { out.unwrap()(out_desc, put, left) }) != 0 {
                                        ret = -5;
                                        break '__slate_break_0;
                                    }
                                }
                                let __v37: *mut u8 = put;
                                put = unsafe { __v37.add(1) };
                                unsafe {
                                    *__v37 = (*state).length as u8;
                                }
                                left = left.wrapping_sub(1);
                                unsafe {
                                    (*state).mode = LEN;
                                }
                                break '__slate_break_1;
                            }
                            // process end of block
                            if (here.op as i32) & 32 != 0 {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        c"inflate:         end of block\n".as_ptr() as *mut c_char
                                    );
                                }
                                unsafe {
                                    (*state).mode = TYPE;
                                }
                            } else {
                                // invalid code
                                if (here.op as i32) & 64 != 0 {
                                    unsafe {
                                        (*strm).msg = c"invalid literal/length code".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                } else {
                                    // length code -- get extra bits, if any
                                    unsafe {
                                        (*state).extra = (here.op as u32) & 15;
                                    }
                                    if (unsafe { (*state).extra }) != 0 {
                                        while bits < unsafe { (*state).extra } {
                                            if have == 0 {
                                                have = unsafe {
                                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                };
                                                if have == 0 {
                                                    next = core::ptr::null_mut::<u8>();
                                                    ret = -5;
                                                    break '__slate_break_0;
                                                }
                                            }
                                            have = have.wrapping_sub(1);
                                            let __v38: *mut u8 = next;
                                            next = unsafe { __v38.add(1) };
                                            hold = hold
                                                .wrapping_add((unsafe { *__v38 as c_ulong }) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                        unsafe {
                                            (*state).length = (*state).length
                                                .wrapping_add(BITS!((*state).extra, hold));
                                            DROPBITS!((*state).extra, hold, bits);
                                        }
                                    }
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        unsafe {
                                            Tracevv!(
                                                slate_support::stderr(),
                                                c"inflate:         length %u\n".as_ptr() as *mut c_char,
                                                (*state).length
                                            );
                                        }
                                    }
                                    // get distance code
                                    loop {
                                        here = unsafe {
                                            *(*state).distcode
                                                .add(BITS!((*state).distbits, hold) as usize)
                                        };
                                        if (here.bits as u32) <= bits {
                                            break;
                                        }
                                        if have == 0 {
                                            have = unsafe {
                                                r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                            };
                                            if have == 0 {
                                                next = core::ptr::null_mut::<u8>();
                                                ret = -5;
                                                break '__slate_break_0;
                                            }
                                        }
                                        have = have.wrapping_sub(1);
                                        let __v41: *mut u8 = next;
                                        next = unsafe { __v41.add(1) };
                                        hold = hold
                                            .wrapping_add((unsafe { *__v41 as c_ulong }) << bits);
                                        bits = bits.wrapping_add(8);
                                    }
                                    if (here.op as i32) & 0xf0 == 0 {
                                        last = here;
                                        loop {
                                            here = unsafe {
                                                *(*state).distcode
                                                    .add(
                                                        ((last.val as i32) as u32)
                                                            .wrapping_add(
                                                                BITS!((last.bits as i32) + (last.op as i32), hold)
                                                                    >> (last.bits as i32),
                                                            ) as usize,
                                                    )
                                            };
                                            if (((last.bits as i32) + (here.bits as i32)) as u32)
                                                <= bits {
                                                break;
                                            }
                                            if have == 0 {
                                                have = unsafe {
                                                    r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                };
                                                if have == 0 {
                                                    next = core::ptr::null_mut::<u8>();
                                                    ret = -5;
                                                    break '__slate_break_0;
                                                }
                                            }
                                            have = have.wrapping_sub(1);
                                            let __v43: *mut u8 = next;
                                            next = unsafe { __v43.add(1) };
                                            hold = hold
                                                .wrapping_add((unsafe { *__v43 as c_ulong }) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                        DROPBITS__2!(last.bits, hold, bits);
                                    }
                                    DROPBITS__2!(here.bits, hold, bits);
                                    if (here.op as i32) & 64 != 0 {
                                        unsafe {
                                            (*strm).msg = c"invalid distance code".as_ptr()
                                                as *mut c_char;
                                            (*state).mode = BAD;
                                        }
                                    } else {
                                        unsafe {
                                            (*state).offset = here.val as u32;
                                        }
                                        // get distance extra bits, if any
                                        unsafe {
                                            (*state).extra = (here.op as u32) & 15;
                                        }
                                        if (unsafe { (*state).extra }) != 0 {
                                            while bits < unsafe { (*state).extra } {
                                                if have == 0 {
                                                    have = unsafe {
                                                        r#in.unwrap()(in_desc, core::ptr::addr_of_mut!(next))
                                                    };
                                                    if have == 0 {
                                                        next = core::ptr::null_mut::<u8>();
                                                        ret = -5;
                                                        break '__slate_break_0;
                                                    }
                                                }
                                                have = have.wrapping_sub(1);
                                                let __v44: *mut u8 = next;
                                                next = unsafe { __v44.add(1) };
                                                hold = hold
                                                    .wrapping_add((unsafe { *__v44 as c_ulong }) << bits);
                                                bits = bits.wrapping_add(8);
                                            }
                                            unsafe {
                                                (*state).offset = (*state).offset
                                                    .wrapping_add(BITS!((*state).extra, hold));
                                                DROPBITS!((*state).extra, hold, bits);
                                            }
                                        }
                                        if unsafe {
                                            (*state).offset
                                                > (*state).wsize
                                                    .wrapping_sub(
                                                        if (*state).whave < (*state).wsize { left } else { 0 },
                                                    )
                                        } {
                                            unsafe {
                                                (*strm).msg = c"invalid distance too far back".as_ptr()
                                                    as *mut c_char;
                                                (*state).mode = BAD;
                                            }
                                        } else {
                                            #[cfg(feature = "zlib-debug")]
                                            {
                                                unsafe {
                                                    Tracevv!(
                                                        slate_support::stderr(),
                                                        c"inflate:         distance %u\n".as_ptr() as *mut c_char,
                                                        (*state).offset
                                                    );
                                                }
                                            }
                                            // copy match from window to output
                                            loop {
                                                if left == 0 {
                                                    put = unsafe { (*state).window };
                                                    left = unsafe { (*state).wsize };
                                                    unsafe {
                                                        (*state).whave = left;
                                                    }
                                                    if (unsafe { out.unwrap()(out_desc, put, left) }) != 0 {
                                                        ret = -5;
                                                        break '__slate_break_0;
                                                    }
                                                }
                                                copy = unsafe {
                                                    (*state).wsize.wrapping_sub((*state).offset)
                                                };
                                                if copy < left {
                                                    from = unsafe { put.add(copy as usize) };
                                                    copy = left.wrapping_sub(copy);
                                                } else {
                                                    from = unsafe { put.sub((*state).offset as usize) };
                                                    copy = left;
                                                }
                                                if copy > unsafe { (*state).length } {
                                                    copy = unsafe { (*state).length };
                                                }
                                                unsafe {
                                                    (*state).length = (*state).length.wrapping_sub(copy);
                                                }
                                                left = left.wrapping_sub(copy);
                                                loop {
                                                    let __v46: *mut u8 = from;
                                                    from = unsafe { __v46.add(1) };
                                                    let __v47: *mut u8 = put;
                                                    put = unsafe { __v47.add(1) };
                                                    unsafe {
                                                        *__v47 = *__v46;
                                                    }
                                                    let __v49: u32 = copy.wrapping_sub(1);
                                                    copy = __v49;
                                                    if __v49 == 0 {
                                                        break;
                                                    }
                                                }
                                                if (unsafe { (*state).length }) == 0 {
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    DONE => {
                        ret = 1; // inflate stream terminated properly
                        break '__slate_break_0;
                    }
                    BAD => {
                        ret = -3;
                        break '__slate_break_0;
                    }
                    _ => {
                        ret = -2; // can't happen, but makes compilers happy
                        break '__slate_break_0;
                    }
                }
            }
        }
        // Write leftover output and return unused input
    }
    if left < unsafe { (*state).wsize } {
        if (unsafe {
            out.unwrap()(out_desc, (*state).window, (*state).wsize.wrapping_sub(left))
        }) != 0 && ret == 1 {
            ret = -5;
        }
    }
    unsafe {
        (*strm).next_in = next;
        (*strm).avail_in = have;
    }
    ret
}

static order: __SlateAlignLargeArray<[u16; 19]> = __SlateAlignLargeArray(
    [
        16u16, 17u16, 18u16, 0u16, 8u16, 7u16, 9u16, 6u16, 10u16, 5u16, 11u16, 4u16,
        12u16, 3u16, 13u16, 2u16, 14u16, 1u16, 15u16,
    ],
);

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateBackEnd(strm: *mut z_stream_s) -> i32 {
    if strm.is_null() || unsafe { (*strm).state.is_null() }
        || (unsafe { (*strm).zfree }) == None {
        return -2;
    }
    unsafe {
        ZFREE!(strm, (*strm).state);
        (*strm).state = core::ptr::null_mut::<internal_state>();
    }
    Tracev!(slate_support::stderr(), c"inflate: end\n".as_ptr() as *mut c_char);
    0
}
