// ===========================================================================
// LAYER 1: Module Core Logic — wma_features
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_features.c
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
    pub static mut is_wakeup_event_console_logs_enabled: bool = ((0 as i32)) != 0;
    pub static mut sar_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)> = None;
    pub static mut sar_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}
use __globals::is_wakeup_event_console_logs_enabled;
use __globals::sar_callback;
use __globals::sar_context;

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_wakeup_logs_to_console(mut value: bool) {
    is_wakeup_event_console_logs_enabled = value;
}

// source line 117
#[inline(always)]
unsafe extern "C" fn qdf_wma_wow_wakeup_stats_event(mut wma: *mut t_wma_handle) {
    let mut status: u32 = 0 as u32;
    let mut stats: wake_lock_stats = { let mut __init: wake_lock_stats = core::mem::zeroed();
__init.ucast_wake_up_count = (0 as u32);
__init };
    let mut wow_stats: host_event_wlan_powersave_wow_stats = core::mem::zeroed::<host_event_wlan_powersave_wow_stats>();
    status = ucfg_mc_cp_stats_get_psoc_wake_lock_stats((*(wma)).psoc, (((&raw mut (stats))) as *mut wake_lock_stats));
    if (((0 as u32)) != (status)) {
        return;
    }
    qdf_mem_zero((((((&raw mut (wow_stats))) as *mut host_event_wlan_powersave_wow_stats)) as *mut core::ffi::c_void), (((76u64)) as u32));
    (wow_stats).wow_bcast_wake_up_count = (stats).bcast_wake_up_count;
    (wow_stats).wow_ipv4_mcast_wake_up_count = (stats).ipv4_mcast_wake_up_count;
    (wow_stats).wow_ipv6_mcast_wake_up_count = (stats).ipv6_mcast_wake_up_count;
    (wow_stats).wow_ipv6_mcast_ra_stats = (stats).ipv6_mcast_ra_stats;
    (wow_stats).wow_ipv6_mcast_ns_stats = (stats).ipv6_mcast_ns_stats;
    (wow_stats).wow_ipv6_mcast_na_stats = (stats).ipv6_mcast_na_stats;
    (wow_stats).wow_pno_match_wake_up_count = (stats).pno_match_wake_up_count;
    (wow_stats).wow_pno_complete_wake_up_count = (stats).pno_complete_wake_up_count;
    (wow_stats).wow_gscan_wake_up_count = (stats).gscan_wake_up_count;
    (wow_stats).wow_low_rssi_wake_up_count = (stats).low_rssi_wake_up_count;
    (wow_stats).wow_rssi_breach_wake_up_count = (stats).rssi_breach_wake_up_count;
    (wow_stats).wow_icmpv4_count = (stats).icmpv4_count;
    (wow_stats).wow_icmpv6_count = (stats).icmpv6_count;
    (wow_stats).wow_oem_response_wake_up_count = (stats).oem_response_wake_up_count;
    {
        host_diag_event_report_payload((((2867 as i32)) as u16), (((76u64)) as u16), (((((&raw mut (wow_stats))) as *mut host_event_wlan_powersave_wow_stats)) as *mut core::ffi::c_void));
    }
}

// source line 178
#[inline(always)]
unsafe extern "C" fn wma_wake_reason_auto_shutdown() -> i32 {
    return (0 as i32);
}

// source line 185
unsafe extern "C" fn wma_wake_reason_nlod(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> i32 {
    let mut nlo_event: wmi_nlo_event = { let mut __init: wmi_nlo_event = core::mem::zeroed();
__init.vdev_id = ((vdev_id) as u32);
__init };
    let mut param: WMI_NLO_MATCH_EVENTID_param_tlvs = { let mut __init: WMI_NLO_MATCH_EVENTID_param_tlvs = core::mem::zeroed();
__init.fixed_param = (((&raw mut (nlo_event))) as *mut wmi_nlo_event);
__init };
    return target_if_nlo_match_event_handler(((wma) as *mut core::ffi::c_void), (((((&raw mut (param))) as *mut WMI_NLO_MATCH_EVENTID_param_tlvs)) as *mut u8), (((16u64)) as u32));
}

// source line 209
unsafe extern "C" fn wma_nan_rsp_handler_callback(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    return target_if_nan_rsp_handler(handle, event, len);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_snr(mut psnr_req: *mut sAniGetSnrReq) -> u32 {
    let mut psnr_req_bkp: *mut sAniGetSnrReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniGetSnrReq);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_snr\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((5 as i32)) as u32);
    }
    intr = (((((*(wma_handle)).interfaces).wrapping_offset(((*(psnr_req)).sessionId) as isize))) as *mut wma_txrx_node);
    if !((*(intr)).psnr_req).is_null() {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: previous snr request is pending\0".as_ptr()) as *const u8), ((b"wma_get_snr\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    psnr_req_bkp = ((__qdf_mem_malloc((32u64), ((b"wma_get_snr\0".as_ptr()) as *const u8), (((245 as i32)) as u32))) as *mut sAniGetSnrReq);
    if (!(!(psnr_req_bkp).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((psnr_req_bkp) as *mut core::ffi::c_void), (((32u64)) as u32));
    (*(psnr_req_bkp)).pDevContext = (*(psnr_req)).pDevContext;
    (*(psnr_req_bkp)).snrCallback = (*(psnr_req)).snrCallback;
    (*(intr)).psnr_req = ((psnr_req_bkp) as *mut core::ffi::c_void);
    if (wmi_unified_snr_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (*(psnr_req)).sessionId)) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send host stats request to fw\0".as_ptr()) as *const u8), ((b"wma_get_snr\0".as_ptr()) as *const u8));
        __qdf_mem_free(((psnr_req_bkp) as *mut core::ffi::c_void));
        (*(intr)).psnr_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_rx_retry_cnt(mut mac: *mut mac_context, mut vdev_id: u8, mut mac_addr: *mut u8) {
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        peer_stats = ((__qdf_mem_malloc((4032u64), ((b"wma_get_rx_retry_cnt\0".as_ptr()) as *const u8), (((271 as i32)) as u32))) as *mut cdp_peer_stats);
        if (!(!(peer_stats).is_null())) {
            return;
        }
        status = cdp_host_get_peer_stats(((__cds_get_context((((71 as i32)) as u32), ((b"wma_get_rx_retry_cnt\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), vdev_id, mac_addr, peer_stats);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get peer stats\0".as_ptr()) as *const u8), ((b"wma_get_rx_retry_cnt\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        (*(mac)).rx_retry_cnt = ((*(peer_stats)).rx).rx_retries;
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Rx retry count %d, Peer %pM\0".as_ptr()) as *const u8), (*(mac)).rx_retry_cnt, mac_addr);
    } // label: exit
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_link_status_req(mut wma: *mut t_wma_handle, mut pGetLinkStatus: *mut sAniGetLinkStatus) {
    let mut cmd: link_status_params = core::mem::zeroed::<link_status_params>();
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    '__lbl_end: {
        cmd = { let mut __init: link_status_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        iface = (((((*(wma)).interfaces).wrapping_offset(((*(pGetLinkStatus)).sessionId) as isize))) as *mut wma_txrx_node);
        if !((*(iface)).plink_status_req).is_null() {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: previous link status request is pending,deleting the new request\0".as_ptr()) as *const u8), ((b"wma_process_link_status_req\0".as_ptr()) as *const u8));
            __qdf_mem_free(((pGetLinkStatus) as *mut core::ffi::c_void));
            return;
        }
        (*(iface)).plink_status_req = ((pGetLinkStatus) as *mut core::ffi::c_void);
        (cmd).vdev_id = (*(pGetLinkStatus)).sessionId;
        if (wmi_unified_link_status_req_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (cmd))) as *mut link_status_params))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI link  status request to fw\0".as_ptr()) as *const u8), ((b"wma_process_link_status_req\0".as_ptr()) as *const u8));
            (*(iface)).plink_status_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            break '__lbl_end;
        }
        return;
    } // label: end
    wma_post_link_status(pGetLinkStatus, (0 as u8));
}

// source line 329
#[inline(always)]
unsafe extern "C" fn wma_vdev_tsf_set_mac_id_tsf_id(mut ptsf: *mut stsf, mut mac_id: u32, mut mac_id_valid: u32, mut tsf_id: u32, mut tsf_id_valid: u32) {
    (*(ptsf)).mac_id = mac_id;
    (*(ptsf)).mac_id_valid = mac_id_valid;
    (*(ptsf)).tsf_id = tsf_id;
    (*(ptsf)).tsf_id_valid = tsf_id_valid;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"mac_id %d mac_id_valid %d tsf_id %d tsf_id_valid %d\0".as_ptr()) as *const u8), (*(ptsf)).mac_id, (*(ptsf)).mac_id_valid, (*(ptsf)).tsf_id, (*(ptsf)).tsf_id_valid);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_tsf_handler(mut handle: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut tsf_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut param_buf: *mut WMI_VDEV_TSF_REPORT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_TSF_REPORT_EVENTID_param_tlvs);
    let mut tsf_event: *mut wmi_vdev_tsf_report_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_tsf_report_event_fixed_param);
    let mut ptsf: *mut stsf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stsf);
    if (!(!(data).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"wma_vdev_tsf_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ptsf = ((__qdf_mem_malloc((44u64), ((b"wma_vdev_tsf_handler\0".as_ptr()) as *const u8), (((370 as i32)) as u32))) as *mut stsf);
    if (!(!(ptsf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    param_buf = ((data) as *mut WMI_VDEV_TSF_REPORT_EVENTID_param_tlvs);
    tsf_event = (*(param_buf)).fixed_param;
    (*(ptsf)).vdev_id = (*(tsf_event)).vdev_id;
    (*(ptsf)).tsf_low = (*(tsf_event)).tsf_low;
    (*(ptsf)).tsf_high = (*(tsf_event)).tsf_high;
    (*(ptsf)).soc_timer_low = (*(tsf_event)).qtimer_low;
    (*(ptsf)).soc_timer_high = (*(tsf_event)).qtimer_high;
    (*(ptsf)).global_tsf_low = (*(tsf_event)).wlan_global_tsf_low;
    (*(ptsf)).global_tsf_high = (*(tsf_event)).wlan_global_tsf_high;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"receive WMI_VDEV_TSF_REPORT_EVENTID on %d, tsf: %d %d\0".as_ptr()) as *const u8), (*(ptsf)).vdev_id, (*(ptsf)).tsf_low, (*(ptsf)).tsf_high);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"g_tsf: %d %d; soc_timer: %d %d\0".as_ptr()) as *const u8), (*(ptsf)).global_tsf_low, (*(ptsf)).global_tsf_high, (*(ptsf)).soc_timer_low, (*(ptsf)).soc_timer_high);
    wma_vdev_tsf_set_mac_id_tsf_id(ptsf, (*(tsf_event)).mac_id, (*(tsf_event)).mac_id_valid, (*(tsf_event)).tsf_id, (*(tsf_event)).tsf_id_valid);
    (tsf_msg).r#type = (((5245 as i32)) as u16);
    (tsf_msg).bodyptr = ((ptsf) as *mut core::ffi::c_void);
    (tsf_msg).bodyval = (0 as u32);
    if (((0 as u32)) != (scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (tsf_msg))) as *mut scheduler_msg), (402 as i32), ((b"wma_vdev_tsf_handler\0".as_ptr()) as *const u8)))) {
        __qdf_mem_free(((ptsf) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_capture_tsf(mut wma_handle: *mut t_wma_handle, mut vdev_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param);
    let mut len: i32 = (((20u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_capture_tsf\0".as_ptr()) as *const u8), (((428 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param);
    (*(cmd)).vdev_id = vdev_id;
    (*(cmd)).tsf_action = (((4 as i32)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %u, tsf_cmd: %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).tsf_action);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (25821200 as u32);
    status = wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((20498 as i32)) as u32), ((b"wma_capture_tsf\0".as_ptr()) as *const u8), (((443 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_reset_tsf_gpio(mut wma_handle: *mut t_wma_handle, mut vdev_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param);
    let mut len: i32 = (((20u64)) as i32);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_reset_tsf_gpio\0".as_ptr()) as *const u8), (((465 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param);
    (*(cmd)).vdev_id = vdev_id;
    (*(cmd)).tsf_action = (((2 as i32)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %u, TSF_TSTAMP_CAPTURE_RESET\0".as_ptr()) as *const u8), (*(cmd)).vdev_id);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (25821200 as u32);
    status = wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((20498 as i32)) as u32), ((b"wma_reset_tsf_gpio\0".as_ptr()) as *const u8), (((482 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tsf_gpio_pin(mut handle: *mut core::ffi::c_void, mut pin: u32) -> u32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut pdev_param: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_set_tsf_gpio_pin\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_set_tsf_gpio_pin\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"set tsf gpio pin: %d\0".as_ptr()) as *const u8), pin);
    (pdev_param).param_id = (((61 as i32)) as u32);
    (pdev_param).param_value = pin;
    ret = ((wmi_unified_pdev_param_send(wmi_handle, (((&raw mut (pdev_param))) as *mut pdev_params), (0 as u8))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set tsf gpio pin (status=%d)\0".as_ptr()) as *const u8), ((b"wma_set_tsf_gpio_pin\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tsf_auto_report(mut handle: *mut core::ffi::c_void, mut vdev_id: u32, mut param_id: u32, mut ena: bool) -> u32 {
    let mut cmd: *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param);
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut len: i32 = (((20u64)) as i32);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if ((((param_id) != ((((11 as i32)) as u32)))) && (((param_id) != ((((12 as i32)) as u32))))) {
        return (((16 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_set_tsf_auto_report\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"wma_set_tsf_auto_report\0".as_ptr()) as *const u8), (((544 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_vdev_tsf_tstamp_action_cmd_fixed_param);
    (*(cmd)).vdev_id = vdev_id;
    (*(cmd)).tsf_action = (((if (((ena) as i32)) != 0 { (5 as i32) } else { (6 as i32) })) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %u tsf_action %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).tsf_action);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (25821200 as u32);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20498 as i32)) as u32), ((b"wma_set_tsf_auto_report\0".as_ptr()) as *const u8), (((563 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_wisa_params(mut wma_handle: *mut t_wma_handle, mut wisa: *mut sir_wisa_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_vdev_wisa_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_wisa_cmd_fixed_param);
    let mut len: i32 = (((12u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_set_wisa_params\0".as_ptr()) as *const u8), (((587 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_wisa_cmd_fixed_param);
    (*(cmd)).wisa_mode = (((*(wisa)).mode) as u32);
    (*(cmd)).vdev_id = (((*(wisa)).vdev_id) as u32);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (34930696 as u32);
    status = wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((118803 as i32)) as u32), ((b"wma_set_wisa_params\0".as_ptr()) as *const u8), (((601 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_fw_active_apf_mode(mut mode: u32) -> u32 {
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Active APF Mode %d; Using 'disabled'\0".as_ptr()) as *const u8), ((b"wma_get_fw_active_apf_mode\0".as_ptr()) as *const u8), mode);
            return (((2 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_enable_active_apf_mode(mut handle: *mut core::ffi::c_void, mut ta_dhcp_ind: *mut sAniDHCPStopInd) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut uc_mode: u32 = 0 as u32;
    let mut mcbc_mode: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut ret: u32 = 0 as u32;
    '__lbl_release_ref_and_return: {
        wma_handle = ((handle) as *mut t_wma_handle);
        ret = (0 as u32);
        if (!(!(ta_dhcp_ind).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DHCP indication is NULL\0".as_ptr()) as *const u8), ((b"wma_enable_active_apf_mode\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Enabling active apf mode\0".as_ptr()) as *const u8));
        if (wma_find_vdev_id_by_addr(wma_handle, (((&raw mut ((*(ta_dhcp_ind)).adapterMacAddr).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find vdev id for DHCP indication\0".as_ptr()) as *const u8), ((b"wma_enable_active_apf_mode\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma_handle)).psoc, vdev_id, (((8 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as u32);
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj!\0".as_ptr()) as *const u8), ((b"wma_enable_active_apf_mode\0".as_ptr()) as *const u8));
            ret = ((((22 as i32)).wrapping_neg()) as u32);
            break '__lbl_release_ref_and_return;
        }
        if (((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((2 as i32)))) && ((((ucfg_pmo_is_apf_enabled((*(wma_handle)).psoc)) as i32)) != 0)) {
            uc_mode = wma_get_fw_active_apf_mode((*(wma_handle)).active_uc_apf_mode);
            mcbc_mode = wma_get_fw_active_apf_mode((*(wma_handle)).active_mc_bc_apf_mode);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Configuring Active APF Mode UC:%d MC/BC:%d for vdev %u\0".as_ptr()) as *const u8), uc_mode, mcbc_mode, ((vdev_id) as i32));
            ret = wmi_unified_set_active_apf_mode_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, uc_mode, mcbc_mode);
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure active APF mode\0".as_ptr()) as *const u8), ((b"wma_enable_active_apf_mode\0".as_ptr()) as *const u8));
            }
        }
    } // label: release_ref_and_return
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    return ret;
    0 as u32
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_disable_active_apf_mode(mut handle: *mut core::ffi::c_void, mut ta_dhcp_ind: *mut sAniDHCPStopInd) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut uc_mode: u32 = 0 as u32;
    let mut mcbc_mode: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut ret: u32 = 0 as u32;
    '__lbl_release_ref_and_return: {
        wma_handle = ((handle) as *mut t_wma_handle);
        ret = (0 as u32);
        if (!(!(ta_dhcp_ind).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DHCP indication is NULL\0".as_ptr()) as *const u8), ((b"wma_disable_active_apf_mode\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Disabling active apf mode\0".as_ptr()) as *const u8));
        if (wma_find_vdev_id_by_addr(wma_handle, (((&raw mut ((*(ta_dhcp_ind)).adapterMacAddr).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find vdev id for DHCP indication\0".as_ptr()) as *const u8), ((b"wma_disable_active_apf_mode\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma_handle)).psoc, vdev_id, (((8 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as u32);
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj!\0".as_ptr()) as *const u8), ((b"wma_disable_active_apf_mode\0".as_ptr()) as *const u8));
            ret = ((((22 as i32)).wrapping_neg()) as u32);
            break '__lbl_release_ref_and_return;
        }
        if (((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((2 as i32)))) && ((((ucfg_pmo_is_apf_enabled((*(wma_handle)).psoc)) as i32)) != 0)) {
            uc_mode = (((2 as i32)) as u32);
            mcbc_mode = (((2 as i32)) as u32);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Configuring Active APF Mode UC:%d MC/BC:%d for vdev %u\0".as_ptr()) as *const u8), uc_mode, mcbc_mode, ((vdev_id) as i32));
            ret = wmi_unified_set_active_apf_mode_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, uc_mode, mcbc_mode);
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure active APF mode\0".as_ptr()) as *const u8), ((b"wma_disable_active_apf_mode\0".as_ptr()) as *const u8));
            }
        }
    } // label: release_ref_and_return
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    return ret;
    0 as u32
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_dhcp_ind(mut handle: *mut core::ffi::c_void, mut ta_dhcp_ind: *mut sAniDHCPStopInd) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut vdev_id: u8 = 0 as u8;
    let mut peer_set_param_fp: wmi_peer_set_param_cmd_fixed_param = { let mut __init: wmi_peer_set_param_cmd_fixed_param = core::mem::zeroed();
__init.tlv_header = (0 as u32);
__init };
    if (__wma_validate_handle(wma_handle, ((b"wma_process_dhcp_ind\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    if (!(!(ta_dhcp_ind).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DHCP indication is NULL\0".as_ptr()) as *const u8), ((b"wma_process_dhcp_ind\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (wma_find_vdev_id_by_addr(wma_handle, (((&raw mut ((*(ta_dhcp_ind)).adapterMacAddr).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find vdev id for DHCP indication\0".as_ptr()) as *const u8), ((b"wma_process_dhcp_ind\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA --> WMI_PEER_SET_PARAM triggered by DHCP, msgType=%s, device_mode=%d, macAddr=%pM\0".as_ptr()) as *const u8), (if (((((*(ta_dhcp_ind)).msgType) as i32)) == ((4276 as i32))) { ((b"WMA_DHCP_START_IND\0".as_ptr()) as *mut u8) } else { ((b"WMA_DHCP_STOP_IND\0".as_ptr()) as *mut u8) }), (((*(ta_dhcp_ind)).device_mode) as i32), (((&raw mut ((*(ta_dhcp_ind)).peerMacAddr).bytes)) as *mut u8));
    (peer_set_param_fp).vdev_id = ((vdev_id) as u32);
    (peer_set_param_fp).param_id = (((9 as i32)) as u32);
    if (((4276 as i32)) == ((((*(ta_dhcp_ind)).msgType) as i32))) {
        (peer_set_param_fp).param_value = (((1 as i32)) as u32);
    } else {
        (peer_set_param_fp).param_value = (0 as u32);
    }
    {
        (*((((&raw mut (peer_set_param_fp).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(ta_dhcp_ind)).peerMacAddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(ta_dhcp_ind)).peerMacAddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ta_dhcp_ind)).peerMacAddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ta_dhcp_ind)).peerMacAddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (peer_set_param_fp).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(ta_dhcp_ind)).peerMacAddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(ta_dhcp_ind)).peerMacAddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    return wmi_unified_process_dhcp_ind((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (peer_set_param_fp))) as *mut wmi_peer_set_param_cmd_fixed_param));
}

// source line 786
unsafe extern "C" fn wma_eht_chan_phy_mode(mut freq: u32, mut dot11_mode: u8, mut bw_val: u16, mut chan_width: u32) -> u32 {
    if ((((((dot11_mode) as i32)) == ((12 as i32)))) || (((((dot11_mode) as i32)) == ((13 as i32))))) {
        if wlan_reg_is_24ghz_ch_freq(freq) {
            if ((((bw_val) as i32)) == ((20 as i32))) {
                return (((32 as i32)) as u32);
            } else {
                if ((((bw_val) as i32)) == ((40 as i32))) {
                    return (((36 as i32)) as u32);
                }
            }
        } else {
            if ((((bw_val) as i32)) == ((20 as i32))) {
                return (((31 as i32)) as u32);
            } else {
                if ((((bw_val) as i32)) == ((40 as i32))) {
                    return (((33 as i32)) as u32);
                } else {
                    if ((((bw_val) as i32)) == ((80 as i32))) {
                        return (((37 as i32)) as u32);
                    } else {
                        if ((chan_width) == ((((3 as i32)) as u32))) {
                            return (((39 as i32)) as u32);
                        } else {
                            if ((chan_width) == ((((7 as i32)) as u32))) {
                                return (((40 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_chan_phy_mode(mut freq: u32, mut chan_width: u32, mut dot11_mode: u8) -> u32 {
    let mut phymode: u32 = (0 as u32);
    let mut bw_val: u16 = wlan_reg_get_bw_value(chan_width);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_chan_phy_mode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (0 as u32);
    }
    if ((((((chan_width) >= ((((8 as i32)) as u32)))) || ((!((bw_val) != 0))))) || ((((((wlan_reg_is_24ghz_ch_freq(freq)) as i32)) != 0) && (((((bw_val) as i32)) > ((40 as i32))))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel width %d freq %d\0".as_ptr()) as *const u8), ((b"wma_chan_phy_mode\0".as_ptr()) as *const u8), chan_width, freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u32);
    }
    if wlan_reg_is_24ghz_ch_freq(freq) {
        if (((((((((5 as i32)) as u32)) == (chan_width))) || ((((((6 as i32)) as u32)) == (chan_width))))) && ((((((((((((((3 as i32)) == (((dot11_mode) as i32)))) || ((((4 as i32)) == (((dot11_mode) as i32)))))) || ((((5 as i32)) == (((dot11_mode) as i32)))))) || ((((0 as i32)) == (((dot11_mode) as i32)))))) || ((((8 as i32)) == (((dot11_mode) as i32)))))) || ((((10 as i32)) == (((dot11_mode) as i32))))))) {
            phymode = (((3 as i32)) as u32);
        } else {
            match ((((dot11_mode) as i32)) as i128) {
                3 => '__kf_sw_1: {
                    if ((((((bw_val) as i32)) == ((20 as i32)))) || (((((bw_val) as i32)) == ((40 as i32))))) {
                        phymode = (((2 as i32)) as u32);
                    }
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    if ((((((bw_val) as i32)) == ((20 as i32)))) || (((((bw_val) as i32)) == ((40 as i32))))) {
                        phymode = (((3 as i32)) as u32);
                    }
                    break '__kf_sw_1;
                },
                6 => '__kf_sw_1: {
                    if ((((((bw_val) as i32)) == ((20 as i32)))) || (((((bw_val) as i32)) == ((40 as i32))))) {
                        phymode = (((4 as i32)) as u32);
                    }
                    break '__kf_sw_1;
                },
                5 | 7 => '__kf_sw_1: {
                    if ((((bw_val) as i32)) == ((20 as i32))) {
                        phymode = (((6 as i32)) as u32);
                    } else {
                        if ((((bw_val) as i32)) == ((40 as i32))) {
                            phymode = (((10 as i32)) as u32);
                        }
                    }
                    break '__kf_sw_1;
                },
                0 | 8 | 9 => '__kf_sw_1: {
                    if ((((bw_val) as i32)) == ((20 as i32))) {
                        phymode = (((12 as i32)) as u32);
                    } else {
                        if ((((bw_val) as i32)) == ((40 as i32))) {
                            phymode = (((16 as i32)) as u32);
                        }
                    }
                    break '__kf_sw_1;
                },
                10 | 11 => '__kf_sw_1: {
                    if (((20 as i32)) == (((bw_val) as i32))) {
                        phymode = (((22 as i32)) as u32);
                    } else {
                        if (((40 as i32)) == (((bw_val) as i32))) {
                            phymode = (((26 as i32)) as u32);
                        }
                    }
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    phymode = wma_eht_chan_phy_mode(freq, dot11_mode, bw_val, chan_width);
                    break '__kf_sw_1;
                },
            }
        }
    } else {
        if wlan_reg_is_dsrc_freq(freq) {
            phymode = (((1 as i32)) as u32);
        } else {
            if (((((((((5 as i32)) as u32)) == (chan_width))) || ((((((6 as i32)) as u32)) == (chan_width))))) && ((((((((((((2 as i32)) == (((dot11_mode) as i32)))) || ((((5 as i32)) == (((dot11_mode) as i32)))))) || ((((0 as i32)) == (((dot11_mode) as i32)))))) || ((((8 as i32)) == (((dot11_mode) as i32)))))) || ((((10 as i32)) == (((dot11_mode) as i32))))))) {
                phymode = (((1 as i32)) as u32);
            } else {
                match ((((dot11_mode) as i32)) as i128) {
                    2 => '__kf_sw_2: {
                        if (((0 as i32)) < (((bw_val) as i32))) {
                            phymode = (((1 as i32)) as u32);
                        }
                        break '__kf_sw_2;
                    },
                    5 | 7 => '__kf_sw_2: {
                        if ((((bw_val) as i32)) == ((20 as i32))) {
                            phymode = (((5 as i32)) as u32);
                        } else {
                            if (((40 as i32)) <= (((bw_val) as i32))) {
                                phymode = (((7 as i32)) as u32);
                            }
                        }
                        break '__kf_sw_2;
                    },
                    0 | 8 | 9 => '__kf_sw_2: {
                        if ((((bw_val) as i32)) == ((20 as i32))) {
                            phymode = (((11 as i32)) as u32);
                        } else {
                            if ((((bw_val) as i32)) == ((40 as i32))) {
                                phymode = (((13 as i32)) as u32);
                            } else {
                                if ((((bw_val) as i32)) == ((80 as i32))) {
                                    phymode = (((17 as i32)) as u32);
                                } else {
                                    if ((chan_width) == ((((3 as i32)) as u32))) {
                                        phymode = (((19 as i32)) as u32);
                                    } else {
                                        if ((chan_width) == ((((4 as i32)) as u32))) {
                                            phymode = (((20 as i32)) as u32);
                                        }
                                    }
                                }
                            }
                        }
                        break '__kf_sw_2;
                    },
                    10 | 11 => '__kf_sw_2: {
                        if (((20 as i32)) == (((bw_val) as i32))) {
                            phymode = (((21 as i32)) as u32);
                        } else {
                            if (((40 as i32)) == (((bw_val) as i32))) {
                                phymode = (((23 as i32)) as u32);
                            } else {
                                if (((80 as i32)) == (((bw_val) as i32))) {
                                    phymode = (((27 as i32)) as u32);
                                } else {
                                    if (((((3 as i32)) as u32)) == (chan_width)) {
                                        phymode = (((29 as i32)) as u32);
                                    } else {
                                        if (((((4 as i32)) as u32)) == (chan_width)) {
                                            phymode = (((30 as i32)) as u32);
                                        }
                                    }
                                }
                            }
                        }
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        phymode = wma_eht_chan_phy_mode(freq, dot11_mode, bw_val, chan_width);
                        break '__kf_sw_2;
                    },
                }
            }
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"phymode %d freq %d ch_width %d dot11_mode %d\0".as_ptr()) as *const u8), phymode, freq, chan_width, ((dot11_mode) as i32));
    {
        if (!(((phymode) != ((0 as u32))))) {
        }
    }
    return phymode;
}

// source line 970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_link_speed(mut handle: *mut core::ffi::c_void, mut pLinkSpeed: *mut link_speed_info) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut peer_macaddr: _wmi_mac_addr = core::mem::zeroed::<_wmi_mac_addr>();
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_get_link_speed\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_get_link_speed\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!(wmi_service_enabled(wmi_handle, (((69 as i32)) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Linkspeed feature bit not enabled Sending value 0 as link speed\0".as_ptr()) as *const u8), ((b"wma_get_link_speed\0".as_ptr()) as *const u8));
        wma_send_link_speed((0 as u32));
        return (((16 as i32)) as u32);
    }
    {
        (*((((&raw mut (peer_macaddr))) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(pLinkSpeed)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(pLinkSpeed)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(pLinkSpeed)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(pLinkSpeed)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (peer_macaddr))) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(pLinkSpeed)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(pLinkSpeed)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"pLinkSpeed->peerMacAddr: %pM, peer_macaddr.mac_addr31to0: 0x%x, peer_macaddr.mac_addr47to32: 0x%x\0".as_ptr()) as *const u8), (((&raw mut ((*(pLinkSpeed)).peer_macaddr).bytes)) as *mut u8), (peer_macaddr).mac_addr31to0, (peer_macaddr).mac_addr47to32);
    if (wmi_unified_get_link_speed_cmd(wmi_handle, peer_macaddr)) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_isolation(mut wma: *mut t_wma_handle) -> u32 {
    let mut cmd: *mut wmi_coex_get_antenna_isolation_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_coex_get_antenna_isolation_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"get isolation\0".as_ptr()) as *const u8));
    if (__wma_validate_handle(wma, ((b"wma_get_isolation\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle((((*(wma)).wmi_handle) as *mut wmi_unified), ((b"wma_get_isolation\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    len = (((4u64)) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"wma_get_isolation\0".as_ptr()) as *const u8), (((1022 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"wma_get_isolation\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut wmi_coex_get_antenna_isolation_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (37224448 as u32);
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((167941 as i32)) as u32), ((b"wma_get_isolation\0".as_ptr()) as *const u8), (((1037 as i32)) as u32))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get isolation request from fw\0".as_ptr()) as *const u8), ((b"wma_get_isolation\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_add_beacon_filter(mut handle: *mut core::ffi::c_void, mut filter_params: *mut beacon_filter_param) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_map: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut cmd: *mut wmi_add_bcn_filter_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_add_bcn_filter_cmd);
    let mut len: i32 = (((8u64)) as i32);
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((32 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((32 as u64)) as i32)); len = __nv; __nv };
    if (__wma_validate_handle(wma, ((b"wma_add_beacon_filter\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle((((*(wma)).wmi_handle) as *mut wmi_unified), ((b"wma_add_beacon_filter\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    iface = (((((*(wma)).interfaces).wrapping_offset(((*(filter_params)).vdev_id) as isize))) as *mut wma_txrx_node);
    qdf_mem_copy((((((&raw mut (*(iface)).beacon_filter)) as *mut beacon_filter_param)) as *mut core::ffi::c_void), ((filter_params) as *const core::ffi::c_void), (((68u64)) as u32));
    (*(iface)).beacon_filter_enabled = ((1 as i32)) != 0;
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"wma_add_beacon_filter\0".as_ptr()) as *const u8), (((1087 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf = qdf_nbuf_data(wmi_buf);
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_add_bcn_filter_cmd);
    (*(cmd)).vdev_id = (*(filter_params)).vdev_id;
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (7667716 as u32);
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048608 as u64)) as u32);
    ie_map = (((buf).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*(ie_map).wrapping_offset((i) as isize)) = (*((((&raw mut (*(filter_params)).ie_map)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %d, Beacon filter ie map:\0".as_ptr()) as *const u8), (*(filter_params)).vdev_id);
    qdf_trace_hex_dump((((54 as i32)) as u32), (((8 as i32)) as u32), ((((ie_map) as *mut u8)) as *mut core::ffi::c_void), (((32 as u64)) as i32));
    { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
    { let __old = buf; let __nv = __old.wrapping_offset(((32 as u64)) as isize); buf = __nv; __nv };
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048608 as u64)) as u32);
    ie_map = (((buf).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
            (*(ie_map).wrapping_offset((i) as isize)) = (*((((&raw mut (*(filter_params)).ie_map)) as *mut u32)).wrapping_offset((((i).wrapping_add((8 as i32)))) as isize));
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"ext ie map:\0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((54 as i32)) as u32), (((8 as i32)) as u32), ((((ie_map) as *mut u8)) as *mut core::ffi::c_void), (((32 as u64)) as i32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, ((len) as u32), (((73729 as i32)) as u32), ((b"wma_add_beacon_filter\0".as_ptr()) as *const u8), (((1131 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_remove_beacon_filter(mut handle: *mut core::ffi::c_void, mut filter_params: *mut beacon_filter_param) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut cmd: *mut wmi_rmv_bcn_filter_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rmv_bcn_filter_cmd);
    let mut len: i32 = (((8u64)) as i32);
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_remove_beacon_filter\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle((((*(wma)).wmi_handle) as *mut wmi_unified), ((b"wma_remove_beacon_filter\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"wma_remove_beacon_filter\0".as_ptr()) as *const u8), (((1164 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_rmv_bcn_filter_cmd);
    (*(cmd)).vdev_id = (*(filter_params)).vdev_id;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev %d remove bcn filter\0".as_ptr()) as *const u8), (*(cmd)).vdev_id);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (7733252 as u32);
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((73730 as i32)) as u32), ((b"wma_remove_beacon_filter\0".as_ptr()) as *const u8), (((1178 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_adapt_dwelltime_params(mut handle: *mut core::ffi::c_void, mut dwelltime_params: *mut adaptive_dwelltime_params) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_param: wmi_adaptive_dwelltime_params = { let mut __init: wmi_adaptive_dwelltime_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut err: i32 = 0 as i32;
    (wmi_param).is_enabled = (*(dwelltime_params)).is_enabled;
    (wmi_param).dwelltime_mode = (((*(dwelltime_params)).dwelltime_mode) as u32);
    (wmi_param).lpf_weight = (*(dwelltime_params)).lpf_weight;
    (wmi_param).passive_mon_intval = (*(dwelltime_params)).passive_mon_intval;
    (wmi_param).wifi_act_threshold = (*(dwelltime_params)).wifi_act_threshold;
    err = ((wmi_unified_send_adapt_dwelltime_params_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (wmi_param))) as *mut wmi_adaptive_dwelltime_params))) as i32);
    if (err) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_dbs_scan_selection_params(mut handle: *mut core::ffi::c_void, mut dbs_scan_params: *mut wmi_dbs_scan_sel_params) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut err: i32 = ((wmi_unified_send_dbs_scan_sel_params_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), dbs_scan_params)) as i32);
    if (err) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_fw_profiling_cmd(mut wmi_handle: *mut wmi_unified, mut cmd: u32, mut value1: u32, mut value2: u32) -> u32 {
    let mut ret: i32 = ((wmi_unified_fw_profiling_data_cmd(wmi_handle, cmd, value1, value2)) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: enable cmd Failed for id %d value %d\0".as_ptr()) as *const u8), ((b"wma_unified_fw_profiling_cmd\0".as_ptr()) as *const u8), value1, value2);
        return ((ret) as u32);
    }
    return (0 as u32);
}

// source line 1263
unsafe extern "C" fn wma_wow_set_wake_time(mut wma_handle: *mut core::ffi::c_void, mut vdev_id: u8, mut cookie: u32, mut time: u32) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut wma: *mut t_wma_handle = ((wma_handle) as *mut t_wma_handle);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"send timer pattern with time: %d and vdev = %d to fw\0".as_ptr()) as *const u8), time, ((vdev_id) as i32));
    ret = ((wmi_unified_wow_timer_pattern_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, cookie, time)) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send timer pattern to fw\0".as_ptr()) as *const u8), ((b"wma_wow_set_wake_time\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_check_and_set_wake_timer(mut time: u32) {
    let mut i: i32 = 0 as i32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut is_set_key_in_progress: bool = ((0 as i32)) != 0;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_check_and_set_wake_timer\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    if (!(wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((146 as i32)) as u32)))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"TIME_PATTERN is not enabled\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(wma)).max_bssid) as i32)))) { break '__kf_loop_1; }
            iface = (((((*(wma)).interfaces).wrapping_offset((i) as isize))) as *mut wma_txrx_node);
            if ((((((*(iface)).vdev_active) as i32)) != 0) && (((((*(iface)).is_waiting_for_key) as i32)) != 0)) {
                is_set_key_in_progress = ((1 as i32)) != 0;
                wma_wow_set_wake_time(((wma) as *mut core::ffi::c_void), ((i) as u8), (0 as u32), time);
                break '__kf_loop_1;
            }
        }
    }
    if (!(is_set_key_in_progress)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"set key not in progress for any vdev\0".as_ptr()) as *const u8));
    }
}

// source line 1331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_csa_offload_enable(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> i32 {
    if (wmi_unified_csa_offload_enable((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id)) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to send CSA offload enable command\0".as_ptr()) as *const u8), ((b"wma_unified_csa_offload_enable\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1344
unsafe extern "C" fn wma_parse_ch_switch_wrapper_ie(mut ch_wr_ie: *mut u8, mut sub_ele_id: u8, mut ie_extn_id: u8) -> *mut u8 {
    let mut len: i16 = (0 as i16);
    let mut sub_ele_len: i16 = (0 as i16);
    let mut ele: *mut ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ie_header);
    let mut extn_ie: *mut extn_ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut extn_ie_header);
    ele = ((ch_wr_ie) as *mut ie_header);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_id)) as *const u8)) as i32)) != ((196 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_len)) as *const u8)) as i32)) == ((0 as i32))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Invalid len: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_len)) as *const u8)) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    len = ((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_len)) as *const u8)) as i16);
    ele = (((ch_wr_ie).wrapping_offset(((2u64)) as isize)) as *mut ie_header);
    '__kf_loop_1: while ((((len) as u64)) >= ((2u64))) {
        sub_ele_len = (((((2u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_len)) as *const u8)) as u64)))) as i16);
        if ((((sub_ele_len) as i32)) > (((len) as i32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"invalid sub element len :%d id:%d ie len:%d\0".as_ptr()) as *const u8), ((sub_ele_len) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_id)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_len)) as *const u8)) as i32));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        { let __old = len; let __nv = __old.wrapping_sub(((((sub_ele_len) as i32)) as i16)); len = __nv; __nv };
        if ((((core::ptr::read_unaligned(((&raw mut (*(ele)).ie_id)) as *const u8)) as i32)) == (((sub_ele_id) as i32))) {
            if ((((sub_ele_id) as i32)) == ((255 as i32))) {
                extn_ie = ((ele) as *mut extn_ie_header);
                if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_extn_id)) as *const u8)) as i32)) == (((ie_extn_id) as i32))) {
                    return ((ele) as *mut u8);
                }
            } else {
                return ((ele) as *mut u8);
            }
        }
        ele = (((((ele) as *mut u8)).wrapping_offset((((sub_ele_len) as i32)) as isize)) as *mut ie_header);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 1394
