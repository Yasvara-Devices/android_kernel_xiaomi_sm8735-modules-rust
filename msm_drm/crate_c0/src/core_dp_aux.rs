// ===========================================================================
// LAYER 1: Module Core Logic — dp_aux
// Source: qcom/opensource/display-drivers/msm/dp/dp_aux.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t15_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 100
unsafe extern "C" fn dp_aux_hex_dump(mut drm_aux: *mut drm_dp_aux, mut msg: *mut drm_dp_aux_msg) {
    let mut prefix: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut i: i32 = 0 as i32;
    let mut linelen: i32 = 0 as i32;
    let mut remaining: i32 = (((*(msg)).size) as i32);
    let mut rowsize: i32 = (16 as i32);
    let mut linebuf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut aux: *mut dp_aux_private = { {
}
(((((((drm_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    let mut dp_aux: *mut dp_aux = (((&raw mut (*(aux)).dp_aux)) as *mut dp_aux);
    snprintf((((&raw mut (prefix))) as *mut u8), (64u64), ((b"%s %s %4xh(%2zu): \0".as_ptr()) as *const u8), (if ((((((*(msg)).request) as i32)) & ((4 as i32)))) != 0 { ((b"I2C\0".as_ptr()) as *mut u8) } else { ((b"NAT\0".as_ptr()) as *mut u8) }), (if ((((((*(msg)).request) as i32)) & ((1 as i32)))) != 0 { ((b"RD\0".as_ptr()) as *mut u8) } else { ((b"WR\0".as_ptr()) as *mut u8) }), (*(msg)).address, (*(msg)).size);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add(rowsize); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((*(msg)).size))) { break '__kf_loop_1; }
            linelen = { let mut __UNIQUE_ID_x__719: i32 = remaining;
let mut __UNIQUE_ID_y__720: i32 = rowsize;
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
            { let __old = remaining; let __nv = __old.wrapping_sub(rowsize); remaining = __nv; __nv };
            hex_dump_to_buffer(((((((*(msg)).buffer) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((linelen) as u64), rowsize, (1 as i32), (((&raw mut (linebuf))) as *mut u8), (64u64), ((0 as i32)) != 0);
            if (((((*(msg)).size) == ((((1 as i32)) as u64)))) && ((((*(msg)).address) == ((0 as u32))))) {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (prefix))) as *mut u8), (((&raw mut (linebuf))) as *mut u8));
                } else {
                    (0 as i32);
                }
            } else {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[d][%-4d]%s%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (prefix))) as *mut u8), (((&raw mut (linebuf))) as *mut u8));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (prefix))) as *mut u8), (((&raw mut (linebuf))) as *mut u8));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
}

