// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_api.c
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
    pub static mode_to_width: [u32; 33] = unsafe { { let mut __init: [u32; 33] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[8] = (0 as u32);
__init[11] = (0 as u32);
__init[6] = (((1 as i32)) as u32);
__init[7] = (((1 as i32)) as u32);
__init[9] = (((1 as i32)) as u32);
__init[12] = (((1 as i32)) as u32);
__init[10] = (((2 as i32)) as u32);
__init[13] = (((2 as i32)) as u32);
__init[14] = (((4 as i32)) as u32);
__init[15] = (((3 as i32)) as u32);
__init[16] = (0 as u32);
__init[17] = (((1 as i32)) as u32);
__init[18] = (((2 as i32)) as u32);
__init[19] = (((4 as i32)) as u32);
__init[20] = (((3 as i32)) as u32);
__init[21] = (0 as u32);
__init[22] = (((1 as i32)) as u32);
__init[23] = (((2 as i32)) as u32);
__init[24] = (0 as u32);
__init[25] = (((1 as i32)) as u32);
__init[26] = (((2 as i32)) as u32);
__init[30] = (((9 as i32)) as u32);
__init[28] = (((3 as i32)) as u32);
__init[31] = (0 as u32);
__init[32] = (((1 as i32)) as u32);
__init } };
}
use __globals::mode_to_width;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_dbglog_cmd_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_dbglog_cmd_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_smart_ant_enable_tx_feedback_cmd_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_smart_ant_enable_tx_feedback_cmd_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_get_rxpn_send_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_get_rxpn_send_cmd ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_dbglog_data_len: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_dbglog_data_len ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_extract_rxpn: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_extract_rxpn ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_extract_wds_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_extract_wds_entry ; .previous");

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_soc_set_hw_mode_cmd(mut wmi_handle: *mut wmi_unified, mut hw_mode_index: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_set_hw_mode_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_set_hw_mode_cmd).unwrap_unchecked())(wmi_handle, hw_mode_index);
    }
    return (((16 as i32)) as u32);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_soc_set_rf_path_cmd(mut wmi_handle: *mut wmi_unified, mut rf_path_index: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_set_rf_path_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_set_rf_path_cmd).unwrap_unchecked())(wmi_handle, rf_path_index, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_create_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut vdev_create_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_create_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_create_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_delete_send(mut wmi_handle: *mut wmi_unified, mut if_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_delete_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_delete_cmd).unwrap_unchecked())(wmi_handle, if_id);
    }
    return (((16 as i32)) as u32);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_nss_chain_params_send(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut user_cfg: *mut vdev_nss_chains) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_nss_chain_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_nss_chain_params_cmd).unwrap_unchecked())(wmi_handle, vdev_id, user_cfg);
    }
    return (((16 as i32)) as u32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_stop_send(mut wmi_handle: *mut wmi_unified, mut params: *mut vdev_stop_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_stop_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_stop_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_down_send(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_down_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_down_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_start_send(mut wmi_handle: *mut wmi_unified, mut req: *mut vdev_start_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_start_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_start_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_nac_rssi_send(mut wmi_handle: *mut wmi_unified, mut req: *mut vdev_scan_nac_rssi_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_nac_rssi_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_nac_rssi_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_flush_tids_send(mut wmi_handle: *mut wmi_unified, mut peer_addr: *mut u8, mut param: *mut peer_flush_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_flush_tids_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_flush_tids_cmd).unwrap_unchecked())(wmi_handle, peer_addr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_tid_config_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut params: *mut peer_tid_config_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_tid_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_tid_config_cmd).unwrap_unchecked())(wmi_handle, macaddr, params);
    }
    return (((16 as i32)) as u32);
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_txq_flush_config_send(mut wmi_handle: *mut wmi_unified, mut pr: *mut peer_txq_flush_config_params) -> u32 {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    if ((*(ops)).send_peer_txq_flush_config_cmd).is_some() {
        return (((*(ops)).send_peer_txq_flush_config_cmd).unwrap_unchecked())(wmi_handle, pr);
    }
    return (((16 as i32)) as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_delete_send(mut wmi_handle: *mut wmi_unified, mut peer_addr: *mut u8, mut param: *mut peer_delete_cmd_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_delete_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_delete_cmd).unwrap_unchecked())(wmi_handle, peer_addr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_delete_all_send(mut wmi_hdl: *mut wmi_unified, mut param: *mut peer_delete_all_params) -> u32 {
    if ((*((*(wmi_hdl)).ops)).send_peer_delete_all_cmd).is_some() {
        return (((*((*(wmi_hdl)).ops)).send_peer_delete_all_cmd).unwrap_unchecked())(wmi_hdl, param);
    }
    return (((16 as i32)) as u32);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_peer_param_send(mut wmi_handle: *mut wmi_unified, mut peer_addr: *mut u8, mut param: *mut peer_set_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_param_cmd).unwrap_unchecked())(wmi_handle, peer_addr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_up_send(mut wmi_handle: *mut wmi_unified, mut bssid: *mut u8, mut params: *mut vdev_up_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_up_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_up_cmd).unwrap_unchecked())(wmi_handle, bssid, params);
    }
    return (((16 as i32)) as u32);
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_create_send(mut wmi_handle: *mut wmi_unified, mut param: *mut peer_create_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_create_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_create_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_rx_reorder_queue_setup_send(mut wmi_handle: *mut wmi_unified, mut param: *mut rx_reorder_queue_setup_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_rx_reorder_queue_setup_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_rx_reorder_queue_setup_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_multi_rx_reorder_queue_setup_send(mut wmi_handle: *mut wmi_unified, mut param: *mut multi_rx_reorder_queue_setup_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_multi_rx_reorder_queue_setup_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_multi_rx_reorder_queue_setup_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_rx_reorder_queue_remove_send(mut wmi_handle: *mut wmi_unified, mut param: *mut rx_reorder_queue_remove_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_rx_reorder_queue_remove_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_rx_reorder_queue_remove_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_green_ap_ps_send(mut wmi_handle: *mut wmi_unified, mut value: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_green_ap_ps_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_green_ap_ps_cmd).unwrap_unchecked())(wmi_handle, value, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_green_ap_ll_ps_send(mut wmi_handle: *mut wmi_unified, mut ll_ps_params: *mut green_ap_ll_ps_cmd_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_green_ap_ll_ps_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_green_ap_ll_ps_cmd).unwrap_unchecked())(wmi_handle, ll_ps_params);
    }
    return (((16 as i32)) as u32);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_green_ap_ll_ps_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut green_ap_ll_ps_event_param: *mut wlan_green_ap_ll_ps_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_green_ap_ll_ps_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_green_ap_ll_ps_param).unwrap_unchecked())(evt_buf, green_ap_ll_ps_event_param);
    }
    return (((16 as i32)) as u32);
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_utf_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut pdev_utf_params, mut mac_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_utf_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_utf_cmd).unwrap_unchecked())(wmi_handle, param, mac_id);
    }
    return (((16 as i32)) as u32);
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_param_send(mut wmi_handle: *mut wmi_unified, mut param: *mut pdev_params, mut mac_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_param_cmd).unwrap_unchecked())(wmi_handle, param, mac_id);
    }
    return (((16 as i32)) as u32);
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_multiple_pdev_param_send(mut wmi_handle: *mut wmi_unified, mut params: *mut set_multiple_pdev_vdev_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_multiple_pdev_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_multiple_pdev_param_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_multiple_vdev_param_send(mut wmi_handle: *mut wmi_unified, mut params: *mut set_multiple_pdev_vdev_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_multiple_vdev_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_multiple_vdev_param_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_mac_addr_rx_filter(mut wmi_handle: *mut wmi_unified, mut params: *mut set_rx_mac_filter) -> u32 {
    if ((*((*(wmi_handle)).ops)).set_mac_addr_rx_filter).is_some() {
        return (((*((*(wmi_handle)).ops)).set_mac_addr_rx_filter).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_suspend_send(mut wmi_handle: *mut wmi_unified, mut param: *mut suspend_params, mut mac_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_suspend_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_suspend_cmd).unwrap_unchecked())(wmi_handle, param, mac_id);
    }
    return (((16 as i32)) as u32);
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_resume_send(mut wmi_handle: *mut wmi_unified, mut mac_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_resume_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_resume_cmd).unwrap_unchecked())(wmi_handle, mac_id);
    }
    return (((16 as i32)) as u32);
}

