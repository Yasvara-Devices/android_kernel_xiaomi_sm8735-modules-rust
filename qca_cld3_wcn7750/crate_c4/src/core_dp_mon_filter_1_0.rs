// ===========================================================================
// LAYER 1: Module Core Logic — dp_mon_filter_1.0
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_mon_filter_1.0.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 119
unsafe extern "C" fn dp_mon_filter_check_co_exist(mut pdev: *mut dp_pdev) -> u32 {
    let mut mac_id: u8 = (0 as u8);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, mac_id);
    if (((((((*(mon_pdev)).rx_pktlog_mode) as i32)) != ((0 as i32)))) && (((!((*(mon_mac)).mvdev).is_null()) || (((((*(mon_pdev)).monitor_configured) as i32)) != 0)))) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Rx pktlog full/lite can't exist with modes\nMonitor Mode:%d\0".as_ptr()) as *const u8), ((b"dp_mon_filter_check_co_exist\0".as_ptr()) as *const u8), (*(pdev)).soc, (((*(mon_pdev)).monitor_configured) as i32));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 565
unsafe extern "C" fn dp_mon_filter_set_reset_mon_dest(mut pdev: *mut dp_pdev, mut pfilter: *mut dp_mon_filter) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mode: u32 = (0 as u32);
    let mut srng_type: u32 = (((if ((((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
    if (*(pfilter)).valid {
        dp_mon_filter_set_mon_cmn(pdev, pfilter);
        dp_mon_filter_show_filter(mon_pdev, mode, pfilter);
        (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = (*(pfilter));
    } else {
        (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = (*(pfilter));
    }
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_mon_mode_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mode: u32 = (0 as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_setup_mon_mode_1_0\0".as_ptr()) as *const u8));
        return;
    }
    soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Soc Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_setup_mon_mode_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_filter_set_reset_mon_dest(pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    qdf_mem_zero((((((&raw mut (filter))) as *mut dp_mon_filter)) as *mut core::ffi::c_void), (((92u64)) as u32));
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_filter_set_status_cmn(mon_pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    dp_mon_filter_show_filter(mon_pdev, mode, (((&raw mut (filter))) as *mut dp_mon_filter));
    srng_type = (((1 as i32)) as u32);
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_mon_mode_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mode: u32 = (0 as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_reset_mon_mode_1_0\0".as_ptr()) as *const u8));
        return;
    }
    soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Soc Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_reset_mon_mode_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    dp_mon_filter_set_reset_mon_dest(pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    srng_type = (((1 as i32)) as u32);
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 659
unsafe extern "C" fn dp_mon_set_reset_mon_filter(mut filter: *mut dp_mon_filter, mut val: bool) {
    if val {
        __qdf_trace_noop((((115 as i32)) as u32), ((b"Set monitor filter settings\0".as_ptr()) as *const u8));
        ((*(filter)).tlv_filter).enable_mon_mac_filter = ((1 as i32)) != 0;
        htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        ((*(filter)).tlv_filter).md_mgmt_filter = (((65535 as i32)) as u16);
        ((*(filter)).tlv_filter).md_ctrl_filter = (((65535 as i32)) as u16);
        ((*(filter)).tlv_filter).md_data_filter = (0 as u16);
    } else {
        __qdf_trace_noop((((115 as i32)) as u32), ((b"Reset monitor filter settings\0".as_ptr()) as *const u8));
        ((*(filter)).tlv_filter).enable_mon_mac_filter = ((0 as i32)) != 0;
        htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
        ((*(filter)).tlv_filter).md_mgmt_filter = (0 as u16);
        ((*(filter)).tlv_filter).md_ctrl_filter = (0 as u16);
        ((*(filter)).tlv_filter).md_data_filter = (0 as u16);
    }
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_set_reset_mon_mac_filter_1_0(mut pdev: *mut dp_pdev, mut val: bool) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut mode: u32 = (0 as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_set_reset_mon_mac_filter_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    __qdf_trace_noop((((115 as i32)) as u32), ((b"Updating monitor buffer filter\0".as_ptr()) as *const u8));
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_set_reset_mon_filter((((&raw mut (filter))) as *mut dp_mon_filter), val);
    dp_mon_filter_set_reset_mon_dest(pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    __qdf_trace_noop((((115 as i32)) as u32), ((b"Updating monitor status cmn filter\0".as_ptr()) as *const u8));
    qdf_mem_zero((((((&raw mut (filter))) as *mut dp_mon_filter)) as *mut core::ffi::c_void), (((92u64)) as u32));
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_filter_set_status_cmn(mon_pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    dp_mon_set_reset_mon_filter((((&raw mut (filter))) as *mut dp_mon_filter), val);
    dp_mon_filter_show_filter(mon_pdev, mode, (((&raw mut (filter))) as *mut dp_mon_filter));
    srng_type = (((1 as i32)) as u32);
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_rx_pkt_log_full_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut mode: u32 = (((1 as i32)) as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_setup_rx_pkt_log_full_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_filter_set_status_cmn(mon_pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    htt_rx_ring_tlv_filter::__bf_set_packet_header((((&raw mut (filter).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_start((((&raw mut (filter).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_end((((&raw mut (filter).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_mpdu_end((((&raw mut (filter).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_attention((((&raw mut (filter).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    dp_mon_filter_show_filter(mon_pdev, mode, (((&raw mut (filter))) as *mut dp_mon_filter));
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_rx_pkt_log_full_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut mode: u32 = (((1 as i32)) as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_reset_rx_pkt_log_full_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_rx_pkt_log_lite_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut mode: u32 = (((2 as i32)) as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_setup_rx_pkt_log_lite_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_filter_set_status_cmn(mon_pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    dp_mon_filter_show_filter(mon_pdev, mode, (((&raw mut (filter))) as *mut dp_mon_filter));
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_rx_pkt_log_lite_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut mode: u32 = (((2 as i32)) as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_reset_rx_pkt_log_lite_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 801
unsafe extern "C" fn dp_mon_filter_set_reset_rx_pkt_log_cbf_dest(mut pdev: *mut dp_pdev, mut pfilter: *mut dp_mon_filter) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mode: u32 = (((3 as i32)) as u32);
    let mut srng_type: u32 = (((if ((((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
    if (*(pfilter)).valid {
        dp_mon_filter_set_cbf_cmn(pdev, pfilter);
        dp_mon_filter_show_filter(mon_pdev, mode, pfilter);
        (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = (*(pfilter));
    } else {
        (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = (*(pfilter));
    }
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_rx_pkt_log_cbf_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mode: u32 = (((3 as i32)) as u32);
    let mut srng_type: u32 = (((1 as i32)) as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_setup_rx_pkt_log_cbf_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Soc Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_setup_rx_pkt_log_cbf_1_0\0".as_ptr()) as *const u8));
        return;
    }
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_filter_set_status_cbf(pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    dp_mon_filter_show_filter(mon_pdev, mode, (((&raw mut (filter))) as *mut dp_mon_filter));
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
    qdf_mem_zero((((((&raw mut (filter))) as *mut dp_mon_filter)) as *mut core::ffi::c_void), (((92u64)) as u32));
    (filter).valid = ((1 as i32)) != 0;
    dp_mon_filter_set_reset_rx_pkt_log_cbf_dest(pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_rx_pktlog_cbf_1_0(mut pdev: *mut dp_pdev) {
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mode: u32 = (((3 as i32)) as u32);
    let mut srng_type: u32 = (0 as u32);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_reset_rx_pktlog_cbf_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Soc Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_reset_rx_pktlog_cbf_1_0\0".as_ptr()) as *const u8));
        return;
    }
    dp_mon_filter_set_reset_rx_pkt_log_cbf_dest(pdev, (((&raw mut (filter))) as *mut dp_mon_filter));
    srng_type = (((1 as i32)) as u32);
    (*((*((*(mon_pdev)).filter).wrapping_offset((mode) as isize))).wrapping_offset((srng_type) as isize)) = filter;
}

// source line 911
#[inline(always)]
unsafe extern "C" fn dp_mon_should_reset_buf_ring_filter(mut pdev: *mut dp_pdev) -> bool {
    let mut mac_id: u8 = (0 as u8);
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, mac_id);
    return ((if !((*(mon_mac)).mvdev).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 940
#[inline(always)]
unsafe extern "C" fn dp_mon_filter_dest_for_mm_rx_mon(mut soc: *mut dp_soc) -> bool {
    if ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((0 as u32)))))) && (((((((16 as i32)) as u32)) & ((*(soc)).mon_flags))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 950
unsafe extern "C" fn dp_mon_filter_dest_update(mut pdev: *mut dp_pdev, mut pfilter: *mut dp_mon_filter, mut pmon_mode_set: *mut bool) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut srng_type: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    srng_type = (((if ((((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
    dp_mon_filter_h2t_setup(soc, pdev, srng_type, pfilter);
    (*(pmon_mode_set)) = (*(pfilter)).valid;
    if (*(pmon_mode_set)) {
        status = dp_mon_ht2_rx_ring_cfg(soc, pdev, srng_type, (((&raw mut (*(pfilter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter));
    } else {
        if dp_mon_should_reset_buf_ring_filter(pdev) {
            if dp_mon_filter_dest_for_mm_rx_mon(soc) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reset rxdma buffer to regular filter\0".as_ptr()) as *const u8), ((b"dp_mon_filter_dest_update\0".as_ptr()) as *const u8));
                status = ((((*(soc)).arch_ops).dp_rxdma_ring_sel_cfg).unwrap_unchecked())(soc);
            } else {
                status = dp_mon_ht2_rx_ring_cfg(soc, pdev, srng_type, (((&raw mut (*(pfilter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter));
            }
        } else {
            if ((((((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable) as i32)) != 0) || (((target_type) == ((((36 as i32)) as u32))))) {
                if ((((((*(mon_pdev)).monitor_configured) as i32)) != 0) || (((((*(pmon_mode_set))) as i32)) != 0)) {
                    status = dp_mon_ht2_rx_ring_cfg(soc, pdev, srng_type, (((&raw mut (*(pfilter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter));
                }
            }
        }
    }
    return status;
}

// source line 998
unsafe extern "C" fn dp_mon_filter_dest_reset(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut srng_type: u32 = (((if ((((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
    dp_mon_filter_reset_mon_srng(soc, pdev, srng_type);
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_update_1_0(mut pdev: *mut dp_pdev) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mon_mode_set: bool = ((0 as i32)) != 0;
    let mut filter: dp_mon_filter = { let mut __init: dp_mon_filter = core::mem::zeroed();
__init.valid = ((0 as i32)) != 0;
__init };
    let mut status: u32 = (0 as u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_update_1_0\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Soc Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_update_1_0\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = dp_mon_filter_check_co_exist(pdev);
    if ((status) != ((0 as u32))) {
        return status;
    }
    status = dp_mon_filter_dest_update(pdev, (((&raw mut (filter))) as *mut dp_mon_filter), (((&raw mut (mon_mode_set))) as *mut bool));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Monitor destination ring filter setting failed\0".as_ptr()) as *const u8), ((b"dp_mon_filter_update_1_0\0".as_ptr()) as *const u8), soc);
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (filter))) as *mut dp_mon_filter)) as *mut core::ffi::c_void), (((92u64)) as u32));
    dp_mon_filter_h2t_setup(soc, pdev, (((1 as i32)) as u32), (((&raw mut (filter))) as *mut dp_mon_filter));
    if (((!((filter).valid))) && ((((mon_mode_set) as i32)) != 0)) {
        dp_mon_filter_dest_reset(pdev);
    }
    if ((dp_mon_ht2_rx_ring_cfg(soc, pdev, (((1 as i32)) as u32), (((&raw mut (filter).tlv_filter)) as *mut htt_rx_ring_tlv_filter))) != ((0 as u32))) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Monitor status ring filter setting failed\0".as_ptr()) as *const u8), ((b"dp_mon_filter_update_1_0\0".as_ptr()) as *const u8), soc);
        dp_mon_filter_dest_reset(pdev);
        return (((16 as i32)) as u32);
    }
    return status;
}

// source line 1112
unsafe extern "C" fn dp_cfr_filter_1_0(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut enable: bool, mut filter_val: *mut cdp_monitor_filter, mut cfr_enable_monitor_mode: bool) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut htt_tlv_filter: htt_rx_ring_tlv_filter = { let mut __init: htt_rx_ring_tlv_filter = core::mem::zeroed();
htt_rx_ring_tlv_filter::__bf_set_mpdu_start(&raw mut __init, (0 as u32));
__init };
    let mut max_mac_rings: i32 = 0 as i32;
    let mut mac_id: u8 = (0 as u8);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_cfr_filter_1_0\0".as_ptr()) as *const u8));
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    mon_mac = dp_get_mon_mac(pdev, mac_id);
    if !((*(mon_mac)).mvdev).is_null() {
        if (((((enable) as i32)) != 0) && ((((cfr_enable_monitor_mode) as i32)) != 0)) {
            (*(pdev)).cfr_rcc_mode = ((1 as i32)) != 0;
        } else {
            (*(pdev)).cfr_rcc_mode = ((0 as i32)) != 0;
        }
        return;
    }
    soc = (*(pdev)).soc;
    (*(pdev)).cfr_rcc_mode = ((0 as i32)) != 0;
    max_mac_rings = wlan_cfg_get_num_mac_rings((*(pdev)).wlan_cfg_ctx);
    dp_update_num_mac_rings_for_dbs(soc, (((&raw mut (max_mac_rings))) as *mut i32));
    __qdf_trace_noop((((146 as i32)) as u32), ((b"Max_mac_rings %d\0".as_ptr()) as *const u8), max_mac_rings);
    qdf_trace_msg((((146 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: enable : %d, mode: 0x%x\0".as_ptr()) as *const u8), ((b"dp_cfr_filter_1_0\0".as_ptr()) as *const u8), ((enable) as i32), (((*(filter_val)).mode) as i32));
    if enable {
        (*(pdev)).cfr_rcc_mode = ((1 as i32)) != 0;
        htt_rx_ring_tlv_filter::__bf_set_ppdu_start((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_ppdu_end((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats_ext((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_ppdu_end_status_done((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_mpdu_start((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_offset_valid((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
        htt_rx_ring_tlv_filter::__bf_set_enable_fp((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((if ((((((*(filter_val)).mode) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
        htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
        htt_rx_ring_tlv_filter::__bf_set_enable_mo((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((if ((((((*(filter_val)).mode) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
        htt_rx_ring_tlv_filter::__bf_set_fp_mgmt_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((*(filter_val)).fp_mgmt) as u32));
        htt_rx_ring_tlv_filter::__bf_set_fp_ctrl_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((*(filter_val)).fp_ctrl) as u32));
        htt_rx_ring_tlv_filter::__bf_set_fp_data_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((*(filter_val)).fp_data) as u32));
        htt_rx_ring_tlv_filter::__bf_set_mo_mgmt_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((*(filter_val)).mo_mgmt) as u32));
        htt_rx_ring_tlv_filter::__bf_set_mo_ctrl_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((*(filter_val)).mo_ctrl) as u32));
        htt_rx_ring_tlv_filter::__bf_set_mo_data_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((*(filter_val)).mo_data) as u32));
    }
    {
        mac_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((((mac_id) as i32)) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
            let mut mac_for_pdev: i32 = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
            htt_h2t_rx_ring_cfg((*(soc)).htt_handle, mac_for_pdev, ((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng, (17 as i32), (((1472 as u64)) as i32), (((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter));
        }
    }
}

// source line 1190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cfr_filter_register_1_0(mut ops: *mut cdp_ops) {
    (*((*(ops)).mon_ops)).txrx_cfr_filter = Some(dp_cfr_filter_1_0);
}

