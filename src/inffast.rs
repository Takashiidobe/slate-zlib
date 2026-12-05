
//! inffast.c -- fast decoding
//! Copyright (C) 1995-2026 Mark Adler
//! For conditions of distribution and use, see copyright notice in zlib.h
#[cfg(feature = "zlib-debug")]
macro_rules! Tracevv {
    ($x__0:expr, $x__1:expr $(, $x:expr)*) => {
        if (unsafe { z_verbose }) > 1 {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            unsafe { slate_support::fprintf($x__0, ($x__1) as *const c_char, $($x,)*) };
            slate_support::__slate_flush_stdout();
        }
    };
}

#[cfg(not(feature = "zlib-debug"))]
macro_rules! Tracevv {
    ($($tokens:tt)*) => {};
}

#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

#[cfg(all(target_os = "freebsd", feature = "zlib-debug"))]
unsafe extern "C" {
    static mut __stderrp: *mut slate_support::FILE;
}

#[cfg(feature = "zlib-debug")]
unsafe extern "C" {
    static mut z_verbose: i32;
}

use core::ffi::c_char;
use core::ffi::c_ulong;
use slate_support::ptrdiff_t;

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

const TYPE: u32 = 16191;

const BAD: u32 = 16209;

#[cfg(all(target_arch = "aarch64", target_os = "freebsd"))]
core::arch::global_asm!(".symver __qsort_r_compat, qsort_r@FBSD_1.0");

#[cfg(all(target_arch = "x86_64", target_os = "freebsd"))]
core::arch::global_asm!(
    ".symver __qsort_r_compat, qsort_r@FBSD_1.0",
    options(att_syntax),
);