// source line 396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_enable_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wow_cmd_params, mut mac_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_enable_cmd).unwrap_unchecked())(wmi_handle, param, mac_id);
    }
    return (((16 as i32)) as u32);
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_wakeup_send(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_wakeup_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_wakeup_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_add_wakeup_event_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wow_add_wakeup_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_add_wakeup_event_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_add_wakeup_event_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_add_wakeup_pattern_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wow_add_wakeup_pattern_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_add_wakeup_pattern_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_add_wakeup_pattern_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_remove_wakeup_pattern_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wow_remove_wakeup_pattern_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_remove_wakeup_pattern_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_remove_wakeup_pattern_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_ap_ps_cmd_send(mut wmi_handle: *mut wmi_unified, mut peer_addr: *mut u8, mut param: *mut ap_ps_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_ap_ps_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_ap_ps_param_cmd).unwrap_unchecked())(wmi_handle, peer_addr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_sta_ps_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut sta_ps_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_sta_ps_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_sta_ps_param_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_crash_inject(mut wmi_handle: *mut wmi_unified, mut param: *mut crash_inject) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_crash_inject_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_crash_inject_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_dbglog_cmd_send(mut wmi_handle: *mut wmi_unified, mut dbglog_param: *mut dbglog_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_dbglog_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_dbglog_cmd).unwrap_unchecked())(wmi_handle, dbglog_param);
    }
    return (((16 as i32)) as u32);
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_twt_vdev_config_send(mut wmi_handle: *mut wmi_unified, mut param: *mut twt_vdev_config_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_twt_vdev_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_twt_vdev_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_param_send(mut wmi_handle: *mut wmi_unified, mut param: *mut vdev_set_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_param_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_set_param_send(mut wmi_handle: *mut wmi_unified, mut roam_param: *mut vdev_set_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_set_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_set_param_cmd).unwrap_unchecked())(wmi_handle, roam_param);
    }
    return (((16 as i32)) as u32);
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_mu_snif_send(mut wmi_handle: *mut wmi_unified, mut param: *mut vdev_set_mu_snif_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_mu_snif_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_mu_snif_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_sifs_trigger_send(mut wmi_handle: *mut wmi_unified, mut param: *mut sifs_trigger_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_sifs_trigger_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_sifs_trigger_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_packet_log_enable_send(mut wmi_handle: *mut wmi_unified, mut PKTLOG_EVENT: u32, mut mac_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_packet_log_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_packet_log_enable_cmd).unwrap_unchecked())(wmi_handle, PKTLOG_EVENT, mac_id);
    }
    return (((16 as i32)) as u32);
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_based_pktlog_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut mac_id: u8, mut enb_dsb: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_based_pktlog_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_based_pktlog_cmd).unwrap_unchecked())(wmi_handle, macaddr, mac_id, enb_dsb);
    }
    return (((16 as i32)) as u32);
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_packet_log_disable_send(mut wmi_handle: *mut wmi_unified, mut mac_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_packet_log_disable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_packet_log_disable_cmd).unwrap_unchecked())(wmi_handle, mac_id);
    }
    return (((16 as i32)) as u32);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_fd_tmpl_send_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut fils_discovery_tmpl_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_fd_tmpl_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_fd_tmpl_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_beacon_tmpl_send_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut beacon_tmpl_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_beacon_tmpl_send_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_beacon_tmpl_send_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_assoc_send(mut wmi_handle: *mut wmi_unified, mut param: *mut peer_assoc_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_assoc_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_assoc_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_scan_start_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut scan_req_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_scan_start_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_scan_start_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_scan_stop_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut scan_cancel_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_scan_stop_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_scan_stop_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 642
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_scan_chan_list_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut scan_chan_list_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_scan_chan_list_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_scan_chan_list_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_mgmt_unified_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_mgmt_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_mgmt_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_mgmt_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_offchan_data_tx_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_offchan_data_tx_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_offchan_data_tx_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_offchan_data_tx_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_modem_power_state(mut wmi_handle: *mut wmi_unified, mut param_value: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_modem_power_state_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_modem_power_state_cmd).unwrap_unchecked())(wmi_handle, param_value);
    }
    return (((16 as i32)) as u32);
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_sta_ps_mode(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut val: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_sta_ps_mode_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_sta_ps_mode_cmd).unwrap_unchecked())(wmi_handle, vdev_id, val);
    }
    return (((16 as i32)) as u32);
}

// source line 694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_idle_trigger_monitor(mut wmi_handle: *mut wmi_unified, mut val: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_idle_roam_monitor_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_idle_roam_monitor_cmd).unwrap_unchecked())(wmi_handle, val);
    }
    return (((16 as i32)) as u32);
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_mimops(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut value: i32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_mimops_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_mimops_cmd).unwrap_unchecked())(wmi_handle, vdev_id, value);
    }
    return (((16 as i32)) as u32);
}

// source line 713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_smps_params(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut value: i32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_smps_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_smps_params_cmd).unwrap_unchecked())(wmi_handle, vdev_id, value);
    }
    return (((16 as i32)) as u32);
}

// source line 724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_temperature(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_temperature_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_temperature_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_sta_uapsd_auto_trig_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut sta_uapsd_trig_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_sta_uapsd_auto_trig_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_sta_uapsd_auto_trig_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_thermal_mgmt_cmd(mut wmi_handle: *mut wmi_unified, mut thermal_info: *mut thermal_cmd_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_thermal_mgmt_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_thermal_mgmt_cmd).unwrap_unchecked())(wmi_handle, thermal_info);
    }
    return (((16 as i32)) as u32);
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lro_config_cmd(mut wmi_handle: *mut wmi_unified, mut wmi_lro_cmd: *mut wmi_lro_config_cmd_t) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lro_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lro_config_cmd).unwrap_unchecked())(wmi_handle, wmi_lro_cmd);
    }
    return (((16 as i32)) as u32);
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_rate_report_cmd(mut wmi_handle: *mut wmi_unified, mut rate_report_params: *mut wmi_peer_rate_report_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_rate_report_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_rate_report_cmd).unwrap_unchecked())(wmi_handle, rate_report_params);
    }
    return (((16 as i32)) as u32);
}

// source line 778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_update_edca_param(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut mu_edca_param: bool, mut wmm_vparams: *mut wmi_host_wme_vparams) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_update_edca_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_update_edca_param_cmd).unwrap_unchecked())(wmi_handle, vdev_id, mu_edca_param, wmm_vparams);
    }
    return (((16 as i32)) as u32);
}

// source line 792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_probe_rsp_tmpl_send_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut probe_rsp_info: *mut wmi_probe_resp_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_probe_rsp_tmpl_send_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_probe_rsp_tmpl_send_cmd).unwrap_unchecked())(wmi_handle, vdev_id, probe_rsp_info);
    }
    return (((16 as i32)) as u32);
}

// source line 804
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_setup_install_key_cmd(mut wmi_handle: *mut wmi_unified, mut key_params: *mut set_key_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_setup_install_key_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_setup_install_key_cmd).unwrap_unchecked())(wmi_handle, key_params);
    }
    return (((16 as i32)) as u32);
}

// source line 814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_p2p_go_set_beacon_ie_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut p2p_ie: *mut u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_p2p_go_set_beacon_ie_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_p2p_go_set_beacon_ie_cmd).unwrap_unchecked())(wmi_handle, vdev_id, p2p_ie);
    }
    return (((16 as i32)) as u32);
}

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_scan_probe_setoui_cmd(mut wmi_handle: *mut wmi_unified, mut psetoui: *mut scan_mac_oui) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_scan_probe_setoui_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_scan_probe_setoui_cmd).unwrap_unchecked())(wmi_handle, psetoui);
    }
    return (((16 as i32)) as u32);
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pno_stop_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pno_stop_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pno_stop_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_obss_disable_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_obss_disable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_obss_disable_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pno_start_cmd(mut wmi_handle: *mut wmi_unified, mut pno: *mut pno_scan_req_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pno_start_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pno_start_cmd).unwrap_unchecked())(wmi_handle, pno);
    }
    return (((16 as i32)) as u32);
}

// source line 883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_nlo_mawc_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut nlo_mawc_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_nlo_mawc_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_nlo_mawc_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_ll_stats_clear_cmd(mut wmi_handle: *mut wmi_unified, mut clear_req: *const ll_stats_clear_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_ll_stats_clear_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_ll_stats_clear_cmd).unwrap_unchecked())(wmi_handle, clear_req);
    }
    return (((16 as i32)) as u32);
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_ll_stats_set_cmd(mut wmi_handle: *mut wmi_unified, mut set_req: *const ll_stats_set_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_ll_stats_set_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_ll_stats_set_cmd).unwrap_unchecked())(wmi_handle, set_req);
    }
    return (((16 as i32)) as u32);
}

// source line 913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_ll_stats_get_cmd(mut wmi_handle: *mut wmi_unified, mut get_req: *const ll_stats_get_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_ll_stats_get_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_ll_stats_get_cmd).unwrap_unchecked())(wmi_handle, get_req);
    }
    return (((16 as i32)) as u32);
}

// source line 924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_process_unified_ll_stats_get_sta_cmd(mut wmi_handle: *mut wmi_unified, mut get_req: *const ll_stats_get_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_unified_ll_stats_get_sta_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_unified_ll_stats_get_sta_cmd).unwrap_unchecked())(wmi_handle, get_req);
    }
    return (((16 as i32)) as u32);
}

// source line 937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_congestion_request_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_congestion_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_congestion_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_snr_request_cmd(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_snr_request_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_snr_request_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_snr_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_snr_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_snr_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_link_status_req_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut link_status_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_link_status_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_link_status_req_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_egap_conf_params_cmd(mut wmi_handle: *mut wmi_unified, mut egap_params: *mut wlan_green_ap_egap_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_egap_conf_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_egap_conf_params_cmd).unwrap_unchecked())(wmi_handle, egap_params);
    }
    return (((16 as i32)) as u32);
}

