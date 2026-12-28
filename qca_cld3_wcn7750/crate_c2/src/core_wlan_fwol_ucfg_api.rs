// ===========================================================================
// LAYER 1: Module Core Logic — wlan_fwol_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/src/wlan_fwol_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = fwol_cfg_on_psoc_enable(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize FWOL CFG\0".as_ptr()) as *const u8), ((b"ucfg_fwol_psoc_open\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_psoc_close(mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    tgt_fwol_register_ev_handler(psoc);
    return (0 as u32);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) {
    tgt_fwol_unregister_ev_handler(psoc);
}

// source line 68
unsafe extern "C" fn fwol_psoc_object_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = ((__qdf_mem_malloc((1480u64), ((b"fwol_psoc_object_created_notification\0".as_ptr()) as *const u8), (((73 as i32)) as u32))) as *mut wlan_fwol_psoc_obj);
    if (!(!(fwol_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((29 as i32)) as u32), ((fwol_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc_ctx with psoc\0".as_ptr()) as *const u8), ((b"fwol_psoc_object_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((fwol_obj) as *mut core::ffi::c_void));
        return status;
    }
    tgt_fwol_register_rx_ops((((&raw mut (*(fwol_obj)).rx_ops)) as *mut wlan_fwol_rx_ops));
    target_if_fwol_register_tx_ops((((&raw mut (*(fwol_obj)).tx_ops)) as *mut wlan_fwol_tx_ops));
    return status;
}

// source line 102
unsafe extern "C" fn fwol_psoc_object_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut status: u32 = 0 as u32;
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((29 as i32)) as u32), ((fwol_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc_ctx from psoc\0".as_ptr()) as *const u8), ((b"fwol_psoc_object_destroyed_notification\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_mem_free(((fwol_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_init() -> u32 {
    let mut status: u32 = wlan_objmgr_register_psoc_create_handler((((29 as i32)) as u32), Some(fwol_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register psoc create handle\0".as_ptr()) as *const u8), ((b"ucfg_fwol_init\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_objmgr_register_psoc_destroy_handler((((29 as i32)) as u32), Some(fwol_psoc_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register psoc create handle\0".as_ptr()) as *const u8), ((b"ucfg_fwol_init\0".as_ptr()) as *const u8));
        wlan_objmgr_unregister_psoc_create_handler((((29 as i32)) as u32), Some(fwol_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return status;
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_deinit() {
    let mut status: u32 = wlan_objmgr_unregister_psoc_destroy_handler((((29 as i32)) as u32), Some(fwol_psoc_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister psoc destroy handle\0".as_ptr()) as *const u8), ((b"ucfg_fwol_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((29 as i32)) as u32), Some(fwol_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister psoc create handle\0".as_ptr()) as *const u8), ((b"ucfg_fwol_deinit\0".as_ptr()) as *const u8));
    }
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_thermal_register_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb: *mut fwol_thermal_callbacks) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_thermal_register_callbacks\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(fwol_obj)).thermal_cbs = (*(cb));
    return (0 as u32);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_thermal_unregister_callbacks(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_thermal_unregister_callbacks\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (*(fwol_obj)).thermal_cbs)) as *mut fwol_thermal_callbacks)) as *mut core::ffi::c_void), (((8u64)) as u32));
    return (0 as u32);
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_thermal_get_target_level(mut psoc: *mut wlan_objmgr_psoc, mut level: *mut u32) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_thermal_get_target_level\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(level)) = ((*(fwol_obj)).thermal_throttle).level;
    return (0 as u32);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_coex_config_params(mut psoc: *mut wlan_objmgr_psoc, mut coex_config: *mut wlan_fwol_coex_config) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_coex_config_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(coex_config)) = ((*(fwol_obj)).cfg).coex_config;
    return (0 as u32);
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_thermal_temp(mut psoc: *mut wlan_objmgr_psoc, mut thermal_info: *mut wlan_fwol_thermal_temp) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_thermal_temp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(thermal_info)) = ((*(fwol_obj)).cfg).thermal_temp_cfg;
    return (0 as u32);
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_ddr_bwm_config(mut psoc: *mut wlan_objmgr_psoc, mut ddr_bwm_info: *mut wlan_fwol_bwm_params) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_ddr_bwm_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(ddr_bwm_info)) = ((*(fwol_obj)).cfg).bwm_params_cfg;
    return (0 as u32);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_is_neighbor_report_req_supported(mut psoc: *mut wlan_objmgr_psoc, mut neighbor_report_req: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_is_neighbor_report_req_supported\0".as_ptr()) as *const u8));
        (*(neighbor_report_req)) = (!((!(((((((*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_11K_ENABLE_BITMASK_internal) as i32)) & ((1 as i32)))) != 0))));
        return (((16 as i32)) as u32);
    }
    (*(neighbor_report_req)) = (!((!(((((((*(fwol_obj)).cfg).neighbor_report_cfg).enable_bitmask) & ((((1 as i32)) as u32)))) != 0))));
    return (0 as u32);
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_ie_allowlist(mut psoc: *mut wlan_objmgr_psoc, mut ie_allowlist: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_ie_allowlist\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(ie_allowlist)) = (((*(fwol_obj)).cfg).ie_allowlist_cfg).ie_allowlist;
    return (0 as u32);
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_set_ie_allowlist(mut psoc: *mut wlan_objmgr_psoc, mut ie_allowlist: bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_set_ie_allowlist\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (((*(fwol_obj)).cfg).ie_allowlist_cfg).ie_allowlist = ie_allowlist;
    return (0 as u32);
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_ani_enabled(mut psoc: *mut wlan_objmgr_psoc, mut ani_enabled: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_ani_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(ani_enabled)) = ((*(fwol_obj)).cfg).ani_enabled;
    return (0 as u32);
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_pcie_config(mut psoc: *mut wlan_objmgr_psoc, mut pcie_config: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_pcie_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pcie_config)) = ((*(fwol_obj)).cfg).pcie_config;
    return (0 as u32);
}

// source line 359
unsafe extern "C" fn ucfg_fwol_get_ilp_config(mut psoc: *mut wlan_objmgr_psoc, mut enable_ilp: *mut u32) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_ilp_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_ilp)) = ((*(fwol_obj)).cfg).enable_ilp;
    return (0 as u32);
}

