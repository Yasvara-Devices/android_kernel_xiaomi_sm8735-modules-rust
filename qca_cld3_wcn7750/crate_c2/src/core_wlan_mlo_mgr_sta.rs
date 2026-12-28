// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_sta
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_sta.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mlo_is_mld_sta: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mlo_is_mld_sta ; .previous");

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_allocate_and_copy_ies(mut target: *mut wlan_cm_connect_req, mut source: *mut wlan_cm_connect_req) {
    ((*(target)).assoc_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(target)).scan_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (((*(target)).crypto).wep_keys).key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (((*(target)).crypto).wep_keys).seq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (((*(target)).crypto).wep_keys).key_len = (0 as u8);
    (((*(target)).crypto).wep_keys).seq_len = (0 as u8);
    if !(((*(source)).scan_ie).ptr).is_null() {
        ((*(target)).scan_ie).ptr = ((__qdf_mem_malloc(((((*(source)).scan_ie).len) as u64), ((b"mlo_allocate_and_copy_ies\0".as_ptr()) as *const u8), (((60 as i32)) as u32))) as *mut u8);
        if (!(!(((*(target)).scan_ie).ptr).is_null())) {
            ((*(target)).scan_ie).len = (0 as u32);
        } else {
            qdf_mem_copy(((((*(target)).scan_ie).ptr) as *mut core::ffi::c_void), ((((*(source)).scan_ie).ptr) as *const core::ffi::c_void), ((*(source)).scan_ie).len);
        }
    }
    if !(((*(source)).assoc_ie).ptr).is_null() {
        ((*(target)).assoc_ie).ptr = ((__qdf_mem_malloc(((((*(source)).assoc_ie).len) as u64), ((b"mlo_allocate_and_copy_ies\0".as_ptr()) as *const u8), (((69 as i32)) as u32))) as *mut u8);
        if (!(!(((*(target)).assoc_ie).ptr).is_null())) {
            ((*(target)).assoc_ie).len = (0 as u32);
        } else {
            qdf_mem_copy(((((*(target)).assoc_ie).ptr) as *mut core::ffi::c_void), ((((*(source)).assoc_ie).ptr) as *const core::ffi::c_void), ((*(source)).assoc_ie).len);
        }
    }
}

