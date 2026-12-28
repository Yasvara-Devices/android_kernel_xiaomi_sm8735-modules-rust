// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_wow
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_wow.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_set_wow_event_bitmap(mut event: u32, mut wow_bitmap_size: u32, mut bitmask: *mut u32) {
    let mut bit_idx: u32 = (0 as u32);
    let mut idx: u32 = (0 as u32);
    if (((!(!(bitmask).is_null()))) || (((wow_bitmap_size) < ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wow bitmask length shorter than %d\0".as_ptr()) as *const u8), ((b"pmo_set_wow_event_bitmap\0".as_ptr()) as *const u8), (4 as i32));
        return;
    }
    pmo_get_event_bitmap_idx(event, wow_bitmap_size, (((&raw mut (bit_idx))) as *mut u32), (((&raw mut (idx))) as *mut u32));
    { let __lp = (((bitmask).wrapping_offset((idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((bit_idx) as u32))) as u32))); *__lp = __nv; __nv };
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_del_wow_pattern(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut id: u8 = 0 as u8;
    let mut pattern_count: u8 = 0 as u8;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_out;
        }
        vdev_ctx = pmo_vdev_get_priv(vdev);
        pattern_count = pmo_get_wow_default_ptrn(vdev_ctx);
        {
            id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < (((pattern_count) as i32)))) { break '__kf_loop_1; }
                status = pmo_tgt_del_wow_pattern(vdev, id, ((0 as i32)) != 0);
            }
        }
        pattern_count = pmo_get_wow_user_ptrn(vdev_ctx);
        {
            id = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < (((pattern_count) as i32)))) { break '__kf_loop_2; }
                status = pmo_tgt_del_wow_pattern(vdev, id, ((1 as i32)) != 0);
            }
        }
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_add_wow_user_pattern(mut vdev: *mut wlan_objmgr_vdev, mut ptrn: *mut pmo_wow_add_pattern) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut id: u8 = 0 as u8;
    let mut bit_to_check: u8 = 0 as u8;
    let mut pos: u8 = 0 as u8;
    let mut new_mask: [u8; 146] = core::mem::zeroed::<[u8; 146]>();
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_out;
        }
        vdev_ctx = pmo_vdev_get_priv(vdev);
        {
            id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < (((pmo_get_wow_default_ptrn(vdev_ctx)) as i32)))) { break '__kf_loop_1; }
                pmo_tgt_del_wow_pattern(vdev, id, ((0 as i32)) != 0);
            }
        }
        pmo_set_wow_default_ptrn(vdev_ctx, (0 as u8));
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Add user passed wow pattern id %d vdev id %d\0".as_ptr()) as *const u8), (((*(ptrn)).pattern_id) as i32), ((wlan_vdev_get_id(vdev)) as i32));
        qdf_mem_zero((((((&raw mut (new_mask))) as *mut u8)) as *mut core::ffi::c_void), (((146u64)) as u32));
        {
            pos = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pos; let __nv = (__old).wrapping_add(1); pos = __nv; __old }; }
                if !(((((pos) as i32)) < ((((*(ptrn)).pattern_size) as i32)))) { break '__kf_loop_2; }
                bit_to_check = (((((7 as i32)).wrapping_sub({ let __a: i32 = ((pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }))) as u8);
                bit_to_check = (((((1 as i32)) << ((((bit_to_check) as i32)) as u32))) as u8);
                if ((((((*((((&raw mut (*(ptrn)).pattern_mask)) as *mut u8)).wrapping_offset(({ let __a: i32 = ((pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as i32)) & (((bit_to_check) as i32)))) != 0 {
                    (*((((&raw mut (new_mask))) as *mut u8)).wrapping_offset((pos) as isize)) = (((255 as i32)) as u8);
                }
            }
        }
        status = pmo_tgt_send_wow_patterns_to_fw(vdev, (*(ptrn)).pattern_id, (((((&raw mut (*(ptrn)).pattern)) as *mut u8)) as *const u8), (*(ptrn)).pattern_size, (*(ptrn)).pattern_byte_offset, (((((&raw mut (new_mask))) as *mut u8)) as *const u8), (*(ptrn)).pattern_size, ((1 as i32)) != 0);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add wow pattern %d\0".as_ptr()) as *const u8), ((b"pmo_core_add_wow_user_pattern\0".as_ptr()) as *const u8), (((*(ptrn)).pattern_id) as i32));
        }
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_del_wow_user_pattern(mut vdev: *mut wlan_objmgr_vdev, mut pattern_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_out: {
        '__lbl_rel_ref: {
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            if ((((pmo_get_wow_user_ptrn(vdev_ctx)) as i32)) <= ((0 as i32))) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid user pattern. Num user pattern %u\0".as_ptr()) as *const u8), ((b"pmo_core_del_wow_user_pattern\0".as_ptr()) as *const u8), ((pmo_get_wow_user_ptrn(vdev_ctx)) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_rel_ref;
            }
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Delete user passed wow pattern id %d total user pattern %d\0".as_ptr()) as *const u8), ((pattern_id) as i32), ((pmo_get_wow_user_ptrn(vdev_ctx)) as i32));
            pmo_tgt_del_wow_pattern(vdev, pattern_id, ((1 as i32)) != 0);
            if (!((pmo_get_wow_user_ptrn(vdev_ctx)) != 0)) {
                pmo_register_wow_default_patterns(vdev);
            }
        } // label: rel_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enable_wakeup_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut wow_event: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut bitmap: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    '__lbl_out: {
        bitmap = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wakeup_event\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((10 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wakeup_event\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        pmo_set_wow_event_bitmap(wow_event, (((4 as i32)) as u32), (((&raw mut (bitmap))) as *mut u32));
        pmo_tgt_enable_wow_wakeup_event(vdev, (((&raw mut (bitmap))) as *mut u32));
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_disable_wakeup_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut wow_event: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut bitmap: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_disable_wakeup_event\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((10 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_disable_wakeup_event\0".as_ptr()) as *const u8));
        return;
    }
    pmo_set_wow_event_bitmap(wow_event, (((4 as i32)) as u32), (((&raw mut (bitmap))) as *mut u32));
    pmo_tgt_disable_wow_wakeup_event(vdev, (((&raw mut (bitmap))) as *mut u32));
    wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
}

// source line 237
unsafe extern "C" fn pmo_is_beaconing_vdev_up(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut vdev_id: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_opmode: u32 = 0 as u32;
    let mut is_beaconing: bool = false;
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            vdev_opmode = pmo_get_vdev_opmode(vdev);
            is_beaconing = (((((pmo_is_vdev_in_beaconning_mode(vdev_opmode)) as i32)) != 0) && ((((0 as u32)) == (wlan_vdev_is_up(vdev)))));
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            if is_beaconing {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 274
unsafe extern "C" fn pmo_support_wow_for_beaconing(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pmo_is_beaconing_vdev_up(psoc);
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_is_wow_applicable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut vdev_id: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_wow_applicable: bool = ((0 as i32)) != 0;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_is_wow_applicable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if pmo_support_wow_for_beaconing(psoc) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"one of vdev is in beaconning mode, enabling wow\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if wlan_reg_is_11d_scan_inprogress(psoc) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"11d scan is in progress, enabling wow\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if pmo_core_is_lpass_enabled(psoc) {
        qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: lpass enabled, enabling wow\0".as_ptr()) as *const u8), ((b"pmo_core_is_wow_applicable\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if cfg_nan_get_enable(psoc) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"nan enabled, enabling wow\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if ((wlan_vdev_is_up(vdev)) == ((0 as u32))) {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"STA is connected, enabling wow\0".as_ptr()) as *const u8));
                is_wow_applicable = ((1 as i32)) != 0;
            } else {
                if ucfg_scan_get_pno_in_progress(vdev) {
                    __qdf_trace_noop((((77 as i32)) as u32), ((b"NLO is in progress, enabling wow\0".as_ptr()) as *const u8));
                    is_wow_applicable = ((1 as i32)) != 0;
                } else {
                    if pmo_core_is_extscan_in_progress(vdev) {
                        __qdf_trace_noop((((77 as i32)) as u32), ((b"EXT is in progress, enabling wow\0".as_ptr()) as *const u8));
                        is_wow_applicable = ((1 as i32)) != 0;
                    } else {
                        if pmo_core_is_p2plo_in_progress(vdev) {
                            __qdf_trace_noop((((77 as i32)) as u32), ((b"P2P LO is in progress, enabling wow\0".as_ptr()) as *const u8));
                            is_wow_applicable = ((1 as i32)) != 0;
                        } else {
                            if ((pmo_core_get_vdev_op_mode(vdev)) == ((((11 as i32)) as u32))) {
                                __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev %d is in NAN data mode, enabling wow\0".as_ptr()) as *const u8), vdev_id);
                                is_wow_applicable = ((1 as i32)) != 0;
                            }
                        }
                    }
                }
            }
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            if is_wow_applicable {
                return ((1 as i32)) != 0;
            }
        }
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"All vdev are in disconnected state\nand pno/extscan is not in progress, skipping wow\0".as_ptr()) as *const u8));
    return ((0 as i32)) != 0;
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_set_sta_wow_bitmask(mut bitmask: *mut u32, mut wow_bitmap_size: u32) {
    pmo_set_wow_event_bitmap((((10 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((23 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((9 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((2 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((8 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((0 as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((4 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((1 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((14 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((15 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((7 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((25 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((30 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((31 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((34 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((28 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((38 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((39 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((41 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((42 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((43 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((45 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((48 as i32)) as u32), wow_bitmap_size, bitmask);
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_set_sap_wow_bitmask(mut bitmask: *mut u32, mut wow_bitmap_size: u32) {
    pmo_set_wow_event_bitmap((((23 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((11 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((9 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((12 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((13 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((2 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((8 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((14 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((35 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((36 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((43 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((45 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((47 as i32)) as u32), wow_bitmap_size, bitmask);
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_num_wow_filters(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut apf: bool = ((0 as i32)) != 0;
    let mut pkt_filter: bool = ((0 as i32)) != 0;
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            apf = pmo_intersect_apf(psoc_ctx);
            pkt_filter = pmo_intersect_packet_filter(psoc_ctx);
        }
    }
    if (((!(apf))) && ((!(pkt_filter)))) {
        return (((22 as i32)) as u8);
    }
    return (((12 as i32)) as u8);
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_set_wow_suspend_type(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) {
    let mut psoc_priv: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(psoc_priv)).psoc_cfg).wow_suspend_type = r#type;
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_wow_suspend_type(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_priv: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(psoc_priv)).psoc_cfg).wow_suspend_type;
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_set_ndp_wow_bitmask(mut bitmask: *mut u32, mut wow_bitmap_size: u32) {
    pmo_set_wow_event_bitmap((((29 as i32)) as u32), wow_bitmap_size, bitmask);
    pmo_set_wow_event_bitmap((((9 as i32)) as u32), wow_bitmap_size, bitmask);
}

