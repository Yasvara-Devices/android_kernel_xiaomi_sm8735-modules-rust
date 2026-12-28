// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cmn_mlme_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/mlme_objmgr/dispatcher/src/wlan_cmn_mlme_main.c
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
    #[unsafe(no_mangle)]
    pub static mut glbl_ops: *mut mlme_ext_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_ext_ops);
    #[unsafe(no_mangle)]
    pub static mut glbl_ops_cb: Option<unsafe extern "C" fn() -> *mut mlme_ext_ops> = None;
    #[unsafe(no_mangle)]
    pub static mut glbl_cm_ops: *mut mlme_cm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_cm_ops);
    #[unsafe(no_mangle)]
    pub static mut glbl_cm_ops_cb: Option<unsafe extern "C" fn() -> *mut mlme_cm_ops> = None;
    #[unsafe(no_mangle)]
    pub static mut glbl_twt_ops: *mut mlme_twt_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_twt_ops);
    #[unsafe(no_mangle)]
    pub static mut glbl_twt_ops_cb: Option<unsafe extern "C" fn() -> *mut mlme_twt_ops> = None;
    #[unsafe(no_mangle)]
    pub static mut glbl_vdev_mgr_ops: *mut mlme_vdev_mgr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vdev_mgr_ops);
    #[unsafe(no_mangle)]
    pub static mut glbl_vdev_mgr_ops_cb: Option<unsafe extern "C" fn() -> *mut mlme_vdev_mgr_ops> = None;
}
pub use __globals::glbl_ops;
pub use __globals::glbl_ops_cb;
pub use __globals::glbl_cm_ops;
pub use __globals::glbl_cm_ops_cb;
pub use __globals::glbl_twt_ops;
pub use __globals::glbl_twt_ops_cb;
pub use __globals::glbl_vdev_mgr_ops;
pub use __globals::glbl_vdev_mgr_ops_cb;

// source line 41
unsafe extern "C" fn mlme_cm_ops_init() {
    if (glbl_cm_ops_cb).is_some() {
        glbl_cm_ops = ((glbl_cm_ops_cb).unwrap_unchecked())();
    }
}

// source line 47
unsafe extern "C" fn mlme_cm_ops_deinit() {
    if (glbl_cm_ops_cb).is_some() {
        glbl_cm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_cm_ops);
    }
}

// source line 56
unsafe extern "C" fn mlme_vdev_mgr_ops_init() {
    if (glbl_vdev_mgr_ops_cb).is_some() {
        glbl_vdev_mgr_ops = ((glbl_vdev_mgr_ops_cb).unwrap_unchecked())();
    }
}

// source line 62
unsafe extern "C" fn mlme_vdev_mgr_ops_deinit() {
    if (glbl_vdev_mgr_ops_cb).is_some() {
        glbl_vdev_mgr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vdev_mgr_ops);
    }
}

// source line 68
unsafe extern "C" fn mlme_twt_ops_init() {
    if (glbl_twt_ops_cb).is_some() {
        glbl_twt_ops = ((glbl_twt_ops_cb).unwrap_unchecked())();
    }
}