// source line 987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_csa_offload_enable(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_csa_offload_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_csa_offload_enable_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 1009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_start_oem_data_cmd(mut wmi_handle: *mut wmi_unified, mut data_len: u32, mut data: *mut u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_start_oem_data_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_start_oem_data_cmd).unwrap_unchecked())(wmi_handle, data_len, data);
    }
    return (((16 as i32)) as u32);
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_start_oemv2_data_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut oem_data) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_start_oemv2_data_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_start_oemv2_data_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 1034
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_dfs_phyerr_filter_offload_en_cmd(mut wmi_handle: *mut wmi_unified, mut dfs_phyerr_filter_offload: bool) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_dfs_phyerr_filter_offload_en_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_dfs_phyerr_filter_offload_en_cmd).unwrap_unchecked())(wmi_handle, dfs_phyerr_filter_offload);
    }
    return (((16 as i32)) as u32);
}

// source line 1058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_stats_ext_req_cmd(mut wmi_handle: *mut wmi_unified, mut preq: *mut stats_ext_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_stats_ext_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_stats_ext_req_cmd).unwrap_unchecked())(wmi_handle, preq);
    }
    return (((16 as i32)) as u32);
}

// source line 1068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_dhcpserver_offload_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut dhcp_offload_info_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_dhcpserver_offload_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_dhcpserver_offload_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 1079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_regdomain_info_to_fw_cmd(mut wmi_handle: *mut wmi_unified, mut reg_dmn: u32, mut regdmn2G: u16, mut regdmn5G: u16, mut ctl2G: u8, mut ctl5G: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_regdomain_info_to_fw_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_regdomain_info_to_fw_cmd).unwrap_unchecked())(wmi_handle, reg_dmn, regdmn2G, regdmn5G, ctl2G, ctl5G);
    }
    return (((16 as i32)) as u32);
}

// source line 1096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_cfg_action_frm_tb_ppdu_cmd(mut wmi_handle: *mut wmi_unified, mut cfg_info: *mut cfg_action_frm_tb_ppdu_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_cfg_action_frm_tb_ppdu_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_cfg_action_frm_tb_ppdu_cmd).unwrap_unchecked())(wmi_handle, cfg_info);
    }
    return (((16 as i32)) as u32);
}

// source line 1107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_save_fw_version_cmd(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void) -> u32 {
    if ((*((*(wmi_handle)).ops)).save_fw_version_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).save_fw_version_cmd).unwrap_unchecked())(wmi_handle, evt_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 1117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_log_supported_evt_cmd(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_log_supported_evt_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_log_supported_evt_cmd).unwrap_unchecked())(wmi_handle, event, len);
    }
    return (((16 as i32)) as u32);
}

// source line 1128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_time_stamp_sync_cmd_tlv(mut wmi_handle: *mut wmi_unified) {
    if ((*((*(wmi_handle)).ops)).send_time_stamp_sync_cmd).is_some() {
        (((*((*(wmi_handle)).ops)).send_time_stamp_sync_cmd).unwrap_unchecked())(wmi_handle);
    }
}

// source line 1136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_enable_specific_fw_logs_cmd(mut wmi_handle: *mut wmi_unified, mut start_log: *mut wmi_wifi_start_log) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_enable_specific_fw_logs_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_enable_specific_fw_logs_cmd).unwrap_unchecked())(wmi_handle, start_log);
    }
    return (((16 as i32)) as u32);
}

// source line 1146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_flush_logs_to_fw_cmd(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_flush_logs_to_fw_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_flush_logs_to_fw_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 1154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_fw_test_cmd(mut wmi_handle: *mut wmi_unified, mut wmi_fwtest: *mut set_fwtest_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_fw_test_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_fw_test_cmd).unwrap_unchecked())(wmi_handle, wmi_fwtest);
    }
    return (((16 as i32)) as u32);
}

// source line 1165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wfa_test_cmd(mut wmi_handle: *mut wmi_unified, mut wmi_wfatest: *mut set_wfatest_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wfa_test_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wfa_test_cmd).unwrap_unchecked())(wmi_handle, wmi_wfatest);
    }
    return (((16 as i32)) as u32);
}

// source line 1175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_unit_test_cmd(mut wmi_handle: *mut wmi_unified, mut wmi_utest: *mut wmi_unit_test_cmd) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_unit_test_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_unit_test_cmd).unwrap_unchecked())(wmi_handle, wmi_utest);
    }
    return (((16 as i32)) as u32);
}

// source line 1187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_active_apf_mode_cmd(mut wmi: *mut wmi_unified, mut vdev_id: u8, mut ucast_mode: u32, mut mcast_bcast_mode: u32) -> u32 {
    if ((*((*(wmi)).ops)).send_set_active_apf_mode_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_set_active_apf_mode_cmd).unwrap_unchecked())(wmi, vdev_id, ucast_mode, mcast_bcast_mode);
    }
    return (((16 as i32)) as u32);
}

// source line 1200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_apf_enable_cmd(mut wmi: *mut wmi_unified, mut vdev_id: u32, mut enable: bool) -> u32 {
    if ((*((*(wmi)).ops)).send_apf_enable_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_apf_enable_cmd).unwrap_unchecked())(wmi, vdev_id, enable);
    }
    return (((16 as i32)) as u32);
}

// source line 1209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_apf_write_work_memory_cmd(mut wmi: *mut wmi_unified, mut write_params: *mut wmi_apf_write_memory_params) -> u32 {
    if ((*((*(wmi)).ops)).send_apf_write_work_memory_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_apf_write_work_memory_cmd).unwrap_unchecked())(wmi, write_params);
    }
    return (((16 as i32)) as u32);
}

// source line 1221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_apf_read_work_memory_cmd(mut wmi: *mut wmi_unified, mut read_params: *mut wmi_apf_read_memory_params) -> u32 {
    if ((*((*(wmi)).ops)).send_apf_read_work_memory_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_apf_read_work_memory_cmd).unwrap_unchecked())(wmi, read_params);
    }
    return (((16 as i32)) as u32);
}

// source line 1233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_apf_read_memory_resp_event(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut read_mem_evt: *mut wmi_apf_read_memory_resp_event_params) -> u32 {
    if ((*((*(wmi)).ops)).extract_apf_read_memory_resp_event).is_some() {
        return (((*((*(wmi)).ops)).extract_apf_read_memory_resp_event).unwrap_unchecked())(wmi, evt_buf, read_mem_evt);
    }
    return (((16 as i32)) as u32);
}

