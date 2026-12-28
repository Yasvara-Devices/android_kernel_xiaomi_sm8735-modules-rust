// ===========================================================================
// LAYER 1: Module Core Logic — dispatcher_init_deinit
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/init_deinit/dispatcher/src/dispatcher_init_deinit.c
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
    pub static mut ops_spectral: dispatcher_spectral_ops = unsafe { core::mem::zeroed() };
}
pub use __globals::ops_spectral;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_psoc_open: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_psoc_open ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_psoc_close: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_psoc_close ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_psoc_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_psoc_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_psoc_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_psoc_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_pdev_open: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_pdev_open ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dispatcher_pdev_close: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dispatcher_pdev_close ; .previous");

// source line 134
unsafe extern "C" fn dispatcher_init_wifi_radar() -> u32 {
    return (0 as u32);
}

// source line 139
unsafe extern "C" fn dispatcher_deinit_wifi_radar() -> u32 {
    return (0 as u32);
}

// source line 144
unsafe extern "C" fn dispatcher_wifi_radar_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 150
unsafe extern "C" fn dispatcher_wifi_radar_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 158
unsafe extern "C" fn dispatcher_init_cfr() -> u32 {
    return wlan_cfr_init();
}

// source line 163
unsafe extern "C" fn dispatcher_deinit_cfr() -> u32 {
    return wlan_cfr_deinit();
}

// source line 168
unsafe extern "C" fn dispatcher_cfr_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return wlan_cfr_pdev_open(pdev);
}

// source line 173
unsafe extern "C" fn dispatcher_cfr_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return wlan_cfr_pdev_close(pdev);
}

// source line 201
unsafe extern "C" fn dispatcher_init_cp_stats() -> u32 {
    return wlan_cp_stats_init();
}

// source line 206
unsafe extern "C" fn dispatcher_deinit_cp_stats() -> u32 {
    return wlan_cp_stats_deinit();
}

// source line 211
unsafe extern "C" fn cp_stats_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_cp_stats_open(psoc);
}

// source line 216
unsafe extern "C" fn cp_stats_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_cp_stats_close(psoc);
}

// source line 221
unsafe extern "C" fn cp_stats_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_cp_stats_enable(psoc);
}

// source line 226
unsafe extern "C" fn cp_stats_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_cp_stats_disable(psoc);
}

// source line 263
unsafe extern "C" fn dispatcher_init_dcs() -> u32 {
    return wlan_dcs_init();
}

// source line 268
unsafe extern "C" fn dispatcher_deinit_dcs() -> u32 {
    return wlan_dcs_deinit();
}

// source line 273
unsafe extern "C" fn dcs_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dcs_enable(psoc);
}

// source line 278
unsafe extern "C" fn dcs_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dcs_disable(psoc);
}

// source line 283
unsafe extern "C" fn dcs_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dcs_psoc_open(psoc);
}

// source line 288
unsafe extern "C" fn dcs_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 343
unsafe extern "C" fn dispatcher_init_son() -> u32 {
    return (0 as u32);
}

// source line 348
unsafe extern "C" fn dispatcher_deinit_son() -> u32 {
    return (0 as u32);
}

// source line 353
unsafe extern "C" fn son_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 358
unsafe extern "C" fn son_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 365
unsafe extern "C" fn dispatcher_regulatory_init() -> u32 {
    return wlan_regulatory_init();
}

// source line 370
unsafe extern "C" fn dispatcher_regulatory_deinit() -> u32 {
    return wlan_regulatory_deinit();
}

// source line 375
unsafe extern "C" fn dispatcher_afc_init() -> u32 {
    return ucfg_afc_init();
}

// source line 380
unsafe extern "C" fn dispatcher_afc_deinit() -> u32 {
    return ucfg_afc_deinit();
}

// source line 385
unsafe extern "C" fn dispatcher_regulatory_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return regulatory_psoc_open(psoc);
}

// source line 391
unsafe extern "C" fn dispatcher_regulatory_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return regulatory_psoc_close(psoc);
}

