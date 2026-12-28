// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_bcn_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_bcn_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
unsafe extern "C" fn send_bcn_buf_ll_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_bcn_send_from_host) -> u32 {
    let mut cmd: *mut wmi_bcn_send_from_host = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bcn_send_from_host);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, (((32u64)) as u32), ((b"send_bcn_buf_ll_cmd_tlv\0".as_ptr()) as *const u8), (((38 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_bcn_send_from_host);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (10354716 as u32);
    (*(cmd)).vdev_id = (*(param)).vdev_id;
    (*(cmd)).data_len = (*(param)).data_len;
    (*(cmd)).frame_ctrl = (*(param)).frame_ctrl;
    wmi_bcn_send_from_host::__fld_set_frag_ptr(((cmd) as *mut wmi_bcn_send_from_host), wmi_bcn_send_from_host::__fld_get_frag_ptr(((param) as *const wmi_bcn_send_from_host)));
    (*(cmd)).dtim_flag = (*(param)).dtim_flag;
    wmi_mtrace((((28674 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, (((32u64)) as u32), (((28674 as i32)) as u32), ((b"send_bcn_buf_ll_cmd_tlv\0".as_ptr()) as *const u8), (((55 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_PDEV_SEND_BCN_CMDID command\0".as_ptr()) as *const u8), ((b"send_bcn_buf_ll_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
    }
    return ret;
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_bcn_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_bcn_buf_ll_cmd = Some(send_bcn_buf_ll_cmd_tlv);
}

