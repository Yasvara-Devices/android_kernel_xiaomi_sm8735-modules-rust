// ===========================================================================
// LAYER 1: Module Core Logic — hfi_response_handler
// Source: qcom/opensource/eva-kernel/msm/eva/hfi_response_handler.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t11_trace_tracing_eva_frame_from_sw"]
    fn trace_tracing_eva_frame_from_sw(aon_cycles: u64, name: *const u8, session_id: u32, stream_id: u32, packet_id: u32, transaction_id: u32, ktid: u64);
}

// source line 22
unsafe extern "C" fn hfi_map_err_status(mut hfi_err: u32) -> u32 {
    let mut cvp_err: u32 = 0 as u32;
    match ((hfi_err) as i128) {
        0 => '__kf_sw_1: {
            cvp_err = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            cvp_err = (2147483657 as u32);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            cvp_err = (2147483667 as u32);
            break '__kf_sw_1;
        },
        3 | 2 | 8 | 4098 | 4100 | 4101 => '__kf_sw_1: {
            cvp_err = (2147483651 as u32);
            break '__kf_sw_1;
        },
        4 | 4103 | 4104 | 4105 | 4109 => '__kf_sw_1: {
            cvp_err = (2147483653 as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            cvp_err = (2147483655 as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            cvp_err = (2415919105 as u32);
            break '__kf_sw_1;
        },
        4097 => '__kf_sw_1: {
            cvp_err = (2415919106 as u32);
            break '__kf_sw_1;
        },
        4099 => '__kf_sw_1: {
            cvp_err = (2147483651 as u32);
            break '__kf_sw_1;
        },
        4102 => '__kf_sw_1: {
            cvp_err = (2147483654 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cvp_err = (2147483648 as u32);
            break '__kf_sw_1;
        },
    }
    return cvp_err;
}

// source line 73
unsafe extern "C" fn hfi_process_sys_error(mut device_id: u32, mut pkt: *mut cvp_hfi_msg_event_notify_packet, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    (cmd_done).device_id = device_id;
    (cmd_done).status = hfi_map_err_status((*(pkt)).event_data1);
    (*(info)).response_type = (((9 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Received FW sys error %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(pkt)).event_data1) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 89
unsafe extern "C" fn hfi_process_session_error(mut device_id: u32, mut pkt: *mut cvp_hfi_msg_event_notify_packet, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (((((*(pkt)).session_id) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status((*(pkt)).event_data1);
    (cmd_done).size = (*(pkt)).event_data2;
    ((*(info)).response).cmd = cmd_done;
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Received: SESSION_ERROR with event data 1 2: %#x %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(pkt)).event_data1, (*(pkt)).event_data2) };
                }
            }
        }
    }
    match (((*(pkt)).event_data1) as i128) {
        4114 | 4115 => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Non Fatal: HFI_EVENT_SESSION_ERROR\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32))) };
                        }
                    }
                }
            }
            (*(info)).response_type = (((268435456 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: session %x id %#x, data1 %#x, data2 %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_error\0".as_ptr()) as *const u8), (*(pkt)).session_id, (*(pkt)).event_id, (*(pkt)).event_data1, (*(pkt)).event_data2) };
                        }
                    }
                }
            }
            (*(info)).response_type = (((29 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 121
unsafe extern "C" fn hfi_process_event_notify(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_event_notify_packet = ((hdr) as *mut cvp_hfi_msg_event_notify_packet);
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Received: EVENT_NOTIFY\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32))) };
                }
            }
        }
    }
    if (((((*(pkt)).size) as u64)) < ((24u64))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    match (((*(pkt)).event_id) as i128) {
        1 => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI_EVENT_SYS_ERROR: %d, %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(pkt)).event_data1, (*(pkt)).event_data2) };
                        }
                    }
                }
            }
            return hfi_process_sys_error(device_id, pkt, info);
        },
        2 => '__kf_sw_1: {
            return hfi_process_session_error(device_id, pkt, info);
        },
        _ => '__kf_sw_1: {
            (*(info)) = { let mut __init: msm_cvp_cb_info = core::mem::zeroed();
__init.response_type = (((268435456 as i32)) as u32);
__init };
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 152
unsafe extern "C" fn hfi_process_sys_init_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_init_done_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_msg_sys_init_done_packet);
    let mut cmd_done: msm_cvp_cb_cmd_done = core::mem::zeroed::<msm_cvp_cb_cmd_done>();
    let mut status: u32 = 0 as u32;
    '__lbl_err_no_prop: {
        pkt = ((hdr) as *mut cvp_hfi_msg_sys_init_done_packet);
        cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
        status = (0 as u32);
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SYS_INIT_DONE\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                    }
                }
            }
        }
        if (((16u64)) > ((((*(pkt)).size) as u64))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad_pkt_size: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_sys_init_done\0".as_ptr()) as *const u8), (*(pkt)).size) };
                        }
                    }
                }
            }
            return ((7 as i32)).wrapping_neg();
        }
        if (!(((*(pkt)).num_properties) != 0)) {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: hal_process_sys_init_done: no_properties\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_no_prop;
        }
        status = hfi_map_err_status((*(pkt)).error_type);
        if (status) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_sys_init_done\0".as_ptr()) as *const u8), status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                        }
                    }
                }
            }
            break '__lbl_err_no_prop;
        }
    } // label: err_no_prop
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (cmd_done).status = status;
    (cmd_done).size = (((32u64)) as u32);
    (*(info)).response_type = (((1 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
    0 as i32
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_hfi_process_sys_init_done_prop_read(mut pkt: *mut cvp_hfi_msg_sys_init_done_packet, mut sys_init_done: *mut cvp_hal_sys_init_done) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut rem_bytes: u32 = 0 as u32;
    let mut num_properties: u32 = 0 as u32;
    let mut data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(!(pkt).is_null()))) || ((!(!(sys_init_done).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: hfi_msg_sys_init_done: Invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return (2147483648 as u32);
    }
    rem_bytes = (((((((*(pkt)).size) as u64)).wrapping_sub((16u64)))) as u32);
    if (!((rem_bytes) != 0)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: hfi_msg_sys_init_done: missing_prop_info\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return (2147483648 as u32);
    }
    status = hfi_map_err_status((*(pkt)).error_type);
    if (status) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_hfi_process_sys_init_done_prop_read\0".as_ptr()) as *const u8), status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                    }
                }
            }
        }
        return status;
    }
    data_ptr = (((((((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8);
    num_properties = (*(pkt)).num_properties;
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: data_start %pK, num_properties %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), ((b"cvp_hfi_process_sys_init_done_prop_read\0".as_ptr()) as *const u8), data_ptr, num_properties) };
                }
            }
        }
    }
    (*(sys_init_done)).capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_capability);
    return status;
}

