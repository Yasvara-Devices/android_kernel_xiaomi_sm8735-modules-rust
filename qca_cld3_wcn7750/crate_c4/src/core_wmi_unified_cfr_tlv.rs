// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_cfr_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_cfr_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
unsafe extern "C" fn extract_cfr_peer_tx_event_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut peer_tx_event: *mut wmi_cfr_peer_tx_event_param) -> u32 {
    let mut idx: i32 = 0 as i32;
    let mut param_buf: *mut WMI_PEER_CFR_CAPTURE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_CFR_CAPTURE_EVENTID_param_tlvs);
    let mut peer_tx_event_ev: *mut wmi_peer_cfr_capture_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_cfr_capture_event_fixed_param);
    let mut chain_phase_ev: *mut wmi_peer_cfr_capture_event_phase_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_cfr_capture_event_phase_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_PEER_CFR_CAPTURE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cfr capture buffer\0".as_ptr()) as *const u8), ((b"extract_cfr_peer_tx_event_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    peer_tx_event_ev = (*(param_buf)).fixed_param;
    if (!(!(peer_tx_event_ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer cfr capture buffer is null\0".as_ptr()) as *const u8), ((b"extract_cfr_peer_tx_event_param_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(peer_tx_event)).capture_method = (*(peer_tx_event_ev)).capture_method;
    (*(peer_tx_event)).vdev_id = (*(peer_tx_event_ev)).vdev_id;
    {
        (*((((((((&raw mut ((*(peer_tx_event)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(peer_tx_event_ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(peer_tx_event)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_tx_event_ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(peer_tx_event)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_tx_event_ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(peer_tx_event)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_tx_event_ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(peer_tx_event)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(peer_tx_event_ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(peer_tx_event)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_tx_event_ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(peer_tx_event)).primary_20mhz_chan = (*(peer_tx_event_ev)).chan_mhz;
    (*(peer_tx_event)).bandwidth = (*(peer_tx_event_ev)).bandwidth;
    (*(peer_tx_event)).phy_mode = (*(peer_tx_event_ev)).phy_mode;
    (*(peer_tx_event)).band_center_freq1 = (*(peer_tx_event_ev)).band_center_freq1;
    (*(peer_tx_event)).band_center_freq2 = (*(peer_tx_event_ev)).band_center_freq2;
    (*(peer_tx_event)).spatial_streams = (*(peer_tx_event_ev)).sts_count;
    (*(peer_tx_event)).correlation_info_1 = (*(peer_tx_event_ev)).correlation_info_1;
    (*(peer_tx_event)).correlation_info_2 = (*(peer_tx_event_ev)).correlation_info_2;
    (*(peer_tx_event)).status = (*(peer_tx_event_ev)).status;
    (*(peer_tx_event)).timestamp_us = (*(peer_tx_event_ev)).timestamp_us;
    (*(peer_tx_event)).counter = (*(peer_tx_event_ev)).counter;
    qdf_mem_copy((((((&raw mut (*(peer_tx_event)).chain_rssi)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_tx_event_ev)).chain_rssi)) as *mut u32)) as *const core::ffi::c_void), (((32u64)) as u32));
    if (wmi_peer_cfr_capture_event_fixed_param::__bf_get_cfo_measurement_valid(((peer_tx_event_ev) as *const wmi_peer_cfr_capture_event_fixed_param))) != 0 {
        (*(peer_tx_event)).cfo_measurement = ((wmi_peer_cfr_capture_event_fixed_param::__bf_get_cfo_measurement(((peer_tx_event_ev) as *const wmi_peer_cfr_capture_event_fixed_param))) as i32);
    } else {
        (*(peer_tx_event)).cfo_measurement = (0 as i32);
    }
    (*(peer_tx_event)).rx_start_ts = (*(peer_tx_event_ev)).rx_start_ts;
    (*(peer_tx_event)).rx_ts_reset = (*(peer_tx_event_ev)).rx_ts_reset;
    (*(peer_tx_event)).mcs_rate = (((*(peer_tx_event_ev)).mcs_gi_info) & ((255 as u32)));
    (*(peer_tx_event)).gi_type = (((((*(peer_tx_event_ev)).mcs_gi_info) >> (((8 as i32)) as u32))) & ((255 as u32)));
    chain_phase_ev = (*(param_buf)).phase_param;
    if !(chain_phase_ev).is_null() {
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(peer_tx_event)).chain_phase)) as *mut u16)).wrapping_offset((idx) as isize)) = (((((((65535 as i32)) as u32)) & ((*((((&raw mut (*(chain_phase_ev)).chain_phase)) as *mut u32)).wrapping_offset((idx) as isize))))) as u16);
                (*((((&raw mut (*(peer_tx_event)).agc_gain)) as *mut u8)).wrapping_offset((idx) as isize)) = (((((((((((*((((&raw mut (*(chain_phase_ev)).agc_gain_index)) as *mut u32)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) >> (((({ let __a: i32 = idx; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((8 as i32)))) as u32))) as u8)) as i32)) & ((255 as i32)))) as u8);
                (*((((&raw mut (*(peer_tx_event)).agc_gain_tbl_index)) as *mut u8)).wrapping_offset((idx) as isize)) = (((((((((((*((((&raw mut (*(chain_phase_ev)).agc_gain_tbl_index)) as *mut u32)).wrapping_offset(({ let __a: i32 = idx; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) >> (((({ let __a: i32 = idx; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((8 as i32)))) as u32))) as u8)) as i32)) & ((255 as i32)))) as u8);
            }
        }
    }
    return (0 as u32);
}

// source line 102
unsafe extern "C" fn populate_wmi_cfr_param(mut grp_id: u8, mut rcc: *mut cfr_rcc_param, mut param: *mut wmi_cfr_filter_group_config) {
    let mut tgt_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    (*((((&raw mut (*(param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (54722616 as u32);
    tgt_cfg = (((((((&raw mut (*(rcc)).curr)) as *mut ta_ra_cfr_cfg)).wrapping_offset((grp_id) as isize))) as *mut ta_ra_cfr_cfg);
    (*(param)).filter_group_id = ((grp_id) as u32);
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ta_ra_cfr_cfg::__bf_get_valid_ta(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_ta_mask(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_ra(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_ra_mask(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_bw_mask(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_nss_mask(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((64 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_mgmt_subtype(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((128 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_ctrl_subtype(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((7 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((256 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).filter_set_valid_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_valid_data_subtype(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((1 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        (*((((&raw mut (*(param)).ta_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(tgt_cfg)).tx_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(param)).ta_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(tgt_cfg)).tx_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    {
        (*((((&raw mut (*(param)).ta_addr_mask)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(tgt_cfg)).tx_addr_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr_mask)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr_mask)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(param)).ta_addr_mask)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(tgt_cfg)).tx_addr_mask)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(tgt_cfg)).tx_addr_mask)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    {
        (*((((&raw mut (*(param)).ra_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(tgt_cfg)).rx_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(param)).ra_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(tgt_cfg)).rx_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    {
        (*((((&raw mut (*(param)).ra_addr_mask)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(tgt_cfg)).rx_addr_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr_mask)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr_mask)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(param)).ra_addr_mask)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(tgt_cfg)).rx_addr_mask)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(tgt_cfg)).rx_addr_mask)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    {
        { let __lp = ((&raw mut (*(param)).bw_nss_filter)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((63 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).bw_nss_filter)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ta_ra_cfr_cfg::__bf_get_bw(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((63 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(param)).bw_nss_filter)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16711680 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(param)).bw_nss_filter)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ta_ra_cfr_cfg::__bf_get_nss(((tgt_cfg) as *const ta_ra_cfr_cfg))) as u32)) & ((255 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    (*(param)).mgmt_subtype_filter = ((core::ptr::read_unaligned(((&raw mut (*(tgt_cfg)).mgmt_subtype_filter)) as *const u16)) as u32);
    (*(param)).ctrl_subtype_filter = ((core::ptr::read_unaligned(((&raw mut (*(tgt_cfg)).ctrl_subtype_filter)) as *const u16)) as u32);
    (*(param)).data_subtype_filter = ((core::ptr::read_unaligned(((&raw mut (*(tgt_cfg)).data_subtype_filter)) as *const u16)) as u32);
}

// source line 149
unsafe extern "C" fn send_cfr_rcc_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut rcc: *mut cfr_rcc_param) -> u32 {
    let mut cmd: *mut wmi_cfr_capture_filter_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_cfr_capture_filter_cmd_fixed_param);
    let mut param: *mut wmi_cfr_filter_group_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_cfr_filter_group_config);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut grp_id: u8 = 0 as u8;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    len = (((56 as u64)) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((((((*(rcc)).num_grp_tlvs) as u64)).wrapping_mul((60u64)))) as u32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_cfr_rcc_cmd_tlv\0".as_ptr()) as *const u8), (((162 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"send_cfr_rcc_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_cfr_capture_filter_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (54657072 as u32);
    (*(cmd)).pdev_id = (((*(ops)).convert_host_pdev_id_to_target).unwrap_unchecked())(wmi_handle, (((*(rcc)).pdev_id) as u32));
    {
        { let __lp = ((&raw mut (*(cmd)).capture_interval)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16777215 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).capture_interval)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rcc)).capture_interval) & ((16777215 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).capture_duration)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16777215 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).capture_duration)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rcc)).capture_duration) & ((16777215 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).capture_count)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65535 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).capture_count)) as *mut u32; let __old = *__lp; let __nv = (__old | (((cfr_rcc_param::__bf_get_capture_count(((rcc) as *const cfr_rcc_param))) & ((65535 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).capture_count)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65536 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).capture_count)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((cfr_rcc_param::__bf_get_capture_intval_mode_sel(((rcc) as *const cfr_rcc_param))) & ((1 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_group_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65535 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_group_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(rcc)).filter_group_bitmap) as u32)) & ((65535 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).ul_mu_user_mask_upper)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((31 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).ul_mu_user_mask_upper)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rcc)).ul_mu_user_mask_upper) & ((31 as u32))))); *__lp = __nv; __nv };
    }
    (*(cmd)).ul_mu_user_mask_lower = (*(rcc)).ul_mu_user_mask_lower;
    {
        { let __lp = ((&raw mut (*(cmd)).freeze_tlv_delay_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).freeze_tlv_delay_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((cfr_rcc_param::__bf_get_freeze_tlv_delay_cnt_en(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).freeze_tlv_delay_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((510 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).freeze_tlv_delay_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((cfr_rcc_param::__bf_get_freeze_tlv_delay_cnt_thr(((rcc) as *const cfr_rcc_param))) as u32)) & ((255 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((cfr_rcc_param::__bf_get_m_directed_ftm(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((cfr_rcc_param::__bf_get_m_all_ftm_ack(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((cfr_rcc_param::__bf_get_m_ndpa_ndp_directed(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((cfr_rcc_param::__bf_get_m_ndpa_ndp_all(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((cfr_rcc_param::__bf_get_m_ta_ra_filter(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((64 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((cfr_rcc_param::__bf_get_en_ta_ra_filter_in_as_fp(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).filter_type)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((cfr_rcc_param::__bf_get_m_all_packet(((rcc) as *const cfr_rcc_param))) as u32)) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((52u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((((*(rcc)).num_grp_tlvs) as u64)).wrapping_mul((60u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    if ((*(rcc)).num_grp_tlvs) != 0 {
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        param = ((buf_ptr) as *mut wmi_cfr_filter_group_config);
        {
            grp_id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = grp_id; let __nv = (__old).wrapping_add(1); grp_id = __nv; __old }; }
                if !(((((grp_id) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
                if (qdf_atomic_test_bit(((grp_id) as i32), (((((&raw mut (*(rcc)).modified_in_curr_session)) as *mut u64)) as *mut u64))) != 0 {
                    populate_wmi_cfr_param(grp_id, rcc, param);
                    { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
                }
            }
        }
    }
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((278529 as i32)) as u32), ((b"send_cfr_rcc_cmd_tlv\0".as_ptr()) as *const u8), (((229 as i32)) as u32));
    if (status) != 0 {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 237
unsafe extern "C" fn extract_cfr_phase_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_cfr_phase_delta_param) -> u32 {
    let mut param_buf: *mut WMI_PDEV_AOA_PHASEDELTA_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_AOA_PHASEDELTA_EVENTID_param_tlvs);
    let mut phase_event: *mut wmi_pdev_aoa_phasedelta_evt_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_aoa_phasedelta_evt_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_PDEV_AOA_PHASEDELTA_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cfr aoa phase delta buffer\0".as_ptr()) as *const u8), ((b"extract_cfr_phase_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    phase_event = (*(param_buf)).fixed_param;
    if (!(!(phase_event).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR phase AoA delta buffer is NULL\0".as_ptr()) as *const u8), ((b"extract_cfr_phase_param_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(param)).freq = (*(phase_event)).freq;
    (*(param)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_target_to_host).unwrap_unchecked())(wmi_handle, (*(phase_event)).pdev_id);
    (*(param)).max_chains = (((*(phase_event)).chainInfo) & ((((65535 as i32)) as u32)));
    (*(param)).chain_phase_mask = (((((*(phase_event)).chainInfo) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
    qdf_mem_copy((((((&raw mut (*(param)).ibf_cal_val)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(phase_event)).perChainIbfCalVal)) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(param)).phase_delta)) as *mut [u32; 31])) as *mut core::ffi::c_void), (((((&raw mut (*(phase_event)).phasedelta)) as *mut [u32; 31])) as *const core::ffi::c_void), (((248u64)) as u32));
    return (0 as u32);
}

// source line 408
unsafe extern "C" fn send_peer_cfr_capture_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut peer_cfr_params) -> u32 {
    let mut cmd: *mut wmi_peer_cfr_capture_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_cfr_capture_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((32u64)) as i32);
    let mut ret: i32 = 0 as i32;
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_peer_cfr_capture_cmd_tlv\0".as_ptr()) as *const u8), (((416 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s:wmi_buf_alloc failed\n\0".as_ptr()) as *const u8), ((b"send_peer_cfr_capture_cmd_tlv\0".as_ptr()) as *const u8), ((b"send_peer_cfr_capture_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_peer_cfr_capture_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (49479708 as u32);
    {
        (*((((&raw mut (*(cmd)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((*(param)).macaddr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((*(param)).macaddr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((*(param)).macaddr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((*(param)).macaddr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((*(param)).macaddr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((*(param)).macaddr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).request = (*(param)).request;
    (*(cmd)).vdev_id = (*(param)).vdev_id;
    (*(cmd)).periodicity = (*(param)).periodicity;
    (*(cmd)).bandwidth = (*(param)).bandwidth;
    (*(cmd)).capture_method = (*(param)).capture_method;
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((24602 as i32)) as u32), ((b"send_peer_cfr_capture_cmd_tlv\0".as_ptr()) as *const u8), (((436 as i32)) as u32))) as i32);
    if (((0 as i32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_PEER_CFR_CAPTURE_CMDID\0".as_ptr()) as *const u8), ((b"send_peer_cfr_capture_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return ((ret) as u32);
}

// source line 446
#[inline(always)]
unsafe extern "C" fn wmi_enh_cfr_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_cfr_rcc_cmd = Some(send_cfr_rcc_cmd_tlv);
}

// source line 466
unsafe extern "C" fn wmi_cfr_attach_enh_aoa_tlv(mut ops: *mut wmi_ops) {
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_cfr_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_peer_cfr_capture_cmd = Some(send_peer_cfr_capture_cmd_tlv);
    (*(ops)).extract_cfr_peer_tx_event_param = Some(extract_cfr_peer_tx_event_param_tlv);
    (*(ops)).extract_cfr_phase_param = Some(extract_cfr_phase_param_tlv);
    wmi_cfr_attach_enh_aoa_tlv(ops);
    wmi_enh_cfr_attach_tlv(wmi_handle);
}

