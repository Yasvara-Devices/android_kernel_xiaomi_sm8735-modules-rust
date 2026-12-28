// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mlme_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/mlme_objmgr/dispatcher/src/wlan_vdev_mlme_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn mlme_vdev_obj_create_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_mlme: *mut pdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mlme_obj);
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut status: u32 = 0 as u32;
    '__lbl_init_failed: {
        '__lbl_cm_sm_create_failed: {
            '__lbl_ext_hdl_create_failed: {
                '__lbl_ext_hdl_post_create_failed: {
                    if (!(!(vdev).is_null())) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  VDEV is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    pdev = wlan_vdev_get_pdev(vdev);
                    if (!(!(pdev).is_null())) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PDEV is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    psoc = wlan_pdev_get_psoc(pdev);
                    if (!(!(psoc).is_null())) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    txops = wlan_mlme_get_lmac_tx_ops(psoc);
                    if (((!(!(txops).is_null()))) || ((!(((*(txops)).psoc_vdev_rsp_timer_inuse).is_some())))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mlme txrx_ops PSOC_%d\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
                        return (((16 as i32)) as u32);
                    }
                    status = (((*(txops)).psoc_vdev_rsp_timer_inuse).unwrap_unchecked())(psoc, wlan_vdev_get_id(vdev));
                    if (((0 as u32)) != (status)) {
                        if ((status) == ((((6 as i32)) as u32))) {
                            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Go through, since timer initializes later.\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        } else {
                            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The vdev response is pending for VDEV_%d status:%d\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), status);
                            return (((16 as i32)) as u32);
                        }
                    }
                    pdev_mlme = wlan_pdev_mlme_get_cmpt_obj(pdev);
                    if (!(!(pdev_mlme).is_null())) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV MLME is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    vdev_mlme = ((__qdf_mem_malloc((1024u64), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8), (((95 as i32)) as u32))) as *mut vdev_mlme_obj);
                    if (!(!(vdev_mlme).is_null())) {
                        return (((2 as i32)) as u32);
                    }
                    wlan_minidump_log(((vdev_mlme) as *mut core::ffi::c_void), (1024u64), ((psoc) as *mut core::ffi::c_void), (((57 as i32)) as u32), ((b"vdev_mlme\0".as_ptr()) as *const u8));
                    (*(vdev_mlme)).vdev = vdev;
                    if (((((*(pdev_mlme)).mlme_register_ops).unwrap_unchecked())(vdev_mlme)) != ((0 as u32))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callbacks registration is failed\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        break '__lbl_init_failed;
                    }
                    if ((mlme_vdev_sm_create(vdev_mlme)) != ((0 as u32))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME creation failed\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        break '__lbl_init_failed;
                    }
                    if (((0 as u32)) != (wlan_cm_init(vdev_mlme))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM SM create failed\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        break '__lbl_cm_sm_create_failed;
                    }
                    if ((mlme_vdev_ops_ext_hdl_create(vdev_mlme)) != ((0 as u32))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Legacy vdev object creation failed\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        break '__lbl_ext_hdl_create_failed;
                    }
                    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(vdev_mlme)).ml_reconfig_timer)) as *mut __qdf_timer_t), Some(mlme_vdev_reconfig_timer_cb), ((vdev_mlme) as *mut core::ffi::c_void), (((1 as i32)) as u32));
                    wlan_objmgr_vdev_component_obj_attach(vdev, (0 as u32), ((vdev_mlme) as *mut core::ffi::c_void), (0 as u32));
                    if ((mlme_vdev_ops_ext_hdl_post_create(vdev_mlme)) != ((0 as u32))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Legacy vdev object post creation failed\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                        break '__lbl_ext_hdl_post_create_failed;
                    }
                    qdf_mem_set((((((&raw mut (((*(vdev_mlme)).mgmt).rate_info).ratemask_params)) as *mut vdev_ratemask_params)) as *mut core::ffi::c_void), (((80 as u64)) as u32), (((255 as i32)) as u32));
                    return (0 as u32);
                } // label: ext_hdl_post_create_failed
                qdf_timer_free((((&raw mut (*(vdev_mlme)).ml_reconfig_timer)) as *mut __qdf_timer_t));
                mlme_vdev_ops_ext_hdl_destroy(vdev_mlme);
                wlan_objmgr_vdev_component_obj_detach(vdev, (0 as u32), ((vdev_mlme) as *mut core::ffi::c_void));
            } // label: ext_hdl_create_failed
            wlan_cm_deinit(vdev_mlme);
        } // label: cm_sm_create_failed
        mlme_vdev_sm_destroy(vdev_mlme);
    } // label: init_failed
    wlan_minidump_remove(((vdev_mlme) as *mut core::ffi::c_void), (1024u64), ((psoc) as *mut core::ffi::c_void), (((57 as i32)) as u32), ((b"vdev_mlme\0".as_ptr()) as *const u8));
    __qdf_mem_free(((vdev_mlme) as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 162
unsafe extern "C" fn mlme_vdev_obj_destroy_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  VDEV is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV MLME component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC object is NULL\0".as_ptr()) as *const u8), ((b"mlme_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_timer_free((((&raw mut (*(vdev_mlme)).ml_reconfig_timer)) as *mut __qdf_timer_t));
    wlan_cm_deinit(vdev_mlme);
    mlme_vdev_sm_destroy(vdev_mlme);
    mlme_vdev_ops_ext_hdl_destroy(vdev_mlme);
    wlan_objmgr_vdev_component_obj_detach(vdev, (0 as u32), ((vdev_mlme) as *mut core::ffi::c_void));
    wlan_minidump_remove(((vdev_mlme) as *mut core::ffi::c_void), (1024u64), ((psoc) as *mut core::ffi::c_void), (((57 as i32)) as u32), ((b"vdev_mlme\0".as_ptr()) as *const u8));
    __qdf_mem_free(((vdev_mlme) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 202
unsafe extern "C" fn mlme_scan_serialization_comp_info_cb(mut vdev: *mut wlan_objmgr_vdev, mut comp_info: *mut wlan_serialization_rules_info, mut cmd: *mut wlan_serialization_command) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut scan_start_req: *mut scan_start_request = (((*(cmd)).umac_cmd) as *mut scan_start_request);
    let mut status: u32 = 0 as u32;
    if (((!(!(comp_info).is_null()))) || ((!(!(vdev).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: comp_info or vdev is NULL\0".as_ptr()) as *const u8), ((b"mlme_scan_serialization_comp_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"mlme_scan_serialization_comp_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(scan_start_req).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan start request is null\0".as_ptr()) as *const u8), ((b"mlme_scan_serialization_comp_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    ((*(comp_info)).scan_info).is_scan_for_connect = ((0 as i32)) != 0;
    if (((((*(cmd)).cmd_type) == ((0 as u32)))) && (((((*(scan_start_req)).scan_req).scan_type) == ((((4 as i32)) as u32))))) {
        ((*(comp_info)).scan_info).is_scan_for_connect = ((1 as i32)) != 0;
    }
    ((*(comp_info)).scan_info).is_mlme_op_in_progress = ((0 as i32)) != 0;
    status = wlan_util_is_pdev_scan_allowed(pdev, (((46 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        ((*(comp_info)).scan_info).is_mlme_op_in_progress = ((1 as i32)) != 0;
    }
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    status = mlme_psoc_ext_enable_cb(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register enable mlme ext param handler cb\0".as_ptr()) as *const u8), ((b"wlan_mlme_psoc_enable\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_serialization_register_comp_info_cb(psoc, (0 as u32), (0 as u32), Some(mlme_scan_serialization_comp_info_cb));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Serialize scan cmd register failed\0".as_ptr()) as *const u8), ((b"wlan_mlme_psoc_enable\0".as_ptr()) as *const u8));
        mlme_psoc_ext_disable_cb(psoc);
        return status;
    }
    tx_ops = wlan_mlme_get_lmac_tx_ops(psoc);
    if ((!(tx_ops).is_null()) && (((*(tx_ops)).vdev_mlme_attach).is_some())) {
        (((*(tx_ops)).vdev_mlme_attach).unwrap_unchecked())(psoc);
    }
    return status;
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_mlme_tx_ops = wlan_mlme_get_lmac_tx_ops(psoc);
    if ((!(tx_ops).is_null()) && (((*(tx_ops)).vdev_mlme_detach).is_some())) {
        (((*(tx_ops)).vdev_mlme_detach).unwrap_unchecked())(psoc);
    }
    status = wlan_serialization_deregister_comp_info_cb(psoc, (0 as u32), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Serialize scan cmd deregister failed\0".as_ptr()) as *const u8), ((b"wlan_mlme_psoc_disable\0".as_ptr()) as *const u8));
    }
    status = mlme_psoc_ext_disable_cb(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister enable mlme ext param hdl cb\0".as_ptr()) as *const u8), ((b"wlan_mlme_psoc_disable\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_init() -> u32 {
    if ((wlan_objmgr_register_vdev_create_handler((0 as u32), Some(mlme_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_vdev_destroy_handler((0 as u32), Some(mlme_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        if ((wlan_objmgr_unregister_vdev_create_handler((0 as u32), Some(mlme_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
            return (((16 as i32)) as u32);
        }
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_deinit() -> u32 {
    if ((wlan_objmgr_unregister_vdev_create_handler((0 as u32), Some(mlme_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_vdev_destroy_handler((0 as u32), Some(mlme_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_send_set_mac_addr(mut mac_addr: qdf_mac_addr, mut mld_addr: qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return mlme_vdev_ops_send_set_mac_address(mac_addr, mld_addr, vdev);
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_notify_set_mac_addr_response(mut vdev: *mut wlan_objmgr_vdev, mut resp_status: u8) {
    if wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev) {
        wlan_mlo_mgr_link_switch_set_mac_addr_resp(vdev, resp_status);
        return;
    }
    if wlan_vdev_mlme_is_mlo_link_rejection_in_progress(vdev) {
        wlan_mlo_mgr_link_rej_set_mac_addr_resp(vdev, resp_status);
        return;
    }
    mlme_vdev_mgr_notify_set_mac_addr_response(wlan_vdev_get_id(vdev), resp_status);
}

