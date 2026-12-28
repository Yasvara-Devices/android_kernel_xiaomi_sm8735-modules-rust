// ===========================================================================
// LAYER 1: Module Core Logic — cfr_common
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/core/src/cfr_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 43
unsafe extern "C" fn wlan_cfr_is_ini_disabled(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut cfr_disable_bitmap: u8 = 0 as u8;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_cfr_is_ini_disabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    cfr_disable_bitmap = (((*(cfg_psoc_get_values(psoc))).__CFG_CFR_DISABLE_internal) as u8);
    if (((((cfr_disable_bitmap) as i32)) & ((((1 as i32)) << ((((wlan_objmgr_pdev_get_pdev_id(pdev)) as i32)) as u32))))) != 0 {
        qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: cfr is disabled for pdev[%d]\0".as_ptr()) as *const u8), ((b"wlan_cfr_is_ini_disabled\0".as_ptr()) as *const u8), ((wlan_objmgr_pdev_get_pdev_id(pdev)) as i32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 72
unsafe extern "C" fn wlan_cfr_get_dbr_num_entries(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_ring_cap: *mut wlan_psoc_host_dbr_ring_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
    let mut num_dbr_ring_caps: u8 = 0 as u8;
    let mut cap_idx: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut num_entries: u32 = (((140 as i32)) as u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wlan_cfr_get_dbr_num_entries\0".as_ptr()) as *const u8));
        return num_entries;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_cfr_get_dbr_num_entries\0".as_ptr()) as *const u8));
        return num_entries;
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"wlan_cfr_get_dbr_num_entries\0".as_ptr()) as *const u8));
        return num_entries;
    }
    num_dbr_ring_caps = ((target_psoc_get_num_dbr_ring_caps(tgt_psoc_info)) as u8);
    dbr_ring_cap = target_psoc_get_dbr_ring_caps(tgt_psoc_info);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as i32)) < (((num_dbr_ring_caps) as i32)))) { break '__kf_loop_1; }
            if ((((((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).pdev_id) == (((pdev_id) as u32)))) && (((((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).mod_id) == ((((1 as i32)) as u32))))) {
                num_entries = ((*(dbr_ring_cap).wrapping_offset((cap_idx) as isize))).ring_elems_min;
            }
        }
    }
    num_entries = (if ((num_entries) < ((((140 as i32)) as u32))) { num_entries } else { (((140 as i32)) as u32) });
    __qdf_trace_noop((((106 as i32)) as u32), ((b"pdev id %d, num_entries %d\0".as_ptr()) as *const u8), ((pdev_id) as i32), num_entries);
    return num_entries;
}

// source line 122
unsafe extern "C" fn cfr_wakelock_init(mut pcfr: *mut pdev_cfr) {
    if (!(!(pcfr).is_null())) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"NULL pa\0".as_ptr()) as *const u8));
        return;
    }
    (*(pcfr)).is_prevent_suspend = ((0 as i32)) != 0;
    __qdf_wake_lock_create((((&raw mut (*(pcfr)).wake_lock)) as *mut qdf_wake_lock), ((b"wlan_cfr\0".as_ptr()) as *const u8), ((b"cfr_wakelock_init\0".as_ptr()) as *const u8), (((130 as i32)) as u32));
    __qdf_runtime_lock_init((((&raw mut (*(pcfr)).runtime_lock)) as *mut qdf_runtime_lock), ((b"&pcfr->runtime_lock\0".as_ptr()) as *const u8));
}