// source line 130
unsafe extern "C" fn dp_aux_get_error(mut aux_error: u32) -> *mut u8 {
    match ((aux_error) as i128) {
        0 => '__kf_sw_1: {
            return ((b"DP_AUX_ERR_NONE\0".as_ptr()) as *mut u8);
        },
        4294967295 => '__kf_sw_1: {
            return ((b"DP_AUX_ERR_ADDR\0".as_ptr()) as *mut u8);
        },
        4294967294 => '__kf_sw_1: {
            return ((b"DP_AUX_ERR_TOUT\0".as_ptr()) as *mut u8);
        },
        4294967293 => '__kf_sw_1: {
            return ((b"DP_AUX_ERR_NACK\0".as_ptr()) as *mut u8);
        },
        4294967292 => '__kf_sw_1: {
            return ((b"DP_AUX_ERR_DEFER\0".as_ptr()) as *mut u8);
        },
        4294967291 => '__kf_sw_1: {
            return ((b"DP_AUX_ERR_NACK_DEFER\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 150
unsafe extern "C" fn dp_aux_write(mut aux: *mut dp_aux_private, mut msg: *mut drm_dp_aux_msg) -> u32 {
    let mut data: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut reg: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut msgdata: *mut u8 = (((*(msg)).buffer) as *mut u8);
    let mut aux_cmd_fifo_len: i32 = (128 as i32);
    let mut i: i32 = (0 as i32);
    let mut dp_aux: *mut dp_aux = (((&raw mut (*(aux)).dp_aux)) as *mut dp_aux);
    if (*(aux)).read {
        len = (((4 as i32)) as u32);
    } else {
        len = (((((*(msg)).size).wrapping_add((((4 as i32)) as u64)))) as u32);
    }
    if ((len) > (((aux_cmd_fifo_len) as u32))) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]buf len error\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]buf len error\n\0".as_ptr()) as *const u8), ((b"dp_aux_write\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as u32);
    }
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((*(msg)).address) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if (*(aux)).read {
        { let __lp = ((((((&raw mut (data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
    }
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((*(msg)).address) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*(msg)).address) & ((((255 as i32)) as u32)));
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((((((*(msg)).size).wrapping_sub((((1 as i32)) as u64)))) & ((((255 as i32)) as u64)))) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (len))) { break '__kf_loop_1; }
            reg = (if ((i) < ((4 as i32))) { (*((((&raw mut (data))) as *mut u32)).wrapping_offset((i) as isize)) } else { (((*(msgdata).wrapping_offset((((i).wrapping_sub((4 as i32)))) as isize))) as u32) });
            reg = ((((reg) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32)));
            if ((i) == ((0 as i32))) {
                { let __old = reg; let __nv = (__old | ((2147483648 as u32))); reg = __nv; __nv };
            }
            (*((*(aux)).catalog)).data = reg;
            (((*((*(aux)).catalog)).write_data).unwrap_unchecked())((*(aux)).catalog);
        }
    }
    (((*((*(aux)).catalog)).clear_trans).unwrap_unchecked())((*(aux)).catalog, ((0 as i32)) != 0);
    (((*((*(aux)).catalog)).clear_hw_interrupts).unwrap_unchecked())((*(aux)).catalog);
    reg = (0 as u32);
    if (!((*(aux)).native)) {
        { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
        if (*(aux)).no_send_addr {
            { let __old = reg; let __nv = (__old | ((((1024 as u64)) as u32))); reg = __nv; __nv };
        }
        if (*(aux)).no_send_stop {
            { let __old = reg; let __nv = (__old | ((((2048 as u64)) as u32))); reg = __nv; __nv };
        }
    }
    { let __old = reg; let __nv = (__old | ((((512 as u64)) as u32))); reg = __nv; __nv };
    (*((*(aux)).catalog)).data = reg;
    (((*((*(aux)).catalog)).write_trans).unwrap_unchecked())((*(aux)).catalog);
    return len;
}

// source line 212
unsafe extern "C" fn dp_aux_cmd_fifo_tx(mut aux: *mut dp_aux_private, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut ret: u32 = (0 as u32);
    let mut len: u32 = (0 as u32);
    let mut timeout: u32 = 0 as u32;
    let mut aux_timeout_ms: i32 = (75 as i32);
    let mut dp_aux: *mut dp_aux = (((&raw mut (*(aux)).dp_aux)) as *mut dp_aux);
    let mut prefix: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    snprintf((((&raw mut (prefix))) as *mut u8), (64u64), ((b"%s %s %4xh(%2zu): \0".as_ptr()) as *const u8), (if ((((((*(msg)).request) as i32)) & ((4 as i32)))) != 0 { ((b"I2C\0".as_ptr()) as *mut u8) } else { ((b"NAT\0".as_ptr()) as *mut u8) }), (if ((((((*(msg)).request) as i32)) & ((1 as i32)))) != 0 { ((b"RD\0".as_ptr()) as *mut u8) } else { ((b"WR\0".as_ptr()) as *mut u8) }), (*(msg)).address, (*(msg)).size);
    reinit_completion((((&raw mut (*(aux)).comp)) as *mut completion));
    len = dp_aux_write(aux, msg);
    if ((len) == ((0 as u32))) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]DP AUX write failed: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (prefix))) as *mut u8));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DP AUX write failed: %s\n\0".as_ptr()) as *const u8), ((b"dp_aux_cmd_fifo_tx\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (prefix))) as *mut u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    timeout = ((wait_for_completion_timeout((((&raw mut (*(aux)).comp)) as *mut completion), ((aux_timeout_ms) as u64))) as u32);
    if (!((timeout) != 0)) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[w][%-4d]aux timeout during [%s]\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (prefix))) as *mut u8));
            }
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dp_aux_cmd_fifo_tx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]aux timeout during [%s]\n\0".as_ptr()) as *const u8), ((b"dp_aux_cmd_fifo_tx\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (prefix))) as *mut u8)) };
}
 };
        }
        return ((110 as i32)).wrapping_neg();
    }
    if (((*(aux)).aux_error_num) == ((0 as u32))) {
        ret = len;
    } else {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[w][%-4d]aux err [%s] during [%s]\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_aux_get_error((*(aux)).aux_error_num), (((&raw mut (prefix))) as *mut u8));
            }
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dp_aux_cmd_fifo_tx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]aux err [%s] during [%s]\n\0".as_ptr()) as *const u8), ((b"dp_aux_cmd_fifo_tx\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_aux_get_error((*(aux)).aux_error_num), (((&raw mut (prefix))) as *mut u8)) };
}
 };
        }
        ret = ((((22 as i32)).wrapping_neg()) as u32);
    }
    return ((ret) as i32);
}

