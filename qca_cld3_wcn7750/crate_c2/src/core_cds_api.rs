// ===========================================================================
// LAYER 1: Module Core Logic — cds_api
// Source: qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_api.c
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
    pub static mut g_cds_context: cds_context = unsafe { core::mem::zeroed() };
    pub static mut gp_cds_context: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    pub static mut g_qdf_ctx: __qdf_device = unsafe { core::mem::zeroed() };
    pub static mut cds_multicast_logging: u8 = 0 as u8;
    pub static mut dp_ol_if_ops: ol_if_ops = unsafe { { let mut __init: ol_if_ops = core::mem::zeroed();
__init.peer_set_default_routing = Some(target_if_peer_set_default_routing);
__init.peer_rx_reorder_queue_setup = Some(target_if_peer_rx_reorder_queue_setup);
__init.peer_rx_reorder_queue_remove = Some(target_if_peer_rx_reorder_queue_remove);
__init.peer_multi_rx_reorder_queue_setup = Some(target_if_peer_multi_rx_reorder_queue_setup);
__init.is_hw_dbs_capable = Some(policy_mgr_is_dp_hw_dbs_capable);
__init.lro_hash_config = Some(target_if_lro_hash_config);
__init.rx_invalid_peer = Some(wma_rx_invalid_peer_ind);
__init.is_roam_inprogress = Some(wma_is_roam_in_progress);
__init.get_con_mode = Some(cds_get_conparam);
__init.send_delba = Some(cds_send_delba);
__init.dp_rx_get_pending = Some(dp_rx_tm_get_pending);
__init.dp_trigger_recovery = Some(cds_dp_trigger_recovery);
__init.dp_prealloc_get_context = Some(dp_prealloc_get_context_memory);
__init.dp_prealloc_put_context = Some(dp_prealloc_put_context_memory);
__init.dp_prealloc_get_consistent = Some(dp_prealloc_get_coherent);
__init.dp_prealloc_put_consistent = Some(dp_prealloc_put_coherent);
__init.dp_get_multi_pages = Some(dp_prealloc_get_multi_pages);
__init.dp_put_multi_pages = Some(dp_prealloc_put_multi_pages);
__init.dp_get_page_pool = Some(dp_prealloc_get_page_pool);
__init.dp_put_page_pool = Some(dp_prealloc_put_page_pool);
__init.dp_page_pool_init = Some(dp_prealloc_page_pool_init);
__init.dp_get_tx_inqueue = Some(dp_get_tx_inqueue);
__init.dp_send_unit_test_cmd = Some(wma_form_unit_test_cmd_and_send);
__init.dp_print_fisa_stats = Some(wlan_dp_print_fisa_rx_stats);
__init.dp_peer_event_notify = Some(wlan_dp_stc_peer_event_notify);
__init } };
    pub static mut cds_scan_flush_recovery_callback: Option<unsafe extern "C" fn()> = None;
    #[unsafe(no_mangle)]
    pub static mut __cds_recovery_caller: cds_recovery_call_info = unsafe { core::mem::zeroed() };
    pub static mut cds_hang_event_notifier: qdf_notif_block = unsafe { { let mut __init: qdf_notif_block = core::mem::zeroed();
__init.notif_block.notifier_call = Some(cds_hang_event_notifier_call);
__init } };
}
use __globals::g_cds_context;
use __globals::gp_cds_context;
use __globals::g_qdf_ctx;
use __globals::cds_multicast_logging;
use __globals::dp_ol_if_ops;
use __globals::cds_scan_flush_recovery_callback;
pub use __globals::__cds_recovery_caller;
use __globals::cds_hang_event_notifier;

// source line 118
#[inline(always)]
unsafe extern "C" fn cds_send_delba(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut vdev_id: u8, mut peer_macaddr: *mut u8, mut tid: u8, mut reason_code: u8, mut cdp_reason_code: u8) -> i32 {
    return wma_dp_send_delba_ind(vdev_id, peer_macaddr, tid, reason_code, ((cdp_reason_code) as u32));
}

// source line 134
#[inline(always)]
unsafe extern "C" fn cds_dp_trigger_recovery(mut reason: u32) {
    __cds_trigger_recovery(reason, ((b"cds_dp_trigger_recovery\0".as_ptr()) as *const u8), (((136 as i32)) as u32));
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_register_scan_flush_recovery_callback(mut cb: Option<unsafe extern "C" fn()>) {
    cds_scan_flush_recovery_callback = cb;
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_unregister_scan_flush_recovery_callback() {
    cds_scan_flush_recovery_callback = (Option::<unsafe extern "C" fn()>::None);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_scan_flush_on_recovery() {
    if (cds_scan_flush_recovery_callback).is_some() {
        ((cds_scan_flush_recovery_callback).unwrap_unchecked())();
    }
}

// source line 233
unsafe extern "C" fn cds_recovery_work_init() -> u32 {
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(gp_cds_context)).cds_recovery_work)) as *mut __qdf_work_t), Some(cds_trigger_recovery_work), (((((&raw mut (__cds_recovery_caller))) as *mut cds_recovery_call_info)) as *mut core::ffi::c_void));
    (*(gp_cds_context)).cds_recovery_wq = qdf_create_workqueue(((b"cds_recovery_workqueue\0".as_ptr()) as *mut u8));
    if (!(!((*(gp_cds_context)).cds_recovery_wq).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create cds_recovery_workqueue\0".as_ptr()) as *const u8), ((b"cds_recovery_work_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 252
unsafe extern "C" fn cds_recovery_work_deinit() {
    if !((*(gp_cds_context)).cds_recovery_wq).is_null() {
        qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(gp_cds_context)).cds_recovery_wq);
        qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(gp_cds_context)).cds_recovery_wq);
    }
}