// source line 374
unsafe extern "C" fn ucfg_fwol_get_sap_sho(mut psoc: *mut wlan_objmgr_psoc, mut sap_sho: *mut u32) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_sap_sho\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sap_sho)) = ((*(fwol_obj)).cfg).sap_sho;
    return (0 as u32);
}

// source line 389
unsafe extern "C" fn ucfg_fwol_get_hw_assist_config(mut psoc: *mut wlan_objmgr_psoc, mut disable_hw_assist: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_hw_assist_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(disable_hw_assist)) = ((*(fwol_obj)).cfg).disable_hw_assist;
    return (0 as u32);
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_enable_rts_sifsbursting(mut psoc: *mut wlan_objmgr_psoc, mut enable_rts_sifsbursting: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_enable_rts_sifsbursting\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_rts_sifsbursting)) = ((*(fwol_obj)).cfg).enable_rts_sifsbursting;
    return (0 as u32);
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_enable_sifs_burst(mut psoc: *mut wlan_objmgr_psoc, mut enable_sifs_burst: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_enable_sifs_burst\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_sifs_burst)) = ((*(fwol_obj)).cfg).enable_sifs_burst;
    return (0 as u32);
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_max_mpdus_inampdu(mut psoc: *mut wlan_objmgr_psoc, mut max_mpdus_inampdu: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_max_mpdus_inampdu\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(max_mpdus_inampdu)) = ((*(fwol_obj)).cfg).max_mpdus_inampdu;
    return (0 as u32);
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_enable_phy_reg_retention(mut psoc: *mut wlan_objmgr_psoc, mut enable_phy_reg_retention: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_enable_phy_reg_retention\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_phy_reg_retention)) = ((*(fwol_obj)).cfg).enable_phy_reg_retention;
    return (0 as u32);
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_all_allowlist_params(mut psoc: *mut wlan_objmgr_psoc, mut allowlist: *mut wlan_fwol_ie_allowlist) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_all_allowlist_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(allowlist)) = ((*(fwol_obj)).cfg).ie_allowlist_cfg;
    return (0 as u32);
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_upper_brssi_thresh(mut psoc: *mut wlan_objmgr_psoc, mut upper_brssi_thresh: *mut u16) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_upper_brssi_thresh\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(upper_brssi_thresh)) = ((*(fwol_obj)).cfg).upper_brssi_thresh;
    return (0 as u32);
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_lower_brssi_thresh(mut psoc: *mut wlan_objmgr_psoc, mut lower_brssi_thresh: *mut u16) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_lower_brssi_thresh\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(lower_brssi_thresh)) = ((*(fwol_obj)).cfg).lower_brssi_thresh;
    return (0 as u32);
}

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_enable_dtim_1chrx(mut psoc: *mut wlan_objmgr_psoc, mut enable_dtim_1chrx: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_enable_dtim_1chrx\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_dtim_1chrx)) = ((*(fwol_obj)).cfg).enable_dtim_1chrx;
    return (0 as u32);
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_dynamic_bw_switch_value(mut psoc: *mut wlan_objmgr_psoc, mut dynamic_bw_switch: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_dynamic_bw_switch_value\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dynamic_bw_switch)) = ((*(fwol_obj)).cfg).dynamic_bw_switch;
    return (0 as u32);
}