// source line 250
unsafe extern "C" fn dp_aux_cmd_fifo_rx(mut aux: *mut dp_aux_private, mut msg: *mut drm_dp_aux_msg) {
    let mut data: u32 = 0 as u32;
    let mut dp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut actual_i: u32 = 0 as u32;
    let mut len: u32 = (((*(msg)).size) as u32);
    let mut dp_aux: *mut dp_aux = (((&raw mut (*(aux)).dp_aux)) as *mut dp_aux);
    (((*((*(aux)).catalog)).clear_trans).unwrap_unchecked())((*(aux)).catalog, ((1 as i32)) != 0);
    data = (0 as u32);
    { let __old = data; let __nv = (__old | ((2147483648 as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((1 as u64)) as u32))); data = __nv; __nv };
    (*((*(aux)).catalog)).data = data;
    (((*((*(aux)).catalog)).write_data).unwrap_unchecked())((*(aux)).catalog);
    dp = (((*(msg)).buffer) as *mut u8);
    data = (((*((*(aux)).catalog)).read_data).unwrap_unchecked())((*(aux)).catalog);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            data = (((*((*(aux)).catalog)).read_data).unwrap_unchecked())((*(aux)).catalog);
            (*({ let __old = dp; let __nv = (__old).wrapping_offset(1); dp = __nv; __old })) = ((((((data) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            actual_i = ((((data) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)));
            if ((i) != (actual_i)) {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[w][%-4d]Index mismatch: expected %d, found %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, i, actual_i);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Index mismatch: expected %d, found %d\n\0".as_ptr()) as *const u8), ((b"dp_aux_cmd_fifo_rx\0".as_ptr()) as *const u8), (*(get_current())).pid, i, actual_i) };
            }
        }
    }
}

// source line 284
unsafe extern "C" fn dp_aux_native_handler(mut aux: *mut dp_aux_private) {
    let mut isr: u32 = (*((*(aux)).catalog)).isr;
    if (((((isr) as u64)) & ((8 as u64)))) != 0 {
        (*(aux)).aux_error_num = (0 as u32);
    } else {
        if (((((isr) as u64)) & ((64 as u64)))) != 0 {
            (*(aux)).aux_error_num = ((((-1i128) as i32)) as u32);
        } else {
            if (((((isr) as u64)) & ((512 as u64)))) != 0 {
                (*(aux)).aux_error_num = ((((-2i128) as i32)) as u32);
            }
        }
    }
    if (((((isr) as u64)) & ((4096 as u64)))) != 0 {
        (*(aux)).aux_error_num = ((((-3i128) as i32)) as u32);
    }
    if (((((isr) as u64)) & ((134217728 as u64)))) != 0 {
        (*(aux)).aux_error_num = ((((-6i128) as i32)) as u32);
        (((*((*(aux)).catalog)).clear_hw_interrupts).unwrap_unchecked())((*(aux)).catalog);
    }
    complete((((&raw mut (*(aux)).comp)) as *mut completion));
}

// source line 304
unsafe extern "C" fn dp_aux_i2c_handler(mut aux: *mut dp_aux_private) {
    let mut isr: u32 = (*((*(aux)).catalog)).isr;
    if (((((isr) as u64)) & ((8 as u64)))) != 0 {
        if (((((isr) as u64)) & ((2359296 as u64)))) != 0 {
            (*(aux)).aux_error_num = ((((-3i128) as i32)) as u32);
        } else {
            (*(aux)).aux_error_num = (0 as u32);
        }
    } else {
        if (((((isr) as u64)) & ((64 as u64)))) != 0 {
            (*(aux)).aux_error_num = ((((-1i128) as i32)) as u32);
        } else {
            if (((((isr) as u64)) & ((512 as u64)))) != 0 {
                (*(aux)).aux_error_num = ((((-2i128) as i32)) as u32);
            }
        }
        if (((((isr) as u64)) & ((4096 as u64)))) != 0 {
            (*(aux)).aux_error_num = ((((-5i128) as i32)) as u32);
        }
        if (((((isr) as u64)) & ((262144 as u64)))) != 0 {
            (*(aux)).aux_error_num = ((((-3i128) as i32)) as u32);
        }
        if (((((isr) as u64)) & ((2097152 as u64)))) != 0 {
            (*(aux)).aux_error_num = ((((-4i128) as i32)) as u32);
        }
        if (((((isr) as u64)) & ((134217728 as u64)))) != 0 {
            (*(aux)).aux_error_num = ((((-6i128) as i32)) as u32);
            (((*((*(aux)).catalog)).clear_hw_interrupts).unwrap_unchecked())((*(aux)).catalog);
        }
    }
    complete((((&raw mut (*(aux)).comp)) as *mut completion));
}

// source line 333
unsafe extern "C" fn dp_aux_isr(mut dp_aux: *mut dp_aux) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (!(!(dp_aux).is_null())) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_isr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    (((*((*(aux)).catalog)).get_irq).unwrap_unchecked())((*(aux)).catalog, (*(aux)).cmd_busy);
    if (!((*(aux)).cmd_busy)) {
        return;
    }
    if (*(aux)).native {
        dp_aux_native_handler(aux);
    } else {
        dp_aux_i2c_handler(aux);
    }
}

// source line 355
unsafe extern "C" fn dp_aux_reconfig(mut dp_aux: *mut dp_aux) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (!(!(dp_aux).is_null())) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_reconfig\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    (((*((*(aux)).catalog)).update_aux_cfg).unwrap_unchecked())((*(aux)).catalog, (*(aux)).cfg, (((1 as i32)) as u32));
    (((*((*(aux)).catalog)).reset).unwrap_unchecked())((*(aux)).catalog);
}

