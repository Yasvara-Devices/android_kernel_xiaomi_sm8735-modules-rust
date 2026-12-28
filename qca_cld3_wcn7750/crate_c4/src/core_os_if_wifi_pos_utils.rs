// ===========================================================================
// LAYER 1: Module Core Logic — os_if_wifi_pos_utils
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wifi_pos/src/os_if_wifi_pos_utils.c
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
    pub static mut osif_ops: wifi_pos_osif_ops = unsafe { { let mut __init: wifi_pos_osif_ops = core::mem::zeroed();
__init.osif_initiate_pasn_cb = Some(os_if_wifi_pos_initiate_pasn_auth);
__init } };
}
use __globals::osif_ops;

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_wifi_pos_register_ops(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return ucfg_wifi_pos_register_osif_callbacks(psoc, (((&raw mut (osif_ops))) as *mut wifi_pos_osif_ops));
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_wifi_pos_deregister_ops(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return ucfg_wifi_pos_deregister_osif_callbacks(psoc);
}