// source line 540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_alternative_chainmask_enabled(mut psoc: *mut wlan_objmgr_psoc, mut alternative_chainmask_enabled: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_get_alternative_chainmask_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(alternative_chainmask_enabled)) = ((*(fwol_obj)).cfg).alternative_chainmask_enabled;
    return (0 as u32);
}

// source line 556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_smart_chainmask_enabled(mut psoc: *mut wlan_objmgr_psoc, mut smart_chainmask_enabled: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_get_smart_chainmask_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(smart_chainmask_enabled)) = ((*(fwol_obj)).cfg).smart_chainmask_enabled;
    return (0 as u32);
}

// source line 572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_rts_profile(mut psoc: *mut wlan_objmgr_psoc, mut get_rts_profile: *mut u16) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_rts_profile\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(get_rts_profile)) = ((*(fwol_obj)).cfg).get_rts_profile;
    return (0 as u32);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_enable_fw_log_level(mut psoc: *mut wlan_objmgr_psoc, mut enable_fw_log_level: *mut u16) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_enable_fw_log_level\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_fw_log_level)) = ((*(fwol_obj)).cfg).enable_fw_log_level;
    return (0 as u32);
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_enable_fw_log_type(mut psoc: *mut wlan_objmgr_psoc, mut enable_fw_log_type: *mut u16) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_enable_fw_log_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_fw_log_type)) = ((*(fwol_obj)).cfg).enable_fw_log_type;
    return (0 as u32);
}

// source line 617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_enable_fw_module_log_level(mut psoc: *mut wlan_objmgr_psoc, mut enable_fw_module_log_level: *mut *mut u8, mut enable_fw_module_log_level_num: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_enable_fw_module_log_level\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_fw_module_log_level)) = (((&raw mut ((*(fwol_obj)).cfg).enable_fw_module_log_level)) as *mut u8);
    (*(enable_fw_module_log_level_num)) = ((*(fwol_obj)).cfg).enable_fw_module_log_level_num;
    return (0 as u32);
}

// source line 636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_wow_get_enable_fw_module_log_level(mut psoc: *mut wlan_objmgr_psoc, mut enable_fw_wow_module_log_level: *mut *mut u8, mut enable_fw_wow_module_log_level_num: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_wow_get_enable_fw_module_log_level\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(enable_fw_wow_module_log_level)) = (((&raw mut ((*(fwol_obj)).cfg).enable_fw_mod_wow_log_level)) as *mut u8);
    (*(enable_fw_wow_module_log_level_num)) = ((*(fwol_obj)).cfg).enable_fw_mod_wow_log_level_num;
    return (0 as u32);
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_sap_xlna_bypass(mut psoc: *mut wlan_objmgr_psoc, mut sap_xlna_bypass: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_sap_xlna_bypass\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sap_xlna_bypass)) = ((*(fwol_obj)).cfg).sap_xlna_bypass;
    return (0 as u32);
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_set_is_rate_limit_enabled(mut psoc: *mut wlan_objmgr_psoc, mut is_rate_limit_enabled: bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_set_is_rate_limit_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(fwol_obj)).cfg).is_rate_limit_enabled = is_rate_limit_enabled;
    return (0 as u32);
}

