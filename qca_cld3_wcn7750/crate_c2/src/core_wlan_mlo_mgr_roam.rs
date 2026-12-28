// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_roam
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/src/wlan_mlo_mgr_roam.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn mlo_check_connect_req_bmap(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = (0 as u8);
    if (!(!(mlo_dev_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if ((vdev) == ((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) {
                return __qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connect_req_links)) as *mut u64));
            }
        }
    }
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d not found in ml dev ctx list\0".as_ptr()) as *const u8), ((b"mlo_check_connect_req_bmap\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    return ((0 as i32)) != 0;
}

// source line 64
unsafe extern "C" fn mlo_update_for_multi_link_roam(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ml_link_vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ml_link_vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"mlo_update_for_multi_link_roam\0".as_ptr()) as *const u8));
            return;
        }
        if ((((vdev_id) as i32)) == (((ml_link_vdev_id) as i32))) {
            wlan_vdev_mlme_set_mlo_vdev(vdev);
            break '__lbl_end;
        }
        wlan_vdev_mlme_set_mlo_vdev(vdev);
        wlan_vdev_mlme_set_mlo_link_vdev(vdev);
        mlo_update_connect_req_links(vdev, (((1 as i32)) as u8));
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
}

// source line 93
unsafe extern "C" fn mlo_cleanup_link(mut vdev: *mut wlan_objmgr_vdev, mut num_setup_links: u8) {
    if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
        cm_cleanup_mlo_link(vdev);
    } else {
        if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!((num_setup_links) != 0)))) {
            wlan_vdev_mlme_clear_mlo_vdev(vdev);
        }
    }
}

// source line 115
unsafe extern "C" fn mlo_update_vdev_after_roam(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut num_setup_links: u8) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tmp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV:%d is null\0".as_ptr()) as *const u8), ((b"mlo_update_vdev_after_roam\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
            break '__lbl_end;
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                tmp_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                mlo_cleanup_link(tmp_vdev, num_setup_links);
            }
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
}

// source line 147
unsafe extern "C" fn mlo_clear_link_bmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"mlo_clear_link_bmap\0".as_ptr()) as *const u8));
        return;
    }
    mlo_clear_connect_req_links_bmap(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
}

