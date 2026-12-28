// ===========================================================================
// LAYER 1: Module Core Logic — qdf_mc_timer
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_mc_timer.c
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
    pub static mut g_qdf_timer_multiplier: u32 = (((1 as i32)) as u32);
    pub static mut persistent_timer_count: u32 = 0 as u32;
    pub static mut persistent_timer_count_lock: qdf_lock_s = unsafe { core::mem::zeroed() };
    pub static mut scheduler_timer_callback: Option<unsafe extern "C" fn(*mut qdf_mc_timer_s)> = None;
}
use __globals::g_qdf_timer_multiplier;
use __globals::persistent_timer_count;
use __globals::persistent_timer_count_lock;
use __globals::scheduler_timer_callback;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_timer_set_multiplier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_timer_set_multiplier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_timer_get_multiplier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_timer_get_multiplier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_register_mc_timer_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_register_mc_timer_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_try_allowing_sleep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_try_allowing_sleep ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_get_current_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_get_current_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_timer_module_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_timer_module_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_stop_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_stop_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_get_system_ticks: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_get_system_ticks ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mc_timer_get_system_time: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mc_timer_get_system_time ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_monotonic_boottime_ns: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_monotonic_boottime_ns ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_timer_module_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_timer_module_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_time_of_the_day_in_hr_min_sec_usec: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_time_of_the_day_in_hr_min_sec_usec ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_time_of_the_day_us: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_time_of_the_day_us ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_time_of_the_day_ms: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_time_of_the_day_ms ; .previous");

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_timer_set_multiplier(mut multiplier: u32) {
    g_qdf_timer_multiplier = multiplier;
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_timer_get_multiplier() -> u32 {
    return g_qdf_timer_multiplier;
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_register_mc_timer_callback(mut callback: Option<unsafe extern "C" fn(*mut qdf_mc_timer_s)>) {
    scheduler_timer_callback = callback;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_try_allowing_sleep(mut r#type: u32) {
    if (((((1 as i32)) as u32)) == (r#type)) {
        { let __old = persistent_timer_count; let __nv = (__old).wrapping_sub(1); persistent_timer_count = __nv; __old };
        if (((0 as u32)) == (persistent_timer_count)) {
        }
    }
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_get_current_state(mut timer: *mut qdf_mc_timer_s) -> u32 {
    let mut timer_state: u32 = (((18 as i32)) as u32);
    if (!(!(timer).is_null())) {
        {
            {
            }
        }
        return timer_state;
    }
    qdf_spin_lock_irqsave((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"qdf_mc_timer_get_current_state\0".as_ptr()) as *const u8));
    match (((*(timer)).state) as i128) {
        19 | 20 | 21 | 18 => '__kf_sw_1: {
            timer_state = (*(timer)).state;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
        },
    }
    qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
    return timer_state;
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_timer_module_init() {
    qdf_trace_msg((((56 as i32)) as u32), (((5 as i32)) as u32), ((b"Initializing the QDF MC timer module\0".as_ptr()) as *const u8));
    qdf_mutex_create((((&raw mut (persistent_timer_count_lock))) as *mut qdf_lock_s), ((b"qdf_timer_module_init\0".as_ptr()) as *const u8), (120 as i32));
}

// source line 247
unsafe extern "C" fn __os_mc_timer_shim(mut os_timer: *mut timer_list) {
    let mut platform_info_ptr: *mut qdf_mc_timer_platform_s = { {
}
(((((((os_timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_mc_timer_platform_s) };
    let mut timer: *mut qdf_mc_timer_s = { {
}
(((((((platform_info_ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_mc_timer_s) };
    ((scheduler_timer_callback).unwrap_unchecked())(timer);
}

// source line 260
unsafe extern "C" fn qdf_mc_timer_setup(mut timer: *mut qdf_mc_timer_s, mut timer_type: u32) {
    let mut flags: u32 = (0 as u32);
    if (((0 as u32)) == (timer_type)) {
        { let __old = flags; let __nv = (__old | ((((524288 as i32)) as u32))); flags = __nv; __nv };
    }
    timer_init_key((((&raw mut ((*(timer)).platform_info).timer)) as *mut timer_list), Some(__os_mc_timer_shim), flags, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
}

// source line 347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_init(mut timer: *mut qdf_mc_timer_s, mut timer_type: u32, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut user_data: *mut core::ffi::c_void) -> u32 {
    if (((!(!(timer).is_null()))) || ((!((callback).is_some())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_init\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((5 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"qdf_mc_timer_init\0".as_ptr()) as *const u8), (362 as i32));
    qdf_mc_timer_setup(timer, timer_type);
    (*(timer)).callback = callback;
    (*(timer)).user_data = user_data;
    (*(timer)).r#type = timer_type;
    ((*(timer)).platform_info).cookie = (((305402420 as i32)) as u32);
    ((*(timer)).platform_info).thread_id = (0 as i32);
    (*(timer)).state = (((19 as i32)) as u32);
    return (0 as u32);
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_destroy(mut timer: *mut qdf_mc_timer_s) -> u32 {
    let mut v_status: u32 = (0 as u32);
    if (!(!(timer).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null timer pointer being passed\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_destroy\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((5 as i32)) as u32);
    }
    if (((((305402420 as i32)) as u32)) != (((*(timer)).platform_info).cookie)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot destroy uninitialized timer\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_destroy\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_irqsave((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"qdf_mc_timer_destroy\0".as_ptr()) as *const u8));
    match (((*(timer)).state) as i128) {
        20 => '__kf_sw_1: {
            v_status = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            qdf_timer_delete((((&raw mut ((*(timer)).platform_info).timer)) as *mut timer_list));
            v_status = (0 as u32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            v_status = (0 as u32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            v_status = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            v_status = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    if (((0 as u32)) == (v_status)) {
        ((*(timer)).platform_info).cookie = (4277009102 as u32);
        (*(timer)).state = (((18 as i32)) as u32);
        qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
        return v_status;
    }
    qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
    qdf_trace_msg((((56 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Cannot destroy timer in state = %d\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_destroy\0".as_ptr()) as *const u8), (*(timer)).state);
    {
        {
        }
    }
    return v_status;
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_start(mut timer: *mut qdf_mc_timer_s, mut expiration_time: u32) -> u32 {
    if (!(!(timer).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s Null timer pointer being passed\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_start\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if (((((305402420 as i32)) as u32)) != (((*(timer)).platform_info).cookie)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot start uninitialized timer\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_start\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if ((expiration_time) < ((((10 as i32)) as u32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot start a timer with expiration less than 10 ms\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_irqsave((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"qdf_mc_timer_start\0".as_ptr()) as *const u8));
    if (((((19 as i32)) as u32)) != ((*(timer)).state)) {
        qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot start timer in state = %d %ps\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_start\0".as_ptr()) as *const u8), (*(timer)).state, ((match ((*(timer)).callback) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void));
        return (((6 as i32)) as u32);
    }
    mod_timer((((&raw mut ((*(timer)).platform_info).timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(((((qdf_timer_get_multiplier()) as u64)).wrapping_mul(msecs_to_jiffies(expiration_time))))));
    (*(timer)).state = (((21 as i32)) as u32);
    (*(timer)).timer_start_jiffies = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    ((*(timer)).platform_info).thread_id = (*(get_current())).pid;
    if (((((1 as i32)) as u32)) == ((*(timer)).r#type)) {
        { let __old = persistent_timer_count; let __nv = (__old).wrapping_add(1); persistent_timer_count = __nv; __old };
        if (((((1 as i32)) as u32)) == (persistent_timer_count)) {
        }
    }
    qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_stop(mut timer: *mut qdf_mc_timer_s) -> u32 {
    if (!(!(timer).is_null())) {
        __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"%s Null timer pointer\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_stop\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if (((((305402420 as i32)) as u32)) != (((*(timer)).platform_info).cookie)) {
        __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"%s: Cannot stop uninit timer\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_stop\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_irqsave((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"qdf_mc_timer_stop\0".as_ptr()) as *const u8));
    if (((((21 as i32)) as u32)) != ((*(timer)).state)) {
        qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
    qdf_timer_delete((((&raw mut ((*(timer)).platform_info).timer)) as *mut timer_list));
    qdf_spin_lock_irqsave((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"qdf_mc_timer_stop\0".as_ptr()) as *const u8));
    (*(timer)).state = (((19 as i32)) as u32);
    qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
    qdf_try_allowing_sleep((*(timer)).r#type);
    return (0 as u32);
}

// source line 632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_stop_sync(mut timer: *mut qdf_mc_timer_s) -> u32 {
    if (!(!(timer).is_null())) {
        __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"%s Null timer pointer\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_stop_sync\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if (((((305402420 as i32)) as u32)) != (((*(timer)).platform_info).cookie)) {
        __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"%s: Cannot stop uninit timer\0".as_ptr()) as *const u8), ((b"qdf_mc_timer_stop_sync\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_irqsave((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock), ((b"qdf_mc_timer_stop_sync\0".as_ptr()) as *const u8));
    if (((((21 as i32)) as u32)) != ((*(timer)).state)) {
        qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    (*(timer)).state = (((19 as i32)) as u32);
    qdf_spin_unlock_irqrestore((((&raw mut ((*(timer)).platform_info).spinlock)) as *mut qdf_spinlock));
    qdf_timer_delete_sync((((&raw mut ((*(timer)).platform_info).timer)) as *mut timer_list));
    qdf_try_allowing_sleep((*(timer)).r#type);
    return (0 as u32);
}

// source line 670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_get_system_ticks() -> u64 {
    return (({ let __a: u32 = jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mc_timer_get_system_time() -> u64 {
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
    return (((((((tv).tv_sec).wrapping_mul((((1000 as i32)) as i64)))).wrapping_add({ let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) as u64);
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_monotonic_boottime_ns() -> i64 {
    return ktime_to_ns(ktime_get_boottime());
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_timer_module_deinit() {
    qdf_trace_msg((((56 as i32)) as u32), (((5 as i32)) as u32), ((b"De-Initializing the QDF MC timer module\0".as_ptr()) as *const u8));
    qdf_mutex_destroy((((&raw mut (persistent_timer_count_lock))) as *mut qdf_lock_s));
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_time_of_the_day_in_hr_min_sec_usec(mut tbuf: *mut u8, mut len: i32) {
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut local_time: u64 = 0 as u64;
    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
    scnprintf(tbuf, ((len) as u64), ((b"[%02d:%02d:%02d.%06lu]\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_time_of_the_day_us() -> u64 {
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut local_time: u64 = 0 as u64;
    let mut time_of_day_us: u64 = (0 as u64);
    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
    { let __old = time_of_day_us; let __nv = __old.wrapping_add((((((((((((tm).tm_hour) as u64)).wrapping_mul((((60 as i32)) as u64)))).wrapping_mul((((60 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)))); time_of_day_us = __nv; __nv };
    { let __old = time_of_day_us; let __nv = __old.wrapping_add((((((((((tm).tm_min) as u64)).wrapping_mul((((60 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)))); time_of_day_us = __nv; __nv };
    { let __old = time_of_day_us; let __nv = __old.wrapping_add((((((((tm).tm_sec) as u64)).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)))); time_of_day_us = __nv; __nv };
    { let __old = time_of_day_us; let __nv = __old.wrapping_add(qdf_do_div((((tv).tv_nsec) as u64), (((1000 as i32)) as u32))); time_of_day_us = __nv; __nv };
    return time_of_day_us;
}

// source line 792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_time_of_the_day_ms() -> u64 {
    let mut time_of_the_day_ms: u64 = qdf_do_div(qdf_get_time_of_the_day_us(), (((1000 as i32)) as u32));
    return time_of_the_day_ms;
}

