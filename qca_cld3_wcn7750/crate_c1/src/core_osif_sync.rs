// ===========================================================================
// LAYER 1: Module Core Logic — osif_sync
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/sync/src/osif_sync.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_sync_init() {
    osif_driver_sync_init();
    osif_psoc_sync_init();
    osif_vdev_sync_init();
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_sync_deinit() {
    osif_vdev_sync_deinit();
    osif_psoc_sync_deinit();
    osif_driver_sync_deinit();
}

