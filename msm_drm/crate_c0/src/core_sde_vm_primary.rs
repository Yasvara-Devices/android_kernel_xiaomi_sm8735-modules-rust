// ===========================================================================
// LAYER 1: Module Core Logic — sde_vm_primary
// Source: qcom/opensource/display-drivers/msm/sde/sde_vm_primary.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 21
unsafe extern "C" fn _sde_vm_owns_hw(mut sde_kms: *mut sde_kms) -> bool {
    let mut sde_vm: *mut sde_vm_primary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_primary);
    let mut owns_irq: bool = false;
    let mut owns_mem_io: bool = false;
    sde_vm = (((*(sde_kms)).vm) as *mut sde_vm_primary);
    owns_irq = (!((atomic_read((((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t)) as *const atomic_t))) != 0));
    owns_mem_io = ((((*(sde_vm)).base).io_mem_handle) < ((0 as i32)));
    return (((((owns_irq) as i32)) & (((owns_mem_io) as i32)))) != 0;
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_irq_release_notification_handler(mut req: *mut core::ffi::c_void, mut notif_type: u64, mut label: u32) {
    if !(req).is_null() {
        _sde_crtc_vm_reclaim_notify((*(((req) as *mut sde_vm))).crtc);
    } else {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unable to send reclaim notification to userspace: null sde_vm pointer\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] irq release notification for label: %d\n\0".as_ptr()) as *const u8), label) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s:%d] irq release notification for label: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_irq_release_notification_handler\0".as_ptr()) as *const u8), (42 as i32), label) };
        }
    }
}

// source line 45
unsafe extern "C" fn sde_vm_mem_release_notification_handler(mut tag: u32, mut notif_type: u64, mut entry_data: *mut core::ffi::c_void, mut notif_msg: *mut core::ffi::c_void) {
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] mem release notification for tag: %d\n\0".as_ptr()) as *const u8), tag) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s:%d] mem release notification for tag: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_mem_release_notification_handler\0".as_ptr()) as *const u8), (49 as i32), tag) };
        }
    }
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_vm_reclaim_mem(mut sde_kms: *mut sde_kms) -> i32 {
    let mut sde_vm: *mut sde_vm_primary = (((*(sde_kms)).vm) as *mut sde_vm_primary);
    let mut rc: i32 = (0 as i32);
    if ((((*(sde_vm)).base).io_mem_handle) < ((0 as i32))) {
        return (0 as i32);
    }
    rc = ghd_rm_mem_reclaim(((((*(sde_vm)).base).io_mem_handle) as u32), (0 as u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to reclaim IO memory, rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_reclaim_mem\0".as_ptr()) as *const u8), (67 as i32), rc) };
        return rc;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] mem reclaim succeeded\n\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s:%d] mem reclaim succeeded\n\0".as_ptr()) as *const u8), ((b"_sde_vm_reclaim_mem\0".as_ptr()) as *const u8), (71 as i32)) };
        }
    }
    ((*(sde_vm)).base).io_mem_handle = ((1 as i32)).wrapping_neg();
    return rc;
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_vm_reclaim_irq(mut sde_kms: *mut sde_kms) -> i32 {
    let mut sde_vm: *mut sde_vm_primary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_primary);
    let mut irq_desc: *mut sde_vm_irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_desc);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut entry: *mut sde_vm_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_entry);
    '__lbl_reclaim_fail: {
        sde_vm = (((*(sde_kms)).vm) as *mut sde_vm_primary);
        rc = (0 as i32);
        if (!(!((*(sde_vm)).irq_desc).is_null())) {
            return (0 as i32);
        }
        irq_desc = (*(sde_vm)).irq_desc;
        {
            i = ((atomic_read((((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t)) as *const atomic_t))).wrapping_sub((1 as i32)));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
                entry = (((((*(irq_desc)).irq_entries).wrapping_offset((i) as isize))) as *mut sde_vm_irq_entry);
                rc = gh_irq_reclaim((*(entry)).label);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to reclaim irq label: %d rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_reclaim_irq\0".as_ptr()) as *const u8), (95 as i32), (*(entry)).label, rc) };
                    break '__lbl_reclaim_fail;
                }
                atomic_dec((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t));
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] irq reclaim succeeded for label: %d\n\0".as_ptr()) as *const u8), (*(entry)).label) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s:%d] irq reclaim succeeded for label: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_reclaim_irq\0".as_ptr()) as *const u8), (101 as i32), (*(entry)).label) };
                    }
                }
            }
        }
    } // label: reclaim_fail
    sde_vm_free_irq((*(sde_vm)).irq_desc);
    (*(sde_vm)).irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_desc);
    atomic_set((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t), (0 as i32));
    return rc;
    0 as i32
}

// source line 112
unsafe extern "C" fn _sde_vm_reclaim(mut sde_kms: *mut sde_kms) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        rc = _sde_vm_reclaim_mem(sde_kms);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vm reclaim mem failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_reclaim\0".as_ptr()) as *const u8), (118 as i32), rc) };
            break '__lbl_end;
        }
        rc = _sde_vm_reclaim_irq(sde_kms);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vm reclaim irq failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_reclaim\0".as_ptr()) as *const u8), (124 as i32), rc) };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 130