// source line 85
#[inline(always)]
unsafe extern "C" fn mlo_get_tdls_link_vdev(mut mlo_dev_ctx: *mut wlan_mlo_dev_context) -> *mut wlan_objmgr_vdev {
    let mut i: u8 = (0 as u8);
    if (!(!(mlo_dev_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if wlan_vdev_mlme_is_tdls_vdev((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) {
                return (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_tdls_link_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return mlo_get_tdls_link_vdev(mlo_dev_ctx);
}

// source line 121
#[inline(always)]
unsafe extern "C" fn mlo_get_assoc_link_vdev(mut mlo_dev_ctx: *mut wlan_mlo_dev_context) -> *mut wlan_objmgr_vdev {
    let mut i: u8 = (0 as u8);
    if (!(!(mlo_dev_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((wlan_vdev_mlme_is_mlo_vdev((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_link_vdev((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))))) {
                return (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_assoc_link_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return mlo_get_assoc_link_vdev(mlo_dev_ctx);
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlo_get_assoc_link_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev {
    return wlan_mlo_get_assoc_link_vdev(vdev);
}

// source line 164
#[inline(always)]
unsafe extern "C" fn mlo_is_mld_disconnected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut i: u8 = (0 as u8);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (!(wlan_cm_is_vdev_disconnected((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_mld_connecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut i: u8 = (0 as u8);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if wlan_cm_is_vdev_connecting((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_ml_connection_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    let mut val: bool = false;
    '__lbl_end: {
        i = (0 as u8);
        val = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"mlo_is_ml_connection_in_progress\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
            break '__lbl_end;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                if __qdf_test_bit(((i) as u32), (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).wlan_connected_links)) as *mut u64)) {
                    if (!(wlan_cm_is_vdev_connected((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))) {
                        val = ((1 as i32)) != 0;
                        break '__lbl_end;
                    }
                }
            }
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return val;
    false
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlo_is_mld_disconnected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return mlo_is_mld_disconnected(vdev);
}

// source line 251
unsafe extern "C" fn mlo_send_link_disconnect(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut i: u8 = (0 as u8);
    let mut link_source: u32 = source;
    let mut assoc_vdev: *mut wlan_objmgr_vdev = mlo_get_assoc_link_vdev((*(vdev)).mlo_dev_ctx);
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = (0 as u16);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_send_link_disconnect\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((!(!(assoc_vdev).is_null()))) && ((((mlo_mgr_is_link_switch_supported(vdev)) as i32)) != 0)) {
        if (!(wlan_mlo_mgr_is_link_switch_on_assoc_vdev(vdev))) {
            return (((16 as i32)) as u32);
        }
        assoc_vdev = wlan_mlo_mgr_link_switch_get_assoc_vdev(vdev);
        mlo_release_vdev_ref(assoc_vdev);
    }
    if ((source) != ((((5 as i32)) as u32))) {
        link_source = (((13 as i32)) as u32);
    }
    mlo_sta_get_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) != (assoc_vdev))) && ((((((((__qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64))) as i32)) != 0) || ((((((wlan_cm_is_vdev_connected((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((!((wlan_peer_is_mlo(wlan_vdev_get_bsspeer((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))) != 0))))))) || ((((wlan_cm_is_vdev_idle_due_to_link_switch((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0)))) {
                wlan_cm_disconnect((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), link_source, reason_code, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
            }
            mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
    if !(assoc_vdev).is_null() {
        wlan_cm_disconnect(assoc_vdev, source, reason_code, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    }
    return (0 as u32);
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_free_copied_conn_req(mut sta_ctx: *mut wlan_mlo_sta) {
    if !(sta_ctx).is_null() {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        copied_conn_req_lock_acquire(sta_ctx);
        if !((*(sta_ctx)).copied_conn_req).is_null() {
            wlan_cm_free_connect_req((*(sta_ctx)).copied_conn_req);
            (*(sta_ctx)).copied_conn_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
        }
        copied_conn_req_lock_release(sta_ctx);
    }
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_mld_vdevs_active(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut i: u8 = (0 as u8);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if __qdf_test_bit(((i) as u32), (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).wlan_connected_links)) as *mut u64)) {
                if ((wlan_vdev_mlme_is_active((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) != ((0 as u32))) {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_set_all_vdevs_connect_req_bmap(mut vdev: *mut wlan_objmgr_vdev) {
    let mut idx: u8 = 0 as u8;
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return;
    }
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            __qdf_set_bit(((idx) as u32), (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).wlan_connect_req_links)) as *mut u64));
        }
    }
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_mld_connected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut i: u8 = (0 as u8);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if __qdf_test_bit(((i) as u32), (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).wlan_connected_links)) as *mut u64)) {
                if (!(wlan_cm_is_vdev_connected((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))) {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_get_per_link_chan_info(mut vdev: *mut wlan_objmgr_vdev, mut link_id: i32, mut chan_info: *mut wlan_channel) -> i32 {
    let mut ml_link_info: *mut mlo_link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, link_id);
    if (!(!(ml_link_info).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"ml_link_info null for link_id: %d\0".as_ptr()) as *const u8), link_id);
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy(((chan_info) as *mut core::ffi::c_void), (((*(ml_link_info)).link_chan_info) as *const core::ffi::c_void), (((40u64)) as u32));
    return (0 as i32);
}

// source line 395
unsafe extern "C" fn mlo_validate_connect_req(mut vdev: *mut wlan_objmgr_vdev, mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut req: *mut wlan_cm_connect_req) -> u32 {
    return (0 as u32);
}

// source line 404
unsafe extern "C" fn mlo_validate_disconn_req(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr) -> u32 {
    return (0 as u32);
}

// source line 412
unsafe extern "C" fn mlo_validate_mlo_cap(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return (0 as u32);
}

// source line 418
#[inline(always)]
unsafe extern "C" fn mlo_mld_clear_mlo_cap(mut vdev: *mut wlan_objmgr_vdev) {
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_set_cu_bpcc(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut bpcc: u8) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut idx: u8 = 0 as u8;
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"ML dev ctx is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((link_id) as i32)) >= ((255 as i32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Invalid link_id %d\0".as_ptr()) as *const u8), ((link_id) as i32));
        return (((4 as i32)) as u32);
    }
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((((*(link_info).wrapping_offset((idx) as isize))).link_id) as i32)) == (((link_id) as i32))) {
                ((*(link_info).wrapping_offset((idx) as isize))).bpcc = bpcc;
                return (0 as u32);
            }
        }
    }
    return (((4 as i32)) as u32);
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_cu_bpcc(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut bpcc: *mut u8) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut idx: u8 = 0 as u8;
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"ML dev ctx is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((link_id) as i32)) >= ((255 as i32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Invalid link_id %d\0".as_ptr()) as *const u8), ((link_id) as i32));
        return (((4 as i32)) as u32);
    }
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((((*(link_info).wrapping_offset((idx) as isize))).link_id) as i32)) == (((link_id) as i32))) {
                (*(bpcc)) = ((*(link_info).wrapping_offset((idx) as isize))).bpcc;
                return (0 as u32);
            }
        }
    }
    return (((4 as i32)) as u32);
}

// source line 726
unsafe extern "C" fn mlo_clear_sta_key_mgmt(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (!(!(vdev).is_null())) {
        return;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        return;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return;
    }
    qdf_mem_zero((((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)) as *mut core::ffi::c_void), (((6u64)) as u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"clear sta_key_mgmt\0".as_ptr()) as *const u8));
}

// source line 753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_connect(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut status: u32 = (0 as u32);
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if !(mlo_dev_ctx).is_null() {
        sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    }
    if !(sta_ctx).is_null() {
        status = mlo_validate_mlo_cap(vdev);
        if (((0 as u32)) != (status)) {
            return wlan_cm_start_connect(vdev, req);
        }
        mlo_dev_lock_acquire(mlo_dev_ctx);
        status = mlo_validate_connect_req(vdev, mlo_dev_ctx, req);
        copied_conn_req_lock_acquire(sta_ctx);
        if (!(!((*(sta_ctx)).copied_conn_req).is_null())) {
            (*(sta_ctx)).copied_conn_req = ((__qdf_mem_malloc((992u64), ((b"mlo_connect\0".as_ptr()) as *const u8), (((773 as i32)) as u32))) as *mut wlan_cm_connect_req);
        } else {
            wlan_cm_free_connect_req_param((*(sta_ctx)).copied_conn_req);
        }
        if !((*(sta_ctx)).copied_conn_req).is_null() {
            qdf_mem_copy((((*(sta_ctx)).copied_conn_req) as *mut core::ffi::c_void), ((req) as *const core::ffi::c_void), (((992u64)) as u32));
            mlo_allocate_and_copy_ies((*(sta_ctx)).copied_conn_req, req);
            copied_conn_req_lock_release(sta_ctx);
        } else {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate orig connect req\0".as_ptr()) as *const u8), ((b"mlo_connect\0".as_ptr()) as *const u8));
            copied_conn_req_lock_release(sta_ctx);
            mlo_dev_lock_release(mlo_dev_ctx);
            return (((2 as i32)) as u32);
        }
        if (((0 as u32)) == (status)) {
            mlo_clear_connected_links_bmap(vdev);
            mlo_clear_sta_key_mgmt(vdev);
            mlo_dev_lock_release(mlo_dev_ctx);
            status = wlan_cm_start_connect(vdev, req);
            if (((0 as u32)) != (status)) {
                mlo_mld_clear_mlo_cap(vdev);
            }
            return status;
        }
        mlo_dev_lock_release(mlo_dev_ctx);
        return status;
    }
    return wlan_cm_start_connect(vdev, req);
}

// source line 811
#[inline(always)]
unsafe extern "C" fn mlo_update_connect_req_chan_info(mut req: *mut wlan_cm_connect_req) {
    (*(req)).chan_freq = (0 as u32);
    (*(req)).chan_freq_hint = (0 as u32);
}

// source line 830
unsafe extern "C" fn mlo_prepare_and_send_connect(mut vdev: *mut wlan_objmgr_vdev, mut ml_parnter_info: mlo_partner_info, mut link_info: mlo_link_info, mut ssid: wlan_ssid, mut mld_addr: *mut qdf_mac_addr) {
    let mut req: wlan_cm_connect_req = { let mut __init: wlan_cm_connect_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML dev ctx is NULL\0".as_ptr()) as *const u8), ((b"mlo_prepare_and_send_connect\0".as_ptr()) as *const u8));
        return;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Partner link connect mac:%pM bssid:%pM vdev_id:%d\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_macaddr(vdev), (((&raw mut ((link_info).link_addr).bytes)) as *mut u8), ((wlan_vdev_get_id(vdev)) as i32));
    if !((*(sta_ctx)).copied_conn_req).is_null() {
        qdf_mem_copy((((((&raw mut (req))) as *mut wlan_cm_connect_req)) as *mut core::ffi::c_void), (((*(sta_ctx)).copied_conn_req) as *const core::ffi::c_void), (((992u64)) as u32));
    } else {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid copied_conn_req\0".as_ptr()) as *const u8), ((b"mlo_prepare_and_send_connect\0".as_ptr()) as *const u8));
    }
    mlo_update_connect_req_chan_info((((&raw mut (req))) as *mut wlan_cm_connect_req));
    qdf_copy_macaddr((((&raw mut (req).bssid)) as *mut qdf_mac_addr), (((((&raw mut (link_info).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_copy_macaddr((((&raw mut (req).bssid_hint)) as *mut qdf_mac_addr), (((((&raw mut (link_info).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_mem_copy((((((&raw mut (req).ml_parnter_info)) as *mut mlo_partner_info)) as *mut core::ffi::c_void), (((((&raw mut (ml_parnter_info))) as *mut mlo_partner_info)) as *const core::ffi::c_void), (((176u64)) as u32));
    (req).vdev_id = wlan_vdev_get_id(vdev);
    ((req).ssid).length = (ssid).length;
    (req).chan_freq = (((link_info).chan_freq) as u32);
    (req).link_id = (link_info).link_id;
    qdf_mem_copy((((((&raw mut ((req).ssid).ssid)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut (ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), (((ssid).length) as u32));
    if !(mld_addr).is_null() {
        qdf_copy_macaddr((((&raw mut (req).mld_addr)) as *mut qdf_mac_addr), ((mld_addr) as *const qdf_mac_addr));
    }
    if !((*(sta_ctx)).copied_conn_req).is_null() {
        mlo_allocate_and_copy_ies((((&raw mut (req))) as *mut wlan_cm_connect_req), (*(sta_ctx)).copied_conn_req);
    }
    if (!(!(((req).assoc_ie).ptr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate assoc IEs\0".as_ptr()) as *const u8), ((b"mlo_prepare_and_send_connect\0".as_ptr()) as *const u8));
    }
    if (!(!(((req).scan_ie).ptr).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate scan IEs\0".as_ptr()) as *const u8), ((b"mlo_prepare_and_send_connect\0".as_ptr()) as *const u8));
    }
    ((req).crypto).auth_type = (0 as u32);
    wlan_cm_start_connect(vdev, (((&raw mut (req))) as *mut wlan_cm_connect_req));
    wlan_cm_free_connect_req_param((((&raw mut (req))) as *mut wlan_cm_connect_req));
}

// source line 902
unsafe extern "C" fn mlo_mgr_find_valid_partner_link_info_idx(mut ml_parnter_info: *mut mlo_partner_info) -> u8 {
    let mut i: u8 = 0 as u8;
    if (!(!(ml_parnter_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml partner info is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_find_valid_partner_link_info_idx\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u8);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ml_parnter_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_status_code) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"valid idx %d\0".as_ptr()) as *const u8), ((i) as i32));
                return i;
            }
        }
    }
    return (((2 as i32)) as u8);
}

// source line 930
unsafe extern "C" fn mlo_mgr_find_valid_partner_link_info(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut ml_parnter_info: *mut mlo_partner_info) -> *mut mlo_link_info {
    let mut i: u8 = 0 as u8;
    if (((!(!(ml_parnter_info).is_null()))) || ((!(!(mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml partner info or mlo dev ctx is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_find_valid_partner_link_info\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ml_parnter_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_status_code) != 0)) {
                return mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx, ((((*((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
}

// source line 961
unsafe extern "C" fn mlo_mgr_is_link_rejected(mut vdev: *mut wlan_objmgr_vdev, mut partner_link_id: u8, mut ml_partner_info: *mut mlo_partner_info, mut valid_link_idx: *mut u8) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut vdev_id: u8 = 0 as u8;
    let mut link_vdev_id: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut new_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_is_link_rejected\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(!(ml_partner_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml partner info is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_is_link_rejected\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml dev ctx is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_is_link_rejected\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    link_info = mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx, ((partner_link_id) as i32));
    if (!(!(link_info).is_null())) {
        return ((0 as i32)) != 0;
    }
    link_vdev_id = (*(link_info)).vdev_id;
    if ((((*(link_info)).link_status_code) != 0) && (((((link_vdev_id) as i32)) != ((255 as i32))))) {
        new_link_info = mlo_mgr_find_valid_partner_link_info(mlo_dev_ctx, ml_partner_info);
        if !(new_link_info).is_null() {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Rejected link id %d vdev id %d Accepted link id %d vdev id %d\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), ((vdev_id) as i32), (((*(new_link_info)).link_id) as i32), (((*(new_link_info)).vdev_id) as i32));
            mlo_mgr_link_rejection_handler(vdev, link_info, new_link_info, ((1 as i32)) != 0);
            (*(valid_link_idx)) = mlo_mgr_find_valid_partner_link_info_idx(ml_partner_info);
        }
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1022
unsafe extern "C" fn mlo_send_link_connect(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp) {
    let mut i: u8 = 0 as u8;
    let mut partner_idx: u8 = (0 as u8);
    let mut ssid: wlan_ssid = { let mut __init: wlan_ssid = core::mem::zeroed();
__init.length = (0 as u8);
__init };
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = (0 as u16);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut ml_parnter_info: *mut mlo_partner_info = (((&raw mut (*(resp)).ml_parnter_info)) as *mut mlo_partner_info);
    let mut valid_idx: u8 = (((2 as i32)) as u8);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Sending link connect on partner interface\0".as_ptr()) as *const u8));
    wlan_vdev_mlme_get_ssid(vdev, (((&raw mut (ssid).ssid)) as *mut u8), (((&raw mut (ssid).length)) as *mut u8));
    if (!(((*(ml_parnter_info)).num_partner_links) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No partner info in connect resp\0".as_ptr()) as *const u8), ((b"mlo_send_link_connect\0".as_ptr()) as *const u8));
        return;
    }
    if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
        mlo_mgr_find_and_clear_rejected_links(vdev, (((15 as i32)) as u8), ml_parnter_info);
        return;
    }
    copied_conn_req_lock_acquire((*(mlo_dev_ctx)).sta_ctx);
    if (!(!((*((*(mlo_dev_ctx)).sta_ctx)).copied_conn_req).is_null())) {
        (*((*(mlo_dev_ctx)).sta_ctx)).copied_conn_req = ((__qdf_mem_malloc((992u64), ((b"mlo_send_link_connect\0".as_ptr()) as *const u8), (((1053 as i32)) as u32))) as *mut wlan_cm_connect_req);
        if !((*((*(mlo_dev_ctx)).sta_ctx)).copied_conn_req).is_null() {
            wlan_cm_get_active_connect_req_param(vdev, (*((*(mlo_dev_ctx)).sta_ctx)).copied_conn_req);
        }
    }
    copied_conn_req_lock_release((*(mlo_dev_ctx)).sta_ctx);
    mlo_sta_get_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) == (vdev)) {
                mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                continue '__kf_loop_1;
            }
            if mlo_mgr_is_link_rejected((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), ((*((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((partner_idx) as isize))).link_id, ml_parnter_info, (((&raw mut (valid_idx))) as *mut u8)) {
                if ((((valid_idx) as i32)) == ((2 as i32))) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"Valid link not found\0".as_ptr()) as *const u8));
                    mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                    continue '__kf_loop_1;
                }
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Valid idx %d\0".as_ptr()) as *const u8), ((valid_idx) as i32));
                partner_idx = valid_idx;
            }
            wlan_vdev_mlme_set_mlo_vdev((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            wlan_vdev_mlme_set_mlo_link_vdev((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            wlan_vdev_set_link_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), ((*((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((partner_idx) as isize))).link_id);
            ((*((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((partner_idx) as isize))).vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            wlan_crypto_free_vdev_key((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            mlo_prepare_and_send_connect((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (*(ml_parnter_info)), (*((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((partner_idx) as isize)), ssid, (((&raw mut (*(resp)).mld_addr)) as *mut qdf_mac_addr));
            mlo_update_connected_links((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((1 as i32)) as u8));
            { let __old = partner_idx; let __nv = (__old).wrapping_add(1); partner_idx = __nv; __old };
            mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 1153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_update_connected_links_bmap(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut ml_parnter_info: mlo_partner_info) {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML dev ctx is NULL\0".as_ptr()) as *const u8), ((b"mlo_update_connected_links_bmap\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((((ml_parnter_info).num_partner_links) as i32)))) { break '__kf_loop_2; }
                    if ((((wlan_vdev_get_link_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) == (((((*((((&raw mut (ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))).link_id) as i32))) {
                        mlo_update_connected_links((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((1 as i32)) as u8));
                    }
                }
            }
        }
    }
}

// source line 1177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_clear_connected_links_bmap(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (!(!(vdev).is_null())) {
        return;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        return;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return;
    }
    qdf_mem_zero((((((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
}

// source line 1197
unsafe extern "C" fn ml_activate_disconnect_req_sched_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (((*(msg)).bodyptr) as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input vdev\0".as_ptr()) as *const u8), ((b"ml_activate_disconnect_req_sched_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlo_disconnect(vdev, (((5 as i32)) as u32), (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return (0 as u32);
}

// source line 1213
unsafe extern "C" fn ml_activate_disconnect_req_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (((*(msg)).bodyptr) as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input vdev\0".as_ptr()) as *const u8), ((b"ml_activate_disconnect_req_flush_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return (0 as u32);
}

// source line 1226
unsafe extern "C" fn ml_activate_pend_disconn_req_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    '__lbl_release_ref: {
        vdev = (((*(msg)).bodyptr) as *mut wlan_objmgr_vdev);
        mlo_dev_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
        sta_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input vdev\0".as_ptr()) as *const u8), ((b"ml_activate_pend_disconn_req_cb\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
        if (((!(!(sta_ctx).is_null()))) || ((!(!((*(sta_ctx)).disconn_req).is_null())))) {
            break '__lbl_release_ref;
        }
        mlo_disconnect_req(vdev, (*((*(sta_ctx)).disconn_req)).source, (*((*(sta_ctx)).disconn_req)).reason_code, (((&raw mut (*((*(sta_ctx)).disconn_req)).bssid)) as *mut qdf_mac_addr), ((0 as i32)) != 0);
        __qdf_mem_free((((*(sta_ctx)).disconn_req) as *mut core::ffi::c_void));
        (*(sta_ctx)).disconn_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_disconnect_req);
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return (0 as u32);
    0 as u32
}

// source line 1255
unsafe extern "C" fn ml_activate_pend_disconn_req_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (((*(msg)).bodyptr) as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null input vdev\0".as_ptr()) as *const u8), ((b"ml_activate_pend_disconn_req_flush_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return (0 as u32);
}

// source line 1271
#[inline(always)]
unsafe extern "C" fn mlo_post_disconnect_msg(mut msg: *mut scheduler_msg) -> u32 {
    return scheduler_post_message_debug((((72 as i32)) as u32), (((21 as i32)) as u32), (((72 as i32)) as u32), msg, (1277 as i32), ((b"mlo_post_disconnect_msg\0".as_ptr()) as *const u8));
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_handle_sta_link_connect_failure(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut ret: u32 = 0 as u32;
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML dev ctx is NULL\0".as_ptr()) as *const u8), ((b"mlo_handle_sta_link_connect_failure\0".as_ptr()) as *const u8));
        return;
    }
    assoc_vdev = mlo_get_assoc_link_vdev(mlo_dev_ctx);
    if (!(!(assoc_vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc Vdev is NULL\0".as_ptr()) as *const u8), ((b"mlo_handle_sta_link_connect_failure\0".as_ptr()) as *const u8));
        return;
    }
    if ((vdev) != (assoc_vdev)) {
        mlo_update_connected_links(vdev, (0 as u8));
        if (((((((*(rsp)).reason) == ((((1 as i32)) as u32)))) || ((((*(rsp)).reason) == ((((11 as i32)) as u32)))))) || ((((*(rsp)).reason) == ((((12 as i32)) as u32))))) {
            ret = wlan_objmgr_vdev_try_get_ref(assoc_vdev, (((90 as i32)) as u32));
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get ref vdev_id %d\0".as_ptr()) as *const u8), ((b"mlo_handle_sta_link_connect_failure\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(assoc_vdev)) as i32));
                return;
            }
            (msg).bodyptr = ((assoc_vdev) as *mut core::ffi::c_void);
            (msg).callback = Some(ml_activate_disconnect_req_sched_cb);
            (msg).flush_callback = Some(ml_activate_disconnect_req_flush_cb);
            ret = mlo_post_disconnect_msg((((&raw mut (msg))) as *mut scheduler_msg));
            if (((0 as u32)) != (ret)) {
                wlan_objmgr_vdev_release_ref(assoc_vdev, (((90 as i32)) as u32));
                return;
            }
        } else {
            mlo_disconnect(vdev, (((5 as i32)) as u32), (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
        }
    }
}

// source line 1343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_handle_pending_disconnect(mut vdev: *mut wlan_objmgr_vdev) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut ret: u32 = wlan_objmgr_vdev_try_get_ref(vdev, (((90 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get ref vdev_id %d\0".as_ptr()) as *const u8), ((b"mlo_handle_pending_disconnect\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    (msg).bodyptr = ((vdev) as *mut core::ffi::c_void);
    (msg).callback = Some(ml_activate_pend_disconn_req_cb);
    (msg).flush_callback = Some(ml_activate_pend_disconn_req_flush_cb);
    ret = mlo_post_disconnect_msg((((&raw mut (msg))) as *mut scheduler_msg));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post scheduler msg\0".as_ptr()) as *const u8), ((b"mlo_handle_pending_disconnect\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        {
            {
            }
        }
        return;
    }
}

// source line 1373
unsafe extern "C" fn mlo_sta_ignore_link_connect_fail(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if wlan_cm_is_vdev_disconnected(vdev) {
        if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
            return ((0 as i32)) != 0;
        } else {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1410
unsafe extern "C" fn mlo_mgr_update_ap_mac(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut ap_link_addr: *mut qdf_mac_addr) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!(ap_link_addr).is_null())))) {
        return;
    }
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr), ((ap_link_addr) as *const qdf_mac_addr));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"update AP link addr link_id: %d, vdev_id:%d, link_addr:%pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
}

// source line 1431
unsafe extern "C" fn mlo_mgr_update_parnter_info(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut ap_link_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut link_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut partner_info: *mut mlo_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_partner_info);
    if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
        return;
    }
    partner_info = (((&raw mut (*(rsp)).ml_parnter_info)) as *mut mlo_partner_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            link_id = ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id;
            ap_link_addr = (((&raw mut ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr);
            mlo_mgr_update_ap_mac(vdev, link_id, ap_link_addr);
        }
    }
}

// source line 1451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_validate_connection_partner_links(mut vdev: *mut wlan_objmgr_vdev, mut partner_info: *mut mlo_partner_info) {
    let mut found: bool = false;
    let mut status: u32 = 0 as u32;
    let mut assoc_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut idx: u8 = 0 as u8;
    let mut idx2: u8 = 0 as u8;
    let mut valid_partner_cnt: u8 = 0 as u8;
    let mut required_partner_cnt: u8 = 0 as u8;
    let mut cur_link: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut partner_link: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut temp_info: mlo_link_info = core::mem::zeroed::<mlo_link_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                valid_partner_cnt = (0 as u8);
                required_partner_cnt = (0 as u8);
                status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (assoc_bssid))) as *mut qdf_mac_addr));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"Failed to get BSSID for VDEV %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((1 as i32)) as isize))) as *mut mlo_link_info);
                idx = (((1 as i32)) as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((idx) as i32)) < ((3 as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                found = ((0 as i32)) != 0;
                { let __old = required_partner_cnt; let __nv = (__old).wrapping_add(1); required_partner_cnt = __nv; __old };
                {
                    idx2 = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx2; let __nv = (__old).wrapping_add(1); idx2 = __nv; __old }; }
                        if !(((((idx2) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
                        cur_link = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((idx2) as isize))) as *mut mlo_link_info);
                        if (((((qdf_is_macaddr_equal((((((&raw mut (*(cur_link)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && ((((((*(cur_link)).link_id) as i32)) == ((((*(link_info)).link_id) as i32))))) {
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_1;
                        }
                    }
                }
                if (!(found)) {
                    qdf_zero_macaddr((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr));
                    qdf_mem_zero((((*(link_info)).link_chan_info) as *mut core::ffi::c_void), (((40u64)) as u32));
                    (*(link_info)).link_id = (((255 as i32)) as u8);
                    (*(link_info)).link_status_flags = (0 as u64);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                { let __old = valid_partner_cnt; let __nv = (__old).wrapping_add(1); valid_partner_cnt = __nv; __old };
                if ((((((idx) as i32)).wrapping_sub((1 as i32)))) == (((idx2) as i32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                temp_info = (*(cur_link));
                partner_link = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((((((idx) as i32)).wrapping_sub((1 as i32)))) as isize))) as *mut mlo_link_info);
                qdf_mem_copy(((cur_link) as *mut core::ffi::c_void), ((partner_link) as *const core::ffi::c_void), (((48u64)) as u32));
                qdf_mem_copy(((partner_link) as *mut core::ffi::c_void), (((((&raw mut (temp_info))) as *mut mlo_link_info)) as *const core::ffi::c_void), (((48u64)) as u32));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_link
            2 => {
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                if ((((((valid_partner_cnt) as i32)) == (((required_partner_cnt) as i32)))) && (((((valid_partner_cnt) as i32)) == ((((*(partner_info)).num_partner_links) as i32))))) {
                    return;
                }
                if (!((required_partner_cnt) != 0)) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                valid_partner_cnt = (0 as u8);
                {
                    idx = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_2; }
                        link_info = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((idx) as isize))) as *mut mlo_link_info);
                        if qdf_is_macaddr_equal((((((&raw mut (assoc_bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                            __qdf_trace_noop((((143 as i32)) as u32), ((b"Remove partner link with same BSSID %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8));
                            qdf_mem_zero(((link_info) as *mut core::ffi::c_void), (((48u64)) as u32));
                            (*(link_info)).link_id = (((255 as i32)) as u8);
                            continue '__kf_loop_2;
                        }
                        partner_link = mlo_mgr_get_ap_link_info(vdev, (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr));
                        if (((!(!(partner_link).is_null()))) || ((((((*(partner_link)).link_id) as i32)) != ((((*(link_info)).link_id) as i32))))) {
                            qdf_mem_zero(((link_info) as *mut core::ffi::c_void), (((48u64)) as u32));
                            (*(link_info)).link_id = (((255 as i32)) as u8);
                            continue '__kf_loop_2;
                        }
                        { let __old = valid_partner_cnt; let __nv = (__old).wrapping_add(1); valid_partner_cnt = __nv; __old };
                    }
                }
                if (((((*(partner_info)).num_partner_links) as i32)) == (((valid_partner_cnt) as i32))) {
                    return;
                }
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Partner links %d, valid links %d required %d\0".as_ptr()) as *const u8), (((*(partner_info)).num_partner_links) as i32), ((valid_partner_cnt) as i32), ((required_partner_cnt) as i32));
                {
                    idx = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_3; }
                        cur_link = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((idx) as isize))) as *mut mlo_link_info);
                        if (((((*(cur_link)).link_id) as i32)) != ((255 as i32))) {
                            continue '__kf_loop_3;
                        }
                        {
                            idx2 = ((((((idx) as i32)).wrapping_add((1 as i32)))) as u8);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = idx2; let __nv = (__old).wrapping_add(1); idx2 = __nv; __old }; }
                                if !(((((idx2) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_4; }
                                partner_link = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((idx2) as isize))) as *mut mlo_link_info);
                                if (((((*(partner_link)).link_id) as i32)) == ((255 as i32))) {
                                    continue '__kf_loop_4;
                                }
                                qdf_mem_copy(((cur_link) as *mut core::ffi::c_void), ((partner_link) as *const core::ffi::c_void), (((48u64)) as u32));
                                qdf_mem_zero(((partner_link) as *mut core::ffi::c_void), (((48u64)) as u32));
                                (*(partner_link)).link_id = (((255 as i32)) as u8);
                            }
                        }
                    }
                }
                (*(partner_info)).num_partner_links = valid_partner_cnt;
                return;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: fail
            5 => {
                qdf_mem_zero(((partner_info) as *mut core::ffi::c_void), (((176u64)) as u32));
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Clearing all partner links\0".as_ptr()) as *const u8));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_link_connect_notify(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if !(mlo_dev_ctx).is_null() {
        sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    } else {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"mlo_dev_ctx is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if ((!(sta_ctx).is_null()) && (!((*(sta_ctx)).disconn_req).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Handle pending disconnect for vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        mlo_handle_pending_disconnect(vdev);
        return;
    }
    if wlan_cm_is_link_switch_connect_resp(rsp) {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Skip for link switch connect request\0".as_ptr()) as *const u8), ((b"mlo_sta_link_connect_notify\0".as_ptr()) as *const u8));
        return;
    }
    if mlo_sta_ignore_link_connect_fail(vdev) {
        return;
    }
    if wlan_cm_is_vdev_disconnected(vdev) {
        mlo_free_copied_conn_req(sta_ctx);
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Vdev: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        if wlan_cm_is_vdev_disconnected(vdev) {
            mlo_handle_sta_link_connect_failure(vdev, rsp);
            return;
        } else {
            if (!(wlan_cm_is_vdev_connected(vdev))) {
                return;
            }
        }
        if (((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev)))) && (!(sta_ctx).is_null())) {
            if !(((*(sta_ctx)).assoc_rsp).ptr).is_null() {
                __qdf_mem_free(((((*(sta_ctx)).assoc_rsp).ptr) as *mut core::ffi::c_void));
                ((*(sta_ctx)).assoc_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            ((*(sta_ctx)).assoc_rsp).len = (((*(rsp)).connect_ies).assoc_rsp).len;
            ((*(sta_ctx)).assoc_rsp).ptr = ((__qdf_mem_malloc((((((*(rsp)).connect_ies).assoc_rsp).len) as u64), ((b"mlo_sta_link_connect_notify\0".as_ptr()) as *const u8), (((1635 as i32)) as u32))) as *mut u8);
            if (!(!(((*(sta_ctx)).assoc_rsp).ptr).is_null())) {
                {
                    {
                    }
                }
                return;
            }
            if !((((*(rsp)).connect_ies).assoc_rsp).ptr).is_null() {
                qdf_mem_copy(((((*(sta_ctx)).assoc_rsp).ptr) as *mut core::ffi::c_void), (((((*(rsp)).connect_ies).assoc_rsp).ptr) as *const core::ffi::c_void), (((*(rsp)).connect_ies).assoc_rsp).len);
            }
            (*(sta_ctx)).ml_partner_info = (*(rsp)).ml_parnter_info;
            mlo_update_connected_links(vdev, (((1 as i32)) as u8));
            mlo_update_connected_links_bmap(mlo_dev_ctx, (*(rsp)).ml_parnter_info);
        }
        mlo_mgr_update_parnter_info(vdev, rsp);
        mlo_send_link_connect(vdev, rsp);
    }
    mlo_clear_connect_req_links_bmap(vdev);
}

// source line 1670
unsafe extern "C" fn mlo_send_link_disconnect_sync(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut sync_vdev: *mut wlan_objmgr_vdev = mlo_get_assoc_link_vdev(mlo_dev_ctx);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null()))) || ((((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) == (sync_vdev)))) {
                continue '__kf_loop_1;
            }
            if (!(!(sync_vdev).is_null())) {
                sync_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                continue '__kf_loop_1;
            }
            wlan_cm_disconnect((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), source, reason_code, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
        }
    }
    if !(sync_vdev).is_null() {
        wlan_cm_disconnect_sync(sync_vdev, source, reason_code);
    }
    return (0 as u32);
}

// source line 1708
unsafe extern "C" fn mlo_disconnect_req(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr, mut validate_req: bool) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut status: u32 = (0 as u32);
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if !(mlo_dev_ctx).is_null() {
        sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    }
    if ((!(mlo_dev_ctx).is_null()) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0)) {
        mlo_dev_lock_acquire(mlo_dev_ctx);
        if ((((!(sta_ctx).is_null()) && (!((*(sta_ctx)).connect_req).is_null()))) && (((source) != ((((9 as i32)) as u32))))) {
            wlan_cm_free_connect_req((*(sta_ctx)).connect_req);
            (*(sta_ctx)).connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
        }
        if validate_req {
            status = mlo_validate_disconn_req(vdev, source, reason_code, bssid);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connect in progress, deferring disconnect\0".as_ptr()) as *const u8), ((b"mlo_disconnect_req\0".as_ptr()) as *const u8));
                mlo_dev_lock_release(mlo_dev_ctx);
                return status;
            }
        }
        mlo_dev_lock_release(mlo_dev_ctx);
        status = mlo_send_link_disconnect(vdev, source, reason_code, bssid);
        if (((0 as u32)) == (status)) {
            mlo_free_copied_conn_req(sta_ctx);
        }
        return status;
    }
    status = wlan_cm_disconnect(vdev, source, reason_code, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    if (((0 as u32)) == (status)) {
        mlo_free_copied_conn_req(sta_ctx);
    }
    return status;
}

// source line 1759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_disconnect(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr) -> u32 {
    return mlo_disconnect_req(vdev, source, reason_code, bssid, ((1 as i32)) != 0);
}

// source line 1775
#[inline(always)]
unsafe extern "C" fn mlo_wait_for_mld_disconnection(mut vdev: *mut wlan_objmgr_vdev) {
}

// source line 1798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sync_disconnect(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut status: u32 = (0 as u32);
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if !(mlo_dev_ctx).is_null() {
        sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    }
    if ((!(mlo_dev_ctx).is_null()) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0)) {
        mlo_dev_lock_acquire(mlo_dev_ctx);
        if ((!(sta_ctx).is_null()) && (!((*(sta_ctx)).connect_req).is_null())) {
            wlan_cm_free_connect_req((*(sta_ctx)).connect_req);
            (*(sta_ctx)).connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
        }
        status = mlo_validate_disconn_req(vdev, source, reason_code, bssid);
        mlo_dev_lock_release(mlo_dev_ctx);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connect in progress, deferring disconnect\0".as_ptr()) as *const u8), ((b"mlo_sync_disconnect\0".as_ptr()) as *const u8));
            return status;
        }
        status = mlo_send_link_disconnect_sync(mlo_dev_ctx, source, reason_code, bssid);
        if (((0 as u32)) == (status)) {
            mlo_free_copied_conn_req(sta_ctx);
            mlo_wait_for_mld_disconnection(vdev);
        }
        return status;
    }
    status = wlan_cm_disconnect_sync(vdev, source, reason_code);
    if (((0 as u32)) == (status)) {
        mlo_free_copied_conn_req(sta_ctx);
    }
    return status;
}

// source line 1855
unsafe extern "C" fn mlo_handle_disconnect_resp(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_discon_rsp) {
    let mut source: u32 = 0 as u32;
    let mut reason_code: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = (0 as u16);
    mlo_sta_get_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if wlan_cm_is_vdev_connected((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) {
                if wlan_vdev_mlme_is_mlo_link_vdev((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) {
                    source = (((*(resp)).req).req).source;
                    reason_code = (((*(resp)).req).req).reason_code;
                    wlan_cm_disconnect((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), source, reason_code, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
                }
            }
            mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 1959
#[inline(always)]
unsafe extern "C" fn mlo_sta_link_handle_pending_connect(mut vdev: *mut wlan_objmgr_vdev) {
}

// source line 2000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_link_disconn_notify(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_discon_rsp) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return;
    }
    if (!(wlan_cm_is_vdev_disconnected(vdev))) {
        return;
    }
    mlo_update_connected_links(vdev, (0 as u8));
    if mlo_is_mld_disconnected(vdev) {
        if !((*(sta_ctx)).connect_req).is_null() {
            assoc_vdev = mlo_get_assoc_link_vdev(mlo_dev_ctx);
            if (!(!(assoc_vdev).is_null())) {
                return;
            }
            mlo_sta_link_handle_pending_connect(assoc_vdev);
        }
    }
    if (!(wlan_cm_is_link_switch_disconnect_resp(resp))) {
        mlo_handle_disconnect_resp(vdev, resp);
    }
}

// source line 2031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_mld_sta(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_chan_freq_by_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut ch_freq: i8 = 0 as i8;
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_error: {
        ch_freq = (0 as i8);
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        scan_filter = ((__qdf_mem_malloc((728u64), ((b"mlo_get_chan_freq_by_bssid\0".as_ptr()) as *const u8), (((2076 as i32)) as u32))) as *mut scan_filter);
        if (!(!(scan_filter).is_null())) {
            return ((ch_freq) as u32);
        }
        (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6u64)) as u32));
        list = wlan_scan_get_result(pdev, scan_filter);
        __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"scan list empty\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        qdf_list_peek_front(list, (((&raw mut (cur_node))) as *mut *mut list_head));
        first_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            ch_freq = ((((*((*(first_node)).entry)).channel).chan_freq) as i8);
        }
    } // label: error
    if !(list).is_null() {
        wlan_scan_purge_results(list);
    }
    return ((ch_freq) as u32);
    0 as u32
}

// source line 2104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_assoc_rsp(mut vdev: *mut wlan_objmgr_vdev, mut assoc_rsp_frame: *mut element_info) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (((((*(sta_ctx)).assoc_rsp).len) != 0) && (!(((*(sta_ctx)).assoc_rsp).ptr).is_null())) {
        (*(assoc_rsp_frame)) = (*(sta_ctx)).assoc_rsp;
        return;
    }
}

// source line 2120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_save_quiet_status(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut link_id: u8, mut quiet_status: bool) -> u32 {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: i32 = 0 as i32;
    let mut find_free_buffer: bool = ((0 as i32)) != 0;
    let mut free_idx: i32 = 0 as i32;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_save_quiet_status\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_save_quiet_status\0".as_ptr()) as *const u8));
        mlo_dev_lock_release(mlo_dev_ctx);
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((i) as isize))).valid_status)) {
                if (!(find_free_buffer)) {
                    free_idx = i;
                    find_free_buffer = ((1 as i32)) != 0;
                }
            } else {
                if ((((link_id) as i32)) == (((((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((i) as isize))).link_id) as i32))) {
                    ((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((i) as isize))).quiet_status = quiet_status;
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"mld mac %pM link id %d quiet status update %d\0".as_ptr()) as *const u8), (((&raw mut ((*(mlo_dev_ctx)).mld_addr).bytes)) as *mut u8), ((link_id) as i32), ((quiet_status) as i32));
                    mlo_dev_lock_release(mlo_dev_ctx);
                    return (0 as u32);
                }
            }
        }
    }
    if (!(find_free_buffer)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no free buffer for link id %d to save quiet_status\0".as_ptr()) as *const u8), ((b"mlo_sta_save_quiet_status\0".as_ptr()) as *const u8), ((link_id) as i32));
        mlo_dev_lock_release(mlo_dev_ctx);
        return (((4 as i32)) as u32);
    }
    ((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((free_idx) as isize))).quiet_status = quiet_status;
    ((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((free_idx) as isize))).link_id = link_id;
    ((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((free_idx) as isize))).valid_status = ((1 as i32)) != 0;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"mld mac %pM link id %d in quiet status %d\0".as_ptr()) as *const u8), (((&raw mut ((*(mlo_dev_ctx)).mld_addr).bytes)) as *mut u8), ((link_id) as i32), ((quiet_status) as i32));
    mlo_dev_lock_release(mlo_dev_ctx);
    return (0 as u32);
}

// source line 2175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_sta_in_quiet_status(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut link_id: u8) -> bool {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: i32 = 0 as i32;
    let mut quiet_status: bool = ((0 as i32)) != 0;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_is_sta_in_quiet_status\0".as_ptr()) as *const u8));
        return quiet_status;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_is_sta_in_quiet_status\0".as_ptr()) as *const u8));
        mlo_dev_lock_release(mlo_dev_ctx);
        return quiet_status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((i) as isize))).valid_status) as i32)) != 0) && (((((link_id) as i32)) == (((((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((i) as isize))).link_id) as i32))))) {
                quiet_status = ((*((((&raw mut (*(sta_ctx)).mlo_quiet_status)) as *mut mlo_sta_quiet_status)).wrapping_offset((i) as isize))).quiet_status;
                break '__kf_loop_1;
            }
        }
    }
    mlo_dev_lock_release(mlo_dev_ctx);
    return quiet_status;
}

