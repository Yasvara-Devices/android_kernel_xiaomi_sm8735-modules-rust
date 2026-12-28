// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_dbr_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_dbr_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn send_dbr_cfg_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut cfg: *mut direct_buf_rx_cfg_req) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_dma_ring_cfg_req_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_dma_ring_cfg_req_fixed_param);
    let mut ret: u32 = 0 as u32;
    let mut len: i32 = (((52u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, (((52u64)) as u32), ((b"send_dbr_cfg_cmd_tlv\0".as_ptr()) as *const u8), (((41 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"send_dbr_cfg_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_dma_ring_cfg_req_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46137392 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_host_pdev_id_to_target).unwrap_unchecked())(wmi_handle, (*(cfg)).pdev_id);
    (*(cmd)).mod_id = (*(cfg)).mod_id;
    (*(cmd)).base_paddr_lo = (*(cfg)).base_paddr_lo;
    (*(cmd)).base_paddr_hi = (*(cfg)).base_paddr_hi;
    (*(cmd)).head_idx_paddr_lo = (*(cfg)).head_idx_paddr_lo;
    (*(cmd)).head_idx_paddr_hi = (*(cfg)).head_idx_paddr_hi;
    (*(cmd)).tail_idx_paddr_lo = (*(cfg)).tail_idx_paddr_lo;
    (*(cmd)).tail_idx_paddr_hi = (*(cfg)).tail_idx_paddr_hi;
    (*(cmd)).num_elems = (*(cfg)).num_elems;
    (*(cmd)).buf_size = (*(cfg)).buf_size;
    (*(cmd)).num_resp_per_event = (*(cfg)).num_resp_per_event;
    (*(cmd)).event_timeout_ms = (*(cfg)).event_timeout_ms;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"wmi_dma_ring_cfg_req_fixed_param pdev id %d mod id %dbase paddr lo %x base paddr hi %x head idx paddr lo %xhead idx paddr hi %x tail idx paddr lo %xtail idx addr hi %x num elems %d buf size %d num resp %devent timeout %d\0".as_ptr()) as *const u8), (*(cmd)).pdev_id, (*(cmd)).mod_id, (*(cmd)).base_paddr_lo, (*(cmd)).base_paddr_hi, (*(cmd)).head_idx_paddr_lo, (*(cmd)).head_idx_paddr_hi, (*(cmd)).tail_idx_paddr_lo, (*(cmd)).tail_idx_paddr_hi, (*(cmd)).num_elems, (*(cmd)).buf_size, (*(cmd)).num_resp_per_event, (*(cmd)).event_timeout_ms);
    wmi_mtrace((((16436 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((16436 as i32)) as u32), ((b"send_dbr_cfg_cmd_tlv\0".as_ptr()) as *const u8), (((80 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: :wmi cmd send failed\0".as_ptr()) as *const u8), ((b"send_dbr_cfg_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 89
unsafe extern "C" fn extract_scaling_params_service_ready_ext_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut idx: u8, mut param: *mut wlan_psoc_host_spectral_scaling_params) -> u32 {
    let mut param_buf: *mut WMI_SERVICE_READY_EXT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SERVICE_READY_EXT_EVENTID_param_tlvs);
    let mut spectral_bin_scaling_params: *mut wmi_spectral_bin_scaling_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_spectral_bin_scaling_params);
    param_buf = ((event) as *mut WMI_SERVICE_READY_EXT_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    spectral_bin_scaling_params = (((((*(param_buf)).wmi_bin_scaling_params).wrapping_offset((idx) as isize))) as *mut wmi_spectral_bin_scaling_params);
    (*(param)).pdev_id = (((*((*(wmi_handle)).ops)).convert_target_pdev_id_to_host).unwrap_unchecked())(wmi_handle, (*(spectral_bin_scaling_params)).pdev_id);
    (*(param)).low_level_offset = (*(spectral_bin_scaling_params)).low_level_offset;
    (*(param)).formula_id = (*(spectral_bin_scaling_params)).formula_id;
    (*(param)).high_level_offset = (*(spectral_bin_scaling_params)).high_level_offset;
    (*(param)).rssi_thr = (*(spectral_bin_scaling_params)).rssi_thr;
    (*(param)).default_agc_max_gain = (*(spectral_bin_scaling_params)).default_agc_max_gain;
    return (0 as u32);
}

// source line 117
unsafe extern "C" fn extract_dbr_buf_release_fixed_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut param: *mut direct_buf_rx_rsp) -> u32 {
    let mut param_buf: *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_dma_buf_release_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_dma_buf_release_fixed_param);
    param_buf = ((event) as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    if (!(!(ev).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(param)).pdev_id = (((*((*(wmi_handle)).ops)).convert_target_pdev_id_to_host).unwrap_unchecked())(wmi_handle, (*(ev)).pdev_id);
    (*(param)).mod_id = (*(ev)).mod_id;
    if (((!(((*(param_buf)).num_entries) != 0))) || ((((*(param_buf)).num_entries) < ((*(ev)).num_buf_release_entry)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: actual num of buf release entries less than provided entries\0".as_ptr()) as *const u8), ((b"extract_dbr_buf_release_fixed_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).num_buf_release_entry = (*(ev)).num_buf_release_entry;
    if (((((((((!(((*(param_buf)).num_meta_data) != 0))) || ((((*(param_buf)).num_meta_data) < ((*(ev)).num_meta_data_entry))))) && ((((!(((*(param_buf)).num_cv_meta_data) != 0))) || ((((*(param_buf)).num_cv_meta_data) < ((*(ev)).num_meta_data_entry))))))) && ((((!(((*(param_buf)).num_cqi_meta_data) != 0))) || ((((*(param_buf)).num_cqi_meta_data) < ((*(ev)).num_meta_data_entry))))))) && ((((!(((*(param_buf)).num_wifi_radar_meta_data) != 0))) || ((((*(param_buf)).num_wifi_radar_meta_data) < ((*(ev)).num_meta_data_entry)))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  actual num of meta data entries less than provided entries\0".as_ptr()) as *const u8), ((b"extract_dbr_buf_release_fixed_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).num_meta_data_entry = (*(param_buf)).num_meta_data;
    (*(param)).num_cv_meta_data_entry = (*(param_buf)).num_cv_meta_data;
    (*(param)).num_cqi_meta_data_entry = (*(param_buf)).num_cqi_meta_data;
    (*(param)).num_wifi_radar_meta_data_entry = (*(param_buf)).num_wifi_radar_meta_data;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"pdev id %d mod id %d num buf release entry %d\0".as_ptr()) as *const u8), (*(param)).pdev_id, (*(param)).mod_id, (*(param)).num_buf_release_entry);
    return (0 as u32);
}

// source line 163
unsafe extern "C" fn extract_dbr_buf_release_entry_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_entry) -> u32 {
    let mut param_buf: *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    let mut entry: *mut wmi_dma_buf_release_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_dma_buf_release_entry);
    param_buf = ((event) as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    entry = (((((*(param_buf)).entries).wrapping_offset((idx) as isize))) as *mut wmi_dma_buf_release_entry);
    if (!(!(entry).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Entry is NULL\0".as_ptr()) as *const u8), ((b"extract_dbr_buf_release_entry_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"paddr_lo[%d] = %x\0".as_ptr()) as *const u8), ((idx) as i32), (*(entry)).paddr_lo);
    (*(param)).paddr_lo = (*(entry)).paddr_lo;
    (*(param)).paddr_hi = (*(entry)).paddr_hi;
    return (0 as u32);
}

// source line 188
unsafe extern "C" fn extract_dbr_buf_metadata_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_metadata) -> u32 {
    let mut param_buf: *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    let mut entry: *mut wmi_dma_buf_release_spectral_meta_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_dma_buf_release_spectral_meta_data);
    param_buf = ((event) as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    entry = (((((*(param_buf)).meta_data).wrapping_offset((idx) as isize))) as *mut wmi_dma_buf_release_spectral_meta_data);
    if (!(!(entry).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Entry is NULL\0".as_ptr()) as *const u8), ((b"extract_dbr_buf_metadata_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(param)).noisefloor)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (*(entry)).noise_floor)) as *mut i32)) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__1180: u64 = (32u64);
let mut __UNIQUE_ID_y__1181: u64 = (32u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) }) as u32));
    (*(param)).reset_delay = (*(entry)).reset_delay;
    (*(param)).cfreq1 = (*(entry)).freq1;
    (*(param)).cfreq2 = (*(entry)).freq2;
    (*(param)).ch_width = (*(entry)).ch_width;
    return (0 as u32);
}

