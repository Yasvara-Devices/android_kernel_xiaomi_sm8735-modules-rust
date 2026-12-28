// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_fwol_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_fwol_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn send_set_elna_bypass_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut set_elna_bypass_request) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_set_elna_bypass_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_set_elna_bypass_cmd_fixed_param);
    let mut len: u16 = (((12u64)) as u16);
    let mut ret: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8), (((45 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_set_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_set_elna_bypass_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (53936136 as u32);
    (*(cmd)).vdev_id = (((*(req)).vdev_id) as u32);
    (*(cmd)).en_dis = (*(req)).elna_mode;
    wmi_mtrace((((118811 as i32)) as u32), (((*(req)).vdev_id) as u16), (*(req)).elna_mode);
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((118811 as i32)) as u32), ((b"send_set_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8), (((60 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set param command ret = %d\0".as_ptr()) as *const u8), ((b"send_set_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 79
unsafe extern "C" fn send_get_elna_bypass_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut get_elna_bypass_request) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_get_elna_bypass_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_get_elna_bypass_cmd_fixed_param);
    let mut len: u16 = (((8u64)) as u16);
    let mut ret: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_get_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8), (((87 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_get_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_get_elna_bypass_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (54001668 as u32);
    (*(cmd)).vdev_id = (((*(req)).vdev_id) as u32);
    wmi_mtrace((((118812 as i32)) as u32), (((*(req)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((118812 as i32)) as u32), ((b"send_get_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8), (((101 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set param command ret = %d\0".as_ptr()) as *const u8), ((b"send_get_elna_bypass_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 121
unsafe extern "C" fn extract_get_elna_bypass_resp_tlv(mut wmi_handle: *mut wmi_unified, mut resp_buf: *mut core::ffi::c_void, mut resp: *mut get_elna_bypass_response) -> u32 {
    let mut param_buf: *mut WMI_GET_ELNA_BYPASS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_GET_ELNA_BYPASS_EVENTID_param_tlvs);
    let mut evt: *mut wmi_get_elna_bypass_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_get_elna_bypass_event_fixed_param);
    param_buf = ((resp_buf) as *mut WMI_GET_ELNA_BYPASS_EVENTID_param_tlvs);
    evt = (*(param_buf)).fixed_param;
    if (!(!(evt).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid get elna bypass event\0".as_ptr()) as *const u8), ((b"extract_get_elna_bypass_resp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Get elna bypass %d from vdev %d\0".as_ptr()) as *const u8), (*(evt)).en_dis, (*(evt)).vdev_id);
    (*(resp)).vdev_id = (((*(evt)).vdev_id) as u8);
    (*(resp)).elna_mode = (*(evt)).en_dis;
    return (0 as u32);
}

// source line 145
unsafe extern "C" fn wmi_fwol_attach_elna_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).send_set_elna_bypass_cmd = Some(send_set_elna_bypass_cmd_tlv);
    (*(ops)).send_get_elna_bypass_cmd = Some(send_get_elna_bypass_cmd_tlv);
    (*(ops)).extract_get_elna_bypass_resp = Some(extract_get_elna_bypass_resp_tlv);
}

// source line 207
unsafe extern "C" fn wmi_fwol_attach_dscp_tid_tlv(mut ops: *mut wmi_ops) {
}

// source line 223
unsafe extern "C" fn send_set_mdns_fqdn_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut mdns_info: *mut mdns_config_info) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd: *mut wmi_mdns_set_fqdn_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mdns_set_fqdn_cmd_fixed_param);
    let mut len: u16 = (((16u64)) as u16);
    let mut fqdn_len_aligned: u16 = 0 as u16;
    let mut ret: u32 = 0 as u32;
    fqdn_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(mdns_info)).fqdn_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    if ((((fqdn_len_aligned) as u32)) < ((*(mdns_info)).fqdn_len)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: integer overflow while rounding up data_len\0".as_ptr()) as *const u8), ((b"send_set_mdns_fqdn_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if ((((fqdn_len_aligned) as u64)) > ((1532 as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_max_msg_size overflow for given data_len\0".as_ptr()) as *const u8), ((b"send_set_mdns_fqdn_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add(((fqdn_len_aligned) as u64)))) as u16)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_mdns_fqdn_cmd_tlv\0".as_ptr()) as *const u8), (((245 as i32)) as u32));
    if (!(!(buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_set_mdns_fqdn_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mdns_set_fqdn_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (23199756 as u32);
    (*(cmd)).vdev_id = (*(mdns_info)).vdev_id;
    (*(cmd)).r#type = (*(mdns_info)).fqdn_type;
    (*(cmd)).fqdn_len = (*(mdns_info)).fqdn_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((((fqdn_len_aligned) as i32)) & ((65535 as i32)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(mdns_info)).fqdn_data)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).fqdn_len);
    wmi_mtrace((((192514 as i32)) as u32), (((*(mdns_info)).vdev_id) as u16), (*(mdns_info)).fqdn_type);
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((192514 as i32)) as u32), ((b"send_set_mdns_fqdn_cmd_tlv\0".as_ptr()) as *const u8), (((269 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 286
unsafe extern "C" fn send_set_mdns_response_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut mdns_info: *mut mdns_config_info) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd: *mut wmi_mdns_set_resp_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mdns_set_resp_cmd_fixed_param);
    let mut len: u16 = (((16u64)) as u16);
    let mut resp_len_aligned: u16 = 0 as u16;
    let mut ret: u32 = 0 as u32;
    resp_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(mdns_info)).answer_payload_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    if ((((resp_len_aligned) as u32)) < ((*(mdns_info)).answer_payload_len)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: integer overflow while rounding up data_len\0".as_ptr()) as *const u8), ((b"send_set_mdns_response_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if ((((resp_len_aligned) as u64)) > ((1532 as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_max_msg_size overflow for given data_len\0".as_ptr()) as *const u8), ((b"send_set_mdns_response_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add(((resp_len_aligned) as u64)))) as u16)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_mdns_response_cmd_tlv\0".as_ptr()) as *const u8), (((308 as i32)) as u32));
    if (!(!(buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_set_mdns_response_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mdns_set_resp_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (23265292 as u32);
    (*(cmd)).vdev_id = (*(mdns_info)).vdev_id;
    (*(cmd)).AR_count = (*(mdns_info)).resource_record_count;
    (*(cmd)).resp_len = (*(mdns_info)).answer_payload_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((((resp_len_aligned) as i32)) & ((65535 as i32)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(mdns_info)).answer_payload_data)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).resp_len);
    wmi_mtrace((((192515 as i32)) as u32), (((*(mdns_info)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((192515 as i32)) as u32), ((b"send_set_mdns_response_cmd_tlv\0".as_ptr()) as *const u8), (((331 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 348
unsafe extern "C" fn send_set_mdns_offload_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut mdns_info: *mut mdns_config_info) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_mdns_offload_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mdns_offload_cmd_fixed_param);
    let mut len: u16 = (((12u64)) as u16);
    let mut ret: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_mdns_offload_cmd_tlv\0".as_ptr()) as *const u8), (((356 as i32)) as u32));
    if (!(!(buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_set_mdns_offload_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_mdns_offload_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (23134216 as u32);
    (*(cmd)).vdev_id = (*(mdns_info)).vdev_id;
    (*(cmd)).enable = (((*(mdns_info)).enable) as u32);
    wmi_mtrace((((192513 as i32)) as u32), (((*(mdns_info)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((192513 as i32)) as u32), ((b"send_set_mdns_offload_cmd_tlv\0".as_ptr()) as *const u8), (((373 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 388
unsafe extern "C" fn send_set_mdns_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut mdns_info: *mut mdns_config_info) -> u32 {
    let mut ret: u32 = 0 as u32;
    if (!((*(mdns_info)).enable)) {
        ret = send_set_mdns_offload_cmd_tlv(wmi_handle, mdns_info);
        if (((0 as u32)) != (ret)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send mDNS offload command. ret = %d\0".as_ptr()) as *const u8), ((b"send_set_mdns_config_cmd_tlv\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        return ret;
    }
    ret = send_set_mdns_fqdn_cmd_tlv(wmi_handle, mdns_info);
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set fqdn command. ret = %d\0".as_ptr()) as *const u8), ((b"send_set_mdns_config_cmd_tlv\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ret;
    }
    ret = send_set_mdns_response_cmd_tlv(wmi_handle, mdns_info);
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set mDNS response command. ret = %d\0".as_ptr()) as *const u8), ((b"send_set_mdns_config_cmd_tlv\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ret;
    }
    ret = send_set_mdns_offload_cmd_tlv(wmi_handle, mdns_info);
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set mDNS offload  command. ret = %d\0".as_ptr()) as *const u8), ((b"send_set_mdns_config_cmd_tlv\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ret;
    }
    return ret;
}

// source line 422
unsafe extern "C" fn wmi_fwol_attach_mdns_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).send_set_mdns_config_cmd = Some(send_set_mdns_config_cmd_tlv);
}

// source line 444
unsafe extern "C" fn send_get_thermal_stats_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req_type: u32, mut temp_offset: u8) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_thermal_stats_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_thermal_stats_cmd_fixed_param);
    let mut len: u16 = (((12u64)) as u16);
    let mut ret: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_get_thermal_stats_cmd_tlv\0".as_ptr()) as *const u8), (((453 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_get_thermal_stats_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_thermal_stats_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (66519048 as u32);
    (*(cmd)).thermal_action = req_type;
    (*(cmd)).thermal_offset = ((temp_offset) as u32);
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((90129 as i32)) as u32), ((b"send_get_thermal_stats_cmd_tlv\0".as_ptr()) as *const u8), (((467 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send get thermal stats cmd = %d\0".as_ptr()) as *const u8), ((b"send_get_thermal_stats_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 476
unsafe extern "C" fn wmi_fwol_attach_thermal_stats_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).send_get_thermal_stats_cmd = Some(send_get_thermal_stats_cmd_tlv);
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_fwol_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    wmi_fwol_attach_elna_tlv(ops);
    wmi_fwol_attach_dscp_tid_tlv(ops);
    wmi_fwol_attach_mdns_tlv(ops);
    wmi_fwol_attach_thermal_stats_tlv(ops);
}

