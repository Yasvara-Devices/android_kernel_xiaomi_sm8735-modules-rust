// ===========================================================================
// LAYER 1: Module Core Logic — cam_common_util
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_common_util.c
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
    pub static mut g_minidump_dev_info: cam_common_mini_dump_dev_info = unsafe { core::mem::zeroed() };
    pub static mut g_inject_evt_info: cam_common_inject_evt_info = unsafe { core::mem::zeroed() };
    pub static mut timeout_multiplier: u32 = (((1 as i32)) as u32);
    pub static __param_str_timeout_multiplier: [u8; 19] = [116u8, 105u8, 109u8, 101u8, 111u8, 117u8, 116u8, 95u8, 109u8, 117u8, 108u8, 116u8, 105u8, 112u8, 108u8, 105u8, 101u8, 114u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_timeout_multiplier: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_timeout_multiplier))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (timeout_multiplier))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static mut cam_common_md_notify_blk: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(cam_common_md_notify_handler);
__init.priority = (((2147483647 as u32)) as i32);
__init } };
    pub static cam_common_evt_inject: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(cam_common_evt_inject_set);
__init.get = Some(cam_common_evt_inject_get);
__init } };
    pub static __param_str_cam_event_inject: [u8; 17] = [99u8, 97u8, 109u8, 95u8, 101u8, 118u8, 101u8, 110u8, 116u8, 95u8, 105u8, 110u8, 106u8, 101u8, 99u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cam_event_inject: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_cam_event_inject))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (cam_common_evt_inject))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
}
use __globals::g_minidump_dev_info;
use __globals::g_inject_evt_info;
use __globals::timeout_multiplier;
use __globals::__param_str_timeout_multiplier;
use __globals::__param_timeout_multiplier;
use __globals::cam_common_md_notify_blk;
use __globals::cam_common_evt_inject;
use __globals::__param_str_cam_event_inject;
use __globals::__param_cam_event_inject;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_common_mem_kdup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_common_mem_kdup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_common_mem_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_common_mem_free ; .previous");

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_util_get_string_index(mut strings: *mut *const u8, mut num_strings: u32, mut matching_string: *const u8, mut index: *mut u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_strings))) { break '__kf_loop_1; }
            if !(strnstr((*(strings).wrapping_offset((i) as isize)), matching_string, strlen((*(strings).wrapping_offset((i) as isize))))).is_null() {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_common_util_get_string_index\0".as_ptr()) as *const u8), (43 as i32), ((b"matched %s : %d\n\0".as_ptr()) as *const u8), matching_string, i);
 };
}
 };
                (*(index)) = ((i) as u32);
                return (0 as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_util_remove_duplicate_arr(mut arr: *mut i32, mut num: u32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut wr_idx: u32 = (((1 as i32)) as u32);
    if (!(!(arr).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_util_remove_duplicate_arr\0".as_ptr()) as *const u8), (58 as i32), ((b"Null input array\0".as_ptr()) as *const u8));
 };
        return (0 as u32);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (wr_idx))) { break '__kf_loop_2; }
                    if (((*(arr).wrapping_offset((i) as isize))) == ((*(arr).wrapping_offset((j) as isize)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as u32)) == (wr_idx)) {
                (*(arr).wrapping_offset(({ let __old = wr_idx; let __nv = (__old).wrapping_add(1); wr_idx = __nv; __old }) as isize)) = (*(arr).wrapping_offset((i) as isize));
            }
        }
    }
    return wr_idx;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_wait_for_completion_timeout(mut complete: *mut completion, mut timeout_jiffies: u64) -> u64 {
    let mut wait_jiffies: u64 = 0 as u64;
    let mut rem_jiffies: u64 = 0 as u64;
    if (!(!(complete).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_wait_for_completion_timeout\0".as_ptr()) as *const u8), (82 as i32), ((b"Null complete pointer\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    if ((timeout_multiplier) < ((((1 as i32)) as u32))) {
        timeout_multiplier = (((1 as i32)) as u32);
    }
    wait_jiffies = ((timeout_jiffies).wrapping_mul(((timeout_multiplier) as u64)));
    rem_jiffies = wait_for_completion_timeout(complete, wait_jiffies);
    return rem_jiffies;
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_read_poll_timeout(mut addr: *mut core::ffi::c_void, mut delay: u64, mut timeout: u64, mut mask: u32, mut check_val: u32, mut status: *mut u32) -> i32 {
    let mut wait_time_us: u64 = 0 as u64;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(addr).is_null()))) || ((!(!(status).is_null())))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_read_poll_timeout\0".as_ptr()) as *const u8), (108 as i32), ((b"Invalid param addr: %pK status: %pK\0".as_ptr()) as *const u8), addr, status);
 };
        return rc;
    }
    if ((timeout_multiplier) < ((((1 as i32)) as u32))) {
        timeout_multiplier = (((1 as i32)) as u32);
    }
    wait_time_us = ((timeout).wrapping_mul(((timeout_multiplier) as u64)));
    if (((0 as i32)) == (((cam_presil_mode_enabled()) as i32))) {
        rc = { let mut __timeout_us: u64 = wait_time_us;
let mut __sleep_us: u64 = delay;
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        (*(status)) = readl(((addr) as *const core::ffi::c_void));
        if (((((*(status))) & (mask))) == (check_val)) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
    } else {
        rc = cam_presil_readl_poll_timeout(addr, mask, (({ let __a: u64 = wait_time_us; let __b: u64 = (((12000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32), (20 as i32));
    }
    return rc;
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_modify_timer(mut timer: *mut timer_list, mut timeout_val: i32) -> i32 {
    if (!(!(timer).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_modify_timer\0".as_ptr()) as *const u8), (131 as i32), ((b"Invalid reference to system timer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((timeout_multiplier) < ((((1 as i32)) as u32))) {
        timeout_multiplier = (((1 as i32)) as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_common_modify_timer\0".as_ptr()) as *const u8), (139 as i32), ((b"Starting timer to fire in %d ms. (jiffies=%lu)\n\0".as_ptr()) as *const u8), ((((timeout_val) as u32)).wrapping_mul(timeout_multiplier)), core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64));
 };
}
 };
    mod_timer(timer, ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(((((timeout_val) as u32)).wrapping_mul(timeout_multiplier))))));
    return (0 as i32);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_util_thread_switch_delay_detect(mut wq_name: *mut u8, mut state: *const u8, mut cb: *mut core::ffi::c_void, mut scheduled_time: i64, mut threshold: u32) {
    let mut diff: u64 = 0 as u64;
    let mut cur_time: i64 = 0 as i64;
    let mut cur_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut scheduled_ts: timespec64 = core::mem::zeroed::<timespec64>();
    cur_time = ktime_get();
    diff = ((ktime_ms_delta(cur_time, scheduled_time)) as u64);
    if ((diff) > (((threshold) as u64))) {
        scheduled_ts = ns_to_timespec64(scheduled_time);
        cur_ts = ns_to_timespec64(cur_time);
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (5 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_common_util_thread_switch_delay_detect\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (17 as i32), (2 as i32), ((b"cam_common_util_thread_switch_delay_detect\0".as_ptr()) as *const u8), (166 as i32), ((b"%s cb: %ps delay in %s detected %ld:%06ld cur %ld:%06ld\ndiff %ld: threshold %d\0".as_ptr()) as *const u8), wq_name, cb, state, (scheduled_ts).tv_sec, { let __a: i64 = (scheduled_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (cur_ts).tv_sec, { let __a: i64 = (cur_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, diff, threshold);
 };
 };
    }
}

// source line 171
unsafe extern "C" fn cam_common_mini_dump_handler(mut dst: *mut core::ffi::c_void, mut len: u64) {
    let mut i: i32 = 0 as i32;
    let mut waddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bytes_written: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut md: *mut cam_common_mini_dump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_mini_dump_data);
    '__lbl_nomem: {
        i = (0 as i32);
        bytes_written = (0 as u64);
        remain_len = len;
        if ((len) < ((192u64))) {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_common_mini_dump_handler\0".as_ptr()) as *const u8), (180 as i32), ((b"Insufficient len %lu\0".as_ptr()) as *const u8), len);
 };
            return;
        }
        md = ((dst) as *mut cam_common_mini_dump_data);
        waddr = (((md) as *mut u8)).wrapping_offset(((192u64)) as isize);
        { let __old = remain_len; let __nv = __old.wrapping_sub((192u64)); remain_len = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (g_minidump_dev_info).dump_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, *mut core::ffi::c_void) -> u64>)).wrapping_offset((i) as isize))).is_some())) {
                    continue '__kf_loop_1;
                }
                memcpy((((((((((&raw mut (*(md)).name)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (g_minidump_dev_info).name)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)) as *const core::ffi::c_void), strlen((((((((((&raw mut (g_minidump_dev_info).name)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)) as *const u8)));
                (*((((&raw mut (*(md)).waddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = ((waddr) as *mut core::ffi::c_void);
                bytes_written = (((*((((&raw mut (g_minidump_dev_info).dump_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, *mut core::ffi::c_void) -> u64>)).wrapping_offset((i) as isize))).unwrap_unchecked())(((waddr) as *mut core::ffi::c_void), remain_len, (*((((&raw mut (g_minidump_dev_info).priv_data)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)));
                (*((((&raw mut (*(md)).size)) as *mut u64)).wrapping_offset((i) as isize)) = bytes_written;
                if ((bytes_written) >= (len)) {
                    { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_common_mini_dump_handler\0".as_ptr()) as *const u8), (199 as i32), ((b"No more space to dump\0".as_ptr()) as *const u8));
 };
                    break '__lbl_nomem;
                }
                { let __old = remain_len; let __nv = __old.wrapping_sub(bytes_written); remain_len = __nv; __nv };
                { let __old = waddr; let __nv = __old.wrapping_offset((bytes_written) as isize); waddr = __nv; __nv };
            }
        }
        return;
    } // label: nomem
    {
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_common_mini_dump_handler\0".as_ptr()) as *const u8), (210 as i32), ((b"%s: Dumped len: %lu\0".as_ptr()) as *const u8), (((((((&raw mut (*(md)).name)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8), (*((((&raw mut (*(md)).size)) as *mut u64)).wrapping_offset((i) as isize)));
 };
        }
    }
}

// source line 213
unsafe extern "C" fn cam_common_md_notify_handler(mut this: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut cbentry: va_md_entry = core::mem::zeroed::<va_md_entry>();
    let mut rc: i32 = (0 as i32);
    (cbentry).vaddr = (0 as u64);
    sized_strscpy((((&raw mut (cbentry).owner)) as *mut u8), ((b"Camera\0".as_ptr()) as *const u8), (32 as u64));
    (cbentry).size = (((10485760 as i32)) as u32);
    (cbentry).cb = Some(cam_common_mini_dump_handler);
    rc = qcom_va_md_add_region((((&raw mut (cbentry))) as *mut va_md_entry));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_md_notify_handler\0".as_ptr()) as *const u8), (225 as i32), ((b"Va Region add falied %d\0".as_ptr()) as *const u8), rc);
 };
        return (32768 as i32);
    }
    return (1 as i32);
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_register_mini_dump_cb(mut mini_dump_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, *mut core::ffi::c_void) -> u64>, mut dev_name: *mut u8, mut priv_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((((g_minidump_dev_info).num_devs) as i32)) >= ((6 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_register_mini_dump_cb\0".as_ptr()) as *const u8), (245 as i32), ((b"No free index available\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((!((mini_dump_cb).is_some()))) || ((!(!(dev_name).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_register_mini_dump_cb\0".as_ptr()) as *const u8), (250 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = (((g_minidump_dev_info).num_devs) as u32);
        (*((((&raw mut (g_minidump_dev_info).dump_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, *mut core::ffi::c_void) -> u64>)).wrapping_offset((idx) as isize)) = mini_dump_cb;
        scnprintf((((((((&raw mut (g_minidump_dev_info).name)) as *mut [u8; 16])).wrapping_offset((idx) as isize))) as *mut u8), (((16 as i32)) as u64), ((dev_name) as *const u8));
        (*((((&raw mut (g_minidump_dev_info).priv_data)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize)) = priv_data;
        { let __lp = ((&raw mut (g_minidump_dev_info).num_devs)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (!((g_minidump_dev_info).is_registered)) {
            rc = qcom_va_md_register(((b"Camera\0".as_ptr()) as *const u8), (((&raw mut (cam_common_md_notify_blk))) as *mut notifier_block));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_register_mini_dump_cb\0".as_ptr()) as *const u8), (264 as i32), ((b"Camera VA minidump register failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
            (g_minidump_dev_info).is_registered = ((1 as i32)) != 0;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_user_dump_clock(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    hw_info = ((dump_struct) as *mut cam_hw_info);
    if (((!(!(hw_info).is_null()))) || ((!(!(addr_ptr).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_common_user_dump_clock\0".as_ptr()) as *const u8), (283 as i32), ((b"HW info or address pointer NULL\0".as_ptr()) as *const u8));
 };
        return ((addr) as *mut core::ffi::c_void);
    }
    addr = ((addr_ptr) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = cam_soc_util_get_applied_src_clk((((&raw mut (*(hw_info)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0);
    return ((addr) as *mut core::ffi::c_void);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_user_dump_helper(mut cmd_args: *mut core::ffi::c_void, mut func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8) -> *mut core::ffi::c_void>, mut dump_struct: *mut core::ffi::c_void, mut size: u64, mut tag: *const u8, mut __kforge_va: ...) -> i32 {
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut returned_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dump_args: *mut cam_common_hw_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_hw_dump_args);
    let mut hdr: *mut cam_common_hw_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_hw_dump_header);
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut func_ptr: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8) -> *mut core::ffi::c_void> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8) -> *mut core::ffi::c_void>::None);
    dump_args = ((cmd_args) as *mut cam_common_hw_dump_args);
    if (!(!(dump_args).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_user_dump_helper\0".as_ptr()) as *const u8), (312 as i32), ((b"dump_args is NULL!\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(dump_args)).cpu_addr) != 0))) || ((!(((*(dump_args)).buf_len) != 0)))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_user_dump_helper\0".as_ptr()) as *const u8), (319 as i32), ((b"Invalid params: cpu_addr=%pk, buf_len=%zu\0".as_ptr()) as *const u8), (((*(dump_args)).cpu_addr) as *mut core::ffi::c_void), (*(dump_args)).buf_len);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dump_args)).buf_len) <= ((*(dump_args)).offset)) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_common_user_dump_helper\0".as_ptr()) as *const u8), (325 as i32), ((b"Dump offset overshoot offset %zu buf_len %zu\0".as_ptr()) as *const u8), (*(dump_args)).offset, (*(dump_args)).buf_len);
 };
        return ((28 as i32)).wrapping_neg();
    }
    if (((((((*(dump_args)).offset).wrapping_add(size))).wrapping_add((144u64)))) > ((*(dump_args)).buf_len)) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_user_dump_helper\0".as_ptr()) as *const u8), (334 as i32), ((b"Insufficient buffer space: offset %zu, required %zu, buf_len %zu\0".as_ptr()) as *const u8), (*(dump_args)).offset, ((size).wrapping_add((144u64))), (*(dump_args)).buf_len);
 };
        return ((22 as i32)).wrapping_neg();
    }
    dst = ((((*(dump_args)).cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
    hdr = ((dst) as *mut cam_common_hw_dump_header);
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    vscnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), tag, args);
    ();
    (*(hdr)).word_size = ((size) as u32);
    addr = (dst).wrapping_offset(((144u64)) as isize);
    start = addr;
    if (((!((func).is_some()))) || ((!(!(dump_struct).is_null())))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_user_dump_helper\0".as_ptr()) as *const u8), (351 as i32), ((b"function ptr / dump struct is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    func_ptr = func;
    returned_ptr = ((func_ptr).unwrap_unchecked())(dump_struct, addr);
    if (((((__kforge_is_err(((returned_ptr) as *const core::ffi::c_void))) as i32)) != 0) || ((!(!(returned_ptr).is_null())))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_user_dump_helper\0".as_ptr()) as *const u8), (358 as i32), ((b"function call failed!\0".as_ptr()) as *const u8));
 };
        return ((__kforge_ptr_err(((returned_ptr) as *const core::ffi::c_void))) as i32);
    }
    addr = ((returned_ptr) as *mut u8);
    (*(hdr)).size = ((((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_common_user_dump_helper\0".as_ptr()) as *const u8), (365 as i32), ((b"hdr size: %d, word size: %d, addr: %x, start: %x\0".as_ptr()) as *const u8), (*(hdr)).size, (*(hdr)).word_size, addr, start);
 };
}
 };
    { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_register_evt_inject_cb(mut evt_inject_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, mut hw_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((g_inject_evt_info).num_hw_registered) as i32)) >= ((3 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_register_evt_inject_cb\0".as_ptr()) as *const u8), (378 as i32), ((b"No free index available\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((evt_inject_cb).is_some()))) || (((hw_id) >= ((((3 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_register_evt_inject_cb\0".as_ptr()) as *const u8), (384 as i32), ((b"Invalid params evt_inject_cb %s hw_id: %d\0".as_ptr()) as *const u8), (if (evt_inject_cb).is_some() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), hw_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (g_inject_evt_info).evt_inject_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>)).wrapping_offset((hw_id) as isize)) = evt_inject_cb;
    { let __lp = ((&raw mut (g_inject_evt_info).num_hw_registered)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_common_register_evt_inject_cb\0".as_ptr()) as *const u8), (391 as i32), ((b"Evt inject cb registered for HW_id: %d, total registered: %d\0".as_ptr()) as *const u8), hw_id, (((g_inject_evt_info).num_hw_registered) as i32));
 };
}
 };
    return rc;
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_release_evt_params(mut dev_hdl: i32) {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos_next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut inject_params: *mut cam_common_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_inject_evt_param);
    if (!((g_inject_evt_info).is_list_initialised)) {
        return;
    }
    if (list_empty((((((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head)) as *const list_head))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_common_release_evt_params\0".as_ptr()) as *const u8), (404 as i32), ((b"Event injection list is initialized but empty\0".as_ptr()) as *const u8));
 };
}
 };
        return;
    }
    {
        { { let __v: *mut list_head = (*((((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = pos_next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; pos_next = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            inject_params = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_common_inject_evt_param) };
            if (((*(inject_params)).dev_hdl) == (dev_hdl)) {
                { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_common_release_evt_params\0".as_ptr()) as *const u8), (411 as i32), ((b"entry deleted for %d dev hdl\0".as_ptr()) as *const u8), dev_hdl);
 };
                list_del(pos);
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((inject_params) as *const core::ffi::c_void)); } } else { { kvfree(((inject_params) as *const core::ffi::c_void)); } });
            }
        }
    }
}

// source line 418
#[inline(always)]
unsafe extern "C" fn cam_common_evt_inject_get_hw_id(mut hw_id: *mut u8, mut token: *mut u8) -> i32 {
    if ((strcmp(((token) as *const u8), ((b"IFE\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        (*(hw_id)) = (0 as u8);
    } else {
        if ((strcmp(((token) as *const u8), ((b"IPE\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            (*(hw_id)) = (((1 as i32)) as u8);
        } else {
            if ((strcmp(((token) as *const u8), ((b"JPEG\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                (*(hw_id)) = (((2 as i32)) as u8);
            } else {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_get_hw_id\0".as_ptr()) as *const u8), (427 as i32), ((b"Invalid camera hardware [ %s ]\0".as_ptr()) as *const u8), token);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 434
#[inline(always)]
unsafe extern "C" fn cam_common_evt_inject_get_str_id_type(mut id_type: *mut u8, mut token: *mut u8) -> i32 {
    if (!((strcmp(((token) as *const u8), ((b"Buffer_Error\0".as_ptr()) as *const u8))) != 0)) {
        (*(id_type)) = (0 as u8);
    } else {
        if (!((strcmp(((token) as *const u8), ((b"Notify_Event\0".as_ptr()) as *const u8))) != 0)) {
            (*(id_type)) = (((1 as i32)) as u8);
        } else {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_get_str_id_type\0".as_ptr()) as *const u8), (441 as i32), ((b"Invalid string id: %s\0".as_ptr()) as *const u8), token);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 448
unsafe extern "C" fn cam_common_evt_inject_parse_buffer_error_evt_params(mut inject_params: *mut cam_common_inject_evt_param, mut param_counter: u32, mut token: *mut u8) -> i32 {
    let mut buf_err_params: *mut cam_hw_inject_buffer_error_param = (((&raw mut (((*(inject_params)).evt_params).u).buf_err_evt)) as *mut cam_hw_inject_buffer_error_param);
    let mut rc: i32 = (0 as i32);
    match ((param_counter) as i128) {
        0 => '__kf_sw_1: {
            if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(buf_err_params)).sync_error)) as *mut u32))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_buffer_error_evt_params\0".as_ptr()) as *const u8), (459 as i32), ((b"Invalid event type %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_buffer_error_evt_params\0".as_ptr()) as *const u8), (464 as i32), ((b"Invalid extra parameters: %s\0".as_ptr()) as *const u8), token);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 471
unsafe extern "C" fn cam_common_evt_inject_parse_node_evt_params(mut inject_params: *mut cam_common_inject_evt_param, mut param_counter: u32, mut token: *mut u8) -> i32 {
    let mut node_params: *mut cam_hw_inject_node_evt_param = (((&raw mut (((((*(inject_params)).evt_params).u).evt_notify).u).node_evt_params)) as *mut cam_hw_inject_node_evt_param);
    let mut rc: i32 = (0 as i32);
    match ((param_counter) as i128) {
        0 => '__kf_sw_1: {
            if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(node_params)).event_type)) as *mut u32))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_node_evt_params\0".as_ptr()) as *const u8), (482 as i32), ((b"Invalid event type %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(node_params)).event_cause)) as *mut u32))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_node_evt_params\0".as_ptr()) as *const u8), (488 as i32), ((b"Invalid event cause %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_node_evt_params\0".as_ptr()) as *const u8), (493 as i32), ((b"Invalid extra parameters: %s\0".as_ptr()) as *const u8), token);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 500
unsafe extern "C" fn cam_common_evt_inject_parse_pf_params(mut inject_params: *mut cam_common_inject_evt_param, mut param_counter: u32, mut token: *mut u8) -> i32 {
    let mut pf_params: *mut cam_hw_inject_pf_evt_param = (((&raw mut (((((*(inject_params)).evt_params).u).evt_notify).u).pf_evt_params)) as *mut cam_hw_inject_pf_evt_param);
    let mut rc: i32 = (0 as i32);
    match ((param_counter) as i128) {
        0 => '__kf_sw_1: {
            if (kstrtobool(((token) as *const u8), (((&raw mut (*(pf_params)).ctx_found)) as *mut bool))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_pf_params\0".as_ptr()) as *const u8), (511 as i32), ((b"Invalid context found value %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_pf_params\0".as_ptr()) as *const u8), (516 as i32), ((b"Invalid extra parameters %s\0".as_ptr()) as *const u8), token);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 523
unsafe extern "C" fn cam_common_evt_inject_parse_err_evt_params(mut inject_params: *mut cam_common_inject_evt_param, mut param_counter: u32, mut token: *mut u8) -> i32 {
    let mut err_params: *mut cam_hw_inject_err_evt_param = (((&raw mut (((((*(inject_params)).evt_params).u).evt_notify).u).err_evt_params)) as *mut cam_hw_inject_err_evt_param);
    let mut rc: i32 = (0 as i32);
    match ((param_counter) as i128) {
        0 => '__kf_sw_1: {
            if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(err_params)).err_type)) as *mut u32))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_err_evt_params\0".as_ptr()) as *const u8), (534 as i32), ((b"Invalid error type %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(err_params)).err_code)) as *mut u32))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_err_evt_params\0".as_ptr()) as *const u8), (540 as i32), ((b"Invalid error code %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_err_evt_params\0".as_ptr()) as *const u8), (545 as i32), ((b"Invalid extra parameters: %s\0".as_ptr()) as *const u8), token);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 552
unsafe extern "C" fn cam_common_evt_inject_parse_event_notify(mut inject_params: *mut cam_common_inject_evt_param, mut param_counter: u32, mut token: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((param_counter) as i128) {
        0 => '__kf_sw_1: {
            if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut ((((*(inject_params)).evt_params).u).evt_notify).evt_notify_type)) as *mut u32))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_event_notify\0".as_ptr()) as *const u8), (562 as i32), ((b"Invalid Event notify type %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_event_notify\0".as_ptr()) as *const u8), (567 as i32), ((b"Invalid extra parameters: %s\0".as_ptr()) as *const u8), token);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 574
unsafe extern "C" fn cam_common_evt_inject_parse_common_params(mut inject_params: *mut cam_common_inject_evt_param, mut param_counter: u32, mut token: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut evt_param: *mut cam_hw_inject_evt_param = (((&raw mut (*(inject_params)).evt_params)) as *mut cam_hw_inject_evt_param);
    match ((param_counter) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_common_evt_inject_get_str_id_type((((&raw mut (*(evt_param)).inject_id)) as *mut u8), token);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_common_evt_inject_get_hw_id((((&raw mut (*(inject_params)).hw_id)) as *mut u8), token);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (kstrtos32(((token) as *const u8), (0 as u32), (((&raw mut (*(inject_params)).dev_hdl)) as *mut i32))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_common_params\0".as_ptr()) as *const u8), (590 as i32), ((b"Invalid device handle %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (kstrtou64(((token) as *const u8), (0 as u32), (((&raw mut (*(evt_param)).req_id)) as *mut u64))) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_common_params\0".as_ptr()) as *const u8), (596 as i32), ((b"Invalid request id %s\0".as_ptr()) as *const u8), token);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_parse_common_params\0".as_ptr()) as *const u8), (601 as i32), ((b"Invalid extra parameter: %s\0".as_ptr()) as *const u8), token);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 608
unsafe extern "C" fn cam_common_evt_inject_generic_command_parser(mut inject_params: *mut cam_common_inject_evt_param, mut msg: *mut *mut u8, mut max_params: u32, mut cmd_parse_cb: Option<unsafe extern "C" fn(*mut cam_common_inject_evt_param, u32, *mut u8) -> i32>) -> i32 {
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = (0 as i32);
    let mut param_counter: i32 = (0 as i32);
    token = strsep(msg, ((b":\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((token) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        rc = ((cmd_parse_cb).unwrap_unchecked())(inject_params, ((param_counter) as u32), token);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_generic_command_parser\0".as_ptr()) as *const u8), (619 as i32), ((b"Parsed Command failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        { let __old = param_counter; let __nv = (__old).wrapping_add(1); param_counter = __nv; __old };
        if ((((param_counter) as u32)) == (max_params)) {
            break '__kf_loop_1;
        }
        token = strsep(msg, ((b":\0".as_ptr()) as *const u8));
    }
    if ((((param_counter) as u32)) < (max_params)) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_generic_command_parser\0".as_ptr()) as *const u8), (632 as i32), ((b"Insufficient parameters passed for total parameters: %u\0".as_ptr()) as *const u8), param_counter);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 639
unsafe extern "C" fn cam_common_evt_inject_set(mut kmessage: *const u8, mut kp: *const kernel_param) -> i32 {
    let mut inject_params: *mut cam_common_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_inject_evt_param);
    let mut hw_evt_params: *mut cam_hw_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_evt_param);
    let mut parse_handler: Option<unsafe extern "C" fn(*mut cam_common_inject_evt_param, u32, *mut u8) -> i32> = (Option::<unsafe extern "C" fn(*mut cam_common_inject_evt_param, u32, *mut u8) -> i32>::None);
    let mut rc: i32 = 0 as i32;
    let mut tmp_buff: [u8; 200] = core::mem::zeroed::<[u8; 200]>();
    let mut msg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut param_output: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free: {
        inject_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_inject_evt_param);
        hw_evt_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_evt_param);
        parse_handler = (Option::<unsafe extern "C" fn(*mut cam_common_inject_evt_param, u32, *mut u8) -> i32>::None);
        rc = (0 as i32);
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        param_output = (0 as u32);
        inject_params = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((56u64), (3264 as u32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (650 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_common_inject_evt_param);
        if (!(!(inject_params).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (652 as i32), ((b"no free memory\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        rc = ((sized_strscpy((((&raw mut (tmp_buff))) as *mut u8), kmessage, (((200 as i32)) as u64))) as i32);
        if ((rc) == (((7 as i32)).wrapping_neg())) {
            break '__lbl_free;
        }
        { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (660 as i32), ((b"parsing input param for cam event injection: %s\0".as_ptr()) as *const u8), (((&raw mut (tmp_buff))) as *mut u8));
 };
        msg = (((&raw mut (tmp_buff))) as *mut u8);
        hw_evt_params = (((&raw mut (*(inject_params)).evt_params)) as *mut cam_hw_inject_evt_param);
        rc = cam_common_evt_inject_generic_command_parser(inject_params, (((&raw mut (msg))) as *mut *mut u8), (((4 as i32)) as u32), Some(cam_common_evt_inject_parse_common_params));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (668 as i32), ((b"Fail to parse common params %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_free;
        }
        match (((((*(hw_evt_params)).inject_id) as i32)) as i128) {
            1 => '__kf_sw_1: {
                rc = cam_common_evt_inject_generic_command_parser(inject_params, (((&raw mut (msg))) as *mut *mut u8), (((1 as i32)) as u32), Some(cam_common_evt_inject_parse_event_notify));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (677 as i32), ((b"Fail to parse event notify type param %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free;
                }
                match (((((*(hw_evt_params)).u).evt_notify).evt_notify_type) as i128) {
                    1 => '__kf_sw_2: {
                        parse_handler = Some(cam_common_evt_inject_parse_err_evt_params);
                        param_output = (((2 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        parse_handler = Some(cam_common_evt_inject_parse_node_evt_params);
                        param_output = (((2 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    6 => '__kf_sw_2: {
                        parse_handler = Some(cam_common_evt_inject_parse_pf_params);
                        param_output = (((1 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (696 as i32), ((b"Invalid event notification type: %u\0".as_ptr()) as *const u8), (((*(hw_evt_params)).u).evt_notify).evt_notify_type);
 };
                        break '__lbl_free;
                    },
                }
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                parse_handler = Some(cam_common_evt_inject_parse_buffer_error_evt_params);
                param_output = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (705 as i32), ((b"Invalid Injection id: %u\0".as_ptr()) as *const u8), (((*(hw_evt_params)).inject_id) as i32));
 };
            },
        }
        if (!((parse_handler).is_some())) {
            break '__lbl_free;
        }
        rc = cam_common_evt_inject_generic_command_parser(inject_params, (((&raw mut (msg))) as *mut *mut u8), param_output, parse_handler);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (715 as i32), ((b"Command Parsed failed with Inject id: %u rc: %d\0".as_ptr()) as *const u8), (((*(hw_evt_params)).inject_id) as i32), rc);
 };
            break '__lbl_free;
        }
        if ((*((((&raw mut (g_inject_evt_info).evt_inject_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>)).wrapping_offset(((*(inject_params)).hw_id) as isize))).is_some() {
            rc = (((*((((&raw mut (g_inject_evt_info).evt_inject_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>)).wrapping_offset(((*(inject_params)).hw_id) as isize))).unwrap_unchecked())(((inject_params) as *mut core::ffi::c_void));
            if (rc) != 0 {
                break '__lbl_free;
            }
        } else {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_evt_inject_set\0".as_ptr()) as *const u8), (724 as i32), ((b"Handler for HW_id [%hhu] not registered\0".as_ptr()) as *const u8), (((*(inject_params)).hw_id) as i32));
 };
            break '__lbl_free;
        }
        if (!((g_inject_evt_info).is_list_initialised)) {
            INIT_LIST_HEAD((((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head));
            (g_inject_evt_info).is_list_initialised = ((1 as i32)) != 0;
        }
        list_add((((&raw mut (*(inject_params)).list)) as *mut list_head), (((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head));
        return rc;
    } // label: free
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((inject_params) as *const core::ffi::c_void)); } } else { { kvfree(((inject_params) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 742
unsafe extern "C" fn cam_common_evt_inject_get(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    let mut hw_name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut string_id: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut buff_max_size: u16 = 0 as u16;
    let mut inject_params: *mut cam_common_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_inject_evt_param);
    let mut evt_params: *mut cam_hw_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_evt_param);
    let mut ret: u32 = 0 as u32;
    let mut err_evt_params: *mut cam_hw_inject_err_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_err_evt_param);
    let mut node_evt_params: *mut cam_hw_inject_node_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_node_evt_param);
    let mut pf_evt_params: *mut cam_hw_inject_pf_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_pf_evt_param);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                buff_max_size = (((4096 as i32)) as u16);
                inject_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_inject_evt_param);
                evt_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_evt_param);
                ret = (0 as u32);
                if (!((g_inject_evt_info).is_list_initialised)) {
                    return scnprintf(buffer, ((buff_max_size) as u64), ((b"uninitialised\0".as_ptr()) as *const u8));
                }
                if (list_empty((((((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head)) as *const list_head))) != 0 {
                    return scnprintf(buffer, ((buff_max_size) as u64), ((b"Active err inject list is empty\0".as_ptr()) as *const u8));
                }
                inject_params = { {
}
((((((((*((((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_common_inject_evt_param) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!((!((list_is_head((((((&raw mut (*(inject_params)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (g_inject_evt_info).active_evt_ctx_list)) as *mut list_head)) as *const list_head))) != 0)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                evt_params = (((&raw mut (*(inject_params)).evt_params)) as *mut cam_hw_inject_evt_param);
                match (((((*(inject_params)).hw_id) as i32)) as i128) {
                    0 => '__kf_sw_1: {
                        sized_strscpy((((&raw mut (hw_name))) as *mut u8), ((b"IFE\0".as_ptr()) as *const u8), (16 as u64));
                        break '__kf_sw_1;
                    },
                    1 => '__kf_sw_1: {
                        sized_strscpy((((&raw mut (hw_name))) as *mut u8), ((b"IPE\0".as_ptr()) as *const u8), (16 as u64));
                        break '__kf_sw_1;
                    },
                    2 => '__kf_sw_1: {
                        sized_strscpy((((&raw mut (hw_name))) as *mut u8), ((b"JPEG\0".as_ptr()) as *const u8), (16 as u64));
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"Undefined HW id\n\0".as_ptr()) as *const u8))) as u32)); ret = __nv; __nv };
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                }
                match (((((*(evt_params)).inject_id) as i32)) as i128) {
                    0 => '__kf_sw_2: {
                        sized_strscpy((((&raw mut (string_id))) as *mut u8), ((b"Buffer_Error\0".as_ptr()) as *const u8), (16 as u64));
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        sized_strscpy((((&raw mut (string_id))) as *mut u8), ((b"Notify_Event\0".as_ptr()) as *const u8), (16 as u64));
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"Undefined string id\n\0".as_ptr()) as *const u8))) as u32)); ret = __nv; __nv };
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                }
                { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"string_id: %s hw_name: %s dev_hdl: %d req_id: %llu \0".as_ptr()) as *const u8), (((&raw mut (string_id))) as *mut u8), (((&raw mut (hw_name))) as *mut u8), (*(inject_params)).dev_hdl, (*(evt_params)).req_id)) as u32)); ret = __nv; __nv };
                if ((((buff_max_size) as u32)) > (ret)) {
                    { let __old = buff_max_size; let __nv = __old.wrapping_sub(((ret) as u16)); buff_max_size = __nv; __nv };
                } else {
                    { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_common_evt_inject_get\0".as_ptr()) as *const u8), (795 as i32), ((b"out buff max limit reached\0".as_ptr()) as *const u8));
 };
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((((*(evt_params)).inject_id) as i32)) == ((0 as i32))) {
                    { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"sync_error: %u\n\0".as_ptr()) as *const u8), (((*(evt_params)).u).buf_err_evt).sync_error)) as u32)); ret = __nv; __nv };
                } else {
                    match (((((*(evt_params)).u).evt_notify).evt_notify_type) as i128) {
                        1 => '__kf_sw_3: {
                            {
                                err_evt_params = (((&raw mut ((((*(evt_params)).u).evt_notify).u).err_evt_params)) as *mut cam_hw_inject_err_evt_param);
                                { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"Error event: error type: %u error code: %u\n\0".as_ptr()) as *const u8), (*(err_evt_params)).err_type, (*(err_evt_params)).err_code)) as u32)); ret = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        4 => '__kf_sw_3: {
                            {
                                node_evt_params = (((&raw mut ((((*(evt_params)).u).evt_notify).u).node_evt_params)) as *mut cam_hw_inject_node_evt_param);
                                { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"Node event: event type: %u event cause: %u\n\0".as_ptr()) as *const u8), (*(node_evt_params)).event_type, (*(node_evt_params)).event_cause)) as u32)); ret = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        6 => '__kf_sw_3: {
                            {
                                pf_evt_params = (((&raw mut ((((*(evt_params)).u).evt_notify).u).pf_evt_params)) as *mut cam_hw_inject_pf_evt_param);
                                { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"PF event: ctx found %hhu\n\0".as_ptr()) as *const u8), (((*(pf_evt_params)).ctx_found) as i32))) as u32)); ret = __nv; __nv };
                                break '__kf_sw_3;
                            }
                        },
                        _ => '__kf_sw_3: {
                            { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((ret) as isize), ((buff_max_size) as u64), ((b"Undefined notification event\n\0".as_ptr()) as *const u8))) as u32)); ret = __nv; __nv };
                        },
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: undefined_param
            2 => {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_common_evt_inject_get\0".as_ptr()) as *const u8), (836 as i32), ((b"output buffer: %s\0".as_ptr()) as *const u8), buffer);
 };
}
 };
                if ((((buff_max_size) as u32)) > (ret)) {
                    { let __old = buff_max_size; let __nv = __old.wrapping_sub(((ret) as u16)); buff_max_size = __nv; __nv };
                } else {
                    { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_common_evt_inject_get\0".as_ptr()) as *const u8), (841 as i32), ((b"out buff max limit reached\0".as_ptr()) as *const u8));
 };
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                inject_params = { {
}
(((((((((*(inject_params)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_common_inject_evt_param) };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return ((ret) as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_mem_kdup(mut dst: *mut *mut core::ffi::c_void, mut src: *mut core::ffi::c_void, mut size: u64) -> i32 {
    let mut flag: u32 = (3264 as u32);
    if (((((!(!(src).is_null()))) || ((!(!(dst).is_null()))))) || ((!((size) != 0)))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_mem_kdup\0".as_ptr()) as *const u8), (863 as i32), ((b"Invalid params src: %pK dst: %pK size: %u\0".as_ptr()) as *const u8), src, dst, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)))) {
        flag = (2080 as u32);
    }
    (*(dst)) = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), ((flag) | ((((256 as u64)) as u32))), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), ((flag) | ((((256 as u64)) as u32))), ((1 as i32)).wrapping_neg());
}
_res } };
    if (!(!((*(dst))).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_common_mem_kdup\0".as_ptr()) as *const u8), (872 as i32), ((b"Failed to allocate memory with size: %u\0".as_ptr()) as *const u8), size);
 };
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((*(dst)), ((src) as *const core::ffi::c_void), size);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_common_mem_kdup\0".as_ptr()) as *const u8), (877 as i32), ((b"Allocate and copy memory with size: %u\0".as_ptr()) as *const u8), size);
 };
}
 };
    return (0 as i32);
}

// source line 883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_common_mem_free(mut memory: *mut core::ffi::c_void) {
    kvfree(((memory) as *const core::ffi::c_void));
}