// source line 74
unsafe extern "C" fn mlme_twt_ops_deinit() {
    if (glbl_twt_ops_cb).is_some() {
        glbl_twt_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_twt_ops);
    }
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cmn_mlme_init() -> u32 {
    let mut status: u32 = wlan_psoc_mlme_init();
    if ((status) != ((0 as u32))) {
        return status;
    }
    status = wlan_pdev_mlme_init();
    if ((status) != ((0 as u32))) {
        return status;
    }
    status = wlan_vdev_mlme_init();
    if ((status) != ((0 as u32))) {
        return status;
    }
    if (glbl_ops_cb).is_some() {
        glbl_ops = ((glbl_ops_cb).unwrap_unchecked())();
    }
    mlme_cm_ops_init();
    mlme_vdev_mgr_ops_init();
    mlme_twt_ops_init();
    return (0 as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cmn_mlme_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    mlme_twt_ops_deinit();
    mlme_vdev_mgr_ops_deinit();
    mlme_cm_ops_deinit();
    status = wlan_vdev_mlme_deinit();
    if ((status) != ((0 as u32))) {
        return status;
    }
    status = wlan_pdev_mlme_deinit();
    if ((status) != ((0 as u32))) {
        return status;
    }
    status = wlan_psoc_mlme_deinit();
    if ((status) != ((0 as u32))) {
        return status;
    }
    return (0 as u32);
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_psoc_ops_ext_hdl_create(mut psoc_mlme: *mut psoc_mlme_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_psoc_ext_hdl_create).is_some())) {
        ret = (((*(glbl_ops)).mlme_psoc_ext_hdl_create).unwrap_unchecked())(psoc_mlme);
    }
    return ret;
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_psoc_ext_enable_cb(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_psoc_ext_hdl_enable).is_some())) {
        ret = (((*(glbl_ops)).mlme_psoc_ext_hdl_enable).unwrap_unchecked())(psoc);
    }
    return ret;
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_psoc_ext_disable_cb(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_psoc_ext_hdl_disable).is_some())) {
        ret = (((*(glbl_ops)).mlme_psoc_ext_hdl_disable).unwrap_unchecked())(psoc);
    }
    return ret;
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_psoc_ops_ext_hdl_destroy(mut psoc_mlme: *mut psoc_mlme_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_psoc_ext_hdl_destroy).is_some())) {
        ret = (((*(glbl_ops)).mlme_psoc_ext_hdl_destroy).unwrap_unchecked())(psoc_mlme);
    }
    return ret;
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_pdev_ops_ext_hdl_create(mut pdev_mlme: *mut pdev_mlme_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_pdev_ext_hdl_create).is_some())) {
        ret = (((*(glbl_ops)).mlme_pdev_ext_hdl_create).unwrap_unchecked())(pdev_mlme);
    }
    return ret;
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_pdev_ops_ext_hdl_destroy(mut pdev_mlme: *mut pdev_mlme_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_pdev_ext_hdl_destroy).is_some())) {
        ret = (((*(glbl_ops)).mlme_pdev_ext_hdl_destroy).unwrap_unchecked())(pdev_mlme);
    }
    return ret;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_ext_hdl_create(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_ext_hdl_create).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_ext_hdl_create).unwrap_unchecked())(vdev_mlme);
    }
    return ret;
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_ext_hdl_post_create(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_ext_hdl_post_create).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_ext_hdl_post_create).unwrap_unchecked())(vdev_mlme);
    }
    return ret;
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_ext_hdl_destroy(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_ext_hdl_destroy).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_ext_hdl_destroy).unwrap_unchecked())(vdev_mlme);
    }
    return ret;
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_start_fw_send(mut vdev: *mut wlan_objmgr_vdev, mut restart: u8) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_start_fw_send).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_start_fw_send).unwrap_unchecked())(vdev, restart);
    }
    return ret;
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_multivdev_restart_fw_cmd_send(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_multivdev_restart_fw_send).is_some())) {
        ret = (((*(glbl_ops)).mlme_multivdev_restart_fw_send).unwrap_unchecked())(pdev);
    }
    return ret;
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_stop_fw_send(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_stop_fw_send).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_stop_fw_send).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_down_fw_send(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_down_fw_send).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_down_fw_send).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_enqueue_exp_ser_cmd(mut vdev_mlme: *mut vdev_mlme_obj, mut cmd_type: u8) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_enqueue_exp_cmd).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_enqueue_exp_cmd).unwrap_unchecked())(vdev_mlme, cmd_type);
    }
    return ret;
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_ext_hdl_delete_rsp(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut vdev_delete_response) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_ext_delete_rsp).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_ext_delete_rsp).unwrap_unchecked())(psoc, rsp);
    }
    return ret;
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_ext_hdl_multivdev_restart_resp(mut psoc: *mut wlan_objmgr_psoc, mut resp: *mut multi_vdev_restart_resp) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_multi_vdev_restart_resp).is_some())) {
        ret = (((*(glbl_ops)).mlme_multi_vdev_restart_resp).unwrap_unchecked())(psoc, resp);
    }
    return ret;
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_ext_hdl_create(mut vdev: *mut wlan_objmgr_vdev, mut ext_cm_ptr: *mut *mut cm_ext_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_hdl_create_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_hdl_create_cb).unwrap_unchecked())(vdev, ext_cm_ptr);
    }
    return ret;
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_ext_hdl_destroy(mut vdev: *mut wlan_objmgr_vdev, mut ext_cm_ptr: *mut cm_ext_obj) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_hdl_destroy_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_hdl_destroy_cb).unwrap_unchecked())(vdev, ext_cm_ptr);
    }
    return ret;
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_connect_start_ind(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_connect_start_ind_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_connect_start_ind_cb).unwrap_unchecked())(vdev, req);
    }
    return ret;
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_ext_hdl_get_acs_in_progress(mut vdev: *mut wlan_objmgr_vdev, mut acs_in_progress: *mut bool) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_ext_get_acs_inprogress).is_some())) {
        ret = (((*(glbl_ops)).mlme_ext_get_acs_inprogress).unwrap_unchecked())(vdev, acs_in_progress);
    }
    return ret;
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_bss_select_ind(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req) -> u32 {
    let mut ret: u32 = (((11 as i32)) as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_bss_select_ind_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_bss_select_ind_cb).unwrap_unchecked())(vdev, req);
    }
    return ret;
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_bss_peer_create_req(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr, mut mld_mac: *mut qdf_mac_addr, mut is_assoc_link: bool) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_bss_peer_create_req_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_bss_peer_create_req_cb).unwrap_unchecked())(vdev, peer_mac, mld_mac, is_assoc_link);
    }
    return ret;
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_connect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_connect_req_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_connect_req_cb).unwrap_unchecked())(vdev, req);
    }
    return ret;
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_roam_start_ind(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_roam_req) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_roam_start_ind_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_roam_start_ind_cb).unwrap_unchecked())(vdev, req);
    }
    return ret;
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_rso_stop_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (((11 as i32)) as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_rso_stop_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_rso_stop_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_reassoc_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_reassoc_req) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_reassoc_req_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_reassoc_req_cb).unwrap_unchecked())(vdev, req);
    }
    return ret;
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_connect_active_notify(mut vdev_id: u8) {
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_connect_active_notify_cb).is_some())) {
        (((*(glbl_cm_ops)).mlme_cm_connect_active_notify_cb).unwrap_unchecked())(vdev_id);
    }
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_connect_complete_ind(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_connect_complete_ind_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_connect_complete_ind_cb).unwrap_unchecked())(vdev, rsp);
    }
    return ret;
}

