// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_rx_monitor
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_rx_monitor.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_enable_monitor_mode(mut dev: *mut net_device) -> i32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_enable_monitor_mode\0".as_ptr()) as *const u8));
    let mut vdev_id: u8 = 0 as u8;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    vdev_id = cdp_get_mon_vdev_from_pdev(((soc) as *mut cdp_soc_t), (0 as u8));
    if ((((vdev_id) as i32)) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return cdp_set_monitor_mode(((soc) as *mut cdp_soc_t), vdev_id, (0 as u8));
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_monitor_mode() -> i32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_disable_monitor_mode\0".as_ptr()) as *const u8));
    return ((cdp_reset_monitor_mode(((soc) as *mut cdp_soc_t), (0 as u8), (0 as u8))) as i32);
}

