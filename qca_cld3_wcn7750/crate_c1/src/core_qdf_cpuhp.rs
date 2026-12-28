// ===========================================================================
// LAYER 1: Module Core Logic — qdf_cpuhp
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_cpuhp.c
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
    pub static mut qdf_cpuhp_lock: qdf_lock_s = unsafe { core::mem::zeroed() };
    pub static mut qdf_cpuhp_handlers: qdf_list_s = unsafe { core::mem::zeroed() };
}
use __globals::qdf_cpuhp_lock;
use __globals::qdf_cpuhp_handlers;

// source line 39
unsafe extern "C" fn qdf_cpuhp_on_up(mut cpu: u32) {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_mutex_acquire((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
    status = qdf_list_peek_front((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        let mut handler: *mut qdf_cpuhp_handler = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_cpuhp_handler) };
        if ((*(handler)).up_callback).is_some() {
            (((*(handler)).up_callback).unwrap_unchecked())((*(handler)).context, cpu);
        }
        status = qdf_list_peek_next((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s), node, (((&raw mut (node))) as *mut *mut list_head));
    }
    qdf_mutex_release((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
}

// source line 59
unsafe extern "C" fn qdf_cpuhp_on_down(mut cpu: u32) {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_mutex_acquire((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
    status = qdf_list_peek_front((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        let mut handler: *mut qdf_cpuhp_handler = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_cpuhp_handler) };
        if ((*(handler)).down_callback).is_some() {
            (((*(handler)).down_callback).unwrap_unchecked())((*(handler)).context, cpu);
        }
        status = qdf_list_peek_next((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s), node, (((&raw mut (node))) as *mut *mut list_head));
    }
    qdf_mutex_release((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpuhp_init() -> u32 {
    let mut status: u32 = qdf_mutex_create((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s), ((b"qdf_cpuhp_init\0".as_ptr()) as *const u8), (83 as i32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    qdf_list_create((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s), (0 as u32));
    __qdf_cpuhp_os_init(Some(qdf_cpuhp_on_up), Some(qdf_cpuhp_on_down));
    return (0 as u32);
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpuhp_deinit() -> u32 {
    __qdf_cpuhp_os_deinit();
    qdf_list_destroy((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s));
    return qdf_mutex_destroy((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpuhp_register(mut out_handler: *mut *mut qdf_cpuhp_handler, mut context: *mut core::ffi::c_void, mut up_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>, mut down_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut handler: *mut qdf_cpuhp_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_cpuhp_handler);
    '__lbl_free_handler: {
        '__lbl_release_lock: {
            (*(out_handler)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_cpuhp_handler);
            handler = ((__qdf_mem_malloc((40u64), ((b"qdf_cpuhp_register\0".as_ptr()) as *const u8), (((111 as i32)) as u32))) as *mut qdf_cpuhp_handler);
            if (!(!(handler).is_null())) {
                return (((2 as i32)) as u32);
            }
            (*(handler)).context = context;
            (*(handler)).up_callback = up_callback;
            (*(handler)).down_callback = down_callback;
            status = qdf_mutex_acquire((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
            if (((0 as u32)) != (status)) {
                break '__lbl_free_handler;
            }
            status = qdf_list_insert_back((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s), (((&raw mut (*(handler)).node)) as *mut list_head));
            if (((0 as u32)) != (status)) {
                break '__lbl_release_lock;
            }
            qdf_mutex_release((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
            (*(out_handler)) = handler;
            return (0 as u32);
        } // label: release_lock
        qdf_mutex_release((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
    } // label: free_handler
    __qdf_mem_free(((handler) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpuhp_unregister(mut out_handler: *mut *mut qdf_cpuhp_handler) {
    let mut handler: *mut qdf_cpuhp_handler = (*(out_handler));
    {
        if (!(!(handler).is_null())) {
        }
    }
    if (!(!(handler).is_null())) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
    qdf_list_remove_node((((&raw mut (qdf_cpuhp_handlers))) as *mut qdf_list_s), (((&raw mut (*(handler)).node)) as *mut list_head));
    qdf_mutex_release((((&raw mut (qdf_cpuhp_lock))) as *mut qdf_lock_s));
    __qdf_mem_free(((handler) as *mut core::ffi::c_void));
    (*(out_handler)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_cpuhp_handler);
}