// source line 230
unsafe extern "C" fn hfi_process_session_init_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_session_init_done_packet = ((hdr) as *mut cvp_hfi_msg_sys_session_init_done_packet);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    let mut session_init_done: cvp_hal_session_init_done = { let mut __init: cvp_hal_session_init_done = core::mem::zeroed();
__init };
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SESSION_INIT_DONE[%x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), (*(pkt)).session_id) };
                }
            }
        }
    }
    if (((20u64)) > ((((*(pkt)).size) as u64))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: hal_process_session_init_done: bad_pkt_size\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (((((*(pkt)).session_id) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status((*(pkt)).error_type);
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_init_done\0".as_ptr()) as *const u8), (cmd_done).status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                }
            }
        }
    }
    ((cmd_done).data).session_init_done = session_init_done;
    (cmd_done).size = (((732u64)) as u32);
    (*(info)).response_type = (((11 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 261
unsafe extern "C" fn hfi_process_session_end_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_session_end_done_packet = ((hdr) as *mut cvp_hfi_msg_sys_session_end_done_packet);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SESSION_END_DONE[%#x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), (*(pkt)).session_id) };
                }
            }
        }
    }
    if (((!(!(pkt).is_null()))) || ((((((*(pkt)).size) as u64)) != ((16u64))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad packet/packet size\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_end_done\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (((((*(pkt)).session_id) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status((*(pkt)).error_type);
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_end_done\0".as_ptr()) as *const u8), (cmd_done).status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((12 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 290
unsafe extern "C" fn hfi_process_session_abort_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_session_abort_done_packet = ((hdr) as *mut cvp_hfi_msg_sys_session_abort_done_packet);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SESSION_ABORT_DONE[%#x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), (*(pkt)).session_id) };
                }
            }
        }
    }
    if (((!(!(pkt).is_null()))) || ((((((*(pkt)).size) as u64)) != ((16u64))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad packet/packet size: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_abort_done\0".as_ptr()) as *const u8), (if !(pkt).is_null() { (*(pkt)).size } else { (0 as u32) })) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (((((*(pkt)).session_id) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status((*(pkt)).error_type);
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_abort_done\0".as_ptr()) as *const u8), (cmd_done).status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((14 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 320
unsafe extern "C" fn hfi_process_session_set_buf_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_session_hdr = ((hdr) as *mut cvp_hfi_msg_session_hdr);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    let mut pkt_size: u32 = get_msg_size(pkt);
    if (((!(!(pkt).is_null()))) || (((core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) < (pkt_size)))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: bad packet/packet size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (if !(pkt).is_null() { core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32) } else { (0 as u32) })) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED:CVP_SET_BUFFER_DONE[%#x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), core::ptr::read_unaligned(((&raw mut (*(pkt)).session_id)) as *const u32)) };
                }
            }
        }
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = ((((get_msg_session_id(((pkt) as *mut core::ffi::c_void))) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status(get_msg_errorcode(((pkt) as *mut core::ffi::c_void)));
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_set_buf_done\0".as_ptr()) as *const u8), (cmd_done).status, core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).error_type)) as *const u32)) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((13 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 350
unsafe extern "C" fn hfi_process_session_flush_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_session_ctrl_done_packet = ((hdr) as *mut cvp_hfi_msg_sys_session_ctrl_done_packet);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SESSION_FLUSH_DONE[%#x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), (*(pkt)).session_id) };
                }
            }
        }
    }
    if (((!(!(pkt).is_null()))) || ((((((*(pkt)).size) as u64)) < ((44u64))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad packet/packet size: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_flush_done\0".as_ptr()) as *const u8), (if !(pkt).is_null() { (*(pkt)).size } else { (0 as u32) })) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (((((*(pkt)).session_id) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status((*(pkt)).error_type);
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_flush_done\0".as_ptr()) as *const u8), (cmd_done).status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((18 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 380
unsafe extern "C" fn hfi_process_session_start_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_session_ctrl_done_packet = ((hdr) as *mut cvp_hfi_msg_sys_session_ctrl_done_packet);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SESSION_START_DONE[%#x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), (*(pkt)).session_id) };
                }
            }
        }
    }
    if (((!(!(pkt).is_null()))) || ((((((*(pkt)).size) as u64)) < ((44u64))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad packet/packet size: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_start_done\0".as_ptr()) as *const u8), (if !(pkt).is_null() { (*(pkt)).size } else { (0 as u32) })) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (((((*(pkt)).session_id) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status((*(pkt)).error_type);
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_start_done\0".as_ptr()) as *const u8), (cmd_done).status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((15 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 410
unsafe extern "C" fn hfi_process_session_stop_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_session_ctrl_done_packet = ((hdr) as *mut cvp_hfi_msg_sys_session_ctrl_done_packet);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SESSION_STOP_DONE[%#x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), (*(pkt)).session_id) };
                }
            }
        }
    }
    if (((!(!(pkt).is_null()))) || ((((((*(pkt)).size) as u64)) < ((44u64))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad packet/packet size: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_stop_done\0".as_ptr()) as *const u8), (if !(pkt).is_null() { (*(pkt)).size } else { (0 as u32) })) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = (((((*(pkt)).session_id) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status((*(pkt)).error_type);
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_stop_done\0".as_ptr()) as *const u8), (cmd_done).status, (*(pkt)).packet_type, (*(pkt)).error_type) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((16 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 441
unsafe extern "C" fn hfi_process_session_rel_buf_done(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_session_hdr = ((hdr) as *mut cvp_hfi_msg_session_hdr);
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    let mut pkt_size: u32 = get_msg_size(pkt);
    if (((!(!(pkt).is_null()))) || (((core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) < (pkt_size)))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: bad packet/packet size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (if !(pkt).is_null() { core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32) } else { (0 as u32) })) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED:CVP_RELEASE_BUFFER_DONE[%#x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), core::ptr::read_unaligned(((&raw mut (*(pkt)).session_id)) as *const u32)) };
                }
            }
        }
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = ((((get_msg_session_id(((pkt) as *mut core::ffi::c_void))) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status(get_msg_errorcode(((pkt) as *mut core::ffi::c_void)));
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_rel_buf_done\0".as_ptr()) as *const u8), (cmd_done).status, core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).error_type)) as *const u32)) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((23 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    return (0 as i32);
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_get_inst_from_id(mut core: *mut msm_cvp_core, mut session_id: u32) -> *mut msm_cvp_inst {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut r#match: bool = false;
    let mut count: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
                r#match = ((0 as i32)) != 0;
                count = (0 as i32);
                if (((!(!(core).is_null()))) || ((!((session_id) != 0)))) {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                if (mutex_trylock((((&raw mut (*(core)).lock)) as *mut mutex))) != 0 {
                    {
                        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                            if (((*(inst)).sess_id) == (session_id)) {
                                r#match = ((1 as i32)) != 0;
                                break '__kf_loop_1;
                            }
                        }
                    }
                    inst = (if (((((r#match) as i32)) != 0) && ((kref_get_unless_zero((((&raw mut (*(inst)).kref)) as *mut kref))) != 0)) { inst } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst) });
                    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                } else {
                    if (((*(core)).state) == ((0 as u32))) {
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
                    }
                    usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    if ((count) < ((1000 as i32))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: timeout locking core mutex\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                }
                return inst;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst)
}

// source line 507
unsafe extern "C" fn hfi_process_session_dump_notify(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut session_prop: *mut cvp_session_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_prop);
    let mut session_id: u32 = 0 as u32;
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    let mut pkt: *mut cvp_hfi_dumpmsg_session_hdr = ((hdr) as *mut cvp_hfi_dumpmsg_session_hdr);
    if (!(!(pkt).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid param\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_dump_notify\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) as u64)) != ((52u64))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad_pkt_size %d, expected pkt_size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_dump_notify\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32), (52u64)) };
                        }
                    }
                }
            }
            if ((((core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) as u64)) > ((52u64))) {
                return ((7 as i32)).wrapping_neg();
            } else {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    session_id = get_msg_session_id(((pkt) as *mut core::ffi::c_void));
    core = (*(cvp_driver)).cvp_core;
    inst = cvp_get_inst_from_id(core, session_id);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_dump_notify\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    session_prop = (((&raw mut (*(inst)).prop)) as *mut cvp_session_prop);
    (*(session_prop)).dump_offset = core::ptr::read_unaligned(((&raw mut (*(pkt)).dump_offset)) as *const u32);
    (*(session_prop)).dump_size = core::ptr::read_unaligned(((&raw mut (*(pkt)).dump_size)) as *const u32);
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: RECEIVED: SESSION_DUMP[%x]\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), session_id) };
                }
            }
        }
    }
    (cmd_done).device_id = device_id;
    (cmd_done).session_id = ((((core::ptr::read_unaligned(((&raw mut (*(pkt)).session_id)) as *const u32)) as u64)) as *mut core::ffi::c_void);
    (cmd_done).status = hfi_map_err_status(core::ptr::read_unaligned(((&raw mut (*(pkt)).error_type)) as *const u32));
    if ((cmd_done).status) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: status %#x hfi type %#x err %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_dump_notify\0".as_ptr()) as *const u8), (cmd_done).status, core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).error_type)) as *const u32)) };
                }
            }
        }
    }
    (cmd_done).size = (0 as u32);
    (*(info)).response_type = (((28 as i32)) as u32);
    ((*(info)).response).cmd = cmd_done;
    cvp_put_inst(inst);
    return (0 as i32);
}