unsafe extern "C" fn wma_parse_bw_indication_ie(mut ie: *mut u8, mut tlv_len: u8, mut csa_event: *mut csa_offload_params) -> u32 {
    let mut puncture_bitmap: u16 = (0 as u16);
    let mut sub_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bw_ind: *mut wlan_ie_bw_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_bw_ind);
    let mut ie_head: *mut ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ie_header);
    let mut ccfs0: u8 = 0 as u8;
    let mut ccfs1: u8 = 0 as u8;
    let mut ch_width: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (((!(!(ie).is_null()))) || (((((tlv_len) as i32)) < ((2 as i32))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Invalid WMI_CSWRAP_IE len %d\0".as_ptr()) as *const u8), ((tlv_len) as i32));
        return (((4 as i32)) as u32);
    }
    ie_head = ((ie) as *mut ie_header);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(ie_head)).ie_len)) as *const u8)) as u64)).wrapping_add((2u64)))) > (((tlv_len) as u64))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ie len: %d, buffer len: %d\0".as_ptr()) as *const u8), ((b"wma_parse_bw_indication_ie\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ie_head)).ie_len)) as *const u8)) as i32), ((tlv_len) as i32));
        return (((4 as i32)) as u32);
    }
    qdf_trace_hex_dump((((54 as i32)) as u32), (((8 as i32)) as u32), ((ie) as *mut core::ffi::c_void), ((tlv_len) as i32));
    sub_ie = wma_parse_ch_switch_wrapper_ie(ie, (((255 as i32)) as u8), (((135 as i32)) as u8));
    if (!(!(sub_ie).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ie\0".as_ptr()) as *const u8), ((b"wma_parse_bw_indication_ie\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    bw_ind = ((sub_ie) as *mut wlan_ie_bw_ind);
    status = util_parse_bw_ind(bw_ind, (((&raw mut (ccfs0))) as *mut u8), (((&raw mut (ccfs1))) as *mut u8), (((&raw mut (ch_width))) as *mut u32), (((&raw mut (puncture_bitmap))) as *mut u16));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"ch width: %d, ccfs0: %d, ccfs1: %d, puncture: %d\0".as_ptr()) as *const u8), ch_width, ((ccfs0) as i32), ((ccfs1) as i32), ((puncture_bitmap) as i32));
    (*(csa_event)).new_ch_width = ch_width;
    (*(csa_event)).new_ch_freq_seg1 = ccfs0;
    (*(csa_event)).new_ch_freq_seg2 = ccfs1;
    (*(csa_event)).new_punct_bitmap = puncture_bitmap;
    return (0 as u32);
}

