// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_driver_ops
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_driver_ops.c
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
    pub static mut re_init_fail_cnt: u8 = 0 as u8;
    pub static mut probe_fail_cnt: u8 = 0 as u8;
    pub static mut is_recovery_cleanup_done: atomic_t = unsafe { core::mem::zeroed() };
    pub static mut g_fw_host_hang_event: [u8; 390] = [0 as u8; 390];
    #[unsafe(no_mangle)]
    pub static mut wlan_drv_ops: pld_driver_ops = unsafe { { let mut __init: pld_driver_ops = core::mem::zeroed();
__init.probe = Some(wlan_hdd_pld_probe);
__init.remove = Some(wlan_hdd_pld_remove);
__init.idle_shutdown = Some(wlan_hdd_pld_idle_shutdown);
__init.idle_restart = Some(wlan_hdd_pld_idle_restart);
__init.shutdown = Some(wlan_hdd_pld_shutdown);
__init.reinit = Some(wlan_hdd_pld_reinit);
__init.crash_shutdown = Some(wlan_hdd_pld_crash_shutdown);
__init.suspend = Some(wlan_hdd_pld_suspend);
__init.resume = Some(wlan_hdd_pld_resume);
__init.suspend_noirq = Some(wlan_hdd_pld_suspend_noirq);
__init.resume_noirq = Some(wlan_hdd_pld_resume_noirq);
__init.reset_resume = Some(wlan_hdd_pld_reset_resume);
__init.modem_status = Some(wlan_hdd_pld_notify_handler);
__init.uevent = Some(wlan_hdd_pld_uevent);
__init.collect_driver_dump = Some(wlan_hdd_pld_collect_driver_dump);
__init.runtime_suspend = Some(wlan_hdd_pld_runtime_suspend);
__init.runtime_resume = Some(wlan_hdd_pld_runtime_resume);
__init.set_curr_therm_cdev_state = Some(wlan_hdd_pld_set_thermal_mitigation);
__init } };
}
use __globals::re_init_fail_cnt;
use __globals::probe_fail_cnt;
use __globals::is_recovery_cleanup_done;
use __globals::g_fw_host_hang_event;
pub use __globals::wlan_drv_ops;

// source line 83
#[inline(always)]
unsafe extern "C" fn hdd_request_pm_qos(mut dev: *mut device, mut val: i32) {
    pld_request_pm_qos(dev, ((val) as u32));
}

// source line 88
#[inline(always)]
unsafe extern "C" fn hdd_remove_pm_qos(mut dev: *mut device) {
    pld_remove_pm_qos(dev);
}

// source line 99
unsafe extern "C" fn hdd_get_bandwidth_level(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_get_bandwidth_level\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if !(hdd_ctx).is_null() {
        ret = ucfg_dp_get_current_throughput_level((*(hdd_ctx)).psoc);
    }
    return ret;
}

// source line 121
unsafe extern "C" fn hdd_get_consistent_mem_unaligned(mut size: u64, mut paddr: *mut u64, mut ring_type: u32) -> *mut core::ffi::c_void {
    return ucfg_dp_prealloc_get_consistent_mem_unaligned(size, paddr, ring_type);
}

// source line 136
unsafe extern "C" fn hdd_put_consistent_mem_unaligned(mut vaddr: *mut core::ffi::c_void) {
    ucfg_dp_prealloc_put_consistent_mem_unaligned(vaddr);
}

// source line 152
unsafe extern "C" fn hdd_dp_prealloc_get_multi_pages(mut desc_type: u32, mut elem_size: u64, mut elem_num: u16, mut pages: *mut qdf_mem_multi_page_t, mut cacheable: bool) {
    ucfg_dp_prealloc_get_multi_pages(desc_type, elem_size, elem_num, pages, cacheable);
}

// source line 169
unsafe extern "C" fn hdd_dp_prealloc_put_multi_pages(mut desc_type: u32, mut pages: *mut qdf_mem_multi_page_t) {
    ucfg_dp_prealloc_put_multi_pages(desc_type, pages);
}

// source line 212
unsafe extern "C" fn hdd_is_driver_unloading(mut data: *mut core::ffi::c_void) -> bool {
    return cds_is_driver_unloading();
}

// source line 224
unsafe extern "C" fn hdd_is_load_or_unload_in_progress(mut data: *mut core::ffi::c_void) -> bool {
    return cds_is_load_or_unload_in_progress();
}

// source line 235
unsafe extern "C" fn hdd_is_recovery_in_progress(mut data: *mut core::ffi::c_void) -> bool {
    return cds_is_driver_recovering();
}

// source line 246
unsafe extern "C" fn hdd_is_target_ready(mut data: *mut core::ffi::c_void) -> bool {
    return cds_is_target_ready();
}