// source line 1247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_fips_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut fips_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_fips_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_fips_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_encrypt_decrypt_send_cmd(mut wmi_hdl: *mut core::ffi::c_void, mut params: *mut disa_encrypt_decrypt_req_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = ((wmi_hdl) as *mut wmi_unified);
    if ((*((*(wmi_handle)).ops)).send_encrypt_decrypt_send_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_encrypt_decrypt_send_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 1297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wlan_profile_enable_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wlan_profile_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wlan_profile_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wlan_profile_enable_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wlan_profile_trigger_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wlan_profile_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wlan_profile_trigger_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wlan_profile_trigger_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wlan_profile_hist_intvl_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wlan_profile_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wlan_profile_hist_intvl_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wlan_profile_hist_intvl_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_chan_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut channel_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_set_chan_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_set_chan_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_ratepwr_table_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut ratepwr_table_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_ratepwr_table_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_ratepwr_table_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_ratepwr_table_cmd_send(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_ratepwr_table_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_ratepwr_table_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_ratepwr_chainmsk_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut ratepwr_chainmsk_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_ratepwr_chainmsk_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_ratepwr_chainmsk_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_macaddr_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut macaddr_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_macaddr_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_macaddr_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_scan_start_cmd_send(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_scan_start_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_scan_start_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 1387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_scan_end_cmd_send(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_scan_end_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_scan_end_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 1396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_acparams_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut acparams_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_acparams_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_acparams_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_vap_dscp_tid_map_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut vap_dscp_tid_map_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_vap_dscp_tid_map_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_vap_dscp_tid_map_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_proxy_ast_reserve_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut proxy_ast_reserve_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_proxy_ast_reserve_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_proxy_ast_reserve_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_bridge_mac_addr_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut set_bridge_mac_addr_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_bridge_mac_addr_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_bridge_mac_addr_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_phyerr_enable_cmd_send(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_phyerr_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_phyerr_enable_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 1447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_phyerr_disable_cmd_send(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_phyerr_disable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_phyerr_disable_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 1456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_smart_ant_enable_tx_feedback_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut smart_ant_enable_tx_feedback_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_smart_ant_enable_tx_feedback_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_smart_ant_enable_tx_feedback_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_spectral_configure_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut vdev_spectral_configure_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_spectral_configure_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_spectral_configure_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_spectral_enable_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut vdev_spectral_enable_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_spectral_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_spectral_enable_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_bss_chan_info_request_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut bss_chan_info_request_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_bss_chan_info_request_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_bss_chan_info_request_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_thermal_mitigation_param_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut thermal_mitigation_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_thermal_mitigation_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_thermal_mitigation_param_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_fwtest_param_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut set_fwtest_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_fwtest_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_fwtest_param_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_custom_aggr_size_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut set_custom_aggr_size_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_custom_aggr_size_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_custom_aggr_size_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_qdepth_thresh_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut set_qdepth_thresh_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_qdepth_thresh_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_qdepth_thresh_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_set_regdomain_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut pdev_set_regdomain_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_set_regdomain_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_set_regdomain_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_beacon_filter_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut set_beacon_filter_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_beacon_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_beacon_filter_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_remove_beacon_filter_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut remove_beacon_filter_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_remove_beacon_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_remove_beacon_filter_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_pn_send_cmd(mut wmi_hdl: *mut wmi_unified, mut pn_params: *mut peer_request_pn_param) -> u32 {
    if ((*((*(wmi_hdl)).ops)).send_pdev_get_pn_cmd).is_some() {
        return (((*((*(wmi_hdl)).ops)).send_pdev_get_pn_cmd).unwrap_unchecked())(wmi_hdl, pn_params);
    }
    return (((16 as i32)) as u32);
}

// source line 1623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_rxpn_send_cmd(mut wmi_hdl: *mut wmi_unified, mut pn_params: *mut peer_request_rxpn_param) -> u32 {
    if ((*((*(wmi_hdl)).ops)).send_pdev_get_rxpn_cmd).is_some() {
        return (((*((*(wmi_hdl)).ops)).send_pdev_get_rxpn_cmd).unwrap_unchecked())(wmi_hdl, pn_params);
    }
    return (((16 as i32)) as u32);
}

// source line 1635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_addba_clearresponse_cmd_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut addba_clearresponse_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_addba_clearresponse_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_addba_clearresponse_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_addba_send_cmd_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut addba_send_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_addba_send_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_addba_send_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_delba_send_cmd_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut delba_send_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_delba_send_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_delba_send_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_addba_setresponse_cmd_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut addba_setresponse_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_addba_setresponse_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_addba_setresponse_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_singleamsdu_cmd_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut singleamsdu_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_singleamsdu_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_singleamsdu_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_mu_scan_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut mu_scan_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_mu_scan_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_mu_scan_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lteu_config_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut lteu_config_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lteu_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lteu_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_psmode_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut set_ps_mode_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_ps_mode_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_ps_mode_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_init_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_init_cmd_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).init_cmd_send).is_some() {
        return (((*((*(wmi_handle)).ops)).init_cmd_send).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_save_service_bitmap(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut bitmap_buf: *mut core::ffi::c_void) -> u32 {
    if ((*((*(wmi_handle)).ops)).save_service_bitmap).is_some() {
        return (((*((*(wmi_handle)).ops)).save_service_bitmap).unwrap_unchecked())(wmi_handle, evt_buf, bitmap_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 1745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_save_ext_service_bitmap(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut bitmap_buf: *mut core::ffi::c_void) -> u32 {
    if ((*((*(wmi_handle)).ops)).save_ext_service_bitmap).is_some() {
        return (((*((*(wmi_handle)).ops)).save_ext_service_bitmap).unwrap_unchecked())(wmi_handle, evt_buf, bitmap_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 1755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_save_fw_version(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void) -> u32 {
    if ((*((*(wmi_handle)).ops)).save_fw_version).is_some() {
        (((*((*(wmi_handle)).ops)).save_fw_version).unwrap_unchecked())(wmi_handle, evt_buf);
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 1765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_check_and_update_fw_version(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void) -> u32 {
    if ((*((*(wmi_handle)).ops)).check_and_update_fw_version).is_some() {
        return (((*((*(wmi_handle)).ops)).check_and_update_fw_version).unwrap_unchecked())(wmi_handle, evt_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 1774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_service_enabled(mut wmi_handle: *mut wmi_unified, mut service_id: u32) -> bool {
    if ((((service_id) < ((((333 as i32)) as u32)))) && ((((*((*(wmi_handle)).services).wrapping_offset((service_id) as isize))) != ((((65535 as i32)) as u32))))) {
        if ((*((*(wmi_handle)).ops)).is_service_enabled).is_some() {
            return (((*((*(wmi_handle)).ops)).is_service_enabled).unwrap_unchecked())(wmi_handle, (*((*(wmi_handle)).services).wrapping_offset((service_id) as isize)));
        }
    } else {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Service %d not supported\0".as_ptr()) as *const u8), ((b"wmi_service_enabled\0".as_ptr()) as *const u8), service_id);
    }
    return ((0 as i32)) != 0;
}

// source line 1790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_target_cap_from_service_ready(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut ev: *mut wlan_psoc_target_capability_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).get_target_cap_from_service_ready).is_some() {
        return (((*((*(wmi_handle)).ops)).get_target_cap_from_service_ready).unwrap_unchecked())(wmi_handle, evt_buf, ev);
    }
    return (((16 as i32)) as u32);
}

// source line 1801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_fw_version(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut fw_ver: *mut wmi_host_fw_ver) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_fw_version).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_fw_version).unwrap_unchecked())(wmi_handle, evt_buf, fw_ver);
    }
    return (((16 as i32)) as u32);
}

// source line 1811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_fw_abi_version(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut fw_ver: *mut wmi_host_fw_abi_ver) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_fw_abi_version).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_fw_abi_version).unwrap_unchecked())(wmi_handle, evt_buf, fw_ver);
    }
    return (((16 as i32)) as u32);
}

// source line 1822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_hal_reg_cap(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut hal_reg_cap: *mut wlan_psoc_hal_reg_capability) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_hal_reg_cap).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_hal_reg_cap).unwrap_unchecked())(wmi_handle, evt_buf, hal_reg_cap);
    }
    return (((16 as i32)) as u32);
}

// source line 1833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_hal_reg_cap_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut phy_idx: u8, mut hal_reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext2) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_hal_reg_cap_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_hal_reg_cap_ext2).unwrap_unchecked())(wmi_handle, evt_buf, phy_idx, hal_reg_cap);
    }
    return (((16 as i32)) as u32);
}

// source line 1845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_num_mem_reqs_from_service_ready(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_num_mem_reqs).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_num_mem_reqs).unwrap_unchecked())(wmi_handle, evt_buf);
    }
    return (0 as u32);
}

// source line 1857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_host_mem_req_from_service_ready(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut mem_reqs: *mut host_mem_req, mut num_active_peers: u32, mut num_peers: u32, mut fw_prio: u32, mut idx: u16) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_host_mem_req).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_host_mem_req).unwrap_unchecked())(wmi_handle, evt_buf, mem_reqs, num_active_peers, num_peers, fw_prio, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 1873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_ready_extract_init_status(mut wmi_handle: *mut wmi_unified, mut ev: *mut core::ffi::c_void) -> u32 {
    if ((*((*(wmi_handle)).ops)).ready_extract_init_status).is_some() {
        return (((*((*(wmi_handle)).ops)).ready_extract_init_status).unwrap_unchecked())(wmi_handle, ev);
    }
    return (((1 as i32)) as u32);
}

// source line 1884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_ready_extract_mac_addr(mut wmi_handle: *mut wmi_unified, mut ev: *mut core::ffi::c_void, mut macaddr: *mut u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).ready_extract_mac_addr).is_some() {
        return (((*((*(wmi_handle)).ops)).ready_extract_mac_addr).unwrap_unchecked())(wmi_handle, ev, macaddr);
    }
    return (((16 as i32)) as u32);
}

// source line 1896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_ready_extract_mac_addr_list(mut wmi_handle: *mut wmi_unified, mut ev: *mut core::ffi::c_void, mut num_mac_addr: *mut u8) -> *mut wmi_host_mac_addr {
    if ((*((*(wmi_handle)).ops)).ready_extract_mac_addr_list).is_some() {
        return (((*((*(wmi_handle)).ops)).ready_extract_mac_addr_list).unwrap_unchecked())(wmi_handle, ev, num_mac_addr);
    }
    (*(num_mac_addr)) = (0 as u8);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_mac_addr);
}

// source line 1908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ready_event_params(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut ev_param: *mut wmi_host_ready_ev_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ready_event_params).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ready_event_params).unwrap_unchecked())(wmi_handle, evt_buf, ev_param);
    }
    return (((16 as i32)) as u32);
}

// source line 1919
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbglog_data_len(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut len: *mut u32) -> *mut u8 {
    if ((*((*(wmi_handle)).ops)).extract_dbglog_data_len).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbglog_data_len).unwrap_unchecked())(wmi_handle, evt_buf, len);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 1931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_ext_resource_config(mut wmi_handle: *mut wmi_unified, mut ext_cfg: *mut wmi_host_ext_resource_config) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_ext_resource_config).is_some() {
        return (((*((*(wmi_handle)).ops)).send_ext_resource_config).unwrap_unchecked())(wmi_handle, ext_cfg);
    }
    return (((16 as i32)) as u32);
}

// source line 1942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_rtt_meas_req_test_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut rtt_meas_req_test_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_rtt_meas_req_test_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_rtt_meas_req_test_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_rtt_meas_req_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut rtt_meas_req_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_rtt_meas_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_rtt_meas_req_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lci_set_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut lci_set_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lci_set_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lci_set_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lcr_set_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut lcr_set_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lcr_set_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lcr_set_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_rtt_keepalive_req_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut rtt_keepalive_req_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_rtt_keepalive_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_rtt_keepalive_req_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 1992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_periodic_chan_stats_config_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut periodic_chan_stats_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_periodic_chan_stats_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_periodic_chan_stats_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_get_user_position_cmd(mut wmi_handle: *mut wmi_unified, mut value: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_user_position_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_user_position_cmd).unwrap_unchecked())(wmi_handle, value);
    }
    return (((16 as i32)) as u32);
}

// source line 2014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_get_peer_mumimo_tx_count_cmd(mut wmi_handle: *mut wmi_unified, mut value: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_peer_mumimo_tx_count_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_peer_mumimo_tx_count_cmd).unwrap_unchecked())(wmi_handle, value);
    }
    return (((16 as i32)) as u32);
}

