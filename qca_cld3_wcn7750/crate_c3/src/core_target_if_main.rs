// ===========================================================================
// LAYER 1: Module Core Logic — target_if_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/src/target_if_main.c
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
    pub static mut g_target_if_ctx: *mut target_if_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_ctx);
}
use __globals::g_target_if_ctx;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_register_tx_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_register_tx_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_get_psoc_legacy_service_ready_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_get_psoc_legacy_service_ready_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_register_legacy_service_ready_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_register_legacy_service_ready_cb ; .previous");

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_ctx() -> *mut target_if_ctx {
    return g_target_if_ctx;
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_psoc_from_scn_hdl(mut scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    qdf_spin_lock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_get_psoc_from_scn_hdl\0".as_ptr()) as *const u8));
    if ((!(scn_handle).is_null()) && (((*(g_target_if_ctx)).get_psoc_hdl_cb).is_some())) {
        psoc = (((*(g_target_if_ctx)).get_psoc_hdl_cb).unwrap_unchecked())(scn_handle);
    } else {
        psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    }
    qdf_spin_unlock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    return psoc;
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_pdev_from_scn_hdl(mut scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_pdev {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    qdf_spin_lock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_get_pdev_from_scn_hdl\0".as_ptr()) as *const u8));
    if ((!(scn_handle).is_null()) && (((*(g_target_if_ctx)).get_pdev_hdl_cb).is_some())) {
        pdev = (((*(g_target_if_ctx)).get_pdev_hdl_cb).unwrap_unchecked())(scn_handle);
    } else {
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    qdf_spin_unlock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    return pdev;
}

// source line 160
unsafe extern "C" fn target_if_direct_buf_rx_init() -> u32 {
    return direct_buf_rx_init();
}

// source line 165
unsafe extern "C" fn target_if_direct_buf_rx_deinit() -> u32 {
    return direct_buf_rx_deinit();
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_init(mut psoc_hdl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut wlan_objmgr_psoc>) -> u32 {
    g_target_if_ctx = ((__qdf_mem_malloc((48u64), ((b"target_if_init\0".as_ptr()) as *const u8), (((183 as i32)) as u32))) as *mut target_if_ctx);
    if (!(!(g_target_if_ctx).is_null())) {
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_init\0".as_ptr()) as *const u8), (189 as i32));
    qdf_spin_lock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_init\0".as_ptr()) as *const u8));
    (*(g_target_if_ctx)).magic = (((1415009280 as i32)) as u32);
    (*(g_target_if_ctx)).get_psoc_hdl_cb = psoc_hdl_cb;
    qdf_spin_unlock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    target_if_direct_buf_rx_init();
    return (0 as u32);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_deinit() -> u32 {
    if (!(!(g_target_if_ctx).is_null())) {
        {
            {
            }
        }
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if ctx is null\0".as_ptr()) as *const u8), ((b"target_if_deinit\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_deinit\0".as_ptr()) as *const u8));
    (*(g_target_if_ctx)).magic = (0 as u32);
    (*(g_target_if_ctx)).get_psoc_hdl_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut wlan_objmgr_psoc>::None);
    (*(g_target_if_ctx)).get_pdev_hdl_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut wlan_objmgr_pdev>::None);
    (*(g_target_if_ctx)).service_ready_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    qdf_spin_unlock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((g_target_if_ctx) as *mut core::ffi::c_void));
    g_target_if_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_ctx);
    target_if_direct_buf_rx_deinit();
    return (0 as u32);
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_store_pdev_target_if_ctx(mut pdev_hdl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut wlan_objmgr_pdev>) -> u32 {
    if (!(!(g_target_if_ctx).is_null())) {
        {
            {
            }
        }
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if ctx is null\0".as_ptr()) as *const u8), ((b"target_if_store_pdev_target_if_ctx\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_store_pdev_target_if_ctx\0".as_ptr()) as *const u8));
    (*(g_target_if_ctx)).get_pdev_hdl_cb = pdev_hdl_cb;
    qdf_spin_unlock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 244
unsafe extern "C" fn target_if_offchan_txrx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 251
unsafe extern "C" fn target_if_atf_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 257
unsafe extern "C" fn target_if_sa_api_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 270
unsafe extern "C" fn target_if_wifi_radar_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 281
unsafe extern "C" fn target_if_fd_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 288
unsafe extern "C" fn target_if_wifi_pos_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_wifi_pos_register_tx_ops(tx_ops);
}

// source line 307
unsafe extern "C" fn target_if_son_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    return;
}

// source line 315
unsafe extern "C" fn target_if_spatial_reuse_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_spatial_reuse_register_tx_ops(tx_ops);
}

// source line 330
unsafe extern "C" fn target_if_tdls_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_tdls_register_tx_ops(tx_ops);
}

// source line 341
unsafe extern "C" fn target_if_dfs_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_register_dfs_tx_ops(tx_ops);
}

// source line 354
unsafe extern "C" fn target_if_sptrl_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_sptrl_register_tx_ops(tx_ops);
}

// source line 373
unsafe extern "C" fn target_if_iot_sim_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 380
unsafe extern "C" fn target_if_direct_buf_rx_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_direct_buf_rx_register_tx_ops(tx_ops);
}