// source line 164
unsafe extern "C" fn mlo_roam_abort_req(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut u8, mut vdev_id: u8) -> u32 {
    let mut sync_ind: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    sync_ind = ((event) as *mut roam_offload_synch_ind);
    if (!(!(sync_ind).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam Sync ind ptr is NULL\0".as_ptr()) as *const u8), ((b"mlo_roam_abort_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_mlo_roam_abort_on_link(psoc, event, (*(sync_ind)).roamed_vdev_id);
    return (0 as u32);
}

// source line 229
unsafe extern "C" fn mlo_roam_update_all_vdev_macaddr(mut psoc: *mut wlan_objmgr_psoc, mut sync_ind: *mut roam_offload_synch_ind) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut old_self_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut new_self_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut self_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u8 = 0 as u8;
    let mut link_vdev_id: u8 = 0 as u8;
    let mut roamed_vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut qdf_mac_addr, *mut qdf_mac_addr) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut qdf_mac_addr, *mut qdf_mac_addr) -> u32>::None);
    let mut g_mlo_ctx: *mut mlo_mgr_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_mgr_context);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                status = (((4 as i32)) as u32);
                g_mlo_ctx = wlan_objmgr_get_mlo_ctx();
                roamed_vdev_id = (*(sync_ind)).roamed_vdev_id;
                i = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                link_vdev_id = ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) as u8);
                if ((((link_vdev_id) as i32)) == ((255 as i32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                new_self_mac = (((&raw mut ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).self_link_addr)) as *mut qdf_mac_addr);
                if (((((qdf_is_macaddr_zero(((new_self_mac) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast(((new_self_mac) as *const qdf_mac_addr))) as i32)) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, link_vdev_id, (((90 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev %d\0".as_ptr()) as *const u8), ((b"mlo_roam_update_all_vdev_macaddr\0".as_ptr()) as *const u8), ((link_vdev_id) as i32));
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((((link_vdev_id) as i32)) == (((roamed_vdev_id) as i32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                self_mac = wlan_vdev_mlme_get_linkaddr(vdev);
                old_self_mac = ((self_mac) as *mut qdf_mac_addr);
                if qdf_is_macaddr_equal(((new_self_mac) as *const qdf_mac_addr), ((old_self_mac) as *const qdf_mac_addr)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                cb = (*((*(g_mlo_ctx)).osif_ops)).mlo_roam_osif_update_mac_addr;
                status = ((cb).unwrap_unchecked())(vdev, old_self_mac, new_self_mac);
                wlan_vdev_mlme_set_linkaddr(vdev, (((&raw mut (*(new_self_mac)).bytes)) as *mut u8));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: rel_ref
            2 => {
                wlan_vdev_mlme_set_macaddr(vdev, (((&raw mut (*(new_self_mac)).bytes)) as *mut u8));
                wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 280
unsafe extern "C" fn mlo_roam_update_vdev_macaddr(mut psoc: *mut wlan_objmgr_psoc, mut sync_ind: *mut roam_offload_synch_ind, mut vdev_id: u8, mut is_non_ml_connection: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mld_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    if is_non_ml_connection {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"mlo_roam_update_vdev_macaddr\0".as_ptr()) as *const u8));
            return;
        }
        mld_mac = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
        if (!(qdf_is_macaddr_zero(((mld_mac) as *const qdf_mac_addr)))) {
            wlan_vdev_mlme_set_macaddr(vdev, (((&raw mut (*(mld_mac)).bytes)) as *mut u8));
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev_id %d self mac %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), wlan_vdev_mlme_get_macaddr(vdev));
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        return;
    }
    mlo_roam_update_all_vdev_macaddr(psoc, sync_ind);
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_fw_roam_sync_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut event: *mut core::ffi::c_void, mut event_data_len: u32) -> u32 {
    let mut sync_ind: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut is_non_mlo_ap: bool = ((0 as i32)) != 0;
    sync_ind = ((event) as *mut roam_offload_synch_ind);
    if (!(!(sync_ind).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            mlo_update_for_multi_link_roam(psoc, vdev_id, ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) as u8));
        }
    }
    if (!(((*(sync_ind)).num_setup_links) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO_ROAM: Roamed to Legacy\0".as_ptr()) as *const u8));
        is_non_mlo_ap = ((1 as i32)) != 0;
        mlo_set_single_link_ml_roaming(psoc, vdev_id, ((0 as i32)) != 0);
    } else {
        if (((((((*(sync_ind)).num_setup_links) as i32)) == ((1 as i32)))) || ((((*(sync_ind)).auth_status) == ((((1 as i32)) as u32))))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO_ROAM: Roamed to single link MLO\0".as_ptr()) as *const u8));
            mlo_set_single_link_ml_roaming(psoc, vdev_id, ((1 as i32)) != 0);
        } else {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO_ROAM: Roamed to MLO with %d links\0".as_ptr()) as *const u8), (((*(sync_ind)).num_setup_links) as i32));
            mlo_set_single_link_ml_roaming(psoc, vdev_id, ((0 as i32)) != 0);
        }
    }
    mlo_roam_update_vdev_macaddr(psoc, sync_ind, vdev_id, is_non_mlo_ap);
    ml_nlink_conn_change_notify(psoc, vdev_id, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    status = cm_fw_roam_sync_req(psoc, vdev_id, event, event_data_len);
    if (((0 as u32)) != (status)) {
        mlo_clear_link_bmap(psoc, vdev_id);
    }
    return status;
}

// source line 354
unsafe extern "C" fn mlo_mgr_get_link_info_by_self_addr(mut vdev: *mut wlan_objmgr_vdev, mut self_addr: *mut qdf_mac_addr) -> *mut mlo_link_info {
    let mut iter: u8 = 0 as u8;
    let mut mlo_link: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (((((((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).link_ctx).is_null()))))) || ((!(!(self_addr).is_null()))))) || ((((qdf_is_macaddr_zero(((self_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    }
    {
        iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __old }; }
            if !(((((iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            mlo_link = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((iter) as isize))) as *mut mlo_link_info);
            if qdf_is_macaddr_equal((((((&raw mut (*(mlo_link)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((self_addr) as *const qdf_mac_addr)) {
                return mlo_link;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_num_roam_links(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut reassoc_rsp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        return (((1 as i32)) as u8);
    }
    if (!(!((*((*(vdev)).mlo_dev_ctx)).sta_ctx).is_null())) {
        return (0 as u8);
    }
    reassoc_rsp = (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).copied_reassoc_rsp;
    if (((!(!(reassoc_rsp).is_null()))) || ((!(!((*(reassoc_rsp)).roaming_info).is_null())))) {
        return (0 as u8);
    }
    return (*((*(reassoc_rsp)).roaming_info)).num_setup_links;
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_roam_update_ap_link_info(mut vdev: *mut wlan_objmgr_vdev, mut src_link_info: *mut ml_setup_link_param, mut channel: *mut wlan_channel) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(!(src_link_info).is_null())) {
        return;
    }
    link_info = mlo_mgr_get_link_info_by_self_addr(vdev, (((&raw mut (*(src_link_info)).self_link_addr)) as *mut qdf_mac_addr));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No link info found for vdev %d with %pM\0".as_ptr()) as *const u8), ((b"mlo_mgr_roam_update_ap_link_info\0".as_ptr()) as *const u8), (*(src_link_info)).vdev_id, (((&raw mut ((*(src_link_info)).self_link_addr).bytes)) as *mut u8));
        {
            {
            }
        }
        return;
    }
    if (((((*(link_info)).vdev_id) as u32)) != ((*(src_link_info)).vdev_id)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"self mac %pMvdev changed %d to %d\0".as_ptr()) as *const u8), (((&raw mut ((*(src_link_info)).self_link_addr).bytes)) as *mut u8), (((*(link_info)).vdev_id) as i32), (*(src_link_info)).vdev_id);
    }
    (*(link_info)).link_id = (((*(src_link_info)).link_id) as u8);
    qdf_copy_macaddr((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(src_link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_mem_copy((((*(link_info)).link_chan_info) as *mut core::ffi::c_void), ((channel) as *const core::ffi::c_void), (((40u64)) as u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"link_id: %d, vdev_id:%d freq:%d ap_link_addr: %pM, self_link_addr: %pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).vdev_id) as i32), (((*((*(link_info)).link_chan_info)).ch_freq) as i32), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8));
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_cm_roam_sync_cb(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut core::ffi::c_void, mut event_data_len: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut sync_ind: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    sync_ind = ((event) as *mut roam_offload_synch_ind);
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    if (((((((*(sync_ind)).num_setup_links) as i32)) < ((2 as i32)))) || ((((*(sync_ind)).auth_status) == ((((1 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam auth status %d\0".as_ptr()) as *const u8), (*(sync_ind)).auth_status);
        mlo_update_vdev_after_roam(psoc, vdev_id, (*(sync_ind)).num_setup_links);
    }
    if (((*(sync_ind)).auth_status) == ((((1 as i32)) as u32))) {
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if ((((vdev_id) as u32)) == (((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id)) {
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) == ((((255 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            link_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) as u8), (((1 as i32)) as u32));
            if (!(!(link_vdev).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link vdev:%d is null\0".as_ptr()) as *const u8), ((b"mlo_cm_roam_sync_cb\0".as_ptr()) as *const u8), ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id);
                return (((16 as i32)) as u32);
            }
            if mlo_check_connect_req_bmap(link_vdev) {
                let mut vdev_link_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
                mlo_update_connect_req_links(link_vdev, (0 as u8));
                vdev_link_addr = (((&raw mut ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).self_link_addr)) as *mut qdf_mac_addr);
                if (((!(qdf_is_macaddr_zero(((vdev_link_addr) as *const qdf_mac_addr))))) && ((!(qdf_is_macaddr_broadcast(((vdev_link_addr) as *const qdf_mac_addr)))))) {
                    wlan_vdev_mlme_set_macaddr(link_vdev, (((&raw mut (*(vdev_link_addr)).bytes)) as *mut u8));
                    wlan_vdev_mlme_set_linkaddr(link_vdev, (((&raw mut (*(vdev_link_addr)).bytes)) as *mut u8));
                }
                status = cm_fw_roam_sync_req(psoc, ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) as u8), event, event_data_len);
                if (((0 as u32)) != (status)) {
                    mlo_clear_connect_req_links_bmap(link_vdev);
                    mlo_roam_abort_req(psoc, ((event) as *mut u8), ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) as u8));
                    wlan_objmgr_vdev_release_ref(link_vdev, (((1 as i32)) as u32));
                    return (((16 as i32)) as u32);
                }
            }
            wlan_objmgr_vdev_release_ref(link_vdev, (((1 as i32)) as u32));
        }
    }
    return (0 as u32);
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_fw_ho_fail_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut bssid: qdf_mac_addr) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    '__lbl_end: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"mlo_fw_ho_fail_req\0".as_ptr()) as *const u8));
            return;
        }
        if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
            break '__lbl_end;
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (((!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null()))) || ((((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) == (vdev)))) {
                    continue '__kf_loop_1;
                }
                cm_fw_ho_fail_req(psoc, wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))), bssid);
            }
        }
    } // label: end
    cm_fw_ho_fail_req(psoc, vdev_id, bssid);
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_sta_link_mac_addr(mut vdev_id: u8, mut sync_ind: *mut roam_offload_synch_ind, mut link_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    if (((!(!(sync_ind).is_null()))) || ((!(((*(sync_ind)).num_setup_links) != 0)))) {
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) == (((vdev_id) as u32))) {
                qdf_copy_macaddr(link_mac_addr, (((((&raw mut ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                return status;
            }
        }
    }
    if ((((i) as i32)) == ((((*(sync_ind)).num_setup_links) as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link mac addr not found\0".as_ptr()) as *const u8), ((b"mlo_get_sta_link_mac_addr\0".as_ptr()) as *const u8));
        status = (((16 as i32)) as u32);
    }
    return status;
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_get_chan_freq(mut vdev_id: u8, mut sync_ind: *mut roam_offload_synch_ind) -> u32 {
    let mut i: u8 = 0 as u8;
    if (((!(!(sync_ind).is_null()))) || ((!(((*(sync_ind)).num_setup_links) != 0)))) {
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) == (((vdev_id) as u32))) {
                return (((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).channel).mhz;
            }
        }
    }
    return (0 as u32);
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_get_link_id(mut vdev_id: u8, mut sync_ind: *mut roam_offload_synch_ind) -> u32 {
    let mut i: u8 = 0 as u8;
    if (((!(!(sync_ind).is_null()))) || ((!(((*(sync_ind)).num_setup_links) != 0)))) {
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) == (((vdev_id) as u32))) {
                return ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_id;
            }
        }
    }
    return (0 as u32);
}

// source line 611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_multi_link_roam(mut sync_ind: *mut roam_offload_synch_ind) -> bool {
    if (!(!(sync_ind).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((*(sync_ind)).num_setup_links) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_get_num_of_setup_links(mut sync_ind: *mut roam_offload_synch_ind) -> u8 {
    if (!(!(sync_ind).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam Sync ind is null\0".as_ptr()) as *const u8), ((b"mlo_roam_get_num_of_setup_links\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    return (*(sync_ind)).num_setup_links;
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_get_link_freq_from_mac_addr(mut sync_ind: *mut roam_offload_synch_ind, mut link_mac_addr: *mut u8) -> u32 {
    let mut i: u8 = 0 as u8;
    if (!(!(sync_ind).is_null())) {
        return (0 as u32);
    }
    if (!(((*(sync_ind)).num_setup_links) != 0)) {
        return (*(sync_ind)).chan_freq;
    }
    if (!(!(link_mac_addr).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"link_mac_addr is NULL\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut (((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), ((link_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                return (((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).channel).mhz;
            }
        }
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Mac address not found in ml_link info%pM\0".as_ptr()) as *const u8), link_mac_addr);
    return (0 as u32);
}

// source line 664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_get_link_id_from_mac_addr(mut sync_ind: *mut roam_offload_synch_ind, mut link_mac_addr: *mut u8, mut link_id: *mut u32) -> u32 {
    let mut i: u8 = 0 as u8;
    if (((((!(!(sync_ind).is_null()))) || ((!(((*(sync_ind)).num_setup_links) != 0))))) || ((!(!(link_mac_addr).is_null())))) {
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut (((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), ((link_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                (*(link_id)) = ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_id;
                return (0 as u32);
            }
        }
    }
    return (((4 as i32)) as u32);
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_enable_rso(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut num_partner_links: u8 = 0 as u8;
    if (!(!(rsp).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connect resp is null\0".as_ptr()) as *const u8), ((b"mlo_enable_rso\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    num_partner_links = ((*(rsp)).ml_parnter_info).num_partner_links;
    if (((((num_partner_links) as i32)) != 0) && ((((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev)))) || ((!(mlo_check_if_all_links_up(vdev))))))) {
        return (0 as u32);
    }
    assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
    if (!(!(assoc_vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc vdev is null\0".as_ptr()) as *const u8), ((b"mlo_enable_rso\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    cm_roam_start_init_on_connect(pdev, wlan_vdev_get_id(assoc_vdev));
    return (0 as u32);
}

// source line 713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_copy_partner_info(mut partner_info: *mut mlo_partner_info, mut sync_ind: *mut roam_offload_synch_ind, mut skip_vdev_id: u8, mut fill_all_links: bool) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut link: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(!(sync_ind).is_null())) {
        return;
    }
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if (((!(fill_all_links))) && (((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) == (((skip_vdev_id) as u32))))) {
                continue '__kf_loop_1;
            }
            link = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))) as *mut mlo_link_info);
            (*(link)).link_id = ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_id) as u8);
            (*(link)).vdev_id = ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) as u8);
            qdf_copy_macaddr((((&raw mut (*(link)).link_addr)) as *mut qdf_mac_addr), (((((&raw mut ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            (*(link)).chan_freq = (((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).channel).mhz) as u16);
            __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev_id %d link_id %d freq %d bssid%pM\0".as_ptr()) as *const u8), (((*(link)).vdev_id) as i32), (((*(link)).link_id) as i32), (((*(link)).chan_freq) as i32), (((&raw mut ((*(link)).link_addr).bytes)) as *mut u8));
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        }
    }
    (*(partner_info)).num_partner_links = j;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev_to_skip:%d num_setup_links %d fill_all_links:%d\0".as_ptr()) as *const u8), ((skip_vdev_id) as i32), (((*(partner_info)).num_partner_links) as i32), ((fill_all_links) as i32));
}

// source line 747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_update_connected_links(mut vdev: *mut wlan_objmgr_vdev, mut connect_rsp: *mut wlan_cm_connect_resp) {
    mlo_clear_connected_links_bmap(vdev);
    if mlo_get_single_link_ml_roaming(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev)) {
        mlo_update_connected_links(vdev, (((1 as i32)) as u8));
    } else {
        mlo_update_connected_links_bmap((*(vdev)).mlo_dev_ctx, (*(connect_rsp)).ml_parnter_info);
    }
}

// source line 760
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_roam_abort_on_link(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut u8, mut vdev_id: u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut sync_ind: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    sync_ind = ((event) as *mut roam_offload_synch_ind);
    if (!(!(sync_ind).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam Sync ind ptr is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_roam_abort_on_link\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) != (((vdev_id) as u32))) {
                status = cm_fw_roam_abort_req(psoc, ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id) as u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: Fail to abort roam on vdev: %u\0".as_ptr()) as *const u8), ((b"wlan_mlo_roam_abort_on_link\0".as_ptr()) as *const u8), ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_set_single_link_ml_roaming(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut is_single_link_ml_roaming: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"mlo_set_single_link_ml_roaming\0".as_ptr()) as *const u8));
        return;
    }
    if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
        mlme_set_single_link_mlo_roaming(vdev, is_single_link_ml_roaming);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
}

// source line 811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_single_link_ml_roaming(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut is_single_link_ml_roaming: bool = ((0 as i32)) != 0;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is null\0".as_ptr()) as *const u8), ((b"mlo_get_single_link_ml_roaming\0".as_ptr()) as *const u8));
        return is_single_link_ml_roaming;
    }
    is_single_link_ml_roaming = mlme_get_single_link_mlo_roaming(vdev);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO:is_single_link_ml_roaming %d\0".as_ptr()) as *const u8), ((is_single_link_ml_roaming) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return is_single_link_ml_roaming;
}

// source line 834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_get_bssid_chan_for_link(mut vdev_id: u8, mut sync_ind: *mut roam_offload_synch_ind, mut bssid: *mut qdf_mac_addr, mut chan: *mut wmi_channel) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    if (((!(!(sync_ind).is_null()))) || ((!(((*(sync_ind)).num_setup_links) != 0)))) {
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
            if ((((vdev_id) as u32)) == (((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).vdev_id)) {
                qdf_mem_copy(((chan) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).channel)) as *mut wmi_channel)) as *const core::ffi::c_void), (((28u64)) as u32));
                qdf_copy_macaddr(bssid, (((((&raw mut ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                return status;
            }
        }
    }
    if ((((i) as i32)) == ((((*(sync_ind)).num_setup_links) as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam sync info not found for vdev id %d\0".as_ptr()) as *const u8), ((b"mlo_roam_get_bssid_chan_for_link\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        status = (((16 as i32)) as u32);
    }
    return status;
}

// source line 864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_check_if_all_links_up(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = 0 as u8;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is null\0".as_ptr()) as *const u8), ((b"mlo_check_if_all_links_up\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!((*(mlo_dev_ctx)).sta_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo sta ctx is null\0".as_ptr()) as *const u8), ((b"mlo_check_if_all_links_up\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((__qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64))) as i32)) != 0) && ((!(wlan_cm_is_vdev_connected((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Vdev id %d is not in connected state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32));
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((((i) as i32)) == ((2 as i32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"all links are up\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_check_if_all_vdev_up(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = 0 as u8;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is null\0".as_ptr()) as *const u8), ((b"mlo_check_if_all_vdev_up\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((0 as u32)) != (wlan_vdev_is_up(vdev))) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Vdev id %d is not in up state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((0 as i32)) != 0;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!((*(mlo_dev_ctx)).sta_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo sta ctx is null\0".as_ptr()) as *const u8), ((b"mlo_check_if_all_vdev_up\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((((__qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64))) as i32)) != 0) || ((((__qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connect_req_links)) as *mut u64))) as i32)) != 0))) && ((((!((((0 as u32)) == (wlan_vdev_is_up((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))))))) || ((((wlan_cm_is_vdev_disconnecting((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0)))) {
                __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Vdev id %d is not in up state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32));
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((((i) as i32)) == ((2 as i32))) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"all links are up\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_set_link_id(mut vdev: *mut wlan_objmgr_vdev, mut sync_ind: *mut roam_offload_synch_ind) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (((((!(!(vdev).is_null()))) || ((!(!(sync_ind).is_null()))))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Invalid input\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            wlan_vdev_set_link_id(vdev, (((255 as i32)) as u8));
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((((*(sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((j) as isize))).vdev_id) == (((wlan_vdev_get_id(vdev)) as u32))) {
                        wlan_vdev_set_link_id(vdev, ((((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((j) as isize))).link_id) as u8));
                        __qdf_trace_noop((((104 as i32)) as u32), ((b"Set link for vdev id %d link id %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((*((((&raw mut (*(sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((j) as isize))).link_id);
                    }
                }
            }
        }
    }
}

// source line 982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_link_mac_addr_from_reassoc_rsp(mut vdev: *mut wlan_objmgr_vdev, mut link_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut rsp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut parnter_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo dev ctx is null, vdev id %d\0".as_ptr()) as *const u8), ((b"mlo_get_link_mac_addr_from_reassoc_rsp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((29 as i32)) as u32);
    }
    sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
    if (((((!(!(sta_ctx).is_null()))) || ((!(!((*(sta_ctx)).copied_reassoc_rsp).is_null()))))) || ((!(!((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info).is_null())))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"sta ctx or copied reassoc rsp is null for vdev id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((29 as i32)) as u32);
    }
    rsp = (*(sta_ctx)).copied_reassoc_rsp;
    if (((((*((*(rsp)).roaming_info)).auth_status) as i32)) != ((1 as i32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Roam auth status is not connected\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    parnter_info = (*(rsp)).ml_parnter_info;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((parnter_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).vdev_id) as i32)) == (((vdev_id) as i32))) {
                qdf_copy_macaddr(link_mac_addr, (((((&raw mut ((*((((&raw mut (parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                return (0 as u32);
            }
        }
    }
    if ((((i) as i32)) == ((((parnter_info).num_partner_links) as i32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Link mac addr not found\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_copy_reassoc_rsp(mut vdev: *mut wlan_objmgr_vdev, mut reassoc_rsp: *mut wlan_cm_connect_resp, mut auth_status: u32) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut connect_ies: *mut wlan_connect_rsp_ies = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_connect_rsp_ies);
    if (!(!(vdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!(!(reassoc_rsp).is_null())) {
        return (((29 as i32)) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    if !(((*(sta_ctx)).assoc_rsp).ptr).is_null() {
        __qdf_mem_free(((((*(sta_ctx)).assoc_rsp).ptr) as *mut core::ffi::c_void));
        ((*(sta_ctx)).assoc_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(sta_ctx)).assoc_rsp).len = (0 as u32);
    }
    ((*(sta_ctx)).assoc_rsp).ptr = ((__qdf_mem_malloc((((((*(reassoc_rsp)).connect_ies).assoc_rsp).len) as u64), ((b"mlo_roam_copy_reassoc_rsp\0".as_ptr()) as *const u8), (((1061 as i32)) as u32))) as *mut u8);
    if (!(!(((*(sta_ctx)).assoc_rsp).ptr).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(((((*(sta_ctx)).assoc_rsp).ptr) as *mut core::ffi::c_void), (((((*(reassoc_rsp)).connect_ies).assoc_rsp).ptr) as *const core::ffi::c_void), (((*(reassoc_rsp)).connect_ies).assoc_rsp).len);
    ((*(sta_ctx)).assoc_rsp).len = (((*(reassoc_rsp)).connect_ies).assoc_rsp).len;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"save assoc_rsp frame for vdev: %d len: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((*(sta_ctx)).assoc_rsp).len);
    wlan_cm_free_connect_resp((*(sta_ctx)).copied_reassoc_rsp);
    (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    (*(sta_ctx)).ml_partner_info = (*(reassoc_rsp)).ml_parnter_info;
    if ((auth_status) != ((((1 as i32)) as u32))) {
        return (0 as u32);
    }
    if ((((((*(reassoc_rsp)).ml_parnter_info).num_partner_links) as i32)) < ((2 as i32))) {
        return (0 as u32);
    }
    (*(sta_ctx)).copied_reassoc_rsp = ((__qdf_mem_malloc((336u64), ((b"mlo_roam_copy_reassoc_rsp\0".as_ptr()) as *const u8), (((1085 as i32)) as u32))) as *mut wlan_cm_connect_resp);
    if (!(!((*(sta_ctx)).copied_reassoc_rsp).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((*(sta_ctx)).copied_reassoc_rsp) as *mut core::ffi::c_void), ((reassoc_rsp) as *const core::ffi::c_void), (((336u64)) as u32));
    (*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info = ((__qdf_mem_malloc((200u64), ((b"mlo_roam_copy_reassoc_rsp\0".as_ptr()) as *const u8), (((1093 as i32)) as u32))) as *mut wlan_roam_sync_info);
    if (!(!((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info).is_null())) {
        __qdf_mem_free((((*(sta_ctx)).copied_reassoc_rsp) as *mut core::ffi::c_void));
        (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info) as *mut core::ffi::c_void), (((*(reassoc_rsp)).roaming_info) as *const core::ffi::c_void), (((200u64)) as u32));
    connect_ies = (((&raw mut (*((*(sta_ctx)).copied_reassoc_rsp)).connect_ies)) as *mut wlan_connect_rsp_ies);
    ((*(connect_ies)).assoc_rsp).len = (((*(reassoc_rsp)).connect_ies).assoc_rsp).len;
    ((*(connect_ies)).assoc_rsp).ptr = ((__qdf_mem_malloc(((((*(connect_ies)).assoc_rsp).len) as u64), ((b"mlo_roam_copy_reassoc_rsp\0".as_ptr()) as *const u8), (((1111 as i32)) as u32))) as *mut u8);
    if (!(!(((*(connect_ies)).assoc_rsp).ptr).is_null())) {
        __qdf_mem_free((((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info) as *mut core::ffi::c_void));
        (*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_sync_info);
        __qdf_mem_free((((*(sta_ctx)).copied_reassoc_rsp) as *mut core::ffi::c_void));
        (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(((((*(connect_ies)).assoc_rsp).ptr) as *mut core::ffi::c_void), (((((*(reassoc_rsp)).connect_ies).assoc_rsp).ptr) as *const core::ffi::c_void), (((*(reassoc_rsp)).connect_ies).assoc_rsp).len);
    ((*(connect_ies)).assoc_req).len = (0 as u32);
    ((*(connect_ies)).assoc_req).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(connect_ies)).bcn_probe_rsp).len = (0 as u32);
    ((*(connect_ies)).bcn_probe_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(connect_ies)).link_bcn_probe_rsp).len = (0 as u32);
    ((*(connect_ies)).link_bcn_probe_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(connect_ies)).fils_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_connect_rsp_params);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Copied reassoc response for vdev: %d len: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((*(connect_ies)).assoc_rsp).len);
    return (0 as u32);
}

// source line 1140
unsafe extern "C" fn mlo_roam_is_internal_disconnect(mut link_vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut disconn_req: *mut wlan_cm_vdev_discon_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_vdev_discon_req);
    if (((((wlan_vdev_mlme_is_mlo_link_vdev(link_vdev)) as i32)) != 0) && ((((wlan_cm_is_vdev_disconnecting(link_vdev)) as i32)) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Disconnect is ongoing on vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(link_vdev)) as i32));
        disconn_req = ((__qdf_mem_malloc((24u64), ((b"mlo_roam_is_internal_disconnect\0".as_ptr()) as *const u8), (((1149 as i32)) as u32))) as *mut wlan_cm_vdev_discon_req);
        if (!(!(disconn_req).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malloc failed for disconnect req\0".as_ptr()) as *const u8), ((b"mlo_roam_is_internal_disconnect\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        if (!(wlan_cm_get_active_disconnect_req(link_vdev, disconn_req))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d: Active disconnect not found\0".as_ptr()) as *const u8), ((b"mlo_roam_is_internal_disconnect\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(link_vdev)) as i32));
            __qdf_mem_free(((disconn_req) as *mut core::ffi::c_void));
            return ((0 as i32)) != 0;
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Disconnect source %d\0".as_ptr()) as *const u8), ((*(disconn_req)).req).source);
        if ((((*(disconn_req)).req).source) == ((((15 as i32)) as u32))) {
            __qdf_mem_free(((disconn_req) as *mut core::ffi::c_void));
            return ((1 as i32)) != 0;
        }
        __qdf_mem_free(((disconn_req) as *mut core::ffi::c_void));
    }
    return ((1 as i32)) != 0;
}

// source line 1177
unsafe extern "C" fn mlo_roam_validate_req(mut vdev: *mut wlan_objmgr_vdev, mut link_vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"vdev is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"mlo_dev_ctx is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if ((!(sta_ctx).is_null()) && (!((*(sta_ctx)).disconn_req).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Handle pending disconnect for vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        mlo_handle_pending_disconnect(vdev);
        return (((16 as i32)) as u32);
    }
    if (((((wlan_cm_is_vdev_disconnected(vdev)) as i32)) != 0) || ((((((wlan_vdev_mlme_is_mlo_link_vdev(link_vdev)) as i32)) != 0) && ((((((wlan_cm_is_vdev_connecting(link_vdev)) as i32)) != 0) || ((!(mlo_roam_is_internal_disconnect(link_vdev))))))))) {
        if !(sta_ctx).is_null() {
            if !((*(sta_ctx)).copied_reassoc_rsp).is_null() {
                wlan_cm_free_connect_resp((*(sta_ctx)).copied_reassoc_rsp);
                (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
            }
            copied_conn_req_lock_acquire(sta_ctx);
            if !((*(sta_ctx)).copied_conn_req).is_null() {
                wlan_cm_free_connect_req((*(sta_ctx)).copied_conn_req);
                (*(sta_ctx)).copied_conn_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
            }
            copied_conn_req_lock_release(sta_ctx);
        }
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Vdev: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        if wlan_cm_is_vdev_disconnected(vdev) {
            mlo_handle_sta_link_connect_failure(vdev, rsp);
            return (((16 as i32)) as u32);
        } else {
            if (!(wlan_cm_is_vdev_connected(vdev))) {
                if ((!(sta_ctx).is_null()) && (!((*(sta_ctx)).copied_reassoc_rsp).is_null())) {
                    wlan_cm_free_connect_resp((*(sta_ctx)).copied_reassoc_rsp);
                    (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
                }
                return (((16 as i32)) as u32);
            }
        }
    }
    if (((((wlan_vdev_mlme_is_mlo_link_vdev(link_vdev)) as i32)) != 0) && ((((((wlan_cm_is_vdev_connecting(link_vdev)) as i32)) != 0) || ((!(mlo_roam_is_internal_disconnect(link_vdev))))))) {
        return (((16 as i32)) as u32);
    }
    if ((!(sta_ctx).is_null()) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
        if !(((*(sta_ctx)).assoc_rsp).ptr).is_null() {
            __qdf_mem_free(((((*(sta_ctx)).assoc_rsp).ptr) as *mut core::ffi::c_void));
            ((*(sta_ctx)).assoc_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        ((*(sta_ctx)).assoc_rsp).len = (((*(rsp)).connect_ies).assoc_rsp).len;
        ((*(sta_ctx)).assoc_rsp).ptr = ((__qdf_mem_malloc((((((*(rsp)).connect_ies).assoc_rsp).len) as u64), ((b"mlo_roam_validate_req\0".as_ptr()) as *const u8), (((1252 as i32)) as u32))) as *mut u8);
        if (!(!(((*(sta_ctx)).assoc_rsp).ptr).is_null())) {
            return (((16 as i32)) as u32);
        }
        if !((((*(rsp)).connect_ies).assoc_rsp).ptr).is_null() {
            qdf_mem_copy(((((*(sta_ctx)).assoc_rsp).ptr) as *mut core::ffi::c_void), (((((*(rsp)).connect_ies).assoc_rsp).ptr) as *const core::ffi::c_void), (((*(rsp)).connect_ies).assoc_rsp).len);
        }
        mlo_update_connected_links(vdev, (((1 as i32)) as u8));
        mlo_update_connected_links_bmap(mlo_dev_ctx, (*(rsp)).ml_parnter_info);
    }
    return (0 as u32);
}

// source line 1271
unsafe extern "C" fn mlo_roam_prepare_and_send_link_connect_req(mut assoc_vdev: *mut wlan_objmgr_vdev, mut link_vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut link_info: *mut mlo_link_info) -> u32 {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut req: wlan_cm_connect_req = core::mem::zeroed::<wlan_cm_connect_req>();
    let mut ssid: wlan_ssid = core::mem::zeroed::<wlan_ssid>();
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut status: u32 = 0 as u32;
    '__lbl_err: {
        req = { let mut __init: wlan_cm_connect_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        ssid = { let mut __init: wlan_ssid = core::mem::zeroed();
__init.length = (0 as u8);
__init };
        status = (0 as u32);
        if (((!(!((*(assoc_vdev)).mlo_dev_ctx).is_null()))) || ((!(!((*((*(assoc_vdev)).mlo_dev_ctx)).sta_ctx).is_null())))) {
            return (((16 as i32)) as u32);
        }
        sta_ctx = (*((*(assoc_vdev)).mlo_dev_ctx)).sta_ctx;
        wlan_vdev_mlme_get_ssid(assoc_vdev, (((&raw mut (ssid).ssid)) as *mut u8), (((&raw mut (ssid).length)) as *mut u8));
        (req).vdev_id = wlan_vdev_get_id(link_vdev);
        (req).source = (((14 as i32)) as u32);
        (req).chan_freq = (((*(link_info)).chan_freq) as u32);
        (req).link_id = (*(link_info)).link_id;
        qdf_copy_macaddr((((&raw mut (req).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        qdf_copy_macaddr((((&raw mut (req).bssid_hint)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        ((req).ssid).length = (ssid).length;
        qdf_mem_copy((((((&raw mut ((req).ssid).ssid)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut (ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), (((ssid).length) as u32));
        qdf_copy_macaddr((((&raw mut (req).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(rsp)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        (req).ml_parnter_info = (*(rsp)).ml_parnter_info;
        rso_cfg = wlan_cm_get_rso_config_fl(assoc_vdev, ((b"mlo_roam_prepare_and_send_link_connect_req\0".as_ptr()) as *const u8), (((1303 as i32)) as u32));
        if !(rso_cfg).is_null() {
            ((req).crypto).rsn_caps = ((*(rso_cfg)).orig_sec_info).rsn_caps;
            ((req).crypto).auth_type = ((*(rso_cfg)).orig_sec_info).authmodeset;
            ((req).crypto).ciphers_pairwise = ((*(rso_cfg)).orig_sec_info).ucastcipherset;
            ((req).crypto).group_cipher = ((*(rso_cfg)).orig_sec_info).mcastcipherset;
            ((req).crypto).mgmt_ciphers = ((*(rso_cfg)).orig_sec_info).mgmtcipherset;
            ((req).crypto).akm_suites = ((*(rso_cfg)).orig_sec_info).key_mgmt;
            ((req).assoc_ie).len = ((*(rso_cfg)).assoc_ie).len;
            ((req).assoc_ie).ptr = ((__qdf_mem_malloc(((((req).assoc_ie).len) as u64), ((b"mlo_roam_prepare_and_send_link_connect_req\0".as_ptr()) as *const u8), (((1314 as i32)) as u32))) as *mut u8);
            if (!(!(((req).assoc_ie).ptr).is_null())) {
                return (((2 as i32)) as u32);
            }
            if (((*(rso_cfg)).assoc_ie).len) != 0 {
                qdf_mem_copy(((((req).assoc_ie).ptr) as *mut core::ffi::c_void), ((((*(rso_cfg)).assoc_ie).ptr) as *const core::ffi::c_void), ((*(rso_cfg)).assoc_ie).len);
            }
        }
        mlme_cm_osif_roam_get_scan_params(assoc_vdev, (((&raw mut (req).scan_ie)) as *mut element_info), (((&raw mut (req).dot11mode_filter)) as *mut u32));
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d Connecting to %.*s link_addr: %pM freq %d rsn_caps:0x%x auth_type:0x%x pairwise:0x%x grp:0x%x mcast:0x%x akms:0x%x assoc_ie_len:%d f_rsne:%d is_wps:%d dot11_filter:%d\0".as_ptr()) as *const u8), ((b"mlo_roam_prepare_and_send_link_connect_req\0".as_ptr()) as *const u8), (((req).vdev_id) as i32), ((((req).ssid).length) as i32), (((&raw mut ((req).ssid).ssid)) as *mut u8), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (req).chan_freq, ((((req).crypto).rsn_caps) as i32), ((req).crypto).auth_type, ((req).crypto).ciphers_pairwise, ((req).crypto).group_cipher, ((req).crypto).mgmt_ciphers, ((req).crypto).akm_suites, ((req).assoc_ie).len, ((wlan_cm_connect_req::__bf_get_force_rsne_override((((&raw mut (req))) as *const wlan_cm_connect_req))) as i32), ((wlan_cm_connect_req::__bf_get_is_wps_connection((((&raw mut (req))) as *const wlan_cm_connect_req))) as i32), (req).dot11mode_filter);
        copied_conn_req_lock_acquire(sta_ctx);
        if (!(!((*(sta_ctx)).copied_conn_req).is_null())) {
            (*(sta_ctx)).copied_conn_req = ((__qdf_mem_malloc((992u64), ((b"mlo_roam_prepare_and_send_link_connect_req\0".as_ptr()) as *const u8), (((1338 as i32)) as u32))) as *mut wlan_cm_connect_req);
        } else {
            wlan_cm_free_connect_req_param((*(sta_ctx)).copied_conn_req);
        }
        if (!(!((*(sta_ctx)).copied_conn_req).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO_ROAM: vdev:%d Failed to allocate connect req\0".as_ptr()) as *const u8), ((b"mlo_roam_prepare_and_send_link_connect_req\0".as_ptr()) as *const u8), (((req).vdev_id) as i32));
            copied_conn_req_lock_release(sta_ctx);
            status = (((2 as i32)) as u32);
            break '__lbl_err;
        }
        qdf_mem_copy((((*(sta_ctx)).copied_conn_req) as *mut core::ffi::c_void), (((((&raw mut (req))) as *mut wlan_cm_connect_req)) as *const core::ffi::c_void), (((992u64)) as u32));
        (*((*(sta_ctx)).copied_conn_req)).chan_freq = (0 as u32);
        mlo_allocate_and_copy_ies((*(sta_ctx)).copied_conn_req, (((&raw mut (req))) as *mut wlan_cm_connect_req));
        copied_conn_req_lock_release(sta_ctx);
        status = mlo_roam_validate_req(assoc_vdev, link_vdev, rsp);
        if (((0 as u32)) != (status)) {
            break '__lbl_err;
        }
        status = wlan_cm_start_connect(link_vdev, (((&raw mut (req))) as *mut wlan_cm_connect_req));
        if (((0 as u32)) != (status)) {
            break '__lbl_err;
        }
        mlo_update_connected_links(link_vdev, (((1 as i32)) as u8));
    } // label: err
    __qdf_mem_free(((((req).assoc_ie).ptr) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_free_copied_reassoc_rsp(mut vdev: *mut wlan_objmgr_vdev) {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (!(!(vdev).is_null())) {
        return;
    }
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        return;
    }
    sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
    if (((((!(!(sta_ctx).is_null()))) || ((!(!((*(sta_ctx)).copied_reassoc_rsp).is_null()))))) || ((!(!((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info).is_null())))) {
        return;
    }
    wlan_cm_free_connect_resp((*(sta_ctx)).copied_reassoc_rsp);
    (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
}

// source line 1390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_connect_complete(mut vdev: *mut wlan_objmgr_vdev) {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut auth_status: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        return;
    }
    if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
        return;
    }
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        return;
    }
    sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
    if (((((!(!(sta_ctx).is_null()))) || ((!(!((*(sta_ctx)).copied_reassoc_rsp).is_null()))))) || ((!(!((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info).is_null())))) {
        return;
    }
    auth_status = (*((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info)).auth_status;
    if (((!(mlo_check_connect_req_bmap(vdev)))) && (((((auth_status) as i32)) == ((1 as i32))))) {
        wlan_cm_free_connect_resp((*(sta_ctx)).copied_reassoc_rsp);
        (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    }
}

// source line 1418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_is_auth_status_connected(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut status: bool = false;
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut rsp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        status = ((0 as i32)) != 0;
        if (!(!(psoc).is_null())) {
            return status;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return status;
        }
        if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
            break '__lbl_end;
        }
        sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
        if (((((!(!(sta_ctx).is_null()))) || ((!(!((*(sta_ctx)).copied_reassoc_rsp).is_null()))))) || ((!(!((*((*(sta_ctx)).copied_reassoc_rsp)).roaming_info).is_null())))) {
            break '__lbl_end;
        }
        rsp = (*(sta_ctx)).copied_reassoc_rsp;
        if (((((*((*(rsp)).roaming_info)).auth_status) as i32)) == ((1 as i32))) {
            status = ((1 as i32)) != 0;
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    false
}

// source line 1451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_roam_link_connect_notify(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut rsp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut partner_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut assoc_vdev_id: u8 = 0 as u8;
    let mut link_vdev_id: u8 = 0 as u8;
    '__lbl_end: {
        '__lbl_err: {
            sta_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
            link_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            status = (0 as u32);
            if (!(!(psoc).is_null())) {
                return (((29 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                return (((29 as i32)) as u32);
            }
            if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo dev ctx is null\0".as_ptr()) as *const u8), ((b"mlo_roam_link_connect_notify\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_err;
            }
            sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO_ROAM: Ignore if not mlo vdev\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_err;
            }
            assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
            if (!(!(assoc_vdev).is_null())) {
                status = (((29 as i32)) as u32);
                break '__lbl_err;
            }
            assoc_vdev_id = wlan_vdev_get_id(assoc_vdev);
            if (((!(!(sta_ctx).is_null()))) || ((!(!((*(sta_ctx)).copied_reassoc_rsp).is_null())))) {
                status = (((29 as i32)) as u32);
                break '__lbl_err;
            }
            rsp = (*(sta_ctx)).copied_reassoc_rsp;
            partner_info = (*(rsp)).ml_parnter_info;
            __qdf_trace_noop((((143 as i32)) as u32), ((b"partner links %d\0".as_ptr()) as *const u8), (((partner_info).num_partner_links) as i32));
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((((partner_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
                    link_vdev_id = ((*((((&raw mut (partner_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).vdev_id;
                    if ((((assoc_vdev_id) as i32)) == (((link_vdev_id) as i32))) {
                        continue '__kf_loop_1;
                    }
                    link_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, link_vdev_id, (((1 as i32)) as u32));
                    if (!(!(link_vdev).is_null())) {
                        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link vdev is null\0".as_ptr()) as *const u8), ((b"mlo_roam_link_connect_notify\0".as_ptr()) as *const u8));
                        status = (((29 as i32)) as u32);
                        break '__lbl_err;
                    }
                    if mlo_check_connect_req_bmap(link_vdev) {
                        status = mlo_roam_prepare_and_send_link_connect_req(assoc_vdev, link_vdev, rsp, (((((((&raw mut (partner_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info));
                        if (((0 as u32)) != (status)) {
                            break '__lbl_err;
                        } else {
                            mlo_update_connect_req_links(link_vdev, (0 as u8));
                            break '__lbl_end;
                        }
                    }
                }
            }
        } // label: err
        if !(link_vdev).is_null() {
            mlo_clear_connect_req_links_bmap(link_vdev);
        }
        if ((!(sta_ctx).is_null()) && (!((*(sta_ctx)).copied_reassoc_rsp).is_null())) {
            wlan_cm_free_connect_resp((*(sta_ctx)).copied_reassoc_rsp);
            (*(sta_ctx)).copied_reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
        }
    } // label: end
    if !(link_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(link_vdev, (((1 as i32)) as u32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_roaming_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut is_roaming_in_progress: bool = false;
    let mut link_vdev_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    '__lbl_end: {
        is_roaming_in_progress = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"mlo_is_roaming_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return ((0 as i32)) != 0;
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        if (!(!(mlo_dev_ctx).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_dev_ctx object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"mlo_is_roaming_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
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
                link_vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                if ((((link_vdev_id) as i32)) == ((255 as i32))) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev id\0".as_ptr()) as *const u8), ((b"mlo_is_roaming_in_progress\0".as_ptr()) as *const u8));
                    break '__lbl_end;
                }
                if wlan_cm_is_roam_sync_in_progress(psoc, link_vdev_id) {
                    is_roaming_in_progress = ((1 as i32)) != 0;
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return is_roaming_in_progress;
    false
}

// source line 1586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_add_all_link_probe_rsp_to_scan_db(mut psoc: *mut wlan_objmgr_psoc, mut rcvd_frame: *mut roam_scan_candidate_frame) -> u32 {
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_id: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut ies_offset: u8 = 0 as u8;
    let mut ml_ie_total_len: u64 = 0 as u64;
    let mut gen_frame_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut ml_partner_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    let mut rcvd_probe_rsp: element_info = core::mem::zeroed::<element_info>();
    let mut gen_probe_rsp: element_info = core::mem::zeroed::<element_info>();
    let mut entry: roam_scan_candidate_frame = core::mem::zeroed::<roam_scan_candidate_frame>();
    let mut self_link_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_done: {
        ml_partner_info = { let mut __init: mlo_partner_info = core::mem::zeroed();
__init.num_partner_links = (0 as u8);
__init };
        gen_probe_rsp = { let mut __init: element_info = core::mem::zeroed();
__init.len = (0 as u32);
__init.ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        entry = { let mut __init: roam_scan_candidate_frame = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        wlan_cm_add_frame_to_scan_db(psoc, rcvd_frame);
        ies_offset = (((36 as i32)) as u8);
        if (((*(rcvd_frame)).frame_length) < (((ies_offset) as u32))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No IEs in probe rsp\0".as_ptr()) as *const u8), ((b"mlo_add_all_link_probe_rsp_to_scan_db\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        status = util_find_mlie(((*(rcvd_frame)).frame).wrapping_offset((((ies_offset) as i32)) as isize), (((((*(rcvd_frame)).frame_length).wrapping_sub(((ies_offset) as u32)))) as u64), (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_total_len))) as *mut u64));
        if (((0 as u32)) != (status)) {
            return (0 as u32);
        }
        status = util_get_bvmlie_persta_partner_info(ml_ie, ml_ie_total_len, (((&raw mut (ml_partner_info))) as *mut mlo_partner_info), ((((1 as i32)).wrapping_neg()) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Per STA profile parsing failed\0".as_ptr()) as *const u8), ((b"mlo_add_all_link_probe_rsp_to_scan_db\0".as_ptr()) as *const u8));
            return status;
        }
        gen_frame_len = (((2304 as i32)) as u64);
        (gen_probe_rsp).ptr = ((__qdf_mem_malloc(gen_frame_len, ((b"mlo_add_all_link_probe_rsp_to_scan_db\0".as_ptr()) as *const u8), (((1624 as i32)) as u32))) as *mut u8);
        if (!(!((gen_probe_rsp).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rcvd_frame)).vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlo_add_all_link_probe_rsp_to_scan_db\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_done;
        }
        qdf_mem_copy((((((&raw mut (self_link_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        (rcvd_probe_rsp).ptr = ((*(rcvd_frame)).frame).wrapping_offset(((24 as i32)) as isize);
        (rcvd_probe_rsp).len = (((*(rcvd_frame)).frame_length).wrapping_sub((((24 as i32)) as u32)));
        {
            idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < ((((ml_partner_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
                link_id = ((*((((&raw mut (ml_partner_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((idx) as isize))).link_id;
                status = util_gen_link_probe_rsp((rcvd_probe_rsp).ptr, (((rcvd_probe_rsp).len) as u64), link_id, self_link_addr, (gen_probe_rsp).ptr, gen_frame_len, (((((&raw mut (gen_probe_rsp).len)) as *mut u32)) as *mut u64));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO: Link %d probe resp gen failed %d\0".as_ptr()) as *const u8), ((b"mlo_add_all_link_probe_rsp_to_scan_db\0".as_ptr()) as *const u8), ((link_id) as i32), status);
                    status = (((16 as i32)) as u32);
                    break '__lbl_done;
                }
                __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO: link probe rsp size:%u orig probe rsp :%u\0".as_ptr()) as *const u8), (gen_probe_rsp).len, (rcvd_probe_rsp).len);
                (entry).vdev_id = (*(rcvd_frame)).vdev_id;
                (entry).frame = (gen_probe_rsp).ptr;
                (entry).frame_length = (gen_probe_rsp).len;
                (entry).rssi = ((80 as i32)).wrapping_neg();
                wlan_cm_add_frame_to_scan_db(psoc, (((&raw mut (entry))) as *mut roam_scan_candidate_frame));
            }
        }
    } // label: done
    __qdf_mem_free((((gen_probe_rsp).ptr) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_is_enable_roaming_on_connected_sta_allowed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut partner_info: *mut mlo_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_partner_info);
    if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
        return ((1 as i32)) != 0;
    }
    if (((((!(!((*(vdev)).mlo_dev_ctx).is_null()))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).sta_ctx).is_null()))))) || ((!(!((*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).copied_reassoc_rsp).is_null())))) {
        return ((1 as i32)) != 0;
    }
    partner_info = (((&raw mut (*((*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).copied_reassoc_rsp)).ml_parnter_info)) as *mut mlo_partner_info);
    if (((((*(partner_info)).num_partner_links) as i32)) <= ((1 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_check_is_given_vdevs_on_same_mld(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id_1: u8, mut vdev_id_2: u8) -> bool {
    let mut vdev1: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_dev_ctx1: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut vdev_list: *mut *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut wlan_objmgr_vdev);
    let mut is_same_mld: bool = false;
    let mut i: u8 = 0 as u8;
    '__lbl_end: {
        is_same_mld = ((0 as i32)) != 0;
        vdev1 = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id_1, (((77 as i32)) as u32));
        if (!(!(vdev1).is_null())) {
            return ((0 as i32)) != 0;
        }
        ml_dev_ctx1 = (*(vdev1)).mlo_dev_ctx;
        if (!(!(ml_dev_ctx1).is_null())) {
            break '__lbl_end;
        }
        vdev_list = (((&raw mut (*(ml_dev_ctx1)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*(vdev_list).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                if ((((wlan_vdev_get_id((*(vdev_list).wrapping_offset((i) as isize)))) as i32)) == (((vdev_id_2) as i32))) {
                    is_same_mld = ((1 as i32)) != 0;
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    if !(vdev1).is_null() {
        wlan_objmgr_vdev_release_ref(vdev1, (((77 as i32)) as u32));
    }
    return is_same_mld;
    false
}