// source line 2207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_sta_inactivity_allowed_with_quiet(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id_list: *mut u8, mut num_mlo: u8, mut mlo_idx: *mut u8, mut affected_links: u8, mut affected_list: *mut u8) -> bool {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut allowed: bool = ((0 as i32)) != 0;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_mlo) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((affected_links) as i32)))) { break '__kf_loop_2; }
                    if (((((*(vdev_id_list).wrapping_offset(((*(mlo_idx).wrapping_offset((i) as isize))) as isize))) as i32)) == ((((*(affected_list).wrapping_offset((j) as isize))) as i32))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as i32)) != (((affected_links) as i32))) {
                continue '__kf_loop_1;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(vdev_id_list).wrapping_offset(((*(mlo_idx).wrapping_offset((i) as isize))) as isize)), (((78 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"mlo_is_sta_inactivity_allowed_with_quiet\0".as_ptr()) as *const u8), (((*(vdev_id_list).wrapping_offset(((*(mlo_idx).wrapping_offset((i) as isize))) as isize))) as i32));
                continue '__kf_loop_1;
            }
            allowed = (!(mlo_is_sta_in_quiet_status((*(vdev)).mlo_dev_ctx, wlan_vdev_get_link_id(vdev))));
            wlan_objmgr_vdev_release_ref(vdev, (((78 as i32)) as u32));
            if allowed {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev id %d link id %d is not in quiet, allow partner link to trigger inactivity\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_link_id(vdev)) as i32));
                break '__kf_loop_1;
            }
        }
    }
    return allowed;
}

