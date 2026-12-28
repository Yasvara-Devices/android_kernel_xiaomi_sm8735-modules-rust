// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_interop_issues_ap_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_interop_issues_ap_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn extract_interop_issues_ap_ev_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut data: *mut wlan_interop_issues_ap_event) -> u32 {
    let mut fixed_param: *mut wmi_pdev_rap_info_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_rap_info_event_fixed_param);
    let mut param_buf: *mut WMI_PDEV_RAP_INFO_EVENTID_param_tlvs = ((evt_buf) as *mut WMI_PDEV_RAP_INFO_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param_buf\0".as_ptr()) as *const u8), ((b"extract_interop_issues_ap_ev_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed_praram\0".as_ptr()) as *const u8), ((b"extract_interop_issues_ap_ev_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (((*(fixed_param)).r#type) != ((((1 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid type\0".as_ptr()) as *const u8), ((b"extract_interop_issues_ap_ev_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    (*(data)).pdev_id = (*(fixed_param)).pdev_id;
    {
        (*((((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_param)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_param)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_param)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_param)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_param)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_param)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    return (0 as u32);
}

// source line 71
unsafe extern "C" fn send_set_rap_ps_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut rap: *mut wlan_interop_issues_ap_info) -> u32 {
    let mut cmd: *mut wmi_pdev_set_rap_config_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_rap_config_fixed_param);
    let mut param: *mut wmi_pdev_set_rap_config_on_sta_ps_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_rap_config_on_sta_ps_tlv_param);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut i: u64 = 0 as u64;
    count = (*(rap)).count;
    len = (((((20 as u64)).wrapping_add((((12u64)).wrapping_mul(((count) as u64)))))) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_set_rap_ps_cmd_tlv\0".as_ptr()) as *const u8), (((84 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_pdev_set_rap_config_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (51970060 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (((255 as i32)) as u32));
    (*(cmd)).r#type = (((1 as i32)) as u32);
    if (*(rap)).detect_enable {
        (*(cmd)).sta_ps_detection_enabled = (((1 as i32)) as u32);
    } else {
        (*(cmd)).sta_ps_detection_enabled = (0 as u32);
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((12u64)).wrapping_mul(((count) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((count) as u64)))) { break '__kf_loop_1; }
            param = ((buf_ptr) as *mut wmi_pdev_set_rap_config_on_sta_ps_tlv_param);
            (*((((&raw mut (*(param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52035592 as u32);
            {
                (*((((&raw mut (*(param)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*((((&raw mut (*(rap)).rap_items)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*((((&raw mut (*(rap)).rap_items)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*((((&raw mut (*(rap)).rap_items)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*((((&raw mut (*(rap)).rap_items)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                (*((((&raw mut (*(param)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*((((&raw mut (*(rap)).rap_items)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*((((&raw mut (*(rap)).rap_items)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
        }
    }
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((16439 as i32)) as u32), ((b"send_set_rap_ps_cmd_tlv\0".as_ptr()) as *const u8), (((123 as i32)) as u32));
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_interop_issues_ap_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).extract_interop_issues_ap_ev_param = Some(extract_interop_issues_ap_ev_param_tlv);
    (*(ops)).send_set_rap_ps_cmd = Some(send_set_rap_ps_cmd_tlv);
}