// source line 255
unsafe extern "C" fn hdd_send_driver_ready_to_user() {
    let mut nl_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut flags: i32 = cds_get_gfp_flags();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_send_driver_ready_to_user\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD Context is NULL\0".as_ptr()) as *const u8), ((b"hdd_send_driver_ready_to_user\0".as_ptr()) as *const u8));
        return;
    }
    nl_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (0 as i32), (54 as i32), ((flags) as u32));
    if (!(!(nl_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_send_driver_ready_to_user\0".as_ptr()) as *const u8));
        return;
    }
    cfg80211_vendor_event(nl_event, ((flags) as u32));
}

// source line 289
unsafe extern "C" fn hdd_wlan_ssr_shutdown_event() {
    let mut ssr_shutdown: host_event_wlan_ssr_shutdown = core::mem::zeroed::<host_event_wlan_ssr_shutdown>();
    qdf_mem_zero((((((&raw mut (ssr_shutdown))) as *mut host_event_wlan_ssr_shutdown)) as *mut core::ffi::c_void), (((4u64)) as u32));
    (ssr_shutdown).status = (((1 as i32)) as u32);
    {
        host_diag_event_report_payload((((2877 as i32)) as u16), (((4u64)) as u16), (((((&raw mut (ssr_shutdown))) as *mut host_event_wlan_ssr_shutdown)) as *mut core::ffi::c_void));
    }
}

// source line 309
unsafe extern "C" fn hdd_psoc_shutdown_notify(mut hdd_ctx: *mut hdd_context) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    cds_shutdown_notifier_call();
    cds_shutdown_notifier_purge();
    hdd_wlan_ssr_shutdown_event();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 329
unsafe extern "C" fn hdd_soc_recovery_cleanup() {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_soc_recovery_cleanup\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    hdd_psoc_idle_timer_stop(hdd_ctx);
    ucfg_dp_bus_bw_compute_timer_stop((*(hdd_ctx)).psoc);
    if (((*(hdd_ctx)).driver_status) == ((((2 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Driver modules are already closed\0".as_ptr()) as *const u8), ((b"hdd_soc_recovery_cleanup\0".as_ptr()) as *const u8));
        return;
    }
    hdd_psoc_shutdown_notify(hdd_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 359
unsafe extern "C" fn hdd_set_recovery_in_progress(mut data: *mut core::ffi::c_void, mut val: u8) {
    cds_set_recovery_in_progress(val);
    if (!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0)) {
        let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_set_recovery_in_progress\0".as_ptr()) as *const u8))) as *mut hdd_context);
        if (!(!(hdd_ctx).is_null())) {
            return;
        }
        wlan_cfg80211_cleanup_scan_queue((*(hdd_ctx)).pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
    }
}

// source line 384
unsafe extern "C" fn hdd_hif_init_driver_state_callbacks(mut data: *mut core::ffi::c_void, mut cbk: *mut hif_driver_state_callbacks) {
    (*(cbk)).context = data;
    (*(cbk)).set_recovery_in_progress = Some(hdd_set_recovery_in_progress);
    (*(cbk)).is_recovery_in_progress = Some(hdd_is_recovery_in_progress);
    (*(cbk)).is_load_unload_in_progress = Some(hdd_is_load_or_unload_in_progress);
    (*(cbk)).is_driver_unloading = Some(hdd_is_driver_unloading);
    (*(cbk)).is_target_ready = Some(hdd_is_target_ready);
    (*(cbk)).get_bandwidth_level = Some(hdd_get_bandwidth_level);
    (*(cbk)).prealloc_get_consistent_mem_unaligned = Some(hdd_get_consistent_mem_unaligned);
    (*(cbk)).prealloc_put_consistent_mem_unaligned = Some(hdd_put_consistent_mem_unaligned);
    (*(cbk)).prealloc_get_multi_pages = Some(hdd_dp_prealloc_get_multi_pages);
    (*(cbk)).prealloc_put_multi_pages = Some(hdd_dp_prealloc_put_multi_pages);
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_hif_init_phase(mut hif_ctx: *mut hif_opaque_softc, mut hal_init_phase: bool) {
    hif_srng_init_phase(hif_ctx, hal_init_phase);
}

// source line 431
unsafe extern "C" fn hdd_hif_set_attribute(mut hif_ctx: *mut hif_opaque_softc) {
}

// source line 442
unsafe extern "C" fn hdd_hif_register_shutdown_notifier(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    return cds_shutdown_notifier_register(Some(hif_shutdown_notifier_cb), ((hif_ctx) as *mut core::ffi::c_void));
}

// source line 473
unsafe extern "C" fn hdd_hif_set_ce_max_yield_time(mut hif_ctx: *mut hif_opaque_softc, mut bus_type: i32, mut ce_service_max_yield_time: u32) {
    hif_set_ce_service_max_yield_time(hif_ctx, ce_service_max_yield_time);
}

// source line 487
unsafe extern "C" fn hdd_init_cds_hif_context(mut hif: *mut core::ffi::c_void) -> i32 {
    let mut status: u32 = cds_set_context((((61 as i32)) as u32), hif);
    if (status) != 0 {
        return ((2 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 504
unsafe extern "C" fn hdd_deinit_cds_hif_context() {
    let mut status: u32 = cds_set_context((((61 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reset CDS HIF Context\0".as_ptr()) as *const u8), ((b"hdd_deinit_cds_hif_context\0".as_ptr()) as *const u8));
    }
}

// source line 522
unsafe extern "C" fn to_bus_type(mut bus_type: i32) -> i32 {
    match ((bus_type) as i128) {
        5 | 0 => '__kf_sw_1: {
            return (0 as i32);
        },
        4 | 1 => '__kf_sw_1: {
            return (2 as i32);
        },
        2 => '__kf_sw_1: {
            return (4 as i32);
        },
        3 => '__kf_sw_1: {
            return (5 as i32);
        },
        7 | 6 => '__kf_sw_1: {
            return (6 as i32);
        },
        _ => '__kf_sw_1: {
            return ((-1i128) as i32);
        },
    }
    0 as i32
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_hif_open(mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut bus_type: i32, mut reinit: bool) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut qdf_ctx: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut cbk: hif_driver_state_callbacks = core::mem::zeroed::<hif_driver_state_callbacks>();
    let mut mode: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_err_hif_close: {
        '__lbl_err_deinit_hif_context: {
            '__lbl_mark_target_not_ready: {
                ret = (0 as i32);
                qdf_ctx = ((__cds_get_context((((64 as i32)) as u32), ((b"hdd_hif_open\0".as_ptr()) as *const u8))) as *mut __qdf_device);
                mode = cds_get_conparam();
                hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_hif_open\0".as_ptr()) as *const u8))) as *mut hdd_context);
                if (!(!(hdd_ctx).is_null())) {
                    return ((14 as i32)).wrapping_neg();
                }
                hdd_hif_init_driver_state_callbacks(((dev) as *mut core::ffi::c_void), (((&raw mut (cbk))) as *mut hif_driver_state_callbacks));
                hif_ctx = hif_open(qdf_ctx, mode, bus_type, (((&raw mut (cbk))) as *mut hif_driver_state_callbacks), (*(hdd_ctx)).psoc);
                if (!(!(hif_ctx).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_open error\0".as_ptr()) as *const u8), ((b"hdd_hif_open\0".as_ptr()) as *const u8));
                    return ((12 as i32)).wrapping_neg();
                }
                ret = hdd_init_cds_hif_context(((hif_ctx) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set global HIF CDS Context err: %d\0".as_ptr()) as *const u8), ((b"hdd_hif_open\0".as_ptr()) as *const u8), ret);
                    break '__lbl_err_hif_close;
                }
                status = hdd_hif_register_shutdown_notifier(hif_ctx);
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Shutdown notifier register failed: %d\0".as_ptr()) as *const u8), ((b"hdd_hif_open\0".as_ptr()) as *const u8), status);
                    break '__lbl_err_deinit_hif_context;
                }
                hdd_hif_set_attribute(hif_ctx);
                status = hif_enable(hif_ctx, dev, bdev, bid, bus_type, (((if ((((reinit) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u32));
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_enable failed status: %d, reinit: %d\0".as_ptr()) as *const u8), ((b"hdd_hif_open\0".as_ptr()) as *const u8), status, ((reinit) as i32));
                    ret = qdf_status_to_os_return(status);
                    break '__lbl_err_deinit_hif_context;
                } else {
                    cds_set_target_ready((((1 as i32)) as u8));
                    ret = hdd_napi_create();
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"hdd_napi_create returned: %d\0".as_ptr()) as *const u8), ret);
                    if ((ret) == ((0 as i32))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"NAPI: no instances are created\0".as_ptr()) as *const u8));
                    } else {
                        if ((ret) < ((0 as i32))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAPI creation error, rc: 0x%x, reinit: %d\0".as_ptr()) as *const u8), ((b"hdd_hif_open\0".as_ptr()) as *const u8), ret, ((reinit) as i32));
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_mark_target_not_ready;
                        } else {
                            hdd_napi_event((((1 as i32)) as u32), (((ucfg_dp_get_napi_enabled((*(hdd_ctx)).psoc)) as usize) as *mut core::ffi::c_void));
                        }
                    }
                }
                hdd_hif_set_ce_max_yield_time(hif_ctx, bus_type, (*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_DP_CE_SERVICE_MAX_YIELD_TIME_internal);
                ucfg_pmo_psoc_set_hif_handle((*(hdd_ctx)).psoc, ((hif_ctx) as *mut core::ffi::c_void));
                ucfg_dp_set_hif_handle((*(hdd_ctx)).psoc, hif_ctx);
                hif_set_ce_service_max_rx_ind_flush(hif_ctx, (((*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_DP_CE_SERVICE_MAX_RX_IND_FLUSH_internal) as u8));
                return (0 as i32);
            } // label: mark_target_not_ready
            cds_set_target_ready((0 as u8));
        } // label: err_deinit_hif_context
        hdd_deinit_cds_hif_context();
    } // label: err_hif_close
    hif_close(hif_ctx);
    return ret;
    0 as i32
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_hif_close(mut hdd_ctx: *mut hdd_context, mut hif_ctx: *mut core::ffi::c_void) {
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx error\0".as_ptr()) as *const u8), ((b"hdd_hif_close\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(hif_ctx).is_null())) {
        return;
    }
    cds_set_target_ready((0 as u8));
    hif_disable(((hif_ctx) as *mut hif_opaque_softc), (((2 as i32)) as u32));
    hdd_napi_destroy((1 as i32));
    hdd_deinit_cds_hif_context();
    hif_close(((hif_ctx) as *mut hif_opaque_softc));
    ucfg_pmo_psoc_set_hif_handle((*(hdd_ctx)).psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 657
unsafe extern "C" fn hdd_init_qdf_ctx(mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bus_type: i32, mut bid: *const hif_bus_id) -> i32 {
    let mut qdf_dev: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"hdd_init_qdf_ctx\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(qdf_dev)).dev = dev;
    (*(qdf_dev)).drv_hdl = bdev;
    (*(qdf_dev)).bus_type = bus_type;
    (*(qdf_dev)).bid = bid;
    qdf_dma_invalid_buf_list_init();
    if ((cds_smmu_mem_map_setup(qdf_dev, ucfg_ipa_is_ready())) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cds_smmu_mem_map_setup() failed\0".as_ptr()) as *const u8), ((b"hdd_init_qdf_ctx\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_deinit_qdf_ctx(mut domain: u8) -> i32 {
    let mut qdf_dev: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"hdd_deinit_qdf_ctx\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_dma_invalid_buf_free((((*(qdf_dev)).dev) as *mut core::ffi::c_void), domain);
    return (0 as i32);
}

// source line 707
unsafe extern "C" fn check_for_probe_defer(mut ret: i32) -> i32 {
    return ret;
}

// source line 721
unsafe extern "C" fn hdd_abort_system_suspend(mut dev: *mut device) {
    qdf_pm_system_wakeup();
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_soc_idle_restart_lock(mut dev: *mut device) -> i32 {
    hdd_prevent_suspend((((23 as i32)) as u32));
    hdd_abort_system_suspend(dev);
    return (0 as i32);
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_soc_idle_restart_unlock() {
    hdd_allow_suspend((((23 as i32)) as u32));
}

// source line 745
unsafe extern "C" fn hdd_soc_load_lock(mut dev: *mut device) {
    hdd_prevent_suspend((0 as u32));
    hdd_request_pm_qos(dev, (1 as i32));
}

// source line 751
unsafe extern "C" fn hdd_soc_load_unlock(mut dev: *mut device) {
    hdd_remove_pm_qos(dev);
    hdd_allow_suspend((0 as u32));
}

// source line 765
unsafe extern "C" fn hdd_init_dma_mask(mut dev: *mut device, mut bus_type: i32) -> i32 {
    return hif_init_dma_mask(dev, bus_type);
}

// source line 777
unsafe extern "C" fn __hdd_soc_probe(mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut bus_type: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    '__lbl_unlock: {
        '__lbl_assert_fail_count: {
            '__lbl_dp_prealloc_fail: {
                '__lbl_hdd_context_destroy: {
                    '__lbl_wlan_exit: {
                        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: probing driver\0".as_ptr()) as *const u8), ((b"__hdd_soc_probe\0".as_ptr()) as *const u8));
                        hdd_soc_load_lock(dev);
                        cds_set_load_in_progress((((1 as i32)) as u8));
                        cds_set_driver_in_bad_state((0 as u8));
                        cds_set_recovery_in_progress((0 as u8));
                        errno = hdd_init_qdf_ctx(dev, bdev, bus_type, bid);
                        if (errno) != 0 {
                            break '__lbl_unlock;
                        }
                        errno = hdd_init_dma_mask(dev, bus_type);
                        if (errno) != 0 {
                            break '__lbl_unlock;
                        }
                        hdd_ctx = hdd_context_create(dev);
                        if __kforge_is_err(((hdd_ctx) as *const core::ffi::c_void)) {
                            errno = ((__kforge_ptr_err(((hdd_ctx) as *const core::ffi::c_void))) as i32);
                            break '__lbl_assert_fail_count;
                        }
                        status = ucfg_dp_prealloc_init((((*(hdd_ctx)).psoc) as *mut cdp_ctrl_objmgr_psoc));
                        if ((status) != ((0 as u32))) {
                            errno = qdf_status_to_os_return(status);
                            break '__lbl_dp_prealloc_fail;
                        }
                        errno = hdd_wlan_startup(hdd_ctx);
                        if (errno) != 0 {
                            break '__lbl_hdd_context_destroy;
                        }
                        status = hdd_psoc_create_vdevs(hdd_ctx);
                        if (((0 as u32)) != (status)) {
                            errno = qdf_status_to_os_return(status);
                            break '__lbl_wlan_exit;
                        }
                        probe_fail_cnt = (0 as u8);
                        cds_set_driver_loaded((((1 as i32)) as u8));
                        cds_set_load_in_progress((0 as u8));
                        hdd_thermal_mitigation_register(hdd_ctx, dev);
                        hdd_ddr_bw_mitigation_register(hdd_ctx, dev);
                        hdd_set_sar_init_index(hdd_ctx);
                        hdd_soc_load_unlock(dev);
                        wlan_hdd_wondertap_register_ops(dev);
                        return (0 as i32);
                    } // label: wlan_exit
                    hdd_wlan_exit(hdd_ctx);
                } // label: hdd_context_destroy
                ucfg_dp_prealloc_deinit();
            } // label: dp_prealloc_fail
            hdd_context_destroy(hdd_ctx);
        } // label: assert_fail_count
        { let __old = probe_fail_cnt; let __nv = (__old).wrapping_add(1); probe_fail_cnt = __nv; __old };
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: consecutive probe failures:%u\0".as_ptr()) as *const u8), ((b"__hdd_soc_probe\0".as_ptr()) as *const u8), ((probe_fail_cnt) as i32));
        {
            if (!(((((probe_fail_cnt) as i32)) < ((3 as i32))))) {
            }
        }
    } // label: unlock
    cds_set_load_in_progress((0 as u8));
    hdd_soc_load_unlock(dev);
    return check_for_probe_defer(errno);
    0 as i32
}

// source line 870
unsafe extern "C" fn hdd_soc_probe(mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut bus_type: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = 0 as i32;
    '__lbl_destroy_sync: {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: probing driver\0".as_ptr()) as *const u8), ((b"hdd_soc_probe\0".as_ptr()) as *const u8));
        errno = __osif_psoc_sync_create_and_trans((((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_soc_probe\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        osif_psoc_sync_register(dev, psoc_sync);
        errno = __hdd_soc_probe(dev, bdev, bid, bus_type);
        if (errno) != 0 {
            break '__lbl_destroy_sync;
        }
        osif_psoc_sync_trans_stop(psoc_sync);
        hdd_start_complete((0 as i32));
        return (0 as i32);
    } // label: destroy_sync
    hdd_start_complete(errno);
    osif_psoc_sync_unregister(dev);
    osif_psoc_sync_wait_for_ops(psoc_sync);
    osif_psoc_sync_trans_stop(psoc_sync);
    osif_psoc_sync_destroy(psoc_sync);
    return errno;
    0 as i32
}

// source line 906
unsafe extern "C" fn __hdd_soc_recovery_reinit(mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut bus_type: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_unlock: {
        '__lbl_assert_fail_count: {
            hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"__hdd_soc_recovery_reinit\0".as_ptr()) as *const u8))) as *mut hdd_context);
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: re-probing driver\0".as_ptr()) as *const u8), ((b"__hdd_soc_recovery_reinit\0".as_ptr()) as *const u8));
            if (!(!(hdd_ctx).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is null!\0".as_ptr()) as *const u8), ((b"__hdd_soc_recovery_reinit\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((1 as i32)) as u32));
            }
            hdd_soc_load_lock(dev);
            cds_set_driver_in_bad_state((0 as u8));
            errno = hdd_init_qdf_ctx(dev, bdev, bus_type, bid);
            if (errno) != 0 {
                break '__lbl_unlock;
            }
            errno = ((hdd_wlan_re_init()) as i32);
            if (errno) != 0 {
                { let __old = re_init_fail_cnt; let __nv = (__old).wrapping_add(1); re_init_fail_cnt = __nv; __old };
                break '__lbl_assert_fail_count;
            }
            re_init_fail_cnt = (0 as u8);
            if (!(qdf_is_fw_down())) {
                cds_set_recovery_in_progress((0 as u8));
                hdd_handle_cached_commands();
            }
            if (!(hdd_is_any_interface_open(hdd_ctx))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"restarting idle shutdown timer\0".as_ptr()) as *const u8));
                hdd_psoc_idle_timer_start(hdd_ctx);
            }
            hdd_soc_load_unlock(dev);
            hdd_send_driver_ready_to_user();
            return (0 as i32);
        } // label: assert_fail_count
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: consecutive reinit failures:%u\0".as_ptr()) as *const u8), ((b"__hdd_soc_recovery_reinit\0".as_ptr()) as *const u8), ((re_init_fail_cnt) as i32));
        {
            if (!(((((re_init_fail_cnt) as i32)) < ((3 as i32))))) {
            }
        }
    } // label: unlock
    cds_set_driver_in_bad_state((((1 as i32)) as u8));
    hdd_soc_load_unlock(dev);
    hdd_start_complete(errno);
    return check_for_probe_defer(errno);
    0 as i32
}

// source line 988
unsafe extern "C" fn hdd_soc_recovery_reinit(mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut bus_type: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = 0 as i32;
    if qdf_is_driver_unloading() {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: driver is unloading, avoid SSR\0".as_ptr()) as *const u8), ((b"hdd_soc_recovery_reinit\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    errno = osif_psoc_sync_trans_resume(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync));
    {
        if (!((!((errno) != 0)))) {
        }
    }
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_soc_recovery_reinit(dev, bdev, bid, bus_type);
    osif_psoc_sync_trans_stop(psoc_sync);
    hdd_start_complete((0 as i32));
    if (!((errno) != 0)) {
        wlan_hdd_wondertap_register_ops(dev);
    }
    return errno;
}

// source line 1020
unsafe extern "C" fn __hdd_soc_remove(mut dev: *mut device) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"__hdd_soc_remove\0".as_ptr()) as *const u8))) as *mut hdd_context);
    {
        if (!(!(hdd_ctx).is_null())) {
        }
    }
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    { {
}
_printk(((b"\x016%s: Removing driver v%s\n\0".as_ptr()) as *const u8), { let mut __mod: *mut module = (((&raw mut (__this_module))) as *mut module);
(if !(__mod).is_null() { (((&raw mut (*(__mod)).name)) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }) }, ((b"5.2.1.127I\0".as_ptr()) as *mut u8)) };
    wlan_hdd_wondertap_unregister_ops(dev, ((1 as i32)) != 0);
    qdf_rtpm_sync_resume();
    cds_set_driver_loaded((0 as u8));
    cds_set_unload_in_progress((((1 as i32)) as u8));
    if (!(hdd_wait_for_debugfs_threads_completion())) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Debugfs threads are still active attempting driver unload anyway\0".as_ptr()) as *const u8), ((b"__hdd_soc_remove\0".as_ptr()) as *const u8));
    }
    if ((hdd_get_conparam()) == ((((8 as i32)) as u32))) {
        hdd_wlan_stop_modules(hdd_ctx, ((0 as i32)) != 0);
        qdf_nbuf_deinit_replenish_timer();
    } else {
        hdd_thermal_mitigation_unregister(hdd_ctx, dev);
        hdd_ddr_bw_mitigation_unregister(hdd_ctx, dev);
        hdd_wlan_exit(hdd_ctx);
    }
    hdd_context_destroy(hdd_ctx);
    cds_set_driver_in_bad_state((0 as u8));
    cds_set_unload_in_progress((0 as u8));
    ucfg_dp_prealloc_deinit();
    { {
}
_printk(((b"\x016%s: Driver De-initialized\n\0".as_ptr()) as *const u8), { let mut __mod: *mut module = (((&raw mut (__this_module))) as *mut module);
(if !(__mod).is_null() { (((&raw mut (*(__mod)).name)) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }) }) };
}