// source line 2249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_sta_csa_synced(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut link_id: u8) -> bool {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: i32 = 0 as i32;
    let mut sta_csa_synced: bool = ((0 as i32)) != 0;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_is_sta_csa_synced\0".as_ptr()) as *const u8));
        return sta_csa_synced;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_is_sta_csa_synced\0".as_ptr()) as *const u8));
        mlo_dev_lock_release(mlo_dev_ctx);
        return sta_csa_synced;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((((((link_id) as i32)) == (((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).link_id) as i32)))) && ((((((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).valid_csa_param) as i32)) != 0) || ((((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced) as i32)) != 0)))) {
                sta_csa_synced = ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced;
                break '__kf_loop_1;
            }
        }
    }
    mlo_dev_lock_release(mlo_dev_ctx);
    return sta_csa_synced;
}

// source line 2283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_handle_csa_standby_link(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut link_id: u8, mut csa_param: *mut csa_offload_params, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut params: mlo_link_bss_params = { let mut __init: mlo_link_bss_params = core::mem::zeroed();
__init.link_id = (0 as i8);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_tx_ops = (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).mlo_ops)) as *mut wlan_lmac_if_mlo_tx_ops);
    link_info = mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link info null\0".as_ptr()) as *const u8), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((((*(link_info)).vdev_id) as i32)) != ((255 as i32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev id %d link id %d \0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((link_id) as i32));
        return (((29 as i32)) as u32);
    }
    mlo_mgr_update_csa_link_info(pdev, mlo_dev_ctx, csa_param, link_id);
    (params).link_id = (((*(link_info)).link_id) as i8);
    (params).chan = ((__qdf_mem_malloc((40u64), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8), (((2330 as i32)) as u32))) as *mut wlan_channel);
    if (!(!((params).chan).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no mem allocated\0".as_ptr()) as *const u8), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    wlan_vdev_get_bss_peer_mld_mac(vdev, (((((((((&raw mut (params).ap_mld_mac)) as *mut i8)).wrapping_offset(((0 as i32)) as isize))) as *mut i8)) as *mut qdf_mac_addr));
    (*((params).chan)).ch_freq = (*((*(link_info)).link_chan_info)).ch_freq;
    (*((params).chan)).ch_cfreq1 = (*((*(link_info)).link_chan_info)).ch_cfreq1;
    (*((params).chan)).ch_cfreq2 = (*((*(link_info)).link_chan_info)).ch_cfreq2;
    (*((params).chan)).ch_phymode = (*((*(link_info)).link_chan_info)).ch_phymode;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"link id %d chan freq %d cfreq1 %d cfreq2 %d host phymode %d ap mld mac %pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*((*(link_info)).link_chan_info)).ch_freq) as i32), (*((*(link_info)).link_chan_info)).ch_cfreq1, (*((*(link_info)).link_chan_info)).ch_cfreq2, (*((*(link_info)).link_chan_info)).ch_phymode, (((((((&raw mut (params).ap_mld_mac)) as *mut i8)).wrapping_offset(((0 as i32)) as isize))) as *mut i8));
    if (!(((*(mlo_tx_ops)).send_link_set_bss_params_cmd).is_some())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handler is not registered\0".as_ptr()) as *const u8), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8));
        __qdf_mem_free((((params).chan) as *mut core::ffi::c_void));
        return (((29 as i32)) as u32);
    }
    status = (((*(mlo_tx_ops)).send_link_set_bss_params_cmd).unwrap_unchecked())(psoc, (((&raw mut (params))) as *mut mlo_link_bss_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send link set bss request command to FW\0".as_ptr()) as *const u8), ((b"mlo_sta_handle_csa_standby_link\0".as_ptr()) as *const u8));
        __qdf_mem_free((((params).chan) as *mut core::ffi::c_void));
        return (((29 as i32)) as u32);
    }
    __qdf_mem_free((((params).chan) as *mut core::ffi::c_void));
    return status;
}

// source line 2369
unsafe extern "C" fn mlo_sta_handle_link_reconfig_standby_link(mut vdev: *mut wlan_objmgr_vdev, mut reconfig_info: *mut ml_rv_info) {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return;
    }
    if ((!((*(vdev_mlme)).ops).is_null()) && (((*((*(vdev_mlme)).ops)).mlme_vdev_reconfig_notify_standby).is_some())) {
        (((*((*(vdev_mlme)).ops)).mlme_vdev_reconfig_notify_standby).unwrap_unchecked())(vdev_mlme, reconfig_info);
    }
}

// source line 2393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_csa_save_params(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut link_id: u8, mut csa_param: *mut csa_offload_params) -> u32 {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: i32 = 0 as i32;
    let mut find_free_buffer: bool = false;
    let mut free_idx: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        '__lbl_rel_lock: {
            find_free_buffer = ((0 as i32)) != 0;
            status = (0 as u32);
            if (!(!(mlo_dev_ctx).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_csa_save_params\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_done;
            }
            mlo_dev_lock_acquire(mlo_dev_ctx);
            sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
            if (!(!(sta_ctx).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_csa_save_params\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_rel_lock;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
                    if (((!(((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).valid_csa_param))) && ((!(((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced)))) {
                        if (!(find_free_buffer)) {
                            free_idx = i;
                            find_free_buffer = ((1 as i32)) != 0;
                        }
                    } else {
                        if ((((link_id) as i32)) == (((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).link_id) as i32))) {
                            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).csa_param)) as *mut csa_offload_params)) as *mut core::ffi::c_void), ((csa_param) as *const core::ffi::c_void), (((36u64)) as u32));
                            __qdf_trace_noop((((143 as i32)) as u32), ((b"mld mac %pM link id %d update csa\0".as_ptr()) as *const u8), (((&raw mut ((*(mlo_dev_ctx)).mld_addr).bytes)) as *mut u8), ((link_id) as i32));
                            break '__lbl_rel_lock;
                        }
                    }
                }
            }
            if (!(find_free_buffer)) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no free buffer of csa param for link %d in sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_csa_save_params\0".as_ptr()) as *const u8), ((link_id) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_rel_lock;
            }
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((free_idx) as isize))).csa_param)) as *mut csa_offload_params)) as *mut core::ffi::c_void), ((csa_param) as *const core::ffi::c_void), (((36u64)) as u32));
            ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((free_idx) as isize))).link_id = link_id;
            ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((free_idx) as isize))).valid_csa_param = ((1 as i32)) != 0;
            __qdf_trace_noop((((143 as i32)) as u32), ((b"mld mac %pM link id %d RX csa\0".as_ptr()) as *const u8), (((&raw mut ((*(mlo_dev_ctx)).mld_addr).bytes)) as *mut u8), ((link_id) as i32));
        } // label: rel_lock
        mlo_dev_lock_release(mlo_dev_ctx);
    } // label: done
    return status;
    0 as u32
}