// source line 557
unsafe extern "C" fn hfi_process_session_cvp_msg(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_msg_session_hdr);
    let mut sess_msg: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut session_id: u32 = 0 as u32;
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut aon_cycles: u64 = 0 as u64;
    let mut pkt_id: u32 = 0 as u32;
    let mut stream_id: u32 = 0 as u32;
    let mut t_id: u32 = 0 as u32;
    let mut ktid: u64 = 0 as u64;
    let mut session_id__1: u32 = 0 as u32;
    '__lbl_error_no_mem: {
        '__lbl_error_handle_msg: {
            pkt = ((hdr) as *mut cvp_hfi_msg_session_hdr);
            inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
            if (!(!(pkt).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid param\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_cvp_msg\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            } else {
                if ((((core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) as u64)) > ((1960 as u64))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad_pkt_size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_cvp_msg\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) };
                                }
                            }
                        }
                    }
                    return ((7 as i32)).wrapping_neg();
                } else {
                    if ((core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) < (get_msg_size(pkt))) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad_pkt_size %d, expected pkt size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_cvp_msg\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32), get_msg_size(pkt)) };
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            session_id = get_msg_session_id(((pkt) as *mut core::ffi::c_void));
            core = (*(cvp_driver)).cvp_core;
            inst = cvp_get_inst_from_id(core, session_id);
            dev = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
            if (!(!(inst).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_cvp_msg\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775808 as u64)))) != 0 {
                sq = (((&raw mut (*(inst)).session_queue_fence)) as *mut cvp_session_queue);
            } else {
                sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
            }
            sess_msg = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).msg_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut cvp_session_msg);
            if ((sess_msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s runs out msg cache memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_cvp_msg\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_error_no_mem;
            }
            memcpy((((((&raw mut (*(sess_msg)).pkt)) as *mut cvp_hfi_msg_session_hdr_ext)) as *mut core::ffi::c_void), ((pkt) as *const core::ffi::c_void), ((get_msg_size(pkt)) as u64));
            {
                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: Received msg %x cmd_done.status=%d sessionid=%x\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), ((b"hfi_process_session_cvp_msg\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32), hfi_map_err_status(get_msg_errorcode(((pkt) as *mut core::ffi::c_void))), session_id) };
                        }
                    }
                }
            }
            { if ((((((((msm_cvp_debug) & ((65536 as i32)))) == ((65536 as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32)) > ((((67244032 as i32)) as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32)) as u64)) >= ((48u64))))) {
    let mut aon_cycles: u64 = (0 as u64);
    let mut pkt_id: u32 = (0 as u32);
    let mut stream_id: u32 = (0 as u32);
    let mut t_id: u32 = (0 as u32);
    let mut ktid: u64 = (0 as u64);
    let mut session_id__1: u32 = core::ptr::read_unaligned(((&raw mut (*(pkt)).session_id)) as *const u32);
    pkt_id = core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32);
    stream_id = core::ptr::read_unaligned(((&raw mut (*(pkt)).stream_idx)) as *const u32);
    t_id = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32);
    aon_cycles = get_aon_time();
    ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
    trace_tracing_eva_frame_from_sw(aon_cycles, ((b"EVA_KMD_REV_BEGIN\0".as_ptr()) as *const u8), session_id__1, stream_id, pkt_id, t_id, ktid);
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: tracing_eva_frame_from_sw: AON_TIMESTAMP: %llu %s session_id = 0x%x stream_id = 0x%x packet_id = 0x%x transaction_id = 0x%x ktid = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), aon_cycles, ((b"EVA_KMD_REV_BEGIN\0".as_ptr()) as *mut u8), session_id__1, stream_id, pkt_id, t_id, ktid) };
                }
            }
        }
    }
}
 };
            spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            if (((*(sq)).msg_count) >= ((((128 as i32)) as u32))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Reached session queue size limit\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_error_handle_msg;
            }
            list_add_tail((((&raw mut (*(sess_msg)).node)) as *mut list_head), (((&raw mut (*(sq)).msgs)) as *mut list_head));
            { let __lp = ((&raw mut (*(sq)).msg_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            if ((get_msg_errorcode(((pkt) as *mut core::ffi::c_void))) == ((((4127 as i32)) as u32))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Hardware Hang Observed:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_session_cvp_msg\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                cvp_clock_reg_print(dev);
                {
                    if core::hint::unlikely((!((msm_cvp_session_error_recovery) != 0))) {
                        __kabi_asm_msm_eva_hfi_response_handler_80();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
            }
            __wake_up((((&raw mut (*(sq)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            (*(info)).response_type = (0 as u32);
            cvp_put_inst(inst);
            return (0 as i32);
        } // label: error_handle_msg
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).msg_cache)) as *mut cvp_kmem_cache), ((sess_msg) as *mut core::ffi::c_void));
    } // label: error_no_mem
    cvp_put_inst(inst);
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 640
unsafe extern "C" fn hfi_process_sys_get_prop_image_version(mut pkt: *mut cvp_hfi_msg_sys_property_info_packet) {
    let mut i: i32 = (0 as i32);
    let mut version_string_size: u32 = (((128 as i32)) as u32);
    let mut str_image_version: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut req_bytes: i32 = (((((((*(pkt)).size) as u64)).wrapping_sub((524u64)))) as i32);
    if ((((((req_bytes) < (((version_string_size) as i32)))) || ((!(((*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0))))) || ((((*(pkt)).num_properties) > ((((1 as i32)) as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad_pkt: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_sys_get_prop_image_version\0".as_ptr()) as *const u8), req_bytes) };
                    }
                }
            }
        }
        return;
    }
    str_image_version = (((((((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (version_string_size))) { break '__kf_loop_1; }
            if (((((*(str_image_version).wrapping_offset((i) as isize))) as i32)) != ((0 as i32))) {
                (*((((&raw mut (*(cvp_driver)).fw_version)) as *mut u8)).wrapping_offset((i) as isize)) = (*(str_image_version).wrapping_offset((i) as isize));
            } else {
                (*((((&raw mut (*(cvp_driver)).fw_version)) as *mut u8)).wrapping_offset((i) as isize)) = (((32 as i32)) as u8);
            }
        }
    }
    (*((((&raw mut (*(cvp_driver)).fw_version)) as *mut u8)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize)) = (0 as u8);
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: F/W version: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (((&raw mut (*(cvp_driver)).fw_version)) as *mut u8)) };
                }
            }
        }
    }
}

// source line 671
unsafe extern "C" fn hfi_process_sys_property_info(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    let mut pkt: *mut cvp_hfi_msg_sys_property_info_packet = ((hdr) as *mut cvp_hfi_msg_sys_property_info_packet);
    if (!(!(pkt).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid param\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_sys_property_info\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((((*(pkt)).size) as u64)) > ((524u64))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad_pkt_size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"hfi_process_sys_property_info\0".as_ptr()) as *const u8), (*(pkt)).size) };
                        }
                    }
                }
            }
            return ((7 as i32)).wrapping_neg();
        } else {
            if (!(((*(pkt)).num_properties) != 0)) {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: no_properties\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"hfi_process_sys_property_info\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    match (((*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
        6 => '__kf_sw_1: {
            hfi_process_sys_get_prop_image_version(pkt);
            (*(info)) = { let mut __init: msm_cvp_cb_info = core::mem::zeroed();
__init.response_type = (((268435456 as i32)) as u32);
__init };
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: unknown_prop_id: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"hfi_process_sys_property_info\0".as_ptr()) as *const u8), (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
                        }
                    }
                }
            }
            return ((524 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_hfi_process_msg_packet(mut device_id: u32, mut hdr: *mut core::ffi::c_void, mut info: *mut msm_cvp_cb_info) -> i32 {
    {
    }
    let mut pkt_func: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut msm_cvp_cb_info) -> i32> = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut msm_cvp_cb_info) -> i32>::None);
    let mut msg_hdr: *mut cvp_hal_msg_pkt_hdr = ((hdr) as *mut cvp_hal_msg_pkt_hdr);
    if (((((!(!(info).is_null()))) || ((!(!(msg_hdr).is_null()))))) || ((((*(msg_hdr)).size) < ((((8 as i32)) as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad packet/packet size\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_hfi_process_msg_packet\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Received HFI MSG with type %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (*(msg_hdr)).packet) };
                }
            }
        }
    }
    match (((*(msg_hdr)).packet) as i128) {
        135169 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_event_notify);
            break '__kf_sw_1;
        },
        131073 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_sys_init_done);
            break '__kf_sw_1;
        },
        131078 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_init_done);
            break '__kf_sw_1;
        },
        131082 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_sys_property_info);
            break '__kf_sw_1;
        },
        131079 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_end_done);
            break '__kf_sw_1;
        },
        67244033 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_set_buf_done);
            break '__kf_sw_1;
        },
        67244034 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_rel_buf_done);
            break '__kf_sw_1;
        },
        131084 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_abort_done);
            break '__kf_sw_1;
        },
        67244106 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_flush_done);
            break '__kf_sw_1;
        },
        67244120 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_start_done);
            break '__kf_sw_1;
        },
        67244121 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_stop_done);
            break '__kf_sw_1;
        },
        67244103 => '__kf_sw_1: {
            pkt_func = Some(hfi_process_session_dump_notify);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Use default msg handler: %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (*(msg_hdr)).packet) };
                        }
                    }
                }
            }
            pkt_func = Some(hfi_process_session_cvp_msg);
            break '__kf_sw_1;
        },
    }
    return (if (pkt_func).is_some() { ((pkt_func).unwrap_unchecked())(device_id, hdr, info) } else { ((524 as i32)).wrapping_neg() });
}

