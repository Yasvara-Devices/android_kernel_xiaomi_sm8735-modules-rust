// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_nan_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_nan_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
#[inline(always)]
unsafe extern "C" fn wmi_nan_get_tlv_type(mut ptlv: *mut u8) -> u16 {
    return (((((((((*(ptlv))) as i32)) & ((255 as i32)))) | ((((((((*((ptlv).wrapping_offset(((1 as i32)) as isize)))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))) as u16);
}

// source line 45
#[inline(always)]
unsafe extern "C" fn wmi_nan_get_tlv_len(mut ptlv: *mut u8) -> u16 {
    return (((((((((*((ptlv).wrapping_offset(((2 as i32)) as isize)))) as i32)) & ((255 as i32)))) | ((((((((*((ptlv).wrapping_offset(((3 as i32)) as isize)))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))) as u16);
}

// source line 51
unsafe extern "C" fn extract_nan_event_rsp_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut evt_params: *mut nan_event_params, mut msg_buf: *mut *mut u8, mut nan_config: u32) -> u32 {
    let mut event: *mut WMI_NAN_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NAN_EVENTID_param_tlvs);
    let mut nan_rsp_event_hdr: *mut wmi_nan_event_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_nan_event_hdr);
    let mut nan_msg_hdr: *mut nan_msg_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_msg_header_t);
    let mut nan_evt_info: *mut wmi_nan_event_info_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_nan_event_info_PROTOTYPE);
    let mut ptlv: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nan_evt_msg: *mut tNanEventIndMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tNanEventIndMsg);
    let mut tlv_type: u16 = 0 as u16;
    let mut tlv_len: u16 = 0 as u16;
    let mut capabilities_rsp_msg: *mut tNanCapabilitiesRspMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tNanCapabilitiesRspMsg);
    let mut capabilities_rsp: *mut tNanCapabilitiesRspParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tNanCapabilitiesRspParams);
    event = ((evt_buf) as *mut WMI_NAN_EVENTID_param_tlvs);
    nan_rsp_event_hdr = (*(event)).fixed_param;
    if (((*(nan_rsp_event_hdr)).data_len) > ((*(event)).num_data)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Provided NAN event length(%d) exceeding actual length(%d)!\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8), (*(nan_rsp_event_hdr)).data_len, (*(event)).num_data);
        return (((4 as i32)) as u32);
    }
    (*(evt_params)).buf_len = (*(nan_rsp_event_hdr)).data_len;
    (*(msg_buf)) = (*(event)).data;
    if (((((((*(nan_rsp_event_hdr)).data_len) as u64)) < ((8u64)))) || ((((((*(nan_rsp_event_hdr)).data_len) as u64)) > ((1532 as u64))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NAN event data length(%d)!\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8), (*(nan_rsp_event_hdr)).data_len);
        return (((4 as i32)) as u32);
    }
    if (!(!((*(event)).data).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: event data is null\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    nan_msg_hdr = (((*(event)).data) as *mut nan_msg_header_t);
    match ((((nan_msg_header_t::__bf_get_msg_id(((nan_msg_hdr) as *const nan_msg_header_t))) as i32)) as i128) {
        23 => '__kf_sw_1: {
            nan_evt_info = (*(event)).event_info;
            if (!(!(nan_evt_info).is_null())) {
                if (((!(wmi_service_enabled(wmi_handle, (((165 as i32)) as u32))))) && ((!(wmi_service_enabled(wmi_handle, (((169 as i32)) as u32)))))) {
                    (*(evt_params)).evt_type = (((3 as i32)) as u32);
                    break '__kf_sw_1;
                } else {
                    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail: NAN enable rsp event info Null\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
            }
            (*(evt_params)).evt_type = (((1 as i32)) as u32);
            (*(evt_params)).mac_id = (((*(nan_evt_info)).mac_id) as u8);
            (*(evt_params)).is_nan_enable_success = ((((wmi_nan_event_info_PROTOTYPE::__bf_get_status(((nan_evt_info) as *const wmi_nan_event_info_PROTOTYPE))) as i32)) == ((0 as i32)));
            (*(evt_params)).vdev_id = (((*(nan_evt_info)).vdev_id) as u8);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            (*(evt_params)).evt_type = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(evt_params)).evt_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (*(evt_params)).evt_type = (0 as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(evt_params)).evt_type = (((4 as i32)) as u32);
            nan_evt_msg = (((*(event)).data) as *mut tNanEventIndMsg);
            ptlv = (((nan_evt_msg) as *mut u8)).wrapping_offset(((8u64)) as isize);
            if (!(!(ptlv).is_null())) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DE event TLV is null\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            tlv_type = wmi_nan_get_tlv_type(ptlv);
            tlv_len = wmi_nan_get_tlv_len(ptlv);
            if ((((tlv_len) as i32)) < ((6 as i32))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TLV len %d is less than MAC addr size\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8), ((tlv_len) as i32));
                return (((4 as i32)) as u32);
            }
            if (((((*(evt_params)).buf_len) as u64)) < ((((12 as u64)).wrapping_add(((tlv_len) as u64))))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf len %d is invalid\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8), (*(evt_params)).buf_len);
                return (((4 as i32)) as u32);
            }
            match ((((tlv_type) as i32)) as i128) {
                12288 => '__kf_sw_2: {
                    { let __old = ptlv; let __nv = __old.wrapping_offset(((4 as u64)) as isize); ptlv = __nv; __nv };
                    qdf_mem_copy((((((&raw mut ((*(evt_params)).nan_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((ptlv) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    __qdf_trace_noop((((49 as i32)) as u32), ((b"not parsed tlv_type %d\0".as_ptr()) as *const u8), ((tlv_type) as i32));
                    (*(evt_params)).evt_type = (((3 as i32)) as u32);
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            (*(evt_params)).evt_type = (((3 as i32)) as u32);
            capabilities_rsp_msg = (((*(event)).data) as *mut tNanCapabilitiesRspMsg);
            capabilities_rsp = (((&raw mut (*(capabilities_rsp_msg)).capabilitiesRspParams)) as *mut tNanCapabilitiesRspParams);
            __qdf_trace_noop((((49 as i32)) as u32), ((b"NAN pairing support: %d\0".as_ptr()) as *const u8), nan_config);
            if (!((((nan_config) & ((((1 as i32)) as u32)))) != 0)) {
                tNanCapabilitiesRspParams::__bf_set_nanPairingSupported(((capabilities_rsp) as *mut tNanCapabilitiesRspParams), (0 as u32));
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN pairing support disabled\0".as_ptr()) as *const u8), ((b"extract_nan_event_rsp_tlv\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(evt_params)).evt_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"msg_id %d, evt_type %d\0".as_ptr()) as *const u8), ((nan_msg_header_t::__bf_get_msg_id(((nan_msg_hdr) as *const nan_msg_header_t))) as i32), (*(evt_params)).evt_type);
    return (0 as u32);
}

// source line 207
unsafe extern "C" fn send_nan_disable_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut nan_msg: *mut nan_disable_req) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut cmd: *mut wmi_nan_cmd_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_nan_cmd_param);
    let mut cfg: *mut wmi_nan_host_config_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_nan_host_config_param_PROTOTYPE);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = (((28 as u64)) as u16);
    let mut nan_data_len: u16 = 0 as u16;
    let mut nan_data_len_aligned: u16 = (0 as u16);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(nan_msg).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan req is not valid\0".as_ptr()) as *const u8), ((b"send_nan_disable_req_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    nan_data_len = ((*(nan_msg)).params).request_data_len;
    if (nan_data_len) != 0 {
        nan_data_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = ((((nan_data_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
        if ((((nan_data_len_aligned) as i32)) < (((nan_data_len) as i32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Int overflow while rounding up data_len\0".as_ptr()) as *const u8), ((b"send_nan_disable_req_cmd_tlv\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if ((((nan_data_len_aligned) as u64)) > ((1532 as u64))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_data_len exceeding wmi_max_msg_size\0".as_ptr()) as *const u8), ((b"send_nan_disable_req_cmd_tlv\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        { let __old = len; let __nv = __old.wrapping_add(((((nan_data_len_aligned) as i32)) as u16)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_nan_disable_req_cmd_tlv\0".as_ptr()) as *const u8), (((268 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_nan_cmd_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (16842756 as u32);
    (*(cmd)).data_len = ((nan_data_len) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"nan data len value is %u\0".as_ptr()) as *const u8), ((nan_data_len) as i32));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((((nan_data_len_aligned) as i32)) & ((65535 as i32)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if (nan_data_len) != 0 {
        qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut ((*(nan_msg)).params).request_data)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).data_len);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset((((nan_data_len_aligned) as i32)) as isize); buf_ptr = __nv; __nv };
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179660 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    cfg = ((buf_ptr) as *mut wmi_nan_host_config_param_PROTOTYPE);
    (*((((&raw mut (*(cfg)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (49348616 as u32);
    wmi_nan_host_config_param_PROTOTYPE::__bf_set_nan_2g_disc_disable(((cfg) as *mut wmi_nan_host_config_param_PROTOTYPE), (((*(nan_msg)).disable_2g_discovery) as u32));
    wmi_nan_host_config_param_PROTOTYPE::__bf_set_nan_5g_disc_disable(((cfg) as *mut wmi_nan_host_config_param_PROTOTYPE), (((*(nan_msg)).disable_5g_discovery) as u32));
    wmi_mtrace((((163841 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((163841 as i32)) as u32), ((b"send_nan_disable_req_cmd_tlv\0".as_ptr()) as *const u8), (((304 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set param command ret = %d\0".as_ptr()) as *const u8), ((b"send_nan_disable_req_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 320
unsafe extern "C" fn send_nan_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut nan_msg: *mut nan_msg_params) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut cmd: *mut wmi_nan_cmd_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_nan_cmd_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cfg: *mut wmi_nan_host_config_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_nan_host_config_param_PROTOTYPE);
    let mut len: u16 = (((28 as u64)) as u16);
    let mut nan_data_len: u16 = 0 as u16;
    let mut nan_data_len_aligned: u16 = 0 as u16;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(nan_msg).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan req is not valid\0".as_ptr()) as *const u8), ((b"send_nan_req_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    nan_data_len = (*(nan_msg)).request_data_len;
    nan_data_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(nan_msg)).request_data_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    if ((((nan_data_len_aligned) as i32)) < ((((*(nan_msg)).request_data_len) as i32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: integer overflow while rounding up data_len\0".as_ptr()) as *const u8), ((b"send_nan_req_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((nan_data_len_aligned) as u64)) > ((1532 as u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_max_msg_size overflow for given datalen\0".as_ptr()) as *const u8), ((b"send_nan_req_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    { let __old = len; let __nv = __old.wrapping_add(((((nan_data_len_aligned) as i32)) as u16)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_nan_req_cmd_tlv\0".as_ptr()) as *const u8), (((360 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_nan_cmd_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (16842756 as u32);
    (*(cmd)).data_len = (((*(nan_msg)).request_data_len) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((((nan_data_len_aligned) as i32)) & ((65535 as i32)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(nan_msg)).request_data)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).data_len);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((((nan_data_len_aligned) as i32)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179660 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    cfg = ((buf_ptr) as *mut wmi_nan_host_config_param_PROTOTYPE);
    (*((((&raw mut (*(cfg)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (49348616 as u32);
    {
        { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((!((!(((((*(nan_msg)).rtt_cap) & ((256 as u32)))) != 0))))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!(((((*(nan_msg)).rtt_cap) & ((512 as u32)))) != 0))))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(nan_msg)).disable_6g_nan) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    wmi_mtrace((((163841 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((163841 as i32)) as u32), ((b"send_nan_req_cmd_tlv\0".as_ptr()) as *const u8), (((392 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send NAN req command ret = %d\0".as_ptr()) as *const u8), ((b"send_nan_req_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 409
unsafe extern "C" fn send_terminate_all_ndps_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32) -> u32 {
    let mut cmd: *mut wmi_ndp_cmd_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_cmd_param_PROTOTYPE);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    len = (((12u64)) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_terminate_all_ndps_cmd_tlv\0".as_ptr()) as *const u8), (((420 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_ndp_cmd_param_PROTOTYPE);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (50266120 as u32);
    (*(cmd)).vdev_id = vdev_id;
    wmi_ndp_cmd_param_PROTOTYPE::__bf_set_ndp_disable(((cmd) as *mut wmi_ndp_cmd_param_PROTOTYPE), (((1 as i32)) as u32));
    wmi_mtrace((((229381 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((229381 as i32)) as u32), ((b"send_terminate_all_ndps_cmd_tlv\0".as_ptr()) as *const u8), (((433 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send NDP Terminate cmd: %d\0".as_ptr()) as *const u8), ((b"send_terminate_all_ndps_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(wmi_buf);
    }
    return status;
}

// source line 442
unsafe extern "C" fn nan_ndp_initiator_req_tlv(mut wmi_handle: *mut wmi_unified, mut ndp_req: *mut nan_datapath_initiator_req) -> u32 {
    let mut len: u16 = 0 as u16;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tlv_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    let mut ch_tlv: *mut wmi_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_channel);
    let mut cmd: *mut wmi_ndp_initiator_req_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_initiator_req_fixed_param_PROTOTYPE);
    let mut passphrase_len: u32 = 0 as u32;
    let mut service_name_len: u32 = 0 as u32;
    let mut ndp_cfg_len: u32 = 0 as u32;
    let mut ndp_app_info_len: u32 = 0 as u32;
    let mut pmk_len: u32 = 0 as u32;
    let mut tcp_ip_param: *mut wmi_ndp_transport_ip_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_transport_ip_param);
    ndp_cfg_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(ndp_req)).ndp_config).ndp_cfg_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    ndp_app_info_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(ndp_req)).ndp_info).ndp_app_info_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    pmk_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(ndp_req)).pmk).pmk_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    passphrase_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(ndp_req)).passphrase).passphrase_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    service_name_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(ndp_req)).service_name).service_name_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    len = (((((((((((((108 as u64)).wrapping_add(((ndp_cfg_len) as u64)))).wrapping_add(((ndp_app_info_len) as u64)))).wrapping_add(((pmk_len) as u64)))).wrapping_add(((passphrase_len) as u64)))).wrapping_add(((service_name_len) as u64)))) as u16);
    if (*(ndp_req)).is_ipv6_addr_present {
        { let __old = len; let __nv = __old.wrapping_add((((40u64)) as u16)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"nan_ndp_initiator_req_tlv\0".as_ptr()) as *const u8), (((473 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_ndp_initiator_req_fixed_param_PROTOTYPE);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (32964664 as u32);
    (*(cmd)).vdev_id = ((wlan_vdev_get_id((*(ndp_req)).vdev)) as u32);
    (*(cmd)).transaction_id = (*(ndp_req)).transaction_id;
    (*(cmd)).service_instance_id = (*(ndp_req)).service_instance_id;
    {
        (*((((&raw mut (*(cmd)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(ndp_req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(ndp_req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ndp_req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ndp_req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(ndp_req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(ndp_req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).ndp_cfg_len = ((*(ndp_req)).ndp_config).ndp_cfg_len;
    (*(cmd)).ndp_app_info_len = ((*(ndp_req)).ndp_info).ndp_app_info_len;
    (*(cmd)).ndp_channel_cfg = (*(ndp_req)).channel_cfg;
    (*(cmd)).nan_pmk_len = ((*(ndp_req)).pmk).pmk_len;
    (*(cmd)).nan_csid = (*(ndp_req)).ncs_sk_type;
    (*(cmd)).nan_passphrase_len = ((*(ndp_req)).passphrase).passphrase_len;
    (*(cmd)).nan_servicename_len = ((*(ndp_req)).service_name).service_name_len;
    (*(cmd)).nan_csid_cap = ((*(ndp_req)).ndp_add_params).csid_cap;
    (*(cmd)).nan_gtk_required = ((*(ndp_req)).ndp_add_params).gtk;
    ch_tlv = ((((((cmd).wrapping_offset(((1 as i32)) as isize))) as *mut wmi_ndp_initiator_req_fixed_param_PROTOTYPE)) as *mut wmi_channel);
    (*(((ch_tlv) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (5242904 as u32);
    (*(ch_tlv)).mhz = (*(ndp_req)).channel;
    tlv_ptr = ((((((ch_tlv).wrapping_offset(((1 as i32)) as isize))) as *mut wmi_channel)) as *mut u8);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((ndp_cfg_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ndp_req)).ndp_config).ndp_cfg)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).ndp_cfg_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((ndp_cfg_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((ndp_app_info_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ndp_req)).ndp_info).ndp_app_info)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).ndp_app_info_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((ndp_app_info_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((pmk_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ndp_req)).pmk).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).nan_pmk_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((pmk_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((passphrase_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ndp_req)).passphrase).passphrase)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).nan_passphrase_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((passphrase_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((service_name_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ndp_req)).service_name).service_name)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).nan_servicename_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((service_name_len) as isize);
    if (*(ndp_req)).is_ipv6_addr_present {
        tcp_ip_param = ((tlv_ptr) as *mut wmi_ndp_transport_ip_param);
        (*(((tcp_ip_param) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (49152036 as u32);
        (*(tcp_ip_param)).ipv6_addr_present = (((1 as i32)) as u32);
        qdf_mem_copy((((((&raw mut (*(tcp_ip_param)).ipv6_intf_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ndp_req)).ipv6_addr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"IPv6 addr present: %d, addr: %pI6\0".as_ptr()) as *const u8), (((*(ndp_req)).is_ipv6_addr_present) as i32), (((&raw mut (*(ndp_req)).ipv6_addr)) as *mut u8));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id = %d, transaction_id: %d, service_instance_id: %d, ch: %d, ch_cfg: %d, csid: %d peer mac addr: mac_addr31to0: 0x%x, mac_addr47to32: 0x%x\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).transaction_id, (*(cmd)).service_instance_id, (*(ch_tlv)).mhz, (*(cmd)).ndp_channel_cfg, (*(cmd)).nan_csid, ((*(cmd)).peer_discovery_mac_addr).mac_addr31to0, ((*(cmd)).peer_discovery_mac_addr).mac_addr47to32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ndp_config len: %d ndp_app_info len: %d pmk len: %d pass phrase len: %d service name len: %d\0".as_ptr()) as *const u8), (*(cmd)).ndp_cfg_len, (*(cmd)).ndp_app_info_len, (*(cmd)).nan_pmk_len, (*(cmd)).nan_passphrase_len, (*(cmd)).nan_servicename_len);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ndp_csid_cap %d, ndp_gtk_required %d\0".as_ptr()) as *const u8), (*(cmd)).nan_csid_cap, (*(cmd)).nan_gtk_required);
    wmi_mtrace((((229378 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((229378 as i32)) as u32), ((b"nan_ndp_initiator_req_tlv\0".as_ptr()) as *const u8), (((559 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_NDP_INITIATOR_REQ_CMDID failed, ret: %d\0".as_ptr()) as *const u8), ((b"nan_ndp_initiator_req_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 568
unsafe extern "C" fn nan_ndp_responder_req_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut nan_datapath_responder_req) -> u32 {
    let mut len: u16 = 0 as u16;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tlv_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_ndp_responder_req_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_responder_req_fixed_param_PROTOTYPE);
    let mut tcp_ip_param: *mut wmi_ndp_transport_ip_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_transport_ip_param);
    let mut passphrase_len: u32 = 0 as u32;
    let mut service_name_len: u32 = 0 as u32;
    let mut vdev_id: u32 = (0 as u32);
    let mut ndp_cfg_len: u32 = 0 as u32;
    let mut ndp_app_info_len: u32 = 0 as u32;
    let mut pmk_len: u32 = 0 as u32;
    vdev_id = ((wlan_vdev_get_id((*(req)).vdev)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d, transaction_id: %d, ndp_rsp %d, ndp_instance_id: %d, ndp_app_info_len: %d\0".as_ptr()) as *const u8), vdev_id, (*(req)).transaction_id, (*(req)).ndp_rsp, (*(req)).ndp_instance_id, ((*(req)).ndp_info).ndp_app_info_len);
    ndp_cfg_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(req)).ndp_config).ndp_cfg_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    ndp_app_info_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(req)).ndp_info).ndp_app_info_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    pmk_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(req)).pmk).pmk_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    passphrase_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(req)).passphrase).passphrase_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    service_name_len = { let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(req)).service_name).service_name_len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) };
    len = (((((((((((((72 as u64)).wrapping_add(((ndp_cfg_len) as u64)))).wrapping_add(((ndp_app_info_len) as u64)))).wrapping_add(((pmk_len) as u64)))).wrapping_add(((passphrase_len) as u64)))).wrapping_add(((service_name_len) as u64)))) as u16);
    if ((((((((*(req)).is_ipv6_addr_present) as i32)) != 0) || (((((*(req)).is_port_present) as i32)) != 0))) || (((((*(req)).is_protocol_present) as i32)) != 0)) {
        { let __old = len; let __nv = __old.wrapping_add((((40u64)) as u16)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"nan_ndp_responder_req_tlv\0".as_ptr()) as *const u8), (((606 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_ndp_responder_req_fixed_param_PROTOTYPE);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (33030192 as u32);
    (*(cmd)).vdev_id = vdev_id;
    (*(cmd)).transaction_id = (*(req)).transaction_id;
    (*(cmd)).ndp_instance_id = (*(req)).ndp_instance_id;
    (*(cmd)).rsp_code = (*(req)).ndp_rsp;
    (*(cmd)).ndp_cfg_len = ((*(req)).ndp_config).ndp_cfg_len;
    (*(cmd)).ndp_app_info_len = ((*(req)).ndp_info).ndp_app_info_len;
    (*(cmd)).nan_pmk_len = ((*(req)).pmk).pmk_len;
    (*(cmd)).nan_csid = (*(req)).ncs_sk_type;
    (*(cmd)).nan_passphrase_len = ((*(req)).passphrase).passphrase_len;
    (*(cmd)).nan_servicename_len = ((*(req)).service_name).service_name_len;
    (*(cmd)).nan_csid_cap = ((*(req)).ndp_add_params).csid_cap;
    (*(cmd)).nan_gtk_required = ((*(req)).ndp_add_params).gtk;
    tlv_ptr = ((((((cmd).wrapping_offset(((1 as i32)) as isize))) as *mut wmi_ndp_responder_req_fixed_param_PROTOTYPE)) as *mut u8);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((ndp_cfg_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).ndp_config).ndp_cfg)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).ndp_cfg_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((ndp_cfg_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((ndp_app_info_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).ndp_info).ndp_app_info)) as *mut u8)) as *const core::ffi::c_void), ((*(req)).ndp_info).ndp_app_info_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((ndp_app_info_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((pmk_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).pmk).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).nan_pmk_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((pmk_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((passphrase_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).passphrase).passphrase)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).nan_passphrase_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((passphrase_len) as isize);
    (*(((tlv_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((service_name_len) & ((((65535 as i32)) as u32)))));
    qdf_mem_copy(((((((tlv_ptr).wrapping_offset(((4 as u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).service_name).service_name)) as *mut u8)) as *const core::ffi::c_void), (*(cmd)).nan_servicename_len);
    tlv_ptr = ((tlv_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset((service_name_len) as isize);
    if ((((((((*(req)).is_ipv6_addr_present) as i32)) != 0) || (((((*(req)).is_port_present) as i32)) != 0))) || (((((*(req)).is_protocol_present) as i32)) != 0)) {
        tcp_ip_param = ((tlv_ptr) as *mut wmi_ndp_transport_ip_param);
        (*(((tcp_ip_param) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (49152036 as u32);
        (*(tcp_ip_param)).ipv6_addr_present = (((*(req)).is_ipv6_addr_present) as u32);
        qdf_mem_copy((((((&raw mut (*(tcp_ip_param)).ipv6_intf_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).ipv6_addr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        (*(tcp_ip_param)).trans_port_present = (((*(req)).is_port_present) as u32);
        (*(tcp_ip_param)).transport_port = (((*(req)).port) as u32);
        (*(tcp_ip_param)).trans_proto_present = (((*(req)).is_protocol_present) as u32);
        (*(tcp_ip_param)).transport_protocol = (((*(req)).protocol) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ndp_config len: %d ndp_app_info len: %d pmk len: %d pass phrase len: %d service name len: %d\0".as_ptr()) as *const u8), ((*(req)).ndp_config).ndp_cfg_len, ((*(req)).ndp_info).ndp_app_info_len, (*(cmd)).nan_pmk_len, (*(cmd)).nan_passphrase_len, (*(cmd)).nan_servicename_len);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ndp_csid_cap %d, ndp_gtk_required %d\0".as_ptr()) as *const u8), (*(cmd)).nan_csid_cap, (*(cmd)).nan_gtk_required);
    wmi_mtrace((((229379 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((229379 as i32)) as u32), ((b"nan_ndp_responder_req_tlv\0".as_ptr()) as *const u8), (((686 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_NDP_RESPONDER_REQ_CMDID failed, ret: %d\0".as_ptr()) as *const u8), ((b"nan_ndp_responder_req_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 694
unsafe extern "C" fn nan_ndp_end_req_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut nan_datapath_end_req) -> u32 {
    let mut len: u16 = 0 as u16;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut ndp_end_req_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ndp_end_req_lst: *mut wmi_ndp_end_req_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_end_req_PROTOTYPE);
    let mut cmd: *mut wmi_ndp_end_req_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_end_req_fixed_param_PROTOTYPE);
    ndp_end_req_len = (((((16u64)).wrapping_mul((((*(req)).num_ndp_instances) as u64)))) as u32);
    len = (((((((8u64)).wrapping_add(((ndp_end_req_len) as u64)))).wrapping_add((4 as u64)))) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"nan_ndp_end_req_tlv\0".as_ptr()) as *const u8), (((708 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_ndp_end_req_fixed_param_PROTOTYPE);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (33095684 as u32);
    (*(cmd)).transaction_id = (*(req)).transaction_id;
    (*(((((((((cmd).wrapping_offset(((1 as i32)) as isize))) as *mut wmi_ndp_end_req_fixed_param_PROTOTYPE)) as *mut u8)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1179648 as i32)) as u32)) | (((ndp_end_req_len) & ((((65535 as i32)) as u32)))));
    ndp_end_req_lst = (((((((((cmd).wrapping_offset(((1 as i32)) as isize))) as *mut wmi_ndp_end_req_fixed_param_PROTOTYPE)) as *mut u8)).wrapping_offset(((4 as u64)) as isize)) as *mut wmi_ndp_end_req_PROTOTYPE);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(req)).num_ndp_instances))) { break '__kf_loop_1; }
            (*(((((((ndp_end_req_lst).wrapping_offset((i) as isize))) as *mut wmi_ndp_end_req_PROTOTYPE)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1245196 as u64)) as u32);
            ((*(ndp_end_req_lst).wrapping_offset((i) as isize))).ndp_instance_id = (*((((&raw mut (*(req)).ndp_ids)) as *mut u32)).wrapping_offset((i) as isize));
            if !((*(req)).vdev).is_null() {
                ((*(ndp_end_req_lst).wrapping_offset((i) as isize))).vdev_id = ((wlan_vdev_get_id((*(req)).vdev)) as u32);
                ((*(ndp_end_req_lst).wrapping_offset((i) as isize))).vdev_id_valid = (((1 as i32)) as u32);
            }
        }
    }
    wmi_mtrace((((229380 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((229380 as i32)) as u32), ((b"nan_ndp_end_req_tlv\0".as_ptr()) as *const u8), (((746 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_NDP_END_REQ_CMDID failed, ret: %d\0".as_ptr()) as *const u8), ((b"nan_ndp_end_req_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 756
unsafe extern "C" fn extract_ndp_host_event_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut evt: *mut nan_datapath_host_event) -> u32 {
    let mut event: *mut WMI_NDP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NDP_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_ndp_event_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_event_param_PROTOTYPE);
    event = ((data) as *mut WMI_NDP_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    (*(evt)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((*(fixed_params)).vdev_id) as u8), (((20 as i32)) as u32));
    if (!(!((*(evt)).vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"extract_ndp_host_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(evt)).ndp_termination_in_progress = ((if (((wmi_ndp_event_param_PROTOTYPE::__bf_get_ndp_termination_in_progress(((fixed_params) as *const wmi_ndp_event_param_PROTOTYPE))) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return (0 as u32);
}

// source line 780
unsafe extern "C" fn extract_ndp_initiator_rsp_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_initiator_rsp) -> u32 {
    let mut event: *mut WMI_NDP_INITIATOR_RSP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NDP_INITIATOR_RSP_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_ndp_initiator_rsp_event_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_initiator_rsp_event_fixed_param_PROTOTYPE);
    event = ((data) as *mut WMI_NDP_INITIATOR_RSP_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    (*(rsp)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((*(fixed_params)).vdev_id) as u8), (((20 as i32)) as u32));
    if (!(!((*(rsp)).vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"extract_ndp_initiator_rsp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(rsp)).transaction_id = (*(fixed_params)).transaction_id;
    (*(rsp)).ndp_instance_id = (*(fixed_params)).ndp_instance_id;
    (*(rsp)).status = (*(fixed_params)).rsp_status;
    (*(rsp)).reason = (*(fixed_params)).reason_code;
    return (0 as u32);
}

// source line 808
unsafe extern "C" fn extract_nan_msg_tlv(mut data: *mut u8, mut msg: *mut nan_dump_msg) -> u32 {
    let mut event: *mut WMI_NAN_DMESG_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NAN_DMESG_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_nan_dmesg_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_nan_dmesg_event_fixed_param);
    event = ((data) as *mut WMI_NAN_DMESG_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    if (((((!(((*(fixed_params)).msg_len) != 0))) || ((((*(fixed_params)).msg_len) > ((((400 as i32)) as u32)))))) || ((((*(fixed_params)).msg_len) > ((*(event)).num_msg)))) {
        return (((16 as i32)) as u32);
    }
    (*(msg)).data_len = (*(fixed_params)).msg_len;
    (*(msg)).msg = (*(event)).msg;
    (*((*(msg)).msg).wrapping_offset(((((*(fixed_params)).msg_len).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (0 as u8);
    return (0 as u32);
}

// source line 829
unsafe extern "C" fn extract_ndp_ind_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_indication_event) -> u32 {
    let mut event: *mut WMI_NDP_INDICATION_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NDP_INDICATION_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_ndp_indication_event_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_indication_event_fixed_param_PROTOTYPE);
    let mut total_array_len: u64 = 0 as u64;
    event = ((data) as *mut WMI_NDP_INDICATION_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    if (((*(fixed_params)).ndp_cfg_len) > ((*(event)).num_ndp_cfg)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW message ndp cfg length %d larger than TLV hdr %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_cfg_len, (*(event)).num_ndp_cfg);
        return (((4 as i32)) as u32);
    }
    if (((*(fixed_params)).ndp_app_info_len) > ((*(event)).num_ndp_app_info)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW message ndp app info length %d more than TLV hdr %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_app_info_len, (*(event)).num_ndp_app_info);
        return (((4 as i32)) as u32);
    }
    if (((*(fixed_params)).nan_scid_len) > ((*(event)).num_ndp_scid)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW msg ndp scid info len %d more than TLV hdr %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).nan_scid_len, (*(event)).num_ndp_scid);
        return (((4 as i32)) as u32);
    }
    if (((*(fixed_params)).service_id_len) > ((*(event)).num_service_id)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW msg service id len %d more than TLV hdr %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).service_id_len, (*(event)).num_service_id);
        return (((4 as i32)) as u32);
    }
    if (((((*(fixed_params)).ndp_cfg_len) as u64)) > ((1460 as u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: ndp_cfg_len %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_cfg_len);
        return (((4 as i32)) as u32);
    }
    total_array_len = (((((*(fixed_params)).ndp_cfg_len) as u64)).wrapping_add((76u64)));
    if (((((*(fixed_params)).ndp_app_info_len) as u64)) > ((((((1536 as i32)) as u64)).wrapping_sub(total_array_len)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: ndp_cfg_len %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_app_info_len);
        return (((4 as i32)) as u32);
    }
    { let __old = total_array_len; let __nv = __old.wrapping_add((((*(fixed_params)).ndp_app_info_len) as u64)); total_array_len = __nv; __nv };
    if (((((*(fixed_params)).nan_scid_len) as u64)) > ((((((1536 as i32)) as u64)).wrapping_sub(total_array_len)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: ndp_cfg_len %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).nan_scid_len);
        return (((4 as i32)) as u32);
    }
    { let __old = total_array_len; let __nv = __old.wrapping_add((((*(fixed_params)).nan_scid_len) as u64)); total_array_len = __nv; __nv };
    if (((((*(fixed_params)).service_id_len) as u64)) > ((((((1536 as i32)) as u64)).wrapping_sub(total_array_len)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: service_cfg_len %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).service_id_len);
        return (((4 as i32)) as u32);
    }
    (*(rsp)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((*(fixed_params)).vdev_id) as u8), (((20 as i32)) as u32));
    if (!(!((*(rsp)).vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(rsp)).service_instance_id = (*(fixed_params)).service_instance_id;
    (*(rsp)).ndp_instance_id = (*(fixed_params)).ndp_instance_id;
    (*(rsp)).role = (*(fixed_params)).self_ndp_role;
    (*(rsp)).policy = (*(fixed_params)).accept_policy;
    ((*(rsp)).ndp_add_params).csid_cap = (*(fixed_params)).nan_csid_cap;
    ((*(rsp)).ndp_add_params).gtk = (*(fixed_params)).nan_gtk_required;
    {
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    {
        (*((((&raw mut ((*(rsp)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_discovery_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"WMI_NDP_INDICATION_EVENTID(0x%X) received. vdev %d service_instance %d, ndp_instance %d, role %d, policy %d csid: %d, scid_len: %d, peer_addr: %pM, peer_disc_addr: %pM ndp_cfg - %d bytes ndp_app_info - %d bytes ndp_csid_caps %d, ndp_gtk_required %d\0".as_ptr()) as *const u8), (229381 as i32), (*(fixed_params)).vdev_id, (*(fixed_params)).service_instance_id, (*(fixed_params)).ndp_instance_id, (*(fixed_params)).self_ndp_role, (*(fixed_params)).accept_policy, (*(fixed_params)).nan_csid, (*(fixed_params)).nan_scid_len, (((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8), (((&raw mut ((*(rsp)).peer_discovery_mac_addr).bytes)) as *mut u8), (*(fixed_params)).ndp_cfg_len, (*(fixed_params)).ndp_app_info_len, ((*(rsp)).ndp_add_params).csid_cap, ((*(rsp)).ndp_add_params).gtk);
    (*(rsp)).ncs_sk_type = (*(fixed_params)).nan_csid;
    if !((*(event)).ndp_cfg).is_null() {
        ((*(rsp)).ndp_config).ndp_cfg_len = (*(fixed_params)).ndp_cfg_len;
        if ((((*(rsp)).ndp_config).ndp_cfg_len) > ((((255 as i32)) as u32))) {
            ((*(rsp)).ndp_config).ndp_cfg_len = (((255 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut ((*(rsp)).ndp_config).ndp_cfg)) as *mut u8)) as *mut core::ffi::c_void), (((*(event)).ndp_cfg) as *const core::ffi::c_void), ((*(rsp)).ndp_config).ndp_cfg_len);
    }
    if !((*(event)).ndp_app_info).is_null() {
        ((*(rsp)).ndp_info).ndp_app_info_len = (*(fixed_params)).ndp_app_info_len;
        if ((((*(rsp)).ndp_info).ndp_app_info_len) > ((((255 as i32)) as u32))) {
            ((*(rsp)).ndp_info).ndp_app_info_len = (((255 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut ((*(rsp)).ndp_info).ndp_app_info)) as *mut u8)) as *mut core::ffi::c_void), (((*(event)).ndp_app_info) as *const core::ffi::c_void), ((*(rsp)).ndp_info).ndp_app_info_len);
    }
    if !((*(event)).ndp_scid).is_null() {
        ((*(rsp)).scid).scid_len = (*(fixed_params)).nan_scid_len;
        if ((((*(rsp)).scid).scid_len) > ((((256 as i32)) as u32))) {
            ((*(rsp)).scid).scid_len = (((256 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut ((*(rsp)).scid).scid)) as *mut u8)) as *mut core::ffi::c_void), (((*(event)).ndp_scid) as *const core::ffi::c_void), ((*(rsp)).scid).scid_len);
    }
    if ((!((*(event)).ndp_transport_ip_param).is_null()) && (((*(event)).num_ndp_transport_ip_param) != 0)) {
        if ((*((*(event)).ndp_transport_ip_param)).ipv6_addr_present) != 0 {
            (*(rsp)).is_ipv6_addr_present = ((1 as i32)) != 0;
            qdf_mem_copy((((((&raw mut (*(rsp)).ipv6_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*(event)).ndp_transport_ip_param)).ipv6_intf_addr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"IPv6 addr present: %d, addr: %pI6\0".as_ptr()) as *const u8), (((*(rsp)).is_ipv6_addr_present) as i32), (((&raw mut (*(rsp)).ipv6_addr)) as *mut u8));
    (*(rsp)).is_service_id_present = ((0 as i32)) != 0;
    if ((((*(fixed_params)).service_id_len) != 0) && (!((*(event)).service_id).is_null())) {
        if (((*(fixed_params)).service_id_len) < ((((6 as i32)) as u32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid service id length %d\0".as_ptr()) as *const u8), ((b"extract_ndp_ind_tlv\0".as_ptr()) as *const u8), (*(event)).num_service_id);
            return (((4 as i32)) as u32);
        }
        (*(rsp)).is_service_id_present = ((1 as i32)) != 0;
        qdf_mem_copy((((((&raw mut (*(rsp)).service_id)) as *mut u8)) as *mut core::ffi::c_void), (((*(event)).service_id) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 985
unsafe extern "C" fn extract_ndp_confirm_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_confirm_event) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut ch_mode: u32 = 0 as u32;
    let mut event: *mut WMI_NDP_CONFIRM_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NDP_CONFIRM_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_ndp_confirm_event_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_confirm_event_fixed_param_PROTOTYPE);
    let mut total_array_len: u64 = 0 as u64;
    let mut ndi_dbs: bool = wmi_service_enabled(wmi_handle, (((166 as i32)) as u32));
    event = ((data) as *mut WMI_NDP_CONFIRM_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"WMI_NDP_CONFIRM_EVENTID(0x%X) received. vdev %d, ndp_instance %d, rsp_code %d, reason_code: %d, num_active_ndps_on_peer: %d num_ch: %d\0".as_ptr()) as *const u8), (229382 as i32), (*(fixed_params)).vdev_id, (*(fixed_params)).ndp_instance_id, (*(fixed_params)).rsp_code, (*(fixed_params)).reason_code, (*(fixed_params)).num_active_ndps_on_peer, (*(fixed_params)).num_ndp_channels);
    if (((*(fixed_params)).ndp_cfg_len) > ((*(event)).num_ndp_cfg)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW message ndp cfg length %d larger than TLV hdr %d\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_cfg_len, (*(event)).num_ndp_cfg);
        return (((4 as i32)) as u32);
    }
    if (((*(fixed_params)).ndp_app_info_len) > ((*(event)).num_ndp_app_info)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW message ndp app info length %d more than TLV hdr %d\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_app_info_len, (*(event)).num_ndp_app_info);
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ndp_cfg - %d bytes, ndp_app_info - %d bytes\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_cfg_len, (*(fixed_params)).ndp_app_info_len);
    if (((((*(fixed_params)).ndp_cfg_len) as u64)) > ((1492 as u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: ndp_cfg_len %d\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_cfg_len);
        return (((4 as i32)) as u32);
    }
    total_array_len = (((((*(fixed_params)).ndp_cfg_len) as u64)).wrapping_add((44u64)));
    if (((((*(fixed_params)).ndp_app_info_len) as u64)) > ((((((1536 as i32)) as u64)).wrapping_sub(total_array_len)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: ndp_cfg_len %d\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).ndp_app_info_len);
        return (((4 as i32)) as u32);
    }
    if (((((*(fixed_params)).num_ndp_channels) > ((*(event)).num_ndp_channel_list))) || ((((*(fixed_params)).num_ndp_channels) > ((*(event)).num_nss_list)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP Ch count %d greater than NDP Ch TLV len(%d) or NSS TLV len(%d)\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).num_ndp_channels, (*(event)).num_ndp_channel_list, (*(event)).num_nss_list);
        return (((4 as i32)) as u32);
    }
    if (((((ndi_dbs) as i32)) != 0) && ((((*(fixed_params)).num_ndp_channels) > ((*(event)).num_ndp_channel_info)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP Ch count %d greater than NDP Ch info(%d)\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).num_ndp_channels, (*(event)).num_ndp_channel_info);
        return (((4 as i32)) as u32);
    }
    (*(rsp)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((*(fixed_params)).vdev_id) as u8), (((20 as i32)) as u32));
    if (!(!((*(rsp)).vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(rsp)).ndp_instance_id = (*(fixed_params)).ndp_instance_id;
    (*(rsp)).rsp_code = (*(fixed_params)).rsp_code;
    (*(rsp)).reason_code = (*(fixed_params)).reason_code;
    (*(rsp)).num_active_ndps_on_peer = (*(fixed_params)).num_active_ndps_on_peer;
    (*(rsp)).num_channels = (*(fixed_params)).num_ndp_channels;
    {
        (*((((&raw mut ((*(rsp)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    ((*(rsp)).ndp_info).ndp_app_info_len = (*(fixed_params)).ndp_app_info_len;
    if ((((*(rsp)).ndp_info).ndp_app_info_len) > ((((255 as i32)) as u32))) {
        ((*(rsp)).ndp_info).ndp_app_info_len = (((255 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*(rsp)).ndp_info).ndp_app_info)) as *mut u8)) as *mut core::ffi::c_void), (((*(event)).ndp_app_info) as *const core::ffi::c_void), ((*(rsp)).ndp_info).ndp_app_info_len);
    if (((*(rsp)).num_channels) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: too many channels\0".as_ptr()) as *const u8), ((b"extract_ndp_confirm_tlv\0".as_ptr()) as *const u8));
        (*(rsp)).num_channels = (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsp)).num_channels))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).freq = ((*((*(event)).ndp_channel_list).wrapping_offset((i) as isize))).mhz;
            ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).nss = (*((*(event)).nss_list).wrapping_offset((i) as isize));
            ch_mode = (((*((((((*(event)).ndp_channel_list).wrapping_offset((i) as isize))) as *mut wmi_channel))).info) & ((((63 as i32)) as u32)));
            ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).phymode = ch_mode;
            ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).ch_width = wmi_get_ch_width_from_phy_mode(wmi_handle, ch_mode);
            if ndi_dbs {
                ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).mac_id = ((((*((*(event)).ndp_channel_info).wrapping_offset((i) as isize))).mac_id) as u8);
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Freq: %d, ch_mode: %d, nss: %d mac_id: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).freq, ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).ch_width, ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).nss, ((((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).mac_id) as i32));
            } else {
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Freq: %d, ch_mode: %d, nss: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).freq, ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).ch_width, ((*((((&raw mut (*(rsp)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).nss);
            }
        }
    }
    if ((!((*(event)).ndp_transport_ip_param).is_null()) && (((*(event)).num_ndp_transport_ip_param) != 0)) {
        if ((*((*(event)).ndp_transport_ip_param)).ipv6_addr_present) != 0 {
            (*(rsp)).is_ipv6_addr_present = ((1 as i32)) != 0;
            qdf_mem_copy((((((&raw mut (*(rsp)).ipv6_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*(event)).ndp_transport_ip_param)).ipv6_intf_addr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        }
        if ((*((*(event)).ndp_transport_ip_param)).trans_port_present) != 0 {
            (*(rsp)).is_port_present = ((1 as i32)) != 0;
            (*(rsp)).port = (((*((*(event)).ndp_transport_ip_param)).transport_port) as u16);
        }
        if ((*((*(event)).ndp_transport_ip_param)).trans_proto_present) != 0 {
            (*(rsp)).is_protocol_present = ((1 as i32)) != 0;
            (*(rsp)).protocol = (((*((*(event)).ndp_transport_ip_param)).transport_protocol) as u8);
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"IPv6 addr present: %d, addr: %pI6 port: %d present: %d protocol: %d present: %d\0".as_ptr()) as *const u8), (((*(rsp)).is_ipv6_addr_present) as i32), (((&raw mut (*(rsp)).ipv6_addr)) as *mut u8), (((*(rsp)).port) as i32), (((*(rsp)).is_port_present) as i32), (((*(rsp)).protocol) as i32), (((*(rsp)).is_protocol_present) as i32));
    return (0 as u32);
}

// source line 1130
unsafe extern "C" fn extract_ndp_responder_rsp_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_responder_rsp) -> u32 {
    let mut event: *mut WMI_NDP_RESPONDER_RSP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NDP_RESPONDER_RSP_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_ndp_responder_rsp_event_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_responder_rsp_event_fixed_param_PROTOTYPE);
    event = ((data) as *mut WMI_NDP_RESPONDER_RSP_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    (*(rsp)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((*(fixed_params)).vdev_id) as u8), (((20 as i32)) as u32));
    if (!(!((*(rsp)).vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"extract_ndp_responder_rsp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(rsp)).transaction_id = (*(fixed_params)).transaction_id;
    (*(rsp)).reason = (*(fixed_params)).reason_code;
    (*(rsp)).status = (*(fixed_params)).rsp_status;
    (*(rsp)).create_peer = ((*(fixed_params)).create_peer) != 0;
    {
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"WMI_NDP_RESPONDER_RSP_EVENTID(0x%X) received. vdev_id: %d, peer_mac_addr: %pM,transaction_id: %d, status_code %d, reason_code: %d, create_peer: %d\0".as_ptr()) as *const u8), (229379 as i32), (*(fixed_params)).vdev_id, (((&raw mut ((*(rsp)).peer_mac_addr).bytes)) as *mut u8), (*(rsp)).transaction_id, (*(rsp)).status, (*(rsp)).reason, (((*(rsp)).create_peer) as i32));
    return (0 as u32);
}

// source line 1162
unsafe extern "C" fn extract_ndp_end_rsp_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut nan_datapath_end_rsp_event) -> u32 {
    let mut event: *mut WMI_NDP_END_RSP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NDP_END_RSP_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_ndp_end_rsp_event_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_end_rsp_event_fixed_param_PROTOTYPE);
    event = ((data) as *mut WMI_NDP_END_RSP_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"WMI_NDP_END_RSP_EVENTID(0x%X) received. transaction_id: %d, rsp_status: %d, reason_code: %d\0".as_ptr()) as *const u8), (229380 as i32), (*(fixed_params)).transaction_id, (*(fixed_params)).rsp_status, (*(fixed_params)).reason_code);
    (*(rsp)).vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((11 as i32)) as u32), (((20 as i32)) as u32));
    if (!(!((*(rsp)).vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"extract_ndp_end_rsp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(rsp)).transaction_id = (*(fixed_params)).transaction_id;
    (*(rsp)).reason = (*(fixed_params)).reason_code;
    (*(rsp)).status = (*(fixed_params)).rsp_status;
    return (0 as u32);
}

// source line 1187
unsafe extern "C" fn extract_ndp_end_ind_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut rsp: *mut *mut nan_datapath_end_indication_event) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut buf_size: u32 = 0 as u32;
    let mut ind: *mut wmi_ndp_end_indication_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndp_end_indication_PROTOTYPE);
    let mut peer_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut event: *mut WMI_NDP_END_INDICATION_EVENTID_param_tlvs = ((data) as *mut WMI_NDP_END_INDICATION_EVENTID_param_tlvs);
    ind = (*(event)).ndp_end_indication_list;
    if (((*(event)).num_ndp_end_indication_list) == ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error: Event ignored, 0 ndp instances\0".as_ptr()) as *const u8), ((b"extract_ndp_end_ind_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"number of ndp instances = %d\0".as_ptr()) as *const u8), (*(event)).num_ndp_end_indication_list);
    if (((((*(event)).num_ndp_end_indication_list) as u64)) > ((153391688 as u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_ndp_end_ind_list %d too large\0".as_ptr()) as *const u8), ((b"extract_ndp_end_ind_tlv\0".as_ptr()) as *const u8), (*(event)).num_ndp_end_indication_list);
        return (((4 as i32)) as u32);
    }
    buf_size = (((((16u64)).wrapping_add((((((*(event)).num_ndp_end_indication_list) as u64)).wrapping_mul((28u64)))))) as u32);
    (*(rsp)) = ((__qdf_mem_malloc(((buf_size) as u64), ((b"extract_ndp_end_ind_tlv\0".as_ptr()) as *const u8), (((1215 as i32)) as u32))) as *mut nan_datapath_end_indication_event);
    if (!(!((*(rsp))).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*((*(rsp)))).num_ndp_ids = (*(event)).num_ndp_end_indication_list;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(rsp)))).num_ndp_ids))) { break '__kf_loop_1; }
            {
                (*((((&raw mut (peer_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (peer_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (peer_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (peer_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (peer_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (peer_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"ind[%d]: type %d, reason_code %d, instance_id %d num_active %d \0".as_ptr()) as *const u8), i, ((*(ind).wrapping_offset((i) as isize))).r#type, ((*(ind).wrapping_offset((i) as isize))).reason_code, ((*(ind).wrapping_offset((i) as isize))).ndp_instance_id, ((*(ind).wrapping_offset((i) as isize))).num_active_ndps_on_peer);
            ((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).ndp_instance_id = ((*(ind).wrapping_offset((i) as isize))).ndp_instance_id;
            ((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).vdev_id = ((*(ind).wrapping_offset((i) as isize))).vdev_id;
            {
                (*((((&raw mut (((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut ((*(ind).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            ((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).num_active_ndp_sessions = ((*(ind).wrapping_offset((i) as isize))).num_active_ndps_on_peer;
            ((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).r#type = ((*(ind).wrapping_offset((i) as isize))).r#type;
            ((*((((&raw mut (*((*(rsp)))).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).reason_code = ((*(ind).wrapping_offset((i) as isize))).reason_code;
        }
    }
    return (0 as u32);
}

// source line 1241
unsafe extern "C" fn extract_ndp_sch_update_tlv(mut wmi_handle: *mut wmi_unified, mut data: *mut u8, mut ind: *mut nan_datapath_sch_update_event) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut ch_mode: u32 = 0 as u32;
    let mut event: *mut WMI_NDL_SCHEDULE_UPDATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NDL_SCHEDULE_UPDATE_EVENTID_param_tlvs);
    let mut fixed_params: *mut wmi_ndl_schedule_update_fixed_param_PROTOTYPE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ndl_schedule_update_fixed_param_PROTOTYPE);
    let mut ndi_dbs: bool = wmi_service_enabled(wmi_handle, (((166 as i32)) as u32));
    event = ((data) as *mut WMI_NDL_SCHEDULE_UPDATE_EVENTID_param_tlvs);
    fixed_params = (*(event)).fixed_param;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"flags: %d, num_ch: %d, num_ndp_instances: %d\0".as_ptr()) as *const u8), (*(fixed_params)).flags, (*(fixed_params)).num_channels, (*(fixed_params)).num_ndp_instances);
    if (((((*(fixed_params)).num_channels) > ((*(event)).num_ndl_channel_list))) || ((((*(fixed_params)).num_channels) > ((*(event)).num_nss_list)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel count %d greater than NDP Ch list TLV len(%d) or NSS list TLV len(%d)\0".as_ptr()) as *const u8), ((b"extract_ndp_sch_update_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).num_channels, (*(event)).num_ndl_channel_list, (*(event)).num_nss_list);
        return (((4 as i32)) as u32);
    }
    if (((((ndi_dbs) as i32)) != 0) && ((((*(fixed_params)).num_channels) > ((*(event)).num_ndp_channel_info)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel count %d greater than NDP Ch info(%d)\0".as_ptr()) as *const u8), ((b"extract_ndp_sch_update_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).num_channels, (*(event)).num_ndp_channel_info);
        return (((4 as i32)) as u32);
    }
    if (((*(fixed_params)).num_ndp_instances) > ((*(event)).num_ndp_instance_list)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP Instance count %d greater than NDP Instancei TLV len %d\0".as_ptr()) as *const u8), ((b"extract_ndp_sch_update_tlv\0".as_ptr()) as *const u8), (*(fixed_params)).num_ndp_instances, (*(event)).num_ndp_instance_list);
        return (((4 as i32)) as u32);
    }
    (*(ind)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((*(fixed_params)).vdev_id) as u8), (((20 as i32)) as u32));
    if (!(!((*(ind)).vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"extract_ndp_sch_update_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(ind)).flags = (*(fixed_params)).flags;
    (*(ind)).num_channels = (*(fixed_params)).num_channels;
    (*(ind)).num_ndp_instances = (*(fixed_params)).num_ndp_instances;
    {
        (*((((&raw mut ((*(ind)).peer_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(ind)).peer_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(ind)).peer_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(ind)).peer_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(ind)).peer_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(fixed_params)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(ind)).peer_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(fixed_params)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    if (((*(ind)).num_ndp_instances) > ((((255 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: uint32 overflow\0".as_ptr()) as *const u8), ((b"extract_ndp_sch_update_tlv\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref((*(ind)).vdev, (((20 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(ind)).ndp_instances)) as *mut u32)) as *mut core::ffi::c_void), (((*(event)).ndp_instance_list) as *const core::ffi::c_void), (((((4u64)).wrapping_mul((((*(ind)).num_ndp_instances) as u64)))) as u32));
    if (((*(ind)).num_channels) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: too many channels\0".as_ptr()) as *const u8), ((b"extract_ndp_sch_update_tlv\0".as_ptr()) as *const u8));
        (*(ind)).num_channels = (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ind)).num_channels))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).freq = ((*((*(event)).ndl_channel_list).wrapping_offset((i) as isize))).mhz;
            ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).nss = (*((*(event)).nss_list).wrapping_offset((i) as isize));
            ch_mode = (((*((((((*(event)).ndl_channel_list).wrapping_offset((i) as isize))) as *mut wmi_channel))).info) & ((((63 as i32)) as u32)));
            ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).phymode = ch_mode;
            ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).ch_width = wmi_get_ch_width_from_phy_mode(wmi_handle, ch_mode);
            if ndi_dbs {
                ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).mac_id = ((((*((*(event)).ndp_channel_info).wrapping_offset((i) as isize))).mac_id) as u8);
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Freq: %d, ch_mode: %d, nss: %d mac_id: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).freq, ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).ch_width, ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).nss, ((((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).mac_id) as i32));
            } else {
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Freq: %d, ch_mode: %d, nss: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).freq, ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).ch_width, ((*((((&raw mut (*(ind)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((i) as isize))).nss);
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fixed_params)).num_ndp_instances))) { break '__kf_loop_2; }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"instance_id[%d]: %d\0".as_ptr()) as *const u8), ((i) as i32), (*((*(event)).ndp_instance_list).wrapping_offset((i) as isize)));
        }
    }
    return (0 as u32);
}

// source line 1337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_nan_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_nan_req_cmd = Some(send_nan_req_cmd_tlv);
    (*(ops)).send_nan_disable_req_cmd = Some(send_nan_disable_req_cmd_tlv);
    (*(ops)).extract_nan_event_rsp = Some(extract_nan_event_rsp_tlv);
    (*(ops)).send_terminate_all_ndps_req_cmd = Some(send_terminate_all_ndps_cmd_tlv);
    (*(ops)).send_ndp_initiator_req_cmd = Some(nan_ndp_initiator_req_tlv);
    (*(ops)).send_ndp_responder_req_cmd = Some(nan_ndp_responder_req_tlv);
    (*(ops)).send_ndp_end_req_cmd = Some(nan_ndp_end_req_tlv);
    (*(ops)).extract_ndp_initiator_rsp = Some(extract_ndp_initiator_rsp_tlv);
    (*(ops)).extract_ndp_ind = Some(extract_ndp_ind_tlv);
    { { let __lp = ((&raw mut (*(ops)).extract_nan_msg)) as *mut Option<unsafe extern "C" fn(*mut u8, *mut nan_dump_msg) -> u32>; let __v: Option<unsafe extern "C" fn(*mut u8, *mut nan_dump_msg) -> u32> = Some(extract_nan_msg_tlv); *__lp = __v; __v }; { let __lp = ((&raw mut (*(ops)).extract_ndp_confirm)) as *mut Option<unsafe extern "C" fn(*mut wmi_unified, *mut u8, *mut nan_datapath_confirm_event) -> u32>; let __v: Option<unsafe extern "C" fn(*mut wmi_unified, *mut u8, *mut nan_datapath_confirm_event) -> u32> = Some(extract_ndp_confirm_tlv); *__lp = __v; __v } };
    (*(ops)).extract_ndp_responder_rsp = Some(extract_ndp_responder_rsp_tlv);
    (*(ops)).extract_ndp_end_rsp = Some(extract_ndp_end_rsp_tlv);
    (*(ops)).extract_ndp_end_ind = Some(extract_ndp_end_ind_tlv);
    (*(ops)).extract_ndp_sch_update = Some(extract_ndp_sch_update_tlv);
    (*(ops)).extract_ndp_host_event = Some(extract_ndp_host_event_tlv);
}

