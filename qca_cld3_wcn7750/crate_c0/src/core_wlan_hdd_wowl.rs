// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_wowl
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_wowl.c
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
    pub static mut g_hdd_wowl_ptrns: [[*mut u8; 22]; 6] = [[(core::ptr::null_mut::<core::ffi::c_void>() as *mut u8); 22]; 6];
    pub static mut g_hdd_wowl_ptrns_debugfs: [[bool; 22]; 6] = unsafe { { let mut __init: [[bool; 22]; 6] = core::mem::zeroed();
__init } };
    pub static mut g_hdd_wowl_ptrns_count: u8 = 0 as u8;
}
use __globals::g_hdd_wowl_ptrns;
use __globals::g_hdd_wowl_ptrns_debugfs;
use __globals::g_hdd_wowl_ptrns_count;

// source line 45
#[inline(always)]
unsafe extern "C" fn find_ptrn_len(mut ptrn: *const u8) -> i32 {
    let mut len: i32 = (0 as i32);
    '__kf_loop_1: while (((((((*(ptrn))) as i32)) != ((0 as i32)))) && ((((((*(ptrn))) as i32)) != ((59 as i32))))) {
        { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old };
        { let __old = ptrn; let __nv = (__old).wrapping_offset(1); ptrn = __nv; __old };
    }
    return len;
}

// source line 62
unsafe extern "C" fn dump_hdd_wowl_ptrn(mut ptrn: *mut pmo_wow_add_pattern) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Dumping WOW pattern\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Pattern Id = 0x%x\0".as_ptr()) as *const u8), (((*(ptrn)).pattern_id) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Pattern Byte Offset = 0x%x\0".as_ptr()) as *const u8), (((*(ptrn)).pattern_byte_offset) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Pattern_size = 0x%x\0".as_ptr()) as *const u8), (((*(ptrn)).pattern_size) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Pattern_mask_size = 0x%x\0".as_ptr()) as *const u8), (((*(ptrn)).pattern_mask_size) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Pattern: \0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(ptrn)).pattern)) as *mut u8)) as *mut core::ffi::c_void), (((*(ptrn)).pattern_size) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"pattern_mask: \0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(ptrn)).pattern_mask)) as *mut u8)) as *mut core::ffi::c_void), (((*(ptrn)).pattern_mask_size) as i32));
}

