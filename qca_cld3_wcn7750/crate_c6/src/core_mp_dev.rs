// ===========================================================================
// LAYER 1: Module Core Logic — mp_dev
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/mp_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_priv_dump_ctx: priv_ctrl_ctx = unsafe { core::mem::zeroed() };
}
use __globals::g_priv_dump_ctx;

// source line 72
#[inline(always)]
unsafe extern "C" fn set_target_reg_bits(mut scn: *mut hif_softc, mut mem: *mut core::ffi::c_void, mut reg: u32, mut bitmask: u32, mut val: u32) {
    let mut value: u32 = ioread32((((((mem) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    let mut shift: u32 = (0 as u32);
    { let __old = value; let __nv = (__old & ((!(bitmask)))); value = __nv; __nv };
    '__kf_loop_1: while (!((((((bitmask) >> ((shift) as u32))) & ((((1 as i32)) as u32)))) != 0)) {
        { let __old = shift; let __nv = (__old).wrapping_add(1); shift = __nv; __old };
    }
    { let __old = value; let __nv = (__old | (((((val) << ((shift) as u32))) & (bitmask)))); value = __nv; __nv };
    iowrite32(value, (((((mem) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 87
#[inline(always)]
unsafe extern "C" fn get_target_reg_bits(mut scn: *mut hif_softc, mut mem: *mut core::ffi::c_void, mut reg: u32, mut bitmask: u32) -> u32 {
    let mut value: u32 = ioread32((((((mem) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    let mut shift: u32 = (0 as u32);
    '__kf_loop_1: while (!((((((bitmask) >> ((shift) as u32))) & ((((1 as i32)) as u32)))) != 0)) {
        { let __old = shift; let __nv = (__old).wrapping_add(1); shift = __nv; __old };
    }
    return ((((value) >> ((shift) as u32))) & (bitmask));
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn priv_start_cap_chaninfo(mut scn: *mut hif_softc) {
    set_target_reg_bits(scn, (*(scn)).mem, (((107376 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn priv_start_agc(mut scn: *mut hif_softc) {
    (g_priv_dump_ctx).gain_min_offsets_orig = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((105992 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    set_target_reg_bits(scn, (*(scn)).mem, (((105992 as i32)) as u32), (((3932160 as i32)) as u32), (((15 as i32)) as u32));
}

// source line 115
unsafe extern "C" fn priv_stop_agc(mut scn: *mut hif_softc) {
    set_target_reg_bits(scn, (*(scn)).mem, (((105992 as i32)) as u32), (((3932160 as i32)) as u32), (0 as u32));
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn priv_dump_chaninfo(mut scn: *mut hif_softc) {
    let mut bw: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    let mut chain_mask: u32 = 0 as u32;
    let mut chain0: u32 = 0 as u32;
    let mut chain1: u32 = 0 as u32;
    chain_mask = get_target_reg_bits(scn, (*(scn)).mem, (((107168 as i32)) as u32), (((7 as i32)) as u32));
    chain0 = ((chain_mask) & ((((1 as i32)) as u32)));
    chain1 = ((chain_mask) & ((((2 as i32)) as u32)));
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: E\0".as_ptr()) as *const u8), ((b"priv_dump_chaninfo\0".as_ptr()) as *const u8));
    bw = get_target_reg_bits(scn, (*(scn)).mem, (((107376 as i32)) as u32), (((48 as i32)) as u32));
    if ((bw) == ((0 as u32))) {
        len = (((53 as i32)) as u32);
    } else {
        if ((bw) == ((((1 as i32)) as u32))) {
            len = (((57 as i32)) as u32);
        } else {
            if ((bw) == ((((2 as i32)) as u32))) {
                len = (((117 as i32)) as u32);
            } else {
                len = (((242 as i32)) as u32);
            }
        }
    }
    if (chain0) != 0 {
        iowrite32((2147496448 as u32), ((((((*(scn)).mem) as *mut u8).wrapping_offset(((104596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (chain1) != 0 {
        iowrite32((2147496448 as u32), ((((((*(scn)).mem) as *mut u8).wrapping_offset(((108692 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    set_target_reg_bits(scn, (*(scn)).mem, (((107376 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
    if (chain0) != 0 {
        if ((bw) < ((((2 as i32)) as u32))) {
            len = (((if ((bw) == ((0 as u32))) { (53 as i32) } else { (57 as i32) })) as u32);
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (len))) { break '__kf_loop_1; }
                    val = ((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((104600 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((65535 as i32)) as u32)));
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), val);
                    if (({ let __a: u32 = i; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                    }
                }
            }
        } else {
            len = (((if ((bw) == ((((2 as i32)) as u32))) { (59 as i32) } else { (60 as i32) })) as u32);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (len))) { break '__kf_loop_2; }
                    tmp = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((104600 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), ((((tmp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))));
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), ((tmp) & ((((65535 as i32)) as u32))));
                    if (({ let __a: u32 = i; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                    }
                }
            }
            if ((bw) > ((((2 as i32)) as u32))) {
                iowrite32((2147496704 as u32), ((((((*(scn)).mem) as *mut u8).wrapping_offset(((104596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                len = (((61 as i32)) as u32);
                {
                    i = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (len))) { break '__kf_loop_3; }
                        tmp = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((104600 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), ((((tmp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))));
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), ((tmp) & ((((65535 as i32)) as u32))));
                        if (({ let __a: u32 = i; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
                            __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                        }
                    }
                }
            }
        }
    }
    if (chain1) != 0 {
        if ((bw) < ((((2 as i32)) as u32))) {
            len = (((if ((bw) == ((0 as u32))) { (53 as i32) } else { (57 as i32) })) as u32);
            {
                i = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (len))) { break '__kf_loop_4; }
                    val = ((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108696 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((65535 as i32)) as u32)));
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), val);
                    if (({ let __a: u32 = i; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                    }
                }
            }
        } else {
            len = (((if ((bw) == ((((2 as i32)) as u32))) { (59 as i32) } else { (60 as i32) })) as u32);
            {
                i = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (len))) { break '__kf_loop_5; }
                    tmp = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108696 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\0".as_ptr()) as *const u8), ((((tmp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))));
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\0".as_ptr()) as *const u8), ((tmp) & ((((65535 as i32)) as u32))));
                    if (({ let __a: u32 = i; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                    }
                }
            }
            if ((bw) > ((((2 as i32)) as u32))) {
                iowrite32((2147496704 as u32), ((((((*(scn)).mem) as *mut u8).wrapping_offset(((108692 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                len = (((61 as i32)) as u32);
                {
                    i = (0 as u32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (len))) { break '__kf_loop_6; }
                        tmp = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108696 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), ((((tmp) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))));
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), ((tmp) & ((((65535 as i32)) as u32))));
                        if (({ let __a: u32 = i; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
                            __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                        }
                    }
                }
            }
        }
    }
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: X\0".as_ptr()) as *const u8), ((b"priv_dump_chaninfo\0".as_ptr()) as *const u8));
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn priv_dump_agc(mut scn: *mut hif_softc) {
    let mut i: i32 = 0 as i32;
    let mut len: i32 = (30 as i32);
    let mut chain0: u32 = 0 as u32;
    let mut chain1: u32 = 0 as u32;
    let mut chain_mask: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        return;
    }
    chain_mask = get_target_reg_bits(scn, (*(scn)).mem, (((107168 as i32)) as u32), (((7 as i32)) as u32));
    chain0 = ((chain_mask) & ((((1 as i32)) as u32)));
    chain1 = ((chain_mask) & ((((2 as i32)) as u32)));
    len = ((len) << (((1 as i32)) as u32));
    priv_stop_agc(scn);
    set_target_reg_bits(scn, (*(scn)).mem, (((107376 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: AGC history buffer dump: E\0".as_ptr()) as *const u8), ((b"priv_dump_agc\0".as_ptr()) as *const u8));
    if (chain0) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                iowrite32((((((12800 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32), ((((((*(scn)).mem) as *mut u8).wrapping_offset(((104596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                val = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((104600 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), val);
                if (({ let __a: i32 = i; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    if (chain1) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_2; }
                iowrite32((((((12800 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32), ((((((*(scn)).mem) as *mut u8).wrapping_offset(((108692 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                val = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108696 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), val);
                if (({ let __a: i32 = i; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: AGC history buffer dump X\0".as_ptr()) as *const u8), ((b"priv_dump_agc\0".as_ptr()) as *const u8));
    iowrite32((g_priv_dump_ctx).gain_min_offsets_orig, ((((((*(scn)).mem) as *mut u8).wrapping_offset(((105992 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn priv_dump_bbwatchdog(mut scn: *mut hif_softc) {
    let mut val: u32 = 0 as u32;
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: BB watchdog dump E\0".as_ptr()) as *const u8), ((b"priv_dump_bbwatchdog\0".as_ptr()) as *const u8));
    val = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108480 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), val);
    val = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108484 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), val);
    val = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108488 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\t\0".as_ptr()) as *const u8), val);
    val = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((108512 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"0x%x\0".as_ptr()) as *const u8), val);
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: BB watchdog dump X\0".as_ptr()) as *const u8), ((b"priv_dump_bbwatchdog\0".as_ptr()) as *const u8));
}

