// ===========================================================================
// LAYER 1: Module Core Logic — sde_vm_msgq
// Source: qcom/opensource/display-drivers/msm/sde/sde_vm_msgq.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 13
unsafe extern "C" fn _sde_vm_msgq_process_msg(mut work: *mut kthread_work) {
    let mut vm_work: *mut sde_vm_msg_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_vm_msg_work) };
    let mut vm_ops: *mut sde_vm_ops = (((&raw mut (*((*(vm_work)).sde_vm)).vm_ops)) as *mut sde_vm_ops);
    if ((*(vm_ops)).vm_msg_recv_cb).is_some() {
        (((*(vm_ops)).vm_msg_recv_cb).unwrap_unchecked())((*(vm_work)).sde_vm, (*(vm_work)).msg_buf, (*(vm_work)).msg_size);
    }
    kfree((((*(vm_work)).msg_buf) as *const core::ffi::c_void));
}

// source line 26
unsafe extern "C" fn _sde_vm_msgq_listener(mut data: *mut core::ffi::c_void) -> i32 {
    let mut sde_vm: *mut sde_vm = ((data) as *mut sde_vm);
    let mut sde_kms: *mut sde_kms = (*(sde_vm)).sde_kms;
    let mut vm_work: *mut sde_vm_msg_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_msg_work);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut event_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    event_thread = (((((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_drm_thread);
    vm_work = (((&raw mut (*(sde_vm)).vm_work)) as *mut sde_vm_msg_work);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((240 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
        if (!(!(buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ret = gh_msgq_recv((*(sde_vm)).msgq_handle, buf, (((240 as i32)) as u64), (((&raw mut (size))) as *mut u64), (0 as u64));
        if ((ret) < ((0 as i32))) {
            kfree(((buf) as *const core::ffi::c_void));
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]gh_msgq_recv failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_msgq_listener\0".as_ptr()) as *const u8), (50 as i32), ret) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(vm_work)).msg_buf = buf;
        (*(vm_work)).msg_size = size;
        (*(vm_work)).sde_vm = sde_vm;
        kthread_queue_work((((&raw mut (*(event_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(vm_work)).work)) as *mut kthread_work));
    }
    return (0 as i32);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_msgq_send(mut sde_vm: *mut sde_vm, mut msg: *mut core::ffi::c_void, mut msg_size: u64) -> i32 {
    if (!(!((*(sde_vm)).msgq_handle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Failed to send msg, invalid msgq handle\n\0".as_ptr()) as *const u8), ((b"sde_vm_msgq_send\0".as_ptr()) as *const u8), (67 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((msg_size) > ((((240 as i32)) as u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]msg size unsupported for msgq: %ld > %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_msgq_send\0".as_ptr()) as *const u8), (73 as i32), msg_size, (240 as i32)) };
        return ((7 as i32)).wrapping_neg();
    }
    return gh_msgq_send((*(sde_vm)).msgq_handle, msg, msg_size, (1 as u64));
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_msgq_init(mut sde_vm: *mut sde_vm) -> i32 {
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut msgq_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut msgq_listener_thread: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut rc: i32 = 0 as i32;
    let mut __k: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    '__lbl_done: {
        '__lbl_kthread_create_fail: {
            vm_ops = (((&raw mut (*(sde_vm)).vm_ops)) as *mut sde_vm_ops);
            msgq_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            msgq_listener_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
            rc = (0 as i32);
            msgq_handle = gh_msgq_register((2 as i32));
            if __kforge_is_err(((msgq_handle) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]gh_msgq_register failed, hdl=%p\n\0".as_ptr()) as *const u8), ((b"sde_vm_msgq_init\0".as_ptr()) as *const u8), (89 as i32), msgq_handle) };
                return ((22 as i32)).wrapping_neg();
            }
            (*(sde_vm)).msgq_handle = msgq_handle;
            if (!(((*(vm_ops)).vm_msg_recv_cb).is_some())) {
                break '__lbl_done;
            }
            msgq_listener_thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(_sde_vm_msgq_listener), ((sde_vm) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"disp_msgq_listener\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
            if __kforge_is_err(((msgq_listener_thread) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]kthread creation failed for msgq, hdl: %p\n\0".as_ptr()) as *const u8), ((b"sde_vm_msgq_init\0".as_ptr()) as *const u8), (102 as i32), msgq_listener_thread) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_kthread_create_fail;
            }
            {
                memset((((((&raw mut ((*(sde_vm)).vm_work).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut ((*(sde_vm)).vm_work).work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut ((*(sde_vm)).vm_work).work)) as *mut kthread_work))).func = Some(_sde_vm_msgq_process_msg);
            }
            (*(sde_vm)).msgq_listener_thread = msgq_listener_thread;
            return (0 as i32);
        } // label: kthread_create_fail
        gh_msgq_unregister(msgq_handle);
        (*(sde_vm)).msgq_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: done
    return rc;
    0 as i32
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_msgq_deinit(mut sde_vm: *mut sde_vm) {
    if !((*(sde_vm)).msgq_listener_thread).is_null() {
        kthread_stop((*(sde_vm)).msgq_listener_thread);
    }
    if !((*(sde_vm)).msgq_handle).is_null() {
        gh_msgq_unregister((*(sde_vm)).msgq_handle);
    }
}