// source line 217
unsafe extern "C" fn extract_dbr_buf_cv_metadata_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_cv_metadata) -> u32 {
    let mut param_buf: *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_dma_buf_release_cv_upload_meta_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_dma_buf_release_cv_upload_meta_data);
    param_buf = ((event) as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    ev = (((((*(param_buf)).cv_meta_data).wrapping_offset((idx) as isize))) as *mut wmi_dma_buf_release_cv_upload_meta_data);
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CV metadata is NULL\0".as_ptr()) as *const u8), ((b"extract_dbr_buf_cv_metadata_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(param)).is_valid = (*(ev)).is_valid;
    (*(param)).fb_type = (*(ev)).fb_type;
    (*(param)).asnr_len = (((((*(ev)).asnr_params) & ((65535 as u32)))) as u16);
    (*(param)).asnr_offset = (((((((*(ev)).asnr_params) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
    (*(param)).dsnr_len = (((((*(ev)).dsnr_params) & ((65535 as u32)))) as u16);
    (*(param)).dsnr_offset = (((((((*(ev)).dsnr_params) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
    {
        (*((((((((&raw mut ((*(param)).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(param)).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(param)).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(param)).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(param)).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((((((&raw mut ((*(param)).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(param)).fb_params = (*(ev)).fb_params;
    return (0 as u32);
}

// source line 252
unsafe extern "C" fn extract_dbr_buf_cqi_metadata_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_cqi_metadata) -> u32 {
    let mut param_buf: *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_dma_buf_release_cqi_upload_meta_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_dma_buf_release_cqi_upload_meta_data);
    let mut asnr_len: u16 = 0 as u16;
    let mut asnr_offset: u16 = 0 as u16;
    let mut num_users: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    param_buf = ((event) as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    ev = (((((*(param_buf)).cqi_meta_data).wrapping_offset((idx) as isize))) as *mut wmi_dma_buf_release_cqi_upload_meta_data);
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CQI metadata is NULL\0".as_ptr()) as *const u8), ((b"extract_dbr_buf_cqi_metadata_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(param)).fb_params = wmi_dma_buf_release_cqi_upload_meta_data::__bf_get_fb_params_cqi(((ev) as *const wmi_dma_buf_release_cqi_upload_meta_data));
    asnr_len = (((((*(ev)).asnr_params) & ((65535 as u32)))) as u16);
    asnr_offset = (((((((*(ev)).asnr_params) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((((*(param)).fb_params) >> ((((i) as i32)) as u32))) & ((1 as u32)))) != 0 {
                {
                    { let __lp = ((&raw mut (*(param)).is_valid)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((((1 as u32)) << ((((i) as i32)) as u32)))))); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(param)).is_valid)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u32)) << ((((i) as i32)) as u32)))); *__lp = __nv; __nv };
                }
                ((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).asnr_len = asnr_len;
                ((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).asnr_offset = ((((((asnr_offset) as i32)).wrapping_add(((((i) as i32)).wrapping_mul((512 as i32)))))) as u16);
                ((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).fb_params = (((((*(param)).fb_params) >> (((((3 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((2 as i32)))))) as u32))) & ((3 as u32)));
                {
                    (*((((((((&raw mut (((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr)).wrapping_offset((i) as isize))) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr)).wrapping_offset((i) as isize))) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr)).wrapping_offset((i) as isize))) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr)).wrapping_offset((i) as isize))) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr)).wrapping_offset((i) as isize))) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                    (*((((((((&raw mut (((*((((&raw mut (*(param)).user_info)) as *mut direct_buf_rx_cqi_per_user_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((((((&raw mut (*(ev)).peer_mac_address)) as *mut _wmi_mac_addr)).wrapping_offset((i) as isize))) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                }
                { let __old = num_users; let __nv = (__old).wrapping_add(1); num_users = __nv; __old };
            }
        }
    }
    (*(param)).num_users = num_users;
    return (0 as u32);
}

// source line 300
unsafe extern "C" fn extract_dbr_buf_wifi_radar_metadata_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_wifi_radar_metadata) -> u32 {
    let mut param_buf: *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_dma_buf_release_wifi_radar_meta_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_dma_buf_release_wifi_radar_meta_data);
    param_buf = ((event) as *mut WMI_PDEV_DMA_RING_BUF_RELEASE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    ev = (((((*(param_buf)).wifi_radar_meta_data).wrapping_offset((idx) as isize))) as *mut wmi_dma_buf_release_wifi_radar_meta_data);
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi radar metadata is NULL\0".as_ptr()) as *const u8), ((b"extract_dbr_buf_wifi_radar_metadata_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(param)).timestamp_us = (*(ev)).timestamp_us;
    (*(param)).phy_mode = (*(ev)).phy_mode;
    (*(param)).chan_mhz = (*(ev)).chan_mhz;
    (*(param)).band_center_freq1 = (*(ev)).band_center_freq1;
    (*(param)).band_center_freq2 = (*(ev)).band_center_freq2;
    (*(param)).tx_chain_mask = (*(ev)).tx_chain_mask;
    (*(param)).rx_chain_mask = (*(ev)).rx_chain_mask;
    (*(param)).num_ltf_tx = (*(ev)).num_ltf_tx;
    (*(param)).num_skip_ltf_rx = (*(ev)).num_skip_ltf_rx;
    (*(param)).num_ltf_accumulation = (*(ev)).num_ltf_accumulation;
    return (0 as u32);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_dbr_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_dbr_cfg_cmd = Some(send_dbr_cfg_cmd_tlv);
    (*(ops)).extract_dbr_buf_release_entry = Some(extract_dbr_buf_release_entry_tlv);
    (*(ops)).extract_dbr_buf_metadata = Some(extract_dbr_buf_metadata_tlv);
    (*(ops)).extract_dbr_buf_cv_metadata = Some(extract_dbr_buf_cv_metadata_tlv);
    (*(ops)).extract_dbr_buf_cqi_metadata = Some(extract_dbr_buf_cqi_metadata_tlv);
    (*(ops)).extract_dbr_buf_release_fixed = Some(extract_dbr_buf_release_fixed_tlv);
    (*(ops)).extract_scaling_params_service_ready_ext = Some(extract_scaling_params_service_ready_ext_tlv);
    (*(ops)).extract_dbr_buf_wifi_radar_metadata = Some(extract_dbr_buf_wifi_radar_metadata_tlv);
}