// source line 2024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_reset_peer_mumimo_tx_count_cmd(mut wmi_handle: *mut wmi_unified, mut value: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_reset_peer_mumimo_tx_count_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_reset_peer_mumimo_tx_count_cmd).unwrap_unchecked())(wmi_handle, value);
    }
    return (((16 as i32)) as u32);
}

// source line 2036
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ctl_failsafe_check_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_pdev_ctl_failsafe_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ctl_failsafe_check_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ctl_failsafe_check_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_fips_event_data(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_fips_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_fips_event_data).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_fips_event_data).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_pn(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_get_pn_event) -> u32 {
    if ((*((*(wmi_hdl)).ops)).extract_get_pn_data).is_some() {
        return (((*((*(wmi_hdl)).ops)).extract_get_pn_data).unwrap_unchecked())(wmi_hdl, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_rxpn(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_get_rxpn_event) -> u32 {
    if ((*((*(wmi_hdl)).ops)).extract_get_rxpn_data).is_some() {
        return (((*((*(wmi_hdl)).ops)).extract_get_rxpn_data).unwrap_unchecked())(wmi_hdl, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_encrypt_decrypt_resp_params(mut wmi_hdl: *mut core::ffi::c_void, mut evt_buf: *mut core::ffi::c_void, mut param: *mut disa_encrypt_decrypt_resp_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = ((wmi_hdl) as *mut wmi_unified);
    if ((*((*(wmi_handle)).ops)).extract_encrypt_decrypt_resp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_encrypt_decrypt_resp_event).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mgmt_rx_params(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut hdr: *mut mgmt_rx_event_params, mut bufp: *mut *mut u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mgmt_rx_params).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mgmt_rx_params).unwrap_unchecked())(wmi_handle, evt_buf, hdr, bufp);
    }
    return (((16 as i32)) as u32);
}

// source line 2124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mgmt_rx_ext_params(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut params: *mut mgmt_rx_event_ext_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mgmt_rx_ext_params).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mgmt_rx_ext_params).unwrap_unchecked())(wmi_handle, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 2171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_frame_pn_params(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut pn_params: *mut frame_pn_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_frame_pn_params).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_frame_pn_params).unwrap_unchecked())(wmi_handle, evt_buf, pn_params);
    }
    return (((16 as i32)) as u32);
}

// source line 2183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_is_conn_ap_frame(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut is_conn_ap_frm: *mut frm_conn_ap) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_is_conn_ap_frame).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_is_conn_ap_frame).unwrap_unchecked())(wmi_handle, evt_buf, is_conn_ap_frm);
    }
    return (((16 as i32)) as u32);
}

// source line 2195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_roam_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_roam_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_roam_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_roam_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_scan_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut scan_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_scan_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_scan_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_nlo_match_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut scan_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_nlo_match_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_nlo_match_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_nlo_complete_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut scan_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_nlo_complete_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_nlo_complete_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mu_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_mu_report_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mu_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mu_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mu_db_entry(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut idx: u8, mut param: *mut wmi_host_mu_db_entry) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mu_db_entry).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mu_db_entry).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mumimo_tx_count_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_peer_txmu_cnt_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mumimo_tx_count_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mumimo_tx_count_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_gid_userpos_list_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_peer_gid_userpos_list_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_gid_userpos_list_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_gid_userpos_list_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_esp_estimate_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut esp_estimation_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_esp_estimation_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_esp_estimation_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_gpio_input_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut gpio_num: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_gpio_input_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_gpio_input_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, gpio_num);
    }
    return (((16 as i32)) as u32);
}

// source line 2308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_reserve_ast_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_proxy_ast_reserve_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_reserve_ast_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_reserve_ast_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_generic_buffer_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_pdev_generic_buffer_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_generic_buffer_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_generic_buffer_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_ratecode_list_ev(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut peer_mac: *mut u8, mut pdev_id: *mut u32, mut rate_cap: *mut wmi_sa_rate_cap) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_ratecode_list_ev).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_ratecode_list_ev).unwrap_unchecked())(wmi_handle, evt_buf, peer_mac, pdev_id, rate_cap);
    }
    return (((16 as i32)) as u32);
}

// source line 2345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_comb_phyerr(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut datalen: u16, mut buf_offset: *mut u16, mut phyerr: *mut _wmi_host_phyerr) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_comb_phyerr).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_comb_phyerr).unwrap_unchecked())(wmi_handle, evt_buf, datalen, buf_offset, phyerr);
    }
    return (((16 as i32)) as u32);
}

// source line 2358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_single_phyerr(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut datalen: u16, mut buf_offset: *mut u16, mut phyerr: *mut _wmi_host_phyerr) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_single_phyerr).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_single_phyerr).unwrap_unchecked())(wmi_handle, evt_buf, datalen, buf_offset, phyerr);
    }
    return (((16 as i32)) as u32);
}

// source line 2371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_composite_phyerr(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut datalen: u16, mut phyerr: *mut _wmi_host_phyerr) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_composite_phyerr).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_composite_phyerr).unwrap_unchecked())(wmi_handle, evt_buf, datalen, phyerr);
    }
    return (((16 as i32)) as u32);
}

// source line 2383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pmf_bcn_protect_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut bcn_stats: *mut wmi_host_pmf_bcn_protect_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pmf_bcn_protect_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pmf_bcn_protect_stats).unwrap_unchecked())(wmi_handle, evt_buf, bcn_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_unit_test(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut unit_test: *mut wmi_unit_test_event, mut maxspace: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_unit_test).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_unit_test).unwrap_unchecked())(wmi_handle, evt_buf, unit_test, maxspace);
    }
    return (((16 as i32)) as u32);
}

// source line 2405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_ext_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut pdev_ext_stats: *mut wmi_host_pdev_ext_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_ext_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_ext_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, pdev_ext_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_rtt_hdr(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut ev: *mut wmi_host_rtt_event_hdr) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_rtt_hdr).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_rtt_hdr).unwrap_unchecked())(wmi_handle, evt_buf, ev);
    }
    return (((16 as i32)) as u32);
}

// source line 2426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_bcnflt_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut bcnflt_stats: *mut wmi_host_bcnflt_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_bcnflt_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_bcnflt_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, bcnflt_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_rtt_ev(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut ev: *mut wmi_host_rtt_meas_event, mut hdump: *mut u8, mut hdump_len: u16) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_rtt_ev).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_rtt_ev).unwrap_unchecked())(wmi_handle, evt_buf, ev, hdump, hdump_len);
    }
    return (((16 as i32)) as u32);
}

// source line 2448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_retry_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_retry_stats: *mut wmi_host_peer_retry_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_retry_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_retry_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, peer_retry_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_rtt_error_report_ev(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut ev: *mut wmi_host_rtt_error_report_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_rtt_error_report_ev).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_rtt_error_report_ev).unwrap_unchecked())(wmi_handle, evt_buf, ev);
    }
    return (((16 as i32)) as u32);
}

// source line 2471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_chan_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut chan_stats: *mut wmi_host_chan_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_chan_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_chan_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, chan_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_thermal_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut temp: *mut u32, mut level: *mut u32, mut therm_throt_levels: *mut u32, mut tt_stats: *mut thermal_throt_level_stats, mut pdev_id: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_thermal_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_thermal_stats).unwrap_unchecked())(wmi_handle, evt_buf, temp, level, therm_throt_levels, tt_stats, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 2497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_profile_ctx(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut profile_ctx: *mut wmi_host_wlan_profile_ctx_t) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_profile_ctx).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_profile_ctx).unwrap_unchecked())(wmi_handle, evt_buf, profile_ctx);
    }
    return (((16 as i32)) as u32);
}

// source line 2508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_thermal_level_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut idx: u8, mut levelcount: *mut u32, mut dccount: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_thermal_level_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_thermal_level_stats).unwrap_unchecked())(wmi_handle, evt_buf, idx, levelcount, dccount);
    }
    return (((16 as i32)) as u32);
}

// source line 2520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_profile_data(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut idx: u8, mut profile_data: *mut wmi_host_wlan_profile_t) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_profile_data).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_profile_data).unwrap_unchecked())(wmi_handle, evt_buf, idx, profile_data);
    }
    return (((16 as i32)) as u32);
}

// source line 2530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_bss_chan_info_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut bss_chan_info: *mut wmi_host_pdev_bss_chan_info_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_bss_chan_info_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_bss_chan_info_event).unwrap_unchecked())(wmi_handle, evt_buf, bss_chan_info);
    }
    return (((16 as i32)) as u32);
}

// source line 2542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_tx_data_traffic_ctrl_ev(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut ev: *mut wmi_host_tx_data_traffic_ctrl_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_tx_data_traffic_ctrl_ev).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_tx_data_traffic_ctrl_ev).unwrap_unchecked())(wmi_handle, evt_buf, ev);
    }
    return (((16 as i32)) as u32);
}