// source line 393
unsafe extern "C" fn target_if_green_ap_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_register_green_ap_tx_ops(tx_ops);
}

// source line 406
unsafe extern "C" fn target_if_crypto_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_crypto_register_tx_ops(tx_ops);
}

// source line 420
unsafe extern "C" fn target_if_coex_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_coex_register_tx_ops(tx_ops);
}

// source line 434
unsafe extern "C" fn target_if_dbam_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_dbam_register_tx_ops(tx_ops);
}

// source line 448
unsafe extern "C" fn target_if_coap_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_coap_register_tx_ops(tx_ops);
}

// source line 460
unsafe extern "C" fn target_if_target_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    let mut target_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid tx_ops\0".as_ptr()) as *const u8), ((b"target_if_target_tx_ops_register\0".as_ptr()) as *const u8));
        return;
    }
    target_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    (*(target_tx_ops)).tgt_is_tgt_type_ar900b = Some(target_is_tgt_type_ar900b);
    (*(target_tx_ops)).tgt_is_tgt_type_qca9984 = Some(target_is_tgt_type_qca9984);
    (*(target_tx_ops)).tgt_is_tgt_type_qca9888 = Some(target_is_tgt_type_qca9888);
    (*(target_tx_ops)).tgt_is_tgt_type_adrastea = Some(target_is_tgt_type_adrastea);
    (*(target_tx_ops)).tgt_is_tgt_type_qcn9000 = Some(target_is_tgt_type_qcn9000);
    (*(target_tx_ops)).tgt_is_tgt_type_qcn6122 = Some(target_is_tgt_type_qcn6122);
    (*(target_tx_ops)).tgt_is_tgt_type_qcn9160 = Some(target_is_tgt_type_qcn9160);
    (*(target_tx_ops)).tgt_is_tgt_type_qcn6432 = Some(target_is_tgt_type_qcn6432);
    (*(target_tx_ops)).tgt_is_tgt_type_qcn7605 = Some(target_is_tgt_type_qcn7605);
    (*(target_tx_ops)).tgt_get_tgt_type = Some(lmac_get_tgt_type);
    (*(target_tx_ops)).tgt_get_tgt_version = Some(lmac_get_tgt_version);
    (*(target_tx_ops)).tgt_get_tgt_revision = Some(lmac_get_tgt_revision);
}

// source line 510
unsafe extern "C" fn target_if_cp_stats_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_cp_stats_register_tx_ops(tx_ops);
}

// source line 517
unsafe extern "C" fn target_if_dcs_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_dcs_register_tx_ops(tx_ops);
}

// source line 530
unsafe extern "C" fn target_if_vdev_mgr_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_vdev_mgr_register_tx_ops(tx_ops);
}

