// ===========================================================================
// LAYER 1: Module Core Logic — spatial_reuse_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/spatial_reuse/dispatcher/src/spatial_reuse_api.c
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
    pub static mut sr_cb: sr_cb = unsafe { core::mem::zeroed() };
}
pub use __globals::sr_cb;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spatial_reuse_config_set(mut vdev: *mut wlan_objmgr_vdev, mut sr_ctrl: u8, mut non_srg_max_pd_offset: u8) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((29 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (((*(tx_ops)).spatial_reuse_tx_ops).send_cfg).is_some() {
        return ((((*(tx_ops)).spatial_reuse_tx_ops).send_cfg).unwrap_unchecked())(vdev, sr_ctrl, non_srg_max_pd_offset);
    }
    return (((29 as i32)) as u32);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spatial_reuse_he_siga_val15_allowed_set(mut vdev: *mut wlan_objmgr_vdev, mut he_siga_va15_allowed: bool) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((29 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (((*(tx_ops)).spatial_reuse_tx_ops).send_sr_prohibit_cfg).is_some() {
        return ((((*(tx_ops)).spatial_reuse_tx_ops).send_sr_prohibit_cfg).unwrap_unchecked())(vdev, he_siga_va15_allowed);
    }
    return (((29 as i32)) as u32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sr_setup_req(mut vdev: *mut wlan_objmgr_vdev, mut pdev: *mut wlan_objmgr_pdev, mut is_sr_enable: bool, mut srg_pd_threshold: i32, mut non_srg_pd_threshold: i32) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    tx_ops = wlan_psoc_get_lmac_if_txops(wlan_pdev_get_psoc(pdev));
    if ((!(tx_ops).is_null()) && ((((*(tx_ops)).spatial_reuse_tx_ops).target_if_set_sr_enable_disable).is_some())) {
        status = ((((*(tx_ops)).spatial_reuse_tx_ops).target_if_set_sr_enable_disable).unwrap_unchecked())(vdev, pdev, is_sr_enable, srg_pd_threshold, non_srg_pd_threshold);
        return status;
    }
    return status;
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sr_register_callback(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32)>) {
    if (!(!(psoc).is_null())) {
        return;
    }
    (sr_cb).send_osif_event = cb;
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spatial_reuse_osif_event(mut vdev: *mut wlan_objmgr_vdev, mut sr_osif_oper: u32, mut sr_osif_rc: u32) {
    if ((sr_cb).send_osif_event).is_some() {
        (((sr_cb).send_osif_event).unwrap_unchecked())(vdev, sr_osif_oper, sr_osif_rc);
    }
}