// source line 440
unsafe extern "C" fn dispatcher_spectral_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 446
unsafe extern "C" fn dispatcher_spectral_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 451
unsafe extern "C" fn spectral_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_spectral_psoc_open(psoc);
}

// source line 456
unsafe extern "C" fn spectral_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_spectral_psoc_close(psoc);
}

// source line 461
unsafe extern "C" fn spectral_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_spectral_psoc_enable(psoc);
}

// source line 466
unsafe extern "C" fn spectral_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_spectral_psoc_disable(psoc);
}

// source line 504
unsafe extern "C" fn dispatcher_regulatory_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return regulatory_pdev_open(pdev);
}

// source line 510
unsafe extern "C" fn dispatcher_regulatory_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return regulatory_pdev_close(pdev);
}

// source line 537
unsafe extern "C" fn dispatcher_init_sa_api() -> u32 {
    return (0 as u32);
}

// source line 542
unsafe extern "C" fn dispatcher_deinit_sa_api() -> u32 {
    return (0 as u32);
}

// source line 547
unsafe extern "C" fn sa_api_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 552
unsafe extern "C" fn sa_api_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 590
unsafe extern "C" fn dispatcher_init_atf() -> u32 {
    return (0 as u32);
}

// source line 595
unsafe extern "C" fn dispatcher_deinit_atf() -> u32 {
    return (0 as u32);
}

// source line 600
unsafe extern "C" fn atf_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 605
unsafe extern "C" fn atf_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 610
unsafe extern "C" fn atf_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 615
unsafe extern "C" fn atf_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 621
unsafe extern "C" fn dispatcher_init_crypto() -> u32 {
    return wlan_crypto_init();
}

// source line 626
unsafe extern "C" fn dispatcher_deinit_crypto() -> u32 {
    return wlan_crypto_deinit();
}

// source line 631
unsafe extern "C" fn dispatcher_crypto_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_crypto_psoc_enable(psoc);
}

// source line 636
unsafe extern "C" fn dispatcher_crypto_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_crypto_psoc_disable(psoc);
}

// source line 642
unsafe extern "C" fn dispatcher_init_wifi_pos() -> u32 {
    return wifi_pos_init();
}

// source line 647
unsafe extern "C" fn dispatcher_deinit_wifi_pos() -> u32 {
    return wifi_pos_deinit();
}

// source line 652
unsafe extern "C" fn dispatcher_wifi_pos_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wifi_pos_psoc_enable(psoc);
}

// source line 657
unsafe extern "C" fn dispatcher_wifi_pos_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wifi_pos_psoc_disable(psoc);
}

// source line 684
unsafe extern "C" fn dispatcher_init_dfs() -> u32 {
    return dfs_init();
}

// source line 689
unsafe extern "C" fn dispatcher_deinit_dfs() -> u32 {
    return dfs_deinit();
}

// source line 694
unsafe extern "C" fn dispatcher_dfs_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wifi_dfs_psoc_enable(psoc);
}

// source line 699
unsafe extern "C" fn dispatcher_dfs_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wifi_dfs_psoc_disable(psoc);
}

// source line 726
unsafe extern "C" fn dispatcher_twt_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return twt_psoc_enable(psoc);
}

// source line 731
unsafe extern "C" fn dispatcher_twt_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return twt_psoc_disable(psoc);
}

// source line 736
unsafe extern "C" fn dispatcher_twt_init() -> u32 {
    return wlan_twt_init();
}

// source line 741
unsafe extern "C" fn dispatcher_twt_deinit() -> u32 {
    return wlan_twt_deinit();
}

// source line 779
unsafe extern "C" fn dispatcher_offchan_txrx_init() -> u32 {
    return (0 as u32);
}

// source line 784
unsafe extern "C" fn dispatcher_offchan_txrx_deinit() -> u32 {
    return (0 as u32);
}

// source line 801
unsafe extern "C" fn dispatcher_splitmac_init() -> u32 {
    return (0 as u32);
}

// source line 806
unsafe extern "C" fn dispatcher_splitmac_deinit() -> u32 {
    return (0 as u32);
}

