// ===========================================================================
// LAYER 1: Module Core Logic — sde_vm_trusted
// Source: qcom/opensource/display-drivers/msm/sde/sde_vm_trusted.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
unsafe extern "C" fn __sgl_cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    let mut l: *mut gh_sgl_entry = ((a) as *mut gh_sgl_entry);
    let mut r: *mut gh_sgl_entry = ((b) as *mut gh_sgl_entry);
    return ((((core::ptr::read_unaligned(((&raw mut (*(l)).ipa_base)) as *const u64)).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*(r)).ipa_base)) as *const u64)))) as i32);
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_vm_validate_sgl(mut expected: *mut gh_sgl_desc, mut assigned: *mut gh_sgl_desc) -> i32 {
    let mut idx: u32 = 0 as u32;
    if (((*(expected)).n_sgl_entries) != ((*(assigned)).n_sgl_entries)) {
        return ((7 as i32)).wrapping_neg();
    }
    sort((((((&raw mut (*(assigned)).sgl_entries)) as *mut gh_sgl_entry)) as *mut core::ffi::c_void), (((*(assigned)).n_sgl_entries) as u64), (16u64), Some(__sgl_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((*(expected)).n_sgl_entries))) { break '__kf_loop_1; }
            let mut e: *mut gh_sgl_entry = (((((((&raw mut (*(expected)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset((idx) as isize))) as *mut gh_sgl_entry);
            let mut a: *mut gh_sgl_entry = (((((((&raw mut (*(assigned)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset((idx) as isize))) as *mut gh_sgl_entry);
            if ((((core::ptr::read_unaligned(((&raw mut (*(e)).ipa_base)) as *const u64)) != (core::ptr::read_unaligned(((&raw mut (*(a)).ipa_base)) as *const u64)))) || (((core::ptr::read_unaligned(((&raw mut (*(e)).size)) as *const u64)) != (core::ptr::read_unaligned(((&raw mut (*(a)).size)) as *const u64))))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sgl mismatch: (%llu - %llu) vs (%llu - %llu)\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(e)).ipa_base)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(e)).size)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(a)).ipa_base)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(a)).size)) as *const u64));
                    } else {
                        (0 as i32);
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 60
unsafe extern "C" fn __irq_cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    let mut l: *mut sde_vm_irq_entry = ((a) as *mut sde_vm_irq_entry);
    let mut r: *mut sde_vm_irq_entry = ((b) as *mut sde_vm_irq_entry);
    return (((((*(l)).label).wrapping_sub((*(r)).label))) as i32);
}

// source line 68
unsafe extern "C" fn sde_vm_mem_lend_notification_handler(mut tag: u32, mut notif_type: u64, mut entry_data: *mut core::ffi::c_void, mut notif_msg: *mut core::ffi::c_void) {
    let mut payload: *mut gh_rm_notif_mem_shared_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_rm_notif_mem_shared_payload);
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    if ((((notif_type) != ((((1360003089 as i32)) as u64)))) || (((tag) != ((0 as u32))))) {
        return;
    }
    if (((!(!(entry_data).is_null()))) || ((!(!(notif_msg).is_null())))) {
        return;
    }
    payload = ((notif_msg) as *mut gh_rm_notif_mem_shared_payload);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(payload)).trans_type)) as *const u8)) as i32)) != ((1 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(payload)).label)) as *const u32)) != ((((17 as i32)) as u32))))) {
        return;
    }
    sde_vm = ((entry_data) as *mut sde_vm_trusted);
    mutex_lock((((&raw mut ((*(sde_vm)).base).vm_res_lock)) as *mut mutex));
    ((*(sde_vm)).base).io_mem_handle = ((core::ptr::read_unaligned(((&raw mut (*(payload)).mem_handle)) as *const u32)) as i32);
    mutex_unlock((((&raw mut ((*(sde_vm)).base).vm_res_lock)) as *mut mutex));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] mem lend notification for tag: %d label: %d handle: %d\n\0".as_ptr()) as *const u8), tag, core::ptr::read_unaligned(((&raw mut (*(payload)).label)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(payload)).mem_handle)) as *const u32)) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s:%d] mem lend notification for tag: %d label: %d handle: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_mem_lend_notification_handler\0".as_ptr()) as *const u8), (97 as i32), tag, core::ptr::read_unaligned(((&raw mut (*(payload)).label)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(payload)).mem_handle)) as *const u32)) };
        }
    }
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_irq_lend_notification_handler(mut req: *mut core::ffi::c_void, mut notif_type: u64, mut label: u32) {
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] IRQ LEND notification for label: %d\n\0".as_ptr()) as *const u8), label) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s:%d] IRQ LEND notification for label: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_irq_lend_notification_handler\0".as_ptr()) as *const u8), (103 as i32), label) };
        }
    }
}