unsafe extern "C" fn _sde_vm_lend_mem(mut vm: *mut sde_vm, mut io_res: *mut msm_io_res) -> i32 {
    let mut sde_vm: *mut sde_vm_primary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_primary);
    let mut acl_desc: *mut gh_acl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_acl_desc);
    let mut sgl_desc: *mut gh_sgl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_sgl_desc);
    let mut vmid_desc: *mut gh_notify_vmid_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_notify_vmid_desc);
    let mut mem_handle: u32 = 0 as u32;
    let mut trusted_vmid: u16 = 0 as u16;
    let mut rc: i32 = 0 as i32;
    '__lbl_sgl_fail: {
        '__lbl_fail: {
            '__lbl_notify_fail: {
                rc = (0 as i32);
                sde_vm = ((vm) as *mut sde_vm_primary);
                acl_desc = sde_vm_populate_acl((((2 as i32)) as u32));
                if __kforge_is_err(((acl_desc) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to populate acl descriptor, rc = %ld\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_mem\0".as_ptr()) as *const u8), (146 as i32), __kforge_ptr_err(((acl_desc) as *const core::ffi::c_void))) };
                    return ((22 as i32)).wrapping_neg();
                }
                sgl_desc = sde_vm_populate_sgl(io_res);
                if IS_ERR_OR_NULL(((sgl_desc) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to populate sgl descriptor, rc = %ld\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_mem\0".as_ptr()) as *const u8), (153 as i32), __kforge_ptr_err(((sgl_desc) as *const core::ffi::c_void))) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_sgl_fail;
                }
                rc = ghd_rm_mem_lend((((1 as i32)) as u8), (0 as u8), (((17 as i32)) as u32), acl_desc, sgl_desc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_mem_attr_desc), (((&raw mut (mem_handle))) as *mut u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]hyp lend failed with error, rc: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_mem\0".as_ptr()) as *const u8), (167 as i32), rc) };
                    break '__lbl_fail;
                }
                ((*(sde_vm)).base).io_mem_handle = ((mem_handle) as i32);
                ghd_rm_get_vmid((((2 as i32)) as u32), (((&raw mut (trusted_vmid))) as *mut u16));
                vmid_desc = sde_vm_populate_vmid(trusted_vmid);
                rc = gh_rm_mem_notify(mem_handle, (((1 as u64)) as u8), (0 as u32), vmid_desc);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]hyp mem notify failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_mem\0".as_ptr()) as *const u8), (184 as i32), rc) };
                    break '__lbl_notify_fail;
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] IO memory lend suceeded for tag: %d\n\0".as_ptr()) as *const u8), (0 as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s:%d] IO memory lend suceeded for tag: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_mem\0".as_ptr()) as *const u8), (189 as i32), (0 as i32)) };
                    }
                }
            } // label: notify_fail
            kfree(((vmid_desc) as *const core::ffi::c_void));
        } // label: fail
        kfree(((sgl_desc) as *const core::ffi::c_void));
    } // label: sgl_fail
    kfree(((acl_desc) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 201
unsafe extern "C" fn _sde_vm_lend_irq(mut vm: *mut sde_vm, mut io_res: *mut msm_io_res) -> i32 {
    let mut sde_vm: *mut sde_vm_primary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_primary);
    let mut irq_desc: *mut sde_vm_irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_desc);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut entry: *mut sde_vm_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_entry);
    '__lbl_done: {
        rc = (0 as i32);
        sde_vm = ((vm) as *mut sde_vm_primary);
        irq_desc = sde_vm_populate_irq(io_res);
        (*(sde_vm)).irq_desc = irq_desc;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(irq_desc)).n_irq))) { break '__kf_loop_1; }
                entry = (((((*(irq_desc)).irq_entries).wrapping_offset((i) as isize))) as *mut sde_vm_irq_entry);
                rc = gh_irq_lend_v2((*(entry)).label, (((2 as i32)) as u32), (((*(entry)).irq) as i32), Some(sde_vm_irq_release_notification_handler), ((sde_vm) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]irq lend failed for irq label: %d, rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_irq\0".as_ptr()) as *const u8), (222 as i32), (*(entry)).label, rc) };
                    break '__lbl_done;
                }
                atomic_inc((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t));
                rc = gh_irq_lend_notify((*(entry)).label);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]irq lend notify failed, label: %d, rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_irq\0".as_ptr()) as *const u8), (231 as i32), (*(entry)).label, rc) };
                    break '__lbl_done;
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] vm lend suceeded for IRQ label: %d\n\0".as_ptr()) as *const u8), (*(entry)).label) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s:%d] vm lend suceeded for IRQ label: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_lend_irq\0".as_ptr()) as *const u8), (235 as i32), (*(entry)).label) };
                    }
                }
            }
        }
    } // label: done
    return rc;
    0 as i32
}