// source line 431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_disconnect_start_ind(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_disconnect_req) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_disconnect_start_ind_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_disconnect_start_ind_cb).unwrap_unchecked())(vdev, req);
    }
    return ret;
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_disconnect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_disconnect_req_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_disconnect_req_cb).unwrap_unchecked())(vdev, req);
    }
    return ret;
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_bss_peer_delete_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_bss_peer_delete_req_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_bss_peer_delete_req_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_force_bss_peer_delete_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_force_bss_peer_delete_req_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_force_bss_peer_delete_req_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_disconnect_complete_ind(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_disconnect_complete_ind_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_disconnect_complete_ind_cb).unwrap_unchecked())(vdev, rsp);
    }
    return ret;
}

// source line 485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_vdev_down_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_cm_ext_vdev_down_req_cb).is_some())) {
        ret = (((*(glbl_ops)).mlme_cm_ext_vdev_down_req_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_connect_complete(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_connect_complete_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_connect_complete_cb).unwrap_unchecked())(vdev, rsp);
    }
    return ret;
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_failed_candidate_ind(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_failed_candidate_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_failed_candidate_cb).unwrap_unchecked())(vdev, rsp);
    }
    return ret;
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_update_id_and_src(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut cm_id: u32) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_update_id_and_src_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_update_id_and_src_cb).unwrap_unchecked())(vdev, source, cm_id);
    }
    return ret;
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_disconnect_complete(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_disconnect_complete_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_disconnect_complete_cb).unwrap_unchecked())(vdev, rsp);
    }
    return ret;
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_disconnect_start_ind(mut vdev: *mut wlan_objmgr_vdev, mut source: u32) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_disconnect_start_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_disconnect_start_cb).unwrap_unchecked())(vdev, source);
    }
    return ret;
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_get_vendor_handoff_params(mut psoc: *mut wlan_objmgr_psoc, mut vendor_handoff_context: *mut core::ffi::c_void) -> u32 {
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_get_vendor_handoff_params_cb).is_some())) {
        return (((*(glbl_cm_ops)).mlme_cm_get_vendor_handoff_params_cb).unwrap_unchecked())(psoc, vendor_handoff_context);
    }
    return (((16 as i32)) as u32);
}