// source line 2454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_up_active_notify(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_id: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut find_free_buffer: bool = false;
    let mut free_idx: i32 = 0 as i32;
    let mut csa_param: csa_offload_params = core::mem::zeroed::<csa_offload_params>();
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        '__lbl_rel_lock: {
            find_free_buffer = ((0 as i32)) != 0;
            status = (0 as u32);
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"mlo_sta_up_active_notify\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_done;
            }
            link_id = wlan_vdev_get_link_id(vdev);
            mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
            if (!(!(mlo_dev_ctx).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_up_active_notify\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_done;
            }
            mlo_dev_lock_acquire(mlo_dev_ctx);
            sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
            if (!(!(sta_ctx).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_up_active_notify\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_rel_lock;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
                    if (((!(((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).valid_csa_param))) && ((!(((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced)))) {
                        if (!(find_free_buffer)) {
                            free_idx = i;
                            find_free_buffer = ((1 as i32)) != 0;
                        }
                    } else {
                        if ((((link_id) as i32)) == (((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).link_id) as i32))) {
                            if (((((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).valid_csa_param) as i32)) != 0) && ((!(((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced)))) {
                                __qdf_trace_noop((((143 as i32)) as u32), ((b"mld mac %pM vdev id %d link id %d handle csa\0".as_ptr()) as *const u8), (((&raw mut ((*(mlo_dev_ctx)).mld_addr).bytes)) as *mut u8), ((wlan_vdev_get_id(vdev)) as i32), ((link_id) as i32));
                                csa_param = ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).csa_param;
                                ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced = ((1 as i32)) != 0;
                                mlo_dev_lock_release(mlo_dev_ctx);
                                chan = wlan_vdev_mlme_get_bss_chan(vdev);
                                if ((((((csa_param).csa_chan_freq) != 0) && (!(chan).is_null()))) && ((((csa_param).csa_chan_freq) != ((((*(chan)).ch_freq) as u32))))) {
                                    mlo_mlme_handle_sta_csa_param(vdev, (((&raw mut (csa_param))) as *mut csa_offload_params));
                                }
                                break '__lbl_done;
                            }
                            ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced = ((1 as i32)) != 0;
                            break '__lbl_rel_lock;
                        }
                    }
                }
            }
            if (!(find_free_buffer)) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no free buffer of csa param for link %d in sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_sta_up_active_notify\0".as_ptr()) as *const u8), ((link_id) as i32));
                break '__lbl_rel_lock;
            }
            ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((free_idx) as isize))).mlo_csa_synced = ((1 as i32)) != 0;
            ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((free_idx) as isize))).link_id = link_id;
            __qdf_trace_noop((((143 as i32)) as u32), ((b"mld mac %pM link id %d UP Active\0".as_ptr()) as *const u8), (((&raw mut ((*(mlo_dev_ctx)).mld_addr).bytes)) as *mut u8), ((link_id) as i32));
        } // label: rel_lock
        mlo_dev_lock_release(mlo_dev_ctx);
    } // label: done
    return status;
    0 as u32
}

