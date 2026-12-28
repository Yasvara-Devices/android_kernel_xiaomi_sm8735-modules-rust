// ===========================================================================
// LAYER 1: Module Core Logic — sde_vm_common
// Source: qcom/opensource/display-drivers/msm/sde/sde_vm_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_populate_vmid(mut vmid: u16) -> *mut gh_notify_vmid_desc {
    let mut vmid_desc: *mut gh_notify_vmid_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_notify_vmid_desc);
    vmid_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_notify_vmid_desc);
    if (!(!(vmid_desc).is_null())) {
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut gh_notify_vmid_desc);
    }
    core::ptr::write_unaligned(((&raw mut (*(vmid_desc)).n_vmid_entries)) as *mut u16, (((1 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(vmid_desc)).vmid_entries)) as *mut gh_notify_vmid_entry)).wrapping_offset(((0 as i32)) as isize))).vmid)) as *mut u16, vmid);
    return vmid_desc;
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_populate_acl(mut vm_name: u32) -> *mut gh_acl_desc {
    let mut acl_desc: *mut gh_acl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_acl_desc);
    let mut vmid: u16 = 0 as u16;
    ghd_rm_get_vmid(vm_name, (((&raw mut (vmid))) as *mut u16));
    acl_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_acl_desc);
    if (!(!(acl_desc).is_null())) {
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut gh_acl_desc);
    }
    core::ptr::write_unaligned(((&raw mut (*(acl_desc)).n_acl_entries)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl_desc)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((0 as i32)) as isize))).vmid)) as *mut u16, vmid);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl_desc)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((0 as i32)) as isize))).perms)) as *mut u8, (((6 as u64)) as u8));
    return acl_desc;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __mem_sort_cmp(mut r#priv: *mut core::ffi::c_void, mut a: *const list_head, mut b: *const list_head) -> i32 {
    let mut left: *const msm_io_mem_entry = (({ {
}
(((((((a) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }) as *const msm_io_mem_entry);
    let mut right: *const msm_io_mem_entry = (({ {
}
(((((((b) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }) as *const msm_io_mem_entry);
    return (((((*(left)).base).wrapping_sub((*(right)).base))) as i32);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __merge_on_overlap(mut res: *mut msm_io_mem_entry, mut left: *const msm_io_mem_entry, mut right: *const msm_io_mem_entry) -> bool {
    let mut l_s: u64 = (*(left)).base;
    let mut l_e: u64 = (((*(left)).base).wrapping_add((*(left)).size));
    let mut r_s: u64 = (*(right)).base;
    let mut r_e: u64 = (((*(right)).base).wrapping_add((*(right)).size));
    memset(((res) as *mut core::ffi::c_void), (0 as i32), (32u64));
    if ((r_s) <= (l_e)) {
        (*(res)).base = { let mut __UNIQUE_ID_x__724: u64 = l_s;
let mut __UNIQUE_ID_y__725: u64 = r_s;
{
    {
    }
}
(if ((__UNIQUE_ID_x__724) < (__UNIQUE_ID_y__725)) { __UNIQUE_ID_x__724 } else { __UNIQUE_ID_y__725 }) };
        (*(res)).size = (({ let mut __UNIQUE_ID_x__727: u64 = l_e;
let mut __UNIQUE_ID_y__728: u64 = r_e;
{
    {
    }
}
(if ((__UNIQUE_ID_x__727) > (__UNIQUE_ID_y__728)) { __UNIQUE_ID_x__727 } else { __UNIQUE_ID_y__728 }) }).wrapping_sub((*(res)).base));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_vm_sort_and_align(mut mem: *mut list_head) {
    let mut entry: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut tmp: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut prev: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut merged_entry: msm_io_mem_entry = core::mem::zeroed::<msm_io_mem_entry>();
    {
        entry = { {
}
((((((((*(mem)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), ((mem) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(entry)).base = (((((((*(entry)).base).wrapping_sub((4095 as u64)))).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
            (*(entry)).size = (((((*(entry)).size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
        }
    }
    list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), mem, Some(__mem_sort_cmp));
    {
        { { let __v: *mut msm_io_mem_entry = { {
}
((((((((*(mem)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; entry = __v; __v }; { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; tmp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_io_mem_entry = tmp; entry = __v; __v }; { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), ((mem) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if ((!(prev).is_null()) && ((((__merge_on_overlap((((&raw mut (merged_entry))) as *mut msm_io_mem_entry), ((prev) as *const msm_io_mem_entry), ((entry) as *const msm_io_mem_entry))) as i32)) != 0)) {
                (*(prev)).base = (merged_entry).base;
                (*(prev)).size = (merged_entry).size;
                list_del((((&raw mut (*(entry)).list)) as *mut list_head));
                entry = prev;
            }
            prev = entry;
        }
    }
    {
        entry = { {
}
((((((((*(mem)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), ((mem) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"base: 0x%llx - size: 0x%llx\n\0".as_ptr()) as *const u8), (*(entry)).base, (*(entry)).size);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_populate_sgl(mut io_res: *mut msm_io_res) -> *mut gh_sgl_desc {
    let mut sgl_desc: *mut gh_sgl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_sgl_desc);
    let mut mem: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut i: u32 = (0 as u32);
    let mut num_mem_entry: u32 = (0 as u32);
    _sde_vm_sort_and_align((((&raw mut (*(io_res)).mem)) as *mut list_head));
    {
        mem = { {
}
((((((((*((((&raw mut (*(io_res)).mem)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(mem)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; mem = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mem)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(io_res)).mem)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = num_mem_entry; let __nv = (__old).wrapping_add(1); num_mem_entry = __nv; __old };
        }
    }
    sgl_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((6 as u64)).wrapping_add(((((num_mem_entry) as u64)).wrapping_mul((16 as u64))))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((6 as u64)).wrapping_add(((((num_mem_entry) as u64)).wrapping_mul((16 as u64))))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_sgl_desc);
    if (!(!(sgl_desc).is_null())) {
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut gh_sgl_desc);
    }
    (*(sgl_desc)).n_sgl_entries = num_mem_entry;
    {
        mem = { {
}
((((((((*((((&raw mut (*(io_res)).mem)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(mem)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; mem = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mem)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(io_res)).mem)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(sgl_desc)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset((i) as isize))).ipa_base)) as *mut u64, (*(mem)).base);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(sgl_desc)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset((i) as isize))).size)) as *mut u64, (*(mem)).size);
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    msm_dss_clean_io_mem((((&raw mut (*(io_res)).mem)) as *mut list_head));
    return sgl_desc;
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_populate_irq(mut io_res: *mut msm_io_res) -> *mut sde_vm_irq_desc {
    let mut irq: *mut msm_io_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_irq_entry);
    let mut i: u32 = (0 as u32);
    let mut num_irq: u32 = (0 as u32);
    let mut irq_desc: *mut sde_vm_irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_irq_desc);
    {
        irq = { {
}
((((((((*((((&raw mut (*(io_res)).irq)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_irq_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_io_irq_entry = { {
}
(((((((((*(irq)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_irq_entry) }; irq = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(irq)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(io_res)).irq)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old };
        }
    }
    irq_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_vm_irq_desc);
    if (!(!(irq_desc).is_null())) {
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut sde_vm_irq_desc);
    }
    (*(irq_desc)).irq_entries = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_irq) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_irq) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_vm_irq_entry);
    if (!(!((*(irq_desc)).irq_entries).is_null())) {
        sde_vm_free_irq(irq_desc);
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut sde_vm_irq_desc);
    }
    {
        irq = { {
}
((((((((*((((&raw mut (*(io_res)).irq)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_irq_entry) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_io_irq_entry = { {
}
(((((((((*(irq)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_irq_entry) }; irq = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(irq)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(io_res)).irq)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            let mut entry: *mut sde_vm_irq_entry = (((((*(irq_desc)).irq_entries).wrapping_offset((i) as isize))) as *mut sde_vm_irq_entry);
            (*(entry)).irq = (*(irq)).irq_num;
            (*(entry)).label = (*(irq)).label;
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    (*(irq_desc)).n_irq = num_irq;
    msm_dss_clean_io_irq((((&raw mut (*(io_res)).irq)) as *mut list_head));
    return irq_desc;
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_free_irq(mut irq_desc: *mut sde_vm_irq_desc) {
    if ((!(irq_desc).is_null()) && (!((*(irq_desc)).irq_entries).is_null())) {
        kfree((((*(irq_desc)).irq_entries) as *const core::ffi::c_void));
    }
    kfree(((irq_desc) as *const core::ffi::c_void));
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_get_resources(mut sde_kms: *mut sde_kms, mut io_res: *mut msm_io_res) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut entry: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_get_res: {
        r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
        rc = (0 as i32);
        rc = sde_kms_get_io_resources(sde_kms, io_res);
        if (rc) != 0 {
            break '__lbl_fail_get_res;
        }
        {
            entry = { {
}
((((((((*((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!((((*(entry)).ops).vm_get_io_resources).is_some())) {
                    continue '__kf_loop_1;
                }
                rc = ((((*(entry)).ops).vm_get_io_resources).unwrap_unchecked())(io_res, (*(entry)).data);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]get_io_resources failed for device: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_get_resources\0".as_ptr()) as *const u8), (216 as i32), (*((*(entry)).dev)).id) };
                    break '__lbl_fail_get_res;
                }
            }
        }
        return rc;
    } // label: fail_get_res
    msm_dss_clean_io_mem((((&raw mut (*(io_res)).mem)) as *mut list_head));
    msm_dss_clean_io_irq((((&raw mut (*(io_res)).irq)) as *mut list_head));
    return rc;
    0 as i32
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_free_resources(mut io_res: *mut msm_io_res) {
    msm_dss_clean_io_mem((((&raw mut (*(io_res)).mem)) as *mut list_head));
    msm_dss_clean_io_irq((((&raw mut (*(io_res)).irq)) as *mut list_head));
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_post_acquire(mut kms: *mut sde_kms) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut entry: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    let mut rc: i32 = 0 as i32;
    '__lbl_post_acquire_rollback: {
        r#priv = (((*((*(kms)).dev)).dev_private) as *mut msm_drm_private);
        rc = (0 as i32);
        {
            entry = { {
}
((((((((*((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!((((*(entry)).ops).vm_post_hw_acquire).is_some())) {
                    continue '__kf_loop_1;
                }
                rc = ((((*(entry)).ops).vm_post_hw_acquire).unwrap_unchecked())((*(entry)).data);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]post_acquire failed for device: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_post_acquire\0".as_ptr()) as *const u8), (249 as i32), (*((*(entry)).dev)).id) };
                    break '__lbl_post_acquire_rollback;
                }
            }
        }
        return rc;
    } // label: post_acquire_rollback
    {
        entry = { {
}
(((((((((*(entry)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(entry)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!((((*(entry)).ops).vm_pre_hw_release).is_some())) {
                continue '__kf_loop_2;
            }
            rc = ((((*(entry)).ops).vm_pre_hw_release).unwrap_unchecked())((*(entry)).data);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]post_acquire failed during rollback for device: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_post_acquire\0".as_ptr()) as *const u8), (266 as i32), (*((*(entry)).dev)).id) };
                break '__kf_loop_2;
            }
        }
    }
    return rc;
    0 as i32
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_pre_release(mut kms: *mut sde_kms) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut entry: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    let mut rc: i32 = 0 as i32;
    '__lbl_pre_release_rollback: {
        r#priv = (((*((*(kms)).dev)).dev_private) as *mut msm_drm_private);
        rc = (0 as i32);
        {
            entry = { {
}
((((((((*((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!((((*(entry)).ops).vm_pre_hw_release).is_some())) {
                    continue '__kf_loop_1;
                }
                rc = ((((*(entry)).ops).vm_pre_hw_release).unwrap_unchecked())((*(entry)).data);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]pre_release failed for device: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_pre_release\0".as_ptr()) as *const u8), (287 as i32), (*((*(entry)).dev)).id) };
                    break '__lbl_pre_release_rollback;
                }
            }
        }
        return rc;
    } // label: pre_release_rollback
    {
        entry = { {
}
(((((((((*(entry)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(entry)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!((((*(entry)).ops).vm_post_hw_acquire).is_some())) {
                continue '__kf_loop_2;
            }
            rc = ((((*(entry)).ops).vm_post_hw_acquire).unwrap_unchecked())((*(entry)).data);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]post_acquire failed during rollback for device: %d\n\0".as_ptr()) as *const u8), ((b"sde_vm_pre_release\0".as_ptr()) as *const u8), (304 as i32), (*((*(entry)).dev)).id) };
                break '__kf_loop_2;
            }
        }
    }
    return rc;
    0 as i32
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_request_valid(mut sde_kms: *mut sde_kms, mut old_state: u32, mut new_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut vm_owns_hw: bool = sde_vm_owns_hw(sde_kms);
    match ((new_state) as i128) {
        1 | 0 => '__kf_sw_1: {
            if ((((old_state) == ((((1 as i32)) as u32)))) || ((!(vm_owns_hw)))) {
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((old_state) == ((((2 as i32)) as u32)))) && ((((sde_in_trusted_vm(((sde_kms) as *const sde_kms))) as i32)) != 0)) {
                rc = (0 as i32);
            } else {
                if ((((old_state) != ((((1 as i32)) as u32)))) || ((((((vm_owns_hw) as i32)) != 0) && ((!(sde_in_trusted_vm(((sde_kms) as *const sde_kms)))))))) {
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid vm request\n\0".as_ptr()) as *const u8), ((b"sde_vm_request_valid\0".as_ptr()) as *const u8), (333 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"old req: %d new req: %d owns_hw: %d, rc: %d\n\0".as_ptr()) as *const u8), old_state, new_state, ((vm_owns_hw) as i32), rc);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vm_request_valid\0".as_ptr()) as *const u8), (339 as i32), ((-1i128) as i32), old_state, new_state, ((vm_owns_hw) as i32), rc, (3235823343 as u32));
    return rc;
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vm_msg_send(mut sde_vm: *mut sde_vm, mut msg: *mut core::ffi::c_void, mut msg_size: u64) -> i32 {
    if (!(!(sde_vm).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return sde_vm_msgq_send(sde_vm, msg, msg_size);
}

