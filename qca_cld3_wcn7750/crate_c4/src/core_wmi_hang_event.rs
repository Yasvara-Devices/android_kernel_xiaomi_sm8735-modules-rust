// ===========================================================================
// LAYER 1: Module Core Logic — wmi_hang_event
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_hang_event.c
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
    pub static mut wmi_recovery_notifier: qdf_notif_block = unsafe { { let mut __init: qdf_notif_block = core::mem::zeroed();
__init.notif_block.notifier_call = Some(wmi_recovery_notifier_call);
__init } };
}
use __globals::wmi_recovery_notifier;

// source line 33
unsafe extern "C" fn wmi_log_history(mut block: *mut notifier_block, mut data: *mut core::ffi::c_void, mut wmi_history: u8) {
    let mut notif_block: *mut qdf_notif_block = { {
}
(((((((block) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_notif_block) };
    let mut wmi_hang_data: *mut qdf_notifer_data = ((data) as *mut qdf_notifer_data);
    let mut nread: i32 = 0 as i32;
    let mut pos: i32 = 0 as i32;
    let mut total_len: i32 = 0 as i32;
    let mut wmi_ring_size: u32 = (((1 as i32)) as u32);
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    let mut wmi_evt: *mut wmi_event_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_event_debug);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_log_buf_t);
    let mut cmd: *mut wmi_hang_data_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hang_data_fixed_param);
    let mut wmi_cmd: *mut wmi_command_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_command_debug);
    let mut wmi_buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(wmi_hang_data).is_null())) {
        return;
    }
    wmi_handle = (((*(notif_block)).priv_data) as *mut wmi_unified);
    if (!(!(wmi_handle).is_null())) {
        return;
    }
    if ((((wmi_history) as i32)) == ((0 as i32))) {
        wmi_log = (((&raw mut ((*(wmi_handle)).log_info).wmi_event_log_buf_info)) as *mut wmi_log_buf_t);
    } else {
        wmi_log = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_log_buf_info)) as *mut wmi_log_buf_t);
    }
    total_len = (((18u64)) as i32);
    if (((*(wmi_log)).length) <= (wmi_ring_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_ring_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_ring_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        if (((((*(wmi_hang_data)).offset).wrapping_add(((total_len) as u32)))) > ((((195 as i32)) as u32))) {
            return;
        }
        match ((((wmi_history) as i32)) as i128) {
            0 => '__kf_sw_2: {
                wmi_buf_ptr = ((*(wmi_hang_data)).hang_data).wrapping_offset(((*(wmi_hang_data)).offset) as isize);
                cmd = ((wmi_buf_ptr) as *mut wmi_hang_data_fixed_param);
                (*((((&raw mut (*(cmd)).tlv_header)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((1040 as i32)) as u16);
                wmi_evt = (((((((*(wmi_log)).buf) as *mut wmi_event_debug)).wrapping_offset((pos) as isize))) as *mut wmi_event_debug);
                core::ptr::write_unaligned(((&raw mut (*(cmd)).event)) as *mut u32, (*(wmi_evt)).event);
                qdf_log_timestamp_to_secs((*(wmi_evt)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
                core::ptr::write_unaligned(((&raw mut (*(cmd)).time)) as *mut u64, secs);
                core::ptr::write_unaligned(((&raw mut (*(cmd)).data)) as *mut u32, (*((((&raw mut (*(wmi_evt)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                wmi_buf_ptr = ((*(wmi_hang_data)).hang_data).wrapping_offset(((*(wmi_hang_data)).offset) as isize);
                cmd = ((wmi_buf_ptr) as *mut wmi_hang_data_fixed_param);
                (*((((&raw mut (*(cmd)).tlv_header)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((1296 as i32)) as u16);
                wmi_cmd = (((((((*(wmi_log)).buf) as *mut wmi_command_debug)).wrapping_offset((pos) as isize))) as *mut wmi_command_debug);
                core::ptr::write_unaligned(((&raw mut (*(cmd)).event)) as *mut u32, (*(wmi_cmd)).command);
                qdf_log_timestamp_to_secs((*(wmi_cmd)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
                core::ptr::write_unaligned(((&raw mut (*(cmd)).time)) as *mut u64, secs);
                core::ptr::write_unaligned(((&raw mut (*(cmd)).data)) as *mut u32, (*((((&raw mut (*(wmi_cmd)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                break '__kf_sw_2;
            },
            _ => {}
        }
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_ring_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
        { let __lp = ((&raw mut (*(wmi_hang_data)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((total_len) as u32)); *__lp = __nv; __nv };
    }
}

// source line 114
unsafe extern "C" fn wmi_recovery_notifier_call(mut block: *mut notifier_block, mut state: u64, mut data: *mut core::ffi::c_void) -> i32 {
    wmi_log_history(block, data, (0 as u8));
    wmi_log_history(block, data, (((1 as i32)) as u8));
    return (1 as i32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_hang_event_notifier_register(mut wmi_hdl: *mut wmi_unified) -> u32 {
    (wmi_recovery_notifier).priv_data = ((wmi_hdl) as *mut core::ffi::c_void);
    return qdf_hang_event_register_notifier((((&raw mut (wmi_recovery_notifier))) as *mut qdf_notif_block));
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_hang_event_notifier_unregister() -> u32 {
    return qdf_hang_event_unregister_notifier((((&raw mut (wmi_recovery_notifier))) as *mut qdf_notif_block));
}