// source line 106
unsafe extern "C" fn _sde_vm_release_irq(mut vm: *mut sde_vm) -> i32 {
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    let mut irq_desc: *mut sde_vm_irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_desc);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut entry: *mut sde_vm_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_entry);
    '__lbl_done: {
        sde_vm = ((vm) as *mut sde_vm_trusted);
        irq_desc = (*(sde_vm)).irq_desc;
        rc = (0 as i32);
        {
            i = ((atomic_read((((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t)) as *const atomic_t))).wrapping_sub((1 as i32)));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
                entry = (((((*(irq_desc)).irq_entries).wrapping_offset((i) as isize))) as *mut sde_vm_irq_entry);
                rc = gh_irq_release((*(entry)).label);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to release IRQ label: %d rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release_irq\0".as_ptr()) as *const u8), (118 as i32), (*(entry)).label, rc) };
                    break '__lbl_done;
                }
                atomic_dec((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t));
                rc = gh_irq_release_notify((*(entry)).label);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]irq release notify failed,label: %d rc: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release_irq\0".as_ptr()) as *const u8), (128 as i32), (*(entry)).label, rc) };
                    break '__lbl_done;
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] sde vm irq release for label: %d succeeded\n\0".as_ptr()) as *const u8), (*(entry)).label) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s:%d] sde vm irq release for label: %d succeeded\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release_irq\0".as_ptr()) as *const u8), (133 as i32), (*(entry)).label) };
                    }
                }
            }
        }
    } // label: done
    return rc;
    0 as i32
}

// source line 139
unsafe extern "C" fn _sde_vm_release_mem(mut vm: *mut sde_vm) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    '__lbl_done: {
        rc = (0 as i32);
        sde_vm = ((vm) as *mut sde_vm_trusted);
        if ((((*(sde_vm)).base).io_mem_handle) < ((0 as i32))) {
            return (0 as i32);
        }
        rc = gh_rm_mem_release(((((*(sde_vm)).base).io_mem_handle) as u32), (0 as u8));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]gh_rm_mem_release failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release_mem\0".as_ptr()) as *const u8), (149 as i32), rc) };
            break '__lbl_done;
        }
        rc = gh_rm_mem_notify(((((*(sde_vm)).base).io_mem_handle) as u32), (((2 as u64)) as u8), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_notify_vmid_desc));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]hyp mem notify on release failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release_mem\0".as_ptr()) as *const u8), (157 as i32), rc) };
            break '__lbl_done;
        }
        ((*(sde_vm)).base).io_mem_handle = ((1 as i32)).wrapping_neg();
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] sde vm mem release succeeded\n\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s:%d] sde vm mem release succeeded\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release_mem\0".as_ptr()) as *const u8), (163 as i32)) };
            }
        }
    } // label: done
    return rc;
    0 as i32
}