// source line 569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_roam_sync_ind(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_roam_sync_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_roam_sync_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_pmksa_candidate_notify(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr, mut index: i32, mut preauth: bool) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_pmksa_candidate_notify_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_pmksa_candidate_notify_cb).unwrap_unchecked())(vdev, bssid, index, preauth);
    }
    return ret;
}

// source line 594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_send_keys(mut vdev: *mut wlan_objmgr_vdev, mut key_index: u8, mut pairwise: bool, mut cipher_type: u32) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_send_keys_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_send_keys_cb).unwrap_unchecked())(vdev, key_index, pairwise, cipher_type);
    }
    return ret;
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_link_reconfig_notify(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (((4 as i32)) as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_link_reconfig_notify_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_link_reconfig_notify_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_roam_start_ind(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_roam_start_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_roam_start_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_roam_abort_ind(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_roam_abort_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_roam_abort_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_roam_complete(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_roam_cmpl_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_roam_cmpl_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_roam_rt_stats(mut roam_stats: *mut roam_stats_event, mut idx: u8) {
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_roam_rt_stats_cb).is_some())) {
        (((*(glbl_cm_ops)).mlme_cm_roam_rt_stats_cb).unwrap_unchecked())(roam_stats, idx);
    }
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_osif_roam_get_scan_params(mut vdev: *mut wlan_objmgr_vdev, mut scan_ie: *mut element_info, mut dot11mode_filter: *mut u32) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_cm_ops).is_null()) && (((*(glbl_cm_ops)).mlme_cm_roam_get_scan_ie_cb).is_some())) {
        ret = (((*(glbl_cm_ops)).mlme_cm_roam_get_scan_ie_cb).unwrap_unchecked())(vdev, scan_ie, dot11mode_filter);
    }
    return ret;
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_osif_cm_cb(mut osif_cm_ops: Option<unsafe extern "C" fn() -> *mut mlme_cm_ops>) {
    glbl_cm_ops_cb = osif_cm_ops;
}

// source line 717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_osif_twt_cb(mut osif_twt_ops: Option<unsafe extern "C" fn() -> *mut mlme_twt_ops>) {
    glbl_twt_ops_cb = osif_twt_ops;
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_ops_register_cb(mut ops_cb: Option<unsafe extern "C" fn() -> *mut mlme_ext_ops>) {
    glbl_ops_cb = ops_cb;
}

// source line 727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_send_scan_done_complete_cb(mut vdev_id: u8) {
    if ((!(glbl_vdev_mgr_ops).is_null()) && (((*(glbl_vdev_mgr_ops)).mlme_vdev_mgr_send_scan_done_complete_cb).is_some())) {
        (((*(glbl_vdev_mgr_ops)).mlme_vdev_mgr_send_scan_done_complete_cb).unwrap_unchecked())(vdev_id);
    }
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_max_chan_switch_is_set(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut phy_config: *mut psoc_phy_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_phy_config);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    phy_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).phy_config)) as *mut psoc_phy_config);
    return (psoc_phy_config::__bf_get_max_chan_switch_ie(((phy_config) as *const psoc_phy_config))) != 0;
}

