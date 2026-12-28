// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_coap_tlv
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_coap_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn send_coap_add_pattern_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut coap_offload_reply_param) -> u32 {
    let mut cmd: *mut WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut coapmsg_len_align: u32 = 0 as u32;
    let mut verify_len_align: u32 = 0 as u32;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev id %d pattern id %d timeout %d src ip 0x%x:%d coap msg len %d\0".as_ptr()) as *const u8), (*(param)).vdev_id, (*(param)).pattern_id, (*(param)).cache_timeout, (*(param)).src_ip_v4, (((*(param)).src_udp_port) as i32), (*(param)).coapmsg_len);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"filter: dest ip 0x%x:%d is bc %d verify offset %d len %d\0".as_ptr()) as *const u8), (*(param)).dest_ip_v4, (((*(param)).dest_udp_port) as i32), (((*(param)).dest_ip_v4_is_bc) as i32), (*(param)).verify_offset, (*(param)).verify_len);
    if (((((((!(!((*(param)).verify).is_null()))) || ((!(((*(param)).verify_len) != 0))))) || ((!(!((*(param)).coapmsg).is_null()))))) || ((!(((*(param)).coapmsg_len) != 0)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"send_coap_add_pattern_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coapmsg_len_align = (((((*(param)).coapmsg_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    verify_len_align = (((((*(param)).verify_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    len = (((((((((76 as u64)).wrapping_add(((coapmsg_len_align) as u64)))).wrapping_add((4 as u64)))).wrapping_add(((verify_len_align) as u64)))) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_coap_add_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((62 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71630916 as u32);
    (*(cmd)).vdev_id = (*(param)).vdev_id;
    (*(cmd)).pattern_id = (*(param)).pattern_id;
    (*(cmd)).timeout = (*(param)).cache_timeout;
    {
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((if ((((*(param)).dest_ip_v4_is_bc) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    qdf_mem_copy((((((&raw mut ((*(cmd)).match_udp_ip).ipv4_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(param)).dest_ip_v4)) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32));
    (*(cmd)).match_udp_port = (((*(param)).dest_udp_port) as u32);
    qdf_mem_copy((((((&raw mut ((*(cmd)).udp_local_ip).ipv4_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(param)).src_ip_v4)) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32));
    (*(cmd)).udp_local_port = (((*(param)).src_udp_port) as u32);
    (*(cmd)).verify_offset = (*(param)).verify_offset;
    (*(cmd)).verify_len = (*(param)).verify_len;
    (*(cmd)).coapmsg_len = (*(param)).coapmsg_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((72u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((verify_len_align) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(param)).verify) as *const core::ffi::c_void), (*(param)).verify_len);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((verify_len_align) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((coapmsg_len_align) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(param)).coapmsg) as *const core::ffi::c_void), (*(param)).coapmsg_len);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((coapmsg_len_align) as isize); buf_ptr = __nv; __nv };
    wmi_mtrace((((77842 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (*(cmd)).pattern_id);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((77842 as i32)) as u32), ((b"send_coap_add_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((104 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wow coap add pattern command %d\0".as_ptr()) as *const u8), ((b"send_coap_add_pattern_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 123
unsafe extern "C" fn send_coap_del_pattern_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut pattern_id: u32) -> u32 {
    let mut cmd: *mut WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: u32 = (((12u64)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev id %d pattern id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), pattern_id);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_coap_del_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((133 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71696392 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).pattern_id = pattern_id;
    wmi_mtrace((((77843 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (*(cmd)).pattern_id);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((77843 as i32)) as u32), ((b"send_coap_del_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((149 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wow coap del pattern command %d\0".as_ptr()) as *const u8), ((b"send_coap_del_pattern_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 168
unsafe extern "C" fn send_coap_add_keepalive_pattern_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut coap_offload_periodic_tx_param) -> u32 {
    let mut cmd: *mut WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut coapmsg_len_align: u32 = 0 as u32;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev id %d pattern id %d ip src 0x%x:%d dest 0x%x:%d bc %d timeout %d\0".as_ptr()) as *const u8), (*(param)).vdev_id, (*(param)).pattern_id, (*(param)).src_ip_v4, (((*(param)).src_udp_port) as i32), (*(param)).dest_ip_v4, (((*(param)).dest_udp_port) as i32), (((*(param)).dest_ip_v4_is_bc) as i32), (*(param)).timeout);
    if (((!(!((*(param)).coapmsg).is_null()))) || ((!(((*(param)).coapmsg_len) != 0)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid CoAP message\0".as_ptr()) as *const u8), ((b"send_coap_add_keepalive_pattern_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coapmsg_len_align = (((((*(param)).coapmsg_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    len = (((((68 as u64)).wrapping_add(((coapmsg_len_align) as u64)))) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_coap_add_keepalive_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((190 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71761980 as u32);
    (*(cmd)).vdev_id = (*(param)).vdev_id;
    (*(cmd)).pattern_id = (*(param)).pattern_id;
    {
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((if ((((*(param)).dest_ip_v4_is_bc) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    qdf_mem_copy((((((&raw mut ((*(cmd)).udp_remote_ip).ipv4_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(param)).dest_ip_v4)) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32));
    (*(cmd)).udp_remote_port = (((*(param)).dest_udp_port) as u32);
    qdf_mem_copy((((((&raw mut ((*(cmd)).udp_local_ip).ipv4_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(param)).src_ip_v4)) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32));
    (*(cmd)).udp_local_port = (((*(param)).src_udp_port) as u32);
    (*(cmd)).timeout = (*(param)).timeout;
    (*(cmd)).coapmsg_len = (*(param)).coapmsg_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((64u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((coapmsg_len_align) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(param)).coapmsg) as *const core::ffi::c_void), (*(param)).coapmsg_len);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((coapmsg_len_align) as isize); buf_ptr = __nv; __nv };
    wmi_mtrace((((77844 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (*(cmd)).pattern_id);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((77844 as i32)) as u32), ((b"send_coap_add_keepalive_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((227 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wow coap add keepalive pattern command %d\0".as_ptr()) as *const u8), ((b"send_coap_add_keepalive_pattern_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 247
unsafe extern "C" fn send_coap_del_keepalive_pattern_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut pattern_id: u32) -> u32 {
    let mut cmd: *mut WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (((12u64)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev id %d pattern id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), pattern_id);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_coap_del_keepalive_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((257 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71827464 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).pattern_id = pattern_id;
    wmi_mtrace((((77845 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (*(cmd)).pattern_id);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((77845 as i32)) as u32), ((b"send_coap_del_keepalive_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((274 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wow coap del keepalive pattern command %d\0".as_ptr()) as *const u8), ((b"send_coap_del_keepalive_pattern_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 294
unsafe extern "C" fn send_coap_cache_get_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut pattern_id: u32) -> u32 {
    let mut cmd: *mut WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: u32 = (((12u64)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev id %d pattern id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), pattern_id);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_coap_cache_get_cmd_tlv\0".as_ptr()) as *const u8), (((303 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71893000 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).pattern_id = pattern_id;
    wmi_mtrace((((77846 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (*(cmd)).pattern_id);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((77846 as i32)) as u32), ((b"send_coap_cache_get_cmd_tlv\0".as_ptr()) as *const u8), (((319 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wow coap get buf info command %d\0".as_ptr()) as *const u8), ((b"send_coap_cache_get_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 341
unsafe extern "C" fn coap_extract_buf_info_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut info: *mut coap_buf_info) -> u32 {
    let mut buf_info_ev: *mut WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param);
    let mut param_buf: *mut WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs = ((evt_buf) as *mut WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs);
    let mut tuple: *mut wmi_coap_tuple = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_coap_tuple);
    let mut payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_tuple: u32 = 0 as u32;
    let mut num_payload: u32 = 0 as u32;
    let mut buf_node: *mut coap_buf_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_node);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    buf_info_ev = (*(param_buf)).fixed_param;
    if (!(!(buf_info_ev).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"received null event data from target\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(buf_info_ev)).vdev_id) > ((((6 as i32)) as u32))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"received invalid vdev_id %d\0".as_ptr()) as *const u8), (*(buf_info_ev)).vdev_id);
        return (((4 as i32)) as u32);
    }
    (*(info)).vdev_id = (((*(buf_info_ev)).vdev_id) as u8);
    (*(info)).req_id = (*(buf_info_ev)).pattern_id;
    (*(info)).more_info = ((*(buf_info_ev)).more_tuples) != 0;
    num_tuple = (*(param_buf)).num_coap_tuple;
    num_payload = (*(param_buf)).num_payloads;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (num_tuple))) && (((((j) as u32)) < (num_payload))))) { break '__kf_loop_1; }
            tuple = (((((*(param_buf)).coap_tuple).wrapping_offset((i) as isize))) as *mut wmi_coap_tuple);
            if (!(((*(tuple)).payload_len) != 0)) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: idx %d: invalid payload len 0\0".as_ptr()) as *const u8), ((b"coap_extract_buf_info_tlv\0".as_ptr()) as *const u8), i);
                continue '__kf_loop_1;
            }
            payload = (((((*(param_buf)).payloads).wrapping_offset((j) as isize))) as *mut u8);
            { let __old = j; let __nv = __old.wrapping_add((((((((*(tuple)).payload_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))))) as i32)); j = __nv; __nv };
            if ((((j) as u32)) > (num_payload)) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: idx %d: payload len overflow, pos %d - total %d\0".as_ptr()) as *const u8), ((b"coap_extract_buf_info_tlv\0".as_ptr()) as *const u8), i, j, num_payload);
                return (((4 as i32)) as u32);
            }
            buf_node = ((__qdf_mem_malloc((40u64), ((b"coap_extract_buf_info_tlv\0".as_ptr()) as *const u8), (((385 as i32)) as u32))) as *mut coap_buf_node);
            if (!(!(buf_node).is_null())) {
                return (((2 as i32)) as u32);
            }
            (*(buf_node)).payload = ((__qdf_mem_malloc((((*(tuple)).payload_len) as u64), ((b"coap_extract_buf_info_tlv\0".as_ptr()) as *const u8), (((389 as i32)) as u32))) as *mut u8);
            if (!(!((*(buf_node)).payload).is_null())) {
                __qdf_mem_free(((buf_node) as *mut core::ffi::c_void));
                return (((2 as i32)) as u32);
            }
            (*(buf_node)).tsf = (*(tuple)).tsf;
            qdf_mem_copy((((((&raw mut (*(buf_node)).src_ip)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(tuple)).src_ip).ipv4_addr)) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
            (*(buf_node)).len = (*(tuple)).payload_len;
            qdf_mem_copy((((*(buf_node)).payload) as *mut core::ffi::c_void), ((payload) as *const core::ffi::c_void), (*(buf_node)).len);
            qdf_list_insert_back((((&raw mut (*(info)).info_list)) as *mut qdf_list_s), (((&raw mut (*(buf_node)).node)) as *mut list_head));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"idx %d: src ip 0x%x tsf 0x%llx payload len %d\0".as_ptr()) as *const u8), i, (*(buf_node)).src_ip, (*(buf_node)).tsf, (*(buf_node)).len);
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id %d req_id %d num_tuple %d payload len %d more info %d\0".as_ptr()) as *const u8), (((*(info)).vdev_id) as i32), (*(info)).req_id, num_tuple, num_payload, (((*(info)).more_info) as i32));
    return (0 as u32);
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_coap_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_coap_add_pattern_cmd = Some(send_coap_add_pattern_cmd_tlv);
    (*(ops)).send_coap_del_pattern_cmd = Some(send_coap_del_pattern_cmd_tlv);
    (*(ops)).send_coap_add_keepalive_pattern_cmd = Some(send_coap_add_keepalive_pattern_cmd_tlv);
    (*(ops)).send_coap_del_keepalive_pattern_cmd = Some(send_coap_del_keepalive_pattern_cmd_tlv);
    (*(ops)).send_coap_cache_get_cmd = Some(send_coap_cache_get_cmd_tlv);
    (*(ops)).extract_coap_buf_info = Some(coap_extract_buf_info_tlv);
}

