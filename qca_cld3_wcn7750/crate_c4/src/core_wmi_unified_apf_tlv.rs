// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_apf_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_apf_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_set_active_apf_mode_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut ucast_mode: u32, mut mcast_bcast_mode: u32) -> u32 {
    let mut tag_id: u32 = (((619 as i32)) as u32);
    let mut tlv_len: u32 = (((12 as u64)) as u32);
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_bpf_set_vdev_active_mode_cmd_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_set_vdev_active_mode_cmd_s);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Sending WMI_BPF_SET_VDEV_ACTIVE_MODE_CMDID(%u, %d, %d)\0".as_ptr()) as *const u8), ((vdev_id) as i32), ucast_mode, mcast_bcast_mode);
    buf = wmi_buf_alloc_fl(wmi_handle, (((16u64)) as u32), ((b"wmi_send_set_active_apf_mode_cmd_tlv\0".as_ptr()) as *const u8), (((42 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"wmi_send_set_active_apf_mode_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_bpf_set_vdev_active_mode_cmd_s);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag_id) << (((16 as i32)) as u32))) | (((tlv_len) & ((((65535 as i32)) as u32)))));
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).uc_mode = ucast_mode;
    (*(cmd)).mcbc_mode = mcast_bcast_mode;
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((16u64)) as u32), (((221189 as i32)) as u32), ((b"wmi_send_set_active_apf_mode_cmd_tlv\0".as_ptr()) as *const u8), (((59 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_BPF_SET_VDEV_ACTIVE_MODE_CMDID:%d\0".as_ptr()) as *const u8), ((b"wmi_send_set_active_apf_mode_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
        return status;
    }
    return (0 as u32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_apf_enable_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut enable: bool) -> u32 {
    let mut cmd: *mut wmi_bpf_set_vdev_enable_cmd_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_set_vdev_enable_cmd_s);
    let mut buf: *mut sk_buff = wmi_buf_alloc_fl(wmi_handle, (((12u64)) as u32), ((b"wmi_send_apf_enable_cmd_tlv\0".as_ptr()) as *const u8), (((77 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"wmi_send_apf_enable_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_bpf_set_vdev_enable_cmd_s);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46923784 as u32);
    (*(cmd)).vdev_id = vdev_id;
    (*(cmd)).is_enabled = ((enable) as u32);
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, (((12u64)) as u32), (((221190 as i32)) as u32), ((b"wmi_send_apf_enable_cmd_tlv\0".as_ptr()) as *const u8), (((92 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable/disable APF interpreter\0".as_ptr()) as *const u8), ((b"wmi_send_apf_enable_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_apf_write_work_memory_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut apf_write_params: *mut wmi_apf_write_memory_params) -> u32 {
    let mut cmd: *mut wmi_bpf_set_vdev_work_memory_cmd_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_set_vdev_work_memory_cmd_s);
    let mut wmi_buf_len: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut aligned_len: u32 = (0 as u32);
    wmi_buf_len = (((24u64)) as u32);
    if ((*(apf_write_params)).length) != 0 {
        aligned_len = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(apf_write_params)).length) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
        { let __old = wmi_buf_len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add(((aligned_len) as u64)))) as u32)); wmi_buf_len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, wmi_buf_len, ((b"wmi_send_apf_write_work_memory_cmd_tlv\0".as_ptr()) as *const u8), (((121 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"wmi_send_apf_write_work_memory_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_bpf_set_vdev_work_memory_cmd_s);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46989332 as u32);
    (*(cmd)).vdev_id = (((*(apf_write_params)).vdev_id) as u32);
    (*(cmd)).bpf_version = (*(apf_write_params)).apf_version;
    (*(cmd)).program_len = (*(apf_write_params)).program_len;
    (*(cmd)).addr_offset = (*(apf_write_params)).addr_offset;
    (*(cmd)).length = (*(apf_write_params)).length;
    if ((*(apf_write_params)).length) != 0 {
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((24u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((aligned_len) & ((((65535 as i32)) as u32)))));
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(apf_write_params)).buf) as *const core::ffi::c_void), (*(apf_write_params)).length);
    }
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, wmi_buf_len, (((221191 as i32)) as u32), ((b"wmi_send_apf_write_work_memory_cmd_tlv\0".as_ptr()) as *const u8), (((149 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to write APF work memory\0".as_ptr()) as *const u8), ((b"wmi_send_apf_write_work_memory_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_apf_read_work_memory_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut apf_read_params: *mut wmi_apf_read_memory_params) -> u32 {
    let mut cmd: *mut wmi_bpf_get_vdev_work_memory_cmd_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_get_vdev_work_memory_cmd_s);
    let mut buf: *mut sk_buff = wmi_buf_alloc_fl(wmi_handle, (((16u64)) as u32), ((b"wmi_send_apf_read_work_memory_cmd_tlv\0".as_ptr()) as *const u8), (((166 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"wmi_send_apf_read_work_memory_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_bpf_get_vdev_work_memory_cmd_s);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (47054860 as u32);
    (*(cmd)).vdev_id = (((*(apf_read_params)).vdev_id) as u32);
    (*(cmd)).addr_offset = (*(apf_read_params)).addr_offset;
    (*(cmd)).length = (*(apf_read_params)).length;
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, (((16u64)) as u32), (((221192 as i32)) as u32), ((b"wmi_send_apf_read_work_memory_cmd_tlv\0".as_ptr()) as *const u8), (((184 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get APF work memory\0".as_ptr()) as *const u8), ((b"wmi_send_apf_read_work_memory_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_apf_read_memory_resp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut resp: *mut wmi_apf_read_memory_resp_event_params) -> u32 {
    let mut param_buf: *mut WMI_BPF_GET_VDEV_WORK_MEMORY_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_BPF_GET_VDEV_WORK_MEMORY_RESP_EVENTID_param_tlvs);
    let mut data_event: *mut wmi_bpf_get_vdev_work_memory_resp_evt_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bpf_get_vdev_work_memory_resp_evt_s);
    param_buf = ((evt_buf) as *mut WMI_BPF_GET_VDEV_WORK_MEMORY_RESP_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: encrypt decrypt resp evt_buf is NULL\0".as_ptr()) as *const u8), ((b"wmi_extract_apf_read_memory_resp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    data_event = (*(param_buf)).fixed_param;
    (*(resp)).vdev_id = (*(data_event)).vdev_id;
    (*(resp)).offset = (*(data_event)).offset;
    (*(resp)).more_data = ((*(data_event)).fragment) != 0;
    if (((*(data_event)).length) > ((*(param_buf)).num_data)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW msg data_len %d more than TLV hdr %d\0".as_ptr()) as *const u8), ((b"wmi_extract_apf_read_memory_resp_event_tlv\0".as_ptr()) as *const u8), (*(data_event)).length, (*(param_buf)).num_data);
        return (((4 as i32)) as u32);
    }
    if ((((*(data_event)).length) != 0) && (!((*(param_buf)).data).is_null())) {
        (*(resp)).length = (*(data_event)).length;
        (*(resp)).data = (*(param_buf)).data;
    }
    return (0 as u32);
}