// source line 1454
unsafe extern "C" fn fill_csa_offload_params(mut csa_event: *mut wmi_csa_event_fixed_param, mut csa_offload_event: *mut csa_offload_params, mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut csa_ie: *mut ieee80211_channelswitch_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channelswitch_ie);
    let mut xcsa_ie: *mut ieee80211_extendedchannelswitch_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_extendedchannelswitch_ie);
    let mut is_csa_ie_present: u8 = (0 as u8);
    if ((((*(csa_event)).ies_present_flag) & ((((1 as i32)) as u32)))) != 0 {
        csa_ie = (((((((((&raw mut (*(csa_event)).csa_ie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut ieee80211_channelswitch_ie);
        (*(csa_offload_event)).channel = core::ptr::read_unaligned(((&raw mut (*(csa_ie)).newchannel)) as *const u8);
        (*(csa_offload_event)).csa_chan_freq = wlan_reg_legacy_chan_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(csa_ie)).newchannel)) as *const u8));
        (*(csa_offload_event)).switch_mode = core::ptr::read_unaligned(((&raw mut (*(csa_ie)).switchmode)) as *const u8);
        { let __lp = ((&raw mut (*(csa_offload_event)).ies_present_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        is_csa_ie_present = (((1 as i32)) as u8);
    } else {
        if ((((*(csa_event)).ies_present_flag) & ((((2 as i32)) as u32)))) != 0 {
            xcsa_ie = (((((((((&raw mut (*(csa_event)).xcsa_ie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut ieee80211_extendedchannelswitch_ie);
            (*(csa_offload_event)).channel = core::ptr::read_unaligned(((&raw mut (*(xcsa_ie)).newchannel)) as *const u8);
            (*(csa_offload_event)).switch_mode = core::ptr::read_unaligned(((&raw mut (*(xcsa_ie)).switchmode)) as *const u8);
            (*(csa_offload_event)).new_op_class = core::ptr::read_unaligned(((&raw mut (*(xcsa_ie)).newClass)) as *const u8);
            if wlan_reg_is_6ghz_op_class(pdev, core::ptr::read_unaligned(((&raw mut (*(xcsa_ie)).newClass)) as *const u8)) {
                (*(csa_offload_event)).csa_chan_freq = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(xcsa_ie)).newchannel)) as *const u8), (((4 as u64)) as u8));
            } else {
                (*(csa_offload_event)).csa_chan_freq = wlan_reg_legacy_chan_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(xcsa_ie)).newchannel)) as *const u8));
            }
            { let __lp = ((&raw mut (*(csa_offload_event)).ies_present_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            is_csa_ie_present = (((1 as i32)) as u8);
        }
    }
    return (is_csa_ie_present) != 0;
}

// source line 1496
unsafe extern "C" fn handle_csa_standby_link(mut csa_event: *mut wmi_csa_event_fixed_param, mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut mldev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mld_addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut csa_param: csa_offload_params = { let mut __init: csa_offload_params = core::mem::zeroed();
__init.channel = (0 as u8);
__init };
    let mut params: mlo_link_bss_params = { let mut __init: mlo_link_bss_params = core::mem::zeroed();
__init.link_id = (0 as i8);
__init };
    let mut is_csa_standby: u8 = (0 as u8);
    let mut link_id: u8 = 0 as u8;
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    let mut status: u32 = (0 as u32);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (is_csa_standby) != 0;
    }
    {
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    wlan_mlo_get_mlpeer_by_peer_mladdr((((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr), (((&raw mut (mldev))) as *mut *mut wlan_mlo_dev_context));
    if (!(!(mldev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL ml dev ctx, link id %d peer mld addr %pM\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8), (*(csa_event)).link_id, (((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        return (is_csa_standby) != 0;
    }
    link_id = (((*(csa_event)).link_id) as u8);
    link_info = mlo_mgr_get_ap_link_by_link_id(mldev, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL link info link id %d peer mld addr %pM\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8), (*(csa_event)).link_id, (((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        return (is_csa_standby) != 0;
    }
    if (((((*(link_info)).vdev_id) as i32)) != ((255 as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d link id %d \0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((link_id) as i32));
        return (is_csa_standby) != 0;
    }
    mlo_tx_ops = (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).mlo_ops)) as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (is_csa_standby) != 0;
    }
    if (!(fill_csa_offload_params(csa_event, (((&raw mut (csa_param))) as *mut csa_offload_params), pdev))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA Event error: No CSA IE present\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (is_csa_standby) != 0;
    }
    mlo_mgr_update_csa_link_info(pdev, mldev, (((&raw mut (csa_param))) as *mut csa_offload_params), link_id);
    (params).link_id = (((*(link_info)).link_id) as i8);
    (params).chan = ((__qdf_mem_malloc((40u64), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8), (((1555 as i32)) as u32))) as *mut wlan_channel);
    if (!(!((params).chan).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no mem acquired\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8));
        return (is_csa_standby) != 0;
    }
    qdf_copy_macaddr((((((((((&raw mut (params).ap_mld_mac)) as *mut i8)).wrapping_offset(((0 as i32)) as isize))) as *mut i8)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (*((params).chan)).ch_freq = (*((*(link_info)).link_chan_info)).ch_freq;
    (*((params).chan)).ch_cfreq1 = (*((*(link_info)).link_chan_info)).ch_cfreq1;
    (*((params).chan)).ch_cfreq2 = (*((*(link_info)).link_chan_info)).ch_cfreq2;
    (*((params).chan)).ch_phymode = (*((*(link_info)).link_chan_info)).ch_phymode;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"link id %d chan freq %d cfreq1 %d cfreq2 %d host phymode %d ap mld mac %pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*((*(link_info)).link_chan_info)).ch_freq) as i32), (*((*(link_info)).link_chan_info)).ch_cfreq1, (*((*(link_info)).link_chan_info)).ch_cfreq2, (*((*(link_info)).link_chan_info)).ch_phymode, (((((((&raw mut (params).ap_mld_mac)) as *mut i8)).wrapping_offset(((0 as i32)) as isize))) as *mut i8));
    if (!(((*(mlo_tx_ops)).send_link_set_bss_params_cmd).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handler is not registered\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8));
        __qdf_mem_free((((params).chan) as *mut core::ffi::c_void));
        return (is_csa_standby) != 0;
    }
    status = (((*(mlo_tx_ops)).send_link_set_bss_params_cmd).unwrap_unchecked())(psoc, (((&raw mut (params))) as *mut mlo_link_bss_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send link set bss request command to FW\0".as_ptr()) as *const u8), ((b"handle_csa_standby_link\0".as_ptr()) as *const u8));
        __qdf_mem_free((((params).chan) as *mut core::ffi::c_void));
        return (is_csa_standby) != 0;
    }
    is_csa_standby = (((1 as i32)) as u8);
    __qdf_mem_free((((params).chan) as *mut core::ffi::c_void));
    return (is_csa_standby) != 0;
}

// source line 1596
unsafe extern "C" fn fill_peer_mac_addr(mut csa_event: *mut wmi_csa_event_fixed_param, mut bssid: *mut u8) -> i32 {
    let mut status: u32 = (0 as u32);
    let mut mld_addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut link_addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut link_id: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut mldev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    {
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).mld_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    {
        (*((((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).link_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).link_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).link_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).link_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).link_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).link_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    wlan_mlo_get_mlpeer_by_peer_mladdr((((((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr), (((&raw mut (mldev))) as *mut *mut wlan_mlo_dev_context));
    if (!(!(mldev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL ml dev ctx, link id %d peer mld addr %pM peer link addr %pM\0".as_ptr()) as *const u8), ((b"fill_peer_mac_addr\0".as_ptr()) as *const u8), (*(csa_event)).link_id, (((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    link_id = (((*(csa_event)).link_id) as u8);
    link_info = mlo_mgr_get_ap_link_by_link_id(mldev, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL link info, link id %d peer mld addr %pM peer link addr %pM\0".as_ptr()) as *const u8), ((b"fill_peer_mac_addr\0".as_ptr()) as *const u8), (*(csa_event)).link_id, (((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_copy_macaddr(((((((bssid).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"csa event link id %d vdev id %d peer mld addr %pM peer link addr %pM host link info ap_link_addr %pM\0".as_ptr()) as *const u8), ((link_id) as i32), (((*(link_info)).vdev_id) as i32), (((((((&raw mut (mld_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (link_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
    return ((status) as i32);
}

// source line 1670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_csa_offload_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut param_buf: *mut WMI_CSA_HANDLING_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_CSA_HANDLING_EVENTID_param_tlvs);
    let mut csa_event: *mut wmi_csa_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_csa_event_fixed_param);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut vdev_id: u8 = 0 as u8;
    let mut cur_chan: u8 = 0 as u8;
    let mut csa_offload_event: *mut csa_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csa_offload_params);
    let mut wb_ie: *mut ieee80211_ie_wide_bw_switch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_ie_wide_bw_switch);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    '__lbl_send_event: {
        '__lbl_got_chan: {
            wma = ((handle) as *mut t_wma_handle);
            vdev_id = (0 as u8);
            cur_chan = (0 as u8);
            param_buf = ((event) as *mut WMI_CSA_HANDLING_EVENTID_param_tlvs);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
            if (!(!(param_buf).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid csa event buffer\0".as_ptr()) as *const u8), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            csa_event = (*(param_buf)).fixed_param;
            if (((((wmi_csa_event_fixed_param::__bf_get_link_id_present(((csa_event) as *const wmi_csa_event_fixed_param))) as i32)) != 0) && ((((wmi_csa_event_fixed_param::__bf_get_mld_mac_address_present(((csa_event) as *const wmi_csa_event_fixed_param))) as i32)) != 0)) {
                status = ((fill_peer_mac_addr(csa_event, (((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) as u32);
                if (status) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                if handle_csa_standby_link(csa_event, (*(wma)).psoc, (*(wma)).pdev) {
                    return (0 as i32);
                }
            } else {
                {
                    (*((((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).i_addr2)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).i_addr2)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).i_addr2)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).i_addr2)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(csa_event)).i_addr2)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(csa_event)).i_addr2)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, (((&raw mut (bssid))) as *mut u8), (((8 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer, peer mac addr %pM\0".as_ptr()) as *const u8), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8), (((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            vdev_id = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
            wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, vdev_id, (((8 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev, vdev_id %d peer mac addr %pM\0".as_ptr()) as *const u8), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((((((&raw mut (bssid))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            csa_offload_event = ((__qdf_mem_malloc((36u64), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8), (((1728 as i32)) as u32))) as *mut csa_offload_params);
            if (!(!(csa_offload_event).is_null())) {
                wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
                break '__lbl_send_event;
            }
            if wlan_cm_is_vdev_roaming(vdev) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roaming in progress for vdev %d, ignore csa event\0".as_ptr()) as *const u8), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                __qdf_mem_free(((csa_offload_event) as *mut core::ffi::c_void));
                wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
                break '__lbl_send_event;
            }
            qdf_mem_zero(((csa_offload_event) as *mut core::ffi::c_void), (((36u64)) as u32));
            qdf_copy_macaddr((((&raw mut (*(csa_offload_event)).bssid)) as *mut qdf_mac_addr), (((((((&raw mut (bssid))) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            if (!(fill_csa_offload_params(csa_event, csa_offload_event, (*(wma)).pdev))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA Event error: No CSA IE present\0".as_ptr()) as *const u8), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8));
                __qdf_mem_free(((csa_offload_event) as *mut core::ffi::c_void));
                wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
                break '__lbl_send_event;
            }
            if ((((*(csa_event)).ies_present_flag) & ((((64 as i32)) as u32)))) != 0 {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"WMI_CSWRAP_IE_EXT_VER_2 received\0".as_ptr()) as *const u8));
                status = wma_parse_bw_indication_ie((*(param_buf)).cs_wrap_ie, (((*(param_buf)).num_cs_wrap_ie) as u8), csa_offload_event);
                if (((0 as u32)) == (status)) {
                    { let __lp = ((&raw mut (*(csa_offload_event)).ies_present_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__lbl_got_chan;
                }
            }
            if ((((*(csa_event)).ies_present_flag) & ((((4 as i32)) as u32)))) != 0 {
                wb_ie = (((((((((&raw mut (*(csa_event)).wb_ie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut ieee80211_ie_wide_bw_switch);
                (*(csa_offload_event)).new_ch_freq_seg1 = core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg1)) as *const u8);
                (*(csa_offload_event)).new_ch_freq_seg2 = core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg2)) as *const u8);
                (*(csa_offload_event)).new_ch_width = wlan_mlme_convert_vht_op_bw_to_phy_ch_width(core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_width)) as *const u8), (*(csa_offload_event)).channel, core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg1)) as *const u8), core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg2)) as *const u8));
                { let __lp = ((&raw mut (*(csa_offload_event)).ies_present_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
            } else {
                if ((((*(csa_event)).ies_present_flag) & ((((32 as i32)) as u32)))) != 0 {
                    wb_ie = ((wma_parse_ch_switch_wrapper_ie((((((&raw mut (*(csa_event)).cswrap_ie_extended)) as *mut [u32; 5])) as *mut u8), (((194 as i32)) as u8), (0 as u8))) as *mut ieee80211_ie_wide_bw_switch);
                    if !(wb_ie).is_null() {
                        (*(csa_offload_event)).new_ch_freq_seg1 = core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg1)) as *const u8);
                        (*(csa_offload_event)).new_ch_freq_seg2 = core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg2)) as *const u8);
                        (*(csa_offload_event)).new_ch_width = wlan_mlme_convert_vht_op_bw_to_phy_ch_width(core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_width)) as *const u8), (*(csa_offload_event)).channel, core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg1)) as *const u8), core::ptr::read_unaligned(((&raw mut (*(wb_ie)).new_ch_freq_seg2)) as *const u8));
                        { let __lp = ((&raw mut (*(csa_event)).ies_present_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(csa_offload_event)).ies_present_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
                    }
                    { let __lp = ((&raw mut (*(csa_offload_event)).ies_present_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                }
            }
        } // label: got_chan
        __qdf_trace_noop((((54 as i32)) as u32), ((b"CSA: BSSID %pM chan %d freq %d flag 0x%x width = %d freq1 = %d freq2 = %d op class = %d\0".as_ptr()) as *const u8), (((&raw mut ((*(csa_offload_event)).bssid).bytes)) as *mut u8), (((*(csa_offload_event)).channel) as i32), (*(csa_offload_event)).csa_chan_freq, (*(csa_offload_event)).ies_present_flag, (*(csa_offload_event)).new_ch_width, (((*(csa_offload_event)).new_ch_freq_seg1) as i32), (((*(csa_offload_event)).new_ch_freq_seg2) as i32), (((*(csa_offload_event)).new_op_class) as i32));
        chan = wlan_vdev_get_active_channel(vdev);
        if (!(!(chan).is_null())) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get active channel\0".as_ptr()) as *const u8), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
            __qdf_mem_free(((csa_offload_event) as *mut core::ffi::c_void));
            return (0 as i32);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
        cur_chan = cds_freq_to_chan((((*(chan)).ch_freq) as u32));
        if (((0 as i32)) == ((((*(csa_offload_event)).channel) as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA Event with channel %d. Ignore !!\0".as_ptr()) as *const u8), ((b"wma_csa_offload_handler\0".as_ptr()) as *const u8), (((*(csa_offload_event)).channel) as i32));
            __qdf_mem_free(((csa_offload_event) as *mut core::ffi::c_void));
            break '__lbl_send_event;
        }
        wma_send_msg(wma, (((4297 as i32)) as u16), ((csa_offload_event) as *mut core::ffi::c_void), (0 as u32));
        return (0 as i32);
    } // label: send_event
    wlan_mlme_send_csa_event_status_ind(vdev, (0 as u8));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_start_oem_data_cmd(mut wma_handle: *mut t_wma_handle, mut oem_data: *mut oem_data) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Send OEM Data to target\0".as_ptr()) as *const u8));
    if (((!(!(oem_data).is_null()))) || ((!(!((*(oem_data)).data).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oem_data is null\0".as_ptr()) as *const u8), ((b"wma_start_oem_data_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (__wma_validate_handle(wma_handle, ((b"wma_start_oem_data_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_start_oem_data_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    ret = wmi_unified_start_oemv2_data_cmd(wmi_handle, oem_data);
    if (!((((0 as u32)) == (ret)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: call start wmi cmd failed\0".as_ptr()) as *const u8), ((b"wma_start_oem_data_cmd\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 2012
unsafe extern "C" fn wma_wow_wake_reason_str(mut wake_reason: i32) -> *const u8 {
    match ((wake_reason) as i128) {
        -1 => '__kf_sw_1: {
            return ((b"UNSPECIFIED\0".as_ptr()) as *const u8);
        },
        0 => '__kf_sw_1: {
            return ((b"NLOD\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"AP_ASSOC_LOST\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"LOW_RSSI\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"DEAUTH_RECVD\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"DISASSOC_RECVD\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"GTK_HS_ERR\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"EAP_REQ\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"FOURWAY_HS_RECV\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"TIMER_INTR_RECV\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"PATTERN_MATCH_FOUND\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"RECV_MAGIC_PATTERN\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"P2P_DISC\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"WLAN_HB\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"CSA_EVENT\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"PROBE_REQ_WPS_IE_RECV\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"AUTH_REQ_RECV\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"ASSOC_REQ_RECV\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"HTT_EVENT\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"RA_MATCH\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"HOST_AUTO_SHUTDOWN\0".as_ptr()) as *const u8);
        },
        20 => '__kf_sw_1: {
            return ((b"IOAC_MAGIC_EVENT\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"IOAC_SHORT_EVENT\0".as_ptr()) as *const u8);
        },
        22 => '__kf_sw_1: {
            return ((b"IOAC_EXTEND_EVENT\0".as_ptr()) as *const u8);
        },
        23 => '__kf_sw_1: {
            return ((b"IOAC_TIMER_EVENT\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"ROAM_HO\0".as_ptr()) as *const u8);
        },
        59 => '__kf_sw_1: {
            return ((b"ROAM_PREAUTH_START_EVENT\0".as_ptr()) as *const u8);
        },
        25 => '__kf_sw_1: {
            return ((b"DFS_PHYERR_RADADR_EVENT\0".as_ptr()) as *const u8);
        },
        26 => '__kf_sw_1: {
            return ((b"BEACON_RECV\0".as_ptr()) as *const u8);
        },
        27 => '__kf_sw_1: {
            return ((b"CLIENT_KICKOUT_EVENT\0".as_ptr()) as *const u8);
        },
        28 => '__kf_sw_1: {
            return ((b"NAN_EVENT\0".as_ptr()) as *const u8);
        },
        29 => '__kf_sw_1: {
            return ((b"EXTSCAN\0".as_ptr()) as *const u8);
        },
        30 => '__kf_sw_1: {
            return ((b"RSSI_BREACH_EVENT\0".as_ptr()) as *const u8);
        },
        31 => '__kf_sw_1: {
            return ((b"IOAC_REV_KA_FAIL_EVENT\0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"IOAC_SOCK_EVENT\0".as_ptr()) as *const u8);
        },
        33 => '__kf_sw_1: {
            return ((b"NLO_SCAN_COMPLETE\0".as_ptr()) as *const u8);
        },
        34 => '__kf_sw_1: {
            return ((b"PACKET_FILTER_MATCH\0".as_ptr()) as *const u8);
        },
        35 => '__kf_sw_1: {
            return ((b"ASSOC_RES_RECV\0".as_ptr()) as *const u8);
        },
        36 => '__kf_sw_1: {
            return ((b"REASSOC_REQ_RECV\0".as_ptr()) as *const u8);
        },
        37 => '__kf_sw_1: {
            return ((b"REASSOC_RES_RECV\0".as_ptr()) as *const u8);
        },
        38 => '__kf_sw_1: {
            return ((b"ACTION_FRAME_RECV\0".as_ptr()) as *const u8);
        },
        39 => '__kf_sw_1: {
            return ((b"BPF_ALLOW\0".as_ptr()) as *const u8);
        },
        40 => '__kf_sw_1: {
            return ((b"NAN_DATA\0".as_ptr()) as *const u8);
        },
        41 => '__kf_sw_1: {
            return ((b"OEM_RESPONSE_EVENT\0".as_ptr()) as *const u8);
        },
        42 => '__kf_sw_1: {
            return ((b"TDLS_CONN_TRACKER_EVENT\0".as_ptr()) as *const u8);
        },
        43 => '__kf_sw_1: {
            return ((b"CRITICAL_LOG\0".as_ptr()) as *const u8);
        },
        44 => '__kf_sw_1: {
            return ((b"P2P_LISTEN_OFFLOAD\0".as_ptr()) as *const u8);
        },
        45 => '__kf_sw_1: {
            return ((b"NAN_EVENT_WAKE_HOST\0".as_ptr()) as *const u8);
        },
        255 => '__kf_sw_1: {
            return ((b"DEBUG_TEST\0".as_ptr()) as *const u8);
        },
        46 => '__kf_sw_1: {
            return ((b"CHIP_POWER_FAILURE_DETECT\0".as_ptr()) as *const u8);
        },
        47 => '__kf_sw_1: {
            return ((b"11D_SCAN\0".as_ptr()) as *const u8);
        },
        51 => '__kf_sw_1: {
            return ((b"SAP_OBSS_DETECTION\0".as_ptr()) as *const u8);
        },
        52 => '__kf_sw_1: {
            return ((b"BSS_COLOR_COLLISION_DETECT\0".as_ptr()) as *const u8);
        },
        58 => '__kf_sw_1: {
            return ((b"PF\0".as_ptr()) as *const u8);
        },
        60 => '__kf_sw_1: {
            return ((b"ROAM_PMKID_REQUEST\0".as_ptr()) as *const u8);
        },
        63 => '__kf_sw_1: {
            return ((b"VDEV_DISCONNECT\0".as_ptr()) as *const u8);
        },
        64 => '__kf_sw_1: {
            return ((b"LOCAL_DATA_UC_DROP\0".as_ptr()) as *const u8);
        },
        68 => '__kf_sw_1: {
            return ((b"FATAL_EVENT_WAKE\0".as_ptr()) as *const u8);
        },
        65 => '__kf_sw_1: {
            return ((b"GENERIC_WAKE\0".as_ptr()) as *const u8);
        },
        67 => '__kf_sw_1: {
            return ((b"TWT Event\0".as_ptr()) as *const u8);
        },
        69 => '__kf_sw_1: {
            return ((b"DCS_INT_DET\0".as_ptr()) as *const u8);
        },
        70 => '__kf_sw_1: {
            return ((b"ROAM_STATS\0".as_ptr()) as *const u8);
        },
        72 => '__kf_sw_1: {
            return ((b"WOW_REASON_RTT_11AZ\0".as_ptr()) as *const u8);
        },
        74 => '__kf_sw_1: {
            return ((b"DELAYED_WAKEUP_TIMER_ELAPSED\0".as_ptr()) as *const u8);
        },
        75 => '__kf_sw_1: {
            return ((b"DELAYED_WAKEUP_DATA_STORE_LIST_FULL\0".as_ptr()) as *const u8);
        },
        83 => '__kf_sw_1: {
            return ((b"PF_BLOCKING_LAST_TIME\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2162
unsafe extern "C" fn wma_wow_reason_has_stats(mut reason: i32) -> bool {
    match ((reason) as i128) {
        16 | 4 | 35 | 36 | 37 | 15 | 3 | 38 | 39 | 9 | 34 | 18 | 0 | 33 | 2 | 29 | 30 | 41 | 46 | 47 | 64 | 68 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 2198
unsafe extern "C" fn wma_inc_wow_stats(mut wma: *mut t_wma_handle, mut wake_info: *mut wow_event_info_s) {
    ucfg_mc_cp_stats_inc_wake_lock_stats((*(wma)).psoc, (((*(wake_info)).vdev_id) as u8), (((*(wake_info)).wake_reason) as u32));
}

// source line 2206
unsafe extern "C" fn wma_wow_stats_display(mut stats: *mut wake_lock_stats) {
    {
        if is_wakeup_event_console_logs_enabled {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN wake reason counters:\0".as_ptr()) as *const u8), ((b"wma_wow_stats_display\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"WLAN wake reason counters:\0".as_ptr()) as *const u8));
        }
    }
    {
        if is_wakeup_event_console_logs_enabled {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: uc:%d bc:%d v4_mc:%d v6_mc:%d ra:%d ns:%d na:%d icmp:%d icmpv6:%d\0".as_ptr()) as *const u8), ((b"wma_wow_stats_display\0".as_ptr()) as *const u8), (*(stats)).ucast_wake_up_count, (*(stats)).bcast_wake_up_count, (*(stats)).ipv4_mcast_wake_up_count, (*(stats)).ipv6_mcast_wake_up_count, (*(stats)).ipv6_mcast_ra_stats, (*(stats)).ipv6_mcast_ns_stats, (*(stats)).ipv6_mcast_na_stats, (*(stats)).icmpv4_count, (*(stats)).icmpv6_count);
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"uc:%d bc:%d v4_mc:%d v6_mc:%d ra:%d ns:%d na:%d icmp:%d icmpv6:%d\0".as_ptr()) as *const u8), (*(stats)).ucast_wake_up_count, (*(stats)).bcast_wake_up_count, (*(stats)).ipv4_mcast_wake_up_count, (*(stats)).ipv6_mcast_wake_up_count, (*(stats)).ipv6_mcast_ra_stats, (*(stats)).ipv6_mcast_ns_stats, (*(stats)).ipv6_mcast_na_stats, (*(stats)).icmpv4_count, (*(stats)).icmpv6_count);
        }
    }
    {
        if is_wakeup_event_console_logs_enabled {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: assoc:%d disassoc:%d assoc_resp:%d reassoc:%d reassoc_resp:%d auth:%d deauth:%d action:%d\0".as_ptr()) as *const u8), ((b"wma_wow_stats_display\0".as_ptr()) as *const u8), (*(stats)).mgmt_assoc, (*(stats)).mgmt_disassoc, (*(stats)).mgmt_assoc_resp, (*(stats)).mgmt_reassoc, (*(stats)).mgmt_reassoc_resp, (*(stats)).mgmt_auth, (*(stats)).mgmt_deauth, (*(stats)).mgmt_action);
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"assoc:%d disassoc:%d assoc_resp:%d reassoc:%d reassoc_resp:%d auth:%d deauth:%d action:%d\0".as_ptr()) as *const u8), (*(stats)).mgmt_assoc, (*(stats)).mgmt_disassoc, (*(stats)).mgmt_assoc_resp, (*(stats)).mgmt_reassoc, (*(stats)).mgmt_reassoc_resp, (*(stats)).mgmt_auth, (*(stats)).mgmt_deauth, (*(stats)).mgmt_action);
        }
    }
    {
        if is_wakeup_event_console_logs_enabled {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: pno_match:%d pno_complete:%d gscan:%d low_rssi:%d rssi_breach:%d oem:%d ucdrop:%d scan_11d:%d fatal_event:%d\0".as_ptr()) as *const u8), ((b"wma_wow_stats_display\0".as_ptr()) as *const u8), (*(stats)).pno_match_wake_up_count, (*(stats)).pno_complete_wake_up_count, (*(stats)).gscan_wake_up_count, (*(stats)).low_rssi_wake_up_count, (*(stats)).rssi_breach_wake_up_count, (*(stats)).oem_response_wake_up_count, (*(stats)).uc_drop_wake_up_count, (*(stats)).scan_11d, (*(stats)).fatal_event_wake_up_count);
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"pno_match:%d pno_complete:%d gscan:%d low_rssi:%d rssi_breach:%d oem:%d ucdrop:%d scan_11d:%d fatal_event:%d\0".as_ptr()) as *const u8), (*(stats)).pno_match_wake_up_count, (*(stats)).pno_complete_wake_up_count, (*(stats)).gscan_wake_up_count, (*(stats)).low_rssi_wake_up_count, (*(stats)).rssi_breach_wake_up_count, (*(stats)).oem_response_wake_up_count, (*(stats)).uc_drop_wake_up_count, (*(stats)).scan_11d, (*(stats)).fatal_event_wake_up_count);
        }
    }
}

// source line 2250
unsafe extern "C" fn wma_print_wow_stats(mut wma: *mut t_wma_handle, mut wake_info: *mut wow_event_info_s) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut stats: wake_lock_stats = { let mut __init: wake_lock_stats = core::mem::zeroed();
__init.ucast_wake_up_count = (0 as u32);
__init };
    if (!(wma_wow_reason_has_stats((*(wake_info)).wake_reason))) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, (((*(wake_info)).vdev_id) as u8), (((8 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d, failed to get vdev from psoc\0".as_ptr()) as *const u8), ((b"wma_print_wow_stats\0".as_ptr()) as *const u8), (*(wake_info)).vdev_id);
        return;
    }
    ucfg_mc_cp_stats_get_vdev_wake_lock_stats(vdev, (((&raw mut (stats))) as *mut wake_lock_stats));
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    wma_wow_stats_display((((&raw mut (stats))) as *mut wake_lock_stats));
}

// source line 2325
unsafe extern "C" fn wma_extscan_get_eventid_from_tlvtag(mut tag: u32) -> i32 {
    return (0 as i32);
}

// source line 2344
unsafe extern "C" fn wow_get_wmi_eventid(mut reason: i32, mut tag: u32) -> i32 {
    let mut event_id: i32 = 0 as i32;
    match ((reason) as i128) {
        1 => '__kf_sw_1: {
            event_id = (45057 as i32);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            event_id = (98306 as i32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            event_id = (106497 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            event_id = (45057 as i32);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            event_id = (24577 as i32);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            event_id = wma_extscan_get_eventid_from_tlvtag(tag);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            event_id = (118804 as i32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            event_id = (163841 as i32);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            event_id = ((wma_ndp_get_eventid_from_tlvtag(tag)) as i32);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            event_id = (131073 as i32);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            event_id = (45057 as i32);
            break '__kf_sw_1;
        },
        47 => '__kf_sw_1: {
            event_id = (237570 as i32);
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            event_id = (45064 as i32);
            break '__kf_sw_1;
        },
        63 => '__kf_sw_1: {
            event_id = (20504 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"No Event Id for WOW reason %s(%d)\0".as_ptr()) as *const u8), wma_wow_wake_reason_str(reason), reason);
            event_id = (0 as i32);
            break '__kf_sw_1;
        },
    }
    wlan_roam_debug_log((((255 as i32)) as u8), (((15 as i32)) as u8), (((65535 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((reason) as u32), ((event_id) as u32));
    return event_id;
}

// source line 2415
unsafe extern "C" fn is_piggybacked_event(mut reason: i32) -> bool {
    match ((reason) as i128) {
        1 | 33 | 13 | 2 | 27 | 29 | 30 | 28 | 40 | 42 | 24 | 60 | 63 | 67 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 2449
unsafe extern "C" fn wma_pkt_proto_subtype_to_string(mut proto_subtype: u32) -> *const u8 {
    match ((proto_subtype) as i128) {
        1 => '__kf_sw_1: {
            return ((b"EAPOL M1\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"EAPOL M2\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"EAPOL M3\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"EAPOL M4\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"DHCP DISCOVER\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"DHCP REQUEST\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"DHCP OFFER\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"DHCP ACK\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"DHCP NACK\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"DHCP RELEASE\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"DHCP INFORM\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"DHCP DECLINE\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"ARP REQUEST\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"ARP RESPONSE\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"ICMP REQUEST\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"ICMP RESPONSE\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"ICMPV6 REQUEST\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"ICMPV6 RESPONSE\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"ICMPV6 RS\0".as_ptr()) as *const u8);
        },
        20 => '__kf_sw_1: {
            return ((b"ICMPV6 RA\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"ICMPV6 NS\0".as_ptr()) as *const u8);
        },
        22 => '__kf_sw_1: {
            return ((b"ICMPV6 NA\0".as_ptr()) as *const u8);
        },
        23 => '__kf_sw_1: {
            return ((b"IPV4 UDP Packet\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"IPV4 TCP Packet\0".as_ptr()) as *const u8);
        },
        25 => '__kf_sw_1: {
            return ((b"IPV6 UDP Packet\0".as_ptr()) as *const u8);
        },
        26 => '__kf_sw_1: {
            return ((b"IPV6 TCP Packet\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2517
unsafe extern "C" fn wma_wow_get_pkt_proto_subtype(mut data: *mut u8, mut len: u32) -> u32 {
    let mut eth_type: u16 = 0 as u16;
    let mut proto_type: u8 = 0 as u8;
    if ((len) < ((((14 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malformed ethernet packet: length %u < %d\0".as_ptr()) as *const u8), ((b"wma_wow_get_pkt_proto_subtype\0".as_ptr()) as *const u8), len, (14 as i32));
        return (0 as u32);
    }
    eth_type = (*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    eth_type = ((((__fswab16(eth_type)) as i32)) as u16);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Ether Type: 0x%04x\0".as_ptr()) as *const u8), ((eth_type) as i32));
    let __kf_sw_s_1: usize = match ((((eth_type) as i32)) as i128) {
        34958 => 0,
        2054 => 1,
        2048 => 2,
        34525 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if ((len) < ((((21 as i32)) as u32))) {
                return (0 as u32);
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"EAPOL Packet\0".as_ptr()) as *const u8));
            return qdf_nbuf_data_get_eapol_subtype(data);
        }
        if __kf_sw_s_1 <= 1 {
            if ((len) < ((((22 as i32)) as u32))) {
                return (0 as u32);
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"ARP Packet\0".as_ptr()) as *const u8));
            return qdf_nbuf_data_get_arp_subtype(data);
        }
        if __kf_sw_s_1 <= 2 {
            if ((len) < ((((24 as i32)) as u32))) {
                return (0 as u32);
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"IPV4 Packet\0".as_ptr()) as *const u8));
            proto_type = qdf_nbuf_data_get_ipv4_proto(data);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"IPV4_proto_type: %u\0".as_ptr()) as *const u8), ((proto_type) as i32));
            match ((((proto_type) as i32)) as i128) {
                1 => '__kf_sw_2: {
                    if ((len) < ((((35 as i32)) as u32))) {
                        return (0 as u32);
                    }
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"ICMP Packet\0".as_ptr()) as *const u8));
                    return qdf_nbuf_data_get_icmp_subtype(data);
                },
                17 => '__kf_sw_2: {
                    if ((len) < ((((38 as i32)) as u32))) {
                        return (((23 as i32)) as u32);
                    }
                    if (!(qdf_nbuf_data_is_ipv4_dhcp_pkt(data))) {
                        return (((23 as i32)) as u32);
                    }
                    if ((len) < ((((285 as i32)) as u32))) {
                        return (0 as u32);
                    }
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"DHCP Packet\0".as_ptr()) as *const u8));
                    return qdf_nbuf_data_get_dhcp_subtype(data);
                },
                6 => '__kf_sw_2: {
                    return (((24 as i32)) as u32);
                },
                _ => '__kf_sw_2: {
                    return (0 as u32);
                },
            }
        }
        if __kf_sw_s_1 <= 3 {
            if ((len) < ((((21 as i32)) as u32))) {
                return (0 as u32);
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"IPV6 Packet\0".as_ptr()) as *const u8));
            proto_type = qdf_nbuf_data_get_ipv6_proto(data);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"IPV6_proto_type: %u\0".as_ptr()) as *const u8), ((proto_type) as i32));
            match ((((proto_type) as i32)) as i128) {
                58 => '__kf_sw_3: {
                    if ((len) < ((((55 as i32)) as u32))) {
                        return (0 as u32);
                    }
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"ICMPV6 Packet\0".as_ptr()) as *const u8));
                    return qdf_nbuf_data_get_icmpv6_subtype(data);
                },
                17 => '__kf_sw_3: {
                    return (((25 as i32)) as u32);
                },
                6 => '__kf_sw_3: {
                    return (((26 as i32)) as u32);
                },
                _ => '__kf_sw_3: {
                    return (0 as u32);
                },
            }
        }
        if __kf_sw_s_1 <= 4 {
            return (0 as u32);
        }
    }
    0 as u32
}