// source line 2533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_sta_csa_param_handled(mut vdev: *mut wlan_objmgr_vdev, mut csa_param: *mut csa_offload_params) -> bool {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_id: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut handled: bool = false;
    '__lbl_done: {
        '__lbl_rel_lock: {
            handled = ((0 as i32)) != 0;
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"mlo_is_sta_csa_param_handled\0".as_ptr()) as *const u8));
                break '__lbl_done;
            }
            link_id = wlan_vdev_get_link_id(vdev);
            mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
            if (!(!(mlo_dev_ctx).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_is_sta_csa_param_handled\0".as_ptr()) as *const u8));
                break '__lbl_done;
            }
            mlo_dev_lock_acquire(mlo_dev_ctx);
            sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
            if (!(!(sta_ctx).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_is_sta_csa_param_handled\0".as_ptr()) as *const u8));
                break '__lbl_rel_lock;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
                    if ((((((link_id) as i32)) == (((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).link_id) as i32)))) && ((((((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).valid_csa_param) as i32)) != 0) || ((((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).mlo_csa_synced) as i32)) != 0)))) {
                        break '__kf_loop_1;
                    }
                }
            }
            if ((((i) as u64)) >= ((2 as u64))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"mlo csa synced does not happen before csa FW event\0".as_ptr()) as *const u8));
                break '__lbl_rel_lock;
            }
            if (!(((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).csa_offload_event_recvd)) {
                ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).csa_offload_event_recvd = ((1 as i32)) != 0;
                if (((((((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).valid_csa_param) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(sta_ctx)).mlo_csa_param)) as *mut mlo_sta_csa_params)).wrapping_offset((i) as isize))).csa_param)) as *mut csa_offload_params)) as *const core::ffi::c_void), ((csa_param) as *const core::ffi::c_void), (36u64))) != 0)))) {
                    handled = ((1 as i32)) != 0;
                }
            }
        } // label: rel_lock
        mlo_dev_lock_release(mlo_dev_ctx);
    } // label: done
    return handled;
    false
}

