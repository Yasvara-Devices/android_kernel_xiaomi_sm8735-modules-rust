// ===========================================================================
// LAYER 1: Module Core Logic — wlan_qct_sys
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/src/wlan_qct_sys.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_stop_evt: qdf_evt = unsafe { core::mem::zeroed() };
}
use __globals::g_stop_evt;

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_build_message_header(mut msg_id: u32, mut msg: *mut scheduler_msg) -> u32 {
    (*(msg)).r#type = ((msg_id) as u16);
    (*(msg)).reserved = (((64206 as i32)) as u16);
    return (0 as u32);
}

// source line 60
unsafe extern "C" fn umac_stop_complete_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut stop_evt: *mut qdf_evt = (((*(msg)).bodyptr) as *mut qdf_evt);
    let mut qdf_status: u32 = qdf_event_set(stop_evt);
    {
        if (!((((0 as u32)) == (qdf_status)))) {
        }
    }
    return qdf_status;
}

// source line 76
#[inline(always)]
unsafe extern "C" fn umac_stop_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    return (0 as u32);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn umac_stop() -> u32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut umac_stop_msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    qdf_status = qdf_event_create((((&raw mut (g_stop_evt))) as *mut qdf_evt));
    if (!((((0 as u32)) == (qdf_status)))) {
        return qdf_status;
    }
    sys_build_message_header((((4 as i32)) as u32), (((&raw mut (umac_stop_msg))) as *mut scheduler_msg));
    (umac_stop_msg).callback = Some(umac_stop_complete_cb);
    (umac_stop_msg).bodyptr = (((((&raw mut (g_stop_evt))) as *mut qdf_evt)) as *mut core::ffi::c_void);
    (umac_stop_msg).flush_callback = Some(umac_stop_flush_cb);
    qdf_status = scheduler_post_message_debug((((55 as i32)) as u32), (((55 as i32)) as u32), (((55 as i32)) as u32), (((&raw mut (umac_stop_msg))) as *mut scheduler_msg), (110 as i32), ((b"umac_stop\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_status = (((7 as i32)) as u32);
    }
    qdf_status = qdf_wait_single_event((((&raw mut (g_stop_evt))) as *mut qdf_evt), (((30000 as i32)) as u32));
    {
        if (!((((0 as u32)) == (qdf_status)))) {
        }
    }
    qdf_status = qdf_event_destroy((((&raw mut (g_stop_evt))) as *mut qdf_evt));
    {
        if (!((((0 as u32)) == (qdf_status)))) {
        }
    }
    return qdf_status;
}

// source line 131
unsafe extern "C" fn sys_mc_process_msg(mut pMsg: *mut scheduler_msg) -> u32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    if (!(!(pMsg).is_null())) {
        qdf_trace_msg((((55 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer to struct scheduler_msg\0".as_ptr()) as *const u8), ((b"sys_mc_process_msg\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if (((64206 as i32)) == ((((*(pMsg)).reserved) as i32))) {
        match (((((*(pMsg)).r#type) as i32)) as i128) {
            4 => '__kf_sw_1: {
                qdf_trace_msg((((55 as i32)) as u32), (((2 as i32)) as u32), ((b"Processing SYS MC STOP\0".as_ptr()) as *const u8));
                mac_handle = ((__cds_get_context((((53 as i32)) as u32), ((b"sys_mc_process_msg\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
                if (!(!(mac_handle).is_null())) {
                    break '__kf_sw_1;
                }
                qdf_status = sme_stop(mac_handle);
                {
                    if (!((((0 as u32)) == (qdf_status)))) {
                    }
                }
                qdf_status = mac_stop(mac_handle);
                {
                    if (!((((0 as u32)) == (qdf_status)))) {
                    }
                }
                qdf_status = (((*(pMsg)).callback).unwrap_unchecked())(pMsg);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if ((*(pMsg)).callback).is_some() {
                    qdf_status = (((*(pMsg)).callback).unwrap_unchecked())(pMsg);
                }
                __qdf_mem_free((*(pMsg)).bodyptr);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((55 as i32)) as u32), (((2 as i32)) as u32), ((b"Unknown message type msgType= %d [0x%08x]\0".as_ptr()) as *const u8), (((*(pMsg)).r#type) as i32), (((*(pMsg)).r#type) as i32));
                break '__kf_sw_1;
            },
        }
    } else {
        qdf_trace_msg((((55 as i32)) as u32), (((2 as i32)) as u32), ((b"Rx SYS unknown MC msgtype= %d [0x%08X]\0".as_ptr()) as *const u8), (((*(pMsg)).r#type) as i32), (((*(pMsg)).r#type) as i32));
        {
            {
            }
        }
        qdf_status = (((7 as i32)) as u32);
        if !((*(pMsg)).bodyptr).is_null() {
            __qdf_mem_free((*(pMsg)).bodyptr);
        }
    }
    return qdf_status;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_mc_process_handler(mut msg: *mut scheduler_msg) -> u32 {
    return sys_mc_process_msg(msg);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_process_mmh_msg(mut mac: *mut mac_context, mut msg: *mut scheduler_msg) {
    let mut dest_module: u32 = (((55 as i32)) as u32);
    if (!(!(msg).is_null())) {
        {
            {
            }
        }
        return;
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        5121 => '__kf_sw_1: {
            dest_module = (((53 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if (((((((*(msg)).r#type) as i32)) >= ((5120 as i32)))) && ((((((*(msg)).r#type) as i32)) <= ((5299 as i32))))) {
                dest_module = (((52 as i32)) as u32);
                break '__kf_sw_1;
            }
            qdf_trace_msg((((55 as i32)) as u32), (((2 as i32)) as u32), ((b"Message of ID %d is not yet handled by SYS\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            {
                {
                }
            }
        },
    }
    if (((0 as u32)) != (scheduler_post_message_debug((((55 as i32)) as u32), (((55 as i32)) as u32), dest_module, msg, (231 as i32), ((b"sys_process_mmh_msg\0".as_ptr()) as *const u8)))) {
        __qdf_mem_free((*(msg)).bodyptr);
    }
}