// source line 814
unsafe extern "C" fn dispatcher_spectral_init() -> u32 {
    return wlan_spectral_init();
}

// source line 819
unsafe extern "C" fn dispatcher_spectral_deinit() -> u32 {
    return wlan_spectral_deinit();
}

// source line 847
unsafe extern "C" fn dispatcher_dbr_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"dispatcher_dbr_psoc_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(tx_ops)).dbr_tx_ops).direct_buf_rx_register_events).is_some() {
        return ((((*(tx_ops)).dbr_tx_ops).direct_buf_rx_register_events).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

// source line 863
unsafe extern "C" fn dispatcher_dbr_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"dispatcher_dbr_psoc_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(tx_ops)).dbr_tx_ops).direct_buf_rx_unregister_events).is_some() {
        return ((((*(tx_ops)).dbr_tx_ops).direct_buf_rx_unregister_events).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

// source line 891
unsafe extern "C" fn dispatcher_green_ap_init() -> u32 {
    return wlan_green_ap_init();
}

// source line 896
unsafe extern "C" fn dispatcher_green_ap_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return wlan_green_ap_pdev_open(pdev);
}

// source line 903
unsafe extern "C" fn dispatcher_green_ap_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 908
unsafe extern "C" fn dispatcher_green_ap_deinit() -> u32 {
    return wlan_green_ap_deinit();
}

// source line 956
unsafe extern "C" fn dispatcher_fd_init() -> u32 {
    return (0 as u32);
}

// source line 961
unsafe extern "C" fn dispatcher_fd_deinit() -> u32 {
    return (0 as u32);
}

// source line 966
unsafe extern "C" fn fd_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 971
unsafe extern "C" fn fd_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 977
unsafe extern "C" fn dispatcher_if_mgr_init() -> u32 {
    return wlan_if_mgr_init();
}

// source line 982
unsafe extern "C" fn dispatcher_if_mgr_deinit() -> u32 {
    return wlan_if_mgr_deinit();
}

// source line 988
unsafe extern "C" fn dispatcher_coex_init() -> u32 {
    return wlan_coex_init();
}

// source line 993
unsafe extern "C" fn dispatcher_coex_deinit() -> u32 {
    return wlan_coex_deinit();
}

// source line 998
unsafe extern "C" fn dispatcher_coex_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_coex_psoc_open(psoc);
}

// source line 1003
unsafe extern "C" fn dispatcher_coex_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_coex_psoc_close(psoc);
}

// source line 1032
unsafe extern "C" fn dbam_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dbam_psoc_enable(psoc);
}

// source line 1037
unsafe extern "C" fn dbam_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dbam_psoc_disable(psoc);
}

// source line 1054
unsafe extern "C" fn mlo_mgr_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_mlo_mgr_psoc_enable(psoc);
}

// source line 1059
unsafe extern "C" fn mlo_mgr_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_mlo_mgr_psoc_disable(psoc);
}

// source line 1076
unsafe extern "C" fn dispatcher_coap_init() -> u32 {
    return wlan_coap_init();
}

// source line 1081
unsafe extern "C" fn dispatcher_coap_deinit() -> u32 {
    return wlan_coap_deinit();
}

// source line 1086
unsafe extern "C" fn coap_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_coap_enable(psoc);
}

// source line 1091
unsafe extern "C" fn coap_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_coap_disable(psoc);
}

