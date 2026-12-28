// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_gpio_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_gpio_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn convert_gpio_direction(mut dir: u32) -> u32 {
    match ((dir) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 55
unsafe extern "C" fn convert_gpio_pull_type(mut pull_type: u32) -> u32 {
    match ((pull_type) as i128) {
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
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 78
unsafe extern "C" fn convert_gpio_interrupt_mode(mut intr_mode: u32) -> u32 {
    match ((intr_mode) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 109
unsafe extern "C" fn convert_gpio_output_value(mut value: u32) -> u32 {
    match ((value) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 131
unsafe extern "C" fn send_gpio_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut gpio_config_params) -> u32 {
    let mut cmd: *mut wmi_gpio_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_gpio_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    len = (((32u64)) as i32);
    if (((((((*(param)).pin_pull_type) >= ((((3 as i32)) as u32)))) || ((((*(param)).pin_intr_mode) >= ((((6 as i32)) as u32)))))) || ((((*(param)).pin_dir) >= ((((2 as i32)) as u32))))) {
        return (((16 as i32)) as u32);
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_gpio_config_cmd_tlv\0".as_ptr()) as *const u8), (((148 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_gpio_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (10027036 as u32);
    (*(cmd)).gpio_num = (*(param)).pin_num;
    (*(cmd)).input = convert_gpio_direction((*(param)).pin_dir);
    (*(cmd)).pull_type = convert_gpio_pull_type((*(param)).pin_pull_type);
    (*(cmd)).intr_mode = convert_gpio_interrupt_mode((*(param)).pin_intr_mode);
    (*(cmd)).mux_config_val = (*(param)).mux_config_val;
    (*(cmd)).drive = (*(param)).drive;
    (*(cmd)).init_enable = (*(param)).init_enable;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"GPIO num %d, input-dir %d, pull_type %d, intr_mode %d mux_config_val %d drive %d init_enable %d\0".as_ptr()) as *const u8), (*(cmd)).gpio_num, (*(cmd)).input, (*(cmd)).pull_type, (*(cmd)).intr_mode, (*(cmd)).mux_config_val, (*(cmd)).drive, (*(cmd)).init_enable);
    wmi_mtrace((((122881 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, (((32u64)) as u32), (((122881 as i32)) as u32), ((b"send_gpio_config_cmd_tlv\0".as_ptr()) as *const u8), (((172 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending GPIO config cmd failed\0".as_ptr()) as *const u8), ((b"send_gpio_config_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 192
unsafe extern "C" fn send_gpio_output_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut gpio_output_params) -> u32 {
    let mut cmd: *mut wmi_gpio_output_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_gpio_output_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    len = (((12u64)) as i32);
    if (((*(param)).pin_set) >= ((((2 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_gpio_output_cmd_tlv\0".as_ptr()) as *const u8), (((206 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_gpio_output_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (10092552 as u32);
    (*(cmd)).gpio_num = (*(param)).pin_num;
    (*(cmd)).set = convert_gpio_output_value((*(param)).pin_set);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"GPIO num %d, set %d\0".as_ptr()) as *const u8), (*(cmd)).gpio_num, (*(cmd)).set);
    wmi_mtrace((((122882 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, (((12u64)) as u32), (((122882 as i32)) as u32), ((b"send_gpio_output_cmd_tlv\0".as_ptr()) as *const u8), (((221 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending GPIO output cmd failed\0".as_ptr()) as *const u8), ((b"send_gpio_output_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_gpio_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_gpio_config_cmd = Some(send_gpio_config_cmd_tlv);
    (*(ops)).send_gpio_output_cmd = Some(send_gpio_output_cmd_tlv);
}