// source line 260
unsafe extern "C" fn cds_is_drv_connected() -> bool {
    let mut ret: i32 = 0 as i32;
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_is_drv_connected\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    ret = pld_is_drv_connected((*(qdf_ctx)).dev);
    return ((if ((ret) > ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 274
unsafe extern "C" fn cds_is_drv_supported() -> bool {
    let mut qdf_ctx: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut cap: pld_platform_cap = { let mut __init: pld_platform_cap = core::mem::zeroed();
__init.cap_flag = (0 as u32);
__init };
    qdf_ctx = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_is_drv_supported\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    pld_get_platform_cap((*(qdf_ctx)).dev, (((&raw mut (cap))) as *mut pld_platform_cap));
    return ((if ((((cap).cap_flag) & ((((4 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 288
unsafe extern "C" fn cds_wmi_send_recv_qmi(mut buf: *mut core::ffi::c_void, mut len: u32, mut cb_ctx: *mut core::ffi::c_void, mut wmi_rx_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> u32 {
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_wmi_send_recv_qmi\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (pld_qmi_send((*(qdf_ctx)).dev, (0 as i32), buf, ((len) as i32), cb_ctx, wmi_rx_cb)) != 0 {
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 303
unsafe extern "C" fn cds_qmi_indication(mut cb_ctx: *mut core::ffi::c_void, mut qmi_ind_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> u32 {
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_qmi_indication\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (pld_qmi_indication((*(qdf_ctx)).dev, cb_ctx, qmi_ind_cb)) != 0 {
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 317
unsafe extern "C" fn cds_get_dump_inprogress(mut val: *mut u8) -> u32 {
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_get_dump_inprogress\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (pld_get_dump_inprogress((*(qdf_ctx)).dev, val)) != 0 {
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 337
unsafe extern "C" fn cds_update_recovery_reason(mut recovery_reason: u32) {
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gp_cds_context is null\0".as_ptr()) as *const u8), ((b"cds_update_recovery_reason\0".as_ptr()) as *const u8));
        return;
    }
    (*(gp_cds_context)).recovery_reason = recovery_reason;
}

// source line 347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_deinit: {
        gp_cds_context = (((&raw mut (g_cds_context))) as *mut cds_context);
        status = cds_recovery_work_init();
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init recovery work; status:%u\0".as_ptr()) as *const u8), ((b"cds_init\0".as_ptr()) as *const u8), status);
            break '__lbl_deinit;
        }
        cds_ssr_protect_init();
        (*(gp_cds_context)).qdf_ctx = (((&raw mut (g_qdf_ctx))) as *mut __qdf_device);
        qdf_register_self_recovery_callback(Some(cds_trigger_recovery_psoc));
        qdf_register_fw_down_callback(Some(cds_is_fw_down));
        qdf_register_is_driver_unloading_callback(Some(cds_is_driver_unloading));
        qdf_register_is_driver_state_module_stop_callback(Some(cds_is_driver_state_module_stop));
        qdf_register_recovering_state_query_callback(Some(cds_is_driver_recovering));
        qdf_register_drv_connected_callback(Some(cds_is_drv_connected));
        qdf_register_drv_supported_callback(Some(cds_is_drv_supported));
        qdf_register_wmi_send_recv_qmi_callback(Some(cds_wmi_send_recv_qmi));
        qdf_register_get_dump_inprogress_cb(Some(cds_get_dump_inprogress));
        qdf_register_qmi_indication_callback(Some(cds_qmi_indication));
        qdf_register_recovery_reason_update(Some(cds_update_recovery_reason));
        qdf_register_get_bus_reg_dump(Some(pld_get_bus_reg_dump));
        return (0 as u32);
    } // label: deinit
    gp_cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    qdf_mem_zero((((((&raw mut (g_cds_context))) as *mut cds_context)) as *mut core::ffi::c_void), (((304u64)) as u32));
    return status;
    0 as u32
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_deinit() {
    {
        if (!(!(gp_cds_context).is_null())) {
        }
    }
    if (!(!(gp_cds_context).is_null())) {
        return;
    }
    qdf_register_get_bus_reg_dump((Option::<unsafe extern "C" fn(*mut device, *mut u8, u32)>::None));
    qdf_register_recovery_reason_update((Option::<unsafe extern "C" fn(u32)>::None));
    qdf_register_recovering_state_query_callback((Option::<unsafe extern "C" fn() -> bool>::None));
    qdf_register_fw_down_callback((Option::<unsafe extern "C" fn() -> bool>::None));
    qdf_register_is_driver_unloading_callback((Option::<unsafe extern "C" fn() -> bool>::None));
    qdf_register_is_driver_state_module_stop_callback((Option::<unsafe extern "C" fn() -> bool>::None));
    qdf_register_self_recovery_callback((Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *const u8, u32)>::None));
    qdf_register_wmi_send_recv_qmi_callback((Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> u32>::None));
    qdf_register_qmi_indication_callback((Option::<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> u32>::None));
    qdf_register_get_dump_inprogress_cb((Option::<unsafe extern "C" fn(*mut u8) -> u32>::None));
    (*(gp_cds_context)).qdf_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    qdf_mem_zero((((((&raw mut (g_qdf_ctx))) as *mut __qdf_device)) as *mut core::ffi::c_void), (((632u64)) as u32));
    cds_recovery_work_deinit();
    gp_cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    qdf_mem_zero((((((&raw mut (g_cds_context))) as *mut cds_context)) as *mut core::ffi::c_void), (((304u64)) as u32));
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_tdls_tx_rx_mgmt_event(mut event_id: u8, mut tx_rx: u8, mut r#type: u8, mut action_sub_type: u8, mut peer_mac: *mut u8) {
    let mut tdls_tx_rx_mgmt: host_event_tdls_tx_rx_mgmt = core::mem::zeroed::<host_event_tdls_tx_rx_mgmt>();
    (tdls_tx_rx_mgmt).event_id = event_id;
    (tdls_tx_rx_mgmt).tx_rx = tx_rx;
    (tdls_tx_rx_mgmt).r#type = r#type;
    (tdls_tx_rx_mgmt).action_sub_type = action_sub_type;
    qdf_mem_copy((((((&raw mut (tdls_tx_rx_mgmt).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    {
        host_diag_event_report_payload((((2746 as i32)) as u16), (((10u64)) as u16), (((((&raw mut (tdls_tx_rx_mgmt))) as *mut host_event_tdls_tx_rx_mgmt)) as *mut core::ffi::c_void));
    }
}

// source line 457
unsafe extern "C" fn cds_cfg_update_ac_specs_params(mut olcfg: *mut txrx_pdev_cfg_param_t, mut cds_cfg: *mut cds_config_info) {
    let mut i: i32 = 0 as i32;
    if (!(!(olcfg).is_null())) {
        return;
    }
    if (!(!(cds_cfg).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(olcfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).wrr_skip_weight = ((*((((&raw mut (*(cds_cfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).wrr_skip_weight;
            ((*((((&raw mut (*(olcfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).credit_threshold = ((*((((&raw mut (*(cds_cfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).credit_threshold;
            ((*((((&raw mut (*(olcfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).send_limit = ((*((((&raw mut (*(cds_cfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).send_limit;
            ((*((((&raw mut (*(olcfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).credit_reserve = ((*((((&raw mut (*(cds_cfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).credit_reserve;
            ((*((((&raw mut (*(olcfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).discard_weight = ((*((((&raw mut (*(cds_cfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize))).discard_weight;
        }
    }
}

// source line 484
#[inline(always)]
unsafe extern "C" fn cds_cdp_set_flow_control_params(mut psoc: *mut wlan_objmgr_psoc, mut cdp_cfg: *mut txrx_pdev_cfg_param_t) {
    (*(cdp_cfg)).tx_flow_stop_queue_th = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TX_FLOW_STOP_QUEUE_TH_internal;
    (*(cdp_cfg)).tx_flow_start_queue_offset = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TX_FLOW_START_QUEUE_OFFSET_internal;
}

// source line 513
#[inline(always)]
unsafe extern "C" fn cds_cdp_update_del_ack_params(mut psoc: *mut wlan_objmgr_psoc, mut cdp_cfg: *mut txrx_pdev_cfg_param_t) {
}

// source line 530
#[inline(always)]
unsafe extern "C" fn cds_cdp_update_bundle_params(mut psoc: *mut wlan_objmgr_psoc, mut cdp_cfg: *mut txrx_pdev_cfg_param_t) {
}

// source line 542
unsafe extern "C" fn cds_cdp_cfg_attach(mut psoc: *mut wlan_objmgr_psoc) {
    let mut cdp_cfg: txrx_pdev_cfg_param_t = { let mut __init: txrx_pdev_cfg_param_t = core::mem::zeroed();
__init.is_full_reorder_offload = (0 as u8);
__init };
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"cds_cdp_cfg_attach\0".as_ptr()) as *const u8));
    let mut gro_bit_set: u32 = 0 as u32;
    (cdp_cfg).is_full_reorder_offload = (((1 as i32)) as u8);
    (cdp_cfg).is_uc_offload_enabled = ((ucfg_ipa_uc_is_enabled()) as u8);
    (cdp_cfg).uc_tx_buffer_count = (*(cfg_psoc_get_values(psoc))).__CFG_DP_IPA_UC_TX_BUF_COUNT_internal;
    (cdp_cfg).uc_tx_buffer_size = (*(cfg_psoc_get_values(psoc))).__CFG_DP_IPA_UC_TX_BUF_SIZE_internal;
    (cdp_cfg).uc_rx_indication_ring_count = (*(cfg_psoc_get_values(psoc))).__CFG_DP_IPA_UC_RX_IND_RING_COUNT_internal;
    (cdp_cfg).uc_tx_partition_base = (*(cfg_psoc_get_values(psoc))).__CFG_DP_IPA_UC_TX_PARTITION_BASE_internal;
    (cdp_cfg).enable_rxthread = ucfg_dp_is_rx_common_thread_enabled(psoc);
    (cdp_cfg).ip_tcp_udp_checksum_offload = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TCP_UDP_CKSUM_OFFLOAD_internal;
    (cdp_cfg).nan_ip_tcp_udp_checksum_offload = (*(cfg_psoc_get_values(psoc))).__CFG_DP_NAN_TCP_UDP_CKSUM_OFFLOAD_internal;
    (cdp_cfg).p2p_ip_tcp_udp_checksum_offload = (*(cfg_psoc_get_values(psoc))).__CFG_DP_P2P_TCP_UDP_CKSUM_OFFLOAD_internal;
    (cdp_cfg).legacy_mode_csum_disable = (*(cfg_psoc_get_values(psoc))).__CFG_DP_LEGACY_MODE_CSUM_DISABLE_internal;
    (cdp_cfg).ce_classify_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_DP_CE_CLASSIFY_ENABLE_internal;
    (cdp_cfg).tso_enable = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TSO_internal;
    (cdp_cfg).lro_enable = (*(cfg_psoc_get_values(psoc))).__CFG_DP_LRO_internal;
    (cdp_cfg).sg_enable = (*(cfg_psoc_get_values(psoc))).__CFG_DP_SG_internal;
    (cdp_cfg).enable_data_stall_detection = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_DATA_STALL_DETECTION_internal;
    gro_bit_set = (*(cfg_psoc_get_values(psoc))).__CFG_DP_GRO_internal;
    if (((((gro_bit_set) as u64)) & ((1 as u64)))) != 0 {
        (cdp_cfg).gro_enable = ((1 as i32)) != 0;
    }
    (cdp_cfg).enable_flow_steering = (*(cfg_psoc_get_values(psoc))).__CFG_DP_FLOW_STEERING_ENABLED_internal;
    (cdp_cfg).disable_intra_bss_fwd = (*(cfg_psoc_get_values(psoc))).__CFG_DP_AP_STA_SECURITY_SEPERATION_internal;
    (cdp_cfg).pktlog_buffer_size = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_PKTLOG_BUFFER_SIZE_internal) as u8);
    cds_cdp_update_del_ack_params(psoc, (((&raw mut (cdp_cfg))) as *mut txrx_pdev_cfg_param_t));
    cds_cdp_update_bundle_params(psoc, (((&raw mut (cdp_cfg))) as *mut txrx_pdev_cfg_param_t));
    (*(gp_cds_context)).cfg_ctx = cdp_cfg_attach(((soc) as *mut cdp_soc_t), (*(gp_cds_context)).qdf_ctx, (((((&raw mut (cdp_cfg))) as *mut txrx_pdev_cfg_param_t)) as *mut core::ffi::c_void));
    if (!(!((*(gp_cds_context)).cfg_ctx).is_null())) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"failed to init cfg handle\0".as_ptr()) as *const u8));
        return;
    }
    cdp_cfg_set_flow_steering(((soc) as *mut cdp_soc_t), (*(gp_cds_context)).cfg_ctx, (((*(cfg_psoc_get_values(psoc))).__CFG_DP_FLOW_STEERING_ENABLED_internal) as u8));
    cds_cdp_set_flow_control_params(psoc, (((&raw mut (cdp_cfg))) as *mut txrx_pdev_cfg_param_t));
    cdp_cfg_set_flow_control_parameters(((soc) as *mut cdp_soc_t), (*(gp_cds_context)).cfg_ctx, (((((&raw mut (cdp_cfg))) as *mut txrx_pdev_cfg_param_t)) as *mut core::ffi::c_void));
    cdp_cfg_set_rx_fwd_disabled(((soc) as *mut cdp_soc_t), (*(gp_cds_context)).cfg_ctx, (((*(cfg_psoc_get_values(psoc))).__CFG_DP_AP_STA_SECURITY_SEPERATION_internal) as u8));
    cdp_cfg_set_packet_log_enabled(((soc) as *mut cdp_soc_t), (*(gp_cds_context)).cfg_ctx, ((cds_is_packet_log_enabled()) as u8));
    cdp_cfg_set_ptp_rx_opt_enabled(((soc) as *mut cdp_soc_t), (*(gp_cds_context)).cfg_ctx, ((cds_is_ptp_rx_opt_enabled()) as u8));
}

// source line 618
unsafe extern "C" fn cds_register_all_modules() -> u32 {
    let mut status: u32 = 0 as u32;
    scheduler_register_wma_legacy_handler(Some(wma_mc_process_handler));
    scheduler_register_sys_legacy_handler(Some(sys_mc_process_handler));
    status = scheduler_register_module((((55 as i32)) as u32), Some(scheduler_timer_q_mq_handler));
    status = scheduler_register_module((((73 as i32)) as u32), Some(scheduler_target_if_mq_handler));
    status = scheduler_register_module((((53 as i32)) as u32), Some(pe_mc_process_handler));
    status = scheduler_register_module((((52 as i32)) as u32), Some(sme_mc_process_handler));
    status = scheduler_register_module((((72 as i32)) as u32), Some(scheduler_os_if_mq_handler));
    status = scheduler_register_module((((21 as i32)) as u32), Some(scheduler_scan_mq_handler));
    return status;
}

// source line 648
unsafe extern "C" fn cds_deregister_all_modules() -> u32 {
    let mut status: u32 = 0 as u32;
    scheduler_deregister_wma_legacy_handler();
    scheduler_deregister_sys_legacy_handler();
    status = scheduler_deregister_module((((21 as i32)) as u32));
    status = scheduler_deregister_module((((55 as i32)) as u32));
    status = scheduler_deregister_module((((73 as i32)) as u32));
    status = scheduler_deregister_module((((53 as i32)) as u32));
    status = scheduler_deregister_module((((52 as i32)) as u32));
    status = scheduler_deregister_module((((72 as i32)) as u32));
    return status;
}

// source line 671
unsafe extern "C" fn cds_set_ac_specs_params(mut cds_cfg: *mut cds_config_info) {
    let mut i: i32 = 0 as i32;
    let mut cds_ctx: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    if (!(!(cds_cfg).is_null())) {
        return;
    }
    cds_ctx = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_set_ac_specs_params\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(cds_ctx).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cds_cfg)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(cds_ctx)).ac_specs)) as *mut ol_tx_sched_wrr_ac_specs_t)).wrapping_offset((i) as isize));
        }
    }
}

// source line 688
unsafe extern "C" fn cds_hang_event_notifier_call(mut block: *mut notifier_block, mut state: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cds_hang_data: *mut qdf_notifer_data = ((data) as *mut qdf_notifer_data);
    let mut total_len: u32 = 0 as u32;
    let mut cmd: *mut cds_hang_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_hang_event_fixed_param);
    let mut cds_hang_evt_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(cds_hang_data).is_null())) {
        return (32768 as i32);
    }
    cds_hang_evt_buff = (*(cds_hang_data)).hang_data;
    if (!(!(cds_hang_evt_buff).is_null())) {
        return (32768 as i32);
    }
    total_len = (((15u64)) as u32);
    if (((((*(cds_hang_data)).offset).wrapping_add(total_len))) > ((((195 as i32)) as u32))) {
        return (32768 as i32);
    }
    cds_hang_evt_buff = ((*(cds_hang_data)).hang_data).wrapping_offset(((*(cds_hang_data)).offset) as isize);
    cmd = ((cds_hang_evt_buff) as *mut cds_hang_event_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((13 as i32)) as u16);
    core::ptr::write_unaligned(((&raw mut (*(cmd)).recovery_reason)) as *mut u8, (((*(gp_cds_context)).recovery_reason) as u8));
    qdf_mem_set((((((&raw mut (*(cmd)).driver_version)) as *mut [u8; 11])) as *mut core::ffi::c_void), (((11 as i32)) as u32), (((32 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(cmd)).driver_version)) as *mut [u8; 11])) as *mut core::ffi::c_void), ((b"5.2.1.127I\0".as_ptr()) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__1204: u64 = (10 as u64);
let mut __UNIQUE_ID_y__1205: u64 = (((11 as i32)) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1204) < (__UNIQUE_ID_y__1205)) { __UNIQUE_ID_x__1204 } else { __UNIQUE_ID_y__1205 }) }) as u32));
    qdf_mem_set((((((&raw mut (*(cmd)).hang_event_version)) as *mut [u8; 1])) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((32 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(cmd)).hang_event_version)) as *mut [u8; 1])) as *mut core::ffi::c_void), ((b"1\0".as_ptr()) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__1207: u64 = (1 as u64);
let mut __UNIQUE_ID_y__1208: u64 = (((1 as i32)) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1207) < (__UNIQUE_ID_y__1208)) { __UNIQUE_ID_x__1207 } else { __UNIQUE_ID_y__1208 }) }) as u32));
    { let __lp = ((&raw mut (*(cds_hang_data)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(total_len); *__lp = __nv; __nv };
    return (1 as i32);
}

// source line 745
unsafe extern "C" fn cds_set_exclude_selftx_from_cca_busy_time(mut exclude_selftx_from_cca_busy: bool, mut cds_cfg: *mut cds_config_info) {
    (*(cds_cfg)).exclude_selftx_from_cca_busy = exclude_selftx_from_cca_busy;
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cds_cfg: *mut cds_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_config_info);
    let mut qdf_ctx: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut htcInfo: htc_init_info = core::mem::zeroed::<htc_init_info>();
    let mut soc_attach_params: dp_txrx_soc_attach_params = core::mem::zeroed::<dp_txrx_soc_attach_params>();
    let mut ol_ctx: *mut ol_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_context);
    let mut scn: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut HTCHandle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut cds_ctx: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    '__lbl_err_dispatcher_disable: {
        '__lbl_err_sched_close: {
            '__lbl_err_bmi_close: {
                '__lbl_err_htc_close: {
                    '__lbl_err_wma_close: {
                        '__lbl_err_soc_detach: {
                            '__lbl_err_mac_close: {
                                '__lbl_deregister_modules: {
                                    htcInfo = { let mut __init: htc_init_info = core::mem::zeroed();
__init.pContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
                                    soc_attach_params = { let mut __init: dp_txrx_soc_attach_params = core::mem::zeroed();
__init.dp_ol_if_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_if_ops);
__init };
                                    __qdf_trace_noop((((56 as i32)) as u32), ((b"Opening CDS\0".as_ptr()) as *const u8));
                                    cds_ctx = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_open\0".as_ptr()) as *const u8))) as *mut cds_context);
                                    if (!(!(cds_ctx).is_null())) {
                                        return (((16 as i32)) as u32);
                                    }
                                    qdf_timer_module_init();
                                    cds_init_log_completion();
                                    hdd_ctx = (((*(gp_cds_context)).hdd_context) as *mut hdd_context);
                                    if (((!(!(hdd_ctx).is_null()))) || ((!(!((*(hdd_ctx)).config).is_null())))) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hdd Context is Null\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        status = (((16 as i32)) as u32);
                                        return status;
                                    }
                                    status = dispatcher_enable();
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable dispatcher; status:%d\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8), status);
                                        return status;
                                    }
                                    status = cds_sched_open(((gp_cds_context) as *mut core::ffi::c_void), ((cds_context::__fld_ptr_qdf_sched(((gp_cds_context) as *mut cds_context))) as *mut _cds_sched_context), (((0u64)) as u32));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to open CDS Scheduler\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        break '__lbl_err_dispatcher_disable;
                                    }
                                    scn = ((__cds_get_context((((61 as i32)) as u32), ((b"cds_open\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
                                    if (!(!(scn).is_null())) {
                                        status = (((16 as i32)) as u32);
                                        break '__lbl_err_sched_close;
                                    }
                                    cds_cfg = cds_get_ini_config();
                                    if (!(!(cds_cfg).is_null())) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cds config is NULL\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        status = (((16 as i32)) as u32);
                                        break '__lbl_err_sched_close;
                                    }
                                    hdd_enable_fastpath(hdd_ctx, ((scn) as *mut core::ffi::c_void));
                                    ol_ctx = ((__cds_get_context((((66 as i32)) as u32), ((b"cds_open\0".as_ptr()) as *const u8))) as *mut ol_context);
                                    status = bmi_download_firmware(ol_ctx);
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: BMI FIALED status:%d\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8), status);
                                        break '__lbl_err_bmi_close;
                                    }
                                    hdd_wlan_update_target_info(hdd_ctx, ((scn) as *mut core::ffi::c_void));
                                    (htcInfo).pContext = ((ol_ctx) as *mut core::ffi::c_void);
                                    (htcInfo).TargetFailure = Some(ol_target_failure);
                                    (htcInfo).TargetSendSuspendComplete = Some(ucfg_pmo_psoc_target_suspend_acknowledge);
                                    (htcInfo).target_initial_wakeup_cb = Some(ucfg_pmo_psoc_handle_initial_wake_up);
                                    (htcInfo).target_psoc = ((psoc) as *mut core::ffi::c_void);
                                    (htcInfo).cfg_wmi_credit_cnt = (*((*(hdd_ctx)).config)).cfg_wmi_credit_cnt;
                                    qdf_ctx = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_open\0".as_ptr()) as *const u8))) as *mut __qdf_device);
                                    (*(gp_cds_context)).htc_ctx = ((htc_create(((scn) as *mut core::ffi::c_void), (((&raw mut (htcInfo))) as *mut htc_init_info), qdf_ctx, cds_get_conparam())) as *mut core::ffi::c_void);
                                    if (!(!((*(gp_cds_context)).htc_ctx).is_null())) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to Create HTC\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        status = (((16 as i32)) as u32);
                                        break '__lbl_err_bmi_close;
                                    }
                                    ucfg_pmo_psoc_update_htc_handle(psoc, (*(gp_cds_context)).htc_ctx);
                                    status = bmi_done(ol_ctx);
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to complete BMI phase\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        break '__lbl_err_htc_close;
                                    }
                                    cds_set_exclude_selftx_from_cca_busy_time((*((*(hdd_ctx)).config)).exclude_selftx_from_cca_busy, cds_cfg);
                                    status = wma_open(psoc, Some(hdd_update_tgt_cfg), cds_cfg, (*(hdd_ctx)).target_type);
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to open WMA module\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        break '__lbl_err_htc_close;
                                    }
                                    if (((0 as u32)) == ((*(cds_cfg)).driver_type)) {
                                        ucfg_mlme_set_sap_max_peers(psoc, (((*(cds_cfg)).max_station) as i32));
                                    }
                                    HTCHandle = __cds_get_context((((62 as i32)) as u32), ((b"cds_open\0".as_ptr()) as *const u8));
                                    (*(gp_cds_context)).cfg_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_cfg);
                                    if (!(!(HTCHandle).is_null())) {
                                        status = (((16 as i32)) as u32);
                                        break '__lbl_err_wma_close;
                                    }
                                    status = htc_wait_target(((HTCHandle) as *mut opaque_htc_handle));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to complete BMI phase. status: %d\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8), status);
                                        {
                                            if (!(((((status) == ((((2 as i32)) as u32)))) || ((((cds_is_fw_down()) as i32)) != 0)))) {
                                            }
                                        }
                                        break '__lbl_err_wma_close;
                                    }
                                    __qdf_trace_noop((((56 as i32)) as u32), ((b"target_type %d 8074:%d 6290:%d 6390: %d 6490: %d 6750: %d\0".as_ptr()) as *const u8), (*(hdd_ctx)).target_type, (20 as i32), (21 as i32), (23 as i32), (27 as i32), (28 as i32));
                                    (*(hdd_ctx)).is_wifi3_0_target = ((0 as i32)) != 0;
                                    (soc_attach_params).target_type = (*(hdd_ctx)).target_type;
                                    (soc_attach_params).target_psoc = (htcInfo).target_psoc;
                                    (soc_attach_params).dp_ol_if_ops = (((&raw mut (dp_ol_if_ops))) as *mut ol_if_ops);
                                    (*(gp_cds_context)).dp_soc = ucfg_dp_txrx_soc_attach((((&raw mut (soc_attach_params))) as *mut dp_txrx_soc_attach_params), (((&raw mut (*(hdd_ctx)).is_wifi3_0_target)) as *mut bool));
                                    if (!(!((*(gp_cds_context)).dp_soc).is_null())) {
                                        status = (((16 as i32)) as u32);
                                        break '__lbl_err_wma_close;
                                    }
                                    wlan_psoc_set_dp_handle(psoc, (*(gp_cds_context)).dp_soc);
                                    ucfg_dp_set_cmn_dp_handle(psoc, (((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t));
                                    ucfg_dp_update_num_rx_rings(psoc);
                                    ucfg_pmo_psoc_update_dp_handle(psoc, (*(gp_cds_context)).dp_soc);
                                    ucfg_ocb_update_dp_handle(psoc, (*(gp_cds_context)).dp_soc);
                                    ucfg_dp_recover_mon_conf_flags(psoc);
                                    cds_set_ac_specs_params(cds_cfg);
                                    cds_cfg_update_ac_specs_params((((*(gp_cds_context)).cfg_ctx) as *mut txrx_pdev_cfg_param_t), cds_cfg);
                                    cds_cdp_cfg_attach(psoc);
                                    bmi_target_ready(scn, (((*(gp_cds_context)).cfg_ctx) as *mut core::ffi::c_void));
                                    status = mac_open(psoc, (((&raw mut (mac_handle))) as *mut *mut opaque_mac_handle), (((*(gp_cds_context)).hdd_context) as *mut opaque_hdd_handle), cds_cfg);
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to open MAC\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        break '__lbl_err_soc_detach;
                                    }
                                    (*(gp_cds_context)).mac_context = ((mac_handle) as *mut core::ffi::c_void);
                                    status = sme_open(mac_handle);
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to open SME\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        break '__lbl_err_mac_close;
                                    }
                                    cds_register_all_modules();
                                    status = dispatcher_psoc_open(psoc);
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to open PSOC Components\0".as_ptr()) as *const u8), ((b"cds_open\0".as_ptr()) as *const u8));
                                        break '__lbl_deregister_modules;
                                    }
                                    ucfg_mc_cp_stats_register_pmo_handler();
                                    qdf_hang_event_register_notifier((((&raw mut (cds_hang_event_notifier))) as *mut qdf_notif_block));
                                    return (0 as u32);
                                } // label: deregister_modules
                                cds_deregister_all_modules();
                                sme_close(mac_handle);
                            } // label: err_mac_close
                            mac_close(mac_handle);
                            (*(gp_cds_context)).mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        } // label: err_soc_detach
                        ucfg_dp_txrx_soc_detach((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t));
                        (*(gp_cds_context)).dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        ucfg_ocb_update_dp_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        ucfg_pmo_psoc_update_dp_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        wlan_psoc_set_dp_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    } // label: err_wma_close
                    cds_shutdown_notifier_purge();
                    wma_close();
                    wma_wmi_service_close();
                } // label: err_htc_close
                if !((*(gp_cds_context)).htc_ctx).is_null() {
                    htc_destroy((((*(gp_cds_context)).htc_ctx) as *mut opaque_htc_handle));
                    (*(gp_cds_context)).htc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    ucfg_pmo_psoc_update_htc_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            } // label: err_bmi_close
            bmi_cleanup(ol_ctx);
        } // label: err_sched_close
        if (((0 as u32)) != (cds_sched_close())) {
        }
    } // label: err_dispatcher_disable
    if (((0 as u32)) != (dispatcher_disable())) {
    }
    return status;
    0 as u32
}

// source line 1013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_dp_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut dp_config: dp_txrx_config = core::mem::zeroed::<dp_txrx_config>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_close: {
        '__lbl_pdev_detach: {
            '__lbl_pdev_deinit: {
                '__lbl_intr_close: {
                    hdd_ctx = (((*(gp_cds_context)).hdd_context) as *mut hdd_context);
                    if (!(!(hdd_ctx).is_null())) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"cds_dp_open\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    qdf_status = ucfg_dp_txrx_pdev_attach(((__cds_get_context((((71 as i32)) as u32), ((b"cds_dp_open\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
                    if (!((((0 as u32)) == (qdf_status)))) {
                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to open TXRX\0".as_ptr()) as *const u8), ((b"cds_dp_open\0".as_ptr()) as *const u8));
                        {
                            {
                            }
                        }
                        break '__lbl_close;
                    }
                    if (((((((((((((((((((((*(hdd_ctx)).target_type) == ((((21 as i32)) as u32)))) || ((((*(hdd_ctx)).target_type) == ((((23 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((27 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((28 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((31 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((34 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((37 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((38 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((40 as i32)) as u32)))))) || ((((*(hdd_ctx)).target_type) == ((((42 as i32)) as u32))))) {
                        qdf_status = cdp_pdev_init(((__cds_get_context((((71 as i32)) as u32), ((b"cds_dp_open\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (((*(gp_cds_context)).htc_ctx) as *mut opaque_htc_handle), (*(gp_cds_context)).qdf_ctx, (0 as u8));
                        if (!((((0 as u32)) == (qdf_status)))) {
                            qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to init TXRX\0".as_ptr()) as *const u8), ((b"cds_dp_open\0".as_ptr()) as *const u8));
                            {
                                {
                                }
                            }
                            break '__lbl_pdev_detach;
                        }
                    }
                    if ((cdp_txrx_intr_attach((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t))) != ((0 as u32))) {
                        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to attach interrupts\0".as_ptr()) as *const u8), ((b"cds_dp_open\0".as_ptr()) as *const u8));
                        break '__lbl_pdev_deinit;
                    }
                    ucfg_dp_txrx_set_default_affinity(psoc);
                    (dp_config).enable_rx_threads = ((if ((cds_get_conparam()) == ((((4 as i32)) as u32))) { (0 as i32) } else { (((*((*(gp_cds_context)).cds_cfg)).enable_dp_rx_threads) as i32) })) != 0;
                    qdf_status = ucfg_dp_txrx_init(((__cds_get_context((((71 as i32)) as u32), ((b"cds_dp_open\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), (((&raw mut (dp_config))) as *mut dp_txrx_config));
                    if (!((((0 as u32)) == (qdf_status)))) {
                        break '__lbl_intr_close;
                    }
                    ucfg_pmo_psoc_set_txrx_pdev_id(psoc, (0 as u8));
                    ucfg_ocb_set_txrx_pdev_id(psoc, (0 as u8));
                    cdp_set_rtpm_tput_policy_requirement(((__cds_get_context((((71 as i32)) as u32), ((b"cds_dp_open\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), ((0 as i32)) != 0);
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"CDS successfully Opened\0".as_ptr()) as *const u8));
                    if (cdp_cfg_get((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t), (((8 as i32)) as u32))) != 0 {
                        ucfg_dp_set_tc_based_dyn_gro(psoc, ((1 as i32)) != 0);
                    } else {
                        ucfg_dp_set_tc_based_dyn_gro(psoc, ((0 as i32)) != 0);
                    }
                    ucfg_dp_set_tc_ingress_prio(psoc, cdp_cfg_get((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t), (((9 as i32)) as u32)));
                    return (0 as u32);
                } // label: intr_close
                cdp_txrx_intr_detach((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t));
            } // label: pdev_deinit
            cdp_pdev_deinit((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t), (0 as u8), (0 as i32));
        } // label: pdev_detach
        ucfg_dp_txrx_pdev_detach((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t), (0 as u8), (0 as i32));
    } // label: close
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1112
unsafe extern "C" fn cds_should_suspend_target() -> bool {
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    let mut target_type: u32 = (0 as u32);
    if cds_is_driver_recovering() {
        return ((0 as i32)) != 0;
    }
    if cds_is_driver_in_bad_state() {
        return ((0 as i32)) != 0;
    }
    if ((cds_get_conparam()) != ((((5 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    hif_ctx = ((__cds_get_context((((61 as i32)) as u32), ((b"cds_should_suspend_target\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if !(hif_ctx).is_null() {
        tgt_info = hif_get_target_info_handle(hif_ctx);
        if !(tgt_info).is_null() {
            target_type = (*(tgt_info)).target_type;
        }
    }
    if ((((((((((target_type) == ((((8 as i32)) as u32)))) || (((target_type) == ((((11 as i32)) as u32)))))) || (((target_type) == ((((12 as i32)) as u32)))))) || (((target_type) == ((((13 as i32)) as u32)))))) || (((target_type) == ((((22 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1162
#[inline(always)]
unsafe extern "C" fn cds_suspend_target(mut wma_handle: *mut t_wma_handle) {
    let mut status: u32 = ucfg_pmo_psoc_suspend_target((*(wma_handle)).psoc, (1 as i32));
    if (status) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to suspend target, status = %d\0".as_ptr()) as *const u8), ((b"cds_suspend_target\0".as_ptr()) as *const u8), status);
    }
}

// source line 1177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_pre_enable() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut scn: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit_pkt_log: {
        '__lbl_stop_wmi: {
            __qdf_trace_noop((((56 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (!(!(gp_cds_context).is_null())) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is null\0".as_ptr()) as *const u8), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            if (!(!((*(gp_cds_context)).wma_context).is_null())) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma context is null\0".as_ptr()) as *const u8), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            scn = __cds_get_context((((61 as i32)) as u32), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
            if (!(!(scn).is_null())) {
                return (((4 as i32)) as u32);
            }
            soc = __cds_get_context((((71 as i32)) as u32), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
            if (!(!(soc).is_null())) {
                return (((4 as i32)) as u32);
            }
            if (((((((5 as i32)) as u32)) != (cds_get_conparam()))) && ((((((8 as i32)) as u32)) != (cds_get_conparam())))) {
                cdp_pkt_log_con_service(((soc) as *mut cdp_soc_t), (0 as u8), scn);
            }
            status = wma_pre_start();
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to WMA prestart\0".as_ptr()) as *const u8), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
                break '__lbl_exit_pkt_log;
            }
            status = htc_start((((*(gp_cds_context)).htc_ctx) as *mut opaque_htc_handle));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Start HTC\0".as_ptr()) as *const u8), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
                break '__lbl_exit_pkt_log;
            }
            status = wma_wait_for_ready_event((*(gp_cds_context)).wma_context);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to wait for ready event; status: %u\0".as_ptr()) as *const u8), ((b"cds_pre_enable\0".as_ptr()) as *const u8), status);
                break '__lbl_stop_wmi;
            }
            errno = cdp_pdev_post_attach(((soc) as *mut cdp_soc_t), (0 as u8));
            if (errno) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach pdev\0".as_ptr()) as *const u8), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
                status = qdf_status_from_os_return(errno);
                break '__lbl_stop_wmi;
            }
            return (0 as u32);
        } // label: stop_wmi
        if (!((((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)))) {
            cds_suspend_target((((*(gp_cds_context)).wma_context) as *mut t_wma_handle));
        }
        hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
        wma_wmi_stop();
        if !(hif_ctx).is_null() {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable the isr & reset the soc!\0".as_ptr()) as *const u8), ((b"cds_pre_enable\0".as_ptr()) as *const u8));
            hif_disable_isr(((hif_ctx) as *mut hif_opaque_softc));
            hif_reset_soc(((hif_ctx) as *mut hif_opaque_softc));
        }
        htc_stop((((*(gp_cds_context)).htc_ctx) as *mut opaque_htc_handle));
        wma_wmi_work_close();
    } // label: exit_pkt_log
    if (((((((5 as i32)) as u32)) != (cds_get_conparam()))) && ((((((8 as i32)) as u32)) != (cds_get_conparam())))) {
        cdp_pkt_log_exit(((soc) as *mut cdp_soc_t), (0 as u8));
    }
    return status;
    0 as u32
}

// source line 1267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut mac_params: mac_start_params = core::mem::zeroed::<mac_start_params>();
    '__lbl_err_wma_stop: {
        '__lbl_err_mac_stop: {
            '__lbl_err_sme_stop: {
                '__lbl_err_soc_target_detach: {
                    if (!(!(gp_cds_context).is_null())) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CDS context\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    if (!(!((*(gp_cds_context)).wma_context).is_null())) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMA NULL context\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    if (!(!((*(gp_cds_context)).mac_context).is_null())) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC NULL context\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    qdf_status = wma_start();
                    if ((qdf_status) != ((0 as u32))) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start wma; status:%d\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8), qdf_status);
                        return (((16 as i32)) as u32);
                    }
                    qdf_mem_zero((((((&raw mut (mac_params))) as *mut mac_start_params)) as *mut core::ffi::c_void), (((4u64)) as u32));
                    (mac_params).driver_type = (0 as u32);
                    qdf_status = mac_start((((*(gp_cds_context)).mac_context) as *mut opaque_mac_handle), (((&raw mut (mac_params))) as *mut mac_start_params));
                    if (((0 as u32)) != (qdf_status)) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start MAC; status:%d\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8), qdf_status);
                        break '__lbl_err_wma_stop;
                    }
                    qdf_status = sme_start((((*(gp_cds_context)).mac_context) as *mut opaque_mac_handle));
                    if (!((((0 as u32)) == (qdf_status)))) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start SME; status:%d\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8), qdf_status);
                        break '__lbl_err_mac_stop;
                    }
                    qdf_status = ucfg_dp_txrx_attach_target(((__cds_get_context((((71 as i32)) as u32), ((b"cds_enable\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8));
                    if (!((((0 as u32)) == (qdf_status)))) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach DP target; status:%d\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8), qdf_status);
                        break '__lbl_err_sme_stop;
                    }
                    qdf_status = dispatcher_psoc_enable(psoc);
                    if (!((((0 as u32)) == (qdf_status)))) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dispatcher_psoc_enable failed; status:%d\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8), qdf_status);
                        break '__lbl_err_soc_target_detach;
                    }
                    hdd_component_psoc_enable(psoc);
                    return (0 as u32);
                } // label: err_soc_target_detach
            } // label: err_sme_stop
            sme_stop((((*(gp_cds_context)).mac_context) as *mut opaque_mac_handle));
        } // label: err_mac_stop
        mac_stop((((*(gp_cds_context)).mac_context) as *mut opaque_mac_handle));
    } // label: err_wma_stop
    qdf_status = wma_stop();
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop wma\0".as_ptr()) as *const u8), ((b"cds_enable\0".as_ptr()) as *const u8));
        {
            if (!((((0 as u32)) == (qdf_status)))) {
            }
        }
    }
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !(psoc).is_null() {
        hdd_component_psoc_disable(psoc);
        dispatcher_psoc_disable(psoc);
    }
    qdf_status = wma_stop();
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop wma\0".as_ptr()) as *const u8), ((b"cds_disable\0".as_ptr()) as *const u8));
        {
            if (!((((0 as u32)) == (qdf_status)))) {
            }
        }
    }
    handle = __cds_get_context((((53 as i32)) as u32), ((b"cds_disable\0".as_ptr()) as *const u8));
    if (!(!(handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    umac_stop();
    return qdf_status;
}

// source line 1394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_post_disable() -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut sched_ctx: *mut scheduler_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scheduler_ctx);
    let mut qdf_status: u32 = 0 as u32;
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cds_post_disable\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    hif_ctx = ((__cds_get_context((((61 as i32)) as u32), ((b"cds_post_disable\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if (!(!(hif_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    sched_ctx = scheduler_get_context();
    if !(sched_ctx).is_null() {
        qdf_status = scheduler_disable();
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable scheduler\0".as_ptr()) as *const u8), ((b"cds_post_disable\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    __qdf_trace_noop((((56 as i32)) as u32), ((b"send deinit sequence to firmware\0".as_ptr()) as *const u8));
    if cds_should_suspend_target() {
        cds_suspend_target(wma_handle);
    }
    hif_disable_isr(hif_ctx);
    hif_reset_soc(hif_ctx);
    if !((*(gp_cds_context)).htc_ctx).is_null() {
        wma_wmi_stop();
        htc_stop((((*(gp_cds_context)).htc_ctx) as *mut opaque_htc_handle));
    }
    qdf_status = cds_close_rx_thread();
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to close RX thread!\0".as_ptr()) as *const u8), ((b"cds_post_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cdp_pdev_pre_detach(((__cds_get_context((((71 as i32)) as u32), ((b"cds_post_disable\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), (1 as i32));
    return (0 as u32);
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    qdf_hang_event_unregister_notifier((((&raw mut (cds_hang_event_notifier))) as *mut qdf_notif_block));
    qdf_status = cds_sched_close();
    {
        if (!((((0 as u32)) == (qdf_status)))) {
        }
    }
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to close CDS Scheduler\0".as_ptr()) as *const u8), ((b"cds_close\0".as_ptr()) as *const u8));
    }
    dispatcher_psoc_close(psoc);
    qdf_flush_work((((&raw mut (*(gp_cds_context)).cds_recovery_work)) as *mut __qdf_work_t));
    cds_shutdown_notifier_purge();
    qdf_status = wma_wmi_work_close();
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to close wma_wmi_work\0".as_ptr()) as *const u8), ((b"cds_close\0".as_ptr()) as *const u8));
        {
            {
            }
        }
    }
    if !((*(gp_cds_context)).htc_ctx).is_null() {
        htc_destroy((((*(gp_cds_context)).htc_ctx) as *mut opaque_htc_handle));
        ucfg_pmo_psoc_update_htc_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        (*(gp_cds_context)).htc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_status = sme_close((((*(gp_cds_context)).mac_context) as *mut opaque_mac_handle));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to close SME\0".as_ptr()) as *const u8), ((b"cds_close\0".as_ptr()) as *const u8));
        {
            if (!((((0 as u32)) == (qdf_status)))) {
            }
        }
    }
    qdf_status = mac_close((((*(gp_cds_context)).mac_context) as *mut opaque_mac_handle));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to close MAC\0".as_ptr()) as *const u8), ((b"cds_close\0".as_ptr()) as *const u8));
        {
            if (!((((0 as u32)) == (qdf_status)))) {
            }
        }
    }
    (*(gp_cds_context)).mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ucfg_dp_txrx_soc_detach((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t));
    (*(gp_cds_context)).dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ucfg_pmo_psoc_update_dp_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wlan_psoc_set_dp_handle(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    qdf_status = wma_close();
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to close wma\0".as_ptr()) as *const u8), ((b"cds_close\0".as_ptr()) as *const u8));
        {
            if (!((((0 as u32)) == (qdf_status)))) {
            }
        }
    }
    qdf_status = wma_wmi_service_close();
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to close wma_wmi_service\0".as_ptr()) as *const u8), ((b"cds_close\0".as_ptr()) as *const u8));
        {
            if (!((((0 as u32)) == (qdf_status)))) {
            }
        }
    }
    cds_deinit_ini_config();
    qdf_timer_module_deinit();
    cds_deregister_all_modules();
    return (0 as u32);
}

// source line 1528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_dp_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    cdp_txrx_intr_detach((((*(gp_cds_context)).dp_soc) as *mut cdp_soc_t));
    qdf_nbuf_stop_replenish_timer();
    ucfg_dp_txrx_deinit(((__cds_get_context((((71 as i32)) as u32), ((b"cds_dp_close\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
    cdp_pdev_deinit(((__cds_get_context((((71 as i32)) as u32), ((b"cds_dp_close\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), (1 as i32));
    ucfg_dp_txrx_pdev_detach(((__cds_get_context((((71 as i32)) as u32), ((b"cds_dp_close\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), (1 as i32));
    ucfg_pmo_psoc_set_txrx_pdev_id(psoc, (((255 as i32)) as u8));
    return (0 as u32);
}

// source line 1546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cds_get_context(mut module_id: u32, mut func: *const u8) -> *mut core::ffi::c_void {
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context pointer is null (via %s)\0".as_ptr()) as *const u8), ((b"__cds_get_context\0".as_ptr()) as *const u8), func);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    match ((module_id) as i128) {
        51 => '__kf_sw_1: {
            {
                context = (*(gp_cds_context)).hdd_context;
                break '__kf_sw_1;
            }
        },
        52 | 53 => '__kf_sw_1: {
            {
                context = (*(gp_cds_context)).mac_context;
                break '__kf_sw_1;
            }
        },
        54 => '__kf_sw_1: {
            {
                context = (*(gp_cds_context)).wma_context;
                break '__kf_sw_1;
            }
        },
        56 => '__kf_sw_1: {
            {
                context = ((gp_cds_context) as *mut core::ffi::c_void);
                break '__kf_sw_1;
            }
        },
        61 => '__kf_sw_1: {
            {
                context = (*(gp_cds_context)).hif_context;
                break '__kf_sw_1;
            }
        },
        62 => '__kf_sw_1: {
            {
                context = (*(gp_cds_context)).htc_ctx;
                break '__kf_sw_1;
            }
        },
        64 => '__kf_sw_1: {
            {
                context = (((*(gp_cds_context)).qdf_ctx) as *mut core::ffi::c_void);
                break '__kf_sw_1;
            }
        },
        66 => '__kf_sw_1: {
            {
                context = (*(gp_cds_context)).g_ol_context;
                break '__kf_sw_1;
            }
        },
        65 => '__kf_sw_1: {
            {
                context = (((*(gp_cds_context)).cfg_ctx) as *mut core::ffi::c_void);
                break '__kf_sw_1;
            }
        },
        71 => '__kf_sw_1: {
            {
                context = (*(gp_cds_context)).dp_soc;
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module ID %d does not have its context maintained by CDS (via %s)\0".as_ptr()) as *const u8), ((b"__cds_get_context\0".as_ptr()) as *const u8), module_id, func);
                {
                    {
                    }
                }
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        },
    }
    if (!(!(context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module ID %d context is Null (via %s)\0".as_ptr()) as *const u8), ((b"__cds_get_context\0".as_ptr()) as *const u8), module_id, func);
    }
    return context;
}

// source line 1645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_global_context() -> *mut core::ffi::c_void {
    if (!(!(gp_cds_context).is_null())) {
        { {
}
_printk(((b"\x013%s: global cds context is NULL\0".as_ptr()) as *const u8), ((b"cds_get_global_context\0".as_ptr()) as *const u8)) };
    }
    return ((gp_cds_context) as *mut core::ffi::c_void);
}

// source line 1665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_driver_state() -> u32 {
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global cds context is NULL\0".as_ptr()) as *const u8), ((b"cds_get_driver_state\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(gp_cds_context)).driver_state;
}

// source line 1686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_driver_state(mut state: u32) {
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global cds context is NULL: %x\0".as_ptr()) as *const u8), ((b"cds_set_driver_state\0".as_ptr()) as *const u8), state);
        return;
    }
    { let __lp = ((&raw mut (*(gp_cds_context)).driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | (state)); *__lp = __nv; __nv };
}

// source line 1706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_clear_driver_state(mut state: u32) {
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global cds context is NULL: %x\0".as_ptr()) as *const u8), ((b"cds_clear_driver_state\0".as_ptr()) as *const u8), state);
        return;
    }
    { let __lp = ((&raw mut (*(gp_cds_context)).driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(state)))); *__lp = __nv; __nv };
}

// source line 1730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_alloc_context(mut module_id: u32, mut module_context: *mut *mut core::ffi::c_void, mut size: u32) -> u32 {
    let mut cds_mod_context: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is null\0".as_ptr()) as *const u8), ((b"cds_alloc_context\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(module_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null param passed\0".as_ptr()) as *const u8), ((b"cds_alloc_context\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    match ((module_id) as i128) {
        54 => '__kf_sw_1: {
            cds_mod_context = (((&raw mut (*(gp_cds_context)).wma_context)) as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            cds_mod_context = (((&raw mut (*(gp_cds_context)).hif_context)) as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        66 => '__kf_sw_1: {
            cds_mod_context = (((&raw mut (*(gp_cds_context)).g_ol_context)) as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module ID %i does not have its context allocated by CDS\0".as_ptr()) as *const u8), ((b"cds_alloc_context\0".as_ptr()) as *const u8), module_id);
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        },
    }
    if !((*(cds_mod_context))).is_null() {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module ID %i context has already been allocated\0".as_ptr()) as *const u8), ((b"cds_alloc_context\0".as_ptr()) as *const u8), module_id);
        return (((14 as i32)) as u32);
    }
    (*(module_context)) = __qdf_mem_malloc(((size) as u64), ((b"cds_alloc_context\0".as_ptr()) as *const u8), (((1776 as i32)) as u32));
    if (!(!((*(module_context))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate Context for module ID %i\0".as_ptr()) as *const u8), ((b"cds_alloc_context\0".as_ptr()) as *const u8), module_id);
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    (*(cds_mod_context)) = (*(module_context));
    return (0 as u32);
}

// source line 1799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_context(mut module_id: u32, mut context: *mut core::ffi::c_void) -> u32 {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_set_context\0".as_ptr()) as *const u8));
        return (((28 as i32)) as u32);
    }
    match ((module_id) as i128) {
        51 => '__kf_sw_1: {
            (*(p_cds_context)).hdd_context = context;
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            (*(p_cds_context)).hif_context = context;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module ID %i does not have its context managed by CDS\0".as_ptr()) as *const u8), ((b"cds_set_context\0".as_ptr()) as *const u8), module_id);
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 1836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_free_context(mut module_id: u32, mut module_context: *mut core::ffi::c_void) -> u32 {
    let mut cds_mod_context: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is null\0".as_ptr()) as *const u8), ((b"cds_free_context\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(module_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null param\0".as_ptr()) as *const u8), ((b"cds_free_context\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    match ((module_id) as i128) {
        54 => '__kf_sw_1: {
            cds_mod_context = (((&raw mut (*(gp_cds_context)).wma_context)) as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            cds_mod_context = (((&raw mut (*(gp_cds_context)).hif_context)) as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        66 => '__kf_sw_1: {
            cds_mod_context = (((&raw mut (*(gp_cds_context)).g_ol_context)) as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module ID %i does not have its context allocated by CDS\0".as_ptr()) as *const u8), ((b"cds_free_context\0".as_ptr()) as *const u8), module_id);
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        },
    }
    if (!(!((*(cds_mod_context))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Module ID %i context has not been allocated or freed already\0".as_ptr()) as *const u8), ((b"cds_free_context\0".as_ptr()) as *const u8), module_id);
        return (((16 as i32)) as u32);
    }
    if (((*(cds_mod_context))) != (module_context)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds_mod_context != module_context\0".as_ptr()) as *const u8), ((b"cds_free_context\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_mem_free(module_context);
    (*(cds_mod_context)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 1896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_flush_work(mut work: *mut core::ffi::c_void) {
    cancel_work_sync(((work) as *mut work_struct));
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_flush_delayed_work(mut dwork: *mut core::ffi::c_void) {
    cancel_delayed_work_sync(((dwork) as *mut delayed_work));
}

// source line 1931
unsafe extern "C" fn cds_force_assert_target_via_pld(mut qdf: *mut __qdf_device) -> i32 {
    let mut errno: i32 = pld_force_assert_target((*(qdf)).dev);
    if ((errno) == (((95 as i32)).wrapping_neg())) {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: PLD does not support target force assert\0".as_ptr()) as *const u8), ((b"cds_force_assert_target_via_pld\0".as_ptr()) as *const u8));
    } else {
        if (errno) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed PLD target force assert; errno %d\0".as_ptr()) as *const u8), ((b"cds_force_assert_target_via_pld\0".as_ptr()) as *const u8), errno);
        } else {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Target force assert triggered via PLD\0".as_ptr()) as *const u8), ((b"cds_force_assert_target_via_pld\0".as_ptr()) as *const u8));
        }
    }
    return errno;
}

// source line 1946
unsafe extern "C" fn cds_force_assert_target_via_wmi(mut qdf: *mut __qdf_device) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cds_force_assert_target_via_wmi\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = wma_crash_inject(((wma) as *mut core::ffi::c_void), (((8 as i32)) as u32), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed target force assert; status %d\0".as_ptr()) as *const u8), ((b"cds_force_assert_target_via_wmi\0".as_ptr()) as *const u8), status);
        return status;
    }
    status = qdf_wait_for_event_completion((((&raw mut (*(wma)).recovery_event)) as *mut qdf_evt), (((5000 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed target force assert wait; status %d\0".as_ptr()) as *const u8), ((b"cds_force_assert_target_via_wmi\0".as_ptr()) as *const u8), status);
        return status;
    }
    return (0 as u32);
}

// source line 1984
unsafe extern "C" fn cds_force_assert_target(mut qdf: *mut __qdf_device) -> u32 {
    let mut errno: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    errno = cds_force_assert_target_via_pld(qdf);
    if (!((errno) != 0)) {
        return (0 as u32);
    }
    if ((errno) != (((95 as i32)).wrapping_neg())) {
        return (((16 as i32)) as u32);
    }
    status = cds_force_assert_target_via_wmi(qdf);
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scheduling recovery work without firmware assert\0".as_ptr()) as *const u8), ((b"cds_force_assert_target\0".as_ptr()) as *const u8));
    pld_schedule_recovery_work((*(qdf)).dev, (0 as u32));
    return status;
}

// source line 2015
unsafe extern "C" fn cds_trigger_recovery_handler(mut func: *const u8, mut line: u32) {
    let mut status: u32 = 0 as u32;
    let mut rtl: qdf_runtime_lock = core::mem::zeroed::<qdf_runtime_lock>();
    let mut qdf: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut ssr_ini_enabled: bool = false;
    '__lbl_deinit_rtl: {
        ssr_ini_enabled = cds_is_self_recovery_enabled();
        if cds_is_driver_recovering() {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN recovery already in progress\0".as_ptr()) as *const u8), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8));
            return;
        }
        if cds_is_driver_in_bad_state() {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN has already failed recovery\0".as_ptr()) as *const u8), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8));
            return;
        }
        if cds_is_fw_down() {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Firmware has already initiated recovery\0".as_ptr()) as *const u8), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8));
            return;
        }
        qdf = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8))) as *mut __qdf_device);
        if (!(!(qdf).is_null())) {
            return;
        }
        if (((((((*(qdf)).bus_type) == ((2 as i32)))) || ((((*(qdf)).bus_type) == ((6 as i32)))))) && ((!(ssr_ini_enabled)))) {
            {
            }
            return;
        }
        if cds_is_driver_unloading() {
            {
            }
            return;
        }
        status = __qdf_runtime_lock_init((((&raw mut (rtl))) as *mut qdf_runtime_lock), ((b"&rtl\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_runtime_lock_init failed, status: %d\0".as_ptr()) as *const u8), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8), status);
            return;
        }
        status = qdf_runtime_pm_prevent_suspend((((&raw mut (rtl))) as *mut qdf_runtime_lock));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to acquire runtime pm lock\0".as_ptr()) as *const u8), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8));
            break '__lbl_deinit_rtl;
        }
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: critical host timeout trigger fw recovery for reason code %d\0".as_ptr()) as *const u8), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8), (*(gp_cds_context)).recovery_reason);
        cds_scan_flush_on_recovery();
        cds_set_recovery_in_progress((((1 as i32)) as u8));
        cds_set_assert_target_in_progress(((1 as i32)) != 0);
        if (pld_force_collect_target_dump((*(qdf)).dev)) != 0 {
            cds_force_assert_target(qdf);
        }
        cds_set_assert_target_in_progress(((0 as i32)) != 0);
        wma_wmi_stop();
        if (((((*(qdf)).bus_type) == ((0 as i32)))) && ((!(ssr_ini_enabled)))) {
        }
        status = qdf_runtime_pm_allow_suspend((((&raw mut (rtl))) as *mut qdf_runtime_lock));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to release runtime pm lock\0".as_ptr()) as *const u8), ((b"cds_trigger_recovery_handler\0".as_ptr()) as *const u8));
        }
    } // label: deinit_rtl
    qdf_runtime_lock_deinit((((&raw mut (rtl))) as *mut qdf_runtime_lock));
}

// source line 2103
unsafe extern "C" fn cds_trigger_recovery_work(mut context: *mut core::ffi::c_void) {
    let mut call_info: *mut cds_recovery_call_info = ((context) as *mut cds_recovery_call_info);
    cds_trigger_recovery_handler((*(call_info)).func, (*(call_info)).line);
}

// source line 2110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cds_trigger_recovery(mut reason: u32, mut func: *const u8, mut line: u32) {
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gp_cds_context is null\0".as_ptr()) as *const u8), ((b"__cds_trigger_recovery\0".as_ptr()) as *const u8));
        return;
    }
    (*(gp_cds_context)).recovery_reason = reason;
    (__cds_recovery_caller).func = func;
    (__cds_recovery_caller).line = line;
    qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(gp_cds_context)).cds_recovery_wq, (((&raw mut (*(gp_cds_context)).cds_recovery_work)) as *mut __qdf_work_t));
}

// source line 2126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_trigger_recovery_psoc(mut psoc: *mut core::ffi::c_void, mut reason: u32, mut func: *const u8, mut line: u32) {
    __cds_trigger_recovery(reason, func, line);
}

// source line 2139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_recovery_reason(mut reason: *mut u32) {
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gp_cds_context is null\0".as_ptr()) as *const u8), ((b"cds_get_recovery_reason\0".as_ptr()) as *const u8));
        return;
    }
    (*(reason)) = (*(gp_cds_context)).recovery_reason;
}

// source line 2154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_reset_recovery_reason() {
    if (!(!(gp_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gp_cds_context is null\0".as_ptr()) as *const u8), ((b"cds_reset_recovery_reason\0".as_ptr()) as *const u8));
        return;
    }
    (*(gp_cds_context)).recovery_reason = (0 as u32);
}

// source line 2173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_wakelock_logging(mut value: bool) {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_set_wakelock_logging\0".as_ptr()) as *const u8));
        return;
    }
    (*(p_cds_context)).is_wakelock_log_enabled = value;
}

// source line 2192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_wakelock_enabled() -> bool {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_is_wakelock_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(p_cds_context)).is_wakelock_log_enabled;
}

// source line 2214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_ring_log_level(mut ring_id: u32, mut log_level: u32) {
    let mut p_cds_context: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    let mut log_val: u32 = 0 as u32;
    p_cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_set_ring_log_level\0".as_ptr()) as *const u8));
        return;
    }
    match ((log_level) as i128) {
        0 => '__kf_sw_1: {
            log_val = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            log_val = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            log_val = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            log_val = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    if ((ring_id) == ((0 as u32))) {
        (*(p_cds_context)).wakelock_log_level = log_val;
        return;
    } else {
        if ((ring_id) == ((((1 as i32)) as u32))) {
            (*(p_cds_context)).connectivity_log_level = log_val;
            return;
        } else {
            if ((ring_id) == ((((2 as i32)) as u32))) {
                (*(p_cds_context)).packet_stats_log_level = log_val;
                return;
            } else {
                if ((ring_id) == ((((3 as i32)) as u32))) {
                    (*(p_cds_context)).driver_debug_log_level = log_val;
                    return;
                } else {
                    if ((ring_id) == ((((4 as i32)) as u32))) {
                        (*(p_cds_context)).fw_debug_log_level = log_val;
                        return;
                    }
                }
            }
        }
    }
}

// source line 2267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_ring_log_level(mut ring_id: u32) -> u32 {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_get_ring_log_level\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((ring_id) == ((0 as u32))) {
        return (*(p_cds_context)).wakelock_log_level;
    } else {
        if ((ring_id) == ((((1 as i32)) as u32))) {
            return (*(p_cds_context)).connectivity_log_level;
        } else {
            if ((ring_id) == ((((2 as i32)) as u32))) {
                return (*(p_cds_context)).packet_stats_log_level;
            } else {
                if ((ring_id) == ((((3 as i32)) as u32))) {
                    return (*(p_cds_context)).driver_debug_log_level;
                } else {
                    if ((ring_id) == ((((4 as i32)) as u32))) {
                        return (*(p_cds_context)).fw_debug_log_level;
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 2301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_multicast_logging(mut value: u8) {
    cds_multicast_logging = value;
}

// source line 2315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_multicast_logging() -> u8 {
    return cds_multicast_logging;
}

// source line 2328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_init_log_completion() {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_init_log_completion\0".as_ptr()) as *const u8));
        return;
    }
    ((*(p_cds_context)).log_complete).is_fatal = (0 as u32);
    ((*(p_cds_context)).log_complete).indicator = (0 as u32);
    ((*(p_cds_context)).log_complete).reason_code = (0 as u32);
    ((*(p_cds_context)).log_complete).is_report_in_progress = ((0 as i32)) != 0;
}

// source line 2356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_log_completion(mut is_fatal: u32, mut indicator: u32, mut reason_code: u32, mut recovery_needed: bool) -> u32 {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_set_log_completion\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spinlock_acquire((((&raw mut (*(p_cds_context)).bug_report_lock)) as *mut qdf_spinlock));
    ((*(p_cds_context)).log_complete).is_fatal = is_fatal;
    ((*(p_cds_context)).log_complete).indicator = indicator;
    ((*(p_cds_context)).log_complete).reason_code = reason_code;
    ((*(p_cds_context)).log_complete).recovery_needed = recovery_needed;
    ((*(p_cds_context)).log_complete).is_report_in_progress = ((1 as i32)) != 0;
    qdf_spinlock_release((((&raw mut (*(p_cds_context)).bug_report_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"is_fatal %d indicator %d reason_code %d recovery needed %d\0".as_ptr()) as *const u8), is_fatal, indicator, reason_code, ((recovery_needed) as i32));
    return (0 as u32);
}

// source line 2393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_and_reset_log_completion(mut is_fatal: *mut u32, mut indicator: *mut u32, mut reason_code: *mut u32, mut recovery_needed: *mut bool) {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_get_and_reset_log_completion\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spinlock_acquire((((&raw mut (*(p_cds_context)).bug_report_lock)) as *mut qdf_spinlock));
    (*(is_fatal)) = ((*(p_cds_context)).log_complete).is_fatal;
    (*(indicator)) = ((*(p_cds_context)).log_complete).indicator;
    (*(reason_code)) = ((*(p_cds_context)).log_complete).reason_code;
    (*(recovery_needed)) = ((*(p_cds_context)).log_complete).recovery_needed;
    ((*(p_cds_context)).log_complete).indicator = (0 as u32);
    ((*(p_cds_context)).log_complete).is_fatal = (0 as u32);
    ((*(p_cds_context)).log_complete).is_report_in_progress = ((0 as i32)) != 0;
    ((*(p_cds_context)).log_complete).reason_code = (0 as u32);
    ((*(p_cds_context)).log_complete).recovery_needed = ((0 as i32)) != 0;
    qdf_spinlock_release((((&raw mut (*(p_cds_context)).bug_report_lock)) as *mut qdf_spinlock));
}

// source line 2428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_log_report_in_progress() -> bool {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_is_log_report_in_progress\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((*(p_cds_context)).log_complete).is_report_in_progress;
}

// source line 2445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_fatal_event_enabled() -> bool {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_is_fatal_event_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(p_cds_context)).enable_fatal_event;
}

// source line 2460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_ptp_rx_opt_enabled() -> bool {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_is_ptp_rx_opt_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    hdd_ctx = (((*(p_cds_context)).hdd_context) as *mut hdd_context);
    if (((!(!(hdd_ctx).is_null()))) || ((!(!((*(hdd_ctx)).config).is_null())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hdd Context is Null\0".as_ptr()) as *const u8), ((b"cds_is_ptp_rx_opt_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return hdd_tsf_is_rx_set(hdd_ctx);
}

// source line 2480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_ptp_tx_opt_enabled() -> bool {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_is_ptp_tx_opt_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    hdd_ctx = (((*(p_cds_context)).hdd_context) as *mut hdd_context);
    if (((!(!(hdd_ctx).is_null()))) || ((!(!((*(hdd_ctx)).config).is_null())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hdd Context is Null\0".as_ptr()) as *const u8), ((b"cds_is_ptp_tx_opt_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return hdd_tsf_is_tx_set(hdd_ctx);
}

// source line 2508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_log_indicator() -> u32 {
    let mut p_cds_context: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    let mut indicator: u32 = 0 as u32;
    p_cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_get_log_indicator\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (((((((cds_is_load_or_unload_in_progress()) as i32)) != 0) || ((((cds_is_driver_recovering()) as i32)) != 0))) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        return (0 as u32);
    }
    qdf_spinlock_acquire((((&raw mut (*(p_cds_context)).bug_report_lock)) as *mut qdf_spinlock));
    indicator = ((*(p_cds_context)).log_complete).indicator;
    qdf_spinlock_release((((&raw mut (*(p_cds_context)).bug_report_lock)) as *mut qdf_spinlock));
    return indicator;
}

// source line 2539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_wlan_flush_host_logs_for_fatal() {
    if cds_is_log_report_in_progress() {
        wlan_flush_host_logs_for_fatal();
    }
}

// source line 2559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_flush_logs(mut is_fatal: u32, mut indicator: u32, mut reason_code: u32, mut dump_mac_trace: bool, mut recovery_needed: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_flush_logs\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(p_cds_context)).enable_fatal_event)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fatal event not enabled\0".as_ptr()) as *const u8), ((b"cds_flush_logs\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((((cds_is_load_or_unload_in_progress()) as i32)) != 0) || ((((cds_is_driver_recovering()) as i32)) != 0))) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: un/Load/SSR in progress\0".as_ptr()) as *const u8), ((b"cds_flush_logs\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if cds_is_log_report_in_progress() {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bug report already in progress - dropping! type:%d, indicator=%d reason_code=%d\0".as_ptr()) as *const u8), ((b"cds_flush_logs\0".as_ptr()) as *const u8), is_fatal, indicator, reason_code);
        return (((16 as i32)) as u32);
    }
    status = cds_set_log_completion(is_fatal, indicator, reason_code, recovery_needed);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set log trigger params\0".as_ptr()) as *const u8), ((b"cds_flush_logs\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((56 as i32)) as u32), ((b"Triggering bug report: type:%d, indicator=%d reason_code=%d\0".as_ptr()) as *const u8), is_fatal, indicator, reason_code);
    if dump_mac_trace {
        qdf_trace_dump_all((*(p_cds_context)).mac_context, (0 as u8), (0 as u8), (((100 as i32)) as u32), (0 as u32));
    }
    if (((((4 as i32)) as u32)) == (indicator)) {
        cds_wlan_flush_host_logs_for_fatal();
        return (0 as u32);
    }
    status = sme_send_flush_logs_cmd_to_fw();
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send flush FW log\0".as_ptr()) as *const u8), ((b"cds_flush_logs\0".as_ptr()) as *const u8));
        cds_init_log_completion();
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_logging_set_fw_flush_complete() {
    if cds_is_fatal_event_enabled() {
        wlan_logging_set_fw_flush_complete();
    }
}

// source line 2639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_fatal_event(mut value: bool) {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds context is Invalid\0".as_ptr()) as *const u8), ((b"cds_set_fatal_event\0".as_ptr()) as *const u8));
        return;
    }
    (*(p_cds_context)).enable_fatal_event = value;
}

// source line 2656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_radio_index() -> i32 {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        { {
}
_printk(((b"\x013%s: cds context is invalid\n\0".as_ptr()) as *const u8), ((b"cds_get_radio_index\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (*(p_cds_context)).radio_index;
}

// source line 2679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_radio_index(mut radio_index: i32) -> u32 {
    let mut p_cds_context: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        { {
}
_printk(((b"\x013%s: cds context is invalid\n\0".as_ptr()) as *const u8), ((b"cds_set_radio_index\0".as_ptr()) as *const u8)) };
        return (((16 as i32)) as u32);
    }
    (*(p_cds_context)).radio_index = radio_index;
    return (0 as u32);
}

// source line 2701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_init_ini_config(mut cfg: *mut cds_config_info) {
    let mut cds_ctx: *mut cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_init_ini_config\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(cds_ctx).is_null())) {
        return;
    }
    (*(cds_ctx)).cds_cfg = cfg;
}

// source line 2717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_deinit_ini_config() {
    let mut cds_ctx: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    let mut cds_cfg: *mut cds_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_config_info);
    cds_ctx = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_deinit_ini_config\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(cds_ctx).is_null())) {
        return;
    }
    cds_cfg = (*(cds_ctx)).cds_cfg;
    (*(cds_ctx)).cds_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_config_info);
    if !(cds_cfg).is_null() {
        __qdf_mem_free(((cds_cfg) as *mut core::ffi::c_void));
    }
}

// source line 2738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_ini_config() -> *mut cds_config_info {
    let mut cds_ctx: *mut cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_get_ini_config\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(cds_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_config_info);
    }
    return (*(cds_ctx)).cds_cfg;
}

// source line 2754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_5_mhz_enabled() -> bool {
    let mut p_cds_context: *mut cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_is_5_mhz_enabled\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(!((*(p_cds_context)).cds_cfg).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((((((*((*(p_cds_context)).cds_cfg)).sub_20_support) as i32)) != 0) && ((((*((*(p_cds_context)).cds_cfg)).sub_20_channel_width) == ((((1 as i32)) as u32)))));
}

// source line 2775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_10_mhz_enabled() -> bool {
    let mut p_cds_context: *mut cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_is_10_mhz_enabled\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(!((*(p_cds_context)).cds_cfg).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((((((*((*(p_cds_context)).cds_cfg)).sub_20_support) as i32)) != 0) && ((((*((*(p_cds_context)).cds_cfg)).sub_20_channel_width) == ((((2 as i32)) as u32)))));
}

// source line 2796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_sub_20_mhz_enabled() -> bool {
    let mut p_cds_context: *mut cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_is_sub_20_mhz_enabled\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(!((*(p_cds_context)).cds_cfg).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((((((*((*(p_cds_context)).cds_cfg)).sub_20_support) as i32)) != 0) && ((((*((*(p_cds_context)).cds_cfg)).sub_20_channel_width) != ((0 as u32)))));
}

// source line 2818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_sub_20_support(mut enable: bool) -> u32 {
    let mut p_cds_context: *mut cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_set_sub_20_support\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (((!(!(p_cds_context).is_null()))) || ((!(!((*(p_cds_context)).cds_cfg).is_null())))) {
        return (((28 as i32)) as u32);
    }
    (*((*(p_cds_context)).cds_cfg)).sub_20_support = enable;
    __qdf_trace_noop((((56 as i32)) as u32), ((b"sub 20 MHz channel width support: %d\0".as_ptr()) as *const u8), ((enable) as i32));
    return (0 as u32);
}

// source line 2838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_set_sub_20_channel_width(mut sub_20_ch_width: u32) -> u32 {
    let mut p_cds_context: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    if ((sub_20_ch_width) > ((((2 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    p_cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_set_sub_20_channel_width\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (((!(!(p_cds_context).is_null()))) || ((!(!((*(p_cds_context)).cds_cfg).is_null())))) {
        return (((28 as i32)) as u32);
    }
    if (!((*((*(p_cds_context)).cds_cfg)).sub_20_support)) {
        return (((11 as i32)) as u32);
    }
    if ((sub_20_ch_width) == ((*((*(p_cds_context)).cds_cfg)).sub_20_channel_width)) {
        return (((6 as i32)) as u32);
    }
    (*((*(p_cds_context)).cds_cfg)).sub_20_channel_width = sub_20_ch_width;
    return (0 as u32);
}

// source line 2864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_self_recovery_enabled() -> bool {
    let mut p_cds_context: *mut cds_context = ((__cds_get_context((((56 as i32)) as u32), ((b"cds_is_self_recovery_enabled\0".as_ptr()) as *const u8))) as *mut cds_context);
    if (!(!(p_cds_context).is_null())) {
        return ((0 as i32)) != 0;
    }
    if !((*(p_cds_context)).cds_cfg).is_null() {
        return (*((*(p_cds_context)).cds_cfg)).self_recovery_enabled;
    }
    return ((0 as i32)) != 0;
}

// source line 2883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_fw_down() -> bool {
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"cds_is_fw_down\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (pld_is_fw_down((*(qdf_ctx)).dev)) != 0;
}

// source line 2901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_svc_fw_shutdown_ind(mut dev: *mut device) {
    hdd_svc_fw_shutdown_ind(dev);
}

// source line 2917
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_pkt_stats_to_logger_thread(mut pl_hdr: *mut core::ffi::c_void, mut pkt_dump: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) {
    if ((cds_get_ring_log_level((((2 as i32)) as u32))) != ((((3 as i32)) as u32))) {
        return;
    }
    wlan_pkt_stats_to_logger_thread(pl_hdr, pkt_dump, data);
}

// source line 2936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_conparam() -> u32 {
    let mut con_mode: u32 = hdd_get_conparam();
    return con_mode;
}

// source line 2947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_print_htc_credit_history(mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    htc_print_credit_history((((*(gp_cds_context)).htc_ctx) as *mut opaque_htc_handle), count, print, print_priv);
}

// source line 2964
unsafe extern "C" fn cds_get_cdp_vdev_stats(mut vdev_id: u8, mut vdev_stats: *mut cdp_vdev_stats) -> bool {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"cds_get_cdp_vdev_stats\0".as_ptr()) as *const u8));
    if (!(!(vdev_stats).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (cdp_host_get_vdev_stats(((soc) as *mut cdp_soc_t), vdev_id, vdev_stats, ((1 as i32)) != 0)) != 0 {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_dp_get_vdev_stats(mut vdev_id: u8, mut stats: *mut cds_vdev_dp_stats) -> bool {
    let mut vdev_stats: *mut cdp_vdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev_stats);
    let mut ret: bool = ((0 as i32)) != 0;
    vdev_stats = ((__qdf_mem_malloc((4616u64), ((b"cds_dp_get_vdev_stats\0".as_ptr()) as *const u8), (((2983 as i32)) as u32))) as *mut cdp_vdev_stats);
    if (!(!(vdev_stats).is_null())) {
        return ((0 as i32)) != 0;
    }
    if cds_get_cdp_vdev_stats(vdev_id, vdev_stats) {
        (*(stats)).tx_retries = ((*(vdev_stats)).tx).retries;
        (*(stats)).tx_retries_mpdu = ((*(vdev_stats)).tx).retries_mpdu;
        (*(stats)).tx_mpdu_success_with_retries = ((*(vdev_stats)).tx).mpdu_success_with_retries;
        ret = ((1 as i32)) != 0;
    }
    __qdf_mem_free(((vdev_stats) as *mut core::ffi::c_void));
    return ret;
}

// source line 3002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_smmu_mem_map_setup(mut osdev: *mut __qdf_device, mut ipa_present: bool) -> u32 {
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut ipa_smmu_enabled: bool = false;
    let mut wlan_smmu_enabled: bool = false;
    let mut attr: i32 = 0 as i32;
    let mut errno: i32 = 0 as i32;
    '__lbl_exit_with_success: {
        domain = ((pld_smmu_get_domain((*(osdev)).dev)) as *mut iommu_domain);
        if !(domain).is_null() {
            attr = (0 as i32);
            errno = qdf_iommu_domain_get_attr(domain, (((10 as i32)) as u32), (((((&raw mut (attr))) as *mut i32)) as *mut core::ffi::c_void));
            wlan_smmu_enabled = (((!((errno) != 0))) && ((!((attr) != 0))));
        } else {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: No SMMU mapping present\0".as_ptr()) as *const u8), ((b"cds_smmu_mem_map_setup\0".as_ptr()) as *const u8));
            wlan_smmu_enabled = ((0 as i32)) != 0;
        }
        if (!(wlan_smmu_enabled)) {
            (*(osdev)).smmu_s1_enabled = ((0 as i32)) != 0;
            break '__lbl_exit_with_success;
        }
        if (!(ipa_present)) {
            (*(osdev)).smmu_s1_enabled = ((1 as i32)) != 0;
            break '__lbl_exit_with_success;
        }
        ipa_smmu_enabled = qdf_get_ipa_smmu_enabled();
        (*(osdev)).smmu_s1_enabled = (((((ipa_smmu_enabled) as i32)) != 0) && ((((wlan_smmu_enabled) as i32)) != 0));
        if ((((ipa_smmu_enabled) as i32)) != (((wlan_smmu_enabled) as i32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SMMU mismatch; IPA:%s, WLAN:%s\0".as_ptr()) as *const u8), ((b"cds_smmu_mem_map_setup\0".as_ptr()) as *const u8), (if (((ipa_smmu_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), (if (((wlan_smmu_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
            return (((16 as i32)) as u32);
        }
    } // label: exit_with_success
    (*(osdev)).domain = domain;
    qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SMMU S1 %s\0".as_ptr()) as *const u8), ((b"cds_smmu_mem_map_setup\0".as_ptr()) as *const u8), (if ((((*(osdev)).smmu_s1_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    return (0 as u32);
    0 as u32
}

// source line 3104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_smmu_map_unmap(mut map: bool, mut num_buf: u32, mut buf_arr: *mut __qdf_shared_mem_info) -> i32 {
    return (0 as i32);
}

// source line 3132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_is_pm_fw_debug_enable() -> bool {
    let mut cds_ctx: *mut cds_context = ((cds_get_global_context()) as *mut cds_context);
    if ((((!(cds_ctx).is_null()) && (!((*(cds_ctx)).cds_cfg).is_null()))) && (((((*((*(cds_ctx)).cds_cfg)).is_pm_fw_debug_enable) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

