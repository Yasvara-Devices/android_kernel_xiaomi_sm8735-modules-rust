// ===========================================================================
// LAYER 1: Module Core Logic — wlan_serialization_rules
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/src/wlan_serialization_rules.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 22
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_serialization_apply_scan_rules(mut info: *mut wlan_serialization_rules_info, mut comp_id: u8) -> bool {
    match ((((comp_id) as i32)) as i128) {
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