// source line 1117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_init() -> u32 {
    '__lbl_out: {
        '__lbl_global_init_fail: {
            '__lbl_mgmt_mlo_mgr_fail: {
                '__lbl_mgmt_txrx_init_fail: {
                    '__lbl_ucfg_scan_init_fail: {
                        '__lbl_serialization_init_fail: {
                            '__lbl_crypto_init_fail: {
                                '__lbl_cp_stats_init_fail: {
                                    '__lbl_dcs_init_fail: {
                                        '__lbl_atf_init_fail: {
                                            '__lbl_sa_api_init_fail: {
                                                '__lbl_wifi_pos_init_fail: {
                                                '__lbl_dfs_init_fail: {
                                                '__lbl_regulatory_init_fail: {
                                                '__lbl_afc_init_fail: {
                                                '__lbl_offchan_init_fail: {
                                                '__lbl_son_init_fail: {
                                                '__lbl_splitmac_init_fail: {
                                                '__lbl_fd_init_fail: {
                                                '__lbl_green_ap_init_fail: {
                                                '__lbl_ftm_init_fail: {
                                                '__lbl_cfg_init_fail: {
                                                '__lbl_spectral_init_fail: {
                                                '__lbl_cmn_mlme_init_fail: {
                                                '__lbl_cfr_init_fail: {
                                                '__lbl_wifi_radar_init_fail: {
                                                '__lbl_coex_init_fail: {
                                                '__lbl_ifmgr_init_fail: {
                                                '__lbl_gpio_init_fail: {
                                                '__lbl_twt_init_fail: {
                                                '__lbl_coap_init_fail: {
                                                '__lbl_scheduler_init_fail: {
                                                if (((0 as u32)) != (wlan_objmgr_global_obj_init())) {
                                                    break '__lbl_out;
                                                }
                                                if (((0 as u32)) != (cdp_global_ctx_init())) {
                                                    break '__lbl_global_init_fail;
                                                }
                                                if (((0 as u32)) != (wlan_mlo_mgr_init())) {
                                                    break '__lbl_mgmt_mlo_mgr_fail;
                                                }
                                                if (((0 as u32)) != (wlan_mgmt_txrx_init())) {
                                                    break '__lbl_mgmt_txrx_init_fail;
                                                }
                                                if (((0 as u32)) != (ucfg_scan_init())) {
                                                    break '__lbl_ucfg_scan_init_fail;
                                                }
                                                if (((0 as u32)) != (wlan_serialization_init())) {
                                                    break '__lbl_serialization_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_crypto())) {
                                                    break '__lbl_crypto_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_cp_stats())) {
                                                    break '__lbl_cp_stats_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_dcs())) {
                                                    break '__lbl_dcs_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_atf())) {
                                                    break '__lbl_atf_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_sa_api())) {
                                                    break '__lbl_sa_api_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_wifi_pos())) {
                                                    break '__lbl_wifi_pos_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_dfs())) {
                                                    break '__lbl_dfs_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_regulatory_init())) {
                                                    break '__lbl_regulatory_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_afc_init())) {
                                                    break '__lbl_afc_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_offchan_txrx_init())) {
                                                    break '__lbl_offchan_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_son())) {
                                                    break '__lbl_son_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_splitmac_init())) {
                                                    break '__lbl_splitmac_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_fd_init())) {
                                                    break '__lbl_fd_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_green_ap_init())) {
                                                    break '__lbl_green_ap_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_ftm_init())) {
                                                    break '__lbl_ftm_init_fail;
                                                }
                                                if (((0 as u32)) != (cfg_dispatcher_init())) {
                                                    break '__lbl_cfg_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_spectral_init())) {
                                                    break '__lbl_spectral_init_fail;
                                                }
                                                if (((0 as u32)) != (wlan_cmn_mlme_init())) {
                                                    break '__lbl_cmn_mlme_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_cfr())) {
                                                    break '__lbl_cfr_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_init_wifi_radar())) {
                                                    break '__lbl_wifi_radar_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_coex_init())) {
                                                    break '__lbl_coex_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_if_mgr_init())) {
                                                    break '__lbl_ifmgr_init_fail;
                                                }
                                                if (((0 as u32)) != (wlan_gpio_init())) {
                                                    break '__lbl_gpio_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_twt_init())) {
                                                    break '__lbl_twt_init_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_coap_init())) {
                                                    break '__lbl_coap_init_fail;
                                                }
                                                if (((0 as u32)) != (scheduler_init())) {
                                                    break '__lbl_scheduler_init_fail;
                                                }
                                                return (0 as u32);
                                                } // label: scheduler_init_fail
                                                dispatcher_coap_deinit();
                                                } // label: coap_init_fail
                                                dispatcher_twt_deinit();
                                                } // label: twt_init_fail
                                                wlan_gpio_deinit();
                                                } // label: gpio_init_fail
                                                dispatcher_if_mgr_deinit();
                                                } // label: ifmgr_init_fail
                                                dispatcher_coex_deinit();
                                                } // label: coex_init_fail
                                                dispatcher_deinit_wifi_radar();
                                                } // label: wifi_radar_init_fail
                                                dispatcher_deinit_cfr();
                                                } // label: cfr_init_fail
                                                wlan_cmn_mlme_deinit();
                                                } // label: cmn_mlme_init_fail
                                                dispatcher_spectral_deinit();
                                                } // label: spectral_init_fail
                                                cfg_dispatcher_deinit();
                                                } // label: cfg_init_fail
                                                dispatcher_ftm_deinit();
                                                } // label: ftm_init_fail
                                                dispatcher_green_ap_deinit();
                                                } // label: green_ap_init_fail
                                                dispatcher_fd_deinit();
                                                } // label: fd_init_fail
                                                dispatcher_splitmac_deinit();
                                                } // label: splitmac_init_fail
                                                dispatcher_deinit_son();
                                                } // label: son_init_fail
                                                dispatcher_offchan_txrx_deinit();
                                                } // label: offchan_init_fail
                                                dispatcher_afc_deinit();
                                                } // label: afc_init_fail
                                                dispatcher_regulatory_deinit();
                                                } // label: regulatory_init_fail
                                                dispatcher_deinit_dfs();
                                                } // label: dfs_init_fail
                                                dispatcher_deinit_wifi_pos();
                                                } // label: wifi_pos_init_fail
                                                dispatcher_deinit_sa_api();
                                            } // label: sa_api_init_fail
                                            dispatcher_deinit_atf();
                                        } // label: atf_init_fail
                                        dispatcher_deinit_dcs();
                                    } // label: dcs_init_fail
                                    dispatcher_deinit_cp_stats();
                                } // label: cp_stats_init_fail
                                dispatcher_deinit_crypto();
                            } // label: crypto_init_fail
                            wlan_serialization_deinit();
                        } // label: serialization_init_fail
                        ucfg_scan_deinit();
                    } // label: ucfg_scan_init_fail
                    wlan_mgmt_txrx_deinit();
                } // label: mgmt_txrx_init_fail
                wlan_objmgr_global_obj_deinit();
            } // label: mgmt_mlo_mgr_fail
            wlan_mlo_mgr_deinit();
        } // label: global_init_fail
        cdp_global_ctx_deinit();
    } // label: out
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    {
        if (!((((0 as u32)) == (scheduler_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_coap_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_twt_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_gpio_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_if_mgr_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_coex_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_wifi_radar())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_cfr())))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_cmn_mlme_deinit())))) {
        }
    }
    status = cfg_dispatcher_deinit();
    {
        if (!((((0 as u32)) == (status)))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_ftm_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_green_ap_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_fd_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_spectral_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_splitmac_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_son())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_offchan_txrx_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_afc_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_regulatory_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_dfs())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_wifi_pos())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_sa_api())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_atf())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_cp_stats())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_dcs())))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_deinit_crypto())))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_serialization_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (ucfg_scan_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_mgmt_txrx_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_mlo_mgr_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (cdp_global_ctx_deinit())))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_objmgr_global_obj_deinit())))) {
        }
    }
    return (0 as u32);
}

