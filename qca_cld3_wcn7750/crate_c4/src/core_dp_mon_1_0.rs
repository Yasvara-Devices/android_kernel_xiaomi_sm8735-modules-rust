// ===========================================================================
// LAYER 1: Module Core Logic — dp_mon_1.0
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_mon_1.0.c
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
    pub static mut monitor_ops_1_0: dp_mon_ops = unsafe { { let mut __init: dp_mon_ops = core::mem::zeroed();
__init.mon_soc_cfg_init = Some(dp_mon_soc_cfg_init);
__init.mon_pdev_alloc = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
__init.mon_pdev_free = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
__init.mon_pdev_attach = Some(dp_mon_pdev_attach);
__init.mon_pdev_detach = Some(dp_mon_pdev_detach);
__init.mon_pdev_init = Some(dp_mon_pdev_init);
__init.mon_pdev_deinit = Some(dp_mon_pdev_deinit);
__init.mon_vdev_attach = Some(dp_mon_vdev_attach);
__init.mon_vdev_detach = Some(dp_mon_vdev_detach);
__init.mon_peer_attach = Some(dp_mon_peer_attach);
__init.mon_peer_detach = Some(dp_mon_peer_detach);
__init.mon_peer_get_peerstats_ctx = Some(dp_mon_peer_get_peerstats_ctx);
__init.mon_peer_reset_stats = Some(dp_mon_peer_reset_stats);
__init.mon_peer_get_stats = Some(dp_mon_peer_get_stats);
__init.mon_invalid_peer_update_pdev_stats = Some(dp_mon_invalid_peer_update_pdev_stats);
__init.mon_peer_get_stats_param = Some(dp_mon_peer_get_stats_param);
__init.mon_flush_rings = Some(dp_flush_monitor_rings);
__init.mon_service_rings = Some(dp_service_mon_rings);
__init.mon_rx_process = (Option::<unsafe extern "C" fn(*mut dp_soc, *mut dp_intr, u32, u32) -> u32>::None);
__init.mon_drop_packets_for_mac = Some(dp_mon_drop_packets_for_mac);
__init.mon_vdev_timer_init = Some(dp_mon_vdev_timer_init);
__init.mon_vdev_timer_start = Some(dp_mon_vdev_timer_start);
__init.mon_vdev_timer_stop = Some(dp_mon_vdev_timer_stop);
__init.mon_vdev_timer_deinit = Some(dp_mon_vdev_timer_deinit);
__init.mon_reap_timer_init = Some(dp_mon_reap_timer_init);
__init.mon_reap_timer_start = Some(dp_mon_reap_timer_start);
__init.mon_reap_timer_stop = Some(dp_mon_reap_timer_stop);
__init.mon_reap_timer_deinit = Some(dp_mon_reap_timer_deinit);
__init.mon_filter_setup_rx_mon_mode = Some(dp_mon_filter_setup_mon_mode_1_0);
__init.mon_filter_reset_rx_mon_mode = Some(dp_mon_filter_reset_mon_mode_1_0);
__init.rx_mon_filter_update = Some(dp_mon_filter_update_1_0);
__init.set_mon_mode_buf_rings_tx = (Option::<unsafe extern "C" fn(*mut dp_pdev, u16) -> u32>::None);
__init.rx_mon_desc_pool_init = Some(dp_rx_pdev_mon_desc_pool_init);
__init.rx_mon_desc_pool_deinit = Some(dp_rx_pdev_mon_desc_pool_deinit);
__init.rx_mon_desc_pool_alloc = Some(dp_rx_pdev_mon_desc_pool_alloc);
__init.rx_mon_desc_pool_free = Some(dp_rx_pdev_mon_desc_pool_free);
__init.rx_mon_buffers_alloc = Some(dp_rx_pdev_mon_buffers_alloc);
__init.rx_mon_buffers_free = Some(dp_rx_pdev_mon_buffers_free);
__init.tx_mon_desc_pool_init = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
__init.tx_mon_desc_pool_deinit = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
__init.tx_mon_desc_pool_alloc = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
__init.tx_mon_desc_pool_free = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
__init.tx_mon_filter_alloc = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
__init.mon_register_intr_ops = Some(dp_mon_register_intr_ops_1_0);
__init.mon_register_feature_ops = Some(dp_mon_register_feature_ops_1_0);
__init.mon_lite_mon_alloc = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
__init.mon_lite_mon_dealloc = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
__init.mon_lite_mon_vdev_delete = (Option::<unsafe extern "C" fn(*mut dp_pdev, *mut dp_vdev)>::None);
__init.mon_lite_mon_disable_rx = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
__init.mon_lite_mon_is_rx_adv_filter_enable = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> bool>::None);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dp_ops_mon_1_0: cdp_mon_ops = unsafe { { let mut __init: cdp_mon_ops = core::mem::zeroed();
__init.txrx_reset_monitor_mode = Some(dp_reset_monitor_mode);
__init.txrx_set_advance_monitor_filter = Some(dp_pdev_set_advance_monitor_filter);
__init.txrx_deliver_tx_mgmt = Some(dp_deliver_tx_mgmt);
__init.config_full_mon_mode = Some(dp_config_full_mon_mode);
__init.soc_config_full_mon_mode = Some(dp_soc_config_full_mon_mode);
__init.get_mon_pdev_rx_stats = Some(dp_pdev_get_rx_mon_stats);
__init.txrx_enable_mon_reap_timer = Some(dp_enable_mon_reap_timer);
__init.txrx_set_mon_pdev_params_rssi_dbm_conv = Some(dp_mon_pdev_params_rssi_dbm_conv);
__init.txrx_set_mu_sniffer = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u32) -> u32>::None);
__init } };
}
pub use __globals::monitor_ops_1_0;
pub use __globals::dp_ops_mon_1_0;