// source line 687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_is_rate_limit_enabled(mut psoc: *mut wlan_objmgr_psoc, mut is_rate_limit_enabled: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_is_rate_limit_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(is_rate_limit_enabled)) = ((*(fwol_obj)).cfg).is_rate_limit_enabled;
    return (0 as u32);
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_tsf_gpio_pin(mut psoc: *mut wlan_objmgr_psoc, mut tsf_gpio_pin: *mut u32) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_tsf_gpio_pin\0".as_ptr()) as *const u8));
        (*(tsf_gpio_pin)) = (((255 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(tsf_gpio_pin)) = ((*(fwol_obj)).cfg).tsf_gpio_pin;
    return (0 as u32);
}

// source line 721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_tsf_ptp_options(mut psoc: *mut wlan_objmgr_psoc, mut tsf_ptp_options: *mut u32) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_tsf_ptp_options\0".as_ptr()) as *const u8));
        (*(tsf_ptp_options)) = (((47 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(tsf_ptp_options)) = ((*(fwol_obj)).cfg).tsf_ptp_options;
    return (0 as u32);
}

// source line 737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_tsf_sync_enable(mut psoc: *mut wlan_objmgr_psoc, mut tsf_sync_enable: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_tsf_sync_enable\0".as_ptr()) as *const u8));
        (*(tsf_sync_enable)) = ((0 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(tsf_sync_enable)) = ((*(fwol_obj)).cfg).tsf_sync_enable;
    return (0 as u32);
}

// source line 828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_sae_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (*(cfg_psoc_get_values(psoc))).__CFG_IS_SAE_ENABLED_internal;
}

// source line 840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_gcmp_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_GCMP_internal;
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_enable_tx_sch_delay(mut psoc: *mut wlan_objmgr_psoc, mut enable_tx_sch_delay: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_enable_tx_sch_delay\0".as_ptr()) as *const u8));
        (*(enable_tx_sch_delay)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    (*(enable_tx_sch_delay)) = ((*(fwol_obj)).cfg).enable_tx_sch_delay;
    return (0 as u32);
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_ofdm_scrambler_seed(mut psoc: *mut wlan_objmgr_psoc, mut enable_ofdm_scrambler_seed: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        (*(enable_ofdm_scrambler_seed)) = ((0 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(enable_ofdm_scrambler_seed)) = ((*(fwol_obj)).cfg).enable_ofdm_scrambler_seed;
    return (0 as u32);
}

// source line 881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_enable_secondary_rate(mut psoc: *mut wlan_objmgr_psoc, mut enable_secondary_rate: *mut u32) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_enable_secondary_rate\0".as_ptr()) as *const u8));
        (*(enable_secondary_rate)) = (((23 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(enable_secondary_rate)) = ((*(fwol_obj)).cfg).enable_secondary_rate;
    return (0 as u32);
}

// source line 932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_all_adaptive_dwelltime_params(mut psoc: *mut wlan_objmgr_psoc, mut dwelltime_params: *mut adaptive_dwelltime_params) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_all_adaptive_dwelltime_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dwelltime_params)) = ((*(fwol_obj)).cfg).dwelltime_params;
    return (0 as u32);
}

// source line 949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_adaptive_dwell_mode_enabled(mut psoc: *mut wlan_objmgr_psoc, mut adaptive_dwell_mode_enabled: *mut bool) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_adaptive_dwell_mode_enabled\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(adaptive_dwell_mode_enabled)) = (((*(fwol_obj)).cfg).dwelltime_params).is_enabled;
    return (0 as u32);
}

// source line 967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_global_adapt_dwelltime_mode(mut psoc: *mut wlan_objmgr_psoc, mut global_adapt_dwelltime_mode: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_global_adapt_dwelltime_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(global_adapt_dwelltime_mode)) = (((*(fwol_obj)).cfg).dwelltime_params).dwelltime_mode;
    return (0 as u32);
}

// source line 984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_adapt_dwell_lpf_weight(mut psoc: *mut wlan_objmgr_psoc, mut adapt_dwell_lpf_weight: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_adapt_dwell_lpf_weight\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(adapt_dwell_lpf_weight)) = (((*(fwol_obj)).cfg).dwelltime_params).lpf_weight;
    return (0 as u32);
}

// source line 999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_adapt_dwell_passive_mon_intval(mut psoc: *mut wlan_objmgr_psoc, mut adapt_dwell_passive_mon_intval: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_adapt_dwell_passive_mon_intval\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(adapt_dwell_passive_mon_intval)) = (((*(fwol_obj)).cfg).dwelltime_params).passive_mon_intval;
    return (0 as u32);
}

