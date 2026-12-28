// ===========================================================================
// LAYER 1: Module Core Logic — wlan_psoc_mlme_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/src/wlan_psoc_mlme_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_psoc_mlme_get_11be_capab: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_psoc_mlme_get_11be_capab ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_psoc_mlme_set_11be_capab: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_psoc_mlme_set_11be_capab ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_psoc_mlme_get_cmpt_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_psoc_mlme_get_cmpt_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_psoc_mlme_get_ext_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_psoc_mlme_get_ext_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_psoc_mlme_set_ext_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_psoc_mlme_set_ext_hdl ; .previous");

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_mlme_get_11be_capab(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut psoc_mlme: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_mlme is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_mlme_get_11be_capab\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(val)) = (psoc_phy_config::__bf_get_eht_cap((((&raw mut ((*(psoc_mlme)).psoc_cfg).phy_config)) as *const psoc_phy_config))) != 0;
    return (0 as u32);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_mlme_set_11be_capab(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_mlme: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_mlme is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_mlme_set_11be_capab\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    { let __bp = (((&raw mut ((*(psoc_mlme)).psoc_cfg).phy_config)) as *mut psoc_phy_config); let __old = psoc_phy_config::__bf_get_eht_cap(__bp as *const psoc_phy_config); let __nv = (__old & (((((val) as i32)) as u32))); psoc_phy_config::__bf_set_eht_cap(__bp, __nv); __nv };
    return (0 as u32);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_mlme_get_cmpt_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut psoc_mlme_obj {
    let mut psoc_mlme: *mut psoc_mlme_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (0 as u32))) as *mut psoc_mlme_obj);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC MLME component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_mlme_get_cmpt_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    }
    return psoc_mlme;
}

// source line 83
unsafe extern "C" fn wlan_mlme_psoc_peer_trans_hist_remove_back(mut peer_history: *mut qdf_list_s) {
    let mut peer_trans_entry: *mut wlan_peer_tbl_trans_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_tbl_trans_entry);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_list_remove_back(peer_history, (((&raw mut (node))) as *mut *mut list_head));
    peer_trans_entry = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_peer_tbl_trans_entry) };
    __qdf_mem_free(((peer_trans_entry) as *mut core::ffi::c_void));
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_psoc_peer_tbl_trans_add_entry(mut psoc: *mut wlan_objmgr_psoc, mut peer_trans_entry: *mut wlan_peer_tbl_trans_entry) -> u32 {
    let mut psoc_mlme: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut peer_hist_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    psoc_mlme = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC MLME component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_psoc_peer_tbl_trans_add_entry\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_psoc_obj_lock(psoc);
    peer_hist_list = (((&raw mut (*(psoc_mlme)).peer_history_list)) as *mut qdf_list_s);
    if ((qdf_list_size(peer_hist_list)) == ((((256 as i32)) as u32))) {
        wlan_mlme_psoc_peer_trans_hist_remove_back(peer_hist_list);
    }
    status = qdf_list_insert_front(peer_hist_list, (((&raw mut (*(peer_trans_entry)).node)) as *mut list_head));
    wlan_psoc_obj_unlock(psoc);
    return status;
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_psoc_flush_peer_trans_history(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_mlme: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut peer_hist_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    psoc_mlme = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC MLME component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_psoc_flush_peer_trans_history\0".as_ptr()) as *const u8));
        return;
    }
    wlan_psoc_obj_lock(psoc);
    peer_hist_list = (((&raw mut (*(psoc_mlme)).peer_history_list)) as *mut qdf_list_s);
    '__kf_loop_1: while (qdf_list_size(peer_hist_list)) != 0 {
        wlan_mlme_psoc_peer_trans_hist_remove_back(peer_hist_list);
    }
    qdf_list_destroy(peer_hist_list);
    wlan_psoc_obj_unlock(psoc);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_mlme_get_ext_hdl(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_mlme_psoc_ext_obj {
    let mut psoc_mlme: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if !(psoc_mlme).is_null() {
        return (*(psoc_mlme)).ext_psoc_ptr;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_mlme_set_ext_hdl(mut psoc_mlme: *mut psoc_mlme_obj, mut psoc_ext_hdl: *mut wlan_mlme_psoc_ext_obj) {
    (*(psoc_mlme)).ext_psoc_ptr = psoc_ext_hdl;
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_set_phy_config(mut psoc: *mut wlan_objmgr_psoc, mut phy_config: *mut psoc_phy_config) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut config: *mut psoc_phy_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_phy_config);
    if (!(!(phy_config).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_config is NUll\0".as_ptr()) as *const u8), ((b"wlan_psoc_set_phy_config\0".as_ptr()) as *const u8));
        return;
    }
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).phy_config)) as *mut psoc_phy_config);
    qdf_mem_copy(((config) as *mut core::ffi::c_void), ((phy_config) as *const core::ffi::c_void), (((4u64)) as u32));
}

// source line 178
unsafe extern "C" fn mlme_init_cfg(mut psoc: *mut wlan_objmgr_psoc) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    wlan_cm_init_score_config(psoc, (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg));
    psoc_phy_config::__bf_set_max_chan_switch_ie((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).phy_config)) as *mut psoc_phy_config), (((*(cfg_psoc_get_values(psoc))).__CFG_MLME_MAX_CHAN_SWITCH_IE_ENABLE_internal) as u32));
    psoc_phy_config::__bf_set_eht_cap((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).phy_config)) as *mut psoc_phy_config), (((1 as i32)) as u32));
    (((*(mlme_psoc_obj)).psoc_cfg).mlo_config).reconfig_reassoc_en = (((*(cfg_psoc_get_values(psoc))).__CFG_MLME_MLO_RECONFIG_REASSOC_ENABLE_internal) as u8);
    wlan_minidump_log(((mlme_psoc_obj) as *mut core::ffi::c_void), (2080u64), ((psoc) as *mut core::ffi::c_void), (((49 as i32)) as u32), ((b"psoc_mlme\0".as_ptr()) as *const u8));
}

// source line 199
unsafe extern "C" fn mlme_vdev_rsp_timer_mutex_create(mut psoc: *mut wlan_objmgr_psoc) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    qdf_mutex_create((((&raw mut (*(mlme_psoc_obj)).vdev_rsp_timer_mutex)) as *mut qdf_lock_s), ((b"mlme_vdev_rsp_timer_mutex_create\0".as_ptr()) as *const u8), (208 as i32));
}

// source line 211
unsafe extern "C" fn mlme_vdev_rsp_timer_mutex_destroy(mut psoc: *mut wlan_objmgr_psoc) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    qdf_mutex_destroy((((&raw mut (*(mlme_psoc_obj)).vdev_rsp_timer_mutex)) as *mut qdf_lock_s));
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    mlme_init_cfg(psoc);
    mlme_vdev_rsp_timer_mutex_create(psoc);
    return (0 as u32);
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    mlme_vdev_rsp_timer_mutex_destroy(psoc);
    if qdf_is_recovering() {
        tgt_vdev_mgr_reset_response_timer_info(psoc);
    }
    return (0 as u32);
}