// source line 2616
unsafe extern "C" fn wma_log_pkt_eapol(mut data: *mut u8, mut length: u32) {
    let mut pkt_len: u16 = 0 as u16;
    let mut key_len: u16 = 0 as u16;
    if ((length) < ((((23 as i32)) as u32))) {
        return;
    }
    pkt_len = (*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)));
    key_len = (*((((data).wrapping_offset(((21 as i32)) as isize)) as *mut u16)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Pkt_len: %u, Key_len: %u\0".as_ptr()) as *const u8), ((((((__fswab16(pkt_len)) as i32)) as u16)) as i32), ((((((__fswab16(key_len)) as i32)) as u16)) as i32));
}

// source line 2629
unsafe extern "C" fn wma_log_pkt_dhcp(mut data: *mut u8, mut length: u32) {
    let mut pkt_len: u16 = 0 as u16;
    let mut trans_id: u32 = 0 as u32;
    if ((length) < ((((50 as i32)) as u32))) {
        return;
    }
    pkt_len = (*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)));
    trans_id = (*((((data).wrapping_offset(((46 as i32)) as isize)) as *mut u32)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Pkt_len: %u, Transaction_id: %u\0".as_ptr()) as *const u8), ((((((__fswab16(pkt_len)) as i32)) as u16)) as i32), ((((((__fswab16(((trans_id) as u16))) as i32)) as u16)) as i32));
}

// source line 2643
unsafe extern "C" fn wma_log_pkt_icmpv4(mut data: *mut u8, mut length: u32) {
    let mut pkt_len: u16 = 0 as u16;
    let mut seq_num: u16 = 0 as u16;
    if ((length) < ((((42 as i32)) as u32))) {
        return;
    }
    pkt_len = (*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)));
    seq_num = (*((((data).wrapping_offset(((40 as i32)) as isize)) as *mut u16)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Pkt_len: %u, Seq_num: %u\0".as_ptr()) as *const u8), ((((((__fswab16(pkt_len)) as i32)) as u16)) as i32), ((((((__fswab16(seq_num)) as i32)) as u16)) as i32));
}

// source line 2656
unsafe extern "C" fn wma_log_pkt_icmpv6(mut data: *mut u8, mut length: u32) {
    let mut pkt_len: u16 = 0 as u16;
    let mut seq_num: u16 = 0 as u16;
    if ((length) < ((((62 as i32)) as u32))) {
        return;
    }
    pkt_len = (*((((data).wrapping_offset(((18 as i32)) as isize)) as *mut u16)));
    seq_num = (*((((data).wrapping_offset(((60 as i32)) as isize)) as *mut u16)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Pkt_len: %u, Seq_num: %u\0".as_ptr()) as *const u8), ((((((__fswab16(pkt_len)) as i32)) as u16)) as i32), ((((((__fswab16(seq_num)) as i32)) as u16)) as i32));
}

// source line 2669
unsafe extern "C" fn wma_log_pkt_ipv4(mut data: *mut u8, mut length: u32) {
    let mut pkt_len: u16 = 0 as u16;
    let mut src_port: u16 = 0 as u16;
    let mut dst_port: u16 = 0 as u16;
    let mut ip_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((length) < ((((42 as i32)) as u32))) {
        return;
    }
    pkt_len = (*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)));
    ip_addr = (data).wrapping_offset(((26 as i32)) as isize);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"src addr %d:%d:%d:%d\0".as_ptr()) as *const u8), (((*(ip_addr).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((3 as i32)) as isize))) as i32));
    ip_addr = (data).wrapping_offset(((30 as i32)) as isize);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"dst addr %d:%d:%d:%d\0".as_ptr()) as *const u8), (((*(ip_addr).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((3 as i32)) as isize))) as i32));
    src_port = (*((((data).wrapping_offset(((34 as i32)) as isize)) as *mut u16)));
    dst_port = (*((((data).wrapping_offset(((36 as i32)) as isize)) as *mut u16)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Pkt_len: %u, src_port: %u, dst_port: %u\0".as_ptr()) as *const u8), ((((((__fswab16(pkt_len)) as i32)) as u16)) as i32), ((((((__fswab16(src_port)) as i32)) as u16)) as i32), ((((((__fswab16(dst_port)) as i32)) as u16)) as i32));
}

// source line 2692
unsafe extern "C" fn wma_log_pkt_ipv6(mut data: *mut u8, mut length: u32) {
    let mut pkt_len: u16 = 0 as u16;
    let mut src_port: u16 = 0 as u16;
    let mut dst_port: u16 = 0 as u16;
    let mut ip_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((length) < ((((62 as i32)) as u32))) {
        return;
    }
    pkt_len = (*((((data).wrapping_offset(((18 as i32)) as isize)) as *mut u16)));
    ip_addr = (data).wrapping_offset(((22 as i32)) as isize);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"src addr %02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x\0".as_ptr()) as *const u8), (((*(ip_addr).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((7 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((8 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((9 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((10 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((11 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((12 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((13 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((14 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((15 as i32)) as isize))) as i32));
    ip_addr = (data).wrapping_offset(((38 as i32)) as isize);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"dst addr %02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x\0".as_ptr()) as *const u8), (((*(ip_addr).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((7 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((8 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((9 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((10 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((11 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((12 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((13 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((14 as i32)) as isize))) as i32), (((*(ip_addr).wrapping_offset(((15 as i32)) as isize))) as i32));
    src_port = (*((((data).wrapping_offset(((54 as i32)) as isize)) as *mut u16)));
    dst_port = (*((((data).wrapping_offset(((56 as i32)) as isize)) as *mut u16)));
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Pkt_len: %u, src_port: %u, dst_port: %u\0".as_ptr()) as *const u8), ((b"wma_log_pkt_ipv6\0".as_ptr()) as *const u8), ((((((__fswab16(pkt_len)) as i32)) as u16)) as i32), ((((((__fswab16(src_port)) as i32)) as u16)) as i32), ((((((__fswab16(dst_port)) as i32)) as u16)) as i32));
}

// source line 2723
unsafe extern "C" fn wma_log_pkt_tcpv4(mut data: *mut u8, mut length: u32) {
    let mut seq_num: u32 = 0 as u32;
    if ((length) < ((((42 as i32)) as u32))) {
        return;
    }
    seq_num = (*((((data).wrapping_offset(((38 as i32)) as isize)) as *mut u32)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"TCP_seq_num: %u\0".as_ptr()) as *const u8), ((((((__fswab16(((seq_num) as u16))) as i32)) as u16)) as i32));
}

// source line 2734
unsafe extern "C" fn wma_log_pkt_tcpv6(mut data: *mut u8, mut length: u32) {
    let mut seq_num: u32 = 0 as u32;
    if ((length) < ((((62 as i32)) as u32))) {
        return;
    }
    seq_num = (*((((data).wrapping_offset(((58 as i32)) as isize)) as *mut u32)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"TCP_seq_num: %u\0".as_ptr()) as *const u8), ((((((__fswab16(((seq_num) as u16))) as i32)) as u16)) as i32));
}

// source line 2745
unsafe extern "C" fn wma_wow_inc_wake_lock_stats_by_dst_addr(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut dest_mac: *mut u8) {
    ucfg_mc_cp_stats_inc_wake_lock_stats_by_dst_addr((*(wma)).psoc, vdev_id, dest_mac);
}

// source line 2754
unsafe extern "C" fn wma_wow_inc_wake_lock_stats_by_protocol(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut proto_subtype: u32) {
    ucfg_mc_cp_stats_inc_wake_lock_stats_by_protocol((*(wma)).psoc, vdev_id, proto_subtype);
}

// source line 2775
unsafe extern "C" fn wma_wow_parse_data_pkt(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut data: *mut u8, mut length: u32) {
    let mut src_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dest_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut proto_subtype_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut proto_subtype: u32 = 0 as u32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"packet length: %u\0".as_ptr()) as *const u8), length);
    if ((length) < ((((14 as i32)) as u32))) {
        return;
    }
    src_mac = (data).wrapping_offset(((6 as i32)) as isize);
    dest_mac = (data).wrapping_offset(((0 as i32)) as isize);
    {
        if is_wakeup_event_console_logs_enabled {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Src_mac: %pM, Dst_mac: %pM\0".as_ptr()) as *const u8), ((b"wma_wow_parse_data_pkt\0".as_ptr()) as *const u8), src_mac, dest_mac);
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Src_mac: %pM, Dst_mac: %pM\0".as_ptr()) as *const u8), src_mac, dest_mac);
        }
    }
    wma_wow_inc_wake_lock_stats_by_dst_addr(wma, vdev_id, dest_mac);
    proto_subtype = wma_wow_get_pkt_proto_subtype(data, length);
    proto_subtype_name = wma_pkt_proto_subtype_to_string(proto_subtype);
    if !(proto_subtype_name).is_null() {
        if is_wakeup_event_console_logs_enabled {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WOW Wakeup: %s rcvd\0".as_ptr()) as *const u8), ((b"wma_wow_parse_data_pkt\0".as_ptr()) as *const u8), proto_subtype_name);
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"WOW Wakeup: %s rcvd\0".as_ptr()) as *const u8), proto_subtype_name);
        }
    }
    match ((proto_subtype) as i128) {
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            wma_log_pkt_eapol(data, length);
            break '__kf_sw_1;
        },
        5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 => '__kf_sw_1: {
            wma_log_pkt_dhcp(data, length);
            break '__kf_sw_1;
        },
        15 | 16 => '__kf_sw_1: {
            wma_wow_inc_wake_lock_stats_by_protocol(wma, vdev_id, proto_subtype);
            wma_log_pkt_icmpv4(data, length);
            break '__kf_sw_1;
        },
        17 | 18 | 19 | 20 | 21 | 22 => '__kf_sw_1: {
            wma_wow_inc_wake_lock_stats_by_protocol(wma, vdev_id, proto_subtype);
            wma_log_pkt_icmpv6(data, length);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            wma_log_pkt_ipv4(data, length);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            wma_log_pkt_ipv4(data, length);
            wma_log_pkt_tcpv4(data, length);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            wma_log_pkt_ipv6(data, length);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            wma_log_pkt_ipv6(data, length);
            wma_log_pkt_tcpv6(data, length);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 2872
unsafe extern "C" fn wma_wow_dump_mgmt_buffer(mut wow_packet_buffer: *mut u8, mut buf_len: u32) {
    let mut wh: *mut ieee80211_frame_addr4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame_addr4);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"wow_buf_pkt_len: %u\0".as_ptr()) as *const u8), buf_len);
    wh = ((wow_packet_buffer) as *mut ieee80211_frame_addr4);
    if ((((buf_len) as u64)) >= ((24u64))) {
        let mut to_from_ds: u8 = 0 as u8;
        let mut frag_num: u8 = 0 as u8;
        let mut seq_num: u32 = 0 as u32;
        {
            if is_wakeup_event_console_logs_enabled {
                qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: RA: %pM TA: %pM\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr1)) as *mut u8), (((&raw mut (*(wh)).i_addr2)) as *mut u8));
            } else {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"RA: %pM TA: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr1)) as *mut u8), (((&raw mut (*(wh)).i_addr2)) as *mut u8));
            }
        }
        {
            if is_wakeup_event_console_logs_enabled {
                qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: TO_DS: %u, FROM_DS: %u\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8), (((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1 as i32))), (((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((2 as i32))));
            } else {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"TO_DS: %u, FROM_DS: %u\0".as_ptr()) as *const u8), (((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1 as i32))), (((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((2 as i32))));
            }
        }
        to_from_ds = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
        match ((((to_from_ds) as i32)) as i128) {
            0 => '__kf_sw_1: {
                {
                    if is_wakeup_event_console_logs_enabled {
                        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: BSSID: %pM\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
                    } else {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"BSSID: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
                    }
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                {
                    if is_wakeup_event_console_logs_enabled {
                        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: DA: %pM\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
                    } else {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"DA: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
                    }
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                {
                    if is_wakeup_event_console_logs_enabled {
                        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SA: %pM\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
                    } else {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"SA: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
                    }
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if ((((buf_len) as u64)) >= ((30u64))) {
                    if is_wakeup_event_console_logs_enabled {
                        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: DA: %pM SA: %pM\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8), (((&raw mut (*(wh)).i_addr4)) as *mut u8));
                    } else {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"DA: %pM SA: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8), (((&raw mut (*(wh)).i_addr4)) as *mut u8));
                    }
                }
                break '__kf_sw_1;
            },
            _ => {}
        }
        seq_num = (((((((((*((((((&raw mut (*(wh)).i_seq)) as *mut u8)) as *mut u16)))) as i32)) & ((65520 as i32)))) >> (((4 as i32)) as u32))) as u32);
        frag_num = (((((((*((((((&raw mut (*(wh)).i_seq)) as *mut u8)) as *mut u16)))) as i32)) & ((15 as i32)))) as u8);
        {
            if is_wakeup_event_console_logs_enabled {
                qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SEQ_NUM: %u, FRAG_NUM: %u\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8), seq_num, ((frag_num) as i32));
            } else {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"SEQ_NUM: %u, FRAG_NUM: %u\0".as_ptr()) as *const u8), seq_num, ((frag_num) as i32));
            }
        }
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient buffer length for mgmt. packet\0".as_ptr()) as *const u8), ((b"wma_wow_dump_mgmt_buffer\0".as_ptr()) as *const u8));
    }
}