// source line 2587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_internal_disconnect_links(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = 0 as u8;
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = (0 as u16);
    if (!(!(vdev).is_null())) {
        return;
    }
    if (((!(wlan_vdev_mlme_is_assoc_sta_vdev(vdev)))) && ((!(wlan_mlo_mgr_is_link_switch_on_assoc_vdev(vdev))))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Not an assoc vdev, so ignore disconnect req\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if !(mlo_dev_ctx).is_null() {
        sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    } else {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_internal_disconnect_links\0".as_ptr()) as *const u8));
        return;
    }
    if !(sta_ctx).is_null() {
        mlo_free_copied_conn_req(sta_ctx);
    } else {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sta_ctx\0".as_ptr()) as *const u8), ((b"mlo_internal_disconnect_links\0".as_ptr()) as *const u8));
        return;
    }
    if !((*(sta_ctx)).connect_req).is_null() {
        wlan_cm_free_connect_req((*(sta_ctx)).connect_req);
        (*(sta_ctx)).connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
    }
    assoc_vdev = mlo_get_assoc_link_vdev(mlo_dev_ctx);
    if (!(!(assoc_vdev).is_null())) {
        assoc_vdev = wlan_mlo_mgr_link_switch_get_assoc_vdev(vdev);
        if (!(!(assoc_vdev).is_null())) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Couldn't get assoc vdev\0".as_ptr()) as *const u8));
            return;
        }
        mlo_release_vdev_ref(assoc_vdev);
    }
    mlo_sta_get_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) != (assoc_vdev))) && ((((((((wlan_cm_is_vdev_connected((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0) || ((((wlan_cm_is_vdev_connecting((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0))) || ((((wlan_cm_is_vdev_idle_due_to_link_switch((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0)))) {
                wlan_cm_disconnect((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((13 as i32)) as u32), (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
            }
            mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 2654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_get_vdev_list(mut vdev: *mut wlan_objmgr_vdev, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(vdev_count)) = (0 as u16);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_sta_get_vdev_list\0".as_ptr()) as *const u8));
        return;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    (*(vdev_count)) = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null() {
                status = wlan_objmgr_vdev_try_get_ref((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((90 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    break '__kf_loop_1;
                }
                (*(wlan_vdev_list).wrapping_offset(((*(vdev_count))) as isize)) = (*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                { let __lp = (vdev_count) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
}

// source line 2687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_vdev_get_reconfig_timer_state(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (((!(!(vdev).is_null()))) || ((!(mlo_is_mld_sta(vdev))))) {
        return ((0 as i32)) != 0;
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev mlme is null\0".as_ptr()) as *const u8), ((b"mlo_sta_vdev_get_reconfig_timer_state\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(vdev_mlme)).ml_reconfig_started;
}

// source line 2703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_stop_reconfig_timer_by_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (((!(!(vdev).is_null()))) || ((!(mlo_is_mld_sta(vdev))))) {
        return;
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev mlme is null\0".as_ptr()) as *const u8), ((b"mlo_sta_stop_reconfig_timer_by_vdev\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(vdev_mlme)).ml_reconfig_started)) {
        return;
    }
    qdf_timer_stop((((&raw mut (*(vdev_mlme)).ml_reconfig_timer)) as *mut __qdf_timer_t));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d reconfig timer active to stop\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    (*(vdev_mlme)).ml_reconfig_started = ((0 as i32)) != 0;
}

// source line 2726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_stop_reconfig_timer(mut vdev: *mut wlan_objmgr_vdev) {
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    '__lbl_release_ref: {
        wlan_vdev_list = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
        vdev_count = (0 as u16);
        if (((!(!(vdev).is_null()))) || ((!(mlo_is_mld_sta(vdev))))) {
            return;
        }
        mlo_get_ml_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
        if (!((vdev_count) != 0)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev num 0 in mld dev\0".as_ptr()) as *const u8), ((b"mlo_sta_stop_reconfig_timer\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null in mld\0".as_ptr()) as *const u8), ((b"mlo_sta_stop_reconfig_timer\0".as_ptr()) as *const u8));
                    break '__lbl_release_ref;
                }
                mlo_sta_stop_reconfig_timer_by_vdev((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            }
        }
    } // label: release_ref
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_2; }
            mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 2755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_defer_set_keys(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut value: bool) {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut link_iter: u8 = 0 as u8;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return;
    }
    sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return;
    }
    if value {
        {
            link_iter = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_iter; let __nv = (__old).wrapping_add(1); link_iter = __nv; __old }; }
                if !(((((link_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
                if (((((((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).keys_saved) as i32)) != 0) && (((((((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).link_id) as i32)) == (((link_id) as i32))))) {
                    return;
                }
            }
        }
        {
            link_iter = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link_iter; let __nv = (__old).wrapping_add(1); link_iter = __nv; __old }; }
                if !(((((link_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_2; }
                if (!(((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).keys_saved)) {
                    ((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).link_id = link_id;
                    ((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).keys_saved = ((1 as i32)) != 0;
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"set key link id %d value %d iter %d\0".as_ptr()) as *const u8), ((link_id) as i32), ((value) as i32), ((link_iter) as i32));
                    return;
                }
            }
        }
    } else {
        {
            link_iter = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = link_iter; let __nv = (__old).wrapping_add(1); link_iter = __nv; __old }; }
                if !(((((link_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_3; }
                if ((((((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).link_id) as i32)) == (((link_id) as i32))) {
                    ((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).keys_saved = ((0 as i32)) != 0;
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"set key link id %d value %d iter %d\0".as_ptr()) as *const u8), ((link_id) as i32), ((value) as i32), ((link_iter) as i32));
                    return;
                }
            }
        }
    }
}

// source line 2798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_set_key_defered(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8) -> bool {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut link_iter: u8 = 0 as u8;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return ((0 as i32)) != 0;
    }
    sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        link_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_iter; let __nv = (__old).wrapping_add(1); link_iter = __nv; __old }; }
            if !(((((link_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).link_id) as i32)) == (((link_id) as i32))) {
                return ((*((((&raw mut (*(sta_ctx)).key_mgmt)) as *mut wlan_mlo_key_mgmt)).wrapping_offset((link_iter) as isize))).keys_saved;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2821
unsafe extern "C" fn mlo_get_bcn_interval_by_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut u8) -> u16 {
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut bcn_int: u16 = 0 as u16;
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_error: {
        bcn_int = (0 as u16);
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        scan_filter = ((__qdf_mem_malloc((728u64), ((b"mlo_get_bcn_interval_by_bssid\0".as_ptr()) as *const u8), (((2830 as i32)) as u32))) as *mut scan_filter);
        if (!(!(scan_filter).is_null())) {
            return bcn_int;
        }
        (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6u64)) as u32));
        list = wlan_scan_get_result(pdev, scan_filter);
        __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"scan list empty\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        qdf_list_peek_front(list, (((&raw mut (cur_node))) as *mut *mut list_head));
        first_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            bcn_int = (*((*(first_node)).entry)).bcn_int;
        }
    } // label: error
    if !(list).is_null() {
        wlan_scan_purge_results(list);
    }
    return bcn_int;
    0 as u16
}

// source line 2887
unsafe extern "C" fn mlo_sta_handle_ptqm_migration(mut removal_vdev: *mut wlan_objmgr_vdev) -> u32 {
    return (0 as u32);
}

// source line 2893
unsafe extern "C" fn mlo_process_link_remove(mut vdev: *mut wlan_objmgr_vdev, mut link_info: *mut ml_rv_partner_link_info) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut bss_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut bcn_int: u16 = (0 as u16);
    let mut tbtt_count: u16 = (0 as u16);
    let mut status: u32 = 0 as u32;
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return;
    }
    bss_peer = wlan_vdev_get_bsspeer(vdev);
    if (!(!(bss_peer).is_null())) {
        return;
    }
    tbtt_count = (*(link_info)).ap_removal_timer;
    bcn_int = mlo_get_bcn_interval_by_bssid(wlan_vdev_get_pdev(vdev), wlan_peer_get_macaddr(bss_peer));
    if (!((bcn_int) != 0)) {
        return;
    }
    if ((!((*(vdev_mlme)).ops).is_null()) && (((*((*(vdev_mlme)).ops)).mlme_vdev_reconfig_notify).is_some())) {
        status = (((*((*(vdev_mlme)).ops)).mlme_vdev_reconfig_notify).unwrap_unchecked())(vdev_mlme, (((&raw mut (tbtt_count))) as *mut u16), bcn_int);
        if (((0 as u32)) != (status)) {
            return;
        }
    }
    if (!((*(vdev_mlme)).ml_reconfig_started)) {
        mlo_sta_handle_ptqm_migration(vdev);
    }
    (*(vdev_mlme)).ml_reconfig_started = ((1 as i32)) != 0;
    qdf_timer_mod((((&raw mut (*(vdev_mlme)).ml_reconfig_timer)) as *mut __qdf_timer_t), { let __a: i32 = ((((((tbtt_count) as i32)).wrapping_mul(((bcn_int) as i32)))).wrapping_mul((1024 as i32))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
}

// source line 2939
#[inline(always)]
unsafe extern "C" fn mlo_process_link_add(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut cache_partner_info: *mut mlo_partner_info, mut partner_info: *mut mlo_partner_info, mut vdev_count: u16) -> u32 {
    return (((4 as i32)) as u32);
}

// source line 2994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_process_ml_reconfig_ie(mut vdev: *mut wlan_objmgr_vdev, mut scan_entry: *mut scan_cache_entry, mut ml_ie: *mut u8, mut ml_ie_len: u64, mut partner_info: *mut mlo_partner_info) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut co_mld_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = 0 as u16;
    let mut idx: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut link_ix: u8 = 0 as u8;
    let mut reconfig_info: ml_rv_info = core::mem::zeroed::<ml_rv_info>();
    let mut ml_partner_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    let mut ml_rv_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_rv_ie_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    '__lbl_err_release_refs: {
        '__lbl_check_ml_rv: {
            psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
            pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
            co_mld_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            wlan_vdev_list = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
            vdev_count = (0 as u16);
            idx = (0 as u8);
            i = (0 as u8);
            link_ix = (0 as u8);
            reconfig_info = { let mut __init: ml_rv_info = core::mem::zeroed();
__init };
            ml_partner_info = { let mut __init: mlo_partner_info = core::mem::zeroed();
__init.num_partner_links = (0 as u8);
__init };
            ml_rv_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            ml_rv_ie_len = (0 as u64);
            status = (0 as u32);
            if (((!(!(vdev).is_null()))) || ((!(mlo_is_mld_sta(vdev))))) {
                return;
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                return;
            }
            psoc = wlan_pdev_get_psoc(pdev);
            if (!(!(psoc).is_null())) {
                return;
            }
            mlo_get_ml_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
            if (!((vdev_count) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Number of VDEVs under MLD is reported as 0\0".as_ptr()) as *const u8));
                return;
            }
            if (((!(!(scan_entry).is_null()))) || ((((0 as u32)) != (util_scan_get_ml_partner_info(scan_entry, (((&raw mut (ml_partner_info))) as *mut mlo_partner_info)))))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Unable to fetch the partner info in scan db\0".as_ptr()) as *const u8));
                break '__lbl_check_ml_rv;
            }
            if (((0 as u32)) == (mlo_process_link_add(psoc, vdev, partner_info, (((&raw mut (ml_partner_info))) as *mut mlo_partner_info), vdev_count))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Issued MLD disconnect for link add\0".as_ptr()) as *const u8), ((b"mlo_process_ml_reconfig_ie\0".as_ptr()) as *const u8));
                break '__lbl_err_release_refs;
            }
        } // label: check_ml_rv
        if ((((vdev_count) as i32)) == ((1 as i32))) {
            break '__lbl_err_release_refs;
        }
        status = util_find_mlie_by_variant(ml_ie, ml_ie_len, (((&raw mut (ml_rv_ie))) as *mut *mut u8), (((&raw mut (ml_rv_ie_len))) as *mut u64), (2 as i32));
        if (((((0 as u32)) != (status))) || ((!(!(ml_rv_ie).is_null())))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"ML IE for reconfig variant not found\0".as_ptr()) as *const u8));
            break '__lbl_err_release_refs;
        }
        status = util_get_rvmlie_persta_link_info(ml_rv_ie, ml_rv_ie_len, (((&raw mut (reconfig_info))) as *mut ml_rv_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get persta link info from ML RV IE\0".as_ptr()) as *const u8), ((b"mlo_process_ml_reconfig_ie\0".as_ptr()) as *const u8));
            break '__lbl_err_release_refs;
        }
        if (!(((reconfig_info).num_links) != 0)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No. of links is 0 in ML reconfig IE\0".as_ptr()) as *const u8), ((b"mlo_process_ml_reconfig_ie\0".as_ptr()) as *const u8));
            break '__lbl_err_release_refs;
        }
        {
            idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
                co_mld_vdev = (*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize));
                if (!(!(co_mld_vdev).is_null())) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV in MLD VDEV list is NULL\0".as_ptr()) as *const u8));
                    break '__lbl_err_release_refs;
                }
                link_ix = wlan_vdev_get_link_id(co_mld_vdev);
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((((reconfig_info).num_links) as i32)))) { break '__kf_loop_2; }
                        if ((((link_ix) as i32)) == (((((*((((&raw mut (reconfig_info).link_info)) as *mut ml_rv_partner_link_info)).wrapping_offset((i) as isize))).link_id) as i32))) {
                            mlo_process_link_remove(co_mld_vdev, (((((((&raw mut (reconfig_info).link_info)) as *mut ml_rv_partner_link_info)).wrapping_offset((i) as isize))) as *mut ml_rv_partner_link_info));
                        }
                    }
                }
            }
        }
        mlo_sta_handle_link_reconfig_standby_link(vdev, (((&raw mut (reconfig_info))) as *mut ml_rv_info));
    } // label: err_release_refs
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_3; }
            mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 3099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_link_state_context(mut psoc: *mut wlan_objmgr_psoc, mut resp_cb: *mut Option<unsafe extern "C" fn(*mut ml_link_state_info_event, *mut core::ffi::c_void)>, mut context: *mut *mut core::ffi::c_void, mut vdev_id: u8) -> u32 {
    let mut mlo_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    mlo_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_get_link_state_context\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    sta_ctx = (*(mlo_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    mlo_dev_lock_acquire(mlo_ctx);
    (*(resp_cb)) = ((*(sta_ctx)).ml_link_state).ml_link_state_resp_cb;
    (*(context)) = ((*(sta_ctx)).ml_link_state).ml_link_state_req_context;
    mlo_dev_lock_release(mlo_ctx);
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return (0 as u32);
}

// source line 3142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_send_vdev_pause(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut session_id: u16, mut vdev_pause_dur: u16) {
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    let mut vdev_pause_info: mlo_vdev_pause = core::mem::zeroed::<mlo_vdev_pause>();
    let mut status: u32 = (((16 as i32)) as u32);
    mlo_tx_ops = (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).mlo_ops)) as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_mlo_send_vdev_pause\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(mlo_tx_ops)).send_vdev_pause).is_some())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_vdev_pause is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_send_vdev_pause\0".as_ptr()) as *const u8));
        return;
    }
    (vdev_pause_info).vdev_id = session_id;
    (vdev_pause_info).vdev_pause_duration = ((vdev_pause_dur) as u32);
    status = (((*(mlo_tx_ops)).send_vdev_pause).unwrap_unchecked())(psoc, (((&raw mut (vdev_pause_info))) as *mut mlo_vdev_pause));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev pause to FW\0".as_ptr()) as *const u8), ((b"wlan_mlo_send_vdev_pause\0".as_ptr()) as *const u8));
    }
}