// source line 371
unsafe extern "C" fn dp_aux_abort_transaction(mut dp_aux: *mut dp_aux, mut abort: bool) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (!(!(dp_aux).is_null())) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_abort_transaction\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    atomic_set((((&raw mut (*(aux)).aborted)) as *mut atomic_t), ((abort) as i32));
}

// source line 385
unsafe extern "C" fn dp_aux_update_offset_and_segment(mut aux: *mut dp_aux_private, mut input_msg: *mut drm_dp_aux_msg) {
    let mut edid_address: u32 = (((80 as i32)) as u32);
    let mut segment_address: u32 = (((48 as i32)) as u32);
    let mut i2c_read: bool = ((((((*(input_msg)).request) as i32)) & ((1 as i32)))) != 0;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((((((((*(aux)).native) as i32)) != 0) || ((((i2c_read) as i32)) != 0))) || ((((((*(input_msg)).address) != (edid_address))) && ((((*(input_msg)).address) != (segment_address)))))) {
        return;
    }
    data = (((*(input_msg)).buffer) as *mut u8);
    if (((*(input_msg)).address) == (segment_address)) {
        (*(aux)).segment = (((*(data))) as u32);
    } else {
        (*(aux)).offset = (((*(data))) as u32);
    }
}

// source line 418
unsafe extern "C" fn dp_aux_transfer_helper(mut aux: *mut dp_aux_private, mut input_msg: *mut drm_dp_aux_msg, mut send_seg: bool) {
    let mut helper_msg: drm_dp_aux_msg = core::mem::zeroed::<drm_dp_aux_msg>();
    let mut message_size: u32 = 0 as u32;
    let mut segment_address: u32 = 0 as u32;
    let mut edid_block_length: u32 = 0 as u32;
    let mut i2c_mot: bool = false;
    let mut i2c_read: bool = false;
    '__lbl_end: {
        message_size = (((16 as i32)) as u32);
        segment_address = (((48 as i32)) as u32);
        edid_block_length = (((128 as i32)) as u32);
        i2c_mot = ((((((*(input_msg)).request) as i32)) & ((4 as i32)))) != 0;
        i2c_read = ((((((*(input_msg)).request) as i32)) & ((1 as i32)))) != 0;
        if (((((!(i2c_mot))) || ((!(i2c_read))))) || ((((*(input_msg)).size) == ((0 as u64))))) {
            return;
        }
        if (((!(({ let __a: u32 = (*(aux)).offset; let __b: u32 = edid_block_length; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || ((!(send_seg)))) {
            break '__lbl_end;
        }
        (*(aux)).read = ((0 as i32)) != 0;
        (*(aux)).cmd_busy = ((1 as i32)) != 0;
        (*(aux)).no_send_addr = ((1 as i32)) != 0;
        (*(aux)).no_send_stop = ((1 as i32)) != 0;
        if ((*(aux)).segment) != 0 {
            memset((((((&raw mut (helper_msg))) as *mut drm_dp_aux_msg)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            (helper_msg).address = segment_address;
            (helper_msg).buffer = (((((&raw mut (*(aux)).segment)) as *mut u32)) as *mut core::ffi::c_void);
            (helper_msg).size = (((1 as i32)) as u64);
            dp_aux_cmd_fifo_tx(aux, (((&raw mut (helper_msg))) as *mut drm_dp_aux_msg));
        }
        memset((((((&raw mut (helper_msg))) as *mut drm_dp_aux_msg)) as *mut core::ffi::c_void), (0 as i32), (24u64));
        (helper_msg).address = (*(input_msg)).address;
        (helper_msg).buffer = (((((&raw mut (*(aux)).offset)) as *mut u32)) as *mut core::ffi::c_void);
        (helper_msg).size = (((1 as i32)) as u64);
        dp_aux_cmd_fifo_tx(aux, (((&raw mut (helper_msg))) as *mut drm_dp_aux_msg));
    } // label: end
    { let __lp = ((&raw mut (*(aux)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(message_size); *__lp = __nv; __nv };
    if (((((*(aux)).offset) == ((((128 as i32)) as u32)))) || ((((*(aux)).offset) == ((((256 as i32)) as u32))))) {
        (*(aux)).segment = (0 as u32);
    }
}

// source line 479
unsafe extern "C" fn dp_aux_transfer_ready(mut aux: *mut dp_aux_private, mut msg: *mut drm_dp_aux_msg, mut send_seg: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut aux_cmd_native_max: i32 = 0 as i32;
    let mut aux_cmd_i2c_max: i32 = 0 as i32;
    let mut dp_aux: *mut dp_aux = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux);
    '__lbl_error: {
        ret = (0 as i32);
        aux_cmd_native_max = (16 as i32);
        aux_cmd_i2c_max = (128 as i32);
        dp_aux = (((&raw mut (*(aux)).dp_aux)) as *mut dp_aux);
        if (atomic_read((((((&raw mut (*(aux)).aborted)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            ret = ((110 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(aux)).native = ((((((*(msg)).request) as i32)) & ((8 as i32)))) != 0;
        if (((((*(msg)).size) == ((0 as u64)))) || ((((*(msg)).buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
            (*(msg)).reply = (((if ((((*(aux)).native) as i32)) != 0 { (0 as i32) } else { (0 as i32) })) as u8);
            break '__lbl_error;
        }
        if ((((((((*(aux)).native) as i32)) != 0) && ((((*(msg)).size) > (((aux_cmd_native_max) as u64)))))) || ((((*(msg)).size) > (((aux_cmd_i2c_max) as u64))))) {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]%s: invalid msg: size(%zu), request(%x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"dp_aux_transfer_ready\0".as_ptr()) as *const u8), (*(msg)).size, (((*(msg)).request) as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: invalid msg: size(%zu), request(%x)\n\0".as_ptr()) as *const u8), ((b"dp_aux_transfer_ready\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"dp_aux_transfer_ready\0".as_ptr()) as *const u8), (*(msg)).size, (((*(msg)).request) as i32)) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        dp_aux_update_offset_and_segment(aux, msg);
        dp_aux_transfer_helper(aux, msg, send_seg);
        (*(aux)).read = ((((((*(msg)).request) as i32)) & ((1 as i32)))) != 0;
        if (*(aux)).read {
            (*(aux)).no_send_addr = ((1 as i32)) != 0;
            (*(aux)).no_send_stop = ((0 as i32)) != 0;
        } else {
            (*(aux)).no_send_addr = ((1 as i32)) != 0;
            (*(aux)).no_send_stop = ((1 as i32)) != 0;
        }
        (*(aux)).cmd_busy = ((1 as i32)) != 0;
    } // label: error
    return ret;
    0 as i32
}

// source line 540
unsafe extern "C" fn dp_aux_transfer(mut drm_aux: *mut drm_dp_aux, mut msg: *mut drm_dp_aux_msg) -> i64 {
    let mut ret: i64 = 0 as i64;
    let mut retry_count: i32 = 0 as i32;
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    '__lbl_unlock_exit: {
        retry_count = (5 as i32);
        aux = { {
}
(((((((drm_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
        mutex_lock((((&raw mut (*(aux)).mutex)) as *mut mutex));
        ret = ((dp_aux_transfer_ready(aux, msg, ((1 as i32)) != 0)) as i64);
        if (ret) != 0 {
            break '__lbl_unlock_exit;
        }
        if (!((*(aux)).cmd_busy)) {
            ret = (((*(msg)).size) as i64);
            break '__lbl_unlock_exit;
        }
        ret = ((dp_aux_cmd_fifo_tx(aux, msg)) as i64);
        if ((((ret) < ((0 as i64)))) && ((!((atomic_read((((((&raw mut (*(aux)).aborted)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
            { let __lp = ((&raw mut (*(aux)).retry_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (!(({ let __a: u32 = (*(aux)).retry_cnt; let __b: u32 = ((retry_count) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                (((*((*(aux)).catalog)).update_aux_cfg).unwrap_unchecked())((*(aux)).catalog, (*(aux)).cfg, (((1 as i32)) as u32));
            }
            (((*((*(aux)).catalog)).reset).unwrap_unchecked())((*(aux)).catalog);
            break '__lbl_unlock_exit;
        } else {
            if ((ret) < ((0 as i64))) {
                break '__lbl_unlock_exit;
            }
        }
        if (((*(aux)).aux_error_num) == ((0 as u32))) {
            if (*(aux)).read {
                dp_aux_cmd_fifo_rx(aux, msg);
            }
            dp_aux_hex_dump(drm_aux, msg);
            (*(msg)).reply = (((if ((((*(aux)).native) as i32)) != 0 { (0 as i32) } else { (0 as i32) })) as u8);
        } else {
            (*(msg)).reply = (((if ((((*(aux)).native) as i32)) != 0 { (2 as i32) } else { (8 as i32) })) as u8);
        }
        ret = (((*(msg)).size) as i64);
        (*(aux)).retry_cnt = (0 as u32);
    } // label: unlock_exit
    (*(aux)).cmd_busy = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(aux)).mutex)) as *mut mutex));
    return ret;
    0 as i64
}

// source line 595
unsafe extern "C" fn dp_aux_bridge_transfer(mut drm_aux: *mut drm_dp_aux, mut msg: *mut drm_dp_aux_msg) -> i64 {
    let mut aux: *mut dp_aux_private = { {
}
(((((((drm_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    let mut size: i64 = 0 as i64;
    if (*(aux)).bridge_in_transfer {
        size = dp_aux_transfer(drm_aux, msg);
    } else {
        (*(aux)).bridge_in_transfer = ((1 as i32)) != 0;
        size = (((*((*(aux)).aux_bridge)).transfer).unwrap_unchecked())((*(aux)).aux_bridge, drm_aux, msg);
        (*(aux)).bridge_in_transfer = ((0 as i32)) != 0;
        dp_aux_hex_dump(drm_aux, msg);
    }
    return size;
}

// source line 615
unsafe extern "C" fn dp_aux_transfer_debug(mut drm_aux: *mut drm_dp_aux, mut msg: *mut drm_dp_aux_msg) -> i64 {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    let mut size: i64 = 0 as i64;
    let mut aborted: i32 = 0 as i32;
    '__lbl_end: {
        aux = { {
}
(((((((drm_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
        mutex_lock((((&raw mut (*(aux)).mutex)) as *mut mutex));
        aborted = atomic_read((((((&raw mut (*(aux)).aborted)) as *mut atomic_t)) as *const atomic_t));
        mutex_unlock((((&raw mut (*(aux)).mutex)) as *mut mutex));
        if (aborted) != 0 {
            size = ((((110 as i32)).wrapping_neg()) as i64);
            break '__lbl_end;
        }
        if (*(aux)).sim_in_transfer {
            if ((!((*(aux)).aux_bridge).is_null()) && (((*((*(aux)).aux_bridge)).transfer).is_some())) {
                size = dp_aux_bridge_transfer(drm_aux, msg);
            } else {
                size = dp_aux_transfer(drm_aux, msg);
            }
        } else {
            (*(aux)).sim_in_transfer = ((1 as i32)) != 0;
            size = (((*((*(aux)).sim_bridge)).transfer).unwrap_unchecked())((*(aux)).sim_bridge, drm_aux, msg);
            (*(aux)).sim_in_transfer = ((0 as i32)) != 0;
            dp_aux_hex_dump(drm_aux, msg);
        }
    } // label: end
    return size;
    0 as i64
}

// source line 647
unsafe extern "C" fn dp_aux_reset_phy_config_indices(mut aux_cfg: *mut dp_aux_cfg) {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            ((*(aux_cfg).wrapping_offset((i) as isize))).current_index = (0 as u32);
        }
    }
}

// source line 655
unsafe extern "C" fn dp_aux_init(mut dp_aux: *mut dp_aux, mut aux_cfg: *mut dp_aux_cfg) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (((!(!(dp_aux).is_null()))) || ((!(!(aux_cfg).is_null())))) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    if (*(aux)).enabled {
        return;
    }
    dp_aux_reset_phy_config_indices(aux_cfg);
    (((*((*(aux)).catalog)).setup).unwrap_unchecked())((*(aux)).catalog, aux_cfg);
    (((*((*(aux)).catalog)).reset).unwrap_unchecked())((*(aux)).catalog);
    (((*((*(aux)).catalog)).enable).unwrap_unchecked())((*(aux)).catalog, ((1 as i32)) != 0);
    atomic_set((((&raw mut (*(aux)).aborted)) as *mut atomic_t), (0 as i32));
    (*(aux)).retry_cnt = (0 as u32);
    (*(aux)).enabled = ((1 as i32)) != 0;
}

// source line 678
unsafe extern "C" fn dp_aux_deinit(mut dp_aux: *mut dp_aux) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (!(!(dp_aux).is_null())) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    if (!((*(aux)).enabled)) {
        return;
    }
    atomic_set((((&raw mut (*(aux)).aborted)) as *mut atomic_t), (1 as i32));
    (((*((*(aux)).catalog)).enable).unwrap_unchecked())((*(aux)).catalog, ((0 as i32)) != 0);
    (*(aux)).enabled = ((0 as i32)) != 0;
}

// source line 697
unsafe extern "C" fn dp_aux_register(mut dp_aux: *mut dp_aux, mut drm_dev: *mut drm_device) -> i32 {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = (0 as i32);
        if (!(!(dp_aux).is_null())) {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_register\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
        ((*(aux)).drm_aux).name = ((b"sde_dp_aux\0".as_ptr()) as *const u8);
        ((*(aux)).drm_aux).dev = (*(aux)).dev;
        ((*(aux)).drm_aux).transfer = Some(dp_aux_transfer);
        ((*(aux)).drm_aux).drm_dev = drm_dev;
        atomic_set((((&raw mut (*(aux)).aborted)) as *mut atomic_t), (1 as i32));
        ret = drm_dp_aux_register((((&raw mut (*(aux)).drm_aux)) as *mut drm_dp_aux));
        if (ret) != 0 {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]%s: failed to register drm aux: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"dp_aux_register\0".as_ptr()) as *const u8), ret);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: failed to register drm aux: %d\n\0".as_ptr()) as *const u8), ((b"dp_aux_register\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"dp_aux_register\0".as_ptr()) as *const u8), ret) };
            }
            break '__lbl_exit;
        }
        (*(dp_aux)).drm_aux = (((&raw mut (*(aux)).drm_aux)) as *mut drm_dp_aux);
        if ((!((*(aux)).aux_bridge).is_null()) && (((*((*(aux)).aux_bridge)).transfer).is_some())) {
            ((*(aux)).drm_aux).transfer = Some(dp_aux_bridge_transfer);
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 731
unsafe extern "C" fn dp_aux_deregister(mut dp_aux: *mut dp_aux) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (!(!(dp_aux).is_null())) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_deregister\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    drm_dp_aux_unregister((((&raw mut (*(aux)).drm_aux)) as *mut drm_dp_aux));
}

// source line 744
unsafe extern "C" fn dp_aux_set_sim_mode(mut dp_aux: *mut dp_aux, mut sim_bridge: *mut dp_aux_bridge) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (!(!(dp_aux).is_null())) {
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_set_sim_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    mutex_lock((((&raw mut (*(aux)).mutex)) as *mut mutex));
    (*(aux)).sim_bridge = sim_bridge;
    if !(sim_bridge).is_null() {
        atomic_set((((&raw mut (*(aux)).aborted)) as *mut atomic_t), (0 as i32));
        ((*(aux)).drm_aux).transfer = Some(dp_aux_transfer_debug);
    } else {
        if ((!((*(aux)).aux_bridge).is_null()) && (((*((*(aux)).aux_bridge)).transfer).is_some())) {
            ((*(aux)).drm_aux).transfer = Some(dp_aux_bridge_transfer);
        } else {
            ((*(aux)).drm_aux).transfer = Some(dp_aux_transfer);
        }
    }
    mutex_unlock((((&raw mut (*(aux)).mutex)) as *mut mutex));
}

// source line 773
unsafe extern "C" fn dp_aux_configure_fsa_switch(mut dp_aux: *mut dp_aux, mut enable: bool, mut orientation: i32) -> i32 {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    let mut rc: i32 = 0 as i32;
    let mut event: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        event = (((3 as i32)) as u32);
        if (!(!(dp_aux).is_null())) {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_configure_fsa_switch\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
        if (!(!((*(aux)).aux_switch_node).is_null())) {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[d][%-4d]undefined fsa4480 handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]undefined fsa4480 handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if enable {
            match ((orientation) as i128) {
                1 => '__kf_sw_1: {
                    event = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    event = (((2 as i32)) as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    {
                        if !(dp_aux).is_null() {
                            ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid orientation\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid orientation\n\0".as_ptr()) as *const u8), ((b"dp_aux_configure_fsa_switch\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                },
            }
        }
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[d][%-4d]enable=%d, orientation=%d, event=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((enable) as i32), orientation, event);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enable=%d, orientation=%d, event=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((enable) as i32), orientation, event);
                } else {
                    (0 as i32);
                }
            }
        }
        rc = fsa4480_switch_event((*(aux)).aux_switch_node, event);
        if (rc) != 0 {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]failed to configure fsa4480 i2c device (%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to configure fsa4480 i2c device (%d)\n\0".as_ptr()) as *const u8), ((b"dp_aux_configure_fsa_switch\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 822
unsafe extern "C" fn dp_aux_configure_wcd_switch(mut dp_aux: *mut dp_aux, mut enable: bool, mut orientation: i32) -> i32 {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    let mut rc: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut event: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        status = (0 as u32);
        event = (((1 as i32)) as u32);
        if (!(!(dp_aux).is_null())) {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_configure_wcd_switch\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
        if (!(!((*(aux)).aux_switch_node).is_null())) {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[d][%-4d]undefined wcd939x switch handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]undefined wcd939x switch handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((((*(aux)).switch_enable) as i32)) == (((enable) as i32)))) && ((((*(aux)).switch_orientation) == (orientation)))) {
            break '__lbl_end;
        }
        if enable {
            status = (((1 as i32)) as u32);
            match ((orientation) as i128) {
                1 => '__kf_sw_1: {
                    event = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    event = (((2 as i32)) as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    {
                        if !(dp_aux).is_null() {
                            ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid orientation\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid orientation\n\0".as_ptr()) as *const u8), ((b"dp_aux_configure_wcd_switch\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                },
            }
        }
        {
            if !(dp_aux).is_null() {
                ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[d][%-4d]enable=%d, orientation=%d, event=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((enable) as i32), orientation, event);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enable=%d, orientation=%d, event=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((enable) as i32), orientation, event);
                } else {
                    (0 as i32);
                }
            }
        }
        rc = wcd_usbss_switch_update(event, status);
        if (rc) != 0 {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]failed to configure wcd939x i2c device (%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to configure wcd939x i2c device (%d)\n\0".as_ptr()) as *const u8), ((b"dp_aux_configure_wcd_switch\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
        } else {
            (*(aux)).switch_enable = enable;
            (*(aux)).switch_orientation = orientation;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_aux_get(mut dev: *mut device, mut catalog: *mut dp_catalog_aux, mut parser: *mut dp_parser, mut aux_switch: *mut device_node, mut aux_bridge: *mut dp_aux_bridge, mut ipc_log_context: *mut core::ffi::c_void, mut switch_type: u32) -> *mut dp_aux {
    let mut rc: i32 = 0 as i32;
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    let mut dp_aux: *mut dp_aux = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        rc = (0 as i32);
        dp_aux = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux);
        if (((!(!(catalog).is_null()))) || ((!(!(parser).is_null())))) {
            {
                if !(dp_aux).is_null() {
                    ipc_log_string((*(dp_aux)).ipc_log_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_aux_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        aux = ((devm_kzalloc(dev, (1648u64), (3264 as u32))) as *mut dp_aux_private);
        if (!(!(aux).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        init_completion((((&raw mut (*(aux)).comp)) as *mut completion));
        (*(aux)).cmd_busy = ((0 as i32)) != 0;
        {
            __mutex_init((((&raw mut (*(aux)).mutex)) as *mut mutex), ((b"&aux->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*(aux)).dev = dev;
        (*(aux)).catalog = catalog;
        (*(aux)).cfg = (((&raw mut (*(parser)).aux_cfg)) as *mut dp_aux_cfg);
        (*(aux)).aux_switch_node = aux_switch;
        (*(aux)).aux_bridge = aux_bridge;
        dp_aux = (((&raw mut (*(aux)).dp_aux)) as *mut dp_aux);
        (*(aux)).retry_cnt = (0 as u32);
        (*(aux)).switch_orientation = ((1 as i32)).wrapping_neg();
        (*(dp_aux)).isr = Some(dp_aux_isr);
        (*(dp_aux)).init = Some(dp_aux_init);
        (*(dp_aux)).deinit = Some(dp_aux_deinit);
        (*(dp_aux)).drm_aux_register = Some(dp_aux_register);
        (*(dp_aux)).drm_aux_deregister = Some(dp_aux_deregister);
        (*(dp_aux)).reconfig = Some(dp_aux_reconfig);
        (*(dp_aux)).abort = Some(dp_aux_abort_transaction);
        (*(dp_aux)).set_sim_mode = Some(dp_aux_set_sim_mode);
        (*(dp_aux)).ipc_log_context = ipc_log_context;
        if ((switch_type) != ((0 as u32))) {
            if ((switch_type) == ((((1 as i32)) as u32))) {
                (*(dp_aux)).switch_configure = Some(dp_aux_configure_fsa_switch);
                (*(dp_aux)).switch_register_notifier = Some(fsa4480_reg_notifier);
                (*(dp_aux)).switch_unregister_notifier = Some(fsa4480_unreg_notifier);
            }
            if ((switch_type) == ((((2 as i32)) as u32))) {
                (*(dp_aux)).switch_configure = Some(dp_aux_configure_wcd_switch);
                (*(dp_aux)).switch_register_notifier = Some(wcd_usbss_reg_notifier);
                (*(dp_aux)).switch_unregister_notifier = Some(wcd_usbss_unreg_notifier);
            }
        }
        return dp_aux;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_aux);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux)
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_aux_put(mut dp_aux: *mut dp_aux) {
    let mut aux: *mut dp_aux_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_private);
    if (!(!(dp_aux).is_null())) {
        return;
    }
    aux = { {
}
(((((((dp_aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_private) };
    mutex_destroy((((&raw mut (*(aux)).mutex)) as *mut mutex));
    devm_kfree((*(aux)).dev, ((aux) as *const core::ffi::c_void));
}

