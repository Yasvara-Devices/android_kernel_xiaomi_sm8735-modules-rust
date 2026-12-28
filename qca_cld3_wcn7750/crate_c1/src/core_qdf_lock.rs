// ===========================================================================
// LAYER 1: Module Core Logic — qdf_lock
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_lock.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mutex_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mutex_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mutex_acquire: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mutex_acquire ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mutex_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mutex_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wake_lock_name: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wake_lock_name ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_wake_lock_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_wake_lock_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wake_lock_acquire: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wake_lock_acquire ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wake_lock_timeout_acquire: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wake_lock_timeout_acquire ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wake_lock_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wake_lock_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_wake_lock_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_wake_lock_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_pm_system_wakeup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_pm_system_wakeup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_rtpm_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_rtpm_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_rtpm_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_rtpm_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_runtime_lock_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_runtime_lock_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_runtime_lock_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_runtime_lock_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_rtpm_get: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_rtpm_get ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_rtpm_put: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_rtpm_put ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_runtime_pm_prevent_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_runtime_pm_prevent_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_runtime_pm_prevent_suspend_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_runtime_pm_prevent_suspend_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_runtime_pm_allow_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_runtime_pm_allow_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_spinlock_acquire: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_spinlock_acquire ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_spinlock_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_spinlock_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mutex_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mutex_destroy ; .previous");

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mutex_create(mut lock: *mut qdf_lock_s, mut func: *const u8, mut line: i32) -> u32 {
    if (!(!(lock).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer passed in\0".as_ptr()) as *const u8), ((b"qdf_mutex_create\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (((((305419896 as i32)) as u32)) == ((*(lock)).cookie)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: already initialized lock\0".as_ptr()) as *const u8), ((b"qdf_mutex_create\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s cannot be called from interrupt context!!!\0".as_ptr()) as *const u8), ((b"qdf_mutex_create\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    {
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(lock)).m_lock)) as *mut mutex), ((b"&lock->m_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(lock)).cookie = (((305419896 as i32)) as u32);
    (*(lock)).state = (((287454020 as i32)) as u32);
    (*(lock)).process_id = (0 as i32);
    (*(lock)).refcount = (0 as u8);
    return (0 as u32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mutex_acquire(mut lock: *mut qdf_lock_s) -> u32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(lock).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer passed in\0".as_ptr()) as *const u8), ((b"qdf_mutex_acquire\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((5 as i32)) as u32);
    }
    if (((((305419896 as i32)) as u32)) != ((*(lock)).cookie)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: uninitialized lock\0".as_ptr()) as *const u8), ((b"qdf_mutex_acquire\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s cannot be called from interrupt context!!!\0".as_ptr()) as *const u8), ((b"qdf_mutex_acquire\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((5 as i32)) as u32);
    }
    if (((((*(lock)).process_id) == ((*(get_current())).pid))) && ((((*(lock)).state) == ((((287454021 as i32)) as u32))))) {
        { let __lp = ((&raw mut (*(lock)).refcount)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as u32);
    }
    {
    }
    mutex_lock((((&raw mut (*(lock)).m_lock)) as *mut mutex));
    {
    }
    rc = ((mutex_is_locked((((&raw mut (*(lock)).m_lock)) as *mut mutex))) as i32);
    if ((rc) == ((0 as i32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to lock mutex (rc = %d)\0".as_ptr()) as *const u8), ((b"qdf_mutex_acquire\0".as_ptr()) as *const u8), rc);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if (((((287454022 as i32)) as u32)) != ((*(lock)).state)) {
        (*(lock)).process_id = (*(get_current())).pid;
        { let __lp = ((&raw mut (*(lock)).refcount)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(lock)).state = (((287454021 as i32)) as u32);
        return (0 as u32);
    }
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Lock is already destroyed\0".as_ptr()) as *const u8), ((b"qdf_mutex_acquire\0".as_ptr()) as *const u8));
    mutex_unlock((((&raw mut (*(lock)).m_lock)) as *mut mutex));
    {
        {
        }
    }
    return (((16 as i32)) as u32);
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mutex_release(mut lock: *mut qdf_lock_s) -> u32 {
    if (!(!(lock).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer passed in\0".as_ptr()) as *const u8), ((b"qdf_mutex_release\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((5 as i32)) as u32);
    }
    if (((((305419896 as i32)) as u32)) != ((*(lock)).cookie)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: uninitialized lock\0".as_ptr()) as *const u8), ((b"qdf_mutex_release\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s cannot be called from interrupt context!!!\0".as_ptr()) as *const u8), ((b"qdf_mutex_release\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((5 as i32)) as u32);
    }
    if (((*(lock)).process_id) != ((*(get_current())).pid)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: current task pid does not match original task pid!!\0".as_ptr()) as *const u8), ((b"qdf_mutex_release\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((12 as i32)) as u32);
    }
    if (((((*(lock)).process_id) == ((*(get_current())).pid))) && ((((*(lock)).state) == ((((287454021 as i32)) as u32))))) {
        if (((((*(lock)).refcount) as i32)) > ((0 as i32))) {
            { let __lp = ((&raw mut (*(lock)).refcount)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    if ((*(lock)).refcount) != 0 {
        return (0 as u32);
    }
    (*(lock)).process_id = (0 as i32);
    (*(lock)).refcount = (0 as u8);
    (*(lock)).state = (((287454020 as i32)) as u32);
    {
    }
    mutex_unlock((((&raw mut (*(lock)).m_lock)) as *mut mutex));
    return (0 as u32);
}

// source line 238
#[inline(always)]
unsafe extern "C" fn qdf_wake_lock_dbg_track(mut lock: *mut qdf_wake_lock, mut func: *const u8, mut line: u32) -> u32 {
    return (0 as u32);
}

// source line 245
#[inline(always)]
unsafe extern "C" fn qdf_wake_lock_dbg_untrack(mut lock: *mut qdf_wake_lock, mut func: *const u8, mut line: u32) {
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wake_lock_name(mut lock: *mut qdf_wake_lock) -> *const u8 {
    if !(lock).is_null() {
        return ((*(lock)).lock).name;
    }
    return ((b"UNNAMED_WAKELOCK\0".as_ptr()) as *const u8);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_wake_lock_create(mut lock: *mut qdf_wake_lock, mut name: *const u8, mut func: *const u8, mut line: u32) -> u32 {
    let mut status: u32 = qdf_wake_lock_dbg_track(lock, func, line);
    if (((0 as u32)) != (status)) {
        return status;
    }
    qdf_mem_zero(((lock) as *mut core::ffi::c_void), (((200u64)) as u32));
    qdf_trace_msg((((56 as i32)) as u32), (((8 as i32)) as u32), ((b"%s enter\0".as_ptr()) as *const u8), ((b"__qdf_wake_lock_create\0".as_ptr()) as *const u8));
    (*(lock)).r#priv = wakeup_source_register(((*(lock)).lock).dev, name);
    qdf_trace_msg((((56 as i32)) as u32), (((8 as i32)) as u32), ((b"%s exit\0".as_ptr()) as *const u8), ((b"__qdf_wake_lock_create\0".as_ptr()) as *const u8));
    if (!(!((*(lock)).r#priv).is_null())) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (*(lock)).lock = (*((*(lock)).r#priv));
    return (0 as u32);
}

// source line 327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wake_lock_acquire(mut lock: *mut qdf_wake_lock, mut reason: u32) -> u32 {
    host_diag_log_wlock(reason, qdf_wake_lock_name(lock), (0 as u32), (0 as u32));
    __pm_stay_awake((*(lock)).r#priv);
    return (0 as u32);
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wake_lock_timeout_acquire(mut lock: *mut qdf_wake_lock, mut msec: u32) -> u32 {
    pm_wakeup_ws_event((*(lock)).r#priv, msec, ((1 as i32)) != 0);
    return (0 as u32);
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wake_lock_release(mut lock: *mut qdf_wake_lock, mut reason: u32) -> u32 {
    host_diag_log_wlock(reason, qdf_wake_lock_name(lock), (0 as u32), (((1 as i32)) as u32));
    __pm_relax((*(lock)).r#priv);
    return (0 as u32);
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_wake_lock_destroy(mut lock: *mut qdf_wake_lock, mut func: *const u8, mut line: u32) {
    qdf_trace_msg((((56 as i32)) as u32), (((8 as i32)) as u32), ((b"%s enter\0".as_ptr()) as *const u8), ((b"__qdf_wake_lock_destroy\0".as_ptr()) as *const u8));
    wakeup_source_unregister((*(lock)).r#priv);
    qdf_trace_msg((((56 as i32)) as u32), (((8 as i32)) as u32), ((b"%s exit\0".as_ptr()) as *const u8), ((b"__qdf_wake_lock_destroy\0".as_ptr()) as *const u8));
    qdf_wake_lock_dbg_untrack(lock, func, line);
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_pm_system_wakeup() {
    pm_system_wakeup();
}

// source line 441
unsafe extern "C" fn qdf_to_hif_convert_rtpm_id(mut id: u32) -> u32 {
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 462
unsafe extern "C" fn qdf_to_hif_convert_rtpm_type(mut r#type: u8) -> u8 {
    match ((((r#type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u8);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u8);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u8);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u8);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (((11 as i32)) as u8);
        },
    }
    0 as u8
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_rtpm_register(mut id: u32, mut hif_rpm_cbk: Option<unsafe extern "C" fn()>) -> u32 {
    return hif_rtpm_register(qdf_to_hif_convert_rtpm_id(id), hif_rpm_cbk);
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_rtpm_deregister(mut id: u32) -> u32 {
    return hif_rtpm_deregister(qdf_to_hif_convert_rtpm_id(id));
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_runtime_lock_init(mut lock: *mut qdf_runtime_lock, mut name: *const u8) -> u32 {
    return ((hif_runtime_lock_init(lock, name)) as u32);
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_runtime_lock_deinit(mut lock: *mut qdf_runtime_lock) {
    hif_runtime_lock_deinit((*(lock)).lock);
}

// source line 511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_rtpm_get(mut r#type: u8, mut id: u32) -> u32 {
    return hif_rtpm_get(qdf_to_hif_convert_rtpm_type(r#type), qdf_to_hif_convert_rtpm_id(id));
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_rtpm_put(mut r#type: u8, mut id: u32) -> u32 {
    return hif_rtpm_put(qdf_to_hif_convert_rtpm_type(r#type), qdf_to_hif_convert_rtpm_id(id));
}

// source line 527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_runtime_pm_prevent_suspend(mut lock: *mut qdf_runtime_lock) -> u32 {
    return ((hif_pm_runtime_prevent_suspend((*(lock)).lock)) as u32);
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_runtime_pm_prevent_suspend_sync(mut lock: *mut qdf_runtime_lock) -> u32 {
    return ((hif_pm_runtime_prevent_suspend_sync((*(lock)).lock)) as u32);
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_runtime_pm_allow_suspend(mut lock: *mut qdf_runtime_lock) -> u32 {
    return ((hif_pm_runtime_allow_suspend((*(lock)).lock)) as u32);
}

// source line 548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_rtpm_sync_resume() -> u32 {
    return hif_rtpm_sync_resume();
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_spinlock_acquire(mut lock: *mut qdf_spinlock) -> u32 {
    spin_lock_bh((((&raw mut ((*(lock)).lock).spinlock)) as *mut spinlock));
    return (0 as u32);
}

// source line 561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_spinlock_release(mut lock: *mut qdf_spinlock) -> u32 {
    {
        if (!((spin_is_locked((((&raw mut ((*(lock)).lock).spinlock)) as *mut spinlock))) != 0)) {
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c1_qdf_lock_3();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unlock addr=%pK, %s\0".as_ptr()) as *const u8), ((b"qdf_spinlock_release\0".as_ptr()) as *const u8), (((&raw mut ((*(lock)).lock).spinlock)) as *mut spinlock), (if (!((spin_is_locked((((&raw mut ((*(lock)).lock).spinlock)) as *mut spinlock))) != 0)) { ((b"Not locked\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
        }
        spin_unlock_bh((((&raw mut ((*(lock)).lock).spinlock)) as *mut spinlock));
    }
    return (0 as u32);
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mutex_destroy(mut lock: *mut qdf_lock_s) -> u32 {
    if (!(!(lock).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer passed in\0".as_ptr()) as *const u8), ((b"qdf_mutex_destroy\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (((((305419896 as i32)) as u32)) != ((*(lock)).cookie)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: uninitialized lock\0".as_ptr()) as *const u8), ((b"qdf_mutex_destroy\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s cannot be called from interrupt context!!!\0".as_ptr()) as *const u8), ((b"qdf_mutex_destroy\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (!((mutex_trylock((((&raw mut (*(lock)).m_lock)) as *mut mutex))) != 0)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lock is not released\0".as_ptr()) as *const u8), ((b"qdf_mutex_destroy\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    (*(lock)).cookie = (0 as u32);
    (*(lock)).state = (((287454022 as i32)) as u32);
    (*(lock)).process_id = (0 as i32);
    (*(lock)).refcount = (0 as u8);
    {
    }
    mutex_unlock((((&raw mut (*(lock)).m_lock)) as *mut mutex));
    return (0 as u32);
}

