// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_concurrency_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_concurrency_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn send_set_enable_disable_mcc_adaptive_scheduler_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut mcc_adaptive_scheduler: u32, mut pdev_id: u32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_resmgr_adaptive_ocs_enable_disable_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_resmgr_adaptive_ocs_enable_disable_cmd_fixed_param);
    let mut len: u16 = (((12u64)) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_enable_disable_mcc_adaptive_scheduler_cmd_tlv\0".as_ptr()) as *const u8), (((49 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_resmgr_adaptive_ocs_enable_disable_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13565960 as u32);
    (*(cmd)).enable = mcc_adaptive_scheduler;
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, pdev_id);
    wmi_mtrace((((135169 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((135169 as i32)) as u32), ((b"send_set_enable_disable_mcc_adaptive_scheduler_cmd_tlv\0".as_ptr()) as *const u8), (((67 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send enable/disable MCC adaptive scheduler command\0".as_ptr()) as *const u8), ((b"send_set_enable_disable_mcc_adaptive_scheduler_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 89
unsafe extern "C" fn send_set_mcc_channel_time_latency_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut mcc_channel_freq: u32, mut mcc_channel_time_latency: u32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmdTL: *mut wmi_resmgr_set_chan_latency_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_resmgr_set_chan_latency_cmd_fixed_param);
    let mut len: u16 = (0 as u16);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut chan_latency: wmi_resmgr_chan_latency = core::mem::zeroed::<wmi_resmgr_chan_latency>();
    let mut num_channels: u32 = (((1 as i32)) as u32);
    let mut chan1_freq: u32 = mcc_channel_freq;
    let mut latency_chan1: u32 = mcc_channel_time_latency;
    if ((((latency_chan1) > ((0 as u32)))) && (((latency_chan1) < ((((30 as i32)) as u32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid time latency for Channel #1 = %dms Minimum is 30ms (or 0 to use default value by firmware)\0".as_ptr()) as *const u8), ((b"send_set_mcc_channel_time_latency_cmd_tlv\0".as_ptr()) as *const u8), latency_chan1);
        return (((4 as i32)) as u32);
    }
    len = (((((12 as u64)).wrapping_add(((((num_channels) as u64)).wrapping_mul((8u64)))))) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_mcc_channel_time_latency_cmd_tlv\0".as_ptr()) as *const u8), (((120 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmdTL = ((qdf_nbuf_data(buf)) as *mut wmi_resmgr_set_chan_latency_cmd_fixed_param);
    (*((((&raw mut (*(cmdTL)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13697028 as u32);
    (*(cmdTL)).num_chans = num_channels;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | (((((((num_channels) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (chan_latency).chan_mhz = chan1_freq;
    (chan_latency).latency = latency_chan1;
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (chan_latency))) as *mut wmi_resmgr_chan_latency)) as *const core::ffi::c_void), (((8u64)) as u32));
    wmi_mtrace((((135171 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((135171 as i32)) as u32), ((b"send_set_mcc_channel_time_latency_cmd_tlv\0".as_ptr()) as *const u8), (((142 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send MCC Channel Time Latency command\0".as_ptr()) as *const u8), ((b"send_set_mcc_channel_time_latency_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        {
            {
            }
        }
    }
    return ret;
}

// source line 161
unsafe extern "C" fn send_set_mcc_channel_time_quota_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut adapter_1_chan_freq: u32, mut adapter_1_quota: u32, mut adapter_2_chan_freq: u32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = (0 as u16);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmdTQ: *mut wmi_resmgr_set_chan_time_quota_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_resmgr_set_chan_time_quota_cmd_fixed_param);
    let mut chan_quota: wmi_resmgr_chan_time_quota = core::mem::zeroed::<wmi_resmgr_chan_time_quota>();
    let mut quota_chan1: u32 = adapter_1_quota;
    let mut quota_chan2: u32 = (((((100 as i32)) as u32)).wrapping_sub(quota_chan1));
    let mut num_channels: u32 = (((2 as i32)) as u32);
    let mut chan1_freq: u32 = adapter_1_chan_freq;
    let mut chan2_freq: u32 = adapter_2_chan_freq;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"freq1:%dMHz, Quota1:%dms, freq2:%dMHz, Quota2:%dms\0".as_ptr()) as *const u8), chan1_freq, quota_chan1, chan2_freq, quota_chan2);
    if ((((quota_chan1) < ((((20 as i32)) as u32)))) || (((quota_chan1) > ((((80 as i32)) as u32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid time quota for Chan #1=%dms. Min: %dms, Max: %dms\0".as_ptr()) as *const u8), ((b"send_set_mcc_channel_time_quota_cmd_tlv\0".as_ptr()) as *const u8), quota_chan1, (20 as i32), (80 as i32));
        return (((4 as i32)) as u32);
    }
    len = (((((12 as u64)).wrapping_add(((((num_channels) as u64)).wrapping_mul((8u64)))))) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_mcc_channel_time_quota_cmd_tlv\0".as_ptr()) as *const u8), (((198 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmdTQ = ((qdf_nbuf_data(buf)) as *mut wmi_resmgr_set_chan_time_quota_cmd_fixed_param);
    (*((((&raw mut (*(cmdTQ)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13631492 as u32);
    (*(cmdTQ)).num_chans = num_channels;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | (((((((num_channels) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (chan_quota).chan_mhz = chan1_freq;
    (chan_quota).channel_time_quota = quota_chan1;
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (chan_quota))) as *mut wmi_resmgr_chan_time_quota)) as *const core::ffi::c_void), (((8u64)) as u32));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    (chan_quota).chan_mhz = chan2_freq;
    (chan_quota).channel_time_quota = quota_chan2;
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (chan_quota))) as *mut wmi_resmgr_chan_time_quota)) as *const core::ffi::c_void), (((8u64)) as u32));
    wmi_mtrace((((135170 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((135170 as i32)) as u32), ((b"send_set_mcc_channel_time_quota_cmd_tlv\0".as_ptr()) as *const u8), (((227 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send MCC Channel Time Quota command\0".as_ptr()) as *const u8), ((b"send_set_mcc_channel_time_quota_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        {
            {
            }
        }
    }
    return ret;
}

// source line 244
unsafe extern "C" fn convert_to_host_quota_type(mut quota_type: u32) -> u32 {
    match ((quota_type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mcc quota unknown quota type %d\0".as_ptr()) as *const u8), ((b"convert_to_host_quota_type\0".as_ptr()) as *const u8), quota_type);
            return (((255 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 269
unsafe extern "C" fn extract_mcc_quota_ev_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut mcc_quota_info) -> u32 {
    let mut param_tlvs: *mut WMI_RESMGR_CHAN_TIME_QUOTA_CHANGED_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_RESMGR_CHAN_TIME_QUOTA_CHANGED_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_resmgr_chan_time_quota_changed_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_resmgr_chan_time_quota_changed_event_fixed_param);
    let mut i: u8 = 0 as u8;
    let mut wmi_mcc_quota_info: *mut wmi_resmgr_chan_time_quota_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_resmgr_chan_time_quota_tlv);
    if (!(!(param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mcc quota information param is null\0".as_ptr()) as *const u8), ((b"extract_mcc_quota_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    param_tlvs = ((evt_buf) as *mut WMI_RESMGR_CHAN_TIME_QUOTA_CHANGED_EVENTID_param_tlvs);
    if (((!(!(param_tlvs).is_null()))) || ((!(!((*(param_tlvs)).fixed_param).is_null())))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mcc quota event buffer\0".as_ptr()) as *const u8), ((b"extract_mcc_quota_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fixed_param = (*(param_tlvs)).fixed_param;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"mcc quota type %d, num %d\0".as_ptr()) as *const u8), (*(fixed_param)).quota_type, (*(param_tlvs)).num_chan_quota);
    (*(param)).r#type = convert_to_host_quota_type((*(fixed_param)).quota_type);
    if (((*(param)).r#type) == ((((255 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    if (!(!((*(param_tlvs)).chan_quota).is_null())) {
        (*(param)).num_chan_quota = (0 as u32);
        return (0 as u32);
    }
    if (((*(param_tlvs)).num_chan_quota) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: mcc quota num %d unexpected\0".as_ptr()) as *const u8), ((b"extract_mcc_quota_ev_param_tlv\0".as_ptr()) as *const u8), (*(param_tlvs)).num_chan_quota);
    }
    (*(param)).num_chan_quota = { let mut __UNIQUE_ID_x__1180: u32 = (*(param_tlvs)).num_chan_quota;
let mut __UNIQUE_ID_y__1181: u32 = (((4 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) };
    wmi_mcc_quota_info = (*(param_tlvs)).chan_quota;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(param)).num_chan_quota))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(param)).chan_quota)) as *mut channel_quota)).wrapping_offset((i) as isize))).chan_mhz = (((*(wmi_mcc_quota_info).wrapping_offset((i) as isize))).chan_time_quota).chan_mhz;
            ((*((((&raw mut (*(param)).chan_quota)) as *mut channel_quota)).wrapping_offset((i) as isize))).channel_time_quota = (((*(wmi_mcc_quota_info).wrapping_offset((i) as isize))).chan_time_quota).channel_time_quota;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"mcc quota [%d] chan %d, quota %d\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut (*(param)).chan_quota)) as *mut channel_quota)).wrapping_offset((i) as isize))).chan_mhz, ((*((((&raw mut (*(param)).chan_quota)) as *mut channel_quota)).wrapping_offset((i) as isize))).channel_time_quota);
        }
    }
    return (0 as u32);
}

// source line 320
unsafe extern "C" fn wmi_mcc_quota_evt_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).extract_mcc_quota_ev_param = Some(extract_mcc_quota_ev_param_tlv);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_concurrency_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_set_enable_disable_mcc_adaptive_scheduler_cmd = Some(send_set_enable_disable_mcc_adaptive_scheduler_cmd_tlv);
    (*(ops)).send_set_mcc_channel_time_latency_cmd = Some(send_set_mcc_channel_time_latency_cmd_tlv);
    (*(ops)).send_set_mcc_channel_time_quota_cmd = Some(send_set_mcc_channel_time_quota_cmd_tlv);
    wmi_mcc_quota_evt_attach_tlv(wmi_handle);
}