// source line 78
unsafe extern "C" fn hdd_get_num_wow_filters(mut hdd_ctx: *mut hdd_context, mut num_filters: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (*(hdd_ctx)).psoc;
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((5 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if ((cds_get_conparam()) == ((((5 as i32)) as u32))) {
        (*(num_filters)) = (0 as u8);
    } else {
        (*(num_filters)) = ucfg_pmo_get_num_wow_filters((*(hdd_ctx)).psoc);
    }
    wlan_objmgr_psoc_release_ref(psoc, (((5 as i32)) as u32));
    return (0 as u32);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_add_wowl_ptrn(mut adapter: *mut hdd_adapter, mut ptrn: *const u8) -> bool {
    let mut wow_pattern: pmo_wow_add_pattern = core::mem::zeroed::<pmo_wow_add_pattern>();
    let mut i: i32 = 0 as i32;
    let mut empty_slot: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut temp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut num_filters: u8 = 0 as u8;
    let mut invalid_ptrn: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hdd_ctx = (*(adapter)).hdd_ctx;
                invalid_ptrn = ((0 as i32)) != 0;
                status = hdd_get_num_wow_filters(hdd_ctx, (((&raw mut (num_filters))) as *mut u8));
                if (((0 as u32)) != (status)) {
                    return ((0 as i32)) != 0;
                }
                vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                vdev_id = wlan_vdev_get_id(vdev);
                len = find_ptrn_len(ptrn);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((len) >= ((11 as i32))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                empty_slot = ((1 as i32)).wrapping_neg();
                {
                    i = ((((num_filters) as i32)).wrapping_sub((1 as i32)));
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
                        if (!(!((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                            empty_slot = i;
                            continue '__kf_loop_1;
                        }
                        if ((strlen((((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const u8))) == (((len) as u64))) {
                            if (!((memcmp(((ptrn) as *const core::ffi::c_void), (((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WoWL pattern '%s' already configured for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8), (*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((i) as isize)), ((vdev_id) as i32));
                                { let __old = ptrn; let __nv = __old.wrapping_offset((len) as isize); ptrn = __nv; __nv };
                                __kforge_lbl = 2; continue '__kforge_sm;
                            }
                        }
                    }
                }
                if ((((empty_slot) == (((1 as i32)).wrapping_neg()))) || (((((g_hdd_wowl_ptrns_count) as i32)) >= (((num_filters) as i32))))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Max WoW patterns (%u) reached\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8), ((num_filters) as i32));
                    return ((0 as i32)) != 0;
                }
                if (((((((*(ptrn).wrapping_offset(((2 as i32)) as isize))) as i32)) != ((58 as i32)))) || ((((((*(ptrn).wrapping_offset(((5 as i32)) as isize))) as i32)) != ((58 as i32))))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malformed pattern string. Skip!\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8));
                    invalid_ptrn = ((1 as i32)) != 0;
                    { let __old = ptrn; let __nv = __old.wrapping_offset((len) as isize); ptrn = __nv; __nv };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (wow_pattern).pattern_size = ((((((hex_to_bin((*(ptrn).wrapping_offset(((0 as i32)) as isize)))).wrapping_mul((16 as i32)))).wrapping_add(hex_to_bin((*(ptrn).wrapping_offset(((1 as i32)) as isize)))))) as u8);
                (wow_pattern).pattern_mask_size = ((((((hex_to_bin((*(ptrn).wrapping_offset(((3 as i32)) as isize)))).wrapping_mul((16 as i32)))).wrapping_add(hex_to_bin((*(ptrn).wrapping_offset(((4 as i32)) as isize)))))) as u8);
                if (((((((wow_pattern).pattern_size) as i32)) > ((146 as i32)))) || ((((((wow_pattern).pattern_mask_size) as i32)) > ((19 as i32))))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length specified. Skip!\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8));
                    invalid_ptrn = ((1 as i32)) != 0;
                    { let __old = ptrn; let __nv = __old.wrapping_offset((len) as isize); ptrn = __nv; __nv };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                offset = (((((5 as i32)).wrapping_add((((2 as i32)).wrapping_mul((((wow_pattern).pattern_size) as i32)))))).wrapping_add((1 as i32)));
                if ((((offset) >= (len))) || ((((((*(ptrn).wrapping_offset((offset) as isize))) as i32)) != ((58 as i32))))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malformed pattern string..skip!\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8));
                    invalid_ptrn = ((1 as i32)) != 0;
                    { let __old = ptrn; let __nv = __old.wrapping_offset((len) as isize); ptrn = __nv; __nv };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                offset = ((offset).wrapping_add((((2 as i32)).wrapping_mul((((wow_pattern).pattern_mask_size) as i32)))));
                if ((((offset).wrapping_add((1 as i32)))) != (len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malformed pattern string...skip!\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8));
                    invalid_ptrn = ((1 as i32)) != 0;
                    { let __old = ptrn; let __nv = __old.wrapping_offset((len) as isize); ptrn = __nv; __nv };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                temp = ptrn;
                { let __old = ptrn; let __nv = __old.wrapping_offset(((6 as i32)) as isize); ptrn = __nv; __nv };
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((wow_pattern).pattern_size) as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut (wow_pattern).pattern)) as *mut u8)).wrapping_offset((i) as isize)) = ((((((hex_to_bin((*(ptrn).wrapping_offset(((0 as i32)) as isize)))).wrapping_mul((16 as i32)))).wrapping_add(hex_to_bin((*(ptrn).wrapping_offset(((1 as i32)) as isize)))))) as u8);
                        { let __old = ptrn; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptrn = __nv; __nv };
                    }
                }
                { let __old = ptrn; let __nv = (__old).wrapping_offset(1); ptrn = __nv; __old };
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((wow_pattern).pattern_mask_size) as i32)))) { break '__kf_loop_3; }
                        (*((((&raw mut (wow_pattern).pattern_mask)) as *mut u8)).wrapping_offset((i) as isize)) = ((((((hex_to_bin((*(ptrn).wrapping_offset(((0 as i32)) as isize)))).wrapping_mul((16 as i32)))).wrapping_add(hex_to_bin((*(ptrn).wrapping_offset(((1 as i32)) as isize)))))) as u8);
                        { let __old = ptrn; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptrn = __nv; __nv };
                    }
                }
                (*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((empty_slot) as isize)) = ((__qdf_mem_malloc(((((len).wrapping_add((1 as i32)))) as u64), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8), (((231 as i32)) as u32))) as *mut u8);
                if (!(!((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((empty_slot) as isize))).is_null())) {
                    return ((0 as i32)) != 0;
                }
                memcpy((((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((empty_slot) as isize))) as *mut core::ffi::c_void), ((temp) as *const core::ffi::c_void), ((len) as u64));
                (*((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((empty_slot) as isize))).wrapping_offset((len) as isize)) = (0 as u8);
                { let __old = g_hdd_wowl_ptrns_count; let __nv = (__old).wrapping_add(1); g_hdd_wowl_ptrns_count = __nv; __old };
                (wow_pattern).pattern_id = ((empty_slot) as u8);
                (wow_pattern).pattern_byte_offset = (0 as u8);
                status = ucfg_pmo_add_wow_user_pattern(vdev, (((&raw mut (wow_pattern))) as *mut pmo_wow_add_pattern));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_wowl_add_bcast_pattern failed with error code (%d)\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8), status);
                    __qdf_mem_free((((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((empty_slot) as isize))) as *mut core::ffi::c_void));
                    (*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((empty_slot) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    { let __old = g_hdd_wowl_ptrns_count; let __nv = (__old).wrapping_sub(1); g_hdd_wowl_ptrns_count = __nv; __old };
                }
                __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"hdd_add_wowl_ptrn\0".as_ptr()) as *const u8));
                dump_hdd_wowl_ptrn((((&raw mut (wow_pattern))) as *mut pmo_wow_add_pattern));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_ptrn
            2 => {
                if (((((*(ptrn))) as i32)) == ((59 as i32))) {
                    { let __old = ptrn; let __nv = __old.wrapping_offset(((1 as i32)) as isize); ptrn = __nv; __nv };
                    len = find_ptrn_len(ptrn);
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                if invalid_ptrn {
                    return ((0 as i32)) != 0;
                }
                return ((1 as i32)) != 0;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_del_wowl_ptrn(mut adapter: *mut hdd_adapter, mut ptrn: *const u8) -> bool {
    let mut id: u8 = 0 as u8;
    let mut patternFound: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut num_filters: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    status = hdd_get_num_wow_filters(hdd_ctx, (((&raw mut (num_filters))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"hdd_del_wowl_ptrn\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    {
        id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as i32)) < (((num_filters) as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((id) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if qdf_str_eq(ptrn, (((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((id) as isize))) as *const u8)) {
                patternFound = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(patternFound)) {
        return ((0 as i32)) != 0;
    }
    status = ucfg_pmo_del_wow_user_pattern(vdev, id);
    __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"hdd_del_wowl_ptrn\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Deleted pattern with vdev %d and id %d [%s]\0".as_ptr()) as *const u8), ((b"hdd_del_wowl_ptrn\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((id) as i32), (*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((id) as isize)));
    __qdf_mem_free((((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((id) as isize))) as *mut core::ffi::c_void));
    (*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((vdev_id) as isize))) as *mut *mut u8)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    { let __old = g_hdd_wowl_ptrns_count; let __nv = (__old).wrapping_sub(1); g_hdd_wowl_ptrns_count = __nv; __old };
    return ((1 as i32)) != 0;
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_add_wowl_ptrn_debugfs(mut adapter: *mut hdd_adapter, mut pattern_idx: u8, mut pattern_offset: u8, mut pattern_buf: *mut u8, mut pattern_mask: *mut u8) -> bool {
    let mut wow_pattern: pmo_wow_add_pattern = core::mem::zeroed::<pmo_wow_add_pattern>();
    let mut qdf_ret_status: u32 = 0 as u32;
    let mut pattern_len: u16 = 0 as u16;
    let mut mask_len: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if ((((pattern_idx) as i32)) > ((21 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WoW pattern index %d is out of range (0 ~ %d)\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), ((pattern_idx) as i32), (21 as i32));
        return ((0 as i32)) != 0;
    }
    pattern_len = ((strlen(((pattern_buf) as *const u8))) as u16);
    if ({ let __a: i32 = ((pattern_len) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malformed WoW pattern!\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    { let __old = pattern_len; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); pattern_len = __nv; __nv };
    if (((!((pattern_len) != 0))) || (((((pattern_len) as i32)) > ((146 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WoW pattern length %d is out of range (1 ~ %d).\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), ((pattern_len) as i32), (146 as i32));
        return ((0 as i32)) != 0;
    }
    (wow_pattern).pattern_id = pattern_idx;
    (wow_pattern).pattern_byte_offset = pattern_offset;
    (wow_pattern).pattern_size = ((pattern_len) as u8);
    if (((((wow_pattern).pattern_size) as i32)) > ((146 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WoW pattern size (%d) greater than max (%d)\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), (((wow_pattern).pattern_size) as i32), (146 as i32));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((wow_pattern).pattern_size) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (wow_pattern).pattern)) as *mut u8)).wrapping_offset((i) as isize)) = ((((((hex_to_bin((*(pattern_buf).wrapping_offset(((0 as i32)) as isize)))) << (((4 as i32)) as u32))).wrapping_add(hex_to_bin((*(pattern_buf).wrapping_offset(((1 as i32)) as isize)))))) as u8);
            { let __old = pattern_buf; let __nv = __old.wrapping_offset(((2 as i32)) as isize); pattern_buf = __nv; __nv };
        }
    }
    (wow_pattern).pattern_mask_size = ((((((pattern_len) as i32)) >> (((3 as i32)) as u32))) as u8);
    if ({ let __a: i32 = ((pattern_len) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        { let __lp = ((&raw mut (wow_pattern).pattern_mask_size)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
    }
    mask_len = ((strlen(((pattern_mask) as *const u8))) as u16);
    if ((({ let __a: i32 = ((mask_len) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0) || ((((((wow_pattern).pattern_mask_size) as i32)) != (((((mask_len) as i32)) >> (((1 as i32)) as u32)))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malformed WoW pattern mask!\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((wow_pattern).pattern_mask_size) as i32)) > ((19 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WoW pattern mask size (%d) greater than max (%d)\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), (((wow_pattern).pattern_mask_size) as i32), (19 as i32));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((wow_pattern).pattern_mask_size) as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (wow_pattern).pattern_mask)) as *mut u8)).wrapping_offset((i) as isize)) = ((((((hex_to_bin((*(pattern_mask).wrapping_offset(((0 as i32)) as isize)))) << (((4 as i32)) as u32))).wrapping_add(hex_to_bin((*(pattern_mask).wrapping_offset(((1 as i32)) as isize)))))) as u8);
            { let __old = pattern_mask; let __nv = __old.wrapping_offset(((2 as i32)) as isize); pattern_mask = __nv; __nv };
        }
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    qdf_ret_status = ucfg_pmo_add_wow_user_pattern(vdev, (((&raw mut (wow_pattern))) as *mut pmo_wow_add_pattern));
    __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_ret_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo_wow_user_pattern failed with error code (%d).\0".as_ptr()) as *const u8), ((b"hdd_add_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), qdf_ret_status);
        return ((0 as i32)) != 0;
    }
    if (!((*((((((((&raw mut (g_hdd_wowl_ptrns_debugfs))) as *mut [bool; 22])).wrapping_offset((vdev_id) as isize))) as *mut bool)).wrapping_offset((pattern_idx) as isize)))) {
        (*((((((((&raw mut (g_hdd_wowl_ptrns_debugfs))) as *mut [bool; 22])).wrapping_offset((vdev_id) as isize))) as *mut bool)).wrapping_offset((pattern_idx) as isize)) = ((1 as i32)) != 0;
        { let __old = g_hdd_wowl_ptrns_count; let __nv = (__old).wrapping_add(1); g_hdd_wowl_ptrns_count = __nv; __old };
    }
    dump_hdd_wowl_ptrn((((&raw mut (wow_pattern))) as *mut pmo_wow_add_pattern));
    return ((1 as i32)) != 0;
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_del_wowl_ptrn_debugfs(mut adapter: *mut hdd_adapter, mut pattern_idx: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut qdf_ret_status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    if ((((pattern_idx) as i32)) > ((21 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WoW pattern index %d is not in the range (0 ~ %d).\0".as_ptr()) as *const u8), ((b"hdd_del_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), ((pattern_idx) as i32), (21 as i32));
        return ((0 as i32)) != 0;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"hdd_del_wowl_ptrn_debugfs\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (!((*((((((((&raw mut (g_hdd_wowl_ptrns_debugfs))) as *mut [bool; 22])).wrapping_offset((vdev_id) as isize))) as *mut bool)).wrapping_offset((pattern_idx) as isize)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WoW pattern %d is not in the table.\0".as_ptr()) as *const u8), ((b"hdd_del_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), ((pattern_idx) as i32));
        return ((0 as i32)) != 0;
    }
    qdf_ret_status = ucfg_pmo_del_wow_user_pattern(vdev, pattern_idx);
    __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"hdd_del_wowl_ptrn_debugfs\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_ret_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_wowl_del_bcast_pattern failed with error code (%d).\0".as_ptr()) as *const u8), ((b"hdd_del_wowl_ptrn_debugfs\0".as_ptr()) as *const u8), qdf_ret_status);
        return ((0 as i32)) != 0;
    }
    (*((((((((&raw mut (g_hdd_wowl_ptrns_debugfs))) as *mut [bool; 22])).wrapping_offset((vdev_id) as isize))) as *mut bool)).wrapping_offset((pattern_idx) as isize)) = ((0 as i32)) != 0;
    { let __old = g_hdd_wowl_ptrns_count; let __nv = (__old).wrapping_sub(1); g_hdd_wowl_ptrns_count = __nv; __old };
    return ((1 as i32)) != 0;
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_free_user_wowl_ptrns() {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }; }
                    if !(((j) < ((22 as i32)))) { break '__kf_loop_2; }
                    if !((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((i) as isize))) as *mut *mut u8)).wrapping_offset((j) as isize))).is_null() {
                        __qdf_mem_free((((*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((i) as isize))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void));
                        (*((((((((&raw mut (g_hdd_wowl_ptrns))) as *mut [*mut u8; 22])).wrapping_offset((i) as isize))) as *mut *mut u8)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                }
            }
        }
    }
}