// source line 1016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_adapt_dwell_wifi_act_threshold(mut psoc: *mut wlan_objmgr_psoc, mut adapt_dwell_wifi_act_threshold: *mut u8) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_adapt_dwell_wifi_act_threshold\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(adapt_dwell_wifi_act_threshold)) = (((*(fwol_obj)).cfg).dwelltime_params).wifi_act_threshold;
    return (0 as u32);
}

// source line 1034
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_set_elna_bypass(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut set_elna_bypass_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut tx_ops: *mut wlan_fwol_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_tx_ops);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer for psoc\0".as_ptr()) as *const u8), ((b"ucfg_fwol_set_elna_bypass\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_set_elna_bypass\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(fwol_obj)).tx_ops)) as *mut wlan_fwol_tx_ops);
    if ((*(tx_ops)).set_elna_bypass).is_some() {
        status = (((*(tx_ops)).set_elna_bypass).unwrap_unchecked())(psoc, req);
    } else {
        status = (((23 as i32)) as u32);
    }
    return status;
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_get_elna_bypass(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut get_elna_bypass_request, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut get_elna_bypass_response)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut tx_ops: *mut wlan_fwol_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_tx_ops);
    let mut cbs: *mut wlan_fwol_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_callbacks);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer for psoc\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_elna_bypass\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_elna_bypass\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cbs = (((&raw mut (*(fwol_obj)).cbs)) as *mut wlan_fwol_callbacks);
    (*(cbs)).get_elna_bypass_callback = callback;
    (*(cbs)).get_elna_bypass_context = context;
    tx_ops = (((&raw mut (*(fwol_obj)).tx_ops)) as *mut wlan_fwol_tx_ops);
    if ((*(tx_ops)).get_elna_bypass).is_some() {
        status = (((*(tx_ops)).get_elna_bypass).unwrap_unchecked())(psoc, req);
    } else {
        status = (((23 as i32)) as u32);
    }
    return status;
}

// source line 1133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_set_mdns_config(mut psoc: *mut wlan_objmgr_psoc, mut mdns_info: *mut mdns_config_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut tx_ops: *mut wlan_fwol_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer for psoc\0".as_ptr()) as *const u8), ((b"ucfg_fwol_set_mdns_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_set_mdns_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(fwol_obj)).tx_ops)) as *mut wlan_fwol_tx_ops);
    if ((*(tx_ops)).set_mdns_config).is_some() {
        status = (((*(tx_ops)).set_mdns_config).unwrap_unchecked())(psoc, mdns_info);
    } else {
        status = (((23 as i32)) as u32);
    }
    return status;
}

// source line 1161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_update_fw_cap_info(mut psoc: *mut wlan_objmgr_psoc, mut caps: *mut wlan_fwol_capability_info) {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_update_fw_cap_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(fwol_obj)).capability_info)) as *mut wlan_fwol_capability_info)) as *mut core::ffi::c_void), ((caps) as *const core::ffi::c_void), (((1u64)) as u32));
}