// source line 242
unsafe extern "C" fn _sde_vm_release(mut kms: *mut sde_kms) -> i32 {
    let mut io_res: msm_io_res = core::mem::zeroed::<msm_io_res>();
    let mut sde_vm: *mut sde_vm_primary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_primary);
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        '__lbl_res_lend_fail: {
            rc = (0 as i32);
            if (!(!((*(kms)).vm).is_null())) {
                return (0 as i32);
            }
            sde_vm = (((*(kms)).vm) as *mut sde_vm_primary);
            INIT_LIST_HEAD((((&raw mut (io_res).mem)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut (io_res).irq)) as *mut list_head));
            rc = sde_vm_get_resources(kms, (((&raw mut (io_res))) as *mut msm_io_res));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fail to get resources\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release\0".as_ptr()) as *const u8), (258 as i32)) };
                break '__lbl_done;
            }
            rc = _sde_vm_lend_mem((*(kms)).vm, (((&raw mut (io_res))) as *mut msm_io_res));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fail to lend notify resources\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release\0".as_ptr()) as *const u8), (264 as i32)) };
                break '__lbl_res_lend_fail;
            }
            rc = _sde_vm_lend_irq((*(kms)).vm, (((&raw mut (io_res))) as *mut msm_io_res));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to lend irq's\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release\0".as_ptr()) as *const u8), (270 as i32)) };
                break '__lbl_res_lend_fail;
            }
            break '__lbl_done;
        } // label: res_lend_fail
        _sde_vm_reclaim(kms);
    } // label: done
    sde_vm_free_resources((((&raw mut (io_res))) as *mut msm_io_res));
    return rc;
    0 as i32
}

// source line 284
unsafe extern "C" fn _sde_vm_deinit(mut sde_kms: *mut sde_kms, mut ops: *mut sde_vm_ops) {
    let mut sde_vm: *mut sde_vm_primary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_primary);
    if (!(!((*(sde_kms)).vm).is_null())) {
        return;
    }
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    sde_vm = (((*(sde_kms)).vm) as *mut sde_vm_primary);
    sde_vm_msgq_deinit((*(sde_kms)).vm);
    if !(((*(sde_vm)).base).mem_notification_cookie).is_null() {
        gh_mem_notifier_unregister(((*(sde_vm)).base).mem_notification_cookie);
    }
    if !((*(sde_vm)).irq_desc).is_null() {
        sde_vm_free_irq((*(sde_vm)).irq_desc);
    }
    kfree(((sde_vm) as *const core::ffi::c_void));
}

// source line 307
unsafe extern "C" fn _sde_vm_set_ops(mut ops: *mut sde_vm_ops) {
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    (*(ops)).vm_client_pre_release = Some(sde_vm_pre_release);
    (*(ops)).vm_client_post_acquire = Some(sde_vm_post_acquire);
    (*(ops)).vm_release = Some(_sde_vm_release);
    (*(ops)).vm_acquire = Some(_sde_vm_reclaim);
    (*(ops)).vm_owns_hw = Some(_sde_vm_owns_hw);
    (*(ops)).vm_deinit = Some(_sde_vm_deinit);
    (*(ops)).vm_prepare_commit = Some(sde_kms_vm_primary_prepare_commit);
    (*(ops)).vm_post_commit = Some(sde_kms_vm_primary_post_commit);
    (*(ops)).vm_request_valid = Some(sde_vm_request_valid);
    (*(ops)).vm_msg_send = Some(sde_vm_msg_send);
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_primary_init(mut kms: *mut sde_kms) -> i32 {
    let mut sde_vm: *mut sde_vm_primary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_primary);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_init_fail: {
        rc = (0 as i32);
        sde_vm = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_vm_primary);
        if (!(!(sde_vm).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        _sde_vm_set_ops((((&raw mut ((*(sde_vm)).base).vm_ops)) as *mut sde_vm_ops));
        cookie = gh_mem_notifier_register((0 as u32), Some(sde_vm_mem_release_notification_handler), ((sde_vm) as *mut core::ffi::c_void));
        if (!(!(cookie).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fails to register RM mem release notifier\n\0".as_ptr()) as *const u8), ((b"sde_vm_primary_init\0".as_ptr()) as *const u8), (338 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_init_fail;
        }
        ((*(sde_vm)).base).mem_notification_cookie = cookie;
        ((*(sde_vm)).base).sde_kms = kms;
        ((*(sde_vm)).base).io_mem_handle = ((1 as i32)).wrapping_neg();
        (*(kms)).vm = (((&raw mut (*(sde_vm)).base)) as *mut sde_vm);
        {
            __mutex_init((((&raw mut ((*(sde_vm)).base).vm_res_lock)) as *mut mutex), ((b"&sde_vm->base.vm_res_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        rc = sde_vm_msgq_init((*(kms)).vm);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to initialize the msgq, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_vm_primary_init\0".as_ptr()) as *const u8), (352 as i32), rc) };
            break '__lbl_init_fail;
        }
        return (0 as i32);
    } // label: init_fail
    _sde_vm_deinit(kms, (((&raw mut ((*(sde_vm)).base).vm_ops)) as *mut sde_vm_ops));
    return rc;
    0 as i32
}