// source line 2553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_extd_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut vdev_extd_stats: *mut wmi_host_vdev_extd_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_extd_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_extd_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, vdev_extd_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_bcn_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut vdev_bcn_stats: *mut wmi_host_bcn_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_bcn_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_bcn_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, vdev_bcn_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_nac_rssi_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_nac_rssi_stats: *mut wmi_host_vdev_nac_rssi_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_nac_rssi_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_nac_rssi_stats).unwrap_unchecked())(wmi_handle, evt_buf, vdev_nac_rssi_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_prb_fils_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut vdev_prb_fils_stats: *mut wmi_host_vdev_prb_fils_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_prb_fils_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_prb_fils_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, vdev_prb_fils_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 2596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_power_dbg_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_power_dbg_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_power_dbg_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_power_dbg_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_btcoex_wlan_priority_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut btcoex_cfg_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_btcoex_wlan_priority_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_btcoex_wlan_priority_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_btcoex_duty_cycle_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut btcoex_cfg_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_btcoex_duty_cycle_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_btcoex_duty_cycle_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_egid_info_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut esl_egid_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_egid_info_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_egid_info_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_service_ready_ext(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut wlan_psoc_host_service_ext_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_service_ready_ext).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_service_ready_ext).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut wlan_psoc_host_service_ext2_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbs_or_sbs_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut sbs_lower_band_end_freq: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbs_or_sbs_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbs_or_sbs_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, sbs_lower_band_end_freq);
    }
    return (((16 as i32)) as u32);
}

// source line 2674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_sar_cap_service_ready_ext(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut ext_param: *mut wlan_psoc_host_service_ext_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_sar_cap_service_ready_ext).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_sar_cap_service_ready_ext).unwrap_unchecked())(wmi_handle, evt_buf, ext_param);
    }
    return (((16 as i32)) as u32);
}

// source line 2687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_sar_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut ext2_param: *mut wlan_psoc_host_service_ext2_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_sar_cap_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_sar_cap_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, ext2_param);
    }
    return (((16 as i32)) as u32);
}

// source line 2700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_hw_mode_cap_service_ready_ext(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut hw_mode_idx: u8, mut param: *mut wlan_psoc_host_hw_mode_caps) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_hw_mode_cap_service_ready_ext).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_hw_mode_cap_service_ready_ext).unwrap_unchecked())(wmi_handle, evt_buf, hw_mode_idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mac_phy_cap_service_ready_ext(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut hw_mode_id: u8, mut phy_id: u8, mut param: *mut wlan_psoc_host_mac_phy_caps) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mac_phy_cap_service_ready_ext).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mac_phy_cap_service_ready_ext).unwrap_unchecked())(wmi_handle, evt_buf, hw_mode_id, phy_id, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mac_phy_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut hw_mode_id: u8, mut phy_id: u8, mut phy_idx: u8, mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps_ext2) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mac_phy_cap_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mac_phy_cap_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, hw_mode_id, phy_id, phy_idx, mac_phy_cap);
    }
    return (((16 as i32)) as u32);
}

// source line 2744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_reg_cap_service_ready_ext(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut phy_idx: u8, mut param: *mut wlan_psoc_host_hal_reg_capabilities_ext) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_reg_cap_service_ready_ext).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_reg_cap_service_ready_ext).unwrap_unchecked())(wmi_handle, evt_buf, phy_idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_ring_cap_service_ready_ext(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut wlan_psoc_host_dbr_ring_caps) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_ring_cap_service_ready_ext).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_ring_cap_service_ready_ext).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_ring_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut wlan_psoc_host_dbr_ring_caps) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_ring_cap_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_ring_cap_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_scan_radio_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut wlan_psoc_host_scan_radio_caps) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_scan_radio_cap_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_scan_radio_cap_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_msdu_idx_qtype_map_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut msdu_qtype: *mut u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_msdu_idx_qtype_map_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_msdu_idx_qtype_map_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, idx, msdu_qtype);
    }
    return (((16 as i32)) as u32);
}

// source line 2811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_sw_cal_ver_ext2(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut cal: *mut wmi_host_sw_cal_ver) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_sw_cal_ver_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_sw_cal_ver_ext2).unwrap_unchecked())(wmi_handle, event, cal);
    }
    return (((16 as i32)) as u32);
}

// source line 2824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_sscan_fw_cmd_fixed_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut spectral_startscan_resp_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_sscan_fw_cmd_fixed_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_sscan_fw_cmd_fixed_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_sscan_fft_bin_index(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut spectral_fft_bin_markers_160_165mhz) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_sscan_fft_bin_index).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_sscan_fft_bin_index).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_spectral_session_chan_info(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut chan_info: *mut spectral_session_chan_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_spectral_session_chan_info).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_spectral_session_chan_info).unwrap_unchecked())(wmi_handle, event, chan_info);
    }
    return (((16 as i32)) as u32);
}

// source line 2862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_spectral_session_detector_info(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut det_info: *mut spectral_session_det_info, mut idx: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_spectral_session_detector_info).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_spectral_session_detector_info).unwrap_unchecked())(wmi_handle, event, det_info, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 2875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_spectral_caps_fixed_param(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut param: *mut spectral_capabilities_event_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_spectral_caps_fixed_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_spectral_caps_fixed_param).unwrap_unchecked())(wmi_handle, event, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_spectral_scan_bw_caps(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut bw_caps: *mut spectral_scan_bw_capabilities) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_spectral_scan_bw_caps).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_spectral_scan_bw_caps).unwrap_unchecked())(wmi_handle, event, bw_caps);
    }
    return (((16 as i32)) as u32);
}

// source line 2897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_spectral_fft_size_caps(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut fft_size_caps: *mut spectral_fft_size_capabilities) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_spectral_fft_size_caps).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_spectral_fft_size_caps).unwrap_unchecked())(wmi_handle, event, fft_size_caps);
    }
    return (((16 as i32)) as u32);
}

// source line 2909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_spectral_scaling_params_service_ready_ext(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut wlan_psoc_host_spectral_scaling_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_scaling_params_service_ready_ext).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_scaling_params_service_ready_ext).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_utf_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut wmi_host_pdev_utf_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_utf_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_utf_event).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_qvit_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut wmi_host_pdev_qvit_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_qvit_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_qvit_event).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_coex_ver_cfg_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut coex_ver_cfg_t) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_coex_ver_cfg_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_coex_ver_cfg_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_coex_config_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut coex_config_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_coex_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_coex_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 2993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_coex_multi_config_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut coex_multi_config) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_coex_multi_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_coex_multi_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_dbam_config_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut coex_dbam_config_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_dbam_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_dbam_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbam_config_response(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut resp: *mut coex_dbam_config_resp) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbam_config_resp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbam_config_resp_event).unwrap_unchecked())(wmi_handle, evt_buf, resp);
    }
    return (((16 as i32)) as u32);
}

// source line 3028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_request_get_rcpi_cmd(mut wmi_handle: *mut wmi_unified, mut get_rcpi_param: *mut rcpi_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_rcpi_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_rcpi_cmd).unwrap_unchecked())(wmi_handle, get_rcpi_param);
    }
    return (((16 as i32)) as u32);
}

// source line 3039
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_rcpi_response_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut res: *mut rcpi_res) -> u32 {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    if ((*(ops)).extract_rcpi_response_event).is_some() {
        return (((*(ops)).extract_rcpi_response_event).unwrap_unchecked())(wmi_handle, evt_buf, res);
    }
    return (((16 as i32)) as u32);
}

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_dfs_phyerr_offload_en_cmd(mut wmi_handle: *mut wmi_unified, mut pdev_id: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_dfs_phyerr_offload_en_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_dfs_phyerr_offload_en_cmd).unwrap_unchecked())(wmi_handle, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_dfs_phyerr_offload_dis_cmd(mut wmi_handle: *mut wmi_unified, mut pdev_id: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_dfs_phyerr_offload_dis_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_dfs_phyerr_offload_dis_cmd).unwrap_unchecked())(wmi_handle, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_chainmask_tables(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut chainmask_table: *mut wlan_psoc_host_chainmask_table) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_chainmask_tables).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_chainmask_tables).unwrap_unchecked())(wmi_handle, evt_buf, chainmask_table);
    }
    return (((16 as i32)) as u32);
}

// source line 3134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_country_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut set_country) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_country_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_country_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_action_oui_cmd(mut wmi_handle: *mut wmi_unified, mut req: *mut action_oui_request) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_action_oui_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_action_oui_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 3157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_dump_wds_table_cmd(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wds_entry_list_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wds_entry_list_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 3166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_wds_entry(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut wds_entry: *mut wdsentry, mut idx: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_wds_entry).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_wds_entry).unwrap_unchecked())(wmi_handle, evt_buf, wds_entry, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 3178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_obss_detection_cfg_cmd(mut wmi_handle: *mut wmi_unified, mut obss_cfg_param: *mut wmi_obss_detection_cfg_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_obss_detection_cfg_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_obss_detection_cfg_cmd).unwrap_unchecked())(wmi_handle, obss_cfg_param);
    }
    return (((16 as i32)) as u32);
}

// source line 3189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_obss_detection_info(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut info: *mut wmi_obss_detect_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_obss_detection_info).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_obss_detection_info).unwrap_unchecked())(data, info);
    }
    return (((16 as i32)) as u32);
}

// source line 3202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_fils_enable_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut config_fils_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_fils_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_fils_enable_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_green_ap_egap_status_info(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut egap_status_info_params: *mut wlan_green_ap_egap_status_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_green_ap_egap_status_info).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_green_ap_egap_status_info).unwrap_unchecked())(evt_buf, egap_status_info_params);
    }
    return (((16 as i32)) as u32);
}