// source line 537
unsafe extern "C" fn target_if_ftm_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_ftm_register_tx_ops(tx_ops);
}

// source line 550
unsafe extern "C" fn target_if_gpio_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_gpio_register_tx_ops(tx_ops);
}

// source line 569
unsafe extern "C" fn target_if_mgmt_txrx_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 576
unsafe extern "C" fn target_if_mlo_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    return target_if_mlo_register_tx_ops(tx_ops);
}

// source line 594
unsafe extern "C" fn target_if_ipa_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 600
unsafe extern "C" fn target_if_twt_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    target_if_twt_register_tx_ops(tx_ops);
}

// source line 612
unsafe extern "C" fn target_if_register_umac_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    target_if_register_afc_tx_ops(tx_ops);
    target_if_register_regulatory_tx_ops(tx_ops);
    ((wlan_lmac_if_umac_tx_ops_register).unwrap_unchecked())(tx_ops);
    target_if_scan_tx_ops_register(tx_ops);
    target_if_atf_tx_ops_register(tx_ops);
    target_if_sa_api_tx_ops_register(tx_ops);
    target_if_cfr_tx_ops_register(tx_ops);
    target_if_wifi_pos_tx_ops_register(tx_ops);
    target_if_wifi_radar_tx_ops_register(tx_ops);
    target_if_dfs_tx_ops_register(tx_ops);
    target_if_son_tx_ops_register(tx_ops);
    target_if_spatial_reuse_tx_ops_register(tx_ops);
    target_if_tdls_tx_ops_register(tx_ops);
    target_if_fd_tx_ops_register(tx_ops);
    target_if_target_tx_ops_register(tx_ops);
    target_if_offchan_txrx_ops_register(tx_ops);
    target_if_green_ap_tx_ops_register(tx_ops);
    target_if_ftm_tx_ops_register(tx_ops);
    target_if_cp_stats_tx_ops_register(tx_ops);
    target_if_dcs_tx_ops_register(tx_ops);
    target_if_crypto_tx_ops_register(tx_ops);
    target_if_vdev_mgr_tx_ops_register(tx_ops);
    target_if_coex_tx_ops_register(tx_ops);
    target_if_gpio_tx_ops_register(tx_ops);
    target_if_mgmt_txrx_register_tx_ops(tx_ops);
    target_if_mlo_tx_ops_register(tx_ops);
    target_if_ipa_tx_ops_register(tx_ops);
    target_if_twt_tx_ops_register(tx_ops);
    target_if_dbam_tx_ops_register(tx_ops);
    target_if_coap_tx_ops_register(tx_ops);
    return (0 as u32);
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    target_if_register_umac_tx_ops(tx_ops);
    target_if_sptrl_tx_ops_register(tx_ops);
    target_if_iot_sim_tx_ops_register(tx_ops);
    target_if_direct_buf_rx_tx_ops_register(tx_ops);
    target_if_p2p_register_tx_ops(tx_ops);
    return (0 as u32);
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_psoc_legacy_service_ready_cb() -> Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32> {
    let mut service_ready_cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32> = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    qdf_spin_lock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_get_psoc_legacy_service_ready_cb\0".as_ptr()) as *const u8));
    if ((*(g_target_if_ctx)).service_ready_cb).is_some() {
        service_ready_cb = (*(g_target_if_ctx)).service_ready_cb;
    } else {
        service_ready_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    }
    qdf_spin_unlock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    return service_ready_cb;
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_register_legacy_service_ready_cb(mut service_ready_cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut u8, u32) -> i32>) -> u32 {
    qdf_spin_lock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_register_legacy_service_ready_cb\0".as_ptr()) as *const u8));
    (*(g_target_if_ctx)).service_ready_cb = service_ready_cb;
    qdf_spin_unlock_bh((((&raw mut (*(g_target_if_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_alloc_pdev_tgt_info(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut tgt_pdev_info: *mut target_pdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_alloc_pdev_tgt_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_pdev_info = ((__qdf_mem_malloc((32u64), ((b"target_if_alloc_pdev_tgt_info\0".as_ptr()) as *const u8), (((739 as i32)) as u32))) as *mut target_pdev_info);
    if (!(!(tgt_pdev_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    wlan_minidump_log(((tgt_pdev_info) as *mut core::ffi::c_void), (32u64), ((psoc) as *mut core::ffi::c_void), (((54 as i32)) as u32), ((b"target_pdev_info\0".as_ptr()) as *const u8));
    wlan_pdev_set_tgt_if_handle(pdev, tgt_pdev_info);
    return (0 as u32);
}

// source line 754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_free_pdev_tgt_info(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut tgt_pdev_info: *mut target_pdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_free_pdev_tgt_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_pdev_info = wlan_pdev_get_tgt_if_handle(pdev);
    wlan_pdev_set_tgt_if_handle(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info));
    psoc = wlan_pdev_get_psoc(pdev);
    wlan_minidump_remove(((tgt_pdev_info) as *mut core::ffi::c_void), (32u64), ((psoc) as *mut core::ffi::c_void), (((54 as i32)) as u32), ((b"target_pdev_info\0".as_ptr()) as *const u8));
    __qdf_mem_free(((tgt_pdev_info) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_alloc_psoc_tgt_info(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_alloc_psoc_tgt_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_psoc_info = ((__qdf_mem_malloc((5792u64), ((b"target_if_alloc_psoc_tgt_info\0".as_ptr()) as *const u8), (((787 as i32)) as u32))) as *mut target_psoc_info);
    if (!(!(tgt_psoc_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    wlan_psoc_set_tgt_if_handle(psoc, tgt_psoc_info);
    target_psoc_set_preferred_hw_mode(tgt_psoc_info, (((11 as i32)) as u32));
    wlan_minidump_log(((tgt_psoc_info) as *mut core::ffi::c_void), (5792u64), ((psoc) as *mut core::ffi::c_void), (((48 as i32)) as u32), ((b"target_psoc_info\0".as_ptr()) as *const u8));
    qdf_event_create((((&raw mut ((*(tgt_psoc_info)).info).event)) as *mut qdf_evt));
    return (0 as u32);
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_psoc_tgt_info_mem_free(mut tgt_psoc_info: *mut target_psoc_info) -> u32 {
    let mut ext_param: *mut wlan_psoc_host_service_ext_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_service_ext_param);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_psoc_info is NULL\0".as_ptr()) as *const u8), ((b"target_if_psoc_tgt_info_mem_free\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ext_param = target_psoc_get_service_ext_param(tgt_psoc_info);
    if !(ext_param).is_null() {
        init_deinit_chainmask_table_free(ext_param);
    }
    init_deinit_dbr_ring_cap_free(tgt_psoc_info);
    init_deinit_spectral_scaling_params_free(tgt_psoc_info);
    init_deinit_scan_radio_cap_free(tgt_psoc_info);
    init_deinit_msdu_idx_qtype_map_free(tgt_psoc_info);
    init_deinit_aux_dev_cap_free(tgt_psoc_info);
    init_deinit_rcc_aoa_cap_ext2_free(tgt_psoc_info);
    return (0 as u32);
}

// source line 828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_free_psoc_tgt_info(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_free_psoc_tgt_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    target_if_psoc_tgt_info_mem_free(tgt_psoc_info);
    qdf_event_destroy((((&raw mut ((*(tgt_psoc_info)).info).event)) as *mut qdf_evt));
    wlan_psoc_set_tgt_if_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info));
    wlan_minidump_remove(((tgt_psoc_info) as *mut core::ffi::c_void), (5792u64), ((psoc) as *mut core::ffi::c_void), (((48 as i32)) as u32), ((b"target_psoc_info\0".as_ptr()) as *const u8));
    __qdf_mem_free(((tgt_psoc_info) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_ar900b(mut target_type: u32) -> bool {
    return ((target_type) == ((((9 as i32)) as u32)));
}

// source line 857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_qca9984(mut target_type: u32) -> bool {
    return ((target_type) == ((((15 as i32)) as u32)));
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_qca9888(mut target_type: u32) -> bool {
    return ((target_type) == ((((17 as i32)) as u32)));
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_adrastea(mut target_type: u32) -> bool {
    return ((target_type) == ((((19 as i32)) as u32)));
}

// source line 872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_qcn9000(mut target_type: u32) -> bool {
    return ((target_type) == ((((26 as i32)) as u32)));
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_qcn6122(mut target_type: u32) -> bool {
    return ((target_type) == ((((30 as i32)) as u32)));
}

// source line 882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_qcn9160(mut target_type: u32) -> bool {
    return ((target_type) == ((((36 as i32)) as u32)));
}

// source line 887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_qcn6432(mut target_type: u32) -> bool {
    return ((target_type) == ((((39 as i32)) as u32)));
}

// source line 892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_tgt_type_qcn7605(mut target_type: u32) -> bool {
    return ((target_type) == ((((22 as i32)) as u32)));
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_pdev_is_scan_radio_supported(mut pdev: *mut wlan_objmgr_pdev, mut is_scan_radio_supported: *mut bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_radio_caps: *mut wlan_psoc_host_scan_radio_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_scan_radio_caps);
    let mut cap_idx: u8 = 0 as u8;
    let mut num_scan_radio_caps: u32 = 0 as u32;
    let mut phy_id: i32 = 0 as i32;
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut tgt_pdev: *mut target_pdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info);
    let mut target_type: u32 = (0 as u32);
    let mut target_type_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(is_scan_radio_supported).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input argument is null\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(is_scan_radio_supported)) = ((0 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    target_type_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    if ((*(target_type_tx_ops)).tgt_get_tgt_type).is_some() {
        target_type = (((*(target_type_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
    }
    if ((target_type) == ((((7 as i32)) as u32))) {
        (*(is_scan_radio_supported)) = ((1 as i32)) != 0;
        return (0 as u32);
    }
    num_scan_radio_caps = target_psoc_get_num_scan_radio_caps(tgt_psoc_info);
    if (!((num_scan_radio_caps) != 0)) {
        return (0 as u32);
    }
    scan_radio_caps = target_psoc_get_scan_radio_caps(tgt_psoc_info);
    if (!(!(scan_radio_caps).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan radio capabilities is null\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_pdev = wlan_pdev_get_tgt_if_handle(pdev);
    if (!(!(tgt_pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_pdev_info is null\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    phy_id = target_pdev_get_phy_idx(tgt_pdev);
    if ((phy_id) < ((0 as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_id is invalid\0".as_ptr()) as *const u8), ((b"target_pdev_is_scan_radio_supported\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as u32)) < (num_scan_radio_caps))) { break '__kf_loop_1; }
            if ((((*(scan_radio_caps).wrapping_offset((cap_idx) as isize))).phy_id) == (((phy_id) as u32))) {
                (*(is_scan_radio_supported)) = ((*(scan_radio_caps).wrapping_offset((cap_idx) as isize))).scan_radio_supported;
            }
        }
    }
    return (0 as u32);
}

// source line 982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_pdev_scan_radio_is_dfs_enabled(mut pdev: *mut wlan_objmgr_pdev, mut is_dfs_en: *mut bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_radio_caps: *mut wlan_psoc_host_scan_radio_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_scan_radio_caps);
    let mut cap_idx: u8 = 0 as u8;
    let mut num_scan_radio_caps: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut phy_id: i32 = 0 as i32;
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut tgt_pdev: *mut target_pdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info);
    let mut target_type: u32 = (0 as u32);
    let mut target_type_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(is_dfs_en).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input argument is null\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(is_dfs_en)) = ((1 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    target_type_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    if ((*(target_type_tx_ops)).tgt_get_tgt_type).is_some() {
        target_type = (((*(target_type_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
    }
    if ((target_type) == ((((7 as i32)) as u32))) {
        (*(is_dfs_en)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    num_scan_radio_caps = target_psoc_get_num_scan_radio_caps(tgt_psoc_info);
    if (!((num_scan_radio_caps) != 0)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan radio not supported for psoc\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_radio_caps = target_psoc_get_scan_radio_caps(tgt_psoc_info);
    if (!(!(scan_radio_caps).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan radio capabilities is null\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tgt_pdev = wlan_pdev_get_tgt_if_handle(pdev);
    if (!(!(tgt_pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_pdev_info is null\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    phy_id = target_pdev_get_phy_idx(tgt_pdev);
    if ((phy_id) < ((0 as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_id is invalid\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as u32)) < (num_scan_radio_caps))) { break '__kf_loop_1; }
            if ((((*(scan_radio_caps).wrapping_offset((cap_idx) as isize))).phy_id) == (((phy_id) as u32))) {
                (*(is_dfs_en)) = ((*(scan_radio_caps).wrapping_offset((cap_idx) as isize))).dfs_en;
                return (0 as u32);
            }
        }
    }
    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No scan radio cap found in pdev %d\0".as_ptr()) as *const u8), ((b"target_pdev_scan_radio_is_dfs_enabled\0".as_ptr()) as *const u8), pdev_id);
    return (((4 as i32)) as u32);
}

// source line 1071
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_is_scan_blanking_enabled(mut pdev: *mut wlan_objmgr_pdev, mut blanking_en: *mut bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_radio_caps: *mut wlan_psoc_host_scan_radio_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_scan_radio_caps);
    let mut cap_idx: u8 = 0 as u8;
    let mut num_scan_radio_caps: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut phy_id: i32 = 0 as i32;
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut tgt_pdev: *mut target_pdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info);
    let mut target_type: u32 = (0 as u32);
    let mut target_type_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(blanking_en).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input argument is null\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(blanking_en)) = ((0 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    target_type_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    if ((*(target_type_tx_ops)).tgt_get_tgt_type).is_some() {
        target_type = (((*(target_type_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
    }
    if ((target_type) == ((((7 as i32)) as u32))) {
        (*(blanking_en)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    num_scan_radio_caps = target_psoc_get_num_scan_radio_caps(tgt_psoc_info);
    if (!((num_scan_radio_caps) != 0)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan radio not supported for psoc\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    scan_radio_caps = target_psoc_get_scan_radio_caps(tgt_psoc_info);
    if (!(!(scan_radio_caps).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan radio capabilities is null\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    tgt_pdev = wlan_pdev_get_tgt_if_handle(pdev);
    if (!(!(tgt_pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_pdev_info is null\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    phy_id = target_pdev_get_phy_idx(tgt_pdev);
    if ((phy_id) < ((0 as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_id is invalid\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as u32)) < (num_scan_radio_caps))) { break '__kf_loop_1; }
            if ((((*(scan_radio_caps).wrapping_offset((cap_idx) as isize))).phy_id) == (((phy_id) as u32))) {
                (*(blanking_en)) = ((*(scan_radio_caps).wrapping_offset((cap_idx) as isize))).blanking_en;
                return (0 as u32);
            }
        }
    }
    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No scan radio cap found in pdev %d\0".as_ptr()) as *const u8), ((b"target_is_scan_blanking_enabled\0".as_ptr()) as *const u8), pdev_id);
    return (((4 as i32)) as u32);
}

// source line 1161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_set_reg_cc_ext_supp(mut tgt_hdl: *mut target_psoc_info, mut psoc: *mut wlan_objmgr_psoc) {
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    if (!(!(tgt_hdl).is_null())) {
        return;
    }
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    ((*(info)).wlan_res_cfg).is_reg_cc_ext_event_supported = target_if_reg_is_reg_cc_ext_event_host_supported(psoc);
}

