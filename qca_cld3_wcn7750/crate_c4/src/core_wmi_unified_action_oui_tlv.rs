// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_action_oui_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_action_oui_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_action_oui_id(mut action_id: u32, mut id: *mut u32) -> bool {
    match ((action_id) as i128) {
        0 => '__kf_sw_1: {
            (*(id)) = (0 as u32);
            return ((1 as i32)) != 0;
        },
        1 => '__kf_sw_1: {
            (*(id)) = (((1 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        2 => '__kf_sw_1: {
            (*(id)) = (((2 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        3 => '__kf_sw_1: {
            (*(id)) = (((3 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        4 => '__kf_sw_1: {
            (*(id)) = (((4 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        5 => '__kf_sw_1: {
            (*(id)) = (((5 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        6 => '__kf_sw_1: {
            (*(id)) = (((6 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        7 => '__kf_sw_1: {
            (*(id)) = (((7 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        8 => '__kf_sw_1: {
            (*(id)) = (((8 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        9 => '__kf_sw_1: {
            (*(id)) = (((9 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        10 => '__kf_sw_1: {
            (*(id)) = (((10 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        11 => '__kf_sw_1: {
            (*(id)) = (((11 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        12 => '__kf_sw_1: {
            (*(id)) = (((12 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        13 => '__kf_sw_1: {
            (*(id)) = (((15 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        16 => '__kf_sw_1: {
            (*(id)) = (((16 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        17 => '__kf_sw_1: {
            (*(id)) = (((17 as i32)) as u32);
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_action_oui_info_mask(mut info_mask: u32) -> u32 {
    let mut info_presence: u32 = (0 as u32);
    if (((info_mask) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = info_presence; let __nv = (__old | ((((1 as i32)) as u32))); info_presence = __nv; __nv };
    }
    if (((info_mask) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = info_presence; let __nv = (__old | ((((2 as i32)) as u32))); info_presence = __nv; __nv };
    }
    if (((info_mask) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = info_presence; let __nv = (__old | ((((4 as i32)) as u32))); info_presence = __nv; __nv };
    }
    if (((info_mask) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = info_presence; let __nv = (__old | ((((8 as i32)) as u32))); info_presence = __nv; __nv };
    }
    if (((info_mask) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = info_presence; let __nv = (__old | ((((16 as i32)) as u32))); info_presence = __nv; __nv };
    }
    if (((info_mask) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = info_presence; let __nv = (__old | ((((32 as i32)) as u32))); info_presence = __nv; __nv };
    }
    return info_presence;
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_fill_oui_extensions(mut extension: *mut action_oui_extension, mut no_oui_extns: u32, mut cmd_ext: *mut _wmi_vendor_oui_ext) {
    let mut i: u32 = 0 as u32;
    let mut buffer_length: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (no_oui_extns))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cmd_ext)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (45023260 as u32);
            (*(cmd_ext)).info_presence_bit_mask = wmi_get_action_oui_info_mask((*(extension)).info_mask);
            (*(cmd_ext)).oui_header_length = (*(extension)).oui_length;
            (*(cmd_ext)).oui_data_length = (*(extension)).data_length;
            (*(cmd_ext)).mac_address_length = (*(extension)).mac_addr_length;
            (*(cmd_ext)).capability_data_length = (*(extension)).capability_length;
            buffer_length = (((((((((((*(extension)).oui_length).wrapping_add((*(extension)).data_length))).wrapping_add((*(extension)).data_mask_length))).wrapping_add((*(extension)).mac_addr_length))).wrapping_add((*(extension)).mac_mask_length))).wrapping_add((*(extension)).capability_length));
            (*(cmd_ext)).buf_data_length = ((buffer_length).wrapping_add((((1 as i32)) as u32)));
            { let __old = cmd_ext; let __nv = (__old).wrapping_offset(1); cmd_ext = __nv; __old };
            { let __old = extension; let __nv = (__old).wrapping_offset(1); extension = __nv; __old };
        }
    }
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_fill_oui_extensions_buffer(mut extension: *mut action_oui_extension, mut cmd_ext: *mut _wmi_vendor_oui_ext, mut no_oui_extns: u32, mut rem_var_buf_len: u32, mut var_buf: *mut u8) -> u32 {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((no_oui_extns) as u8)) as i32)))) { break '__kf_loop_1; }
            if ((((rem_var_buf_len).wrapping_sub((*(cmd_ext)).buf_data_length))) < ((0 as u32))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action oui command length\0".as_ptr()) as *const u8), ((b"wmi_fill_oui_extensions_buffer\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            (*(var_buf).wrapping_offset(((0 as i32)) as isize)) = i;
            { let __old = var_buf; let __nv = (__old).wrapping_offset(1); var_buf = __nv; __old };
            if ((*(extension)).oui_length) != 0 {
                qdf_mem_copy(((var_buf) as *mut core::ffi::c_void), (((((&raw mut (*(extension)).oui)) as *mut u8)) as *const core::ffi::c_void), (*(extension)).oui_length);
                { let __old = var_buf; let __nv = __old.wrapping_offset(((*(extension)).oui_length) as isize); var_buf = __nv; __nv };
            }
            if ((*(extension)).data_length) != 0 {
                qdf_mem_copy(((var_buf) as *mut core::ffi::c_void), (((((&raw mut (*(extension)).data)) as *mut u8)) as *const core::ffi::c_void), (*(extension)).data_length);
                { let __old = var_buf; let __nv = __old.wrapping_offset(((*(extension)).data_length) as isize); var_buf = __nv; __nv };
            }
            if ((*(extension)).data_mask_length) != 0 {
                qdf_mem_copy(((var_buf) as *mut core::ffi::c_void), (((((&raw mut (*(extension)).data_mask)) as *mut u8)) as *const core::ffi::c_void), (*(extension)).data_mask_length);
                { let __old = var_buf; let __nv = __old.wrapping_offset(((*(extension)).data_mask_length) as isize); var_buf = __nv; __nv };
            }
            if ((*(extension)).mac_addr_length) != 0 {
                qdf_mem_copy(((var_buf) as *mut core::ffi::c_void), (((((&raw mut (*(extension)).mac_addr)) as *mut u8)) as *const core::ffi::c_void), (*(extension)).mac_addr_length);
                { let __old = var_buf; let __nv = __old.wrapping_offset(((*(extension)).mac_addr_length) as isize); var_buf = __nv; __nv };
            }
            if ((*(extension)).mac_mask_length) != 0 {
                qdf_mem_copy(((var_buf) as *mut core::ffi::c_void), (((((&raw mut (*(extension)).mac_mask)) as *mut u8)) as *const core::ffi::c_void), (*(extension)).mac_mask_length);
                { let __old = var_buf; let __nv = __old.wrapping_offset(((*(extension)).mac_mask_length) as isize); var_buf = __nv; __nv };
            }
            if ((*(extension)).capability_length) != 0 {
                qdf_mem_copy(((var_buf) as *mut core::ffi::c_void), (((((&raw mut (*(extension)).capability)) as *mut u8)) as *const core::ffi::c_void), (*(extension)).capability_length);
                { let __old = var_buf; let __nv = __old.wrapping_offset(((*(extension)).capability_length) as isize); var_buf = __nv; __nv };
            }
            { let __old = rem_var_buf_len; let __nv = __old.wrapping_sub((*(cmd_ext)).buf_data_length); rem_var_buf_len = __nv; __nv };
            { let __old = cmd_ext; let __nv = (__old).wrapping_offset(1); cmd_ext = __nv; __old };
            { let __old = extension; let __nv = (__old).wrapping_offset(1); extension = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn send_action_oui_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut action_oui_request) -> u32 {
    let mut cmd: *mut wmi_pdev_config_vendor_oui_action_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_config_vendor_oui_action_fixed_param);
    let mut cmd_ext: *mut _wmi_vendor_oui_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_vendor_oui_ext);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut extension: *mut action_oui_extension = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension);
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut no_oui_extns: u32 = 0 as u32;
    let mut total_no_oui_extns: u32 = 0 as u32;
    let mut var_buf_len: u32 = (0 as u32);
    let mut action_id: u32 = 0 as u32;
    let mut valid: bool = false;
    let mut rem_var_buf_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(req).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: action oui is empty\0".as_ptr()) as *const u8), ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    no_oui_extns = (*(req)).no_oui_extensions;
    total_no_oui_extns = (*(req)).total_no_oui_extensions;
    len = (((28u64)) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    if ((((no_oui_extns) > ((((10 as i32)) as u32)))) || (((total_no_oui_extns) > ((((210 as i32)) as u32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of action oui extensions\0".as_ptr()) as *const u8), ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    valid = wmi_get_action_oui_id((*(req)).action_id, (((&raw mut (action_id))) as *mut u32));
    if (!(valid)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action id\0".as_ptr()) as *const u8), ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"wmi action_id %d num %d total_num %d\0".as_ptr()) as *const u8), action_id, no_oui_extns, total_no_oui_extns);
    { let __old = len; let __nv = __old.wrapping_add(((((((no_oui_extns) as u64)).wrapping_mul((32u64)))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    extension = (((&raw mut (*(req)).extension)) as *mut action_oui_extension);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (no_oui_extns))) { break '__kf_loop_1; }
            { let __old = var_buf_len; let __nv = __old.wrapping_add((((((((((((*(extension)).oui_length).wrapping_add((*(extension)).data_length))).wrapping_add((*(extension)).data_mask_length))).wrapping_add((*(extension)).mac_addr_length))).wrapping_add((*(extension)).mac_mask_length))).wrapping_add((*(extension)).capability_length))); var_buf_len = __nv; __nv };
            { let __old = extension; let __nv = (__old).wrapping_offset(1); extension = __nv; __old };
        }
    }
    { let __old = var_buf_len; let __nv = __old.wrapping_add(no_oui_extns); var_buf_len = __nv; __nv };
    rem_var_buf_len = var_buf_len;
    var_buf_len = ((((var_buf_len).wrapping_add((((3 as i32)) as u32)))) & ((((!((3 as i32)))) as u32)));
    { let __old = len; let __nv = __old.wrapping_add(var_buf_len); len = __nv; __nv };
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8), (((274 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut wmi_pdev_config_vendor_oui_action_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (44957720 as u32);
    (*(cmd)).action_id = action_id;
    (*(cmd)).total_num_vendor_oui = total_no_oui_extns;
    (*(cmd)).num_vendor_oui_ext = no_oui_extns;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((28u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | (((((((no_oui_extns) as u64)).wrapping_mul((32u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    cmd_ext = ((buf_ptr) as *mut _wmi_vendor_oui_ext);
    wmi_fill_oui_extensions((((&raw mut (*(req)).extension)) as *mut action_oui_extension), no_oui_extns, cmd_ext);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((((((no_oui_extns) as u64)).wrapping_mul((32u64)))) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((var_buf_len) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    status = wmi_fill_oui_extensions_buffer((((&raw mut (*(req)).extension)) as *mut action_oui_extension), cmd_ext, no_oui_extns, rem_var_buf_len, buf_ptr);
    if (!((((0 as u32)) == (status)))) {
        wmi_buf_free(wmi_buf);
        wmi_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to fill oui ext status %d\0".as_ptr()) as *const u8), ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8), status);
        return (((4 as i32)) as u32);
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((var_buf_len) as isize); buf_ptr = __nv; __nv };
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((16433 as i32)) as u32), ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8), (((315 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_PDEV_CONFIG_VENDOR_OUI_ACTION send fail\0".as_ptr()) as *const u8), ((b"send_action_oui_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        wmi_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