// source line 169
unsafe extern "C" fn _sde_vm_release(mut kms: *mut sde_kms) -> i32 {
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!((*(kms)).vm).is_null())) {
            return (0 as i32);
        }
        sde_vm = (((*(kms)).vm) as *mut sde_vm_trusted);
        sde_kms_vm_trusted_resource_deinit(kms);
        rc = _sde_vm_release_irq((*(kms)).vm);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]irq_release failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release\0".as_ptr()) as *const u8), (183 as i32), rc) };
        }
        rc = _sde_vm_release_mem((*(kms)).vm);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mem_release failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_release\0".as_ptr()) as *const u8), (187 as i32), rc) };
            break '__lbl_end;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_vm_resource_init(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = sde_kms_vm_trusted_resource_init(sde_kms, state);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vm resource init failed\n\0".as_ptr()) as *const u8), ((b"_sde_vm_resource_init\0".as_ptr()) as *const u8), (202 as i32)) };
    }
    return rc;
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_vm_populate_res(mut sde_kms: *mut sde_kms, mut vm: *mut sde_vm_trusted) -> i32 {
    let mut io_res: msm_io_res = core::mem::zeroed::<msm_io_res>();
    let mut rc: i32 = (0 as i32);
    INIT_LIST_HEAD((((&raw mut (io_res).mem)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (io_res).irq)) as *mut list_head));
    rc = sde_vm_get_resources(sde_kms, (((&raw mut (io_res))) as *mut msm_io_res));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fail to get resources\n\0".as_ptr()) as *const u8), ((b"_sde_vm_populate_res\0".as_ptr()) as *const u8), (217 as i32)) };
        return rc;
    }
    (*(vm)).sgl_desc = sde_vm_populate_sgl((((&raw mut (io_res))) as *mut msm_io_res));
    if IS_ERR_OR_NULL((((*(vm)).sgl_desc) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to parse sgl list\n\0".as_ptr()) as *const u8), ((b"_sde_vm_populate_res\0".as_ptr()) as *const u8), (223 as i32)) };
        return ((__kforge_ptr_err((((*(vm)).sgl_desc) as *const core::ffi::c_void))) as i32);
    }
    (*(vm)).irq_desc = sde_vm_populate_irq((((&raw mut (io_res))) as *mut msm_io_res));
    if IS_ERR_OR_NULL((((*(vm)).irq_desc) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to parse irq list\n\0".as_ptr()) as *const u8), ((b"_sde_vm_populate_res\0".as_ptr()) as *const u8), (229 as i32)) };
        return ((__kforge_ptr_err((((*(vm)).irq_desc) as *const core::ffi::c_void))) as i32);
    }
    sort((((*((*(vm)).irq_desc)).irq_entries) as *mut core::ffi::c_void), (((*((*(vm)).irq_desc)).n_irq) as u64), (8u64), Some(__irq_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    sort((((((&raw mut (*((*(vm)).sgl_desc)).sgl_entries)) as *mut gh_sgl_entry)) as *mut core::ffi::c_void), (((*((*(vm)).sgl_desc)).n_sgl_entries) as u64), (16u64), Some(__sgl_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    return rc;
}

// source line 241
unsafe extern "C" fn _sde_vm_owns_hw(mut sde_kms: *mut sde_kms) -> bool {
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    let mut owns_irq: bool = false;
    let mut owns_mem_io: bool = false;
    sde_vm = (((*(sde_kms)).vm) as *mut sde_vm_trusted);
    owns_irq = (((*((*(sde_vm)).irq_desc)).n_irq) == (((atomic_read((((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t)) as *const atomic_t))) as u32)));
    owns_mem_io = ((((*(sde_vm)).base).io_mem_handle) >= ((0 as i32)));
    return (((((owns_irq) as i32)) != 0) && ((((owns_mem_io) as i32)) != 0));
}

// source line 255
unsafe extern "C" fn _sde_vm_deinit(mut kms: *mut sde_kms, mut ops: *mut sde_vm_ops) {
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    if (!(!((*(kms)).vm).is_null())) {
        return;
    }
    sde_vm = (((*(kms)).vm) as *mut sde_vm_trusted);
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    sde_vm_msgq_deinit((*(kms)).vm);
    if !(((*(sde_vm)).base).mem_notification_cookie).is_null() {
        gh_mem_notifier_unregister(((*(sde_vm)).base).mem_notification_cookie);
    }
    kfree((((*(sde_vm)).sgl_desc) as *const core::ffi::c_void));
    if !((*(sde_vm)).irq_desc).is_null() {
        sde_vm_free_irq((*(sde_vm)).irq_desc);
    }
    kfree(((sde_vm) as *const core::ffi::c_void));
}

// source line 280
unsafe extern "C" fn _sde_vm_accept_mem(mut vm: *mut sde_vm) -> i32 {
    let mut sgl_desc: *mut gh_sgl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_sgl_desc);
    let mut acl_desc: *mut gh_acl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_acl_desc);
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    let mut rc: i32 = 0 as i32;
    '__lbl_acl_done: {
        '__lbl_sgl_done: {
            rc = (0 as i32);
            sde_vm = ((vm) as *mut sde_vm_trusted);
            acl_desc = sde_vm_populate_acl((((2 as i32)) as u32));
            if __kforge_is_err(((acl_desc) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to populate acl data, rc=%ld\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_mem\0".as_ptr()) as *const u8), (292 as i32), __kforge_ptr_err(((acl_desc) as *const core::ffi::c_void))) };
                rc = ((__kforge_ptr_err(((acl_desc) as *const core::ffi::c_void))) as i32);
                return rc;
            }
            sgl_desc = gh_rm_mem_accept(((((*(sde_vm)).base).io_mem_handle) as u32), (((1 as i32)) as u8), (((1 as i32)) as u8), (((134 as u64)) as u32), (((17 as i32)) as u32), acl_desc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_sgl_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_mem_attr_desc), (0 as u16));
            if IS_ERR_OR_NULL(((sgl_desc) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]gh_rm_mem_accept failed with error, rc=%ld\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_mem\0".as_ptr()) as *const u8), (307 as i32), __kforge_ptr_err(((sgl_desc) as *const core::ffi::c_void))) };
                rc = ((22 as i32)).wrapping_neg();
                ((*(sde_vm)).base).io_mem_handle = ((1 as i32)).wrapping_neg();
                break '__lbl_acl_done;
            }
            rc = _sde_vm_validate_sgl((*(sde_vm)).sgl_desc, sgl_desc);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed in sgl validation for SDE_VM_MEM_LABEL label, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_mem\0".as_ptr()) as *const u8), (319 as i32), rc) };
                break '__lbl_sgl_done;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] mem accept succeeded for SDE_VM_MEM_LABEL label\n\0".as_ptr()) as *const u8)) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s:%d] mem accept succeeded for SDE_VM_MEM_LABEL label\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_mem\0".as_ptr()) as *const u8), (323 as i32)) };
                }
            }
        } // label: sgl_done
        kvfree(((sgl_desc) as *const core::ffi::c_void));
    } // label: acl_done
    kfree(((acl_desc) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 332
unsafe extern "C" fn _sde_vm_accept_irq(mut vm: *mut sde_vm) -> i32 {
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
    let mut irq_desc: *mut sde_vm_irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_desc);
    let mut exp_irq_data: *mut irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data);
    let mut acc_irq_data: *mut irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data);
    let mut accepted_irq: i32 = 0 as i32;
    let mut expected_irq: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut irq_entry: *mut sde_vm_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_entry);
    '__lbl_end: {
        rc = (0 as i32);
        sde_vm = ((vm) as *mut sde_vm_trusted);
        irq_desc = (*(sde_vm)).irq_desc;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(irq_desc)).n_irq))) { break '__kf_loop_1; }
                irq_entry = (((((*(irq_desc)).irq_entries).wrapping_offset((i) as isize))) as *mut sde_vm_irq_entry);
                expected_irq = (((*(irq_entry)).irq) as i32);
                accepted_irq = gh_irq_accept((*(irq_entry)).label, ((1 as i32)).wrapping_neg(), (4 as i32));
                if ((accepted_irq) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to accept irq for label: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_irq\0".as_ptr()) as *const u8), (351 as i32), (*(irq_entry)).label) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                atomic_inc((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t));
                exp_irq_data = irq_get_irq_data(((expected_irq) as u32));
                if (!(!(exp_irq_data).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get irq data for irq: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_irq\0".as_ptr()) as *const u8), (361 as i32), expected_irq) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                acc_irq_data = irq_get_irq_data(((accepted_irq) as u32));
                if (!(!(acc_irq_data).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get irq data for irq: %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_irq\0".as_ptr()) as *const u8), (369 as i32), accepted_irq) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((*(exp_irq_data)).hwirq) != ((*(acc_irq_data)).hwirq)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]IRQ mismatch on ACCEPT for label %d\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_irq\0".as_ptr()) as *const u8), (376 as i32), (*(irq_entry)).label) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] IRQ accept succeeded for label %u irq: %lu\n\0".as_ptr()) as *const u8), (*(irq_entry)).label, (*(exp_irq_data)).hwirq) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s:%d] IRQ accept succeeded for label %u irq: %lu\n\0".as_ptr()) as *const u8), ((b"_sde_vm_accept_irq\0".as_ptr()) as *const u8), (382 as i32), (*(irq_entry)).label, (*(exp_irq_data)).hwirq) };
                    }
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 388
unsafe extern "C" fn _sde_vm_accept(mut kms: *mut sde_kms) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_res_accept_fail: {
        rc = (0 as i32);
        rc = _sde_vm_accept_mem((*(kms)).vm);
        if (rc) != 0 {
            break '__lbl_res_accept_fail;
        }
        rc = _sde_vm_accept_irq((*(kms)).vm);
        if (rc) != 0 {
            break '__lbl_res_accept_fail;
        }
        return (0 as i32);
    } // label: res_accept_fail
    _sde_vm_release_irq((*(kms)).vm);
    _sde_vm_release_mem((*(kms)).vm);
    return rc;
    0 as i32
}