// source line 1066
unsafe extern "C" fn hdd_soc_remove(mut dev: *mut device) {
    __hdd_soc_remove(dev);
}

// source line 1078
unsafe extern "C" fn hdd_send_hang_data(mut data: *mut u8, mut data_len: u64) {
    let mut reason: u32 = (0 as u32);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_send_hang_data\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    cds_get_recovery_reason((((&raw mut (reason))) as *mut u32));
    cds_reset_recovery_reason();
    wlan_hdd_send_hang_reason_event(hdd_ctx, reason, data, data_len);
}

// source line 1091
unsafe extern "C" fn __hdd_soc_recovery_shutdown() {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        if (!(cds_is_driver_recovering())) {
        }
    }
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"__hdd_soc_recovery_shutdown\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (is_recovery_cleanup_done))) as *mut atomic_t))) != 0)) {
        hdd_soc_recovery_cleanup();
    } else {
        qdf_atomic_set((((&raw mut (is_recovery_cleanup_done))) as *mut atomic_t), (0 as i32));
    }
    if (!(hdd_wait_for_debugfs_threads_completion())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Debugfs threads are still pending, attempting SSR anyway\0".as_ptr()) as *const u8), ((b"__hdd_soc_recovery_shutdown\0".as_ptr()) as *const u8));
    }
    hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"__hdd_soc_recovery_shutdown\0".as_ptr()) as *const u8));
    if (!(!(hif_ctx).is_null())) {
        return;
    }
    hif_mask_interrupt_call(((hif_ctx) as *mut hif_opaque_softc));
    if (!(((cds_get_conparam()) == ((((8 as i32)) as u32))))) {
        hif_disable_isr(((hif_ctx) as *mut hif_opaque_softc));
        hdd_wlan_shutdown();
    }
}