// source line 3170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_any_link_disconnecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = (0 as u16);
    let mut i: u16 = 0 as u16;
    let mut status: bool = ((0 as i32)) != 0;
    if (!(!(vdev).is_null())) {
        return status;
    }
    mlo_sta_get_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if (((!(status))) && ((((wlan_cm_is_vdev_disconnecting((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                status = ((1 as i32)) != 0;
            }
            mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
    return status;
}

// source line 3190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_set_chan_switch_in_progress(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return (((4 as i32)) as u32);
    }
    (*((*(mlo_dev_ctx)).sta_ctx)).ml_chan_switch_in_progress = val;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Set ml_chan_switch_in_progress: %d vdev %d\0".as_ptr()) as *const u8), ((val) as i32), ((wlan_vdev_get_id(vdev)) as i32));
    return (0 as u32);
}

// source line 3204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_chan_switch_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return ((0 as i32)) != 0;
    }
    return (*((*(mlo_dev_ctx)).sta_ctx)).ml_chan_switch_in_progress;
}

// source line 3215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_sta_reset_requested_emlsr_mode(mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    if (((!(!(ml_dev).is_null()))) || ((!(!((*(ml_dev)).sta_ctx).is_null())))) {
        return (((4 as i32)) as u32);
    }
    (*((*(ml_dev)).sta_ctx)).emlsr_mode_req = (((2 as i32)) as u32);
    return (0 as u32);
}

// source line 3225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_sta_num_links(mut mld_ctx: *mut wlan_mlo_dev_context) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut num_links: u8 = (0 as u8);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            link_info = (((((((&raw mut (*((*(mld_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            if (((((qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_zero((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            { let __old = num_links; let __nv = (__old).wrapping_add(1); num_links = __nv; __old };
        }
    }
    return num_links;
}

