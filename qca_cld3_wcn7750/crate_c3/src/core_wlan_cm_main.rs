// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 58
#[inline(always)]
unsafe extern "C" fn cm_req_lock_create(mut cm_ctx: *mut cnx_mgr) {
    qdf_mutex_create((((&raw mut (*(cm_ctx)).cm_req_lock)) as *mut qdf_lock_s), ((b"cm_req_lock_create\0".as_ptr()) as *const u8), (60 as i32));
}

// source line 64
#[inline(always)]
unsafe extern "C" fn cm_req_lock_destroy(mut cm_ctx: *mut cnx_mgr) {
    qdf_mutex_destroy((((&raw mut (*(cm_ctx)).cm_req_lock)) as *mut qdf_lock_s));
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_init(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut status: u32 = 0 as u32;
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (0 as u32);
    }
    (*(vdev_mlme)).cnx_mgr_ctx = ((__qdf_mem_malloc((208u64), ((b"wlan_cm_init\0".as_ptr()) as *const u8), (((80 as i32)) as u32))) as *mut cnx_mgr);
    if (!(!((*(vdev_mlme)).cnx_mgr_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*((*(vdev_mlme)).cnx_mgr_ctx)).vdev = vdev;
    status = mlme_cm_ext_hdl_create(vdev, (((&raw mut (*((*(vdev_mlme)).cnx_mgr_ctx)).ext_cm_ptr)) as *mut *mut cm_ext_obj));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free((((*(vdev_mlme)).cnx_mgr_ctx) as *mut core::ffi::c_void));
        (*(vdev_mlme)).cnx_mgr_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
        return status;
    }
    status = cm_sm_create((*(vdev_mlme)).cnx_mgr_ctx);
    if (((0 as u32)) != (status)) {
        mlme_cm_ext_hdl_destroy(vdev, (*((*(vdev_mlme)).cnx_mgr_ctx)).ext_cm_ptr);
        (*((*(vdev_mlme)).cnx_mgr_ctx)).ext_cm_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ext_obj);
        __qdf_mem_free((((*(vdev_mlme)).cnx_mgr_ctx) as *mut core::ffi::c_void));
        (*(vdev_mlme)).cnx_mgr_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
        return status;
    }
    (*((*(vdev_mlme)).cnx_mgr_ctx)).max_connect_attempts = (((10 as i32)) as u8);
    (*((*(vdev_mlme)).cnx_mgr_ctx)).connect_timeout = (((15000 as i32)) as u32);
    qdf_list_create((((&raw mut (*((*(vdev_mlme)).cnx_mgr_ctx)).req_list)) as *mut qdf_list_s), (((5 as i32)) as u32));
    cm_req_lock_create((*(vdev_mlme)).cnx_mgr_ctx);
    (*((*(vdev_mlme)).cnx_mgr_ctx)).scan_requester_id = wlan_scan_register_requester(psoc, ((b"CM\0".as_ptr()) as *mut u8), Some(wlan_cm_scan_cb), (((*(vdev_mlme)).cnx_mgr_ctx) as *mut core::ffi::c_void));
    qdf_event_create((((&raw mut (*((*(vdev_mlme)).cnx_mgr_ctx)).disconnect_complete)) as *mut qdf_evt));
    cm_req_history_init((*(vdev_mlme)).cnx_mgr_ctx);
    return (0 as u32);
}

// source line 120
unsafe extern "C" fn cm_deinit_req_list(mut cm_ctx: *mut cnx_mgr) {
    let mut prefix: u32 = 0 as u32;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
        qdf_list_remove_node((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (*(cm_req)).node)) as *mut list_head));
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: flush prefix %x\0".as_ptr()) as *const u8), ((b"cm_deinit_req_list\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id, prefix);
        if ((prefix) == ((((201326592 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(cm_ctx)).connect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            cm_free_connect_req_mem((((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
        } else {
            if ((prefix) == ((((251658240 as i32)) as u32))) {
                cm_free_roam_req_mem(((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req));
            } else {
                if ((prefix) == ((((218103808 as i32)) as u32))) {
                    { let __lp = ((&raw mut (*(cm_ctx)).disconnect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
            }
        }
        __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    }
    cm_req_lock_release(cm_ctx);
    cm_req_lock_destroy(cm_ctx);
    qdf_list_destroy((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s));
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_deinit(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut scan_requester_id: u16 = 0 as u16;
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (0 as u32);
    }
    cm_ctx = (*(vdev_mlme)).cnx_mgr_ctx;
    cm_req_history_deinit(cm_ctx);
    qdf_event_destroy((((&raw mut (*(cm_ctx)).disconnect_complete)) as *mut qdf_evt));
    scan_requester_id = (*(cm_ctx)).scan_requester_id;
    wlan_scan_unregister_requester(psoc, scan_requester_id);
    cm_deinit_req_list(cm_ctx);
    cm_sm_destroy(cm_ctx);
    mlme_cm_ext_hdl_destroy(vdev, (*(cm_ctx)).ext_cm_ptr);
    (*(cm_ctx)).ext_cm_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ext_obj);
    __qdf_mem_free(((cm_ctx) as *mut core::ffi::c_void));
    (*(vdev_mlme)).cnx_mgr_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    return (0 as u32);
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_standby_link_update_mlme_by_bssid(mut vdev: *mut wlan_objmgr_vdev, mut assoc_state: u32, mut ssid: wlan_ssid) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    let mut mlme_info: mlme_info = core::mem::zeroed::<mlme_info>();
    let mut bss_info: bss_info = core::mem::zeroed::<bss_info>();
    if (!(wlan_vdev_mlme_is_assoc_sta_vdev(vdev))) {
        return;
    }
    link_info = mlo_mgr_get_ap_link(vdev);
    if (!(!(link_info).is_null())) {
        return;
    }
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                break '__kf_loop_1;
            }
            if (((((*(link_info)).vdev_id) as i32)) == ((255 as i32))) {
                (mlme_info).assoc_state = assoc_state;
                qdf_copy_macaddr((((&raw mut (bss_info).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                (bss_info).freq = (((*((*(link_info)).link_chan_info)).ch_freq) as u32);
                ((bss_info).ssid).length = (ssid).length;
                qdf_mem_copy((((((&raw mut ((bss_info).ssid).ssid)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut (ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((bss_info).ssid).length) as u32));
                wlan_scan_update_mlme_by_bssinfo(wlan_vdev_get_pdev(vdev), (((&raw mut (bss_info))) as *mut bss_info), (((&raw mut (mlme_info))) as *mut mlme_info));
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

