// ===========================================================================
// LAYER 1: Module Core Logic — cds_sched
// Source: qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_sched.c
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
    pub static mut ssr_protect_lock: spinlock = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut shutdown_notifier_head: list_head = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut notifier_state: u32 = 0 as u32;
    pub static mut gp_cds_sched_context: *mut _cds_sched_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _cds_sched_context);
}
use __globals::ssr_protect_lock;
pub use __globals::shutdown_notifier_head;
pub use __globals::notifier_state;
use __globals::gp_cds_sched_context;

// source line 450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_sched_open(mut p_cds_context: *mut core::ffi::c_void, mut pSchedContext: *mut _cds_sched_context, mut SchedCtxSize: u32) -> u32 {
    __qdf_trace_noop((((56 as i32)) as u32), ((b"Opening the CDS Scheduler\0".as_ptr()) as *const u8));
    if (((!(!(p_cds_context).is_null()))) || ((!(!(pSchedContext).is_null())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"cds_sched_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((0u64)) != (((SchedCtxSize) as u64))) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"Incorrect CDS Sched Context size passed\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((pSchedContext) as *mut core::ffi::c_void), (((0u64)) as u32));
    gp_cds_sched_context = pSchedContext;
    __qdf_trace_noop((((56 as i32)) as u32), ((b"CDS Scheduler successfully Opened\0".as_ptr()) as *const u8));
    return (0 as u32);
    gp_cds_sched_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _cds_sched_context);
    return (((1 as i32)) as u32);
}

// source line 807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_sched_close() -> u32 {
    __qdf_trace_noop((((56 as i32)) as u32), ((b"invoked\0".as_ptr()) as *const u8));
    if (!(!(gp_cds_sched_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: !gp_cds_sched_context\0".as_ptr()) as *const u8), ((b"cds_sched_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cds_close_rx_thread();
    gp_cds_sched_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _cds_sched_context);
    return (0 as u32);
}

// source line 822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_cds_sched_ctxt() -> *mut _cds_sched_context {
    if (!(!(gp_cds_sched_context).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: !gp_cds_sched_context\0".as_ptr()) as *const u8), ((b"get_cds_sched_ctxt\0".as_ptr()) as *const u8));
    }
    return gp_cds_sched_context;
}

// source line 831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_ssr_protect_init() {
    {
        spinlock_check((((&raw mut (ssr_protect_lock))) as *mut spinlock));
        (*((((&raw mut (ssr_protect_lock))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (shutdown_notifier_head))) as *mut list_head));
}

// source line 837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_shutdown_notifier_register(mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut r#priv: *mut core::ffi::c_void) -> u32 {
    let mut notifier: *mut shutdown_notifier = (core::ptr::null_mut::<core::ffi::c_void>() as *mut shutdown_notifier);
    let mut irq_flags: u64 = 0 as u64;
    notifier = ((__qdf_mem_malloc((32u64), ((b"cds_shutdown_notifier_register\0".as_ptr()) as *const u8), (((842 as i32)) as u32))) as *mut shutdown_notifier);
    if (!(!(notifier).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (ssr_protect_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((notifier_state) == ((((1 as i32)) as u32))) {
        spin_unlock_irqrestore((((&raw mut (ssr_protect_lock))) as *mut spinlock), irq_flags);
        __qdf_mem_free(((notifier) as *mut core::ffi::c_void));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    (*(notifier)).cb = cb;
    (*(notifier)).r#priv = r#priv;
    list_add_tail((((&raw mut (*(notifier)).list)) as *mut list_head), (((&raw mut (shutdown_notifier_head))) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (ssr_protect_lock))) as *mut spinlock), irq_flags);
    return (0 as u32);
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_shutdown_notifier_purge() {
    let mut notifier: *mut shutdown_notifier = (core::ptr::null_mut::<core::ffi::c_void>() as *mut shutdown_notifier);
    let mut temp: *mut shutdown_notifier = (core::ptr::null_mut::<core::ffi::c_void>() as *mut shutdown_notifier);
    let mut irq_flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (ssr_protect_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut shutdown_notifier = { {
}
((((((((*((((&raw mut (shutdown_notifier_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut shutdown_notifier) }; notifier = __v; __v }; { let __v: *mut shutdown_notifier = { {
}
(((((((((*(notifier)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut shutdown_notifier) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut shutdown_notifier = temp; notifier = __v; __v }; { let __v: *mut shutdown_notifier = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut shutdown_notifier) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(notifier)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (shutdown_notifier_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(notifier)).list)) as *mut list_head));
            spin_unlock_irqrestore((((&raw mut (ssr_protect_lock))) as *mut spinlock), irq_flags);
            __qdf_mem_free(((notifier) as *mut core::ffi::c_void));
            {
                {
                    (1 as i32);
                    irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (ssr_protect_lock))) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (ssr_protect_lock))) as *mut spinlock), irq_flags);
}

// source line 890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_shutdown_notifier_call() {
    let mut notifier: *mut shutdown_notifier = (core::ptr::null_mut::<core::ffi::c_void>() as *mut shutdown_notifier);
    let mut irq_flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (ssr_protect_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    notifier_state = (((1 as i32)) as u32);
    {
        notifier = { {
}
((((((((*((((&raw mut (shutdown_notifier_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut shutdown_notifier) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut shutdown_notifier = { {
}
(((((((((*(notifier)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut shutdown_notifier) }; notifier = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(notifier)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (shutdown_notifier_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            spin_unlock_irqrestore((((&raw mut (ssr_protect_lock))) as *mut spinlock), irq_flags);
            (((*(notifier)).cb).unwrap_unchecked())((*(notifier)).r#priv);
            {
                {
                    (1 as i32);
                    irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (ssr_protect_lock))) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
        }
    }
    notifier_state = (0 as u32);
    spin_unlock_irqrestore((((&raw mut (ssr_protect_lock))) as *mut spinlock), irq_flags);
}

// source line 910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_gfp_flags() -> i32 {
    let mut flags: i32 = (((3264 as u32)) as i32);
    if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((preempt_count()) != ((0 as i32)))))) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
        flags = (((2080 as u32)) as i32);
    }
    return flags;
}