// source line 1178
unsafe extern "C" fn ucfg_fwol_get_cap(mut psoc: *mut wlan_objmgr_psoc, mut cap_info: *mut wlan_fwol_capability_info) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(cap_info).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_get_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(cap_info)) = (*(fwol_obj)).capability_info;
    return (0 as u32);
}

// source line 1198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_send_get_thermal_stats_cmd(mut psoc: *mut wlan_objmgr_psoc, mut req_type: u32, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut thermal_throttle_info)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut tx_ops: *mut wlan_fwol_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_tx_ops);
    let mut thermal_temp: wlan_fwol_thermal_temp = { let mut __init: wlan_fwol_thermal_temp = core::mem::zeroed();
__init.thermal_mitigation_enable = ((0 as i32)) != 0;
__init };
    let mut cap_info: wlan_fwol_capability_info = core::mem::zeroed::<wlan_fwol_capability_info>();
    let mut cbs: *mut wlan_fwol_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_callbacks);
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"ucfg_fwol_send_get_thermal_stats_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = ucfg_fwol_get_thermal_temp(psoc, (((&raw mut (thermal_temp))) as *mut wlan_fwol_thermal_temp));
    if (((0 as u32)) != (status)) {
        return (((4 as i32)) as u32);
    }
    status = ucfg_fwol_get_cap(psoc, (((&raw mut (cap_info))) as *mut wlan_fwol_capability_info));
    if (((0 as u32)) != (status)) {
        return (((4 as i32)) as u32);
    }
    if (((!(((thermal_temp).therm_stats_offset) != 0))) || ((!((cap_info).fw_thermal_stats_cap)))) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command Disabled in Ini gThermalStatsTempOffset %d or not enabled in FW %d\0".as_ptr()) as *const u8), ((b"ucfg_fwol_send_get_thermal_stats_cmd\0".as_ptr()) as *const u8), (((thermal_temp).therm_stats_offset) as i32), (((cap_info).fw_thermal_stats_cap) as i32));
        return (((4 as i32)) as u32);
    }
    if (((callback).is_some()) && (!(context).is_null())) {
        cbs = (((&raw mut (*(fwol_obj)).cbs)) as *mut wlan_fwol_callbacks);
        (*(cbs)).get_thermal_stats_callback = callback;
        (*(cbs)).get_thermal_stats_context = context;
    }
    tx_ops = (((&raw mut (*(fwol_obj)).tx_ops)) as *mut wlan_fwol_tx_ops);
    if ((!(tx_ops).is_null()) && (((*(tx_ops)).get_thermal_stats).is_some())) {
        status = (((*(tx_ops)).get_thermal_stats).unwrap_unchecked())(psoc, req_type, (thermal_temp).therm_stats_offset);
    } else {
        status = (((4 as i32)) as u32);
    }
    return status;
}

// source line 1251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_configure_global_params(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut enable_ilp: u32 = 0 as u32;
    let mut value: bool = false;
    status = ucfg_fwol_get_ilp_config(psoc, (((&raw mut (enable_ilp))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = fwol_set_ilp_config(pdev, enable_ilp);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = ucfg_fwol_get_hw_assist_config(psoc, (((&raw mut (value))) as *mut bool));
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = fwol_configure_hw_assist(pdev, value);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return status;
}

// source line 1277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_set_ilp_config(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut enable_ilp: u32) -> u32 {
    return fwol_set_ilp_config(pdev, enable_ilp);
}

// source line 1284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fwol_configure_vdev_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut value: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    match ((wlan_vdev_mlme_get_opmode(vdev)) as i128) {
        1 => '__kf_sw_1: {
            status = ucfg_fwol_get_sap_sho(psoc, (((&raw mut (value))) as *mut u32));
            if (((0 as u32)) != (status)) {
                break '__kf_sw_1;
            }
            status = fwol_set_sap_sho(psoc, vdev_id, value);
            if (((0 as u32)) != (status)) {
                break '__kf_sw_1;
            }
            status = fwol_set_sap_wds_config(psoc, vdev_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (0 as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