// source line 1363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_enable() -> u32 {
    let mut status: u32 = scheduler_enable();
    return status;
}

// source line 1373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_disable() -> u32 {
    {
        if (!((((0 as u32)) == (scheduler_disable())))) {
        }
    }
    return (0 as u32);
}

// source line 1381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_scan_psoc_open_fail: {
            '__lbl_cp_stats_psoc_open_fail: {
                '__lbl_atf_psoc_open_fail: {
                    '__lbl_regulatory_psoc_open_fail: {
                        '__lbl_psoc_son_fail: {
                            '__lbl_ftm_psoc_open_fail: {
                                '__lbl_coex_psoc_open_fail: {
                                    '__lbl_dcs_psoc_open_fail: {
                                        '__lbl_spectral_psoc_open_fail: {
                                            '__lbl_mlme_psoc_open_fail: {
                                                if (((0 as u32)) != (wlan_mgmt_txrx_psoc_open(psoc))) {
                                                    break '__lbl_out;
                                                }
                                                if (((0 as u32)) != (ucfg_scan_psoc_open(psoc))) {
                                                    break '__lbl_scan_psoc_open_fail;
                                                }
                                                if (((0 as u32)) != (cp_stats_psoc_open(psoc))) {
                                                    break '__lbl_cp_stats_psoc_open_fail;
                                                }
                                                if (((0 as u32)) != (atf_psoc_open(psoc))) {
                                                    break '__lbl_atf_psoc_open_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_regulatory_psoc_open(psoc))) {
                                                    break '__lbl_regulatory_psoc_open_fail;
                                                }
                                                if (((0 as u32)) != (son_psoc_open(psoc))) {
                                                    break '__lbl_psoc_son_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_ftm_psoc_open(psoc))) {
                                                    break '__lbl_ftm_psoc_open_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_coex_psoc_open(psoc))) {
                                                    break '__lbl_coex_psoc_open_fail;
                                                }
                                                if (((0 as u32)) != (dcs_psoc_open(psoc))) {
                                                    break '__lbl_dcs_psoc_open_fail;
                                                }
                                                status = spectral_psoc_open(psoc);
                                                if ((((status) != ((0 as u32)))) && (((status) != ((((39 as i32)) as u32))))) {
                                                    break '__lbl_spectral_psoc_open_fail;
                                                }
                                                if (((0 as u32)) != (mlme_psoc_open(psoc))) {
                                                    break '__lbl_mlme_psoc_open_fail;
                                                }
                                                return (0 as u32);
                                            } // label: mlme_psoc_open_fail
                                            spectral_psoc_close(psoc);
                                        } // label: spectral_psoc_open_fail
                                        dcs_psoc_close(psoc);
                                    } // label: dcs_psoc_open_fail
                                    dispatcher_coex_psoc_close(psoc);
                                } // label: coex_psoc_open_fail
                                dispatcher_ftm_psoc_close(psoc);
                            } // label: ftm_psoc_open_fail
                            son_psoc_close(psoc);
                        } // label: psoc_son_fail
                        regulatory_psoc_close(psoc);
                    } // label: regulatory_psoc_open_fail
                    atf_psoc_close(psoc);
                } // label: atf_psoc_open_fail
                cp_stats_psoc_close(psoc);
            } // label: cp_stats_psoc_open_fail
            ucfg_scan_psoc_close(psoc);
        } // label: scan_psoc_open_fail
        wlan_mgmt_txrx_psoc_close(psoc);
    } // label: out
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    {
        if (!((((0 as u32)) == (mlme_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dcs_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_coex_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_ftm_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (son_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_regulatory_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (atf_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (cp_stats_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (ucfg_scan_psoc_close(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_mgmt_txrx_psoc_close(psoc))))) {
        }
    }
    status = spectral_psoc_close(psoc);
    {
        if (!(((((status) == ((0 as u32)))) || (((status) == ((((39 as i32)) as u32))))))) {
        }
    }
    return (0 as u32);
}

// source line 1479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_serialization_psoc_enable_fail: {
            '__lbl_sa_api_psoc_enable_fail: {
                '__lbl_cp_stats_psoc_enable_fail: {
                    '__lbl_dcs_psoc_enable_fail: {
                        '__lbl_atf_psoc_enable_fail: {
                            '__lbl_wifi_pos_psoc_enable_fail: {
                                '__lbl_wifi_dfs_psoc_enable_fail: {
                                    '__lbl_fd_psoc_enable_fail: {
                                        '__lbl_dbr_psoc_enable_fail: {
                                            '__lbl_crypto_psoc_enable_fail: {
                                                '__lbl_mlme_psoc_enable_fail: {
                                                '__lbl_spectral_psoc_enable_fail: {
                                                '__lbl_mgmt_txrx_psoc_enable_fail: {
                                                '__lbl_mlo_mgr_psoc_enable_fail: {
                                                '__lbl_twt_psoc_enable_fail: {
                                                '__lbl_dbam_psoc_enable_fail: {
                                                '__lbl_coap_psoc_enable_fail: {
                                                if (((0 as u32)) != (wlan_serialization_psoc_enable(psoc))) {
                                                    break '__lbl_out;
                                                }
                                                if (((0 as u32)) != (ucfg_scan_psoc_enable(psoc))) {
                                                    break '__lbl_serialization_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (sa_api_psoc_enable(psoc))) {
                                                    break '__lbl_sa_api_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (cp_stats_psoc_enable(psoc))) {
                                                    break '__lbl_cp_stats_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (dcs_psoc_enable(psoc))) {
                                                    break '__lbl_dcs_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (atf_psoc_enable(psoc))) {
                                                    break '__lbl_atf_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_wifi_pos_enable(psoc))) {
                                                    break '__lbl_wifi_pos_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_dfs_psoc_enable(psoc))) {
                                                    break '__lbl_wifi_dfs_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (fd_psoc_enable(psoc))) {
                                                    break '__lbl_fd_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_dbr_psoc_enable(psoc))) {
                                                    break '__lbl_dbr_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_crypto_psoc_enable(psoc))) {
                                                    break '__lbl_crypto_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (wlan_mlme_psoc_enable(psoc))) {
                                                    break '__lbl_mlme_psoc_enable_fail;
                                                }
                                                status = spectral_psoc_enable(psoc);
                                                if ((((status) != ((0 as u32)))) && (((status) != ((((39 as i32)) as u32))))) {
                                                    break '__lbl_spectral_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (wlan_mgmt_txrx_psoc_enable(psoc))) {
                                                    break '__lbl_mgmt_txrx_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (mlo_mgr_psoc_enable(psoc))) {
                                                    break '__lbl_mlo_mgr_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (dispatcher_twt_psoc_enable(psoc))) {
                                                    break '__lbl_twt_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (dbam_psoc_enable(psoc))) {
                                                    break '__lbl_dbam_psoc_enable_fail;
                                                }
                                                if (((0 as u32)) != (coap_psoc_enable(psoc))) {
                                                    break '__lbl_coap_psoc_enable_fail;
                                                }
                                                return (0 as u32);
                                                } // label: coap_psoc_enable_fail
                                                dbam_psoc_disable(psoc);
                                                } // label: dbam_psoc_enable_fail
                                                dispatcher_twt_psoc_disable(psoc);
                                                } // label: twt_psoc_enable_fail
                                                mlo_mgr_psoc_disable(psoc);
                                                } // label: mlo_mgr_psoc_enable_fail
                                                wlan_mgmt_txrx_psoc_disable(psoc);
                                                } // label: mgmt_txrx_psoc_enable_fail
                                                spectral_psoc_disable(psoc);
                                                } // label: spectral_psoc_enable_fail
                                                wlan_mlme_psoc_disable(psoc);
                                                } // label: mlme_psoc_enable_fail
                                                dispatcher_crypto_psoc_disable(psoc);
                                            } // label: crypto_psoc_enable_fail
                                            dispatcher_dbr_psoc_disable(psoc);
                                        } // label: dbr_psoc_enable_fail
                                        fd_psoc_disable(psoc);
                                    } // label: fd_psoc_enable_fail
                                    dispatcher_dfs_psoc_disable(psoc);
                                } // label: wifi_dfs_psoc_enable_fail
                                dispatcher_wifi_pos_disable(psoc);
                            } // label: wifi_pos_psoc_enable_fail
                            atf_psoc_disable(psoc);
                        } // label: atf_psoc_enable_fail
                        dcs_psoc_disable(psoc);
                    } // label: dcs_psoc_enable_fail
                    cp_stats_psoc_disable(psoc);
                } // label: cp_stats_psoc_enable_fail
                sa_api_psoc_disable(psoc);
            } // label: sa_api_psoc_enable_fail
            ucfg_scan_psoc_disable(psoc);
        } // label: serialization_psoc_enable_fail
        wlan_serialization_psoc_disable(psoc);
    } // label: out
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    {
        if (!((((0 as u32)) == (coap_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dbam_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_twt_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (mlo_mgr_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_mgmt_txrx_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_mlme_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_crypto_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_dbr_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (fd_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_dfs_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_wifi_pos_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (atf_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (cp_stats_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (sa_api_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (ucfg_scan_psoc_disable(psoc))))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_serialization_psoc_disable(psoc))))) {
        }
    }
    status = spectral_psoc_disable(psoc);
    {
        if (!(((((status) == ((0 as u32)))) || (((status) == ((((39 as i32)) as u32))))))) {
        }
    }
    return (0 as u32);
}

// source line 1623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_regulatory_pdev_open_fail: {
        '__lbl_spectral_pdev_open_fail: {
            '__lbl_wifi_radar_pdev_open_fail: {
                '__lbl_mgmt_txrx_pdev_open_fail: {
                    '__lbl_green_ap_pdev_open_fail: {
                        if (((0 as u32)) != (dispatcher_regulatory_pdev_open(pdev))) {
                            break '__lbl_regulatory_pdev_open_fail;
                        }
                        status = dispatcher_spectral_pdev_open(pdev);
                        if ((((status) != ((0 as u32)))) && (((status) != ((((39 as i32)) as u32))))) {
                            break '__lbl_spectral_pdev_open_fail;
                        }
                        status = dispatcher_cfr_pdev_open(pdev);
                        if ((((status) != ((0 as u32)))) && (((status) != ((((39 as i32)) as u32))))) {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dispatcher_cfr_pdev_open failed\0".as_ptr()) as *const u8), ((b"dispatcher_pdev_open\0".as_ptr()) as *const u8));
                        }
                        status = dispatcher_wifi_radar_pdev_open(pdev);
                        if ((((status) != ((0 as u32)))) && (((status) != ((((39 as i32)) as u32))))) {
                            break '__lbl_wifi_radar_pdev_open_fail;
                        }
                        if (((0 as u32)) != (wlan_mgmt_txrx_pdev_open(pdev))) {
                            break '__lbl_mgmt_txrx_pdev_open_fail;
                        }
                        if (((0 as u32)) != (dispatcher_green_ap_pdev_open(pdev))) {
                            break '__lbl_green_ap_pdev_open_fail;
                        }
                        return (0 as u32);
                    } // label: green_ap_pdev_open_fail
                    wlan_mgmt_txrx_pdev_close(pdev);
                } // label: mgmt_txrx_pdev_open_fail
                dispatcher_wifi_radar_pdev_close(pdev);
            } // label: wifi_radar_pdev_open_fail
            dispatcher_cfr_pdev_close(pdev);
            dispatcher_spectral_pdev_close(pdev);
        } // label: spectral_pdev_open_fail
        dispatcher_regulatory_pdev_close(pdev);
    } // label: regulatory_pdev_open_fail
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    {
        if (!((((0 as u32)) == (dispatcher_green_ap_pdev_close(pdev))))) {
        }
    }
    {
        if (!((((0 as u32)) == (wlan_mgmt_txrx_pdev_close(pdev))))) {
        }
    }
    status = dispatcher_wifi_radar_pdev_close(pdev);
    {
        if (!((((((0 as u32)) == (status))) || ((((((39 as i32)) as u32)) == (status)))))) {
        }
    }
    status = dispatcher_cfr_pdev_close(pdev);
    {
        if (!((((((0 as u32)) == (status))) || ((((((39 as i32)) as u32)) == (status)))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_spectral_pdev_close(pdev))))) {
        }
    }
    {
        if (!((((0 as u32)) == (dispatcher_regulatory_pdev_close(pdev))))) {
        }
    }
    return (0 as u32);
}