// source line 1142
unsafe extern "C" fn hdd_soc_recovery_shutdown(mut dev: *mut device) {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = 0 as i32;
    if qdf_is_driver_unloading() {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: driver is unloading, avoid SSR\0".as_ptr()) as *const u8), ((b"hdd_soc_recovery_shutdown\0".as_ptr()) as *const u8));
        return;
    }
    errno = __osif_psoc_sync_trans_start_wait(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_soc_recovery_shutdown\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return;
    }
    ucfg_dp_wait_complete_tasks();
    osif_psoc_sync_wait_for_ops(psoc_sync);
    __hdd_soc_recovery_shutdown();
}

// source line 1173
unsafe extern "C" fn wlan_hdd_crash_shutdown() {
    let mut ret: u32 = 0 as u32;
    let mut wma_handle: *mut core::ffi::c_void = __cds_get_context((((54 as i32)) as u32), ((b"wlan_hdd_crash_shutdown\0".as_ptr()) as *const u8));
    if (!(!(wma_handle).is_null())) {
        return;
    }
    ret = wma_crash_inject(wma_handle, (((1 as i32)) as u32), (0 as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send crash inject:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_crash_shutdown\0".as_ptr()) as *const u8), ret);
        return;
    }
    hif_crash_shutdown(((__cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_crash_shutdown\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc));
}

// source line 1210
unsafe extern "C" fn wlan_hdd_notify_handler(mut state: i32) {
    if (!(((cds_get_conparam()) == ((((8 as i32)) as u32))))) {
        let mut ret: i32 = hdd_wlan_notify_modem_power_state(state);
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to send notify\0".as_ptr()) as *const u8), ((b"wlan_hdd_notify_handler\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1221
unsafe extern "C" fn hdd_to_pmo_interface_pause(mut hdd_pause: u32, mut pmo_pause: *mut u32) -> i32 {
    match ((hdd_pause) as i128) {
        0 => '__kf_sw_1: {
            (*(pmo_pause)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(pmo_pause)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(pmo_pause)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid interface pause: %d\0".as_ptr()) as *const u8), ((b"hdd_to_pmo_interface_pause\0".as_ptr()) as *const u8), hdd_pause);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1242
unsafe extern "C" fn hdd_to_pmo_resume_trigger(mut hdd_trigger: u32, mut pmo_trigger: *mut u32) -> i32 {
    match ((hdd_trigger) as i128) {
        0 => '__kf_sw_1: {
            (*(pmo_trigger)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(pmo_trigger)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(pmo_trigger)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid resume trigger: %d\0".as_ptr()) as *const u8), ((b"hdd_to_pmo_resume_trigger\0".as_ptr()) as *const u8), hdd_trigger);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1264
unsafe extern "C" fn hdd_to_pmo_wow_enable_params(mut in_params: *mut wow_enable_params, mut out_params: *mut pmo_wow_enable_params) -> i32 {
    let mut err: i32 = 0 as i32;
    (*(out_params)).is_unit_test = (*(in_params)).is_unit_test;
    err = hdd_to_pmo_interface_pause((*(in_params)).interface_pause, (((&raw mut (*(out_params)).interface_pause)) as *mut u32));
    if (err) != 0 {
        return err;
    }
    err = hdd_to_pmo_resume_trigger((*(in_params)).resume_trigger, (((&raw mut (*(out_params)).resume_trigger)) as *mut u32));
    if (err) != 0 {
        return err;
    }
    return (0 as i32);
}

// source line 1287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_hdd_trigger_cds_recovery(mut reason: u32, mut func: *const u8, mut line: u32) {
    __cds_trigger_recovery(reason, func, line);
}

// source line 1308
unsafe extern "C" fn __wlan_hdd_bus_suspend(mut wow_params: wow_enable_params, mut r#type: u32) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pmo_params: pmo_wow_enable_params = core::mem::zeroed::<pmo_wow_enable_params>();
    let mut pending: i32 = 0 as i32;
    let mut param: bbm_params = core::mem::zeroed::<bbm_params>();
    '__lbl_resume_dp: {
        '__lbl_late_hif_resume: {
            '__lbl_resume_pmo: {
                '__lbl_resume_hif: {
                    '__lbl_resume_txrx: {
                        param = { let mut __init: bbm_params = core::mem::zeroed();
__init.policy = (0 as u32);
__init };
                        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: starting bus suspend\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8));
                        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8))) as *mut hdd_context);
                        if (!(!(hdd_ctx).is_null())) {
                            return ((19 as i32)).wrapping_neg();
                        }
                        err = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8));
                        if (((0 as i32)) != (err)) {
                            if (pld_is_low_power_mode((*(hdd_ctx)).parent_dev)) != 0 {
                                __qdf_trace_noop((((51 as i32)) as u32), ((b"low power mode (Deep Sleep/Hibernate)\0".as_ptr()) as *const u8));
                            } else {
                                return err;
                            }
                        }
                        if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver Module closed; skipping suspend\0".as_ptr()) as *const u8));
                            return (0 as i32);
                        }
                        hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8));
                        if (!(!(hif_ctx).is_null())) {
                            return ((22 as i32)).wrapping_neg();
                        }
                        err = hdd_to_pmo_wow_enable_params((((&raw mut (wow_params))) as *mut wow_enable_params), (((&raw mut (pmo_params))) as *mut pmo_wow_enable_params));
                        if (err) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WoW enable parameters: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), err);
                            return err;
                        }
                        dp_soc = __cds_get_context((((71 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8));
                        err = qdf_status_to_os_return(ucfg_dp_bus_suspend(((dp_soc) as *mut cdp_soc_t), (0 as u8)));
                        if (err) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed cdp bus suspend: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), err);
                            return err;
                        }
                        if ucfg_ipa_is_tx_pending((*(hdd_ctx)).pdev) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed due to pending IPA TX comps\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8));
                            err = ((16 as i32)).wrapping_neg();
                            break '__lbl_resume_dp;
                        }
                        err = hif_bus_early_suspend(((hif_ctx) as *mut hif_opaque_softc));
                        if (err) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed hif bus early suspend\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8));
                            break '__lbl_resume_dp;
                        }
                        status = ucfg_pmo_psoc_bus_suspend_req((*(hdd_ctx)).psoc, r#type, (((&raw mut (pmo_params))) as *mut pmo_wow_enable_params));
                        err = qdf_status_to_os_return(status);
                        if (err) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed pmo bus suspend: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), status);
                            break '__lbl_late_hif_resume;
                        }
                        hif_system_pm_set_state_suspended(((hif_ctx) as *mut hif_opaque_softc));
                        err = hif_bus_suspend(((hif_ctx) as *mut hif_opaque_softc));
                        if (err) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed hif bus suspend: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), err);
                            break '__lbl_resume_pmo;
                        }
                        status = ucfg_pmo_core_txrx_suspend((*(hdd_ctx)).psoc);
                        err = qdf_status_to_os_return(status);
                        if (err) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to suspend TXRX: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), err);
                            break '__lbl_resume_hif;
                        }
                        pending = cdp_rx_get_pending(((__cds_get_context((((71 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
                        if (pending) != 0 {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"Prevent suspend, RX frame pending %d\0".as_ptr()) as *const u8), pending);
                            err = ((16 as i32)).wrapping_neg();
                            break '__lbl_resume_txrx;
                        }
                        if (hif_try_prevent_ep_vote_access(((hif_ctx) as *mut hif_opaque_softc))) != 0 {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"Prevent suspend, ep work pending\0".as_ptr()) as *const u8));
                            err = ((16 as i32)).wrapping_neg();
                            break '__lbl_resume_txrx;
                        }
                        (param).policy = (((3 as i32)) as u32);
                        ((param).policy_info).flag = (((1 as i32)) as u32);
                        ucfg_dp_bbm_apply_independent_policy((*(hdd_ctx)).psoc, (((&raw mut (param))) as *mut bbm_params));
                        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: bus suspend succeeded\0".as_ptr()) as *const u8), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8));
                        return (0 as i32);
                    } // label: resume_txrx
                    status = ucfg_pmo_core_txrx_resume((*(hdd_ctx)).psoc);
                    if (((0 as u32)) != (status)) {
                        __wlan_hdd_trigger_cds_recovery((((9 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), (((1422 as i32)) as u32));
                        return qdf_status_to_os_return(status);
                    }
                } // label: resume_hif
                status = ((hif_bus_resume(((hif_ctx) as *mut hif_opaque_softc))) as u32);
                if (((0 as u32)) != (status)) {
                    __wlan_hdd_trigger_cds_recovery((((9 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), (((1429 as i32)) as u32));
                    return qdf_status_to_os_return(status);
                }
            } // label: resume_pmo
            status = ucfg_pmo_psoc_bus_resume_req((*(hdd_ctx)).psoc, r#type);
            if (((0 as u32)) != (status)) {
                __wlan_hdd_trigger_cds_recovery((((9 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), (((1437 as i32)) as u32));
                return qdf_status_to_os_return(status);
            }
        } // label: late_hif_resume
        status = ((hif_bus_late_resume(((hif_ctx) as *mut hif_opaque_softc))) as u32);
        if (((0 as u32)) != (status)) {
            __wlan_hdd_trigger_cds_recovery((((9 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), (((1444 as i32)) as u32));
            return qdf_status_to_os_return(status);
        }
    } // label: resume_dp
    status = ucfg_dp_bus_resume(((dp_soc) as *mut cdp_soc_t), (0 as u8));
    if (((0 as u32)) != (status)) {
        __wlan_hdd_trigger_cds_recovery((((9 as i32)) as u32), ((b"__wlan_hdd_bus_suspend\0".as_ptr()) as *const u8), (((1451 as i32)) as u32));
        return qdf_status_to_os_return(status);
    }
    hif_system_pm_set_state_on(((hif_ctx) as *mut hif_opaque_softc));
    return err;
    0 as i32
}

// source line 1458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_bus_suspend() -> i32 {
    let mut default_params: wow_enable_params = { let mut __init: wow_enable_params = core::mem::zeroed();
__init.is_unit_test = ((0 as i32)) != 0;
__init };
    return __wlan_hdd_bus_suspend(default_params, (0 as u32));
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_bus_suspend_noirq() -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut errno: i32 = 0 as i32;
    let mut pending_events: u32 = 0 as u32;
    '__lbl_done: {
        '__lbl_resume_hif_noirq: {
            hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_bus_suspend_noirq\0".as_ptr()) as *const u8))) as *mut hdd_context);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"start bus_suspend_noirq\0".as_ptr()) as *const u8));
            if (!(!(hdd_ctx).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver module closed; skip bus-noirq suspend\0".as_ptr()) as *const u8));
                return (0 as i32);
            }
            errno = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_bus_suspend_noirq\0".as_ptr()) as *const u8));
            if (errno) != 0 {
                return errno;
            }
            hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_bus_suspend_noirq\0".as_ptr()) as *const u8));
            if (!(!(hif_ctx).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            errno = hif_bus_suspend_noirq(((hif_ctx) as *mut hif_opaque_softc));
            if (errno) != 0 {
                break '__lbl_done;
            }
            errno = ucfg_pmo_psoc_is_target_wake_up_received((*(hdd_ctx)).psoc);
            if ((errno) == (((11 as i32)).wrapping_neg())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Firmware attempting wakeup, try again\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_suspend_noirq\0".as_ptr()) as *const u8));
                wlan_hdd_inc_suspend_stats(hdd_ctx, (((4 as i32)) as u32));
            }
            if (errno) != 0 {
                break '__lbl_resume_hif_noirq;
            }
            pending_events = wma_critical_events_in_flight();
            if (pending_events) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %d critical event(s) in flight; try again\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_suspend_noirq\0".as_ptr()) as *const u8), pending_events);
                errno = ((11 as i32)).wrapping_neg();
                break '__lbl_resume_hif_noirq;
            }
            { let __lp = ((&raw mut ((*(hdd_ctx)).suspend_resume_stats).suspends)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            __qdf_trace_noop((((51 as i32)) as u32), ((b"bus_suspend_noirq done\0".as_ptr()) as *const u8));
            return (0 as i32);
        } // label: resume_hif_noirq
        {
            if (!((!((hif_bus_resume_noirq(((hif_ctx) as *mut hif_opaque_softc))) != 0)))) {
            }
        }
    } // label: done
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: suspend_noirq failed, status: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_suspend_noirq\0".as_ptr()) as *const u8), errno);
    return errno;
    0 as i32
}

// source line 1558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_bus_resume(mut r#type: u32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut param: bbm_params = core::mem::zeroed::<bbm_params>();
    '__lbl_out: {
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8))) as *mut hdd_context);
        param = { let mut __init: bbm_params = core::mem::zeroed();
__init.policy = (0 as u32);
__init };
        if cds_is_driver_recovering() {
            return (0 as i32);
        }
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: starting bus resume\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
        if (!(!(hdd_ctx).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver Module closed; return success\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
        if (status) != 0 {
            return status;
        }
        hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
        if (!(!(hif_ctx).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        (param).policy = (((3 as i32)) as u32);
        ((param).policy_info).flag = (0 as u32);
        ucfg_dp_bbm_apply_independent_policy((*(hdd_ctx)).psoc, (((&raw mut (param))) as *mut bbm_params));
        status = hif_bus_resume(((hif_ctx) as *mut hif_opaque_softc));
        if (status) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed hif bus resume\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        hif_system_pm_set_state_resuming(((hif_ctx) as *mut hif_opaque_softc));
        qdf_status = ucfg_pmo_psoc_bus_resume_req((*(hdd_ctx)).psoc, r#type);
        status = qdf_status_to_os_return(qdf_status);
        if (status) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed pmo bus resume\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        qdf_status = ucfg_pmo_core_txrx_resume((*(hdd_ctx)).psoc);
        status = qdf_status_to_os_return(qdf_status);
        if (status) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to resume TXRX\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        hif_system_pm_set_state_on(((hif_ctx) as *mut hif_opaque_softc));
        status = hif_bus_late_resume(((hif_ctx) as *mut hif_opaque_softc));
        if (status) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed hif bus late resume\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        dp_soc = __cds_get_context((((71 as i32)) as u32), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
        qdf_status = ucfg_dp_bus_resume(((dp_soc) as *mut cdp_soc_t), (0 as u8));
        status = qdf_status_to_os_return(qdf_status);
        if (status) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed cdp bus resume\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: bus resume succeeded\0".as_ptr()) as *const u8), ((b"wlan_hdd_bus_resume\0".as_ptr()) as *const u8));
        return (0 as i32);
    } // label: out
    hif_system_pm_set_state_suspended(((hif_ctx) as *mut hif_opaque_softc));
    if (((((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0))) || ((((cds_is_fw_down()) as i32)) != 0)) {
        return (0 as i32);
    }
    if ((status) != (((110 as i32)).wrapping_neg())) {
        {
        }
    }
    return status;
    0 as i32
}

// source line 1660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_bus_resume_noirq() -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_bus_resume_noirq\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"starting bus_resume_noirq\0".as_ptr()) as *const u8));
    if cds_is_driver_recovering() {
        return (0 as i32);
    }
    if (!(!(hdd_ctx).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver Module closed return success\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_bus_resume_noirq\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return status;
    }
    hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_bus_resume_noirq\0".as_ptr()) as *const u8));
    if (!(!(hif_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = ((ucfg_pmo_psoc_clear_target_wake_up((*(hdd_ctx)).psoc)) as u32);
    {
        if (!((!((qdf_status) != 0)))) {
        }
    }
    status = hif_bus_resume_noirq(((hif_ctx) as *mut hif_opaque_softc));
    {
        if (!((!((status) != 0)))) {
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"bus_resume_noirq done\0".as_ptr()) as *const u8));
    return status;
}

// source line 1708
unsafe extern "C" fn wlan_hdd_bus_reset_resume() -> i32 {
    let mut scn: *mut hif_opaque_softc = ((__cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_bus_reset_resume\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if (!(!(scn).is_null())) {
        return ((14 as i32)).wrapping_neg();
    }
    return hif_bus_reset_resume(scn);
}

// source line 1724
unsafe extern "C" fn hdd_pld_runtime_suspend_cb() -> i32 {
    let mut qdf_dev: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"hdd_pld_runtime_suspend_cb\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return pld_auto_suspend((*(qdf_dev)).dev);
}

// source line 1744
unsafe extern "C" fn wlan_hdd_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut delta: u64 = 0 as u64;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Starting runtime suspend\0".as_ptr()) as *const u8));
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_runtime_suspend\0".as_ptr()) as *const u8))) as *mut hdd_context);
    err = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_runtime_suspend\0".as_ptr()) as *const u8));
    if (err) != 0 {
        return err;
    }
    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver module closed skipping runtime suspend\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(hdd_is_runtime_pm_enabled(hdd_ctx))) {
        return (0 as i32);
    }
    if ((ucfg_scan_get_pdev_status((*(hdd_ctx)).pdev)) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Scan in progress, ignore runtime suspend\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    if ucfg_ipa_is_tx_pending((*(hdd_ctx)).pdev) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"IPA TX comps pending, ignore rtpm suspend\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    if (((((((*((*(hdd_ctx)).config)).runtime_pm) as i32)) == ((2 as i32)))) && ((((wlan_hdd_is_cpu_pm_qos_in_progress(hdd_ctx)) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"PM QoS Latency constraint, ignore runtime suspend\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    status = ucfg_pmo_psoc_bus_runtime_suspend((*(hdd_ctx)).psoc, Some(hdd_pld_runtime_suspend_cb));
    err = qdf_status_to_os_return(status);
    (*(hdd_ctx)).runtime_suspend_done_time_stamp = qdf_get_log_timestamp_usecs();
    delta = (((*(hdd_ctx)).runtime_suspend_done_time_stamp).wrapping_sub((*(hdd_ctx)).runtime_resume_start_time_stamp));
    if (((*(hdd_ctx)).runtime_suspend_done_time_stamp) > ((*(hdd_ctx)).runtime_resume_start_time_stamp)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Runtime suspend done result: %d total cxpc up time %lu microseconds\0".as_ptr()) as *const u8), err, delta);
    }
    if ((status) == ((0 as u32))) {
        ucfg_dp_bus_bw_compute_timer_stop((*(hdd_ctx)).psoc);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Runtime suspend done result: %d\0".as_ptr()) as *const u8), err);
    return err;
}

// source line 1810
unsafe extern "C" fn hdd_pld_runtime_resume_cb() -> i32 {
    let mut qdf_dev: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"hdd_pld_runtime_resume_cb\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return pld_auto_resume((*(qdf_dev)).dev);
}

// source line 1829
unsafe extern "C" fn wlan_hdd_runtime_resume(mut dev: *mut device) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut delta: u64 = 0 as u64;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Starting runtime resume\0".as_ptr()) as *const u8));
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_runtime_resume\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return (0 as i32);
    }
    if cds_is_driver_recovering() {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Recovery in progress, state:0x%x\0".as_ptr()) as *const u8), cds_get_driver_state());
        return (0 as i32);
    }
    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver module closed skipping runtime resume\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(hdd_is_runtime_pm_enabled(hdd_ctx))) {
        return (0 as i32);
    }
    (*(hdd_ctx)).runtime_resume_start_time_stamp = qdf_get_log_timestamp_usecs();
    delta = (((*(hdd_ctx)).runtime_resume_start_time_stamp).wrapping_sub((*(hdd_ctx)).runtime_suspend_done_time_stamp));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Starting runtime resume total cxpc down time %lu microseconds\0".as_ptr()) as *const u8), delta);
    status = ucfg_pmo_psoc_bus_runtime_resume((*(hdd_ctx)).psoc, Some(hdd_pld_runtime_resume_cb));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PMO Runtime resume failed: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_runtime_resume\0".as_ptr()) as *const u8), status);
    } else {
        if (policy_mgr_get_connection_count((*(hdd_ctx)).psoc)) != 0 {
            ucfg_dp_bus_bw_compute_timer_try_start((*(hdd_ctx)).psoc);
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Runtime resume done\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1893
unsafe extern "C" fn wlan_hdd_pld_probe(mut dev: *mut device, mut pld_bus_type: i32, mut bdev: *mut core::ffi::c_void, mut id: *mut core::ffi::c_void) -> i32 {
    let mut bus_type: i32 = to_bus_type(pld_bus_type);
    if ((bus_type) == (((-1i128) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bus type %d->%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_pld_probe\0".as_ptr()) as *const u8), pld_bus_type, bus_type);
        return ((22 as i32)).wrapping_neg();
    }
    qdf_ssr_driver_dump_register_region(((b"hang_event_data\0".as_ptr()) as *mut u8), (((((&raw mut (g_fw_host_hang_event))) as *mut u8)) as *mut core::ffi::c_void), (390u64));
    return hdd_soc_probe(dev, bdev, ((id) as *const hif_bus_id), bus_type);
}

// source line 1918
unsafe extern "C" fn wlan_hdd_pld_remove(mut dev: *mut device, mut bus_type: i32) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_soc_remove(dev);
    qdf_ssr_driver_dump_unregister_region(((b"hang_event_data\0".as_ptr()) as *mut u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1928
unsafe extern "C" fn hdd_soc_idle_shutdown_lock(mut dev: *mut device) {
    hdd_prevent_suspend((((24 as i32)) as u32));
    hdd_abort_system_suspend(dev);
}

// source line 1935
unsafe extern "C" fn hdd_soc_idle_shutdown_unlock() {
    hdd_allow_suspend((((24 as i32)) as u32));
}

// source line 1948
unsafe extern "C" fn wlan_hdd_pld_idle_shutdown(mut dev: *mut device, mut bus_type: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    hdd_soc_idle_shutdown_lock(dev);
    ret = hdd_psoc_idle_shutdown(dev);
    hdd_soc_idle_shutdown_unlock();
    return ret;
}

// source line 1969
unsafe extern "C" fn wlan_hdd_pld_idle_restart(mut dev: *mut device, mut bus_type: i32) -> i32 {
    return hdd_psoc_idle_restart(dev);
}

// source line 1982
unsafe extern "C" fn wlan_hdd_pld_shutdown(mut dev: *mut device, mut bus_type: i32) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_soc_recovery_shutdown(dev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2001
unsafe extern "C" fn wlan_hdd_pld_reinit(mut dev: *mut device, mut pld_bus_type: i32, mut bdev: *mut core::ffi::c_void, mut id: *mut core::ffi::c_void) -> i32 {
    let mut bus_type: i32 = to_bus_type(pld_bus_type);
    if ((bus_type) == (((-1i128) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bus type %d->%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_pld_reinit\0".as_ptr()) as *const u8), pld_bus_type, bus_type);
        return ((22 as i32)).wrapping_neg();
    }
    return hdd_soc_recovery_reinit(dev, bdev, ((id) as *const hif_bus_id), bus_type);
}

// source line 2023
unsafe extern "C" fn wlan_hdd_pld_crash_shutdown(mut dev: *mut device, mut bus_type: i32) {
    wlan_hdd_crash_shutdown();
}

// source line 2037
unsafe extern "C" fn wlan_hdd_pld_suspend(mut dev: *mut device, mut bus_type: i32, mut state: pm_message) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_pld_suspend\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_pld_suspend\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (errno)) {
        if (pld_is_low_power_mode((*(hdd_ctx)).parent_dev)) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"low power mode (Deep Sleep/Hibernate)\0".as_ptr()) as *const u8));
        } else {
            return errno;
        }
    }
    hdd_psoc_idle_timer_stop(hdd_ctx);
    errno = __osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_pld_suspend\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_bus_suspend();
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_pld_suspend\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2084
unsafe extern "C" fn wlan_hdd_pld_resume(mut dev: *mut device, mut bus_type: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_pld_resume\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_bus_resume((0 as u32));
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_pld_resume\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2114
unsafe extern "C" fn wlan_hdd_pld_suspend_noirq(mut dev: *mut device, mut bus_type: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_pld_suspend_noirq\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_bus_suspend_noirq();
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_pld_suspend_noirq\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2144
unsafe extern "C" fn wlan_hdd_pld_resume_noirq(mut dev: *mut device, mut bus_type: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_pld_resume_noirq\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_bus_resume_noirq();
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_pld_resume_noirq\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2168
unsafe extern "C" fn wlan_hdd_pld_reset_resume(mut dev: *mut device, mut bus_type: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_pld_reset_resume\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_bus_reset_resume();
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_pld_reset_resume\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2193
unsafe extern "C" fn wlan_hdd_pld_notify_handler(mut dev: *mut device, mut bus_type: i32, mut state: i32) {
    wlan_hdd_notify_handler(state);
}

// source line 2208
unsafe extern "C" fn wlan_hdd_pld_uevent(mut dev: *mut device, mut event_data: *mut pld_uevent_data) {
    let mut hang_evt_data: qdf_notifer_data = core::mem::zeroed::<qdf_notifer_data>();
    let mut hif_ctx: *mut core::ffi::c_void = __cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_pld_uevent\0".as_ptr()) as *const u8));
    let mut reason: u32 = (0 as u32);
    let mut bus_type: u8 = ((pld_get_bus_type(dev)) as u8);
    match (((*(event_data)).uevent) as i128) {
        5 => '__kf_sw_1: {
            qdf_set_smmu_fault_state(((1 as i32)) != 0);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Received smmu fault indication\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Received firmware down indication\0".as_ptr()) as *const u8));
            hdd_dump_log_buffer((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>::None));
            cds_set_target_ready((0 as u8));
            cds_set_recovery_in_progress((((1 as i32)) as u8));
            hdd_init_start_completion();
            qdf_complete_wait_events();
            if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((((bus_type) as i32)) == ((0 as i32))))) {
                break '__kf_sw_1;
            }
            hdd_soc_recovery_cleanup();
            qdf_atomic_set((((&raw mut (is_recovery_cleanup_done))) as *mut atomic_t), (1 as i32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Received firmware hang event\0".as_ptr()) as *const u8), ((b"wlan_hdd_pld_uevent\0".as_ptr()) as *const u8));
            cds_get_recovery_reason((((&raw mut (reason))) as *mut u32));
            if ((((reason) == ((0 as u32)))) && (!(hif_ctx).is_null())) {
                hif_display_ctrl_traffic_pipes_state(((hif_ctx) as *mut hif_opaque_softc));
                hif_display_latest_desc_hist(((hif_ctx) as *mut hif_opaque_softc));
            }
            qdf_mem_zero((((((&raw mut (g_fw_host_hang_event))) as *mut [u8; 390])) as *mut core::ffi::c_void), (((390 as i32)) as u32));
            (hang_evt_data).hang_data = (((&raw mut (g_fw_host_hang_event))) as *mut u8);
            (hang_evt_data).offset = (0 as u32);
            qdf_hang_event_notifier_call(((reason) as u64), (((((&raw mut (hang_evt_data))) as *mut qdf_notifer_data)) as *mut core::ffi::c_void));
            (hang_evt_data).offset = (((195 as i32)) as u32);
            if ((((((*(event_data)).hang_data).hang_event_data_len) as i32)) >= ((195 as i32))) {
                ((*(event_data)).hang_data).hang_event_data_len = (((195 as i32)) as u16);
            }
            if (((*(event_data)).hang_data).hang_event_data_len) != 0 {
                qdf_mem_copy(((((hang_evt_data).hang_data).wrapping_offset(((hang_evt_data).offset) as isize)) as *mut core::ffi::c_void), ((((*(event_data)).hang_data).hang_event_data) as *const core::ffi::c_void), ((((*(event_data)).hang_data).hang_event_data_len) as u32));
            }
            hdd_send_hang_data((hang_evt_data).hang_data, (((390 as i32)) as u64));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Bus event received\0".as_ptr()) as *const u8));
            if ((core::ptr::read_unaligned(((&raw mut (*((pld_uevent_data::__fld_ptr_bus_data(((event_data) as *mut pld_uevent_data))) as *mut __anon_rec_8995b9cba513)).etype)) as *const u32)) == ((0 as u32))) {
                host_log_device_status((((8 as i32)) as u16));
            }
            if ((core::ptr::read_unaligned(((&raw mut (*((pld_uevent_data::__fld_ptr_bus_data(((event_data) as *mut pld_uevent_data))) as *mut __anon_rec_8995b9cba513)).etype)) as *const u32)) == ((((1 as i32)) as u32))) {
                cds_set_driver_state((((512 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Received uevent %d\0".as_ptr()) as *const u8), (*(event_data)).uevent);
            break '__kf_sw_1;
        },
    }
}

// source line 2302
unsafe extern "C" fn wlan_hdd_pld_collect_driver_dump(mut dev: *mut device, mut bus_type: i32, mut input_array: *mut cnss_ssr_driver_dump_entry, mut num_entries_loaded: *mut u64) -> i32 {
    let mut status: u32 = qdf_ssr_driver_dump_retrieve_regions(input_array, num_entries_loaded);
    return qdf_status_to_os_return(status);
}

// source line 2323
unsafe extern "C" fn wlan_hdd_pld_runtime_suspend(mut dev: *mut device, mut bus_type: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = 0 as i32;
    '__lbl_out: {
        errno = __osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_pld_runtime_suspend\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            break '__lbl_out;
        }
        errno = wlan_hdd_runtime_suspend(dev);
        __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_pld_runtime_suspend\0".as_ptr()) as *const u8));
    } // label: out
    if (((((errno) != 0) && (((errno) != (((11 as i32)).wrapping_neg()))))) && (((errno) != (((16 as i32)).wrapping_neg())))) {
        errno = ((11 as i32)).wrapping_neg();
    }
    return errno;
    0 as i32
}

// source line 2355
unsafe extern "C" fn wlan_hdd_pld_runtime_resume(mut dev: *mut device, mut bus_type: i32) -> i32 {
    return wlan_hdd_runtime_resume(dev);
}

// source line 2391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_register_driver() -> i32 {
    return pld_register_driver((((&raw mut (wlan_drv_ops))) as *mut pld_driver_ops));
}

// source line 2396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_unregister_driver() {
    pld_unregister_driver();
}

