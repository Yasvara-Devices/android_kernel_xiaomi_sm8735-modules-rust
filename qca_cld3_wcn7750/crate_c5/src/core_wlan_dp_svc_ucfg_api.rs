// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_svc_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/src/wlan_dp_svc_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 20
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_svc_add(mut data: *mut dp_svc_data) -> u32 {
    return dp_svc_add(data);
}

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_svc_remove(mut svc_id: u8) -> u32 {
    return dp_svc_remove(svc_id);
}

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_svc_get(mut svc_id: u8, mut svc_table: *mut dp_svc_data, mut table_size: u16) -> u8 {
    return dp_svc_get(svc_id, svc_table, table_size);
}

