// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_dcs_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_dcs_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn extract_dcs_interference_type_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wlan_host_dcs_interference_param) -> u32 {
    let mut param_buf: *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs = ((evt_buf) as *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dcs interference event buffer\0".as_ptr()) as *const u8), ((b"extract_dcs_interference_type_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!((*(param_buf)).fixed_param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param\0".as_ptr()) as *const u8), ((b"extract_dcs_interference_type_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).interference_type = (*((*(param_buf)).fixed_param)).interference_type;
    (*(param)).pdev_id = (((*((*(wmi_handle)).ops)).convert_target_pdev_id_to_host).unwrap_unchecked())(wmi_handle, (*((*(param_buf)).fixed_param)).pdev_id);
    (*(param)).vdev_id = (((*((*(param_buf)).fixed_param)).vdev_id) as u8);
    return (0 as u32);
}

// source line 71
unsafe extern "C" fn extract_dcs_im_tgt_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut wlan_stat: *mut wlan_host_dcs_im_tgt_stats) -> u32 {
    let mut param_buf: *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs);
    let mut ev: *mut _wlan_dcs_im_tgt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wlan_dcs_im_tgt_stats);
    param_buf = ((evt_buf) as *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dcs interference event buffer\0".as_ptr()) as *const u8), ((b"extract_dcs_im_tgt_stats_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).wlan_stat;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wlan stat\0".as_ptr()) as *const u8), ((b"extract_dcs_im_tgt_stats_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(wlan_stat)).reg_tsf32 = (*(ev)).reg_tsf32;
    (*(wlan_stat)).last_ack_rssi = (*(ev)).last_ack_rssi;
    (*(wlan_stat)).tx_waste_time = (*(ev)).tx_waste_time;
    (*(wlan_stat)).rx_time = (*(ev)).rx_time;
    (*(wlan_stat)).phyerr_cnt = (*(ev)).phyerr_cnt;
    ((*(wlan_stat)).mib_stats).listen_time = (*(ev)).listen_time;
    ((*(wlan_stat)).mib_stats).reg_tx_frame_cnt = (*(ev)).reg_tx_frame_cnt;
    ((*(wlan_stat)).mib_stats).reg_rx_frame_cnt = (*(ev)).reg_rx_frame_cnt;
    ((*(wlan_stat)).mib_stats).reg_rxclr_cnt = (*(ev)).reg_rxclr_cnt;
    ((*(wlan_stat)).mib_stats).reg_cycle_cnt = (*(ev)).reg_cycle_cnt;
    ((*(wlan_stat)).mib_stats).reg_rxclr_ext_cnt = (*(ev)).reg_rxclr_ext_cnt;
    ((*(wlan_stat)).mib_stats).reg_ofdm_phyerr_cnt = (*(ev)).reg_ofdm_phyerr_cnt;
    ((*(wlan_stat)).mib_stats).reg_cck_phyerr_cnt = (*(ev)).reg_cck_phyerr_cnt;
    (*(wlan_stat)).chan_nf = (((*(ev)).chan_nf) as u32);
    (*(wlan_stat)).my_bss_rx_cycle_count = (*(ev)).my_bss_rx_cycle_count;
    return (0 as u32);
}

// source line 119
unsafe extern "C" fn extract_dcs_awgn_info_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut awgn_info: *mut wlan_host_dcs_awgn_info) -> u32 {
    let mut param_buf: *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs);
    let mut ev: *mut wlan_dcs_awgn_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dcs_awgn_info);
    param_buf = ((evt_buf) as *mut WMI_DCS_INTERFERENCE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).awgn_int;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid awgn info\0".as_ptr()) as *const u8), ((b"extract_dcs_awgn_info_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(awgn_info)).channel_width = wmi_map_ch_width((*(ev)).channel_width);
    (*(awgn_info)).center_freq = (*(ev)).chan_freq;
    (*(awgn_info)).center_freq0 = (*(ev)).center_freq0;
    (*(awgn_info)).center_freq1 = (*(ev)).center_freq1;
    (*(awgn_info)).chan_bw_intf_bitmap = (*(ev)).chan_bw_interference_bitmap;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"width: %u, freq: %u, freq0: %u, freq1: %u, bitmap: 0x%x\0".as_ptr()) as *const u8), (*(awgn_info)).channel_width, (*(awgn_info)).center_freq, (*(awgn_info)).center_freq0, (*(awgn_info)).center_freq1, (*(awgn_info)).chan_bw_intf_bitmap);
    return (0 as u32);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_dcs_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).extract_dcs_interference_type = Some(extract_dcs_interference_type_tlv);
    (*(ops)).extract_dcs_im_tgt_stats = Some(extract_dcs_im_tgt_stats_tlv);
    (*(ops)).extract_dcs_awgn_info = Some(extract_dcs_awgn_info_tlv);
}