// source line 3226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_ch_width_from_phy_mode(mut wmi_handle: *mut wmi_unified, mut phymode: u32) -> u32 {
    if ((((phymode) >= ((0 as u32)))) && (((phymode) < ((((33 as i32)) as u32))))) {
        return (*((((&raw const (mode_to_width))) as *const u32)).wrapping_offset((phymode) as isize));
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 3241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_cca_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut stats: *mut wmi_host_congestion_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_cca_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_cca_stats).unwrap_unchecked())(wmi_handle, evt_buf, stats);
    }
    return (((16 as i32)) as u32);
}

// source line 3314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_roam_scan_stats_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_roam_scan_stats_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_stats_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_stats_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 3325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_cipher_to_wmi_cipher(mut crypto_cipher: u32) -> u8 {
    match ((crypto_cipher) as i128) {
        17 => '__kf_sw_1: {
            return (0 as u8);
        },
        0 | 15 | 16 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
        },
        4 | 13 => '__kf_sw_1: {
            return (((5 as i32)) as u8);
        },
        3 | 7 => '__kf_sw_1: {
            return (((4 as i32)) as u8);
        },
        6 => '__kf_sw_1: {
            return (((7 as i32)) as u8);
        },
        11 | 12 => '__kf_sw_1: {
            return (((10 as i32)) as u8);
        },
        9 | 10 => '__kf_sw_1: {
            return (((9 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 3356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_cipher_to_cdp_sec_type(mut crypto_cipher: u32) -> u32 {
    match ((crypto_cipher) as i128) {
        17 => '__kf_sw_1: {
            return (0 as u32);
        },
        0 | 15 | 16 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        4 | 13 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 3386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_scan_stats_res_evt(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_id: *mut u32, mut res_param: *mut *mut wmi_roam_scan_stats_res) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_scan_stats_res_evt).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_scan_stats_res_evt).unwrap_unchecked())(wmi, evt_buf, vdev_id, res_param);
    }
    return (((16 as i32)) as u32);
}

// source line 3399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_offload_bcn_tx_status_evt(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_id: *mut u32, mut tx_status: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_offload_bcn_tx_status_evt).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_offload_bcn_tx_status_evt).unwrap_unchecked())(wmi_handle, evt_buf, vdev_id, tx_status);
    }
    return (((16 as i32)) as u32);
}

// source line 3411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_obss_spatial_reuse_set_cmd(mut wmi_handle: *mut wmi_unified, mut obss_spatial_reuse_param: *mut wmi_host_obss_spatial_reuse_set_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_obss_spatial_reuse_set).is_some() {
        return (((*((*(wmi_handle)).ops)).send_obss_spatial_reuse_set).unwrap_unchecked())(wmi_handle, obss_spatial_reuse_param);
    }
    return (((16 as i32)) as u32);
}

// source line 3423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_obss_spatial_reuse_set_def_thresh_cmd(mut wmi_handle: *mut wmi_unified, mut thresh: *mut wmi_host_obss_spatial_reuse_set_def_thresh) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_obss_spatial_reuse_set_def_thresh).is_some() {
        return (((*((*(wmi_handle)).ops)).send_obss_spatial_reuse_set_def_thresh).unwrap_unchecked())(wmi_handle, thresh);
    }
    return (((16 as i32)) as u32);
}

// source line 3434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_self_srg_bss_color_bitmap_set_cmd(mut wmi_handle: *mut wmi_unified, mut bitmap_0: u32, mut bitmap_1: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_self_srg_bss_color_bitmap_set).is_some() {
        return (((*((*(wmi_handle)).ops)).send_self_srg_bss_color_bitmap_set).unwrap_unchecked())(wmi_handle, bitmap_0, bitmap_1, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_self_srg_partial_bssid_bitmap_set_cmd(mut wmi_handle: *mut wmi_unified, mut bitmap_0: u32, mut bitmap_1: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_self_srg_partial_bssid_bitmap_set).is_some() {
        return (((*((*(wmi_handle)).ops)).send_self_srg_partial_bssid_bitmap_set).unwrap_unchecked())(wmi_handle, bitmap_0, bitmap_1, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_self_srg_obss_color_enable_bitmap_cmd(mut wmi_handle: *mut wmi_unified, mut bitmap_0: u32, mut bitmap_1: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_self_srg_obss_color_enable_bitmap).is_some() {
        return (((*((*(wmi_handle)).ops)).send_self_srg_obss_color_enable_bitmap).unwrap_unchecked())(wmi_handle, bitmap_0, bitmap_1, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_self_srg_obss_bssid_enable_bitmap_cmd(mut wmi_handle: *mut wmi_unified, mut bitmap_0: u32, mut bitmap_1: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_self_srg_obss_bssid_enable_bitmap).is_some() {
        return (((*((*(wmi_handle)).ops)).send_self_srg_obss_bssid_enable_bitmap).unwrap_unchecked())(wmi_handle, bitmap_0, bitmap_1, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_self_non_srg_obss_color_enable_bitmap_cmd(mut wmi_handle: *mut wmi_unified, mut bitmap_0: u32, mut bitmap_1: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_self_non_srg_obss_color_enable_bitmap).is_some() {
        return (((*((*(wmi_handle)).ops)).send_self_non_srg_obss_color_enable_bitmap).unwrap_unchecked())(wmi_handle, bitmap_0, bitmap_1, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_self_non_srg_obss_bssid_enable_bitmap_cmd(mut wmi_handle: *mut wmi_unified, mut bitmap_0: u32, mut bitmap_1: u32, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_self_non_srg_obss_bssid_enable_bitmap).is_some() {
        return (((*((*(wmi_handle)).ops)).send_self_non_srg_obss_bssid_enable_bitmap).unwrap_unchecked())(wmi_handle, bitmap_0, bitmap_1, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_convert_pdev_id_host_to_target(mut wmi_handle: *mut wmi_unified, mut host_pdev_id: u32, mut target_pdev_id: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).is_some() {
        (*(target_pdev_id)) = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, host_pdev_id);
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 3552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_bss_color_change_enable_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut enable: bool) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_bss_color_change_enable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_bss_color_change_enable_cmd).unwrap_unchecked())(wmi_handle, vdev_id, enable);
    }
    return (((16 as i32)) as u32);
}

// source line 3563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_obss_color_collision_cfg_cmd(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wmi_obss_color_collision_cfg_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_obss_color_collision_cfg_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_obss_color_collision_cfg_cmd).unwrap_unchecked())(wmi_handle, cfg);
    }
    return (((16 as i32)) as u32);
}

// source line 3574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_obss_color_collision_info(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut info: *mut wmi_obss_color_collision_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_obss_color_collision_info).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_obss_color_collision_info).unwrap_unchecked())(data, info);
    }
    return (((16 as i32)) as u32);
}

// source line 3585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_mws_coex_req_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut cmd_id: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_mws_coex_status_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_mws_coex_status_req_cmd).unwrap_unchecked())(wmi_handle, vdev_id, cmd_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_oem_response_param(mut wmi_hdl: *mut wmi_unified, mut resp_buf: *mut core::ffi::c_void, mut oem_resp_param: *mut wmi_oem_response_param) -> u32 {
    if ((*((*(wmi_hdl)).ops)).extract_oem_response_param).is_some() {
        return (((*((*(wmi_hdl)).ops)).extract_oem_response_param).unwrap_unchecked())(wmi_hdl, resp_buf, oem_resp_param);
    }
    return (((16 as i32)) as u32);
}

// source line 3613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pasn_peer_create_req(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut wifi_pos_pasn_peer_data) -> u32 {
    if ((*((*(wmi)).ops)).extract_pasn_peer_create_req_event).is_some() {
        return (((*((*(wmi)).ops)).extract_pasn_peer_create_req_event).unwrap_unchecked())(wmi, evt_buf, dst);
    }
    return (((16 as i32)) as u32);
}

// source line 3625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pasn_peer_delete_req(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut wifi_pos_pasn_peer_data) -> u32 {
    if ((*((*(wmi)).ops)).extract_pasn_peer_delete_req_event).is_some() {
        return (((*((*(wmi)).ops)).extract_pasn_peer_delete_req_event).unwrap_unchecked())(wmi, evt_buf, dst);
    }
    return (((16 as i32)) as u32);
}

// source line 3637
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_rtt_pasn_auth_status_cmd(mut wmi: *mut wmi_unified, mut data: *mut wlan_pasn_auth_status) -> u32 {
    if ((*((*(wmi)).ops)).send_rtt_pasn_auth_status_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_rtt_pasn_auth_status_cmd).unwrap_unchecked())(wmi, data);
    }
    return (((16 as i32)) as u32);
}

// source line 3647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_rtt_pasn_deauth_cmd(mut wmi: *mut wmi_unified, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    if ((*((*(wmi)).ops)).send_rtt_pasn_deauth_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_rtt_pasn_deauth_cmd).unwrap_unchecked())(wmi, peer_mac);
    }
    return (((16 as i32)) as u32);
}

// source line 3656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_hw_mode_resp(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut cmd_status: *mut u32) -> u32 {
    if ((*((*(wmi)).ops)).extract_hw_mode_resp_event).is_some() {
        return (((*((*(wmi)).ops)).extract_hw_mode_resp_event).unwrap_unchecked())(wmi, evt_buf, cmd_status);
    }
    return (((16 as i32)) as u32);
}