// source line 2949
unsafe extern "C" fn wma_acquire_wow_wakelock(mut wma: *mut t_wma_handle, mut wake_reason: i32) {
    let mut wl: *mut qdf_wake_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_wake_lock);
    let mut ms: u32 = 0 as u32;
    match ((wake_reason) as i128) {
        15 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).wow_auth_req_wl)) as *mut qdf_wake_lock);
            ms = (((1000 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).wow_assoc_req_wl)) as *mut qdf_wake_lock);
            ms = (((1000 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).wow_deauth_rec_wl)) as *mut qdf_wake_lock);
            ms = (((1000 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).wow_disassoc_rec_wl)) as *mut qdf_wake_lock);
            ms = (((1000 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).wow_ap_assoc_lost_wl)) as *mut qdf_wake_lock);
            ms = (((1000 as i32)) as u32);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).roam_ho_wl)) as *mut qdf_wake_lock);
            ms = (((500 as i32)) as u32);
            break '__kf_sw_1;
        },
        59 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).roam_preauth_wl)) as *mut qdf_wake_lock);
            ms = (((2000 as i32)) as u32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            wl = (((&raw mut (*(wma)).probe_req_wps_wl)) as *mut qdf_wake_lock);
            ms = (((3000 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Holding %d msec wake_lock\0".as_ptr()) as *const u8), ((b"wma_acquire_wow_wakelock\0".as_ptr()) as *const u8), ms);
    cds_host_diag_log_work(wl, ms, (((12 as i32)) as u32));
    qdf_wake_lock_timeout_acquire(wl, ms);
}

// source line 3011
unsafe extern "C" fn wma_wake_reason_ap_assoc_lost(mut wma: *mut t_wma_handle, mut event: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut event_param: *mut WMI_ROAM_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_EVENTID_param_tlvs);
    let mut roam_event: *mut wmi_roam_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_event_fixed_param);
    event_param = ((event) as *mut WMI_ROAM_EVENTID_param_tlvs);
    if (!(!(event_param).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AP Assoc Lost event data is null\0".as_ptr()) as *const u8), ((b"wma_wake_reason_ap_assoc_lost\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    roam_event = (*(event_param)).fixed_param;
    qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Beacon miss indication on vdev %d\0".as_ptr()) as *const u8), ((b"wma_wake_reason_ap_assoc_lost\0".as_ptr()) as *const u8), (*(roam_event)).vdev_id);
    wma_beacon_miss_handler(wma, (*(roam_event)).vdev_id, (((*(roam_event)).rssi) as i32));
    return (0 as i32);
}

// source line 3030
unsafe extern "C" fn wma_vdev_type_str(mut vdev_type: u32) -> *const u8 {
    match ((vdev_type) as i128) {
        1 => '__kf_sw_1: {
            return ((b"AP\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"STA\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"IBSS\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"MONITOR\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"NAN\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"OCB\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"NDI\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 3052
unsafe extern "C" fn wma_wake_event_packet(mut wma: *mut t_wma_handle, mut event_param: *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs, mut length: u32) -> i32 {
    let mut wake_info: *mut wow_event_info_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wow_event_info_s);
    let mut vdev: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut packet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut packet_len: u32 = 0 as u32;
    if (((*(event_param)).num_wow_packet_buffer) <= ((((4 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wow packet buffer from firmware %u\0".as_ptr()) as *const u8), ((b"wma_wake_event_packet\0".as_ptr()) as *const u8), (*(event_param)).num_wow_packet_buffer);
        return ((22 as i32)).wrapping_neg();
    }
    packet_len = (*((((*(event_param)).wow_packet_buffer) as *mut u32)));
    packet = ((*(event_param)).wow_packet_buffer).wrapping_offset(((4 as i32)) as isize);
    if (!((packet_len) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake event packet is empty\0".as_ptr()) as *const u8), ((b"wma_wake_event_packet\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if ((packet_len) > ((((*(event_param)).num_wow_packet_buffer).wrapping_sub((((4 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid packet_len from firmware, packet_len: %u, num_wow_packet_buffer: %u\0".as_ptr()) as *const u8), ((b"wma_wake_event_packet\0".as_ptr()) as *const u8), packet_len, (*(event_param)).num_wow_packet_buffer);
        return ((22 as i32)).wrapping_neg();
    }
    wake_info = (*(event_param)).fixed_param;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Number of delayed packets received = %d\0".as_ptr()) as *const u8), (*(wake_info)).delayed_pkt_count);
    match (((*(wake_info)).wake_reason) as i128) {
        15 | 16 | 3 | 4 | 35 | 36 | 37 | 26 | 38 => '__kf_sw_1: {
            wma_wow_dump_mgmt_buffer(packet, packet_len);
            break '__kf_sw_1;
        },
        39 | 9 | 18 | 10 | 34 | 74 | 75 => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Wake event packet:\0".as_ptr()) as *const u8), ((b"wma_wake_event_packet\0".as_ptr()) as *const u8));
            qdf_trace_hex_dump((((54 as i32)) as u32), (((8 as i32)) as u32), ((packet) as *mut core::ffi::c_void), ((packet_len) as i32));
            vdev = (((((*(wma)).interfaces).wrapping_offset(((*(wake_info)).vdev_id) as isize))) as *mut wma_txrx_node);
            wma_wow_parse_data_pkt(wma, (((*(wake_info)).vdev_id) as u8), packet, packet_len);
            break '__kf_sw_1;
        },
        58 => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: PF occurs during suspend: packet_len %u\0".as_ptr()) as *const u8), ((b"wma_wake_event_packet\0".as_ptr()) as *const u8), packet_len);
            qdf_trace_hex_dump((((54 as i32)) as u32), (((4 as i32)) as u32), ((packet) as *mut core::ffi::c_void), ((packet_len) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 3137
unsafe extern "C" fn wma_wake_event_no_payload(mut wma: *mut t_wma_handle, mut event_param: *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs, mut length: u32) -> i32 {
    let mut wake_info: *mut wow_event_info_s = (*(event_param)).fixed_param;
    match (((*(wake_info)).wake_reason) as i128) {
        19 => '__kf_sw_1: {
            return wma_wake_reason_auto_shutdown();
        },
        0 => '__kf_sw_1: {
            return wma_wake_reason_nlod(wma, (((*(wake_info)).vdev_id) as u8));
        },
        65 | 70 | 72 => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Wake reason %s\0".as_ptr()) as *const u8), ((b"wma_wake_event_no_payload\0".as_ptr()) as *const u8), wma_wow_wake_reason_str((*(wake_info)).wake_reason));
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 3163
unsafe extern "C" fn wma_wake_event_piggybacked(mut wma: *mut t_wma_handle, mut event_param: *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs, mut length: u32) -> i32 {
    let mut errno: i32 = (0 as i32);
    let mut pb_event: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pb_event_len: u32 = 0 as u32;
    let mut wake_reason: u32 = 0 as u32;
    let mut event_id: u32 = 0 as u32;
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut del_sta_ctx: *mut tDeleteStaContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tDeleteStaContext);
    if (((!(!((*(event_param)).wow_packet_buffer).is_null()))) || ((((*(event_param)).num_wow_packet_buffer) <= ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wow packet buffer from firmware %u\0".as_ptr()) as *const u8), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8), (*(event_param)).num_wow_packet_buffer);
        return (0 as i32);
    }
    bssid = wma_get_vdev_bssid(((*((*(wma)).interfaces).wrapping_offset(((*((*(event_param)).fixed_param)).vdev_id) as isize))).vdev);
    if (!(!(bssid).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8), (*((*(event_param)).fixed_param)).vdev_id);
        return (0 as i32);
    }
    wake_reason = (((*((*(event_param)).fixed_param)).wake_reason) as u32);
    {
        let mut ret_code: i32 = 0 as i32;
        let mut pb_event_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        let mut tag: u32 = 0 as u32;
        pb_event_len = (*((((*(event_param)).wow_packet_buffer) as *mut u32)));
        if ((pb_event_len) > ((((*(event_param)).num_wow_packet_buffer).wrapping_sub((((4 as i32)) as u32))))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pb_event_len from firmware, pb_event_len: %u, num_wow_packet_buffer: %u\0".as_ptr()) as *const u8), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8), pb_event_len, (*(event_param)).num_wow_packet_buffer);
            return ((22 as i32)).wrapping_neg();
        }
        pb_event_buf = ((*(event_param)).wow_packet_buffer).wrapping_offset(((4 as i32)) as isize);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"piggybacked event buffer:\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((54 as i32)) as u32), (((8 as i32)) as u32), ((pb_event_buf) as *mut core::ffi::c_void), ((pb_event_len) as i32));
        tag = (((*(((pb_event_buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32));
        event_id = ((wow_get_wmi_eventid(((wake_reason) as i32), tag)) as u32);
        if (!((event_id) != 0)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to find Event Id\0".as_ptr()) as *const u8), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ret_code = wmitlv_check_and_pad_event_tlvs(((wma) as *mut core::ffi::c_void), ((pb_event_buf) as *mut core::ffi::c_void), pb_event_len, event_id, (((&raw mut (pb_event))) as *mut *mut core::ffi::c_void));
        if (ret_code) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bad TLVs; len:%d, event_id:%d, status:%d\0".as_ptr()) as *const u8), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8), pb_event_len, event_id, ret_code);
            return ((22 as i32)).wrapping_neg();
        }
    }
    match ((wake_reason) as i128) {
        1 => '__kf_sw_1: {
            errno = wma_wake_reason_ap_assoc_lost(wma, pb_event, pb_event_len);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            errno = target_if_nlo_complete_handler(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            errno = wma_csa_offload_handler(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        2 | 24 => '__kf_sw_1: {
            wlan_roam_debug_log((((*((*(event_param)).fixed_param)).vdev_id) as u8), (((12 as i32)) as u8), (((65535 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), wake_reason, pb_event_len);
            if ((pb_event_len) > ((0 as u32))) {
                errno = target_if_cm_roam_event(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            } else {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Host woken up because of better AP beacon\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            errno = wma_peer_sta_kickout_event_handler(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            errno = wma_rssi_breached_event_handler(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            errno = wma_nan_rsp_handler_callback(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            errno = wma_ndp_wow_event_callback(((wma) as *mut core::ffi::c_void), pb_event, pb_event_len, event_id);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            errno = wma_tdls_event_handler(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WOW_REASON_TIMER_INTR_RECV received, indicating key exchange did not finish. Initiate disconnect\0".as_ptr()) as *const u8), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8));
            del_sta_ctx = ((__qdf_mem_malloc((20u64), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8), (((3318 as i32)) as u32))) as *mut tDeleteStaContext);
            if (!(!(del_sta_ctx).is_null())) {
                break '__kf_sw_1;
            }
            (*(del_sta_ctx)).is_tdls = ((0 as i32)) != 0;
            (*(del_sta_ctx)).vdev_id = (((*((*(event_param)).fixed_param)).vdev_id) as u8);
            qdf_mem_copy((((((&raw mut (*(del_sta_ctx)).addr2)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(del_sta_ctx)).bssId)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (*(del_sta_ctx)).reasonCode = (((1 as i32)) as u16);
            wma_send_msg(wma, (((5057 as i32)) as u16), ((del_sta_ctx) as *mut core::ffi::c_void), (0 as u32));
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Host woken up because of PMKID request event\0".as_ptr()) as *const u8));
            errno = target_if_pmkid_request_event_handler(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        63 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Host woken up because of vdev disconnect event\0".as_ptr()) as *const u8));
            errno = target_if_cm_roam_vdev_disconnect_event_handler(((wma) as *mut core::ffi::c_void), ((pb_event) as *mut u8), pb_event_len);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake reason %s(%u) is not a piggybacked event\0".as_ptr()) as *const u8), ((b"wma_wake_event_piggybacked\0".as_ptr()) as *const u8), wma_wow_wake_reason_str(((wake_reason) as i32)), wake_reason);
            errno = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    wmitlv_free_allocated_event_tlvs(event_id, (((&raw mut (pb_event))) as *mut *mut core::ffi::c_void));
    return errno;
}

// source line 3352
unsafe extern "C" fn wma_debug_assert_page_fault_wakeup(mut reason: u32) {
    if (((((((58 as i32)) as u32)) == (reason))) && ((((qdf_is_drv_connected()) as i32)) != 0)) {
    }
}

// source line 3359
unsafe extern "C" fn wma_wake_event_log_reason(mut wma: *mut t_wma_handle, mut wake_info: *mut wow_event_info_s) {
    let mut vdev: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if (((*(wake_info)).wake_reason) != (((-1i128) as i32))) {
        vdev = (((((*(wma)).interfaces).wrapping_offset(((*(wake_info)).vdev_id) as isize))) as *mut wma_txrx_node);
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN triggered wakeup: %s (%d), vdev: %d (%s)\0".as_ptr()) as *const u8), wma_wow_wake_reason_str((*(wake_info)).wake_reason), (*(wake_info)).wake_reason, (*(wake_info)).vdev_id, wma_vdev_type_str((*(vdev)).r#type));
        wma_debug_assert_page_fault_wakeup((((*(wake_info)).wake_reason) as u32));
    } else {
        if (!(wmi_get_runtime_pm_inprogress((((*(wma)).wmi_handle) as *mut wmi_unified)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"Non-WLAN triggered wakeup: %s (%d)\0".as_ptr()) as *const u8), wma_wow_wake_reason_str((*(wake_info)).wake_reason), (*(wake_info)).wake_reason);
        }
    }
    qdf_wow_wakeup_host_event((((*(wake_info)).wake_reason) as u8));
    qdf_wma_wow_wakeup_stats_event(wma);
}

// source line 3383
unsafe extern "C" fn wma_wow_pagefault_action_cb(mut buf: *mut core::ffi::c_void) -> u32 {
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_wow_pagefault_action_cb\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL mac ptr\0".as_ptr()) as *const u8), ((b"wma_wow_pagefault_action_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return ((((*(mac)).sme).pagefault_action_cb).unwrap_unchecked())(buf, (((390 as i32)) as u32));
}

// source line 3396
unsafe extern "C" fn wma_wow_pagefault_add_sym_to_event(mut wma: *mut t_wma_handle, mut pf_sym: *mut wow_pf_sym) -> u32 {
    let mut buf_ptr: *mut u8 = ((*(wma)).wma_pf_hist).pf_notify_buf_ptr;
    let mut buf_len: u32 = ((*(wma)).wma_pf_hist).pf_notify_buf_len;
    if (((((((390 as i32)) as u32)).wrapping_sub(buf_len))) < ((((6 as i32)) as u32))) {
        wma_wow_pagefault_action_cb(((buf_ptr) as *mut core::ffi::c_void));
        buf_len = (0 as u32);
    }
    if (!((buf_len) != 0)) {
        qdf_mem_zero(((buf_ptr) as *mut core::ffi::c_void), (((390 as i32)) as u32));
    }
    qdf_mem_copy((((buf_ptr).wrapping_offset((buf_len) as isize)) as *mut core::ffi::c_void), ((pf_sym) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = buf_len; let __nv = __old.wrapping_add((((6 as i32)) as u32)); buf_len = __nv; __nv };
    ((*(wma)).wma_pf_hist).pf_notify_buf_len = buf_len;
    return (0 as u32);
}

// source line 3421
unsafe extern "C" fn wma_wow_pagefault_add_new_sym_from_event(mut wma: *mut t_wma_handle, mut pf_sym_list: *mut wow_pf_wakeup_ev_data, mut cur_time: u64) {
    let mut tbl_idx: u8 = 0 as u8;
    let mut ev_lst_idx: u8 = 0 as u8;
    let mut new_pf_idx: u8 = 0 as u8;
    let mut idx2: u8 = 0 as u8;
    let mut new_idx_cnt: u8 = 0 as u8;
    let mut cur_idx_cnt: u8 = 0 as u8;
    let mut ev_sym_cnt: u8 = 0 as u8;
    let mut pf_th: u8 = 0 as u8;
    let mut max_sym_count: u8 = 0 as u8;
    let mut new_idx_last_ts: u64 = 0 as u64;
    let mut cur_idx_last_ts: u64 = 0 as u64;
    let mut new_idx_old_ts: u64 = 0 as u64;
    let mut cur_idx_old_ts: u64 = 0 as u64;
    let mut cur_pf_entry: *mut wma_pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym);
    let mut new_pf_entry: *mut wma_pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym);
    let mut pf_sym_hist: *mut wma_pf_sym_hist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym_hist);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                max_sym_count = (((50 as i32)) as u8);
                pf_sym_hist = (((&raw mut (*(wma)).wma_pf_hist)) as *mut wma_pf_sym_hist);
                pf_th = wlan_pmo_get_min_pagefault_wakeups_for_action((*(wma)).psoc);
                tbl_idx = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((tbl_idx) as i32)) < (((max_sym_count) as i32))))) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                if (!(((*(pf_sym_list)).pending_pf_syms) != 0)) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                new_pf_idx = tbl_idx;
                new_pf_entry = (((((((&raw mut (*(pf_sym_hist)).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset((tbl_idx) as isize))) as *mut wma_pf_sym);
                new_idx_cnt = ((*(new_pf_entry)).pf_sym).count;
                new_idx_last_ts = (*((*(new_pf_entry)).pf_ev_ts).wrapping_offset((((((new_idx_cnt) as i32)).wrapping_sub((1 as i32)))) as isize));
                new_idx_old_ts = (*((*(new_pf_entry)).pf_ev_ts).wrapping_offset(((0 as i32)) as isize));
                ev_lst_idx = (0 as u8);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_1
            2 => {
                if (!(((((ev_lst_idx) as i32)) < ((((*(pf_sym_list)).num_pf_syms) as i32))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (!((((*((*(pf_sym_list)).pf_sym).wrapping_offset((ev_lst_idx) as isize))).count) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((((*((*(pf_sym_list)).pf_sym).wrapping_offset((ev_lst_idx) as isize))).count) as i32)) >= (((pf_th) as i32))) {
                    wma_wow_pagefault_add_sym_to_event(wma, (*(pf_sym_list)).pf_sym);
                    ((*((*(pf_sym_list)).pf_sym).wrapping_offset((ev_lst_idx) as isize))).count = (0 as u8);
                    { let __lp = ((&raw mut (*(pf_sym_list)).pending_pf_syms)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                ev_sym_cnt = ((*((*(pf_sym_list)).pf_sym).wrapping_offset((ev_lst_idx) as isize))).count;
                if (!((new_idx_cnt) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((((((new_idx_cnt) as i32)) > (((ev_sym_cnt) as i32)))) || ((((qdf_system_time_after_eq(new_idx_last_ts, cur_time)) as i32)) != 0)) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                {
                    idx2 = ((((((tbl_idx) as i32)).wrapping_add((1 as i32)))) as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx2; let __nv = (__old).wrapping_add(1); idx2 = __nv; __old }; }
                        if !(((((idx2) as i32)) < (((max_sym_count) as i32)))) { break '__kf_loop_1; }
                        cur_pf_entry = (((((((&raw mut (*(pf_sym_hist)).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset((idx2) as isize))) as *mut wma_pf_sym);
                        cur_idx_cnt = ((*(cur_pf_entry)).pf_sym).count;
                        cur_idx_last_ts = (*((*(cur_pf_entry)).pf_ev_ts).wrapping_offset((((((cur_idx_cnt) as i32)).wrapping_sub((1 as i32)))) as isize));
                        cur_idx_old_ts = (*((*(cur_pf_entry)).pf_ev_ts).wrapping_offset(((0 as i32)) as isize));
                        if ((((cur_idx_cnt) as i32)) > (((new_idx_cnt) as i32))) {
                            continue '__kf_loop_1;
                        }
                        if qdf_system_time_after_eq(cur_idx_last_ts, cur_time) {
                            continue '__kf_loop_1;
                        }
                        if ((((((cur_idx_cnt) as i32)) == (((new_idx_cnt) as i32)))) && ((((qdf_system_time_after_eq(cur_idx_old_ts, new_idx_old_ts)) as i32)) != 0)) {
                            continue '__kf_loop_1;
                        }
                        new_pf_idx = idx2;
                        new_idx_cnt = cur_idx_cnt;
                        new_idx_last_ts = cur_idx_last_ts;
                        new_idx_old_ts = cur_idx_old_ts;
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: add_sym
            3 => {
                new_pf_entry = (((((((&raw mut (*(pf_sym_hist)).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset((new_pf_idx) as isize))) as *mut wma_pf_sym);
                ((*(new_pf_entry)).pf_sym).symbol = ((*((*(pf_sym_list)).pf_sym).wrapping_offset((ev_lst_idx) as isize))).symbol;
                ((*(new_pf_entry)).pf_sym).count = ev_sym_cnt;
                {
                    idx2 = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx2; let __nv = (__old).wrapping_add(1); idx2 = __nv; __old }; }
                        if !(((((idx2) as i32)) < (((ev_sym_cnt) as i32)))) { break '__kf_loop_2; }
                        (*((*(new_pf_entry)).pf_ev_ts).wrapping_offset((idx2) as isize)) = cur_time;
                    }
                }
                { let __lp = ((&raw mut (*(pf_sym_list)).pending_pf_syms)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                ((*((*(pf_sym_list)).pf_sym).wrapping_offset((ev_lst_idx) as isize))).count = (0 as u8);
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_1
            4 => {
                { let __old = ev_lst_idx; let __nv = (__old).wrapping_add(1); ev_lst_idx = __nv; __old };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_1
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            6 => {
                { let __old = tbl_idx; let __nv = (__old).wrapping_add(1); tbl_idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            7 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3516
unsafe extern "C" fn wma_wow_pagefault_process_existing_syms(mut wma: *mut t_wma_handle, mut pf_sym_entry: *mut wma_pf_sym, mut ev_list: *mut wow_pf_wakeup_ev_data, mut cur_time: u64) {
    let mut ev_idx: u8 = 0 as u8;
    let mut add_idx: u8 = 0 as u8;
    let mut pf_th: u8 = 0 as u8;
    let mut tbl_sym_cnt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ev_sym_cnt: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pf_th = wlan_pmo_get_min_pagefault_wakeups_for_action((*(wma)).psoc);
                tbl_sym_cnt = (((&raw mut ((*(pf_sym_entry)).pf_sym).count)) as *mut u8);
                ev_idx = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((ev_idx) as i32)) < ((((*(ev_list)).num_pf_syms) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!(((*(ev_list)).pending_pf_syms) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!((((*((*(ev_list)).pf_sym).wrapping_offset((ev_idx) as isize))).count) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((((*((*(ev_list)).pf_sym).wrapping_offset((ev_idx) as isize))).symbol) != (((*(pf_sym_entry)).pf_sym).symbol)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                ev_sym_cnt = ((*((*(ev_list)).pf_sym).wrapping_offset((ev_idx) as isize))).count;
                if (((((((*(tbl_sym_cnt))) as i32)).wrapping_add(((ev_sym_cnt) as i32)))) >= (((pf_th) as i32))) {
                    qdf_mem_zero((((((((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *mut core::ffi::c_void), (((((((*(tbl_sym_cnt))) as u64)).wrapping_mul((8u64)))) as u32));
                    { let __lp = (tbl_sym_cnt) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((ev_sym_cnt) as i32)) as u8)); *__lp = __nv; __nv };
                    wma_wow_pagefault_add_sym_to_event(wma, (((&raw mut (*(pf_sym_entry)).pf_sym)) as *mut wow_pf_sym));
                    (*(tbl_sym_cnt)) = (0 as u8);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    add_idx = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = add_idx; let __nv = (__old).wrapping_add(1); add_idx = __nv; __old }; }
                        if !(((((add_idx) as i32)) < (((ev_sym_cnt) as i32)))) { break '__kf_loop_1; }
                        (*((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(({ let __lp = (tbl_sym_cnt) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = cur_time;
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: sym_handled
            2 => {
                { let __lp = ((&raw mut (*(ev_list)).pending_pf_syms)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                ((*((*(ev_list)).pf_sym).wrapping_offset((ev_idx) as isize))).count = (0 as u8);
                __kforge_lbl = 4; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = ev_idx; let __nv = (__old).wrapping_add(1); ev_idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3566
unsafe extern "C" fn wma_wow_pagefault_flush_ageout_entries(mut pf_sym_entry: *mut wma_pf_sym, mut cutoff_time: u64) {
    let mut entry_ts: u64 = 0 as u64;
    let mut cur_pf_count: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pf_ts_idx: u8 = 0 as u8;
    cur_pf_count = (((&raw mut ((*(pf_sym_entry)).pf_sym).count)) as *mut u8);
    {
        pf_ts_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pf_ts_idx; let __nv = (__old).wrapping_add(1); pf_ts_idx = __nv; __old }; }
            if !(((((pf_ts_idx) as i32)) < ((((*(cur_pf_count))) as i32)))) { break '__kf_loop_1; }
            entry_ts = (*((*(pf_sym_entry)).pf_ev_ts).wrapping_offset((pf_ts_idx) as isize));
            if qdf_system_time_before(cutoff_time, entry_ts) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((pf_ts_idx) as i32)) > ((0 as i32))) {
        { let __lp = (cur_pf_count) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub(((((pf_ts_idx) as i32)) as u8)); *__lp = __nv; __nv };
        qdf_mem_copy((((((((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *mut core::ffi::c_void), (((((((*(pf_sym_entry)).pf_ev_ts).wrapping_offset((pf_ts_idx) as isize))) as *mut u64)) as *const core::ffi::c_void), (((((((*(cur_pf_count))) as u64)).wrapping_mul((8u64)))) as u32));
        qdf_mem_zero((((((((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(((*(cur_pf_count))) as isize))) as *mut u64)) as *mut core::ffi::c_void), ((((((pf_ts_idx) as u64)).wrapping_mul((8u64)))) as u32));
    }
}

// source line 3592
unsafe extern "C" fn wma_wow_pagefault_parse_event(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut core::ffi::c_void, mut ev_len: u32, mut pf_sym_list: *mut wow_pf_wakeup_ev_data) -> u32 {
    let mut event_param: *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs);
    let mut cur_list_count: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pf_sym_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_idx: u8 = 0 as u8;
    let mut sym_idx: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut packet_len: u32 = 0 as u32;
    let mut symbol: u32 = 0 as u32;
    let mut pf_sym_count: u32 = 0 as u32;
    let mut tmp_pf_sym: wow_pf_sym = core::mem::zeroed::<wow_pf_sym>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                event_param = ((ev) as *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs);
                if (((((*(event_param)).num_wow_packet_buffer) as u64)) <= ((4u64))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wow packet buffer from FW %u\0".as_ptr()) as *const u8), ((b"wma_wow_pagefault_parse_event\0".as_ptr()) as *const u8), (*(event_param)).num_wow_packet_buffer);
                    return (((4 as i32)) as u32);
                }
                packet_len = (*((((*(event_param)).wow_packet_buffer) as *mut u32)));
                if (!((packet_len) != 0)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake event packet is empty\0".as_ptr()) as *const u8), ((b"wma_wow_pagefault_parse_event\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                if ((((packet_len) as u64)) > ((((((*(event_param)).num_wow_packet_buffer) as u64)).wrapping_sub((4u64))))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid packet_len from firmware, packet_len: %u, num_wow_packet_buffer: %u\0".as_ptr()) as *const u8), ((b"wma_wow_pagefault_parse_event\0".as_ptr()) as *const u8), packet_len, (*(event_param)).num_wow_packet_buffer);
                    return (((4 as i32)) as u32);
                }
                pf_sym_count = (({ let __a: u64 = ((packet_len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                { let __old = pf_sym_count; let __nv = (__old).wrapping_sub(1); pf_sym_count = __nv; __old };
                (*(pf_sym_list)).pf_sym = ((__qdf_mem_malloc(((((pf_sym_count) as u64)).wrapping_mul((8u64))), ((b"wma_wow_pagefault_parse_event\0".as_ptr()) as *const u8), (((3625 as i32)) as u32))) as *mut wow_pf_sym);
                if (!(!((*(pf_sym_list)).pf_sym).is_null())) {
                    return (((2 as i32)) as u32);
                }
                pf_sym_addr = ((*(event_param)).wow_packet_buffer).wrapping_offset(((8 as u64)) as isize);
                cur_list_count = (((&raw mut (*(pf_sym_list)).num_pf_syms)) as *mut u8);
                buf_idx = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((buf_idx) as u32)) < (pf_sym_count)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                symbol = (*(((pf_sym_addr) as *mut u32)));
                if (((!((symbol) != 0))) || (((symbol) == (((((1 as i32)).wrapping_neg()) as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    sym_idx = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sym_idx; let __nv = (__old).wrapping_add(1); sym_idx = __nv; __old }; }
                        if !(((((sym_idx) as i32)) < ((((*(cur_list_count))) as i32)))) { break '__kf_loop_1; }
                        if ((((*((*(pf_sym_list)).pf_sym).wrapping_offset((sym_idx) as isize))).symbol) == (symbol)) {
                            { let __lp = ((&raw mut ((*((*(pf_sym_list)).pf_sym).wrapping_offset((sym_idx) as isize))).count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                    }
                }
                ((*((*(pf_sym_list)).pf_sym).wrapping_offset(((*(cur_list_count))) as isize))).symbol = symbol;
                { let __lp = ((&raw mut ((*((*(pf_sym_list)).pf_sym).wrapping_offset(((*(cur_list_count))) as isize))).count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = (cur_list_count) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: iter_next_sym
            2 => {
                { let __old = pf_sym_addr; let __nv = __old.wrapping_offset(((4u64)) as isize); pf_sym_addr = __nv; __nv };
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = buf_idx; let __nv = (__old).wrapping_add(1); buf_idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                (*(pf_sym_list)).pending_pf_syms = (*(cur_list_count));
                {
                    sym_idx = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = sym_idx; let __nv = (__old).wrapping_add(1); sym_idx = __nv; __old }; }
                        if !(((((sym_idx) as i32)) < ((((*(cur_list_count))) as i32)))) { break '__kf_loop_2; }
                        {
                            i = ((((((sym_idx) as i32)).wrapping_add((1 as i32)))) as u8);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((((*(cur_list_count))) as i32)))) { break '__kf_loop_3; }
                                if ((((((*((*(pf_sym_list)).pf_sym).wrapping_offset((i) as isize))).count) as i32)) <= (((((*((*(pf_sym_list)).pf_sym).wrapping_offset((sym_idx) as isize))).count) as i32))) {
                                    continue '__kf_loop_3;
                                }
                                (tmp_pf_sym).symbol = ((*((*(pf_sym_list)).pf_sym).wrapping_offset((sym_idx) as isize))).symbol;
                                (tmp_pf_sym).count = ((*((*(pf_sym_list)).pf_sym).wrapping_offset((sym_idx) as isize))).count;
                                ((*((*(pf_sym_list)).pf_sym).wrapping_offset((sym_idx) as isize))).symbol = ((*((*(pf_sym_list)).pf_sym).wrapping_offset((i) as isize))).symbol;
                                ((*((*(pf_sym_list)).pf_sym).wrapping_offset((sym_idx) as isize))).count = ((*((*(pf_sym_list)).pf_sym).wrapping_offset((i) as isize))).count;
                                ((*((*(pf_sym_list)).pf_sym).wrapping_offset((i) as isize))).symbol = (tmp_pf_sym).symbol;
                                ((*((*(pf_sym_list)).pf_sym).wrapping_offset((i) as isize))).count = (tmp_pf_sym).count;
                            }
                        }
                    }
                }
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 3681
unsafe extern "C" fn wma_wow_pagefault_handle_ssr_action(mut wma: *mut t_wma_handle) {
    let mut status: u32 = 0 as u32;
    let mut cur_count: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pf_thresh: u8 = 0 as u8;
    let mut cur_time: u64 = 0 as u64;
    let mut cutoff_time: u64 = 0 as u64;
    let mut pf_wakeup_intv: u32 = 0 as u32;
    let mut pf_sym_entry: *mut wma_pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym);
    cur_time = qdf_get_system_uptime();
    pf_wakeup_intv = wlan_pmo_get_interval_for_pagefault_wakeup_counts((*(wma)).psoc);
    pf_thresh = wlan_pmo_get_min_pagefault_wakeups_for_action((*(wma)).psoc);
    cutoff_time = ((cur_time).wrapping_sub(qdf_system_msecs_to_ticks(pf_wakeup_intv)));
    pf_sym_entry = (((((((&raw mut ((*(wma)).wma_pf_hist).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset(((0 as i32)) as isize))) as *mut wma_pf_sym);
    cur_count = (((&raw mut ((*(pf_sym_entry)).pf_sym).count)) as *mut u8);
    if ((cutoff_time) < (cur_time)) {
        wma_wow_pagefault_flush_ageout_entries(pf_sym_entry, cutoff_time);
    }
    (*((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(({ let __lp = (cur_count) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = cur_time;
    if (((((*(cur_count))) as i32)) < (((pf_thresh) as i32))) {
        return;
    }
    status = wma_wow_pagefault_action_cb((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        { let __lp = (cur_count) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        qdf_mem_copy((((((((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *mut core::ffi::c_void), (((((((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(((1 as i32)) as isize))) as *mut u64)) as *const core::ffi::c_void), (((((((*(cur_count))) as u64)).wrapping_mul((8u64)))) as u32));
        qdf_mem_zero((((((((*(pf_sym_entry)).pf_ev_ts).wrapping_offset(((*(cur_count))) as isize))) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
    }
}

// source line 3721
unsafe extern "C" fn wma_wow_wakeup_pagefault_notify(mut wma: *mut t_wma_handle, mut ev: *mut core::ffi::c_void, mut ev_len: u32) {
    let mut status: u32 = 0 as u32;
    let mut pf_wakeup_intv: u32 = 0 as u32;
    let mut cur_time: u64 = 0 as u64;
    let mut cutoff_time: u64 = 0 as u64;
    let mut pf_sym_entry: *mut wma_pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym);
    let mut pf_sym_hist: *mut wma_pf_sym_hist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym_hist);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pf_tbl_idx: u8 = 0 as u8;
    let mut pf_sym_list: wow_pf_wakeup_ev_data = core::mem::zeroed::<wow_pf_wakeup_ev_data>();
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    '__lbl_send_event: {
        pf_sym_hist = (((&raw mut (*(wma)).wma_pf_hist)) as *mut wma_pf_sym_hist);
        psoc = (*(wma)).psoc;
        pf_sym_list = { let mut __init: wow_pf_wakeup_ev_data = core::mem::zeroed();
__init.pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wow_pf_sym);
__init };
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_wow_wakeup_pagefault_notify\0".as_ptr()) as *const u8))) as *mut mac_context);
        if (!(!(mac).is_null())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"MAC context NULL\0".as_ptr()) as *const u8));
            return;
        }
        if wlan_pmo_no_op_on_page_fault(psoc) {
            return;
        }
        if wmi_get_runtime_pm_inprogress((((*(wma)).wmi_handle) as *mut wmi_unified)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Ignore run time pm wakeup\0".as_ptr()) as *const u8));
            return;
        }
        if (!((((*(mac)).sme).pagefault_action_cb).is_some())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL pagefault action cb\0".as_ptr()) as *const u8));
            return;
        }
        if wlan_pmo_enable_ssr_on_page_fault(psoc) {
            wma_wow_pagefault_handle_ssr_action(wma);
            return;
        }
        cur_time = qdf_get_monotonic_boottime();
        pf_wakeup_intv = wlan_pmo_get_interval_for_pagefault_wakeup_counts(psoc);
        cutoff_time = ((cur_time).wrapping_sub(((((pf_wakeup_intv).wrapping_mul((((1000 as i32)) as u32)))) as u64)));
        status = wma_wow_pagefault_parse_event(psoc, ev, ev_len, (((&raw mut (pf_sym_list))) as *mut wow_pf_wakeup_ev_data));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed during page fault payload parse\0".as_ptr()) as *const u8));
            return;
        }
        qdf_spinlock_acquire((((&raw mut (*(pf_sym_hist)).lock)) as *mut qdf_spinlock));
        {
            pf_tbl_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pf_tbl_idx; let __nv = (__old).wrapping_add(1); pf_tbl_idx = __nv; __old }; }
                if !(((((pf_tbl_idx) as i32)) < ((50 as i32)))) { break '__kf_loop_1; }
                pf_sym_entry = (((((((&raw mut (*(pf_sym_hist)).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset((pf_tbl_idx) as isize))) as *mut wma_pf_sym);
                if ((cutoff_time) < (cur_time)) {
                    wma_wow_pagefault_flush_ageout_entries(pf_sym_entry, cutoff_time);
                }
                wma_wow_pagefault_process_existing_syms(wma, pf_sym_entry, (((&raw mut (pf_sym_list))) as *mut wow_pf_wakeup_ev_data), cur_time);
                if (!(((pf_sym_list).pending_pf_syms) != 0)) {
                    break '__lbl_send_event;
                }
            }
        }
        wma_wow_pagefault_add_new_sym_from_event(wma, (((&raw mut (pf_sym_list))) as *mut wow_pf_wakeup_ev_data), cur_time);
    } // label: send_event
    if ((*(pf_sym_hist)).pf_notify_buf_len) != 0 {
        wma_wow_pagefault_action_cb((((*(pf_sym_hist)).pf_notify_buf_ptr) as *mut core::ffi::c_void));
        (*(pf_sym_hist)).pf_notify_buf_len = (0 as u32);
    }
    qdf_spinlock_release((((&raw mut (*(pf_sym_hist)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free((((pf_sym_list).pf_sym) as *mut core::ffi::c_void));
    (pf_sym_list).pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wow_pf_sym);
}

// source line 3808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_wow_wakeup_host_event(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut event_param: *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs);
    let mut wake_info: *mut wow_event_info_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wow_event_info_s);
    if (((!(!(wma).is_null()))) || ((!(!((*(wma)).psoc).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    event_param = ((event) as *mut WMI_WOW_WAKEUP_HOST_EVENTID_param_tlvs);
    if (!(!(event_param).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake event data is null\0".as_ptr()) as *const u8), ((b"wma_wow_wakeup_host_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wake_info = (*(event_param)).fixed_param;
    if (((*(wake_info)).vdev_id) >= ((((*(wma)).max_bssid) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_wow_wakeup_host_event\0".as_ptr()) as *const u8), (*(wake_info)).vdev_id);
        return ((22 as i32)).wrapping_neg();
    }
    wma_wake_event_log_reason(wma, wake_info);
    if (((*(wake_info)).wake_reason) == ((58 as i32))) {
        wma_wow_wakeup_pagefault_notify(wma, ((event) as *mut core::ffi::c_void), len);
    }
    if (((*(wake_info)).wake_reason) == ((64 as i32))) {
        hif_rtpm_set_autosuspend_delay((1200 as i32));
    }
    ucfg_pmo_psoc_wakeup_host_event_received((*(wma)).psoc);
    wma_print_wow_stats(wma, wake_info);
    if is_piggybacked_event((*(wake_info)).wake_reason) {
        errno = wma_wake_event_piggybacked(wma, event_param, len);
    } else {
        if !((*(event_param)).wow_packet_buffer).is_null() {
            errno = wma_wake_event_packet(wma, event_param, len);
        } else {
            errno = wma_wake_event_no_payload(wma, event_param, len);
        }
    }
    wma_inc_wow_stats(wma, wake_info);
    wma_print_wow_stats(wma, wake_info);
    wma_acquire_wow_wakelock(wma, (*(wake_info)).wake_reason);
    return errno;
}

// source line 3890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_d0_wow_disable_ack_event(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    return (0 as i32);
}

// source line 3904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pdev_resume_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"Received PDEV resume event\0".as_ptr()) as *const u8));
    ucfg_pmo_psoc_wakeup_host_event_received((*(wma)).psoc);
    return (0 as i32);
}

// source line 3922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_del_ts_req(mut wma: *mut t_wma_handle, mut msg: *mut del_ts_params) {
    if (!(wma_is_vdev_valid((((*(msg)).sessionId) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id:%d is not active \0".as_ptr()) as *const u8), ((b"wma_del_ts_req\0".as_ptr()) as *const u8), (((*(msg)).sessionId) as i32));
        __qdf_mem_free(((msg) as *mut core::ffi::c_void));
        return;
    }
    if (wmi_unified_del_ts_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (*(msg)).sessionId, (((if (((((((*(msg)).userPrio) as i32)) == ((0 as i32)))) || ((((((*(msg)).userPrio) as i32)) == ((3 as i32))))) { (0 as i32) } else { (if (((((((*(msg)).userPrio) as i32)) == ((1 as i32)))) || ((((((*(msg)).userPrio) as i32)) == ((2 as i32))))) { (1 as i32) } else { (if (((((((*(msg)).userPrio) as i32)) == ((4 as i32)))) || ((((((*(msg)).userPrio) as i32)) == ((5 as i32))))) { (2 as i32) } else { (3 as i32) }) }) })) as u8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to send vdev DELTS command\0".as_ptr()) as *const u8), ((b"wma_del_ts_req\0".as_ptr()) as *const u8));
    }
    if (((((*(msg)).setRICparams) as i32)) == ((1 as i32))) {
        wma_set_ric_req(wma, ((msg) as *mut core::ffi::c_void), (0 as u8));
    }
    __qdf_mem_free(((msg) as *mut core::ffi::c_void));
}

// source line 3942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_aggr_qos_req(mut wma: *mut t_wma_handle, mut aggr_qos_rsp_msg: *mut aggr_add_ts_param) {
    if (!(wma_is_vdev_valid((((*(aggr_qos_rsp_msg)).vdev_id) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id:%d is not active \0".as_ptr()) as *const u8), ((b"wma_aggr_qos_req\0".as_ptr()) as *const u8), (((*(aggr_qos_rsp_msg)).vdev_id) as i32));
        return;
    }
    wmi_unified_aggr_qos_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), aggr_qos_rsp_msg);
    wma_send_msg_high_priority(wma, (((4238 as i32)) as u16), ((aggr_qos_rsp_msg) as *mut core::ffi::c_void), (0 as u32));
}

// source line 3962
unsafe extern "C" fn wma_set_tsm_interval(mut req: *mut add_ts_param) -> u32 {
    let mut interval_milliseconds: u32 = (({ let __a: i32 = (((((*(req)).tsm_interval) as i32)).wrapping_mul((1024 as i32))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    cdp_tx_set_compute_interval(((__cds_get_context((((71 as i32)) as u32), ((b"wma_set_tsm_interval\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), interval_milliseconds);
    return (0 as u32);
}

// source line 3993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_add_ts_req(mut wma: *mut t_wma_handle, mut msg: *mut add_ts_param) {
    let mut cmd: add_ts_param = { let mut __init: add_ts_param = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    (*(msg)).status = (0 as u32);
    if ((wma_set_tsm_interval(msg)) == ((0 as u32))) {
        (cmd).vdev_id = (*(msg)).vdev_id;
        mac_ts_info_tfc::__bf_set_userPrio((((&raw mut (*(((&raw mut ((cmd).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), (((if ((((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*(msg)).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((0 as i32)))) || (((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*(msg)).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((3 as i32))))) { (0 as i32) } else { (if ((((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*(msg)).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((1 as i32)))) || (((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*(msg)).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((2 as i32))))) { (1 as i32) } else { (if ((((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*(msg)).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((4 as i32)))) || (((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*(msg)).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((5 as i32))))) { (2 as i32) } else { (3 as i32) }) }) })) as u16));
        core::ptr::write_unaligned(((&raw mut ((cmd).tspec).mediumTime)) as *mut u16, core::ptr::read_unaligned(((&raw mut ((*(msg)).tspec).mediumTime)) as *const u16));
        if (wmi_unified_add_ts_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (cmd))) as *mut add_ts_param))) != 0 {
            (*(msg)).status = (((16 as i32)) as u32);
        }
        if (*(msg)).set_ric_params {
            wma_set_ric_req(wma, ((msg) as *mut core::ffi::c_void), (((1 as i32)) as u8));
        }
    }
    wma_send_msg_high_priority(wma, (((4188 as i32)) as u16), ((msg) as *mut core::ffi::c_void), (0 as u32));
}

// source line 4031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_tsm_stats_req(mut wma_handler: *mut t_wma_handle, mut pTsmStatsMsg: *mut core::ffi::c_void) -> u32 {
    let mut counter: u8 = 0 as u8;
    let mut queue_delay_microsec: u32 = (0 as u32);
    let mut tx_delay_microsec: u32 = (0 as u32);
    let mut packet_count: u16 = (0 as u16);
    let mut packet_loss_count: u16 = (0 as u16);
    let mut pTsmMetric: *mut sAniTrafStrmMetrics = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniTrafStrmMetrics);
    let mut pStats: *mut sAniGetTsmStatsReq = ((pTsmStatsMsg) as *mut sAniGetTsmStatsReq);
    let mut pTsmRspParams: *mut sAniGetTsmStatsRsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniGetTsmStatsRsp);
    let mut tid: i32 = (((*(pStats)).tid) as i32);
    let mut bin_values: [u16; 6] = { let mut __init: [u16; 6] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_process_tsm_stats_req\0".as_ptr()) as *const u8));
    cdp_tx_delay(((soc) as *mut cdp_soc_t), (0 as u8), (((&raw mut (queue_delay_microsec))) as *mut u32), (((&raw mut (tx_delay_microsec))) as *mut u32), tid);
    cdp_tx_delay_hist(((soc) as *mut cdp_soc_t), (0 as u8), (((&raw mut (bin_values))) as *mut u16), tid);
    cdp_tx_packet_count(((soc) as *mut cdp_soc_t), (0 as u8), (((&raw mut (packet_count))) as *mut u16), (((&raw mut (packet_loss_count))) as *mut u16), tid);
    pTsmRspParams = ((__qdf_mem_malloc((56u64), ((b"wma_process_tsm_stats_req\0".as_ptr()) as *const u8), (((4063 as i32)) as u32))) as *mut sAniGetTsmStatsRsp);
    if (!(!(pTsmRspParams).is_null())) {
        {
            {
            }
        }
        __qdf_mem_free(pTsmStatsMsg);
        return (((2 as i32)) as u32);
    }
    qdf_copy_macaddr((((&raw mut (*(pTsmRspParams)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(pStats)).bssId)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (*(pTsmRspParams)).rc = (((16 as i32)) as u32);
    (*(pTsmRspParams)).tsmStatsReq = ((pStats) as *mut core::ffi::c_void);
    pTsmMetric = (((&raw mut (*(pTsmRspParams)).tsmMetrics)) as *mut sAniTrafStrmMetrics);
    (*(pTsmMetric)).UplinkPktQueueDly = ((queue_delay_microsec) as u16);
    {
        counter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old }; }
            if !(((((counter) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pTsmMetric)).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset((counter) as isize)) = (*((((&raw mut (bin_values))) as *mut u16)).wrapping_offset((counter) as isize));
        }
    }
    (*(pTsmMetric)).UplinkPktTxDly = tx_delay_microsec;
    (*(pTsmMetric)).UplinkPktLoss = packet_loss_count;
    (*(pTsmMetric)).UplinkPktCount = packet_count;
    wma_send_msg(wma_handler, (((4261 as i32)) as u16), ((pTsmRspParams) as *mut core::ffi::c_void), (0 as u32));
    return (0 as u32);
}

// source line 4103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_mcbc_set_filter_req(mut wma_handle: *mut t_wma_handle, mut mcbc_param: *mut sSirRcvFltMcAddrList) -> u32 {
    return (0 as u32);
}

// source line 4116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_add_periodic_tx_ptrn_ind(mut handle: *mut core::ffi::c_void, mut pattern: *mut sSirAddPeriodicTxPtrn) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut params_ptr: *mut periodic_tx_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut periodic_tx_pattern);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_process_add_periodic_tx_ptrn_ind\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_process_add_periodic_tx_ptrn_ind\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (wma_find_vdev_id_by_addr(wma_handle, (((&raw mut ((*(pattern)).mac_address).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find vdev id for %pM\0".as_ptr()) as *const u8), ((b"wma_process_add_periodic_tx_ptrn_ind\0".as_ptr()) as *const u8), (((&raw mut ((*(pattern)).mac_address).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    params_ptr = ((__qdf_mem_malloc((1552u64), ((b"wma_process_add_periodic_tx_ptrn_ind\0".as_ptr()) as *const u8), (((4140 as i32)) as u32))) as *mut periodic_tx_pattern);
    if (!(!(params_ptr).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(params_ptr)).ucPtrnId = (*(pattern)).ucPtrnId;
    (*(params_ptr)).ucPtrnSize = (*(pattern)).ucPtrnSize;
    (*(params_ptr)).usPtrnIntervalMs = (*(pattern)).usPtrnIntervalMs;
    qdf_mem_copy((((((&raw mut (*(params_ptr)).mac_address)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(pattern)).mac_address)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(params_ptr)).ucPattern)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pattern)).ucPattern)) as *mut u8)) as *const core::ffi::c_void), (((*(params_ptr)).ucPtrnSize) as u32));
    status = wmi_unified_process_add_periodic_tx_ptrn_cmd(wmi_handle, params_ptr, vdev_id);
    __qdf_mem_free(((params_ptr) as *mut core::ffi::c_void));
    return status;
}

// source line 4166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_del_periodic_tx_ptrn_ind(mut handle: *mut core::ffi::c_void, mut pDelPeriodicTxPtrnParams: *mut sSirDelPeriodicTxPtrn) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut vdev_id: u8 = 0 as u8;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_process_del_periodic_tx_ptrn_ind\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_process_del_periodic_tx_ptrn_ind\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (wma_find_vdev_id_by_addr(wma_handle, (((&raw mut ((*(pDelPeriodicTxPtrnParams)).mac_address).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find vdev id for %pM\0".as_ptr()) as *const u8), ((b"wma_process_del_periodic_tx_ptrn_ind\0".as_ptr()) as *const u8), (((&raw mut ((*(pDelPeriodicTxPtrnParams)).mac_address).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_process_del_periodic_tx_ptrn_cmd(wmi_handle, vdev_id, (*(pDelPeriodicTxPtrnParams)).ucPtrnId);
}

// source line 4206
unsafe extern "C" fn wma_stats_ext_req_vdev_id_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut bitmap: *mut u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u32 = 0 as u32;
    let mut connected_links_bitmap: u32 = 0 as u32;
    let mut connected_vdev_id: u8 = 0 as u8;
    '__lbl_end: {
        connected_links_bitmap = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((8 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_stats_ext_req_vdev_id_bitmap\0".as_ptr()) as *const u8), vdev_id);
            return;
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        if (!(!(mlo_dev_ctx).is_null())) {
            break '__lbl_end;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                link_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if (!(!(link_vdev).is_null())) {
                    continue '__kf_loop_1;
                }
                connected_vdev_id = wlan_vdev_get_id(link_vdev);
                if wlan_cm_is_vdev_connected(link_vdev) {
                    { let __old = connected_links_bitmap; let __nv = (__old | ((((((1 as u64)) << ((((connected_vdev_id) as i32)) as u32))) as u32))); connected_links_bitmap = __nv; __nv };
                }
            }
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"mlo connected links bitmap[0x%x]\0".as_ptr()) as *const u8), connected_links_bitmap);
        (*(bitmap)) = connected_links_bitmap;
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
}

// source line 4249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_stats_ext_req(mut wma_ptr: *mut core::ffi::c_void, mut preq: *mut sStatsExtRequest) -> u32 {
    let mut wma: *mut t_wma_handle = ((wma_ptr) as *mut t_wma_handle);
    let mut params: *mut stats_ext_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_ext_params);
    let mut params_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is NULL\0".as_ptr()) as *const u8), ((b"wma_stats_ext_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    params_len = (((12u64)).wrapping_add((((*(preq)).request_data_len) as u64)));
    params = ((__qdf_mem_malloc(params_len, ((b"wma_stats_ext_req\0".as_ptr()) as *const u8), (((4262 as i32)) as u32))) as *mut stats_ext_params);
    if (!(!(params).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(params)).vdev_id = (*(preq)).vdev_id;
    (*(params)).request_data_len = (*(preq)).request_data_len;
    if (((*(preq)).request_data_len) > ((0 as u32))) {
        qdf_mem_copy((((((&raw mut (*(params)).request_data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(preq)).request_data)) as *mut u8)) as *const core::ffi::c_void), (*(params)).request_data_len);
    }
    wma_stats_ext_req_vdev_id_bitmap((*(wma)).psoc, (*(params)).vdev_id, (((&raw mut (*(params)).vdev_id_bitmap)) as *mut u32));
    status = wmi_unified_stats_ext_req_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), params);
    __qdf_mem_free(((params) as *mut core::ffi::c_void));
    return status;
}

// source line 4515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_sar_rsp_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"handle:%pK event:%pK len:%u\0".as_ptr()) as *const u8), handle, event, len);
    wma_handle = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma_handle, ((b"wma_sar_rsp_evt_handler\0".as_ptr()) as *const u8))) != 0 {
        return (4 as i32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_sar_rsp_evt_handler\0".as_ptr()) as *const u8))) != 0 {
        return (4 as i32);
    }
    status = wmi_unified_extract_sar2_result_event(((wmi_handle) as *mut core::ffi::c_void), event, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Event extract failure: %d\0".as_ptr()) as *const u8), ((b"wma_sar_rsp_evt_handler\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_ch_avoid_update_req(mut wma_handle: *mut t_wma_handle, mut ch_avoid_update_req: *mut sSirChAvoidUpdateReq) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_process_ch_avoid_update_req\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_process_ch_avoid_update_req\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    if (!(!(ch_avoid_update_req).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch_avoid_update_req is NULL\0".as_ptr()) as *const u8), ((b"wma_process_ch_avoid_update_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA --> WMI_CHAN_AVOID_UPDATE\0".as_ptr()) as *const u8));
    status = wmi_unified_process_ch_avoid_update_cmd(wmi_handle);
    if (((0 as u32)) != (status)) {
        return status;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA --> WMI_CHAN_AVOID_UPDATE sent through WMI\0".as_ptr()) as *const u8));
    return status;
}

// source line 4579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_regdomain_info_to_fw(mut reg_dmn: u32, mut regdmn2G: u16, mut regdmn5G: u16, mut ctl2G: u8, mut ctl5G: u8) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_send_regdomain_info_to_fw\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut cck_mask_val: i32 = (0 as i32);
    let mut pdev_param: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"reg_dmn: %d regdmn2g: %d regdmn5g :%d ctl2g: %d ctl5g: %d\0".as_ptr()) as *const u8), reg_dmn, ((regdmn2G) as i32), ((regdmn5G) as i32), ((ctl2G) as i32), ((ctl5G) as i32));
    if (!(!(wma).is_null())) {
        return;
    }
    status = wmi_unified_send_regdomain_info_to_fw_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), reg_dmn, regdmn2G, regdmn5G, ctl2G, ctl5G);
    if ((status) == ((((2 as i32)) as u32))) {
        return;
    }
    if ((((((((reg_dmn) & ((((!((32768 as i32)))) as u32)))) == ((((4015 as i32)) as u32)))) || (((((reg_dmn) & ((((!((32768 as i32)))) as u32)))) == ((((410 as i32)) as u32)))))) && ((((1 as i32)) == ((((*(wma)).tx_chain_mask_cck) as i32))))) {
        cck_mask_val = (1 as i32);
    }
    { let __old = cck_mask_val; let __nv = (__old | ((((((*(wma)).self_gen_frm_pwr) as i32)) << (((16 as i32)) as u32)))); cck_mask_val = __nv; __nv };
    (pdev_param).param_id = (((76 as i32)) as u32);
    (pdev_param).param_value = ((cck_mask_val) as u32);
    ret = wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (pdev_param))) as *mut pdev_params), (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set PDEV tx_chain_mask_cck %d\0".as_ptr()) as *const u8), ((b"wma_send_regdomain_info_to_fw\0".as_ptr()) as *const u8), ret);
    }
}

// source line 4625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_tdls_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    return (0 as i32);
}

// source line 4638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_tdls_peer_state(mut handle: *mut core::ffi::c_void, mut peer_state: *mut tdls_peer_update_state) -> i32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut i: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut peer_cap: *mut tdls_peer_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_params);
    let mut ret: i32 = 0 as i32;
    let mut ch_mhz: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ch_mhz_len: u64 = 0 as u64;
    let mut restore_last_peer: bool = false;
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    '__lbl_end_tdls_peer_state: {
        wma_handle = ((handle) as *mut t_wma_handle);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8));
        ret = (0 as i32);
        ch_mhz = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        restore_last_peer = ((0 as i32)) != 0;
        if (__wma_validate_handle(wma_handle, ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8))) != 0 {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end_tdls_peer_state;
        }
        wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
        if (__wmi_validate_handle(wmi_handle, ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8))) != 0 {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end_tdls_peer_state;
        }
        if (!(!(soc).is_null())) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end_tdls_peer_state;
        }
        if wlan_cm_is_roam_sync_in_progress((*(wma_handle)).psoc, (((*(peer_state)).vdev_id) as u8)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roaming in progress, reject peer update cmd!\0".as_ptr()) as *const u8), ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end_tdls_peer_state;
        }
        if (!(wma_objmgr_peer_exist(wma_handle, (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer:%pMdoesn't exist\0".as_ptr()) as *const u8), ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8), (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end_tdls_peer_state;
        }
        peer_cap = (((&raw mut (*(peer_state)).peer_cap)) as *mut tdls_peer_params);
        if (((((1 as i32)) as u32)) != ((*(peer_state)).peer_state)) {
            qdf_mem_zero(((peer_cap) as *mut core::ffi::c_void), (((1072u64)) as u32));
        }
        if ((*(peer_cap)).peer_chanlen) != 0 {
            ch_mhz_len = (((4u64)).wrapping_mul((((*(peer_cap)).peer_chanlen) as u64)));
            ch_mhz = ((__qdf_mem_malloc(ch_mhz_len, ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8), (((4692 as i32)) as u32))) as *mut u32);
            if (!(!(ch_mhz).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_end_tdls_peer_state;
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((i) < ((((*(peer_cap)).peer_chanlen) as u32)))) { break '__kf_loop_1; }
                    (*(ch_mhz).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(peer_cap)).peer_chan)) as *mut tdls_ch_params)).wrapping_offset((i) as isize))).ch_freq;
                }
            }
        }
        cdp_peer_set_tdls_offchan_enabled(((soc) as *mut cdp_soc_t), (((*(peer_state)).vdev_id) as u8), (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), (!((!(((*(peer_cap)).peer_off_chan_support) != 0)))));
        if (wmi_unified_update_tdls_peer_state_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), peer_state, ch_mhz)) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send tdls peer update state command\0".as_ptr()) as *const u8), ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8));
            ret = ((5 as i32)).wrapping_neg();
        }
        if (((((2 as i32)) as u32)) == ((*(peer_state)).peer_state)) {
            restore_last_peer = cdp_peer_is_vdev_restore_last_peer(((soc) as *mut cdp_soc_t), (((*(peer_state)).vdev_id) as u8), (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8));
            __qdf_trace_noop((((54 as i32)) as u32), ((b"calling wma_remove_peer for peer %pM vdevId: %d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), (*(peer_state)).vdev_id);
            qdf_status = wma_remove_peer(wma_handle, (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), (((*(peer_state)).vdev_id) as u8), ((0 as i32)) != 0);
            if (((0 as u32)) != (qdf_status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_remove_peer failed\0".as_ptr()) as *const u8), ((b"wma_update_tdls_peer_state\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
            }
            cdp_peer_update_last_real_peer(((soc) as *mut cdp_soc_t), (0 as u8), (((*(peer_state)).vdev_id) as u8), restore_last_peer);
        }
        if (((((1 as i32)) as u32)) == ((*(peer_state)).peer_state)) {
            cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), (((3 as i32)) as u32));
        }
    } // label: end_tdls_peer_state
    if !(ch_mhz).is_null() {
        __qdf_mem_free(((ch_mhz) as *mut core::ffi::c_void));
    }
    if !(peer_state).is_null() {
        __qdf_mem_free(((peer_state) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 4759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_cfg_action_frm_tb_ppdu(mut wma: *mut t_wma_handle, mut cfg_info: *mut cfg_action_frm_tb_ppdu) -> u32 {
    let mut cmd: cfg_action_frm_tb_ppdu_param = { let mut __init: cfg_action_frm_tb_ppdu_param = core::mem::zeroed();
__init.cfg = (0 as u32);
__init };
    if (__wma_validate_handle(wma, ((b"wma_process_cfg_action_frm_tb_ppdu\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    (cmd).frm_len = (((*(cfg_info)).frm_len) as u32);
    (cmd).cfg = (((*(cfg_info)).cfg) as u32);
    (cmd).data = (*(cfg_info)).data;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"cfg: %d, frm_len: %d\0".as_ptr()) as *const u8), (((*(cfg_info)).cfg) as i32), (((*(cfg_info)).frm_len) as i32));
    return wmi_unified_cfg_action_frm_tb_ppdu_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (cmd))) as *mut cfg_action_frm_tb_ppdu_param));
}

// source line 4787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_set_ie_info(mut wma: *mut t_wma_handle, mut ie_info: *mut vdev_ie_info) -> u32 {
    let mut interface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut cmd: vdev_ie_info_param = { let mut __init: vdev_ie_info_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if (((!(!(ie_info).is_null()))) || ((!(!(wma).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input pointer is NULL\0".as_ptr()) as *const u8), ((b"wma_process_set_ie_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(ie_info)).length) <= ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid IE length\0".as_ptr()) as *const u8), ((b"wma_process_set_ie_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(wma_is_vdev_valid((*(ie_info)).vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is not active\0".as_ptr()) as *const u8), ((b"wma_process_set_ie_info\0".as_ptr()) as *const u8), (*(ie_info)).vdev_id);
        return (((4 as i32)) as u32);
    }
    interface = (((((*(wma)).interfaces).wrapping_offset(((*(ie_info)).vdev_id) as isize))) as *mut wma_txrx_node);
    (cmd).vdev_id = (*(ie_info)).vdev_id;
    (cmd).ie_id = (*(ie_info)).ie_id;
    (cmd).length = (*(ie_info)).length;
    (cmd).band = (*(ie_info)).band;
    (cmd).data = (*(ie_info)).data;
    (cmd).ie_source = (0 as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev id: %d, ie_id: %d, band: %d, len: %d\0".as_ptr()) as *const u8), (*(ie_info)).vdev_id, (*(ie_info)).ie_id, (*(ie_info)).band, (*(ie_info)).length);
    qdf_trace_hex_dump((((54 as i32)) as u32), (((8 as i32)) as u32), (((*(ie_info)).data) as *mut core::ffi::c_void), (((*(ie_info)).length) as i32));
    return wmi_unified_process_set_ie_info_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (cmd))) as *mut vdev_ie_info_param));
}

// source line 4836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_apf_caps_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_BPF_CAPABILIY_INFO_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_BPF_CAPABILIY_INFO_EVENTID_param_tlvs);
    let mut event: *mut wmi_bpf_capability_info_evt_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_capability_info_evt_s);
    let mut apf_get_offload: *mut sir_apf_get_offload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_apf_get_offload);
    let mut pmac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_get_apf_caps_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(pmac).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(pmac)).sme).apf_get_offload_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback not registered\0".as_ptr()) as *const u8), ((b"wma_get_apf_caps_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((cmd_param_info) as *mut WMI_BPF_CAPABILIY_INFO_EVENTID_param_tlvs);
    event = (*(param_buf)).fixed_param;
    apf_get_offload = ((__qdf_mem_malloc((12u64), ((b"wma_get_apf_caps_event_handler\0".as_ptr()) as *const u8), (((4855 as i32)) as u32))) as *mut sir_apf_get_offload);
    if (!(!(apf_get_offload).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(apf_get_offload)).apf_version = (*(event)).bpf_version;
    (*(apf_get_offload)).max_apf_filters = (*(event)).max_bpf_filters;
    (*(apf_get_offload)).max_bytes_for_apf_inst = (*(event)).max_bytes_for_bpf_inst;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"APF capabilities version: %d max apf filter size: %d\0".as_ptr()) as *const u8), (*(apf_get_offload)).apf_version, (*(apf_get_offload)).max_bytes_for_apf_inst);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"sending apf capabilities event to hdd\0".as_ptr()) as *const u8));
    ((((*(pmac)).sme).apf_get_offload_cb).unwrap_unchecked())(((*(pmac)).sme).apf_get_offload_context, apf_get_offload);
    __qdf_mem_free(((apf_get_offload) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_apf_capabilities(mut wma: *mut t_wma_handle) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut cmd: *mut wmi_bpf_get_capability_cmd_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_get_capability_cmd_s);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_get_apf_capabilities\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_get_apf_capabilities\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!(wmi_service_enabled(wmi_handle, (((109 as i32)) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: APF cababilities feature bit not enabled\0".as_ptr()) as *const u8), ((b"wma_get_apf_capabilities\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    len = (((8u64)) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"wma_get_apf_capabilities\0".as_ptr()) as *const u8), (((4896 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut wmi_bpf_get_capability_cmd_s);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (29097988 as u32);
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((221185 as i32)) as u32), ((b"wma_get_apf_capabilities\0".as_ptr()) as *const u8), (((4908 as i32)) as u32))) != 0 {
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return status;
}

// source line 4915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_apf_instructions(mut wma: *mut t_wma_handle, mut apf_set_offload: *mut sir_apf_set_offload) -> u32 {
    let mut cmd: *mut wmi_bpf_set_vdev_instructions_cmd_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_set_vdev_instructions_cmd_s);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (0 as u32);
    let mut len_aligned: u32 = (0 as u32);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!(wmi_service_enabled(wmi_handle, (((109 as i32)) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: APF offload feature Disabled\0".as_ptr()) as *const u8), ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (!(!(apf_set_offload).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid APF instruction request\0".as_ptr()) as *const u8), ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((*(apf_set_offload)).session_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8), (((*(apf_set_offload)).session_id) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(wma_is_vdev_up((*(apf_set_offload)).session_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not up skipping APF offload\0".as_ptr()) as *const u8), ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8), (((*(apf_set_offload)).session_id) as i32));
        return (((4 as i32)) as u32);
    }
    if ((*(apf_set_offload)).total_length) != 0 {
        len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(apf_set_offload)).current_length) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
        len = ((((((len_aligned) as u64)).wrapping_add((4 as u64)))) as u32);
    }
    { let __old = len; let __nv = __old.wrapping_add((((28u64)) as u32)); len = __nv; __nv };
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8), (((4960 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut wmi_bpf_set_vdev_instructions_cmd_s);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (29360152 as u32);
    (*(cmd)).vdev_id = (((*(apf_set_offload)).session_id) as u32);
    (*(cmd)).filter_id = (*(apf_set_offload)).filter_id;
    (*(cmd)).total_length = (*(apf_set_offload)).total_length;
    (*(cmd)).current_offset = (*(apf_set_offload)).current_offset;
    (*(cmd)).current_length = (*(apf_set_offload)).current_length;
    if ((*(apf_set_offload)).total_length) != 0 {
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((28u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((len_aligned) & ((((65535 as i32)) as u32)))));
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(apf_set_offload)).program) as *const core::ffi::c_void), (*(apf_set_offload)).current_length);
    }
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((221187 as i32)) as u32), ((b"wma_set_apf_instructions\0".as_ptr()) as *const u8), (((4987 as i32)) as u32))) != 0 {
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"APF offload enabled in fw\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 4996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_apf_enable_cmd(mut handle: *mut core::ffi::c_void, mut vdev_id: u8, mut apf_enable: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
        return (((4 as i32)) as u32);
    }
    if (__wma_validate_handle(wma, ((b"wma_send_apf_enable_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_send_apf_enable_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!((((((*((((&raw mut (*(wma)).wmi_service_bitmap)) as *mut u32)).wrapping_offset(((22 as u64)) as isize))) & ((8 as u32)))) != ((0 as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: APF cababilities feature bit not enabled\0".as_ptr()) as *const u8), ((b"wma_send_apf_enable_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_send_apf_enable_cmd(wmi_handle, ((vdev_id) as u32), apf_enable);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send apf enable/disable cmd\0".as_ptr()) as *const u8), ((b"wma_send_apf_enable_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if apf_enable {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Sent APF Enable on vdevid: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Sent APF Disable on vdevid: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    return status;
}

// source line 5035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_apf_write_work_memory_cmd(mut handle: *mut core::ffi::c_void, mut write_params: *mut wmi_apf_write_memory_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_send_apf_write_work_memory_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_send_apf_write_work_memory_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!((((((*((((&raw mut (*(wma)).wmi_service_bitmap)) as *mut u32)).wrapping_offset(((22 as u64)) as isize))) & ((8 as u32)))) != ((0 as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: APF cababilities feature bit not enabled\0".as_ptr()) as *const u8), ((b"wma_send_apf_write_work_memory_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (wmi_unified_send_apf_write_work_memory_cmd(wmi_handle, write_params)) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send APF write mem command\0".as_ptr()) as *const u8), ((b"wma_send_apf_write_work_memory_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sent APF write mem on vdevid: %d\0".as_ptr()) as *const u8), (((*(write_params)).vdev_id) as i32));
    return status;
}

// source line 5066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_apf_read_work_memory_event_handler(mut handle: *mut core::ffi::c_void, mut evt_buf: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut evt_params: wmi_apf_read_memory_resp_event_params = { let mut __init: wmi_apf_read_memory_resp_event_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    let mut pmac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_apf_read_work_memory_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"handle:%pK event:%pK len:%u\0".as_ptr()) as *const u8), handle, evt_buf, len);
    wma_handle = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma_handle, ((b"wma_apf_read_work_memory_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_apf_read_work_memory_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(pmac).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(pmac)).sme).apf_read_mem_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback not registered\0".as_ptr()) as *const u8), ((b"wma_apf_read_work_memory_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_apf_read_memory_resp_event(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((&raw mut (evt_params))) as *mut wmi_apf_read_memory_resp_event_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Event extract failure: %d\0".as_ptr()) as *const u8), ((b"wma_apf_read_work_memory_event_handler\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    ((((*(pmac)).sme).apf_read_mem_cb).unwrap_unchecked())((((*(pmac)).hdd_handle) as *mut core::ffi::c_void), (((&raw mut (evt_params))) as *mut wmi_apf_read_memory_resp_event_params));
    return (0 as i32);
}

// source line 5105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_apf_read_work_memory_cmd(mut handle: *mut core::ffi::c_void, mut read_params: *mut wmi_apf_read_memory_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_send_apf_read_work_memory_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_send_apf_read_work_memory_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!((((((*((((&raw mut (*(wma)).wmi_service_bitmap)) as *mut u32)).wrapping_offset(((22 as u64)) as isize))) & ((8 as u32)))) != ((0 as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: APF cababilities feature bit not enabled\0".as_ptr()) as *const u8), ((b"wma_send_apf_read_work_memory_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (wmi_unified_send_apf_read_work_memory_cmd(wmi_handle, read_params)) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send APF read memory command\0".as_ptr()) as *const u8), ((b"wma_send_apf_read_work_memory_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sent APF read memory on vdevid: %d\0".as_ptr()) as *const u8), (((*(read_params)).vdev_id) as i32));
    return status;
}

// source line 5137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tx_rx_aggr_size(mut vdev_id: u8, mut tx_size: u32, mut rx_size: u32, mut aggr_type: u32) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut cmd: *mut wmi_vdev_set_custom_aggr_size_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_custom_aggr_size_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_tx_rx_aggr_size\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    intr = (*(wma_handle)).interfaces;
    if (!(!(intr).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMA interface is invalid!\0".as_ptr()) as *const u8), ((b"wma_set_tx_rx_aggr_size\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((aggr_type) == ((0 as u32))) {
        (((*(intr).wrapping_offset((vdev_id) as isize))).config).tx_ampdu = tx_size;
        (((*(intr).wrapping_offset((vdev_id) as isize))).config).rx_ampdu = rx_size;
    } else {
        (((*(intr).wrapping_offset((vdev_id) as isize))).config).tx_amsdu = tx_size;
        (((*(intr).wrapping_offset((vdev_id) as isize))).config).rx_amsdu = rx_size;
    }
    len = (((20u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_set_tx_rx_aggr_size\0".as_ptr()) as *const u8), (((5170 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_vdev_set_custom_aggr_size_cmd_fixed_param);
    qdf_mem_zero(((cmd) as *mut core::ffi::c_void), (((20u64)) as u32));
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (34471952 as u32);
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((246 as i32)) as u32)) {
        { let __lp = ((&raw mut (*(cmd)).enable_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((((tx_size) > ((((64 as i32)) as u32)))) && (((tx_size) != ((((256 as i32)) as u32)))))) && (((tx_size) != ((((512 as i32)) as u32)))))) && (((tx_size) != ((((1024 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid AMPDU Size\0".as_ptr()) as *const u8), ((b"wma_set_tx_rx_aggr_size\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).tx_aggr_size = tx_size;
    (*(cmd)).rx_aggr_size = rx_size;
    if ((aggr_type) == ((((1 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(cmd)).enable_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"tx aggr: %d rx aggr: %d vdev: %d enable_bitmap %d\0".as_ptr()) as *const u8), (*(cmd)).tx_aggr_size, (*(cmd)).rx_aggr_size, (*(cmd)).vdev_id, (*(cmd)).enable_bitmap);
    ret = ((wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((20505 as i32)) as u32), ((b"wma_set_tx_rx_aggr_size\0".as_ptr()) as *const u8), (((5208 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tx_rx_aggr_size_per_ac(mut handle: *mut core::ffi::c_void, mut vdev_id: u8, mut qos_aggr: *mut wlan_mlme_qos, mut aggr_type: u32) -> u32 {
    let mut cmd: *mut wmi_vdev_set_custom_aggr_size_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_custom_aggr_size_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut queue_num: i32 = 0 as i32;
    let mut tx_aggr_size: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma_handle, ((b"wma_set_tx_rx_aggr_size_per_ac\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    (*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(qos_aggr)).tx_aggregation_size_be;
    (*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(qos_aggr)).tx_aggregation_size_bk;
    (*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*(qos_aggr)).tx_aggregation_size_vi;
    (*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(qos_aggr)).tx_aggregation_size_vo;
    {
        queue_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = queue_num; let __nv = (__old).wrapping_add(1); queue_num = __nv; __old }; }
            if !(((queue_num) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset((queue_num) as isize))) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            len = (((20u64)) as i32);
            buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_set_tx_rx_aggr_size_per_ac\0".as_ptr()) as *const u8), (((5244 as i32)) as u32));
            if (!(!(buf).is_null())) {
                return (((2 as i32)) as u32);
            }
            buf_ptr = qdf_nbuf_data(buf);
            cmd = ((buf_ptr) as *mut wmi_vdev_set_custom_aggr_size_cmd_fixed_param);
            qdf_mem_zero(((cmd) as *mut core::ffi::c_void), (((20u64)) as u32));
            (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (34471952 as u32);
            (*(cmd)).vdev_id = ((vdev_id) as u32);
            (*(cmd)).rx_aggr_size = (*(qos_aggr)).rx_aggregation_size;
            (*(cmd)).tx_aggr_size = (*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset((queue_num) as isize));
            if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((246 as i32)) as u32)) {
                { let __lp = ((&raw mut (*(cmd)).enable_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
            }
            if (((((*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset((queue_num) as isize))) != ((((256 as i32)) as u32)))) && ((((*((((&raw mut (tx_aggr_size))) as *mut u32)).wrapping_offset((queue_num) as isize))) > ((((64 as i32)) as u32))))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid AMPDU Size\0".as_ptr()) as *const u8), ((b"wma_set_tx_rx_aggr_size_per_ac\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            { let __lp = ((&raw mut (*(cmd)).enable_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((32 as i32)) | (queue_num))) as u32))); *__lp = __nv; __nv };
            if ((aggr_type) == ((((1 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(cmd)).enable_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"queue_num: %d, tx aggr: %d rx aggr: %d vdev: %d, bitmap: %d\0".as_ptr()) as *const u8), queue_num, (*(cmd)).tx_aggr_size, (*(cmd)).rx_aggr_size, (*(cmd)).vdev_id, (*(cmd)).enable_bitmap);
            ret = ((wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((20505 as i32)) as u32), ((b"wma_set_tx_rx_aggr_size_per_ac\0".as_ptr()) as *const u8), (((5284 as i32)) as u32))) as i32);
            if (ret) != 0 {
                wmi_buf_free(buf);
                return (((16 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 5294
unsafe extern "C" fn wma_set_sw_retry_by_qos(mut handle: *mut t_wma_handle, mut vdev_id: u8, mut retry_type: u32, mut ac_type: u32, mut sw_retry: u32) -> u32 {
    let mut cmd: *mut wmi_vdev_set_custom_sw_retry_th_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_custom_sw_retry_th_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    len = (((20u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_set_sw_retry_by_qos\0".as_ptr()) as *const u8), (((5307 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_vdev_set_custom_sw_retry_th_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (48496656 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).ac_type = ac_type;
    (*(cmd)).sw_retry_type = retry_type;
    (*(cmd)).sw_retry_th = sw_retry;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"ac_type: %d re_type: %d threshold: %d vid: %d\0".as_ptr()) as *const u8), (*(cmd)).ac_type, (*(cmd)).sw_retry_type, (*(cmd)).sw_retry_th, (*(cmd)).vdev_id);
    ret = ((wmi_unified_cmd_send_fl((((*(handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((20512 as i32)) as u32), ((b"wma_set_sw_retry_by_qos\0".as_ptr()) as *const u8), (((5331 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_vdev_sw_retry_th(mut vdev_id: u8, mut sw_retry_count: u8, mut retry_type: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut queue_num: u32 = 0 as u32;
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_vdev_sw_retry_th\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        queue_num = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = queue_num; let __nv = (__old).wrapping_add(1); queue_num = __nv; __old }; }
            if !(((queue_num) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((sw_retry_count) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            status = wma_set_sw_retry_by_qos(wma_handle, vdev_id, retry_type, queue_num, ((sw_retry_count) as u32));
            if (((0 as u32)) != (status)) {
                return status;
            }
        }
    }
    return (0 as u32);
}

// source line 5370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_sw_retry_threshold_per_ac(mut handle: *mut core::ffi::c_void, mut vdev_id: u8, mut qos_aggr: *mut wlan_mlme_qos) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut retry_type: i32 = 0 as i32;
    let mut queue_num: i32 = 0 as i32;
    let mut tx_sw_retry: [[u32; 4]; 2] = core::mem::zeroed::<[[u32; 4]; 2]>();
    let mut sw_retry: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma_handle, ((b"wma_set_sw_retry_threshold_per_ac\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*(qos_aggr)).tx_aggr_sw_retry_threshold_be;
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(qos_aggr)).tx_aggr_sw_retry_threshold_bk;
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(qos_aggr)).tx_aggr_sw_retry_threshold_vi;
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(qos_aggr)).tx_aggr_sw_retry_threshold_vo;
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*(qos_aggr)).tx_non_aggr_sw_retry_threshold_be;
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(qos_aggr)).tx_non_aggr_sw_retry_threshold_bk;
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(qos_aggr)).tx_non_aggr_sw_retry_threshold_vi;
    (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(qos_aggr)).tx_non_aggr_sw_retry_threshold_vo;
    retry_type = (0 as i32);
    '__kf_loop_1: while ((retry_type) < ((2 as i32))) {
        {
            queue_num = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = queue_num; let __nv = (__old).wrapping_add(1); queue_num = __nv; __old }; }
                if !(((queue_num) < ((4 as i32)))) { break '__kf_loop_2; }
                if (((*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset((retry_type) as isize))) as *mut u32)).wrapping_offset((queue_num) as isize))) == ((0 as u32))) {
                    continue '__kf_loop_2;
                }
                sw_retry = (*((((((((&raw mut (tx_sw_retry))) as *mut [u32; 4])).wrapping_offset((retry_type) as isize))) as *mut u32)).wrapping_offset((queue_num) as isize));
                ret = wma_set_sw_retry_by_qos(wma_handle, vdev_id, ((retry_type) as u32), ((queue_num) as u32), sw_retry);
                if (((0 as u32)) != (ret)) {
                    return ret;
                }
            }
        }
        { let __old = retry_type; let __nv = (__old).wrapping_add(1); retry_type = __nv; __old };
    }
    return (0 as u32);
}

// source line 5429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_sw_retry_threshold(mut qos_aggr: *mut wlan_mlme_qos) -> u32 {
    let mut max: u32 = 0 as u32;
    let mut min: u32 = 0 as u32;
    let mut retry: u32 = 0 as u32;
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut ret: u32 = 0 as u32;
    let mut index: u8 = (0 as u8);
    retry = (*(qos_aggr)).tx_aggr_sw_retry_threshold;
    max = (((64 as i32)) as u32);
    min = (0 as u32);
    retry = (if ((retry) > (max)) { max } else { retry });
    retry = (if ((retry) < (min)) { min } else { retry });
    ret = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((12 as i32)) as u32), retry, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_pdev_param_agg_sw_retry_th\0".as_ptr()) as *const u8));
        return ret;
    }
    retry = (*(qos_aggr)).tx_non_aggr_sw_retry_threshold;
    max = (((64 as i32)) as u32);
    min = (0 as u32);
    retry = (if ((retry) > (max)) { max } else { retry });
    retry = (if ((retry) < (min)) { min } else { retry });
    ret = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((11 as i32)) as u32), retry, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_pdev_param_non_agg_sw_retry_th\0".as_ptr()) as *const u8));
        return ret;
    }
    ret = wma_send_multi_pdev_vdev_set_params((0 as u32), (0 as u8), (((&raw mut (setparam))) as *mut dev_set_param), index);
    return ret;
}

// source line 5478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_fw_test_cmd(mut handle: *mut core::ffi::c_void, mut wma_fwtest: *mut set_fwtest_params) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_process_fw_test_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_process_fw_test_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (wmi_unified_fw_test_cmd(wmi_handle, wma_fwtest)) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to issue fw test cmd\0".as_ptr()) as *const u8), ((b"wma_process_fw_test_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_enable_disable_caevent_ind(mut wma: *mut t_wma_handle, mut val: u8) -> u32 {
    let mut cmd: *mut WMI_CHAN_AVOID_RPT_ALLOW_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_CHAN_AVOID_RPT_ALLOW_CMD_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_enable_disable_caevent_ind\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_enable_disable_caevent_ind\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    len = (((8u64)) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"wma_enable_disable_caevent_ind\0".as_ptr()) as *const u8), (((5523 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut WMI_CHAN_AVOID_RPT_ALLOW_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (34340868 as u32);
    (*(cmd)).rpt_allow = ((val) as u32);
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((167940 as i32)) as u32), ((b"wma_enable_disable_caevent_ind\0".as_ptr()) as *const u8), (((5535 as i32)) as u32))) != 0 {
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5546
unsafe extern "C" fn wma_sar_event_handler(mut handle: *mut core::ffi::c_void, mut evt_buf: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event: *mut sar_limit_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_event);
    let mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)>::None);
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: handle:%pK event:%pK len:%u\0".as_ptr()) as *const u8), ((b"wma_sar_event_handler\0".as_ptr()) as *const u8), handle, evt_buf, len);
    wma_handle = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma_handle, ((b"wma_sar_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return (4 as i32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_sar_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return (4 as i32);
    }
    event = ((__qdf_mem_malloc((1032u64), ((b"wma_sar_event_handler\0".as_ptr()) as *const u8), (((5564 as i32)) as u32))) as *mut sar_limit_event);
    if (!(!(event).is_null())) {
        return (2 as i32);
    }
    status = wmi_unified_extract_sar_limit_event(wmi_handle, evt_buf, event);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Event extract failure: %d\0".as_ptr()) as *const u8), ((b"wma_sar_event_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((event) as *mut core::ffi::c_void));
        return (4 as i32);
    }
    callback = sar_callback;
    sar_callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)>::None);
    if (callback).is_some() {
        ((callback).unwrap_unchecked())(sar_context, event);
    }
    __qdf_mem_free(((event) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_sar_register_event_handlers(mut handle: *mut core::ffi::c_void) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_sar_register_event_handlers\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_sar_register_event_handlers\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    return wmi_unified_register_event_handler(wmi_handle, (((188 as i32)) as u32), Some(wma_sar_event_handler), (0 as u8));
}

// source line 5604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_sar_limit(mut handle: *mut core::ffi::c_void, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    if (__wma_validate_handle(wma_handle, ((b"wma_get_sar_limit\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_get_sar_limit\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    sar_callback = callback;
    sar_context = context;
    status = wmi_unified_get_sar_limit_cmd(wmi_handle);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_get_sar_limit_cmd() error: %u\0".as_ptr()) as *const u8), ((b"wma_get_sar_limit\0".as_ptr()) as *const u8), status);
        sar_callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sar_limit_event)>::None);
    }
    return status;
}

// source line 5630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_sar_limit(mut handle: *mut core::ffi::c_void, mut sar_limit_params: *mut sar_limit_cmd_params) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_set_sar_limit\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_set_sar_limit\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!(!(sar_limit_params).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set sar limit ptr NULL\0".as_ptr()) as *const u8), ((b"wma_set_sar_limit\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret = ((wmi_unified_send_sar_limit_cmd(wmi_handle, sar_limit_params)) as i32);
    return ((ret) as u32);
}

// source line 5655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tx_power_per_mcs(mut handle: *mut core::ffi::c_void, mut txpower_adjust_params: *mut tx_power_per_mcs_rate) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_set_tx_power_per_mcs\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_set_tx_power_per_mcs\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    ret = ((wmi_unified_send_tx_power_per_mcs_cmd(wmi_handle, txpower_adjust_params)) as i32);
    return ((ret) as u32);
}

// source line 5676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_coex_config_cmd(mut wma_handle: *mut core::ffi::c_void, mut coex_cfg_params: *mut coex_config_params) -> u32 {
    let mut wma: *mut t_wma_handle = ((wma_handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_send_coex_config_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_send_coex_config_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!(!(coex_cfg_params).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: coex cfg params ptr NULL\0".as_ptr()) as *const u8), ((b"wma_send_coex_config_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_send_coex_config_cmd(wmi_handle, coex_cfg_params);
}

// source line 5707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_arp_stats_handler(mut handle: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut param_buf: *mut WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs);
    let mut data_event: *mut wmi_vdev_get_arp_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_arp_stats_event_fixed_param);
    let mut connect_stats_event: *mut wmi_vdev_get_connectivity_check_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_connectivity_check_stats);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rsp: rsp_stats = { let mut __init: rsp_stats = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_get_arp_stats_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(mac)).sme).get_arp_stats_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback not registered\0".as_ptr()) as *const u8), ((b"wma_get_arp_stats_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(data).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"wma_get_arp_stats_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((data) as *mut WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid get arp stats event\0".as_ptr()) as *const u8), ((b"wma_get_arp_stats_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    data_event = (*(param_buf)).fixed_param;
    if (!(!(data_event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid get arp stats data event\0".as_ptr()) as *const u8), ((b"wma_get_arp_stats_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (rsp).arp_req_enqueue = (*(data_event)).arp_req_enqueue;
    (rsp).vdev_id = (*(data_event)).vdev_id;
    (rsp).arp_req_tx_success = (*(data_event)).arp_req_tx_success;
    (rsp).arp_req_tx_failure = (*(data_event)).arp_req_tx_failure;
    (rsp).arp_rsp_recvd = (*(data_event)).arp_rsp_recvd;
    (rsp).out_of_order_arp_rsp_drop_cnt = (*(data_event)).out_of_order_arp_rsp_drop_cnt;
    (rsp).dad_detected = (*(data_event)).dad_detected;
    (rsp).connect_status = (*(data_event)).connect_status;
    (rsp).ba_session_establishment_status = (*(data_event)).ba_session_establishment_status;
    buf_ptr = ((data_event) as *mut u8);
    buf_ptr = ((buf_ptr).wrapping_offset(((40u64)) as isize)).wrapping_offset(((4 as u64)) as isize);
    connect_stats_event = ((buf_ptr) as *mut wmi_vdev_get_connectivity_check_stats);
    if (((((((*(connect_stats_event)).tlv_header) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) == ((((715 as i32)) as u32))) {
        (rsp).connect_stats_present = ((1 as i32)) != 0;
        (rsp).tcp_ack_recvd = (*(connect_stats_event)).tcp_ack_recvd;
        (rsp).icmpv4_rsp_recvd = (*(connect_stats_event)).icmpv4_rsp_recvd;
        __qdf_trace_noop((((54 as i32)) as u32), ((b"tcp_ack_recvd %d icmpv4_rsp_recvd %d\0".as_ptr()) as *const u8), (*(connect_stats_event)).tcp_ack_recvd, (*(connect_stats_event)).icmpv4_rsp_recvd);
    }
    ((((*(mac)).sme).get_arp_stats_cb).unwrap_unchecked())((((*(mac)).hdd_handle) as *mut core::ffi::c_void), (((&raw mut (rsp))) as *mut rsp_stats), ((*(mac)).sme).get_arp_stats_context);
    return (0 as i32);
}

// source line 5782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_power_debug_stats_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_PDEV_CHIP_POWER_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_CHIP_POWER_STATS_EVENTID_param_tlvs);
    let mut power_stats_results: *mut power_stats_response = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_stats_response);
    let mut param_buf: *mut wmi_pdev_chip_power_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_chip_power_stats_event_fixed_param);
    let mut power_stats_len: u32 = 0 as u32;
    let mut stats_registers_len: u32 = 0 as u32;
    let mut debug_registers: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_unified_power_debug_stats_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    param_tlvs = ((cmd_param_info) as *mut WMI_PDEV_CHIP_POWER_STATS_EVENTID_param_tlvs);
    param_buf = (*(param_tlvs)).fixed_param;
    if (!(!(mac).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(param_buf).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL power stats event fixed param\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(param_buf)).num_debug_register) as u64)) > ((377 as u64)))) || ((((*(param_buf)).num_debug_register) > ((*(param_tlvs)).num_debug_registers)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess payload: LEN num_debug_register:%u\0".as_ptr()) as *const u8), ((b"wma_unified_power_debug_stats_event_handler\0".as_ptr()) as *const u8), (*(param_buf)).num_debug_register);
        return ((22 as i32)).wrapping_neg();
    }
    debug_registers = (*(param_tlvs)).debug_registers;
    stats_registers_len = (((((4u64)).wrapping_mul((((*(param_buf)).num_debug_register) as u64)))) as u32);
    power_stats_len = ((((((stats_registers_len) as u64)).wrapping_add((32u64)))) as u32);
    power_stats_results = ((__qdf_mem_malloc(((power_stats_len) as u64), ((b"wma_unified_power_debug_stats_event_handler\0".as_ptr()) as *const u8), (((5819 as i32)) as u32))) as *mut power_stats_response);
    if (!(!(power_stats_results).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Cumulative sleep time %d cumulative total on time %d deep sleep enter counter %d last deep sleep enter tstamp ts %d debug registers fmt %d num debug register %d\0".as_ptr()) as *const u8), (*(param_buf)).cumulative_sleep_time_ms, (*(param_buf)).cumulative_total_on_time_ms, (*(param_buf)).deep_sleep_enter_counter, (*(param_buf)).last_deep_sleep_enter_tstamp_ms, (*(param_buf)).debug_register_fmt, (*(param_buf)).num_debug_register);
    (*(power_stats_results)).cumulative_sleep_time_ms = (*(param_buf)).cumulative_sleep_time_ms;
    (*(power_stats_results)).cumulative_total_on_time_ms = (*(param_buf)).cumulative_total_on_time_ms;
    (*(power_stats_results)).deep_sleep_enter_counter = (*(param_buf)).deep_sleep_enter_counter;
    (*(power_stats_results)).last_deep_sleep_enter_tstamp_ms = (*(param_buf)).last_deep_sleep_enter_tstamp_ms;
    (*(power_stats_results)).debug_register_fmt = (*(param_buf)).debug_register_fmt;
    (*(power_stats_results)).num_debug_register = (*(param_buf)).num_debug_register;
    (*(power_stats_results)).debug_registers = (((power_stats_results).wrapping_offset(((1 as i32)) as isize)) as *mut u32);
    qdf_mem_copy((((*(power_stats_results)).debug_registers) as *mut core::ffi::c_void), ((debug_registers) as *const core::ffi::c_void), stats_registers_len);
    if (((*(mac)).sme).sme_power_debug_stats_callback).is_some() {
        ((((*(mac)).sme).sme_power_debug_stats_callback).unwrap_unchecked())(mac, power_stats_results);
    }
    __qdf_mem_free(((power_stats_results) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_beacon_debug_stats_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_VDEV_BCN_RECEPTION_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_BCN_RECEPTION_STATS_EVENTID_param_tlvs);
    let mut bcn_reception_stats: *mut bcn_reception_stats_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bcn_reception_stats_rsp);
    let mut param_buf: *mut wmi_vdev_bcn_recv_stats_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_bcn_recv_stats_fixed_param);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_unified_beacon_debug_stats_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    param_tlvs = ((cmd_param_info) as *mut WMI_VDEV_BCN_RECEPTION_STATS_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"wma_unified_beacon_debug_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = (*(param_tlvs)).fixed_param;
    if (((((!(!(param_buf).is_null()))) || ((!(!(mac).is_null()))))) || ((!((((*(mac)).sme).beacon_stats_resp_callback).is_some())))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr or HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(param_buf).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL beacon stats event fixed param\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    bcn_reception_stats = ((__qdf_mem_malloc((44u64), ((b"wma_unified_beacon_debug_stats_event_handler\0".as_ptr()) as *const u8), (((5888 as i32)) as u32))) as *mut bcn_reception_stats_rsp);
    if (!(!(bcn_reception_stats).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(bcn_reception_stats)).total_bcn_cnt = (*(param_buf)).total_bcn_cnt;
    (*(bcn_reception_stats)).total_bmiss_cnt = (*(param_buf)).total_bmiss_cnt;
    (*(bcn_reception_stats)).vdev_id = (*(param_buf)).vdev_id;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Total beacon count %d total beacon miss count %d vdev_id %d\0".as_ptr()) as *const u8), (*(param_buf)).total_bcn_cnt, (*(param_buf)).total_bmiss_cnt, (*(param_buf)).vdev_id);
    qdf_mem_copy((((((&raw mut (*(bcn_reception_stats)).bmiss_bitmap)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(param_buf)).bmiss_bitmap)) as *mut u32)) as *const core::ffi::c_void), (((32 as u64)) as u32));
    ((((*(mac)).sme).beacon_stats_resp_callback).unwrap_unchecked())(bcn_reception_stats, ((*(mac)).sme).beacon_stats_context);
    __qdf_mem_free(((bcn_reception_stats) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5960
unsafe extern "C" fn wma_update_scan_channel_info_buf(mut wmi_handle: *mut wmi_unified, mut event: *mut wmi_chan_info_event_fixed_param, mut buf: *mut scan_chan_info, mut cca_info: *mut wmi_cca_busy_subband_info, mut num_tlvs: u32) {
    let mut i: u32 = 0 as u32;
    if ((!(cca_info).is_null()) && (((num_tlvs) > ((0 as u32))))) {
        ((*(buf)).subband_info).num_chan = (0 as u8);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (num_tlvs))) && (((i) < ((((16 as i32)) as u32)))))) { break '__kf_loop_1; }
                (*((((&raw mut ((*(buf)).subband_info).cca_busy_subband_info)) as *mut u32)).wrapping_offset((i) as isize)) = (*(cca_info)).rx_clear_count;
                __qdf_trace_noop((((54 as i32)) as u32), ((b"cca_info->rx_clear_count:%d\0".as_ptr()) as *const u8), (*(cca_info)).rx_clear_count);
                { let __lp = ((&raw mut ((*(buf)).subband_info).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __old = cca_info; let __nv = (__old).wrapping_offset(1); cca_info = __nv; __old };
            }
        }
        ((*(buf)).subband_info).is_wide_band_scan = ((1 as i32)) != 0;
        ((*(buf)).subband_info).vdev_id = (*(event)).vdev_id;
    }
}

// source line 5985
unsafe extern "C" fn wma_update_scan_channel_subband_info(mut event: *mut wmi_chan_info_event_fixed_param, mut channel_status: *mut channel_status, mut cca_info: *mut wmi_cca_busy_subband_info, mut num_tlvs: u32) {
    let mut i: u32 = 0 as u32;
    if ((!(cca_info).is_null()) && (((num_tlvs) > ((0 as u32))))) {
        ((*(channel_status)).subband_info).num_chan = (0 as u8);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (num_tlvs))) && (((i) < ((((16 as i32)) as u32)))))) { break '__kf_loop_1; }
                (*((((&raw mut ((*(channel_status)).subband_info).cca_busy_subband_info)) as *mut u32)).wrapping_offset((i) as isize)) = (*(cca_info)).rx_clear_count;
                __qdf_trace_noop((((54 as i32)) as u32), ((b"cca_info->rx_clear_count[%d]: %d\0".as_ptr()) as *const u8), i, (*(cca_info)).rx_clear_count);
                { let __lp = ((&raw mut ((*(channel_status)).subband_info).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __old = cca_info; let __nv = (__old).wrapping_offset(1); cca_info = __nv; __old };
            }
        }
        ((*(channel_status)).subband_info).is_wide_band_scan = ((1 as i32)) != 0;
        ((*(channel_status)).subband_info).vdev_id = (*(event)).vdev_id;
    }
}

// source line 6008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_chan_info_event_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_CHAN_INFO_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_CHAN_INFO_EVENTID_param_tlvs);
    let mut event: *mut wmi_chan_info_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_chan_info_event_fixed_param);
    let mut buf: scan_chan_info = { let mut __init: scan_chan_info = core::mem::zeroed();
__init.freq = (0 as u32);
__init };
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut channel_status: *mut channel_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    let mut snr_monitor_enabled: bool = false;
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut cca_info: *mut wmi_cca_busy_subband_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_cca_busy_subband_info);
    let mut num_tlvs: u32 = (0 as u32);
    let mut is_cca_busy_info: bool = false;
    let mut rx_clear_count: u32 = 0 as u32;
    let mut cu: u32 = (0 as u32);
    let mut qdf_status: u32 = 0 as u32;
    if ((!(wma).is_null()) && (!((*(wma)).cds_context).is_null())) {
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_chan_info_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    }
    if (!(!(mac).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event_buf) as *mut WMI_CHAN_INFO_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chan info event buffer\0".as_ptr()) as *const u8), ((b"wma_chan_info_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param\0".as_ptr()) as *const u8), ((b"wma_chan_info_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(event)).cmd_flags) == ((((1 as i32)) as u32))) {
        return (0 as i32);
    }
    cca_info = (*(param_buf)).cca_busy_subband_info;
    num_tlvs = (*(param_buf)).num_cca_busy_subband_info;
    is_cca_busy_info = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((293 as i32)) as u32));
    snr_monitor_enabled = wlan_scan_is_snr_monitor_enabled((*(mac)).psoc);
    if (((((snr_monitor_enabled) as i32)) != 0) && (((*(mac)).chan_info_cb).is_some())) {
        (buf).tx_frame_count = (*(event)).tx_frame_cnt;
        (buf).clock_freq = (*(event)).mac_clk_mhz;
        (buf).cmd_flag = (*(event)).cmd_flags;
        (buf).freq = (*(event)).freq;
        (buf).noise_floor = (*(event)).noise_floor;
        (buf).cycle_count = (*(event)).cycle_count;
        (buf).rx_clear_count = (*(event)).rx_clear_count;
        if (((((is_cca_busy_info) as i32)) != 0) && ((num_tlvs) != 0)) {
            wma_update_scan_channel_info_buf((((*(wma)).wmi_handle) as *mut wmi_unified), event, (((&raw mut (buf))) as *mut scan_chan_info), cca_info, num_tlvs);
        }
        (((*(mac)).chan_info_cb).unwrap_unchecked())((((&raw mut (buf))) as *mut scan_chan_info));
    }
    channel_status = ((__qdf_mem_malloc((124u64), ((b"wma_chan_info_event_handler\0".as_ptr()) as *const u8), (((6071 as i32)) as u32))) as *mut channel_status);
    if (!(!(channel_status).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(channel_status)).channel_freq = (*(event)).freq;
    (*(channel_status)).noise_floor = (*(event)).noise_floor;
    if (((((is_cca_busy_info) as i32)) != 0) && ((num_tlvs) != 0)) {
        wma_update_scan_channel_subband_info(event, channel_status, cca_info, num_tlvs);
    } else {
        (*(channel_status)).rx_clear_count = (*(event)).rx_clear_count;
    }
    (*(channel_status)).cycle_count = (*(event)).cycle_count;
    (*(channel_status)).chan_tx_pwr_range = (*(event)).chan_tx_pwr_range;
    (*(channel_status)).chan_tx_pwr_throughput = (*(event)).chan_tx_pwr_tp;
    (*(channel_status)).rx_frame_count = (*(event)).rx_frame_count;
    (*(channel_status)).bss_rx_cycle_count = (*(event)).my_bss_rx_cycle_count;
    (*(channel_status)).rx_11b_mode_data_duration = (*(event)).rx_11b_mode_data_duration;
    (*(channel_status)).tx_frame_count = (*(event)).tx_frame_cnt;
    (*(channel_status)).mac_clk_mhz = (*(event)).mac_clk_mhz;
    (*(channel_status)).channel_id = ((cds_freq_to_chan((*(event)).freq)) as u32);
    (*(channel_status)).cmd_flags = (*(event)).cmd_flags;
    if (((*(event)).rx_clear_count) > ((((*(event)).tx_frame_cnt).wrapping_add((*(event)).my_bss_rx_cycle_count)))) {
        rx_clear_count = (((((*(event)).rx_clear_count).wrapping_sub((*(event)).tx_frame_cnt))).wrapping_sub((*(event)).my_bss_rx_cycle_count));
    } else {
        rx_clear_count = (*(event)).rx_clear_count;
    }
    if ((*(event)).cycle_count) != 0 {
        cu = { let __a: u32 = ((rx_clear_count).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = (*(event)).cycle_count; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"freq %d, nf %d, rcc %u, cc %u, tx_r %d, tx_t %d, tx_frm %u rx_frm %u my_rx_cc %u mac_clk_mhz %u rx_11b_data_dur %d chan_id:%d, flags:%d, cap: %d, cu percent %d num_tlvs:%d\0".as_ptr()) as *const u8), (*(event)).freq, (*(event)).noise_floor, (*(event)).rx_clear_count, (*(event)).cycle_count, (*(event)).chan_tx_pwr_range, (*(event)).chan_tx_pwr_tp, (*(event)).tx_frame_cnt, (*(event)).rx_frame_count, (*(event)).my_bss_rx_cycle_count, (*(event)).mac_clk_mhz, (*(event)).rx_11b_mode_data_duration, (*(channel_status)).channel_id, (*(channel_status)).cmd_flags, ((is_cca_busy_info) as i32), cu, num_tlvs);
    (sme_msg).r#type = (((5298 as i32)) as u16);
    (sme_msg).bodyptr = ((channel_status) as *mut core::ffi::c_void);
    (sme_msg).bodyval = (*(event)).vdev_id;
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (6123 as i32), ((b"wma_chan_info_event_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_status)) {
        __qdf_mem_free(((channel_status) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 6130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rx_aggr_failure_event_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_REPORT_RX_AGGR_FAILURE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_REPORT_RX_AGGR_FAILURE_EVENTID_param_tlvs);
    let mut rx_aggr_hole_event: *mut sir_sme_rx_aggr_hole_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_sme_rx_aggr_hole_ind);
    let mut rx_aggr_failure_info: *mut wmi_rx_aggr_failure_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rx_aggr_failure_event_fixed_param);
    let mut hole_info: *mut wmi_rx_aggr_failure_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rx_aggr_failure_info);
    let mut i: u32 = 0 as u32;
    let mut alloc_len: u32 = 0 as u32;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_rx_aggr_failure_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (((!(!(mac).is_null()))) || ((!((((*(mac)).sme).stats_ext2_cb).is_some())))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr or HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event_buf) as *mut WMI_REPORT_RX_AGGR_FAILURE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats ext event buf\0".as_ptr()) as *const u8), ((b"wma_rx_aggr_failure_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_aggr_failure_info = (*(param_buf)).fixed_param;
    hole_info = (*(param_buf)).failure_info;
    if (((((*(rx_aggr_failure_info)).num_failure_info) as u64)) > ((383 as u64))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Excess data from WMI num_failure_info %d\0".as_ptr()) as *const u8), ((b"wma_rx_aggr_failure_event_handler\0".as_ptr()) as *const u8), (*(rx_aggr_failure_info)).num_failure_info);
        return ((22 as i32)).wrapping_neg();
    }
    alloc_len = (((((4u64)).wrapping_add((((((*(rx_aggr_failure_info)).num_failure_info) as u64)).wrapping_mul((4u64)))))) as u32);
    rx_aggr_hole_event = ((__qdf_mem_malloc(((alloc_len) as u64), ((b"wma_rx_aggr_failure_event_handler\0".as_ptr()) as *const u8), (((6166 as i32)) as u32))) as *mut sir_sme_rx_aggr_hole_ind);
    if (!(!(rx_aggr_hole_event).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(rx_aggr_hole_event)).hole_cnt = (*(rx_aggr_failure_info)).num_failure_info;
    if (((*(rx_aggr_hole_event)).hole_cnt) > ((*(param_buf)).num_failure_info)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid no of hole count: %d\0".as_ptr()) as *const u8), ((b"wma_rx_aggr_failure_event_handler\0".as_ptr()) as *const u8), (*(rx_aggr_hole_event)).hole_cnt);
        __qdf_mem_free(((rx_aggr_hole_event) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"aggr holes_sum: %d\n\0".as_ptr()) as *const u8), (*(rx_aggr_failure_info)).num_failure_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rx_aggr_hole_event)).hole_cnt))) { break '__kf_loop_1; }
            (*((((&raw mut (*(rx_aggr_hole_event)).hole_info_array)) as *mut u32)).wrapping_offset((i) as isize)) = (((((*(hole_info)).end_seq).wrapping_sub((*(hole_info)).start_seq))).wrapping_add((((1 as i32)) as u32)));
            __qdf_trace_noop((((54 as i32)) as u32), ((b"aggr_index: %d\tstart_seq: %d\tend_seq: %d\thole_info: %d mpdu lost\0".as_ptr()) as *const u8), i, (*(hole_info)).start_seq, (*(hole_info)).end_seq, (*((((&raw mut (*(rx_aggr_hole_event)).hole_info_array)) as *mut u32)).wrapping_offset((i) as isize)));
            { let __old = hole_info; let __nv = (__old).wrapping_offset(1); hole_info = __nv; __old };
        }
    }
    ((((*(mac)).sme).stats_ext2_cb).unwrap_unchecked())((*(mac)).hdd_handle, rx_aggr_hole_event);
    __qdf_mem_free(((rx_aggr_hole_event) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 6195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_wlan_bt_activity_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut fixed_param: *mut wmi_coex_bt_activity_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_coex_bt_activity_event_fixed_param);
    let mut param_buf: *mut WMI_WLAN_COEX_BT_ACTIVITY_EVENTID_param_tlvs = ((event) as *mut WMI_WLAN_COEX_BT_ACTIVITY_EVENTID_param_tlvs);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut qdf_status: u32 = 0 as u32;
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid BT activity event buffer\0".as_ptr()) as *const u8), ((b"wma_wlan_bt_activity_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid BT activity event fixed param buffer\0".as_ptr()) as *const u8), ((b"wma_wlan_bt_activity_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Received BT activity event %u\0".as_ptr()) as *const u8), ((b"wma_wlan_bt_activity_evt_handler\0".as_ptr()) as *const u8), (*(fixed_param)).coex_profile_evt);
    (sme_msg).r#type = (((5260 as i32)) as u16);
    (sme_msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sme_msg).bodyval = (*(fixed_param)).coex_profile_evt;
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (6223 as i32), ((b"wma_wlan_bt_activity_evt_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_status)) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 6230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pdev_div_info_evt_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_PDEV_DIV_RSSI_ANTID_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_DIV_RSSI_ANTID_EVENTID_param_tlvs);
    let mut event: *mut wmi_pdev_div_rssi_antid_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_div_rssi_antid_event_fixed_param);
    let mut chain_rssi_result: chain_rssi_result = core::mem::zeroed::<chain_rssi_result>();
    let mut i: u32 = 0 as u32;
    let mut macaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut pmac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_pdev_div_info_evt_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (((!(!(pmac).is_null()))) || ((!(!(wma).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pmac or wma\0".as_ptr()) as *const u8), ((b"wma_pdev_div_info_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(pmac)).sme).get_chain_rssi_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid get_chain_rssi_cb\0".as_ptr()) as *const u8), ((b"wma_pdev_div_info_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event_buf) as *mut WMI_PDEV_DIV_RSSI_ANTID_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rssi antid event buffer\0".as_ptr()) as *const u8), ((b"wma_pdev_div_info_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param\0".as_ptr()) as *const u8), ((b"wma_pdev_div_info_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(event)).num_chains_valid) > ((((8 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num of chains\0".as_ptr()) as *const u8), ((b"wma_pdev_div_info_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (chain_rssi_result))) as *mut chain_rssi_result)) as *mut core::ffi::c_void), (((100u64)) as u32));
    {
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(event)).macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(event)).macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"macaddr: %pM\0".as_ptr()) as *const u8), (((&raw mut (macaddr))) as *mut u8));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"num_chains_valid: %d\0".as_ptr()) as *const u8), (*(event)).num_chains_valid);
    (chain_rssi_result).num_chains_valid = (*(event)).num_chains_valid;
    qdf_mem_copy((((((&raw mut (chain_rssi_result).chain_rssi)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(event)).chain_rssi)) as *mut u32)) as *const core::ffi::c_void), (((32u64)) as u32));
    qdf_mem_copy((((((&raw mut (chain_rssi_result).chain_evm)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (*(event)).chain_evm)) as *mut i32)) as *const core::ffi::c_void), (((32u64)) as u32));
    qdf_mem_copy((((((&raw mut (chain_rssi_result).ant_id)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(event)).ant_id)) as *mut u32)) as *const core::ffi::c_void), (((32u64)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((chain_rssi_result).num_chains_valid))) { break '__kf_loop_1; }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"chain_rssi: %d, chain_evm: %d,ant_id: %d\0".as_ptr()) as *const u8), (*((((&raw mut (chain_rssi_result).chain_rssi)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (chain_rssi_result).chain_evm)) as *mut i32)).wrapping_offset((i) as isize)), (*((((&raw mut (chain_rssi_result).ant_id)) as *mut u32)).wrapping_offset((i) as isize)));
            if (!(wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((171 as i32)) as u32)))) {
                if (((*((((&raw mut (chain_rssi_result).chain_rssi)) as *mut u32)).wrapping_offset((i) as isize))) != ((((128 as i32)) as u32))) {
                    { let __lp = ((((((&raw mut (chain_rssi_result).chain_rssi)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((96 as i32)).wrapping_neg()) as u32)); *__lp = __nv; __nv };
                } else {
                    (*((((&raw mut (chain_rssi_result).chain_rssi)) as *mut u32)).wrapping_offset((i) as isize)) = (((255 as i32)) as u32);
                }
            }
        }
    }
    ((((*(pmac)).sme).get_chain_rssi_cb).unwrap_unchecked())(((*(pmac)).sme).get_chain_rssi_context, (((&raw mut (chain_rssi_result))) as *mut chain_rssi_result));
    return (0 as i32);
}

// source line 6309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_obss_detection_info_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut obss_detection: *mut wmi_obss_detect_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_obss_detect_info);
    let mut status: u32 = 0 as u32;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid obss_detection_info event buffer\0".as_ptr()) as *const u8), ((b"wma_vdev_obss_detection_info_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    obss_detection = ((__qdf_mem_malloc((20u64), ((b"wma_vdev_obss_detection_info_handler\0".as_ptr()) as *const u8), (((6321 as i32)) as u32))) as *mut wmi_obss_detect_info);
    if (!(!(obss_detection).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_unified_extract_obss_detection_info((((*(wma)).wmi_handle) as *mut wmi_unified), event, obss_detection);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract obss info\0".as_ptr()) as *const u8), ((b"wma_vdev_obss_detection_info_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((obss_detection) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(wma_is_vdev_valid((*(obss_detection)).vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id %d\0".as_ptr()) as *const u8), ((b"wma_vdev_obss_detection_info_handler\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
        __qdf_mem_free(((obss_detection) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    wma_send_msg(wma, (((4522 as i32)) as u16), ((obss_detection) as *mut core::ffi::c_void), (0 as u32));
    return (0 as i32);
}

// source line 6345
unsafe extern "C" fn wma_send_set_key_rsp(mut vdev_id: u8, mut peer_mac: *const u8, mut pairwise: bool, mut key_index: u8) {
    let mut key_info_uc: *mut tSetStaKeyParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSetStaKeyParams);
    let mut key_info_mc: *mut tSetBssKeyParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSetBssKeyParams);
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_send_set_key_rsp\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut bcast_mac: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    if (!(!(wma).is_null())) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, vdev_id, (((8 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV object not found\0".as_ptr()) as *const u8), ((b"wma_send_set_key_rsp\0".as_ptr()) as *const u8));
        return;
    }
    crypto_key = wlan_crypto_get_key(vdev, peer_mac, key_index);
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    if (!(!(crypto_key).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"crypto_key not found\0".as_ptr()) as *const u8));
        return;
    }
    if pairwise {
        key_info_uc = ((__qdf_mem_malloc((32u64), ((b"wma_send_set_key_rsp\0".as_ptr()) as *const u8), (((6373 as i32)) as u32))) as *mut tSetStaKeyParams);
        if (!(!(key_info_uc).is_null())) {
            return;
        }
        (*(key_info_uc)).vdev_id = vdev_id;
        (*(key_info_uc)).status = (0 as u32);
        (*(key_info_uc)).key_len = (((*(crypto_key)).keylen) as u16);
        qdf_mem_copy((((((&raw mut (*(key_info_uc)).macaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(crypto_key)).macaddr)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wma_send_msg_high_priority(wma, (((4149 as i32)) as u16), ((key_info_uc) as *mut core::ffi::c_void), (0 as u32));
        wlan_release_peer_key_wakelock(vdev, (((&raw mut (*(crypto_key)).macaddr)) as *mut u8));
    } else {
        key_info_mc = ((__qdf_mem_malloc((16u64), ((b"wma_send_set_key_rsp\0".as_ptr()) as *const u8), (((6385 as i32)) as u32))) as *mut tSetBssKeyParams);
        if (!(!(key_info_mc).is_null())) {
            return;
        }
        (*(key_info_mc)).vdev_id = vdev_id;
        (*(key_info_mc)).status = (0 as u32);
        (*(key_info_mc)).key_len = (((*(crypto_key)).keylen) as u16);
        qdf_mem_copy((((((&raw mut (*(key_info_mc)).macaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (bcast_mac))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wma_send_msg_high_priority(wma, (((4147 as i32)) as u16), ((key_info_mc) as *mut core::ffi::c_void), (0 as u32));
    }
}

// source line 6398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_peer_ucast_cipher(mut mac_addr: *mut u8, mut uc_cipher: i32, mut cipher_cap: i32) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_peer_ucast_cipher\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    peer = wlan_objmgr_get_peer((*(wma)).psoc, wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev), ((mac_addr) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer of peer_mac %pM not found\0".as_ptr()) as *const u8), ((b"wma_set_peer_ucast_cipher\0".as_ptr()) as *const u8), mac_addr);
        return;
    }
    wlan_crypto_set_peer_param(peer, (((4 as i32)) as u32), ((cipher_cap) as u32));
    wlan_crypto_set_peer_param(peer, (((1 as i32)) as u32), ((uc_cipher) as u32));
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set unicast cipher %x and cap %x for %pM\0".as_ptr()) as *const u8), uc_cipher, cipher_cap, mac_addr);
}

// source line 6425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_set_key(mut session_id: u8, mut pairwise: bool, mut key_index: u8, mut peer_mac: *const u8, mut cipher_type: u32) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_update_set_key\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if (!(!(wma).is_null())) {
        return;
    }
    iface = (((((*(wma)).interfaces).wrapping_offset((session_id) as isize))) as *mut wma_txrx_node);
    if (!(!(iface).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: iface not found for session id %d\0".as_ptr()) as *const u8), ((b"wma_update_set_key\0".as_ptr()) as *const u8), ((session_id) as i32));
        return;
    }
    if !(iface).is_null() {
        (*(iface)).is_waiting_for_key = ((0 as i32)) != 0;
    }
    wma_send_set_key_rsp(session_id, peer_mac, pairwise, key_index);
}

// source line 6447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_bss_color_collision_info_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut obss_color_info: *mut wmi_obss_color_collision_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_obss_color_collision_info);
    let mut status: u32 = 0 as u32;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid obss_color_collision event buffer\0".as_ptr()) as *const u8), ((b"wma_vdev_bss_color_collision_info_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    obss_color_info = ((__qdf_mem_malloc((16u64), ((b"wma_vdev_bss_color_collision_info_handler\0".as_ptr()) as *const u8), (((6460 as i32)) as u32))) as *mut wmi_obss_color_collision_info);
    if (!(!(obss_color_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_unified_extract_obss_color_collision_info((((*(wma)).wmi_handle) as *mut wmi_unified), event, obss_color_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract obss color info\0".as_ptr()) as *const u8), ((b"wma_vdev_bss_color_collision_info_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((obss_color_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(wma_is_vdev_valid((*(obss_color_info)).vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id %d\0".as_ptr()) as *const u8), ((b"wma_vdev_bss_color_collision_info_handler\0".as_ptr()) as *const u8), (*(obss_color_info)).vdev_id);
        __qdf_mem_free(((obss_color_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    wma_send_msg(wma, (((4525 as i32)) as u16), ((obss_color_info) as *mut core::ffi::c_void), (0 as u32));
    return (0 as i32);
}

// source line 6486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_ani_level_evt_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut ani: *mut wmi_host_ani_level_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_ani_level_event);
    let mut num_freqs: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut pmac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ret: i32 = 0 as i32;
    '__lbl_free: {
        wma = ((handle) as *mut t_wma_handle);
        ani = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_ani_level_event);
        num_freqs = (0 as u32);
        ret = (0 as i32);
        pmac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_get_ani_level_evt_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
        if (((!(!(pmac).is_null()))) || ((!(!(wma).is_null())))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pmac or wma\0".as_ptr()) as *const u8), ((b"wma_get_ani_level_evt_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_unified_extract_ani_level((((*(wma)).wmi_handle) as *mut wmi_unified), event_buf, (((&raw mut (ani))) as *mut *mut wmi_host_ani_level_event), (((&raw mut (num_freqs))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract ani level\0".as_ptr()) as *const u8), ((b"wma_get_ani_level_evt_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!((((*(pmac)).ani_params).ani_level_cb).is_some())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ani_level_cb\0".as_ptr()) as *const u8), ((b"wma_get_ani_level_evt_handler\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        ((((*(pmac)).ani_params).ani_level_cb).unwrap_unchecked())(ani, ((num_freqs) as u8), ((*(pmac)).ani_params).context);
    } // label: free
    __qdf_mem_free(((ani) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 6539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_txq_flush_config_send(mut params: *mut peer_txq_flush_config_params) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_peer_txq_flush_config_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_peer_txq_flush_config_send\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_peer_txq_flush_config_send\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    return wmi_unified_peer_txq_flush_config_send(wmi_handle, params);
}

// source line 6562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_flush_tids_send(mut peer_addr: *mut u8, mut param: *mut peer_flush_params) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_peer_flush_tids_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_peer_flush_tids_send\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_peer_flush_tids_send\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    return wmi_unified_peer_flush_tids_send(wmi_handle, peer_addr, param);
}

