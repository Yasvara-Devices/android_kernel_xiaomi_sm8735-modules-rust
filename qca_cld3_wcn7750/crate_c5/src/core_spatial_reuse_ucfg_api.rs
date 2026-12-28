// ===========================================================================
// LAYER 1: Module Core Logic — spatial_reuse_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/spatial_reuse/dispatcher/src/spatial_reuse_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_register_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32)>) {
    wlan_sr_register_callback(psoc, cb);
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_get_sr_config(mut vdev: *mut wlan_objmgr_vdev, mut sr_ctrl: *mut u8, mut non_srg_max_pd_offset: *mut u8, mut he_spr_enabled: *mut bool) {
    (*(sr_ctrl)) = wlan_vdev_mlme_get_sr_ctrl(vdev);
    (*(non_srg_max_pd_offset)) = wlan_vdev_mlme_get_non_srg_pd_offset(vdev);
    (*(he_spr_enabled)) = wlan_vdev_mlme_get_he_spr_enabled(vdev);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_set_sr_config(mut vdev: *mut wlan_objmgr_vdev, mut sr_ctrl: u8, mut non_srg_max_pd_offset: u8) {
    wlan_vdev_mlme_set_sr_ctrl(vdev, sr_ctrl);
    wlan_vdev_mlme_set_non_srg_pd_offset(vdev, non_srg_max_pd_offset);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_is_sr_disabled_due_conc(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return wlan_vdev_mlme_is_sr_disable_due_conc(vdev);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_set_sr_conc_stat(mut vdev: *mut wlan_objmgr_vdev, mut sr_conc_disabled: bool) {
    wlan_vdev_mlme_set_sr_disable_due_conc(vdev, sr_conc_disabled);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_send_sr_config(mut vdev: *mut wlan_objmgr_vdev, mut enable: bool) {
    let mut sr_ctrl: u8 = (0 as u8);
    let mut non_srg_max_pd_offset: u8 = (((128 as i32)) as u8);
    if (!(wlan_vdev_mlme_get_he_spr_enabled(vdev))) {
        return;
    }
    if ucfg_spatial_reuse_is_sr_disabled_due_conc(vdev) {
        return;
    }
    if enable {
        sr_ctrl = wlan_vdev_mlme_get_sr_ctrl(vdev);
        non_srg_max_pd_offset = wlan_vdev_mlme_get_non_srg_pd_offset(vdev);
        if (((((sr_ctrl) as i32)) != 0) && ((((non_srg_max_pd_offset) as i32)) != 0)) {
            wlan_spatial_reuse_config_set(vdev, sr_ctrl, non_srg_max_pd_offset);
        }
    } else {
        wlan_spatial_reuse_config_set(vdev, sr_ctrl, non_srg_max_pd_offset);
    }
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_set_sr_enable(mut vdev: *mut wlan_objmgr_vdev, mut enable: bool) {
    wlan_vdev_mlme_set_he_spr_enabled(vdev, enable);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_send_sr_prohibit(mut vdev: *mut wlan_objmgr_vdev, mut enable_he_siga_val15_prohibit: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut sr_enabled: bool = wlan_vdev_mlme_get_he_spr_enabled(vdev);
    let mut sr_prohibited: bool = wlan_vdev_mlme_is_sr_prohibit_en(vdev);
    let mut sr_ctrl: u8 = wlan_vdev_mlme_get_sr_ctrl(vdev);
    if (((((((sr_enabled) as i32)) != 0) && ((((((sr_ctrl) as i32)) & ((16 as i32)))) != 0))) && (((((sr_prohibited) as i32)) != (((enable_he_siga_val15_prohibit) as i32))))) {
        status = wlan_spatial_reuse_he_siga_val15_allowed_set(vdev, enable_he_siga_val15_prohibit);
        if (((0 as u32)) == (status)) {
            wlan_vdev_mlme_set_sr_prohibit_en(vdev, enable_he_siga_val15_prohibit);
        }
    } else {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Prohibit command can not be sent sr_enabled %d, sr_ctrl %d , sr_prohibited %d\0".as_ptr()) as *const u8), ((sr_enabled) as i32), ((sr_ctrl) as i32), ((sr_prohibited) as i32));
        return (((16 as i32)) as u32);
    }
    return status;
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_setup_req(mut vdev: *mut wlan_objmgr_vdev, mut pdev: *mut wlan_objmgr_pdev, mut is_sr_enable: bool, mut srg_pd_threshold: i32, mut non_srg_pd_threshold: i32) -> u32 {
    return wlan_sr_setup_req(vdev, pdev, is_sr_enable, srg_pd_threshold, non_srg_pd_threshold);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spatial_reuse_operation_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut conc_vdev_id: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    if (((!(!(vdev).is_null()))) || ((!(!(psoc).is_null())))) {
        return (((29 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (!((policy_mgr_get_connection_count(psoc)) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"No active vdev\0".as_ptr()) as *const u8));
        return status;
    }
    status = policy_mgr_get_mac_id_by_session_id(psoc, vdev_id, (((&raw mut (mac_id))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return status;
    }
    conc_vdev_id = policy_mgr_get_conc_vdev_on_same_mac(psoc, ((vdev_id) as u32), mac_id);
    if ((((conc_vdev_id) != ((((255 as i32)) as u32)))) && ((!(policy_mgr_sr_same_mac_conc_enabled(psoc))))) {
        return (((11 as i32)) as u32);
    }
    return status;
}