// source line 752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_osif_vdev_mgr_cb(mut mlme_vdev_mgr_osif_ops: Option<unsafe extern "C" fn() -> *mut mlme_vdev_mgr_ops>) {
    glbl_vdev_mgr_ops_cb = mlme_vdev_mgr_osif_ops;
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_ops_send_set_mac_address(mut mac_addr: qdf_mac_addr, mut mld_addr: qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (((16 as i32)) as u32);
    if ((!(glbl_ops).is_null()) && (((*(glbl_ops)).mlme_vdev_send_set_mac_addr).is_some())) {
        ret = (((*(glbl_ops)).mlme_vdev_send_set_mac_addr).unwrap_unchecked())(mac_addr, mld_addr, vdev);
    }
    return ret;
}

// source line 772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_mgr_notify_set_mac_addr_response(mut vdev_id: u8, mut resp_status: u8) {
    if ((!(glbl_vdev_mgr_ops).is_null()) && (((*(glbl_vdev_mgr_ops)).mlme_vdev_mgr_set_mac_addr_response).is_some())) {
        (((*(glbl_vdev_mgr_ops)).mlme_vdev_mgr_set_mac_addr_response).unwrap_unchecked())(vdev_id, resp_status);
    }
}

// source line 784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_enable_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_enable_complete_event_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_enable_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_enable_complete_cb).unwrap_unchecked())(psoc, event, context);
    }
    return ret;
}

// source line 798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_disable_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_disable_complete_event_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_disable_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_disable_complete_cb).unwrap_unchecked())(psoc, event, context);
    }
    return ret;
}

// source line 812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_ack_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_ack_complete_event_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_ack_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_ack_complete_cb).unwrap_unchecked())(psoc, event, context);
    }
    return ret;
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_setup_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event, mut renego: bool) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_setup_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_setup_complete_cb).unwrap_unchecked())(psoc, event, renego);
    }
    return ret;
}

// source line 840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_teardown_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_del_dialog_complete_event_param) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_teardown_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_teardown_complete_cb).unwrap_unchecked())(psoc, event);
    }
    return ret;
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_pause_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_pause_dialog_complete_event_param) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_pause_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_pause_complete_cb).unwrap_unchecked())(psoc, event);
    }
    return ret;
}

// source line 864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_resume_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_resume_dialog_complete_event_param) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_resume_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_resume_complete_cb).unwrap_unchecked())(psoc, event);
    }
    return ret;
}

// source line 876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_nudge_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_nudge_dialog_complete_event_param) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_nudge_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_nudge_complete_cb).unwrap_unchecked())(psoc, event);
    }
    return ret;
}

// source line 888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_osif_notify_complete_ind(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_notify_event_param) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_notify_complete_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_notify_complete_cb).unwrap_unchecked())(psoc, event);
    }
    return ret;
}

// source line 900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_vdev_create_notification(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_vdev_create_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_vdev_create_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_twt_vdev_destroy_notification(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((!(glbl_twt_ops).is_null()) && (((*(glbl_twt_ops)).mlme_twt_vdev_destroy_cb).is_some())) {
        ret = (((*(glbl_twt_ops)).mlme_twt_vdev_destroy_cb).unwrap_unchecked())(vdev);
    }
    return ret;
}

// source line 923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_vdev_reconfig_timer_cb(mut arg: *mut core::ffi::c_void) {
    let mut vdev_mlme: *mut vdev_mlme_obj = ((arg) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        return;
    }
    if ((!((*(vdev_mlme)).ops).is_null()) && (((*((*(vdev_mlme)).ops)).mlme_vdev_reconfig_timer_complete).is_some())) {
        (((*((*(vdev_mlme)).ops)).mlme_vdev_reconfig_timer_complete).unwrap_unchecked())(vdev_mlme);
    }
}

// source line 936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_mlo_is_reconfig_reassoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut mlo_config: *mut psoc_mlo_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlo_config);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    mlo_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).mlo_config)) as *mut psoc_mlo_config);
    return ((*(mlo_config)).reconfig_reassoc_en) != 0;
}