// source line 3668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_rf_path_resp(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut cmd_status: *mut u32) -> u32 {
    if ((*((*(wmi)).ops)).extract_rf_path_resp).is_some() {
        return (((*((*(wmi)).ops)).extract_rf_path_resp).unwrap_unchecked())(wmi, evt_buf, cmd_status);
    }
    return (((16 as i32)) as u32);
}

// source line 3681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_ani_level_cmd_send(mut wmi_handle: *mut wmi_unified, mut freqs: *mut u32, mut num_freqs: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_ani_level_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_ani_level_cmd).unwrap_unchecked())(wmi_handle, freqs, num_freqs);
    }
    return (((16 as i32)) as u32);
}

// source line 3692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_ani_level(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut info: *mut *mut wmi_host_ani_level_event, mut num_channels: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ani_level).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ani_level).unwrap_unchecked())(data, info, num_channels);
    }
    return (((16 as i32)) as u32);
}

// source line 3706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_trigger_stats(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut trig: *mut wmi_roam_trigger_info, mut idx: u8, mut btm_idx: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_trigger_stats).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_trigger_stats).unwrap_unchecked())(wmi, evt_buf, trig, idx, btm_idx);
    }
    return (((16 as i32)) as u32);
}

// source line 3719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_scan_stats(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut wmi_roam_scan_data, mut idx: u8, mut chan_idx: u8, mut ap_idx: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_scan_stats).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_scan_stats).unwrap_unchecked())(wmi, evt_buf, dst, idx, chan_idx, ap_idx);
    }
    return (((16 as i32)) as u32);
}

// source line 3759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_result_stats(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut dst: *mut wmi_roam_result, mut idx: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_result_stats).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_result_stats).unwrap_unchecked())(wmi, buf, dst, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 3770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_11kv_stats(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut wmi_neighbor_report_data, mut idx: u8, mut rpt_idx: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_11kv_stats).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_11kv_stats).unwrap_unchecked())(wmi, evt_buf, dst, idx, rpt_idx);
    }
    return (((16 as i32)) as u32);
}

// source line 3830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_injector_frame_config_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_host_injector_frame_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_injector_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_injector_config_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_cp_stats_cmd(mut wmi_handle: *mut wmi_unified, mut buf_ptr: *mut core::ffi::c_void, mut buf_len: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_cp_stats_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_cp_stats_cmd).unwrap_unchecked())(wmi_handle, buf_ptr, buf_len);
    }
    return (((16 as i32)) as u32);
}

// source line 3851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_halphy_stats_cmd(mut wmi_handle: *mut wmi_unified, mut buf_ptr: *mut core::ffi::c_void, mut buf_len: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_halphy_stats_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_halphy_stats_cmd).unwrap_unchecked())(wmi_handle, buf_ptr, buf_len);
    }
    return (((16 as i32)) as u32);
}

// source line 3863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_cp_stats_more_pending(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut more_flag: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_cp_stats_more_pending).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_cp_stats_more_pending).unwrap_unchecked())(wmi_handle, evt_buf, more_flag);
    }
    return (((16 as i32)) as u32);
}

// source line 3875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_halphy_stats_end_of_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut end_of_event_flag: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_halphy_stats_end_of_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_halphy_stats_end_of_event).unwrap_unchecked())(wmi_handle, evt_buf, end_of_event_flag);
    }
    return (((16 as i32)) as u32);
}

// source line 3889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_halphy_stats_event_count(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut event_count_flag: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_halphy_stats_event_count).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_halphy_stats_event_count).unwrap_unchecked())(wmi_handle, evt_buf, event_count_flag);
    }
    return (((16 as i32)) as u32);
}

// source line 3902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_vdev_tsf_tstamp_action_cmd(mut wmi_hdl: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = wmi_hdl;
    if ((*((*(wmi_handle)).ops)).send_vdev_tsf_tstamp_action_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_tsf_tstamp_action_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 3914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_tsf_report_event(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut wmi_host_tsf_event) -> u32 {
    let mut wmi_handle: *mut wmi_unified = wmi_hdl;
    if ((*((*(wmi_handle)).ops)).extract_vdev_tsf_report_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_tsf_report_event).unwrap_unchecked())(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), param);
    }
    return (((16 as i32)) as u32);
}

// source line 3927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_csa_switch_count_status(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut pdev_csa_switch_count_status) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_csa_switch_count_status).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_csa_switch_count_status).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_set_tpc_power_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut param: *mut reg_tpc_power_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_tpc_power_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_tpc_power_cmd).unwrap_unchecked())(wmi_handle, vdev_id, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dpd_status_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_pdev_get_dpd_status_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dpd_status_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dpd_status_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_halphy_cal_status_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_pdev_get_halphy_cal_status_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_halphy_cal_status_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_halphy_cal_status_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 3992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_halphy_cal_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_host_pdev_set_halphy_cal_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_halphy_cal_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_halphy_cal_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 4004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_set_halphy_cal(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_host_send_set_halphy_cal_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_halphy_cal).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_halphy_cal).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 4027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_set_mac_addr(mut wmi_handle: *mut wmi_unified, mut params: *mut set_mac_addr_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_mac_address_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_mac_address_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 4036
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_update_mac_address_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_id: *mut u8, mut status: *mut u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_update_mac_address_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_update_mac_address_event).unwrap_unchecked())(wmi_handle, evt_buf, vdev_id, status);
    }
    return (((16 as i32)) as u32);
}

// source line 4049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_quiet_offload_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut quiet_event: *mut vdev_sta_quiet_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_quiet_offload_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_quiet_offload_event).unwrap_unchecked())(wmi_handle, evt_buf, quiet_event);
    }
    return (((16 as i32)) as u32);
}

// source line 4074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pn_mgmt_rxfilter_send_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut vdev_pn_mgmt_rxfilter_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_pn_mgmt_rxfilter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_pn_mgmt_rxfilter_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 4085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pktlog_decode_info_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut pdev_id: *mut u8, mut software_image: *mut u8, mut chip_info: *mut u8, mut pktlog_json_version: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pktlog_decode_info_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pktlog_decode_info_event).unwrap_unchecked())(wmi_handle, evt_buf, pdev_id, software_image, chip_info, pktlog_json_version);
    }
    return (((16 as i32)) as u32);
}

// source line 4099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_telemetry_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut pdev_stats: *mut wmi_host_pdev_telemetry_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_telemetry_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_telemetry_stats).unwrap_unchecked())(wmi_handle, evt_buf, pdev_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 4111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_feature_set_cmd_send(mut wmi_handle: *mut wmi_unified, mut feature_set: *mut target_feature_set) -> u32 {
    if ((*((*(wmi_handle)).ops)).feature_set_cmd_send).is_some() {
        return (((*((*(wmi_handle)).ops)).feature_set_cmd_send).unwrap_unchecked())(wmi_handle, feature_set);
    }
    return (((16 as i32)) as u32);
}

// source line 4123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_update_edca_pifs_param(mut wmi_handle: *mut wmi_unified, mut edca_pifs_param: *mut edca_pifs_vparam) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_update_edca_pifs_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_update_edca_pifs_param_cmd).unwrap_unchecked())(wmi_handle, edca_pifs_param);
    }
    return (((16 as i32)) as u32);
}

// source line 4134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_sap_coex_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut cap: *mut wmi_host_coex_fix_chan_cap) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_sap_coex_cap_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_sap_coex_cap_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, cap);
    }
    return (((16 as i32)) as u32);
}

// source line 4147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_csa_ie_received_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_id: *mut u8, mut csa_event: *mut csa_offload_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_csa_ie_received_ev_params).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_csa_ie_received_ev_params).unwrap_unchecked())(wmi_handle, evt_buf, vdev_id, csa_event);
    }
    return (((16 as i32)) as u32);
}

// source line 4158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_aux_dev_cap_service_ready_ext2(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut wlan_psoc_host_aux_dev_caps) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_aux_dev_cap_service_ready_ext2).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_aux_dev_cap_service_ready_ext2).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 4172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_active_traffic_map_send(mut wmi_handle: *mut wmi_unified, mut param: *mut peer_active_traffic_map_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_active_traffic_map_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_active_traffic_map_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 4182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_sap_suspend_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut vdev_suspend_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_sap_suspend_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_sap_suspend_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 4280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_opm_stats_cmd(mut wmi_handle: *mut wmi_unified, mut pdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_opm_stats_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_opm_stats_cmd).unwrap_unchecked())(wmi_handle, pdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 4292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_sta_vdev_report_ap_oper_bw_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_sta_vdev_report_ap_oper_bw_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_sta_vdev_report_ap_oper_bw_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_sta_vdev_report_ap_oper_bw_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 4302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_cached_scan_report_cmd_send(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_cached_scan_report_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_cached_scan_report_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((29 as i32)) as u32);
}

// source line 4310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_cached_scan_report_ev_params(mut wmi_handle: *mut wmi_unified, mut ev_data: *mut core::ffi::c_void, mut data_len: u32) -> *mut core::ffi::c_void {
    if ((*((*(wmi_handle)).ops)).extract_cached_scan_report_ev_params).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_cached_scan_report_ev_params).unwrap_unchecked())(wmi_handle, ev_data, data_len);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