// source line 409
unsafe extern "C" fn _sde_vm_set_ops(mut ops: *mut sde_vm_ops) {
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    (*(ops)).vm_client_pre_release = Some(sde_vm_pre_release);
    (*(ops)).vm_client_post_acquire = Some(sde_vm_post_acquire);
    (*(ops)).vm_release = Some(_sde_vm_release);
    (*(ops)).vm_acquire = Some(_sde_vm_accept);
    (*(ops)).vm_owns_hw = Some(_sde_vm_owns_hw);
    (*(ops)).vm_deinit = Some(_sde_vm_deinit);
    (*(ops)).vm_prepare_commit = Some(sde_kms_vm_trusted_prepare_commit);
    (*(ops)).vm_post_commit = Some(sde_kms_vm_trusted_post_commit);
    (*(ops)).vm_request_valid = Some(sde_vm_request_valid);
    (*(ops)).vm_acquire_fail_handler = Some(_sde_vm_release);
    (*(ops)).vm_msg_send = Some(sde_vm_msg_send);
    (*(ops)).vm_resource_init = Some(_sde_vm_resource_init);
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_trusted_init(mut kms: *mut sde_kms) -> i32 {
    let mut sde_vm: *mut sde_vm_trusted = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_trusted);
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
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_vm_trusted);
        if (!(!(sde_vm).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        _sde_vm_set_ops((((&raw mut ((*(sde_vm)).base).vm_ops)) as *mut sde_vm_ops));
        ((*(sde_vm)).base).sde_kms = kms;
        {
            __mutex_init((((&raw mut ((*(sde_vm)).base).vm_res_lock)) as *mut mutex), ((b"&sde_vm->base.vm_res_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        rc = _sde_vm_populate_res(kms, sde_vm);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to populate trusted vm res, rc= %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_trusted_init\0".as_ptr()) as *const u8), (451 as i32), rc) };
            break '__lbl_init_fail;
        }
        cookie = gh_mem_notifier_register((0 as u32), Some(sde_vm_mem_lend_notification_handler), ((sde_vm) as *mut core::ffi::c_void));
        if (!(!(cookie).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fails to register RM mem lend notifier\n\0".as_ptr()) as *const u8), ((b"sde_vm_trusted_init\0".as_ptr()) as *const u8), (458 as i32)) };
            break '__lbl_init_fail;
        }
        ((*(sde_vm)).base).mem_notification_cookie = cookie;
        rc = gh_irq_wait_for_lend_v2((0 as u32), (((1 as i32)) as u32), Some(sde_vm_irq_lend_notification_handler), ((sde_vm) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wait for irq lend on label: %d failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_vm_trusted_init\0".as_ptr()) as *const u8), (468 as i32), (0 as i32), rc) };
            break '__lbl_init_fail;
        }
        (*(kms)).vm = (((&raw mut (*(sde_vm)).base)) as *mut sde_vm);
        atomic_set((((&raw mut ((*(sde_vm)).base).n_irq_lent)) as *mut atomic_t), (0 as i32));
        rc = sde_vm_msgq_init((*(kms)).vm);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to initialize the msgq, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_vm_trusted_init\0".as_ptr()) as *const u8), (478 as i32), rc) };
            break '__lbl_init_fail;
        }
        return (0 as i32);
    } // label: init_fail
    _sde_vm_deinit(kms, (((&raw mut ((*(sde_vm)).base).vm_ops)) as *mut sde_vm_ops));
    return rc;
    0 as i32
}