// source line 142
unsafe extern "C" fn cfr_wakelock_deinit(mut pcfr: *mut pdev_cfr) {
    if (!(!(pcfr).is_null())) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"NULL pa\0".as_ptr()) as *const u8));
        return;
    }
    qdf_runtime_lock_deinit((((&raw mut (*(pcfr)).runtime_lock)) as *mut qdf_runtime_lock));
    __qdf_wake_lock_destroy((((&raw mut (*(pcfr)).wake_lock)) as *mut qdf_wake_lock), ((b"cfr_wakelock_deinit\0".as_ptr()) as *const u8), (((150 as i32)) as u32));
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_psoc_obj_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut cfr_sc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    cfr_sc = ((__qdf_mem_malloc((16u64), ((b"wlan_cfr_psoc_obj_create_handler\0".as_ptr()) as *const u8), (((167 as i32)) as u32))) as *mut psoc_cfr);
    if (!(!(cfr_sc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate cfr_ctx object\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_psoc_obj_create_handler\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(cfr_sc)).psoc_obj = psoc;
    wlan_objmgr_psoc_component_obj_attach(psoc, (((30 as i32)) as u32), ((cfr_sc) as *mut core::ffi::c_void), (0 as u32));
    return (0 as u32);
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_psoc_obj_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut cfr_sc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    cfr_sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((30 as i32)) as u32))) as *mut psoc_cfr);
    if !(cfr_sc).is_null() {
        wlan_objmgr_psoc_component_obj_detach(psoc, (((30 as i32)) as u32), ((cfr_sc) as *mut core::ffi::c_void));
        __qdf_mem_free(((cfr_sc) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 288
unsafe extern "C" fn wlan_cfr_get_aoa_caps(mut pa: *mut pdev_cfr) -> u32 {
    return (0 as u32);
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_pdev_obj_create_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut idx: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_cfr_is_ini_disabled(pdev) {
        wlan_pdev_nif_feat_ext_cap_clear(pdev, (((1 as i32)) as u32));
        return (((11 as i32)) as u32);
    }
    wlan_pdev_nif_feat_ext_cap_set(pdev, (((1 as i32)) as u32));
    pa = ((__qdf_mem_malloc((2968u64), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8), (((313 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pa).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate pdev_cfr object\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(pa)).pdev_obj = pdev;
    (*(pa)).lut_num = wlan_cfr_get_dbr_num_entries(pdev);
    if (!(((*(pa)).lut_num) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lut num is 0\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pa) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    (*(pa)).lut = ((__qdf_mem_malloc((((((*(pa)).lut_num) as u64)).wrapping_mul((8u64))), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8), (((326 as i32)) as u32))) as *mut *mut look_up_table);
    if (!(!((*(pa)).lut).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate lut, lut num %d\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8), (*(pa)).lut_num);
        __qdf_mem_free(((pa) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((*(pa)).lut_num))) { break '__kf_loop_1; }
            (*((*(pa)).lut).wrapping_offset((idx) as isize)) = ((__qdf_mem_malloc((232u64), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8), (((334 as i32)) as u32))) as *mut look_up_table);
        }
    }
    status = wlan_cfr_get_aoa_caps(pa);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get aoa caps\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_obj_create_handler\0".as_ptr()) as *const u8));
        {
            idx = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((*(pa)).lut_num))) { break '__kf_loop_2; }
                __qdf_mem_free((((*((*(pa)).lut).wrapping_offset((idx) as isize))) as *mut core::ffi::c_void));
            }
        }
        __qdf_mem_free(((pa) as *mut core::ffi::c_void));
        return status;
    }
    cfr_wakelock_init(pa);
    wlan_objmgr_pdev_component_obj_attach(pdev, (((30 as i32)) as u32), ((pa) as *mut core::ffi::c_void), (0 as u32));
    return (0 as u32);
}

// source line 369
#[inline(always)]
unsafe extern "C" fn wlan_cfr_cleanup_enhanced_aoa(mut pa: *mut pdev_cfr) {
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_pdev_obj_destroy_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut idx: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if !(pa).is_null() {
        cfr_wakelock_deinit(pa);
        wlan_objmgr_pdev_component_obj_detach(pdev, (((30 as i32)) as u32), ((pa) as *mut core::ffi::c_void));
        if !((*(pa)).lut).is_null() {
            {
                idx = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((idx) < ((*(pa)).lut_num))) { break '__kf_loop_1; }
                    __qdf_mem_free((((*((*(pa)).lut).wrapping_offset((idx) as isize))) as *mut core::ffi::c_void));
                }
            }
            __qdf_mem_free((((*(pa)).lut) as *mut core::ffi::c_void));
        }
        wlan_cfr_cleanup_enhanced_aoa(pa);
        __qdf_mem_free(((pa) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_peer_obj_create_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pe: *mut peer_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER is NULL\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_peer_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = wlan_peer_get_vdev(peer);
    if !(vdev).is_null() {
        pdev = wlan_vdev_get_pdev(vdev);
    }
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_peer_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_cfr_is_feature_disabled(pdev) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"cfr is disabled\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    pe = ((__qdf_mem_malloc((24u64), ((b"wlan_cfr_peer_obj_create_handler\0".as_ptr()) as *const u8), (((434 as i32)) as u32))) as *mut peer_cfr);
    if (!(!(pe).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate peer_cfr object\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_peer_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pe)).peer_obj = peer;
    wlan_objmgr_peer_component_obj_attach(peer, (((30 as i32)) as u32), ((pe) as *mut core::ffi::c_void), (0 as u32));
    return (0 as u32);
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_peer_obj_destroy_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pe: *mut peer_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER is NULL\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = wlan_peer_get_vdev(peer);
    if !(vdev).is_null() {
        pdev = wlan_vdev_get_pdev(vdev);
    }
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"wlan_cfr_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if !(pdev).is_null() {
        pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    }
    pe = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((30 as i32)) as u32))) as *mut peer_cfr);
    if ((!(pa).is_null()) && (!(pe).is_null())) {
        if ((((*(pe)).period) != 0) && (((((*(pe)).request) as i32)) != 0)) {
            { let __lp = ((&raw mut (*(pa)).cfr_current_sta_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    if !(pe).is_null() {
        wlan_objmgr_peer_component_obj_detach(peer, (((30 as i32)) as u32), ((pe) as *mut core::ffi::c_void));
        __qdf_mem_free(((pe) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_streamfs_remove(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"cfr_streamfs_remove\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if !(pa).is_null() {
        if !((*(pa)).chan_ptr).is_null() {
            qdf_streamfs_close((*(pa)).chan_ptr);
            (*(pa)).chan_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rchan);
        }
        if !((*(pa)).dir_ptr).is_null() {
            qdf_streamfs_remove_dir_recursive((*(pa)).dir_ptr);
            (*(pa)).dir_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        }
    } else {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_streamfs_write(mut pa: *mut pdev_cfr, mut write_data: *const core::ffi::c_void, mut write_len: u64) -> u32 {
    if !((*(pa)).chan_ptr).is_null() {
        qdf_streamfs_write((*(pa)).chan_ptr, write_data, write_len);
    } else {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_streamfs_flush(mut pa: *mut pdev_cfr) -> u32 {
    if !((*(pa)).chan_ptr).is_null() {
        qdf_streamfs_flush((*(pa)).chan_ptr);
    } else {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_stop_indication(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pa).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_cfr is NULL\n\0".as_ptr()) as *const u8), ((b"cfr_stop_indication\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(pa)).nl_cb).cfr_nl_cb).is_some() {
        return (0 as u32);
    }
    status = cfr_streamfs_write(pa, ((b"CFR-CAPTURE-STOPPED\0".as_ptr()) as *const core::ffi::c_void), (20u64));
    status = cfr_streamfs_flush(pa);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"stop indication done\0".as_ptr()) as *const u8));
    return status;
}

// source line 665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_prevent_suspend(mut pcfr: *mut pdev_cfr) -> u32 {
    if (!(!(pcfr).is_null())) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"NULL pcfr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (*(pcfr)).is_prevent_suspend {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"acquired wake lock\0".as_ptr()) as *const u8));
        return (((3 as i32)) as u32);
    }
    qdf_wake_lock_acquire((((&raw mut (*(pcfr)).wake_lock)) as *mut qdf_wake_lock), (((26 as i32)) as u32));
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(pcfr)).runtime_lock)) as *mut qdf_runtime_lock));
    (*(pcfr)).is_prevent_suspend = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_allow_suspend(mut pcfr: *mut pdev_cfr) -> u32 {
    if (!(!(pcfr).is_null())) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"NULL pcfr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((*(pcfr)).is_prevent_suspend)) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"wake lock not acquired\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_wake_lock_release((((&raw mut (*(pcfr)).wake_lock)) as *mut qdf_wake_lock), (((26 as i32)) as u32));
    qdf_runtime_pm_allow_suspend((((&raw mut (*(pcfr)).runtime_lock)) as *mut qdf_runtime_lock));
    (*(pcfr)).is_prevent_suspend = ((0 as i32)) != 0;
    return (0 as u32);
}

