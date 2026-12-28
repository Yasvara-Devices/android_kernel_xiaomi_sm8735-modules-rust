// ===========================================================================
// LAYER 1: Module Core Logic — msm_gem_prime
// Source: qcom/opensource/display-drivers/msm/msm_gem_prime.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_get_sg_table(mut obj: *mut drm_gem_object) -> *mut sg_table {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut npages: i32 = (((((*(obj)).size) >> (((12 as i32)) as u32))) as i32);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!((*(msm_obj)).pages).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_prime_23();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    }
    return drm_prime_pages_to_sg((*(obj)).dev, (*(msm_obj)).pages, ((npages) as u32));
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_vmap(mut obj: *mut drm_gem_object, mut map: *mut iosys_map) -> i32 {
    (*(map)).vaddr = msm_gem_get_vaddr(obj);
    return ((IS_ERR_OR_NULL((((*(map)).vaddr) as *const core::ffi::c_void))) as i32);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_vunmap(mut obj: *mut drm_gem_object, mut map: *mut iosys_map) {
    msm_gem_put_vaddr(obj);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_mmap(mut obj: *mut drm_gem_object, mut vma: *mut vm_area_struct) -> i32 {
    let mut ret: i32 = drm_gem_mmap_obj(obj, (*(obj)).size, vma);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    return msm_gem_mmap_obj((((*(vma)).vm_private_data) as *mut drm_gem_object), vma);
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_import_sg_table(mut dev: *mut drm_device, mut attach: *mut dma_buf_attachment, mut sg: *mut sg_table) -> *mut drm_gem_object {
    return msm_gem_import(dev, (*(attach)).dmabuf, sg);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_pin(mut obj: *mut drm_gem_object) -> i32 {
    if (!(!((*(obj)).import_attach).is_null())) {
        msm_gem_get_pages(obj);
    }
    return (0 as i32);
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_unpin(mut obj: *mut drm_gem_object) {
    if (!(!((*(obj)).import_attach).is_null())) {
        msm_gem_put_pages(obj);
    }
}

// source line 118
unsafe extern "C" fn msm_gem_prime_get_vmid_flags(mut dma_buf: *mut dma_buf, mut kms: *mut msm_kms, mut vmid_flags: *mut msm_gem_prime_vmid_flags, mut dma_map_attrs: *mut u64) -> i32 {
    let mut vmid_list: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut perms_list: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut nelems: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    ret = mem_buf_dma_buf_copy_vmperm(dma_buf, (((&raw mut (vmid_list))) as *mut *mut i32), (((&raw mut (perms_list))) as *mut *mut i32), (((&raw mut (nelems))) as *mut i32));
    if (ret) != 0 {
        __drm_err(((b"get vmid list failure, ret:%d\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (nelems))) { break '__kf_loop_1; }
            if (((((*(vmid_list).wrapping_offset((i) as isize))) == ((45 as i32)))) && ((((!(((*((*(kms)).funcs)).in_trusted_vm).is_some()))) || ((!((((*((*(kms)).funcs)).in_trusted_vm).unwrap_unchecked())(((kms) as *const msm_kms)))))))) {
                (*(vmid_flags)).is_tvm = ((1 as i32)) != 0;
                (*(dma_map_attrs)) = (262144 as u64);
            }
            if (((*(vmid_list).wrapping_offset((i) as isize))) == ((10 as i32))) {
                (*(vmid_flags)).is_cp_pixel = ((1 as i32)) != 0;
                (*(vmid_flags)).is_tvm = ((0 as i32)) != 0;
                (*(dma_map_attrs)) = (0 as u64);
                break '__kf_loop_1;
            } else {
                if (((*(vmid_list).wrapping_offset((i) as isize))) == ((29 as i32))) {
                    (*(vmid_flags)).is_cam_preview = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                } else {
                    if (((*(vmid_list).wrapping_offset((i) as isize))) == ((17 as i32))) {
                        (*(vmid_flags)).is_sec_display = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    kfree(((vmid_list) as *const core::ffi::c_void));
    kfree(((perms_list) as *const core::ffi::c_void));
    return ret;
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_prime_import(mut dev: *mut drm_device, mut dma_buf: *mut dma_buf) -> *mut drm_gem_object {
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut attach_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    let mut vmid_flags: msm_gem_prime_vmid_flags = core::mem::zeroed::<msm_gem_prime_vmid_flags>();
    let mut lazy_unmap: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut dma_map_attrs: u64 = 0 as u64;
    '__lbl_fail_put: {
        '__lbl_fail_detach: {
            '__lbl_fail_unmap: {
                sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                attach_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                vmid_flags = { let mut __init: msm_gem_prime_vmid_flags = core::mem::zeroed();
__init.is_tvm = ((0 as i32)) != 0;
__init };
                lazy_unmap = ((1 as i32)) != 0;
                dma_map_attrs = (0 as u64);
                if (((!(!(dma_buf).is_null()))) || ((!(!((*(dev)).dev_private).is_null())))) {
                    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_gem_object);
                }
                r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
                kms = (*(r#priv)).kms;
                if ((!((*(dma_buf)).r#priv).is_null()) && ((!(((*((*(dma_buf)).ops)).begin_cpu_access).is_some())))) {
                    obj = (((*(dma_buf)).r#priv) as *mut drm_gem_object);
                    if (((*(obj)).dev) == (dev)) {
                        drm_gem_object_get(obj);
                        return obj;
                    }
                }
                if (!(((*((*(dev)).driver)).gem_prime_import_sg_table).is_some())) {
                    __drm_err(((b"NULL gem_prime_import_sg_table\n\0".as_ptr()) as *const u8));
                    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_gem_object);
                }
                get_dma_buf(dma_buf);
                if (((!(!(kms).is_null()))) || ((!(((*((*(kms)).funcs)).get_address_space_device).is_some())))) {
                    __drm_err(((b"invalid kms ops\n\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_put;
                }
                ret = msm_gem_prime_get_vmid_flags(dma_buf, kms, (((&raw mut (vmid_flags))) as *mut msm_gem_prime_vmid_flags), (((&raw mut (dma_map_attrs))) as *mut u64));
                if (ret) != 0 {
                    break '__lbl_fail_put;
                }
                if (vmid_flags).is_cp_pixel {
                    attach_dev = (((*((*(kms)).funcs)).get_address_space_device).unwrap_unchecked())(kms, (((2 as i32)) as u32));
                    if (!(!(attach_dev).is_null())) {
                        attach_dev = (((*((*(kms)).funcs)).get_address_space_device).unwrap_unchecked())(kms, (0 as u32));
                    }
                } else {
                    if ((((((false) || (((((vmid_flags).is_tvm) as i32)) != 0))) || (((((vmid_flags).is_cam_preview) as i32)) != 0))) || (((((vmid_flags).is_sec_display) as i32)) != 0)) {
                        attach_dev = (*(dev)).dev;
                        lazy_unmap = ((0 as i32)) != 0;
                    } else {
                        attach_dev = (((*((*(kms)).funcs)).get_address_space_device).unwrap_unchecked())(kms, (0 as u32));
                    }
                }
                if (!(!(attach_dev).is_null())) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"attaching dma buf with default drm device\n\0".as_ptr()) as *const u8));
                    attach_dev = (*(dev)).dev;
                }
                attach = dma_buf_attach(dma_buf, attach_dev);
                if __kforge_is_err(((attach) as *const core::ffi::c_void)) {
                    __drm_err(((b"dma_buf_attach failure, err=%ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((attach) as *const core::ffi::c_void)));
                    return ((ERR_CAST(((attach) as *const core::ffi::c_void))) as *mut drm_gem_object);
                }
                if lazy_unmap {
                    { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((131072 as u64))); *__lp = __nv; __nv };
                }
                { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | (dma_map_attrs)); *__lp = __nv; __nv };
                if (((((!((vmid_flags).is_tvm))) && ((!((vmid_flags).is_cam_preview))))) && ((!((vmid_flags).is_sec_display)))) {
                    sgt = dma_buf_map_attachment_unlocked(attach, (0 as u32));
                    if __kforge_is_err(((sgt) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err(((sgt) as *const core::ffi::c_void))) as i32);
                        __drm_err(((b"dma_buf_map_attachment failure, err=%d\n\0".as_ptr()) as *const u8), ret);
                        break '__lbl_fail_detach;
                    }
                } else {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"deferring dma_buf_map_attachment; tvm:%d, sec_cam:%d, sec_disp:%d\n\0".as_ptr()) as *const u8), (((vmid_flags).is_tvm) as i32), (((vmid_flags).is_cam_preview) as i32), (((vmid_flags).is_sec_display) as i32));
                }
                obj = (((*((*(dev)).driver)).gem_prime_import_sg_table).unwrap_unchecked())(dev, attach, sgt);
                if __kforge_is_err(((obj) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err(((obj) as *const core::ffi::c_void))) as i32);
                    __drm_err(((b"gem_prime_import_sg_table failure, err=%d\n\0".as_ptr()) as *const u8), ret);
                    break '__lbl_fail_unmap;
                }
                (*(obj)).import_attach = attach;
                return obj;
            } // label: fail_unmap
            if !(sgt).is_null() {
                dma_buf_unmap_attachment_unlocked(attach, sgt, (0 as u32));
            }
        } // label: fail_detach
        dma_buf_detach(dma_buf, attach);
    } // label: fail_put
    dma_buf_put(dma_buf);
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut drm_gem_object);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object)
}