// source line 160
#[inline(always)]
unsafe extern "C" fn dp_config_full_mon_mode(mut soc_handle: *mut cdp_soc_t, mut val: u8) -> u32 {
    return (0 as u32);
}

// source line 167
#[inline(always)]
unsafe extern "C" fn dp_soc_config_full_mon_mode(mut cdp_pdev: *mut cdp_pdev, mut val: u8) -> u32 {
    return (0 as u32);
}

// source line 198
#[inline(always)]
unsafe extern "C" fn dp_monitor_vdev_active(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_flush_monitor_rings(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut lmac_id: u32 = 0 as u32;
    let mut hp: u32 = 0 as u32;
    let mut tp: u32 = 0 as u32;
    let mut budget: i32 = 0 as i32;
    let mut mon_dst_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mon_soc: *mut dp_mon_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_soc);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut mac_id: u8 = 0 as u8;
    '__lbl_flush_rings: {
        pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((0 as i32)) as isize));
        hal_soc = (*(soc)).hal_soc;
        mon_soc = (*(soc)).monitor_soc;
        mac_id = (0 as u8);
        if core::hint::unlikely(hif_target_recovery_in_progress((*(soc)).hif_handle)) {
            return;
        }
        if core::hint::unlikely((*(mon_soc)).full_mon_mode) {
            return;
        }
        if !((*(vdev)).monitor_vdev).is_null() {
            mac_id = (*((*(vdev)).monitor_vdev)).mac_id;
        }
        mon_mac = dp_get_mon_mac(pdev, mac_id);
        if dp_monitor_vdev_active(soc, vdev) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Skip mon filter reset, vdev: %u\0".as_ptr()) as *const u8), ((b"dp_flush_monitor_rings\0".as_ptr()) as *const u8), (((*(vdev)).vdev_id) as i32));
            break '__lbl_flush_rings;
        }
        qdf_spin_lock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock), ((b"dp_flush_monitor_rings\0".as_ptr()) as *const u8));
        dp_mon_filter_reset_mon_mode(pdev);
        if ((dp_mon_filter_update(pdev)) != ((0 as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: failed to reset monitor filters\0".as_ptr()) as *const u8), ((b"dp_flush_monitor_rings\0".as_ptr()) as *const u8));
        }
        qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
    } // label: flush_rings
    if core::hint::unlikely((((*(mon_mac)).mon_chan_band) >= ((((3 as i32)) as u32)))) {
        return;
    }
    lmac_id = (((*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((*(mon_mac)).mon_chan_band) as isize))) as u32);
    if core::hint::unlikely(((lmac_id) == (((((1 as i32)).wrapping_neg()) as u32)))) {
        return;
    }
    mon_dst_srng = dp_rxdma_get_mon_dst_ring(pdev, ((lmac_id) as u8));
    budget = wlan_cfg_get_dma_mon_stat_ring_size((*(pdev)).wlan_cfg_ctx);
    hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((mon_dst_srng) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Before flush: Mon DST ring %u HP %u TP %u\0".as_ptr()) as *const u8), ((b"dp_flush_monitor_rings\0".as_ptr()) as *const u8), lmac_id, hp, tp);
    dp_mon_drop_packets_for_mac(pdev, lmac_id, ((budget) as u32), ((1 as i32)) != 0);
    hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((mon_dst_srng) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: After flush: Mon DST ring %u HP %u TP %u\0".as_ptr()) as *const u8), ((b"dp_flush_monitor_rings\0".as_ptr()) as *const u8), lmac_id, hp, tp);
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_rings_deinit_1_0(mut pdev: *mut dp_pdev) {
    let mut mac_id: i32 = (0 as i32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
            let mut lmac_id: i32 = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
            dp_srng_deinit(soc, (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (17 as i32), (0 as i32));
            dp_srng_deinit(soc, (((((((&raw mut (*(soc)).sw2rxdma_link_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (27 as i32), (0 as i32));
            dp_mon_dest_rings_deinit(pdev, lmac_id);
        }
    }
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_rings_free_1_0(mut pdev: *mut dp_pdev) {
    let mut mac_id: i32 = (0 as i32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
            let mut lmac_id: i32 = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
            dp_srng_free(soc, (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng));
            dp_srng_free(soc, (((((((&raw mut (*(soc)).sw2rxdma_link_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng));
            dp_mon_dest_rings_free(pdev, lmac_id);
        }
    }
}

// source line 330
unsafe extern "C" fn dp_mon_sw2rxdma_link_ring_alloc(mut pdev: *mut dp_pdev, mut lmac_id: i32) -> u32 {
    return (0 as u32);
}

// source line 336
unsafe extern "C" fn dp_mon_sw2rxdma_link_ring_init(mut soc: *mut dp_soc, mut lmac_id: i32) -> u32 {
    return (0 as u32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_rings_init_1_0(mut pdev: *mut dp_pdev) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mac_id: i32 = 0 as i32;
    let mut lmac_id: i32 = 0 as i32;
    '__lbl_fail1: {
        soc = (*(pdev)).soc;
        mac_id = (0 as i32);
        {
            mac_id = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                if !(((mac_id) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
                lmac_id = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                if (dp_srng_init(soc, (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (17 as i32), mac_id, lmac_id)) != 0 {
                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_status_ring\0".as_ptr()) as *const u8), ((b"dp_mon_rings_init_1_0\0".as_ptr()) as *const u8), soc);
                    break '__lbl_fail1;
                }
                if (dp_mon_sw2rxdma_link_ring_init(soc, lmac_id)) != 0 {
                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forsw2rxdma_link_ring\0".as_ptr()) as *const u8), ((b"dp_mon_rings_init_1_0\0".as_ptr()) as *const u8), soc);
                    break '__lbl_fail1;
                }
                if (dp_mon_dest_rings_init(pdev, lmac_id)) != 0 {
                    break '__lbl_fail1;
                }
            }
        }
        return (0 as u32);
    } // label: fail1
    dp_mon_rings_deinit_1_0(pdev);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_rings_alloc_1_0(mut pdev: *mut dp_pdev) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mac_id: i32 = 0 as i32;
    let mut entries: i32 = 0 as i32;
    let mut pdev_cfg_ctx: *mut wlan_cfg_dp_pdev_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_pdev_ctxt);
    let mut lmac_id: i32 = 0 as i32;
    '__lbl_fail1: {
        soc = (*(pdev)).soc;
        mac_id = (0 as i32);
        pdev_cfg_ctx = (*(pdev)).wlan_cfg_ctx;
        {
            mac_id = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                if !(((mac_id) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
                lmac_id = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                entries = wlan_cfg_get_dma_mon_stat_ring_size(pdev_cfg_ctx);
                if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (17 as i32), ((entries) as u32), ((0 as i32)) != 0)) != 0 {
                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_status_ring\0".as_ptr()) as *const u8), ((b"dp_mon_rings_alloc_1_0\0".as_ptr()) as *const u8), soc);
                    break '__lbl_fail1;
                }
                if (dp_mon_sw2rxdma_link_ring_alloc(pdev, lmac_id)) != 0 {
                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forsw2rxdma_link_ring\0".as_ptr()) as *const u8), ((b"dp_mon_rings_alloc_1_0\0".as_ptr()) as *const u8), soc);
                    break '__lbl_fail1;
                }
                if (dp_mon_dest_rings_alloc(pdev, lmac_id)) != 0 {
                    break '__lbl_fail1;
                }
            }
        }
        return (0 as u32);
    } // label: fail1
    dp_mon_rings_free_1_0(pdev);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_set_monitor_mode_buf_rings(mut pdev: *mut dp_pdev) -> u32 {
    let mut mac_id: u32 = 0 as u32;
    let mut mac_for_pdev: u32 = 0 as u32;
    let mut mon_buf_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (!(wlan_cfg_is_delay_mon_replenish((*(soc)).wlan_cfg_ctx))) {
        dp_vdev_set_monitor_mode_rings(pdev, (0 as u8));
    } else {
        {
            mac_id = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                if !(((mac_id) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                mac_for_pdev = ((dp_get_lmac_id_for_pdev_id((*(pdev)).soc, mac_id, (((*(pdev)).pdev_id) as u32))) as u32);
                if (!(((*(soc)).features).dyn_resource_mgr_support)) {
                    dp_rx_pdev_mon_buf_buffers_alloc(pdev, mac_for_pdev, ((0 as i32)) != 0);
                }
                mon_buf_ring = (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))) as *mut dp_srng);
                if !((*(mon_buf_ring)).hal_srng).is_null() {
                    num_entries = (*(mon_buf_ring)).num_entries;
                    hal_set_low_threshold((*(mon_buf_ring)).hal_srng, ((num_entries) >> (((3 as i32)) as u32)));
                    htt_srng_setup((*((*(pdev)).soc)).htt_handle, (((*(pdev)).pdev_id) as i32), (*(mon_buf_ring)).hal_srng, (16 as i32));
                }
            }
        }
    }
    return (0 as u32);
}

// source line 469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_set_monitor_mode_rings(mut pdev: *mut dp_pdev, mut delayed_replenish: u8) -> u32 {
    let mut mac_id: u32 = 0 as u32;
    let mut mac_for_pdev: u32 = 0 as u32;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut status: u32 = 0 as u32;
    let mut mon_buf_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut target_type: u32 = 0 as u32;
    '__lbl_fail0: {
        '__lbl_pass: {
            soc = (*(pdev)).soc;
            status = (0 as u32);
            mon_pdev = (*(pdev)).monitor_pdev;
            target_type = hal_get_target_type((*(soc)).hal_soc);
            if ((*(mon_pdev)).pdev_mon_init) != 0 {
                return (0 as u32);
            }
            if ((target_type) == ((((36 as i32)) as u32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Mon SOC:%pK config, skip desc pool alloc\0".as_ptr()) as *const u8), ((b"dp_vdev_set_monitor_mode_rings\0".as_ptr()) as *const u8), soc);
                break '__lbl_pass;
            }
            {
                mac_id = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                    if !(((mac_id) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                    mac_for_pdev = ((dp_get_lmac_id_for_pdev_id((*(pdev)).soc, mac_id, (((*(pdev)).pdev_id) as u32))) as u32);
                    status = dp_rx_pdev_mon_buf_desc_pool_alloc(pdev, mac_for_pdev);
                    if (!((((0 as u32)) == (status)))) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: dp_rx_pdev_mon_buf_desc_pool_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_vdev_set_monitor_mode_rings\0".as_ptr()) as *const u8), ((b"dp_vdev_set_monitor_mode_rings\0".as_ptr()) as *const u8));
                        break '__lbl_fail0;
                    }
                    dp_rx_pdev_mon_buf_desc_pool_init(pdev, mac_for_pdev);
                    status = dp_rx_pdev_mon_buf_buffers_alloc(pdev, mac_for_pdev, (delayed_replenish) != 0);
                    mon_buf_ring = (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))) as *mut dp_srng);
                    if !((*(mon_buf_ring)).hal_srng).is_null() {
                        num_entries = (*(mon_buf_ring)).num_entries;
                        hal_set_low_threshold((*(mon_buf_ring)).hal_srng, ((num_entries) >> (((3 as i32)) as u32)));
                        htt_srng_setup((*((*(pdev)).soc)).htt_handle, (((*(pdev)).pdev_id) as i32), (*(mon_buf_ring)).hal_srng, (16 as i32));
                    }
                    status = dp_hw_link_desc_pool_banks_alloc(soc, mac_for_pdev);
                    if (!((((0 as u32)) == (status)))) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: dp_hw_link_desc_pool_banks_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_vdev_set_monitor_mode_rings\0".as_ptr()) as *const u8), ((b"dp_vdev_set_monitor_mode_rings\0".as_ptr()) as *const u8));
                        break '__lbl_fail0;
                    }
                    dp_link_desc_ring_replenish(soc, mac_for_pdev, ((1 as i32)) != 0);
                    htt_srng_setup((*(soc)).htt_handle, (((*(pdev)).pdev_id) as i32), ((*((((&raw mut (*(soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))).hal_srng, (19 as i32));
                    htt_srng_setup((*(soc)).htt_handle, (((*(pdev)).pdev_id) as i32), ((*((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))).hal_srng, (18 as i32));
                }
            }
        } // label: pass
        (*(mon_pdev)).pdev_mon_init = (((1 as i32)) as u8);
        return (0 as u32);
    } // label: fail0
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 557
unsafe extern "C" fn dp_mon_vdev_timer(mut arg: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut r#yield: u32 = 0 as u32;
    let mut work_done: u32 = 0 as u32;
    let mut total_work_done: u32 = 0 as u32;
    let mut budget: i32 = 0 as i32;
    let mut remaining_quota: u32 = 0 as u32;
    let mut start_time: u64 = 0 as u64;
    let mut lmac_id: u32 = 0 as u32;
    let mut lmac_iter: u32 = 0 as u32;
    let mut max_mac_rings: i32 = 0 as i32;
    let mut mon_soc: *mut dp_mon_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_soc);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    '__lbl_budget_done: {
        soc = ((arg) as *mut dp_soc);
        pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((0 as i32)) as isize));
        r#yield = (0 as u32);
        work_done = (0 as u32);
        total_work_done = (0 as u32);
        budget = (65535 as i32);
        remaining_quota = ((budget) as u32);
        lmac_id = ((((1 as i32)).wrapping_neg()) as u32);
        max_mac_rings = wlan_cfg_get_num_mac_rings((*(pdev)).wlan_cfg_ctx);
        mon_soc = (*(soc)).monitor_soc;
        if (!((qdf_atomic_read((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t))) != 0)) {
            return;
        }
        start_time = qdf_get_log_timestamp();
        dp_update_num_mac_rings_for_dbs(soc, (((&raw mut (max_mac_rings))) as *mut i32));
        '__kf_loop_1: while ((r#yield) == ((0 as u32))) {
            {
                lmac_iter = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = lmac_iter; let __nv = (__old).wrapping_add(1); lmac_iter = __nv; __old }; }
                    if !(((lmac_iter) < (((max_mac_rings) as u32)))) { break '__kf_loop_2; }
                    mon_mac = dp_get_mon_mac(pdev, ((lmac_iter) as u8));
                    if (((*(mon_mac)).mon_chan_band) != ((((3 as i32)) as u32))) {
                        lmac_id = (((*(mon_mac)).mac_id) as u32);
                    }
                    if ((lmac_iter) == (lmac_id)) {
                        work_done = dp_monitor_process(soc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr), lmac_iter, remaining_quota);
                    } else {
                        work_done = dp_monitor_drop_packets_for_mac(pdev, lmac_iter, remaining_quota);
                    }
                    if (work_done) != 0 {
                        { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                        if ((budget) <= ((0 as i32))) {
                            r#yield = (((2 as i32)) as u32);
                            break '__lbl_budget_done;
                        }
                        remaining_quota = ((budget) as u32);
                        { let __old = total_work_done; let __nv = __old.wrapping_add(work_done); total_work_done = __nv; __nv };
                    }
                }
            }
            r#yield = dp_should_timer_irq_yield(soc, total_work_done, start_time);
            total_work_done = (0 as u32);
        }
    } // label: budget_done
    if ((((r#yield) == ((((2 as i32)) as u32)))) || (((r#yield) == ((((3 as i32)) as u32))))) {
        qdf_timer_mod((((&raw mut (*(mon_soc)).mon_vdev_timer)) as *mut __qdf_timer_t), (1 as i32));
    } else {
        qdf_timer_mod((((&raw mut (*(mon_soc)).mon_vdev_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
}

// source line 627
unsafe extern "C" fn dp_mon_reap_timer_handler(mut arg: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = ((arg) as *mut dp_soc);
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    dp_service_mon_rings(soc, (((64 as i32)) as u32));
    qdf_timer_mod((((&raw mut (*(mon_soc)).mon_reap_timer)) as *mut __qdf_timer_t), (5 as i32));
}

// source line 637
unsafe extern "C" fn dp_mon_reap_timer_init(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    qdf_spinlock_create((((&raw mut (*(mon_soc)).reap_timer_lock)) as *mut qdf_spinlock), ((b"dp_mon_reap_timer_init\0".as_ptr()) as *const u8), (641 as i32));
    qdf_timer_init((((*(soc)).osdev) as *mut core::ffi::c_void), (((&raw mut (*(mon_soc)).mon_reap_timer)) as *mut __qdf_timer_t), Some(dp_mon_reap_timer_handler), ((soc) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    qdf_mem_zero((((((&raw mut (*(mon_soc)).mon_reap_src_bitmap)) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
    (*(mon_soc)).reap_timer_init = (((1 as i32)) as u8);
}

// source line 655
unsafe extern "C" fn dp_mon_reap_timer_deinit(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    if ((*(mon_soc)).reap_timer_init) != 0 {
        (*(mon_soc)).reap_timer_init = (0 as u8);
        qdf_timer_free((((&raw mut (*(mon_soc)).mon_reap_timer)) as *mut __qdf_timer_t));
        qdf_spinlock_destroy((((&raw mut (*(mon_soc)).reap_timer_lock)) as *mut qdf_spinlock));
    }
}

// source line 672
unsafe extern "C" fn dp_mon_is_irq_enabled(mut soc: *mut dp_soc) -> bool {
    let mut mon_status_srng: *mut core::ffi::c_void = ((((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset(((0 as i32)) as isize))).hal_srng) as *mut core::ffi::c_void);
    if (!(!(mon_status_srng).is_null())) {
        return ((0 as i32)) != 0;
    }
    return hal_srng_batch_threshold_irq_enabled(((mon_status_srng) as *mut hal_ring_handle));
}

// source line 696
unsafe extern "C" fn dp_mon_reap_timer_start(mut soc: *mut dp_soc, mut source: u32) -> bool {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    let mut do_start: bool = false;
    if (((!(((*(mon_soc)).reap_timer_init) != 0))) || ((((dp_mon_is_irq_enabled(soc)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(mon_soc)).reap_timer_lock)) as *mut qdf_spinlock), ((b"dp_mon_reap_timer_start\0".as_ptr()) as *const u8));
    do_start = __qdf_bitmap_empty((((&raw mut (*(mon_soc)).mon_reap_src_bitmap)) as *mut u64), (((3 as i32)) as u64));
    if ((source) == ((((4 as i32)) as u32))) {
        do_start = (!(do_start));
    } else {
        __qdf_set_bit(source, (((&raw mut (*(mon_soc)).mon_reap_src_bitmap)) as *mut u64));
    }
    qdf_spin_unlock_bh((((&raw mut (*(mon_soc)).reap_timer_lock)) as *mut qdf_spinlock));
    if do_start {
        qdf_timer_mod((((&raw mut (*(mon_soc)).mon_reap_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
    return do_start;
}

// source line 732
unsafe extern "C" fn dp_mon_reap_timer_stop(mut soc: *mut dp_soc, mut source: u32) -> bool {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    let mut do_stop: bool = false;
    if (((!(((*(mon_soc)).reap_timer_init) != 0))) || ((((dp_mon_is_irq_enabled(soc)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(mon_soc)).reap_timer_lock)) as *mut qdf_spinlock), ((b"dp_mon_reap_timer_stop\0".as_ptr()) as *const u8));
    if ((source) != ((((4 as i32)) as u32))) {
        __qdf_clear_bit(source, (((&raw mut (*(mon_soc)).mon_reap_src_bitmap)) as *mut u64));
    }
    do_stop = __qdf_bitmap_empty((((&raw mut (*(mon_soc)).mon_reap_src_bitmap)) as *mut u64), (((3 as i32)) as u64));
    if ((source) == ((((4 as i32)) as u32))) {
        do_stop = (!(do_stop));
    }
    qdf_spin_unlock_bh((((&raw mut (*(mon_soc)).reap_timer_lock)) as *mut qdf_spinlock));
    if do_stop {
        qdf_timer_sync_cancel((((&raw mut (*(mon_soc)).mon_reap_timer)) as *mut __qdf_timer_t));
    }
    return do_stop;
}

// source line 756
unsafe extern "C" fn dp_mon_vdev_timer_init(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    qdf_timer_init((((*(soc)).osdev) as *mut core::ffi::c_void), (((&raw mut (*(mon_soc)).mon_vdev_timer)) as *mut __qdf_timer_t), Some(dp_mon_vdev_timer), ((soc) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    { let __lp = ((&raw mut (*(mon_soc)).mon_vdev_timer_state)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
}

// source line 766
unsafe extern "C" fn dp_mon_vdev_timer_deinit(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    if ((((((*(mon_soc)).mon_vdev_timer_state) as i32)) & ((1 as i32)))) != 0 {
        qdf_timer_free((((&raw mut (*(mon_soc)).mon_vdev_timer)) as *mut __qdf_timer_t));
        (*(mon_soc)).mon_vdev_timer_state = (0 as u8);
    }
}

// source line 775
unsafe extern "C" fn dp_mon_vdev_timer_start(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    if ((((((*(mon_soc)).mon_vdev_timer_state) as i32)) & ((1 as i32)))) != 0 {
        qdf_timer_mod((((&raw mut (*(mon_soc)).mon_vdev_timer)) as *mut __qdf_timer_t), (5 as i32));
        { let __lp = ((&raw mut (*(mon_soc)).mon_vdev_timer_state)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    }
}

// source line 784
unsafe extern "C" fn dp_mon_vdev_timer_stop(mut soc: *mut dp_soc) -> bool {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    if ((((((*(mon_soc)).mon_vdev_timer_state) as i32)) & ((2 as i32)))) != 0 {
        qdf_timer_sync_cancel((((&raw mut (*(mon_soc)).mon_vdev_timer)) as *mut __qdf_timer_t));
        { let __lp = ((&raw mut (*(mon_soc)).mon_vdev_timer_state)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u8))); *__lp = __nv; __nv };
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 796
unsafe extern "C" fn dp_mon_neighbour_peer_add_ast(mut pdev: *mut dp_pdev, mut ta_peer: *mut dp_peer, mut mac_addr: *mut u8, mut nbuf: *mut sk_buff, mut flags: u32) {
    let mut neighbour_peer: *mut dp_neighbour_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_neighbour_peer);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (*(mon_pdev)).neighbour_peers_added {
        qdf_mem_copy(((mac_addr) as *mut core::ffi::c_void), (((qdf_nbuf_data(nbuf)).wrapping_offset(((6 as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_spin_lock_bh((((&raw mut (*(mon_pdev)).neighbour_peer_mutex)) as *mut qdf_spinlock), ((b"dp_mon_neighbour_peer_add_ast\0".as_ptr()) as *const u8));
        {
            neighbour_peer = (*((((&raw mut (*(mon_pdev)).neighbour_peers_list)) as *mut __anon_rec_5bc2d1b98ce3))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_neighbour_peer = ((*(neighbour_peer)).neighbour_peer_list_elem).tqe_next; neighbour_peer = __v; __v }; }
                if !(!(neighbour_peer).is_null()) { break '__kf_loop_1; }
                if (!((qdf_mem_cmp((((((&raw mut (*(neighbour_peer)).neighbour_peers_macaddr)) as *mut dp_align_mac_addr)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                    dp_peer_add_ast(soc, ta_peer, mac_addr, (((3 as i32)) as u32), flags);
                    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"sa valid and nac roamed to wds\0".as_ptr()) as *const u8));
                    break '__kf_loop_1;
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(mon_pdev)).neighbour_peer_mutex)) as *mut qdf_spinlock));
    }
}

// source line 836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_htt_srng_setup_1_0(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut mac_id: i32, mut mac_for_pdev: i32) -> u32 {
    let mut status: u32 = (0 as u32);
    status = dp_mon_htt_dest_srng_setup(soc, pdev, mac_id, mac_for_pdev);
    if ((status) != ((0 as u32))) {
        return status;
    }
    if (!(!(((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng).is_null())) {
        return (0 as u32);
    }
    status = ((htt_srng_setup((*(soc)).htt_handle, mac_for_pdev, ((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng, (17 as i32))) as u32);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt srng setup message for Rxdma mon status ring\0".as_ptr()) as *const u8), ((b"dp_mon_htt_srng_setup_1_0\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(!(((*((((&raw mut (*(soc)).sw2rxdma_link_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng).is_null())) {
        return (0 as u32);
    }
    status = ((htt_srng_setup((*(soc)).htt_handle, mac_for_pdev, ((*((((&raw mut (*(soc)).sw2rxdma_link_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng, (27 as i32))) as u32);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt srng setup message for sw2rxdma link ring\0".as_ptr()) as *const u8), ((b"dp_mon_htt_srng_setup_1_0\0".as_ptr()) as *const u8));
        return status;
    }
    return status;
}

// source line 929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_service_mon_rings(mut soc: *mut dp_soc, mut quota: u32) {
    let mut ring: i32 = (0 as i32);
    let mut work_done: i32 = 0 as i32;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    {
        ring = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ring; let __nv = (__old).wrapping_add(1); ring = __nv; __old }; }
            if !(((ring) < ((2 as i32)))) { break '__kf_loop_1; }
            pdev = dp_get_pdev_for_lmac_id(soc, ((ring) as u32));
            if (!(!(pdev).is_null())) {
                continue '__kf_loop_1;
            }
            work_done = ((dp_mon_process(soc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr), ((ring) as u32), quota)) as i32);
            __qdf_trace_noop((((133 as i32)) as u32), ((b"Reaped %d descs from Monitor rings\0".as_ptr()) as *const u8), work_done);
        }
    }
}

// source line 953
unsafe extern "C" fn dp_mon_peer_tx_init(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer) {
    if (!(!((*(peer)).monitor_peer).is_null())) {
        return;
    }
    dp_peer_tid_queue_init(peer);
    dp_peer_update_80211_hdr((*(peer)).vdev, peer);
}

// source line 969
unsafe extern "C" fn dp_mon_peer_tx_cleanup(mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
    if (!(!((*(peer)).monitor_peer).is_null())) {
        return;
    }
    dp_peer_tid_queue_cleanup(peer);
}

// source line 1123
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_process(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_id: u32, mut quota: u32) -> u32 {
    return quota;
}

// source line 1132
unsafe extern "C" fn dp_rx_mon_process_1_0(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_id: u32, mut quota: u32) -> u32 {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    if core::hint::unlikely((*(mon_soc)).full_mon_mode) {
        return dp_rx_mon_process(soc, int_ctx, mac_id, quota);
    }
    return dp_rx_mon_status_process(soc, int_ctx, mac_id, quota);
}

// source line 1154
#[inline(always)]
unsafe extern "C" fn dp_mon_ppdu_stats_handler_register(mut mon_soc: *mut dp_mon_soc) {
}

// source line 1159
unsafe extern "C" fn dp_mon_register_intr_ops_1_0(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    (*(mon_soc)).mon_rx_process = Some(dp_rx_mon_process_1_0);
    dp_mon_ppdu_stats_handler_register(mon_soc);
}

// source line 1373
unsafe extern "C" fn dp_mon_register_feature_ops_1_0(mut soc: *mut dp_soc) {
    let mut mon_ops: *mut dp_mon_ops = dp_mon_ops_get(soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_ops is NULL, feature ops registration failed\0".as_ptr()) as *const u8), ((b"dp_mon_register_feature_ops_1_0\0".as_ptr()) as *const u8));
        return;
    }
    (*(mon_ops)).mon_config_debug_sniffer = Some(dp_config_debug_sniffer);
    (*(mon_ops)).mon_peer_tx_init = Some(dp_mon_peer_tx_init);
    (*(mon_ops)).mon_peer_tx_cleanup = Some(dp_mon_peer_tx_cleanup);
    (*(mon_ops)).mon_htt_ppdu_stats_attach = Some(dp_htt_ppdu_stats_attach);
    (*(mon_ops)).mon_htt_ppdu_stats_detach = Some(dp_htt_ppdu_stats_detach);
    (*(mon_ops)).mon_print_pdev_rx_mon_stats = Some(dp_print_pdev_rx_mon_stats);
    (*(mon_ops)).mon_set_bsscolor = Some(dp_mon_set_bsscolor);
    (*(mon_ops)).mon_pdev_get_filter_ucast_data = Some(dp_pdev_get_filter_ucast_data);
    (*(mon_ops)).mon_pdev_get_filter_mcast_data = Some(dp_pdev_get_filter_mcast_data);
    (*(mon_ops)).mon_pdev_get_filter_non_data = Some(dp_pdev_get_filter_non_data);
    (*(mon_ops)).mon_neighbour_peer_add_ast = Some(dp_mon_neighbour_peer_add_ast);
    (*(mon_ops)).mon_peer_tid_peer_id_update = (Option::<unsafe extern "C" fn(*mut dp_peer, u16)>::None);
    (*(mon_ops)).mon_tx_capture_debugfs_init = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
    (*(mon_ops)).mon_tx_add_to_comp_queue = (Option::<unsafe extern "C" fn(*mut dp_soc, *mut dp_tx_desc_s, *mut hal_tx_completion_status, u16) -> u32>::None);
    (*(mon_ops)).mon_print_pdev_tx_capture_stats = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_config_enh_tx_capture = (Option::<unsafe extern "C" fn(*mut dp_pdev, u8, u8) -> u32>::None);
    (*(mon_ops)).mon_tx_peer_filter = (Option::<unsafe extern "C" fn(*mut dp_pdev, *mut dp_peer, u8, *mut u8) -> u32>::None);
    (*(mon_ops)).mon_filter_set_reset_mon_mac_filter = Some(dp_mon_set_reset_mon_mac_filter_1_0);
    (*(mon_ops)).mon_set_pktlog_wifi3 = Some(dp_set_pktlog_wifi3);
    (*(mon_ops)).mon_filter_setup_rx_pkt_log_full = Some(dp_mon_filter_setup_rx_pkt_log_full_1_0);
    (*(mon_ops)).mon_filter_reset_rx_pkt_log_full = Some(dp_mon_filter_reset_rx_pkt_log_full_1_0);
    (*(mon_ops)).mon_filter_setup_rx_pkt_log_lite = Some(dp_mon_filter_setup_rx_pkt_log_lite_1_0);
    (*(mon_ops)).mon_filter_reset_rx_pkt_log_lite = Some(dp_mon_filter_reset_rx_pkt_log_lite_1_0);
    (*(mon_ops)).mon_filter_setup_rx_pkt_log_cbf = Some(dp_mon_filter_setup_rx_pkt_log_cbf_1_0);
    (*(mon_ops)).mon_filter_reset_rx_pkt_log_cbf = Some(dp_mon_filter_reset_rx_pktlog_cbf_1_0);
    (*(mon_ops)).rx_packet_length_set = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_mon_enable = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_wmask_subscribe = (Option::<unsafe extern "C" fn(*mut dp_soc, *mut u32, i32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_pkt_tlv_offset = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_enable_mpdu_logging = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_enable_fpmo = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_config_packet_type_subtype = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter, u32)>::None);
    (*(mon_ops)).mon_neighbour_peers_detach = Some(dp_neighbour_peers_detach);
    (*(mon_ops)).mon_vdev_set_monitor_mode_buf_rings = Some(dp_vdev_set_monitor_mode_buf_rings);
    (*(mon_ops)).mon_vdev_set_monitor_mode_rings = Some(dp_vdev_set_monitor_mode_rings);
    (*(mon_ops)).mon_rx_print_advanced_stats = (Option::<unsafe extern "C" fn(*mut dp_soc, *mut dp_pdev)>::None);
    (*(mon_ops)).mon_mac_filter_set = Some(dp_mon_mac_filter_set);
    (*(mon_ops)).mon_config_mon_fcs_cap = Some(dp_rx_mon_config_fcs_cap);
}

// source line 1662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_ops_register_1_0(mut mon_soc: *mut dp_mon_soc) {
    (*(mon_soc)).mon_ops = (((&raw mut (monitor_ops_1_0))) as *mut dp_mon_ops);
    dp_mon_register_lpc_ops_1_0((*(mon_soc)).mon_ops);
}

// source line 1668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_cdp_ops_register_1_0(mut ops: *mut cdp_ops) {
    (*(ops)).mon_ops = (((&raw mut (dp_ops_mon_1_0))) as *mut cdp_mon_ops);
}