/// Decode literal, length, and distance codes and write out the resulting
/// literal and match bytes until either not enough input or output is
/// available, an end-of-block is encountered, or a data error is encountered.
/// When large enough input and output buffers are supplied to inflate(), for
/// example, a 16K input buffer and a 64K output buffer, more than 95% of the
/// inflate execution time is spent in this routine.
///
/// Entry assumptions:
///
///      state->mode == LEN
///      strm->avail_in >= 6
///      strm->avail_out >= 258
///      start >= strm->avail_out
///      state->bits < 8
///
/// On return, state->mode is one of:
///
///      LEN -- ran out of enough output space or enough available input
///      TYPE -- reached end of block code, inflate() to interpret next block
///      BAD -- error in block data
///
/// Notes:
///
///  - The maximum input bits used by a length/distance pair is 15 bits for the
///    length code, 5 bits for the length extra, 15 bits for the distance code,
///    and 13 bits for the distance extra.  This totals 48 bits, or six bytes.
///    Therefore if strm->avail_in >= 6, then there is enough input to avoid
///    checking for available input while decoding.
///
///  - The maximum bytes that a single length/distance pair can output is 258
///    bytes, which is the maximum length that can be coded.  inflate_fast()
///    requires strm->avail_out >= 258 for each loop to avoid checking for
///    output space.
#[unsafe(no_mangle)]
extern "C-unwind" fn inflate_fast(strm: *mut z_stream_s, start: u32) {
    let mut r#in: *mut u8 = unsafe { core::mem::zeroed() }; // local strm->next_in
    // have enough input while in < last
    let mut out: *mut u8 = unsafe { core::mem::zeroed() }; // local strm->next_out
    // inflate()'s initial strm->next_out
    // while out < end, enough space available
    // window size or zero if not using window
    // valid bytes in the window
    // window write index
    // allocated sliding window, if wsize != 0
    let mut hold: c_ulong = 0; // local strm->hold
    let mut bits: u32 = 0; // local strm->bits
    // local strm->lencode
    // local strm->distcode
    // mask for first level of length codes
    // mask for first level of distance codes
    let mut here: *const __SlateRecord_inftrees_h_24 = unsafe {
        core::mem::zeroed()
    }; // retrieved table entry
    let mut op: u32 = 0;
    // code bits, operation, extra bits, or
    //
    //  window position, window bytes to copy
    let mut len: u32 = 0; // match length, unused bytes
    let mut dist: u32 = 0; // match distance
    let mut from: *mut u8 = unsafe { core::mem::zeroed() }; // where to copy match from
    // copy state to local variables
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    r#in = unsafe { (*strm).next_in };
    let last: *mut u8 = unsafe { r#in.add((*strm).avail_in.wrapping_sub(5) as usize) };
    out = unsafe { (*strm).next_out };
    let beg: *mut u8 = unsafe {
        out.sub(start.wrapping_sub((*strm).avail_out) as usize)
    };
    let end: *mut u8 = unsafe { out.add((*strm).avail_out.wrapping_sub(257) as usize) };
    #[cfg(feature = "inflate-strict")]
    let dmax: u32 = unsafe { (*state).dmax };
    let wsize: u32 = unsafe { (*state).wsize };
    let whave: u32 = unsafe { (*state).whave };
    let wnext: u32 = unsafe { (*state).wnext };
    let window: *mut u8 = unsafe { (*state).window };
    hold = unsafe { (*state).hold };
    bits = unsafe { (*state).bits };
    let lcode: *const __SlateRecord_inftrees_h_24 = unsafe { (*state).lencode };
    let dcode: *const __SlateRecord_inftrees_h_24 = unsafe { (*state).distcode };
    let lmask: u32 = (1u32 << unsafe { (*state).lenbits }).wrapping_sub(1);
    let dmask: u32 = (1u32 << unsafe { (*state).distbits }).wrapping_sub(1);
    // decode literals and length/distances until end-of-block or not enough
    // input data or output space
    '__slate_break_8: loop {
        '__slate_continue_8: {
            if bits < 15 {
                let __v0: *mut u8 = r#in;
                r#in = unsafe { __v0.add(1) };
                hold = hold.wrapping_add((unsafe { *__v0 as c_ulong }) << bits);
                bits = bits.wrapping_add(8);
                let __v1: *mut u8 = r#in;
                r#in = unsafe { __v1.add(1) };
                hold = hold.wrapping_add((unsafe { *__v1 as c_ulong }) << bits);
                bits = bits.wrapping_add(8);
            }
            here = unsafe { lcode.add((hold & (lmask as c_ulong)) as usize) };
            loop {
                op = unsafe { (*here).bits as u32 };
                hold >>= op;
                bits = bits.wrapping_sub(op);
                op = unsafe { (*here).op as u32 };
                if op == 0 {
                    // literal
                    #[cfg(feature = "zlib-debug")]
                    {
                        unsafe {
                            Tracevv!(
                                slate_support::stderr(),
                                if ((*here).val as i32) >= 0x20
                                    && ((*here).val as i32) < 0x7f {
                                    c"inflate:         literal '%c'\n".as_ptr() as *mut c_char
                                } else {
                                    c"inflate:         literal 0x%02x\n".as_ptr() as *mut c_char
                                },
                                (*here).val as i32
                            );
                        }
                    }
                    let __v2: *mut u8 = out;
                    out = unsafe { __v2.add(1) };
                    unsafe {
                        *__v2 = (*here).val as u8;
                    }
                } else {
                    if op & 16 != 0 {
                        // length base
                        len = unsafe { (*here).val as u32 };
                        op &= 15; // number of extra bits
                        if op != 0 {
                            if bits < op {
                                let __v3: *mut u8 = r#in;
                                r#in = unsafe { __v3.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v3 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            len = len
                                .wrapping_add((hold as u32) & (1u32 << op).wrapping_sub(1));
                            hold >>= op;
                            bits = bits.wrapping_sub(op);
                        }
                        Tracevv!(
                            slate_support::stderr(),
                            c"inflate:         length %u\n".as_ptr() as *mut c_char,
                            len
                        );
                        if bits < 15 {
                            let __v4: *mut u8 = r#in;
                            r#in = unsafe { __v4.add(1) };
                            hold = hold
                                .wrapping_add((unsafe { *__v4 as c_ulong }) << bits);
                            bits = bits.wrapping_add(8);
                            let __v5: *mut u8 = r#in;
                            r#in = unsafe { __v5.add(1) };
                            hold = hold
                                .wrapping_add((unsafe { *__v5 as c_ulong }) << bits);
                            bits = bits.wrapping_add(8);
                        }
                        here = unsafe {
                            dcode.add((hold & (dmask as c_ulong)) as usize)
                        };
                        loop {
                            op = unsafe { (*here).bits as u32 };
                            hold >>= op;
                            bits = bits.wrapping_sub(op);
                            op = unsafe { (*here).op as u32 };
                            if op & 16 != 0 {
                                // distance base
                                dist = unsafe { (*here).val as u32 };
                                op &= 15; // number of extra bits
                                if bits < op {
                                    let __v6: *mut u8 = r#in;
                                    r#in = unsafe { __v6.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v6 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                    if bits < op {
                                        let __v7: *mut u8 = r#in;
                                        r#in = unsafe { __v7.add(1) };
                                        hold = hold
                                            .wrapping_add((unsafe { *__v7 as c_ulong }) << bits);
                                        bits = bits.wrapping_add(8);
                                    }
                                }
                                dist = dist
                                    .wrapping_add((hold as u32) & (1u32 << op).wrapping_sub(1));
                                #[cfg(feature = "inflate-strict")]
                                {
                                    if dist > dmax {
                                        unsafe {
                                            (*strm).msg = c"invalid distance too far back".as_ptr()
                                                as *mut c_char;
                                            (*state).mode = BAD;
                                        }
                                        break '__slate_break_8;
                                    }
                                }
                                hold >>= op;
                                bits = bits.wrapping_sub(op);
                                Tracevv!(
                                    slate_support::stderr(),
                                    c"inflate:         distance %u\n".as_ptr() as *mut c_char,
                                    dist
                                );
                                op = unsafe {
                                    (out.offset_from(beg as *mut u8) as ptrdiff_t) as u32
                                }; // max distance in output
                                if dist > op {
                                    // see if copy from window
                                    op = dist.wrapping_sub(op); // distance back in window
                                    if op > whave {
                                        if (unsafe { (*state).sane }) != 0 {
                                            unsafe {
                                                (*strm).msg = c"invalid distance too far back".as_ptr()
                                                    as *mut c_char;
                                                (*state).mode = BAD;
                                            }
                                            break '__slate_break_8;
                                        }
                                        #[cfg(feature = "inflate-allow-invalid")]
                                        {
                                            if len <= op.wrapping_sub(whave) {
                                                loop {
                                                    let __v9: *mut u8 = out;
                                                    out = unsafe { __v9.add(1) };
                                                    unsafe {
                                                        *__v9 = 0;
                                                    }
                                                    let __v11: u32 = len.wrapping_sub(1);
                                                    len = __v11;
                                                    if __v11 == 0 {
                                                        break;
                                                    }
                                                }
                                                break '__slate_continue_8;
                                            }
                                            len = len.wrapping_sub(op.wrapping_sub(whave));
                                            loop {
                                                let __v12: *mut u8 = out;
                                                out = unsafe { __v12.add(1) };
                                                unsafe {
                                                    *__v12 = 0;
                                                }
                                                let __v14: u32 = op.wrapping_sub(1);
                                                op = __v14;
                                                if __v14 <= whave {
                                                    break;
                                                }
                                            }
                                            if op == 0 {
                                                from = unsafe { out.sub(dist as usize) };
                                                loop {
                                                    let __v15: *mut u8 = from;
                                                    from = unsafe { __v15.add(1) };
                                                    let __v16: *mut u8 = out;
                                                    out = unsafe { __v16.add(1) };
                                                    unsafe {
                                                        *__v16 = *__v15;
                                                    }
                                                    let __v18: u32 = len.wrapping_sub(1);
                                                    len = __v18;
                                                    if __v18 == 0 {
                                                        break;
                                                    }
                                                }
                                                break '__slate_continue_8;
                                            }
                                        }
                                    }
                                    from = window;
                                    if wnext == 0 {
                                        // very common case
                                        from = unsafe { from.add(wsize.wrapping_sub(op) as usize) };
                                        if op < len {
                                            // some from window
                                            len = len.wrapping_sub(op);
                                            loop {
                                                let __v19: *mut u8 = from;
                                                from = unsafe { __v19.add(1) };
                                                let __v20: *mut u8 = out;
                                                out = unsafe { __v20.add(1) };
                                                unsafe {
                                                    *__v20 = *__v19;
                                                }
                                                let __v22: u32 = op.wrapping_sub(1);
                                                op = __v22;
                                                if __v22 == 0 {
                                                    break;
                                                }
                                            }
                                            from = unsafe {
                                                out.sub(dist as usize)
                                            }; // rest from output
                                        }
                                    } else {
                                        if wnext < op {
                                            // wrap around window
                                            from = unsafe {
                                                from
                                                    .add(wsize.wrapping_add(wnext).wrapping_sub(op) as usize)
                                            };
                                            op = op.wrapping_sub(wnext);
                                            if op < len {
                                                // some from end of window
                                                len = len.wrapping_sub(op);
                                                loop {
                                                    let __v23: *mut u8 = from;
                                                    from = unsafe { __v23.add(1) };
                                                    let __v24: *mut u8 = out;
                                                    out = unsafe { __v24.add(1) };
                                                    unsafe {
                                                        *__v24 = *__v23;
                                                    }
                                                    let __v26: u32 = op.wrapping_sub(1);
                                                    op = __v26;
                                                    if __v26 == 0 {
                                                        break;
                                                    }
                                                }
                                                from = window;
                                                if wnext < len {
                                                    // some from start of window
                                                    op = wnext;
                                                    len = len.wrapping_sub(op);
                                                    loop {
                                                        let __v27: *mut u8 = from;
                                                        from = unsafe { __v27.add(1) };
                                                        let __v28: *mut u8 = out;
                                                        out = unsafe { __v28.add(1) };
                                                        unsafe {
                                                            *__v28 = *__v27;
                                                        }
                                                        let __v30: u32 = op.wrapping_sub(1);
                                                        op = __v30;
                                                        if __v30 == 0 {
                                                            break;
                                                        }
                                                    }
                                                    from = unsafe {
                                                        out.sub(dist as usize)
                                                    }; // rest from output
                                                }
                                            }
                                        } else {
                                            // contiguous in window
                                            from = unsafe { from.add(wnext.wrapping_sub(op) as usize) };
                                            if op < len {
                                                // some from window
                                                len = len.wrapping_sub(op);
                                                loop {
                                                    let __v31: *mut u8 = from;
                                                    from = unsafe { __v31.add(1) };
                                                    let __v32: *mut u8 = out;
                                                    out = unsafe { __v32.add(1) };
                                                    unsafe {
                                                        *__v32 = *__v31;
                                                    }
                                                    let __v34: u32 = op.wrapping_sub(1);
                                                    op = __v34;
                                                    if __v34 == 0 {
                                                        break;
                                                    }
                                                }
                                                from = unsafe {
                                                    out.sub(dist as usize)
                                                }; // rest from output
                                            }
                                        }
                                    }
                                    while len > 2 {
                                        let __v35: *mut u8 = from;
                                        from = unsafe { __v35.add(1) };
                                        let __v36: *mut u8 = out;
                                        out = unsafe { __v36.add(1) };
                                        unsafe {
                                            *__v36 = *__v35;
                                        }
                                        let __v37: *mut u8 = from;
                                        from = unsafe { __v37.add(1) };
                                        let __v38: *mut u8 = out;
                                        out = unsafe { __v38.add(1) };
                                        unsafe {
                                            *__v38 = *__v37;
                                        }
                                        let __v39: *mut u8 = from;
                                        from = unsafe { __v39.add(1) };
                                        let __v40: *mut u8 = out;
                                        out = unsafe { __v40.add(1) };
                                        unsafe {
                                            *__v40 = *__v39;
                                        }
                                        len = len.wrapping_sub(3);
                                    }
                                    if len != 0 {
                                        let __v42: *mut u8 = from;
                                        from = unsafe { __v42.add(1) };
                                        let __v43: *mut u8 = out;
                                        out = unsafe { __v43.add(1) };
                                        unsafe {
                                            *__v43 = *__v42;
                                        }
                                        if len > 1 {
                                            let __v44: *mut u8 = from;
                                            from = unsafe { __v44.add(1) };
                                            let __v45: *mut u8 = out;
                                            out = unsafe { __v45.add(1) };
                                            unsafe {
                                                *__v45 = *__v44;
                                            }
                                        }
                                    }
                                } else {
                                    from = unsafe {
                                        out.sub(dist as usize)
                                    }; // copy direct from output
                                    loop {
                                        // minimum length is three
                                        let __v46: *mut u8 = from;
                                        from = unsafe { __v46.add(1) };
                                        let __v47: *mut u8 = out;
                                        out = unsafe { __v47.add(1) };
                                        unsafe {
                                            *__v47 = *__v46;
                                        }
                                        let __v48: *mut u8 = from;
                                        from = unsafe { __v48.add(1) };
                                        let __v49: *mut u8 = out;
                                        out = unsafe { __v49.add(1) };
                                        unsafe {
                                            *__v49 = *__v48;
                                        }
                                        let __v50: *mut u8 = from;
                                        from = unsafe { __v50.add(1) };
                                        let __v51: *mut u8 = out;
                                        out = unsafe { __v51.add(1) };
                                        unsafe {
                                            *__v51 = *__v50;
                                        }
                                        len = len.wrapping_sub(3);
                                        if len <= 2 {
                                            break;
                                        }
                                    }
                                    if len != 0 {
                                        let __v53: *mut u8 = from;
                                        from = unsafe { __v53.add(1) };
                                        let __v54: *mut u8 = out;
                                        out = unsafe { __v54.add(1) };
                                        unsafe {
                                            *__v54 = *__v53;
                                        }
                                        if len > 1 {
                                            let __v55: *mut u8 = from;
                                            from = unsafe { __v55.add(1) };
                                            let __v56: *mut u8 = out;
                                            out = unsafe { __v56.add(1) };
                                            unsafe {
                                                *__v56 = *__v55;
                                            }
                                        }
                                    }
                                }
                            } else {
                                if op & 64 == 0 {
                                    // 2nd level distance code
                                    here = unsafe {
                                        dcode
                                            .offset(((*here).val as i32) as isize)
                                            .add(
                                                (hold & ((1u32 << op).wrapping_sub(1) as c_ulong)) as usize,
                                            )
                                    };
                                    continue;
                                } else {
                                    unsafe {
                                        (*strm).msg = c"invalid distance code".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break '__slate_break_8;
                                }
                            }
                            break;
                        }
                    } else {
                        if op & 64 == 0 {
                            // 2nd level length code
                            here = unsafe {
                                lcode
                                    .offset(((*here).val as i32) as isize)
                                    .add(
                                        (hold & ((1u32 << op).wrapping_sub(1) as c_ulong)) as usize,
                                    )
                            };
                            continue;
                        } else {
                            if op & 32 != 0 {
                                // end-of-block
                                Tracevv!(
                                    slate_support::stderr(),
                                    c"inflate:         end of block\n".as_ptr() as *mut c_char
                                );
                                unsafe {
                                    (*state).mode = TYPE;
                                }
                                break '__slate_break_8;
                            } else {
                                unsafe {
                                    (*strm).msg = c"invalid literal/length code".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break '__slate_break_8;
                            }
                        }
                    }
                }
                break;
            }
        }
        if !(r#in < last && out < end) {
            break;
        }
    }
    // return unused bytes (on entry, bits < 8, so in won't go too far back)
    len = bits >> 3i32;
    r#in = unsafe { r#in.sub(len as usize) };
    bits = bits.wrapping_sub(len << 3i32);
    hold &= (1u32 << bits).wrapping_sub(1) as c_ulong;
    // update state and return
    unsafe {
        (*strm).next_in = r#in;
        (*strm).next_out = out;
        #[cfg(target_pointer_width = "64")]
        {
            (*strm).avail_in = (if r#in < last {
                5 + (last.offset_from(r#in as *mut u8) as ptrdiff_t)
            } else {
                5 - (r#in.offset_from(last as *mut u8) as ptrdiff_t)
            }) as u32;
            (*strm).avail_out = (if out < end {
                257 + (end.offset_from(out as *mut u8) as ptrdiff_t)
            } else {
                257 - (out.offset_from(end as *mut u8) as ptrdiff_t)
            }) as u32;
        }
        #[cfg(target_pointer_width = "32")]
        {
            (*strm).avail_in = (if r#in < last {
                5 + ((last.offset_from(r#in as *mut u8) as ptrdiff_t) as i32)
            } else {
                5 - ((r#in.offset_from(last as *mut u8) as ptrdiff_t) as i32)
            }) as u32;
            (*strm).avail_out = (if out < end {
                257 + ((end.offset_from(out as *mut u8) as ptrdiff_t) as i32)
            } else {
                257 - ((out.offset_from(end as *mut u8) as ptrdiff_t) as i32)
            }) as u32;
        }
        (*state).hold = hold;
        (*state).bits = bits;
    }
    return;
}

// inflate_fast() speedups that turned out slower (on a PowerPC G3 750CXe):
// - Using bit fields for code structure
// - Different op definition to avoid & for extra bits (do & for table bits)
// - Three separate decoding do-loops for direct, window, and wnext == 0
// - Special case for distance > 1 copies to do overlapped load and store copy
// - Explicit branch predictions (based on measured branch probabilities)
// - Deferring match copy and interspersed it with decoding subsequent codes
// - Swapping literal/length else
// - Swapping window/direct else
// - Larger unrolled copy loops (three is about right)
// - Moving len -= 3 statement into middle of loop
