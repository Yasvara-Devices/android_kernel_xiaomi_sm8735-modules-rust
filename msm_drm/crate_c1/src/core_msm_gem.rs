// ===========================================================================
// LAYER 1: Module Core Logic — msm_gem
// Source: qcom/opensource/display-drivers/msm/msm_gem.c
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
    pub static vm_ops: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.fault = Some(msm_gem_fault);
__init.open = Some(drm_gem_vm_open);
__init.close = Some(drm_gem_vm_close);
__init } };
    pub static msm_gem_object_funcs: drm_gem_object_funcs = unsafe { { let mut __init: drm_gem_object_funcs = core::mem::zeroed();
__init.free = Some(msm_gem_free_object);
__init.pin = Some(msm_gem_prime_pin);
__init.unpin = Some(msm_gem_prime_unpin);
__init.get_sg_table = Some(msm_gem_prime_get_sg_table);
__init.vmap = Some(msm_gem_prime_vmap);
__init.vunmap = Some(msm_gem_prime_vunmap);
__init.vm_ops = (((&raw const (vm_ops))) as *const vm_operations_struct);
__init } };
}
use __globals::vm_ops;
use __globals::msm_gem_object_funcs;

// source line 42
unsafe extern "C" fn physaddr(mut obj: *mut drm_gem_object) -> u64 {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut r#priv: *mut msm_drm_private = (((*((*(obj)).dev)).dev_private) as *mut msm_drm_private);
    return (((((*((*(msm_obj)).vram_node)).start) << (((12 as i32)) as u32))).wrapping_add(((*(r#priv)).vram).paddr));
}

// source line 50
unsafe extern "C" fn use_pages(mut obj: *mut drm_gem_object) -> bool {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    return (!(!((*(msm_obj)).vram_node).is_null()));
}

// source line 57
unsafe extern "C" fn get_pages_vram(mut obj: *mut drm_gem_object, mut npages: i32) -> *mut *mut page {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut r#priv: *mut msm_drm_private = (((*((*(obj)).dev)).dev_private) as *mut msm_drm_private);
    let mut paddr: u64 = 0 as u64;
    let mut p: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    p = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((npages) as u64), (8u64), (3264 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((npages) as u64), (8u64), (3264 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut page);
    if (!(!(p).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut *mut page);
    }
    spin_lock((((&raw mut ((*(r#priv)).vram).lock)) as *mut spinlock));
    ret = drm_mm_insert_node((((&raw mut ((*(r#priv)).vram).mm)) as *mut drm_mm), (*(msm_obj)).vram_node, ((npages) as u64));
    spin_unlock((((&raw mut ((*(r#priv)).vram).lock)) as *mut spinlock));
    if (ret) != 0 {
        kvfree(((p) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut *mut page);
    }
    paddr = physaddr(obj);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (npages))) { break '__kf_loop_1; }
            (*(p).wrapping_offset((i) as isize)) = (((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())).wrapping_offset((((paddr) >> (((12 as i32)) as u32))) as isize);
            { let __old = paddr; let __nv = __old.wrapping_add((4096 as u64)); paddr = __nv; __nv };
        }
    }
    return p;
}

// source line 86
unsafe extern "C" fn get_pages(mut obj: *mut drm_gem_object) -> *mut *mut page {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut aspace_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut p: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut npages: i32 = 0 as i32;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        if !((*(obj)).import_attach).is_null() {
            return (*(msm_obj)).pages;
        }
        if (!(!((*(msm_obj)).pages).is_null())) {
            dev = (*(obj)).dev;
            npages = (((((*(obj)).size) >> (((12 as i32)) as u32))) as i32);
            if use_pages(obj) {
                p = drm_gem_get_pages(obj);
            } else {
                p = get_pages_vram(obj, npages);
            }
            if __kforge_is_err(((p) as *const core::ffi::c_void)) {
                { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] could not get pages: %ld\n\0".as_ptr()) as *const u8), ((b"get_pages\0".as_ptr()) as *const u8), (106 as i32), __kforge_ptr_err(((p) as *const core::ffi::c_void)));
 };
                return p;
            }
            (*(msm_obj)).pages = p;
            (*(msm_obj)).sgt = drm_prime_pages_to_sg(dev, p, ((npages) as u32));
            if __kforge_is_err((((*(msm_obj)).sgt) as *const core::ffi::c_void)) {
                ptr = ERR_CAST((((*(msm_obj)).sgt) as *const core::ffi::c_void));
                { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] failed to allocate sgt\n\0".as_ptr()) as *const u8), ((b"get_pages\0".as_ptr()) as *const u8), (116 as i32));
 };
                (*(msm_obj)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                return ((ptr) as *mut *mut page);
            }
            if !((*(msm_obj)).vram_node).is_null() {
                break '__lbl_end;
            } else {
                if ((((*(msm_obj)).flags) & ((((393216 as i32)) as u32)))) != 0 {
                    aspace_dev = msm_gem_get_aspace_device((*(msm_obj)).aspace);
                    if !(aspace_dev).is_null() {
                        dma_map_sg_attrs(aspace_dev, (*((*(msm_obj)).sgt)).sgl, (((*((*(msm_obj)).sgt)).nents) as i32), (0 as u32), (0 as u64));
                        { let __lp = ((&raw mut (*(msm_obj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1073741824 as i32)) as u32))); *__lp = __nv; __nv };
                    } else {
                        __drm_err(((b"failed to get aspace_device\n\0".as_ptr()) as *const u8));
                    }
                }
            }
        }
    } // label: end
    return (*(msm_obj)).pages;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page)
}

// source line 144
unsafe extern "C" fn put_pages_vram(mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut r#priv: *mut msm_drm_private = (((*((*(obj)).dev)).dev_private) as *mut msm_drm_private);
    spin_lock((((&raw mut ((*(r#priv)).vram).lock)) as *mut spinlock));
    drm_mm_remove_node((*(msm_obj)).vram_node);
    spin_unlock((((&raw mut ((*(r#priv)).vram).lock)) as *mut spinlock));
    kvfree((((*(msm_obj)).pages) as *const core::ffi::c_void));
}

// source line 156
unsafe extern "C" fn put_pages(mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    if !((*(msm_obj)).pages).is_null() {
        if !((*(msm_obj)).sgt).is_null() {
            sg_free_table((*(msm_obj)).sgt);
            kfree((((*(msm_obj)).sgt) as *const core::ffi::c_void));
        }
        if use_pages(obj) {
            drm_gem_put_pages(obj, (*(msm_obj)).pages, ((1 as i32)) != 0, ((0 as i32)) != 0);
        } else {
            put_pages_vram(obj);
        }
        (*(msm_obj)).pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    }
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_get_pages(mut obj: *mut drm_gem_object) -> *mut *mut page {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut p: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    if ({ let mut __ret_warn_on: i32 = (((!((!((((((*(msm_obj)).madv) as i32)) != ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_7();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
        return ((__kforge_err_ptr((((((16 as i32)).wrapping_neg()) as i64)) as i64)) as *mut *mut page);
    }
    p = get_pages(obj);
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    return p;
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_put_pages(mut obj: *mut drm_gem_object) {
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_sync(mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut aspace_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(!(obj).is_null())) {
        return;
    }
    msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    if !((*(msm_obj)).vram_node).is_null() {
        return;
    }
    aspace_dev = msm_gem_get_aspace_device((*(msm_obj)).aspace);
    if !(aspace_dev).is_null() {
        dma_sync_sg_for_device(aspace_dev, (*((*(msm_obj)).sgt)).sgl, (((*((*(msm_obj)).sgt)).nents) as i32), (0 as u32));
    } else {
        __drm_err(((b"failed to get aspace_device\n\0".as_ptr()) as *const u8));
    }
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_mmap_obj(mut obj: *mut drm_gem_object, mut vma: *mut vm_area_struct) -> i32 {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    vm_flags_mod(vma, (268435456 as u64), (1024 as u64));
    if ((((*(msm_obj)).flags) & ((((131072 as i32)) as u32)))) != 0 {
        (*(vma)).vm_page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((vm_get_page_prot((*(vma)).vm_flags)).pgprot) & ((!((28 as u64)))))) | ((27021597764222984 as u64)));
__init };
    } else {
        if ((((*(msm_obj)).flags) & ((((262144 as i32)) as u32)))) != 0 {
            (*(vma)).vm_page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((vm_get_page_prot((*(vma)).vm_flags)).pgprot) & ((!((28 as u64)))))) | ((27021597764222988 as u64)));
__init };
        } else {
            vma_set_file(vma, (*(obj)).filp);
            (*(vma)).vm_pgoff = (0 as u64);
            (*(vma)).vm_page_prot = vm_get_page_prot((*(vma)).vm_flags);
        }
    }
    return (0 as i32);
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_mmap(mut filp: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    let mut ret: i32 = drm_gem_mmap(filp, vma);
    if (ret) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"mmap failed: %d\n\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    return msm_gem_mmap_obj((((*(vma)).vm_private_data) as *mut drm_gem_object), vma);
}

// source line 274
unsafe extern "C" fn msm_gem_fault(mut vmf: *mut vm_fault) -> u32 {
    let mut vma: *mut vm_area_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vm_area_struct);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut pages: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut pfn: u64 = 0 as u64;
    let mut pgoff: u64 = 0 as u64;
    let mut err: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_out_unlock: {
            vma = (*(vmf)).vma;
            obj = (((*(vma)).vm_private_data) as *mut drm_gem_object);
            msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
            err = mutex_lock_interruptible((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
            if (err) != 0 {
                ret = (((256 as i32)) as u32);
                break '__lbl_out;
            }
            if ({ let mut __ret_warn_on: i32 = (((!((!((((((*(msm_obj)).madv) as i32)) != ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_8();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
                return (((2 as i32)) as u32);
            }
            pages = get_pages(obj);
            if __kforge_is_err(((pages) as *const core::ffi::c_void)) {
                ret = vmf_error(((__kforge_ptr_err(((pages) as *const core::ffi::c_void))) as i32));
                break '__lbl_out_unlock;
            }
            pgoff = (((((*(vmf)).address).wrapping_sub((*(vma)).vm_start))) >> (((12 as i32)) as u32));
            pfn = (((((((((*(pages).wrapping_offset((pgoff) as isize))) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64);
            ret = vmf_insert_mixed(vma, (*(vmf)).address, pfn);
        } // label: out_unlock
        mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    } // label: out
    return ret;
    0 as u32
}

// source line 326
unsafe extern "C" fn mmap_offset(mut obj: *mut drm_gem_object) -> u64 {
    let mut dev: *mut drm_device = (*(obj)).dev;
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut ret: i32 = 0 as i32;
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(msm_obj)).lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_9();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    ret = drm_gem_create_mmap_offset(obj);
    if (ret) != 0 {
        { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] could not allocate mmap offset\n\0".as_ptr()) as *const u8), ((b"mmap_offset\0".as_ptr()) as *const u8), (338 as i32));
 };
        return (0 as u64);
    }
    return drm_vma_node_offset_addr((((&raw mut (*(obj)).vma_node)) as *mut drm_vma_offset_node));
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_mmap_offset(mut obj: *mut drm_gem_object) -> u64 {
    let mut offset: u64 = 0 as u64;
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    offset = mmap_offset(obj);
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    return offset;
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_get_dma_addr(mut obj: *mut drm_gem_object) -> u64 {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    if (!(!((*(msm_obj)).sgt).is_null())) {
        sgt = dma_buf_map_attachment_unlocked((*(obj)).import_attach, (0 as u32));
        if IS_ERR_OR_NULL(((sgt) as *const core::ffi::c_void)) {
            __drm_err(((b"dma_buf_map_attachment failure, err=%ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((sgt) as *const core::ffi::c_void)));
            return (0 as u64);
        }
        (*(msm_obj)).sgt = sgt;
    }
    return (*((*((*(msm_obj)).sgt)).sgl)).dma_address;
}

// source line 379
unsafe extern "C" fn add_vma(mut obj: *mut drm_gem_object, mut aspace: *mut msm_gem_address_space) -> *mut msm_gem_vma {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut vma: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(msm_obj)).lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_10();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    vma = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_gem_vma);
    if (!(!(vma).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_gem_vma);
    }
    (*(vma)).aspace = aspace;
    (*(msm_obj)).aspace = aspace;
    list_add_tail((((&raw mut (*(vma)).list)) as *mut list_head), (((&raw mut (*(msm_obj)).vmas)) as *mut list_head));
    return vma;
}

// source line 399
unsafe extern "C" fn lookup_vma(mut obj: *mut drm_gem_object, mut aspace: *mut msm_gem_address_space) -> *mut msm_gem_vma {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut vma: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(msm_obj)).lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        vma = { {
}
((((((((*((((&raw mut (*(msm_obj)).vmas)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_vma) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_gem_vma = { {
}
(((((((((*(vma)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_vma) }; vma = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vma)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(msm_obj)).vmas)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(vma)).aspace) == (aspace)) {
                return vma;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
}

// source line 415
unsafe extern "C" fn del_vma(mut vma: *mut msm_gem_vma) {
    if (!(!(vma).is_null())) {
        return;
    }
    list_del((((&raw mut (*(vma)).list)) as *mut list_head));
    kfree(((vma) as *const core::ffi::c_void));
}

// source line 426
unsafe extern "C" fn put_iova(mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut vma: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    let mut tmp: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(msm_obj)).lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_12();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        { { let __v: *mut msm_gem_vma = { {
}
((((((((*((((&raw mut (*(msm_obj)).vmas)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_vma) }; vma = __v; __v }; { let __v: *mut msm_gem_vma = { {
}
(((((((((*(vma)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_vma) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_gem_vma = tmp; vma = __v; __v }; { let __v: *mut msm_gem_vma = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((184 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_vma) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(vma)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(msm_obj)).vmas)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            msm_gem_unmap_vma((*(vma)).aspace, vma, (*(msm_obj)).sgt, (*(msm_obj)).flags);
            (*(msm_obj)).aspace = (*(vma)).aspace;
            del_vma(vma);
        }
    }
}

// source line 447
unsafe extern "C" fn msm_gem_get_iova_locked(mut obj: *mut drm_gem_object, mut aspace: *mut msm_gem_address_space, mut iova: *mut u64) -> i32 {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut vma: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut pages: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut reattach: bool = false;
    let mut dma_map_attrs: u64 = 0 as u64;
    '__lbl_fail: {
        msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        ret = (0 as i32);
        { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(msm_obj)).lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_13();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        vma = lookup_vma(obj, aspace);
        dev = msm_gem_get_aspace_device(aspace);
        if (!(!(vma).is_null())) {
            reattach = ((0 as i32)) != 0;
            if ((((!(dev).is_null()) && (!((*(obj)).import_attach).is_null()))) && (((((dev) != ((*((*(obj)).import_attach)).dev))) || (((((*(msm_obj)).obj_dirty) as i32)) != 0)))) {
                if (((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,smmu_sde_unsec\0".as_ptr()) as *const u8))) != 0) && ((of_device_is_compatible((((*((*((*(obj)).import_attach)).dev)).of_node) as *const device_node), ((b"qcom,smmu_sde_sec\0".as_ptr()) as *const u8))) != 0)) {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_gem_get_iova_locked\0".as_ptr()) as *const u8), (474 as i32), ((-1i128) as i32), (*((*(obj)).import_attach)).dev, dev, (*(msm_obj)).sgt, (((*(msm_obj)).obj_dirty) as i32), (3235823343 as u32));
                    __drm_err(((b"gem obj found mapped to %s, now requesting map on %s\0".as_ptr()) as *const u8), dev_name((((*((*(obj)).import_attach)).dev) as *const device)), dev_name(((dev) as *const device)));
                    return ((22 as i32)).wrapping_neg();
                }
                dmabuf = (*((*(obj)).import_attach)).dmabuf;
                dma_map_attrs = (*((*(obj)).import_attach)).dma_map_attrs;
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"detach nsec-dev:%pK attach sec-dev:%pK\n\0".as_ptr()) as *const u8), (*((*(obj)).import_attach)).dev, dev);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_gem_get_iova_locked\0".as_ptr()) as *const u8), (486 as i32), ((-1i128) as i32), (*((*(obj)).import_attach)).dev, dev, (*(msm_obj)).sgt, (((*(msm_obj)).obj_dirty) as i32), (3235823343 as u32));
                if !((*(msm_obj)).sgt).is_null() {
                    dma_buf_unmap_attachment_unlocked((*(obj)).import_attach, (*(msm_obj)).sgt, (0 as u32));
                }
                dma_buf_detach(dmabuf, (*(obj)).import_attach);
                (*(obj)).import_attach = dma_buf_attach(dmabuf, dev);
                if __kforge_is_err((((*(obj)).import_attach) as *const core::ffi::c_void)) {
                    __drm_err(((b"dma_buf_attach failure, err=%ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(obj)).import_attach) as *const core::ffi::c_void)));
                    ret = ((__kforge_ptr_err((((*(obj)).import_attach) as *const core::ffi::c_void))) as i32);
                    return ret;
                }
                { let __lp = ((&raw mut (*((*(obj)).import_attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | (dma_map_attrs)); *__lp = __nv; __nv };
                (*(msm_obj)).obj_dirty = ((0 as i32)) != 0;
                reattach = ((1 as i32)) != 0;
            }
            if ((((((((*(msm_obj)).flags) & ((((1073741824 as i32)) as u32)))) != 0) && ((!(!((*(msm_obj)).sgt).is_null()))))) || ((((reattach) as i32)) != 0)) {
                ret = msm_gem_delayed_import(obj);
                if (ret) != 0 {
                    __drm_err(((b"delayed dma-buf import failed %d\n\0".as_ptr()) as *const u8), ret);
                    (*(msm_obj)).obj_dirty = ((1 as i32)) != 0;
                    return ret;
                }
            }
            vma = add_vma(obj, aspace);
            if __kforge_is_err(((vma) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((vma) as *const core::ffi::c_void))) as i32);
                return ret;
            }
            pages = get_pages(obj);
            if __kforge_is_err(((pages) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((pages) as *const core::ffi::c_void))) as i32);
                break '__lbl_fail;
            }
            ret = msm_gem_map_vma(aspace, vma, (*(msm_obj)).sgt, (((((*(obj)).size) >> (((12 as i32)) as u32))) as i32), (*(msm_obj)).flags);
            if (ret) != 0 {
                break '__lbl_fail;
            }
        }
        (*(iova)) = (*(vma)).iova;
        if ((!(aspace).is_null()) && ((!((*(msm_obj)).in_active_list)))) {
            mutex_lock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
            msm_gem_add_obj_to_aspace_active_list(aspace, obj);
            mutex_unlock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
        }
        if ((((((!(dev).is_null()) && ((!(dev_is_dma_coherent(dev)))))) && (((((*(msm_obj)).flags) & ((((65536 as i32)) as u32)))) != 0))) && (!((*(msm_obj)).sgt).is_null())) {
            dma_sync_sg_for_device(dev, (*((*(msm_obj)).sgt)).sgl, (((*((*(msm_obj)).sgt)).nents) as i32), (0 as u32));
        }
        return (0 as i32);
    } // label: fail
    del_vma(vma);
    return ret;
    0 as i32
}

// source line 567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_get_iova(mut obj: *mut drm_gem_object, mut aspace: *mut msm_gem_address_space, mut iova: *mut u64) -> i32 {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut ret: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    ret = msm_gem_get_iova_locked(obj, aspace, iova);
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    return ret;
}

// source line 583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_iova(mut obj: *mut drm_gem_object, mut aspace: *mut msm_gem_address_space) -> u64 {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut vma: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    vma = lookup_vma(obj, aspace);
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    { let mut __ret_warn_on: i32 = (((!((!((!(!(vma).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_14();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return (if !(vma).is_null() { (*(vma)).iova } else { (0 as u64) });
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_unpin_iova(mut obj: *mut drm_gem_object, mut aspace: *mut msm_gem_address_space) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut vma: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    vma = lookup_vma(obj, aspace);
    if (!(({ let mut __ret_warn_on: i32 = (((!((!((!(!(vma).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_15();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0)) {
        msm_gem_unmap_vma((*(vma)).aspace, vma, (*(msm_obj)).sgt, (*(msm_obj)).flags);
    }
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
}

// source line 618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_put_iova(mut obj: *mut drm_gem_object, mut aspace: *mut msm_gem_address_space) {
}

// source line 629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_aspace_domain_attach_detach_update(mut aspace: *mut msm_gem_address_space, mut is_detach: bool) {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut aclient: *mut aspace_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aspace_client);
    let mut ret: i32 = 0 as i32;
    let mut iova: u64 = 0 as u64;
    if (!(!(aspace).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
    if is_detach {
        {
            aclient = { {
}
((((((((*((((&raw mut (*(aspace)).clients)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aspace_client) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut aspace_client = { {
}
(((((((((*(aclient)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aspace_client) }; aclient = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(aclient)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(aspace)).clients)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((*(aclient)).cb).is_some() {
                    (((*(aclient)).cb).unwrap_unchecked())((*(aclient)).cb_data, is_detach);
                }
            }
        }
        {
            msm_obj = { {
}
((((((((*((((&raw mut (*(aspace)).active_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_gem_object = { {
}
(((((((((*(msm_obj)).iova_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) }; msm_obj = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(msm_obj)).iova_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(aspace)).active_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                obj = (((&raw mut (*(msm_obj)).base)) as *mut drm_gem_object);
                if !((*(obj)).import_attach).is_null() {
                    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
                    put_iova(obj);
                    (*(msm_obj)).obj_dirty = ((1 as i32)) != 0;
                    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
                }
            }
        }
    } else {
        {
            msm_obj = { {
}
((((((((*((((&raw mut (*(aspace)).active_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_gem_object = { {
}
(((((((((*(msm_obj)).iova_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) }; msm_obj = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(msm_obj)).iova_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(aspace)).active_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                obj = (((&raw mut (*(msm_obj)).base)) as *mut drm_gem_object);
                ret = msm_gem_get_iova(obj, aspace, (((&raw mut (iova))) as *mut u64));
                if (ret) != 0 {
                    mutex_unlock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
                    return;
                }
            }
        }
        {
            aclient = { {
}
((((((((*((((&raw mut (*(aspace)).clients)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aspace_client) };
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut aspace_client = { {
}
(((((((((*(aclient)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aspace_client) }; aclient = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(aclient)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(aspace)).clients)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                if ((*(aclient)).cb).is_some() {
                    (((*(aclient)).cb).unwrap_unchecked())((*(aclient)).cb_data, is_detach);
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
}

// source line 687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_dumb_create(mut file: *mut drm_file, mut dev: *mut drm_device, mut args: *mut drm_mode_create_dumb) -> i32 {
    (*(args)).pitch = ((align_pitch((((*(args)).width) as i32), (((*(args)).bpp) as i32))) as u32);
    (*(args)).size = (((((((((*(args)).pitch).wrapping_mul((*(args)).height))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as u64);
    return msm_gem_new_handle(dev, file, (((*(args)).size) as u32), (((65537 as i32)) as u32), (((&raw mut (*(args)).handle)) as *mut u32), ((b"dumb\0".as_ptr()) as *mut u8));
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_dumb_map_offset(mut file: *mut drm_file, mut dev: *mut drm_device, mut handle: u32, mut offset: *mut u64) -> i32 {
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut ret: i32 = 0 as i32;
    '__lbl_fail: {
        ret = (0 as i32);
        obj = drm_gem_object_lookup(file, handle);
        if ((obj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object))) {
            ret = ((2 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        (*(offset)) = msm_gem_mmap_offset(obj);
        drm_gem_object_put(obj);
    } // label: fail
    return ret;
    0 as i32
}

// source line 717
unsafe extern "C" fn get_vaddr(mut obj: *mut drm_gem_object, mut madv: u32) -> *mut core::ffi::c_void {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut map: iosys_map = core::mem::zeroed::<iosys_map>();
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut pages: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    '__lbl_fail: {
        msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
        if ({ let mut __ret_warn_on: i32 = (((!((!((((((*(msm_obj)).madv) as u32)) > (madv))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_16();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            { {
}
_dev_err((((*((*(obj)).dev)).dev) as *const device), ((b"[%s:%d] Invalid madv state: %u vs %u\n\0".as_ptr()) as *const u8), ((b"get_vaddr\0".as_ptr()) as *const u8), (731 as i32), (((*(msm_obj)).madv) as i32), madv);
 };
            mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
            return __kforge_err_ptr((((((16 as i32)).wrapping_neg()) as i64)) as i64);
        }
        { let __lp = ((&raw mut (*(msm_obj)).vmap_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (!(!((*(msm_obj)).vaddr).is_null())) {
            pages = get_pages(obj);
            if __kforge_is_err(((pages) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((pages) as *const core::ffi::c_void))) as i32);
                break '__lbl_fail;
            }
            if !((*(obj)).import_attach).is_null() {
                if ((((!((*(obj)).dev).is_null()) && (!((*((*(obj)).dev)).dev).is_null()))) && ((!(dev_is_dma_coherent((*((*(obj)).dev)).dev))))) {
                    ret = dma_buf_begin_cpu_access((*((*(obj)).import_attach)).dmabuf, (0 as u32));
                    if (ret) != 0 {
                        break '__lbl_fail;
                    }
                }
                ret = dma_buf_vmap_unlocked((*((*(obj)).import_attach)).dmabuf, (((&raw mut (map))) as *mut iosys_map));
                if (ret) != 0 {
                    break '__lbl_fail;
                }
                (*(msm_obj)).vaddr = (map).vaddr;
            } else {
                (*(msm_obj)).vaddr = vmap(pages, (((((*(obj)).size) >> (((12 as i32)) as u32))) as u32), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((36028797018963968 as u64)));
__init });
            }
            if (((*(msm_obj)).vaddr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
        }
        mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
        return (*(msm_obj)).vaddr;
    } // label: fail
    { let __lp = ((&raw mut (*(msm_obj)).vmap_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    return __kforge_err_ptr((((ret) as i64)) as i64);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_get_vaddr(mut obj: *mut drm_gem_object) -> *mut core::ffi::c_void {
    return get_vaddr(obj, (0 as u32));
}

// source line 797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_put_vaddr(mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    { let mut __ret_warn_on: i32 = (((!((!((((((*(msm_obj)).vmap_count) as i32)) < ((1 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_17();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    { let __lp = ((&raw mut (*(msm_obj)).vmap_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
}

// source line 810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_madvise(mut obj: *mut drm_gem_object, mut madv: u32) -> i32 {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*((((*((*(obj)).dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_18();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((((*(msm_obj)).madv) as i32)) != ((2 as i32))) {
        (*(msm_obj)).madv = ((madv) as u8);
    }
    madv = (((*(msm_obj)).madv) as u32);
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    return ((((madv) != ((((2 as i32)) as u32)))) as i32);
}

// source line 828
unsafe extern "C" fn msm_gem_vunmap_locked(mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut map: iosys_map = { let mut __init: iosys_map = core::mem::zeroed();
__init.vaddr = (*(msm_obj)).vaddr;
__init.is_iomem = ((0 as i32)) != 0;
__init };
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(msm_obj)).lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_19();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((!(!((*(msm_obj)).vaddr).is_null()))) || (({ let mut __ret_warn_on: i32 = (((!((!((!(is_vunmapable(msm_obj)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_20();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0)) {
        return;
    }
    if !((*(obj)).import_attach).is_null() {
        dma_buf_vunmap_unlocked((*((*(obj)).import_attach)).dmabuf, (((&raw mut (map))) as *mut iosys_map));
        if ((((!((*(obj)).dev).is_null()) && (!((*((*(obj)).dev)).dev).is_null()))) && ((!(dev_is_dma_coherent((*((*(obj)).dev)).dev))))) {
            dma_buf_end_cpu_access((*((*(obj)).import_attach)).dmabuf, (0 as u32));
        }
    } else {
        vunmap((((*(msm_obj)).vaddr) as *const core::ffi::c_void));
    }
    (*(msm_obj)).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_vunmap(mut obj: *mut drm_gem_object, mut subclass: u32) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    msm_gem_vunmap_locked(obj);
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_cpu_prep(mut obj: *mut drm_gem_object, mut op: u32, mut timeout: *mut i64) -> i32 {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut write: bool = (!((!((((op) & ((((2 as i32)) as u32)))) != 0))));
    let mut remain: u64 = (if (((op) & ((((4 as i32)) as u32)))) != 0 { (0 as u64) } else { timeout_to_jiffies(((timeout) as *const i64)) });
    let mut ret: i64 = 0 as i64;
    if (!(!(obj).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    if (!(!(msm_obj).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = dma_resv_wait_timeout((*(msm_obj)).resv, ((write) as u32), ((1 as i32)) != 0, remain);
    if ((ret) == ((0 as i64))) {
        return (if ((remain) == ((0 as u64))) { ((16 as i32)).wrapping_neg() } else { ((110 as i32)).wrapping_neg() });
    } else {
        if ((ret) < ((0 as i64))) {
            return ((ret) as i32);
        }
    }
    return (0 as i32);
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_cpu_fini(mut obj: *mut drm_gem_object) -> i32 {
    return (0 as i32);
}

// source line 906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_free_object(mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut dev: *mut drm_device = (*(obj)).dev;
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut map: iosys_map = { let mut __init: iosys_map = core::mem::zeroed();
__init.vaddr = (*(msm_obj)).vaddr;
__init.is_iomem = ((0 as i32)) != 0;
__init };
    { let mut __ret_warn_on: i32 = (((!((!(is_active(msm_obj)))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_21();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    mutex_lock((((&raw mut (*(r#priv)).mm_lock)) as *mut mutex));
    list_del((((&raw mut (*(msm_obj)).mm_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(r#priv)).mm_lock)) as *mut mutex));
    mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    put_iova(obj);
    if !((*(msm_obj)).aspace).is_null() {
        mutex_lock((((&raw mut (*((*(msm_obj)).aspace)).list_lock)) as *mut mutex));
        msm_gem_remove_obj_from_aspace_active_list((*(msm_obj)).aspace, obj);
        mutex_unlock((((&raw mut (*((*(msm_obj)).aspace)).list_lock)) as *mut mutex));
    }
    if !((*(obj)).import_attach).is_null() {
        if !((*(msm_obj)).vaddr).is_null() {
            dma_buf_vunmap_unlocked((*((*(obj)).import_attach)).dmabuf, (((&raw mut (map))) as *mut iosys_map));
        }
        if !((*(msm_obj)).pages).is_null() {
            kvfree((((*(msm_obj)).pages) as *const core::ffi::c_void));
        }
        drm_prime_gem_destroy(obj, (*(msm_obj)).sgt);
    } else {
        msm_gem_vunmap_locked(obj);
        put_pages(obj);
    }
    if (((*(msm_obj)).resv) == ((((&raw mut (*(msm_obj))._resv)) as *mut dma_resv))) {
        dma_resv_fini((*(msm_obj)).resv);
    }
    drm_gem_object_release(obj);
    mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
    kfree(((msm_obj) as *const core::ffi::c_void));
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_new_handle(mut dev: *mut drm_device, mut file: *mut drm_file, mut size: u32, mut flags: u32, mut handle: *mut u32, mut name: *mut u8) -> i32 {
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut ret: i32 = 0 as i32;
    obj = msm_gem_new(dev, size, flags);
    if __kforge_is_err(((obj) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((obj) as *const core::ffi::c_void))) as i32);
    }
    if !(name).is_null() {
        msm_gem_object_set_name(obj, ((b"%s\0".as_ptr()) as *const u8), name);
    }
    ret = drm_gem_handle_create(file, obj, handle);
    drm_gem_object_put(obj);
    return ret;
}

// source line 1008
unsafe extern "C" fn msm_gem_new_impl(mut dev: *mut drm_device, mut size: u32, mut flags: u32, mut resv: *mut dma_resv, mut obj: *mut *mut drm_gem_object) -> i32 {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    match ((((flags) & ((((983040 as i32)) as u32)))) as i128) {
        262144 | 65536 | 131072 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] invalid cache flag: %x\n\0".as_ptr()) as *const u8), ((b"msm_gem_new_impl\0".as_ptr()) as *const u8), (1031 as i32), ((flags) & ((((983040 as i32)) as u32))));
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    msm_obj = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((624u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((624u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_gem_object);
    if (!(!(msm_obj).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(msm_obj)).lock)) as *mut mutex), ((b"&msm_obj->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(msm_obj)).flags = flags;
    (*(msm_obj)).madv = (0 as u8);
    if !(resv).is_null() {
        (*(msm_obj)).resv = resv;
    } else {
        (*(msm_obj)).resv = (((&raw mut (*(msm_obj))._resv)) as *mut dma_resv);
        dma_resv_init((*(msm_obj)).resv);
    }
    INIT_LIST_HEAD((((&raw mut (*(msm_obj)).submit_entry)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(msm_obj)).vmas)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(msm_obj)).iova_list)) as *mut list_head));
    (*(msm_obj)).aspace = msm_gem_smmu_address_space_get(dev, (0 as u32));
    if __kforge_is_err((((*(msm_obj)).aspace) as *const core::ffi::c_void)) {
        (*(msm_obj)).aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    }
    (*(msm_obj)).in_active_list = ((0 as i32)) != 0;
    (*(msm_obj)).obj_dirty = ((0 as i32)) != 0;
    (*(obj)) = (((&raw mut (*(msm_obj)).base)) as *mut drm_gem_object);
    (*((*(obj)))).funcs = (((&raw const (msm_gem_object_funcs))) as *const drm_gem_object_funcs);
    return (0 as i32);
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_new(mut dev: *mut drm_device, mut size: u32, mut flags: u32) -> *mut drm_gem_object {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut use_vram: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut vma: *mut msm_gem_vma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_vma);
    let mut pages: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    '__lbl_fail: {
        r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
        obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
        use_vram = ((0 as i32)) != 0;
        size = ((((size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
        if (((((flags) & ((((268435457 as i32)) as u32)))) != 0) && ((((*(r#priv)).vram).size) != 0)) {
            use_vram = ((1 as i32)) != 0;
        }
        if ({ let mut __ret_warn_on: i32 = (((!((!((((((use_vram) as i32)) != 0) && ((!((((*(r#priv)).vram).size) != 0))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_22();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_gem_object);
        }
        if ((size) == ((0 as u32))) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_gem_object);
        }
        ret = msm_gem_new_impl(dev, size, flags, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_resv), (((&raw mut (obj))) as *mut *mut drm_gem_object));
        if (ret) != 0 {
            break '__lbl_fail;
        }
        msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        if use_vram {
            mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
            vma = add_vma(obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space));
            mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
            if __kforge_is_err(((vma) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((vma) as *const core::ffi::c_void))) as i32);
                break '__lbl_fail;
            }
            (*({ {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) })).vram_node = (((&raw mut (*(vma)).node)) as *mut drm_mm_node);
            drm_gem_private_object_init(dev, obj, ((size) as u64));
            pages = get_pages(obj);
            if __kforge_is_err(((pages) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((pages) as *const core::ffi::c_void))) as i32);
                break '__lbl_fail;
            }
            (*(vma)).iova = physaddr(obj);
        } else {
            ret = drm_gem_object_init(dev, obj, ((size) as u64));
            if (ret) != 0 {
                break '__lbl_fail;
            }
            mapping_set_gfp_mask((*((*(obj)).filp)).f_mapping, (1051842 as u32));
        }
        mutex_lock((((&raw mut (*(r#priv)).mm_lock)) as *mut mutex));
        list_add_tail((((&raw mut (*(msm_obj)).mm_list)) as *mut list_head), (((&raw mut (*(r#priv)).inactive_list)) as *mut list_head));
        mutex_unlock((((&raw mut (*(r#priv)).mm_lock)) as *mut mutex));
        return obj;
    } // label: fail
    drm_gem_object_put(obj);
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut drm_gem_object);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object)
}

// source line 1179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_delayed_import(mut obj: *mut drm_gem_object) -> i32 {
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_import: {
        ret = (0 as i32);
        if (!(!(obj).is_null())) {
            __drm_err(((b"NULL drm gem object\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        if (!(!((*(obj)).import_attach).is_null())) {
            __drm_err(((b"NULL dma_buf_attachment in drm gem object\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        attach = (*(obj)).import_attach;
        { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((131072 as u64))); *__lp = __nv; __nv };
        sgt = dma_buf_map_attachment_unlocked(attach, (0 as u32));
        if __kforge_is_err(((sgt) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((sgt) as *const core::ffi::c_void))) as i32);
            __drm_err(((b"dma_buf_map_attachment failure, err=%d\n\0".as_ptr()) as *const u8), ret);
            break '__lbl_fail_import;
        }
        (*(msm_obj)).sgt = sgt;
        (*(msm_obj)).pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    } // label: fail_import
    return ret;
    0 as i32
}

// source line 1223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_import(mut dev: *mut drm_device, mut dmabuf: *mut dma_buf, mut sgt: *mut sg_table) -> *mut drm_gem_object {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_fail: {
        r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
        obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
        size = (((((((*(dmabuf)).size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))) as u32);
        ret = msm_gem_new_impl(dev, size, (((131072 as i32)) as u32), (*(dmabuf)).resv, (((&raw mut (obj))) as *mut *mut drm_gem_object));
        if (ret) != 0 {
            break '__lbl_fail;
        }
        drm_gem_private_object_init(dev, obj, ((size) as u64));
        msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        mutex_lock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
        (*(msm_obj)).sgt = sgt;
        (*(msm_obj)).pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
        { let __lp = ((&raw mut (*(msm_obj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1073741824 as i32)) as u32))); *__lp = __nv; __nv };
        mutex_unlock((((&raw mut (*(msm_obj)).lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(r#priv)).mm_lock)) as *mut mutex));
        list_add_tail((((&raw mut (*(msm_obj)).mm_list)) as *mut list_head), (((&raw mut (*(r#priv)).inactive_list)) as *mut list_head));
        mutex_unlock((((&raw mut (*(r#priv)).mm_lock)) as *mut mutex));
        return obj;
    } // label: fail
    drm_gem_object_put(obj);
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut drm_gem_object);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object)
}

// source line 1346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_object_set_name(mut bo: *mut drm_gem_object, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((bo) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    let mut ap: __va_list = core::mem::zeroed::<__va_list>();
    if (!(!(fmt).is_null())) {
        return;
    }
    { let __dst = ((&raw mut (ap))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    vsnprintf((((&raw mut (*(msm_obj)).name)) as *mut u8), (32u64), fmt, ap);
    ();
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_put_buffer(mut gem: *mut drm_gem_object) {
    let mut msm_gem: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    if (!(!(gem).is_null())) {
        return;
    }
    msm_gem = { {
}
(((((((gem) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    msm_gem_put_iova(gem, (*(msm_gem)).aspace);
    msm_gem_put_vaddr(gem);
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_get_buffer(mut gem: *mut drm_gem_object, mut dev: *mut drm_device, mut fb: *mut drm_framebuffer, mut align_size: u32) -> i32 {
    let mut msm_gem: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut size: u32 = 0 as u32;
    let mut iova_aligned: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = ((22 as i32)).wrapping_neg();
        if (!(!(gem).is_null())) {
            __drm_err(((b"invalid drm gem\0".as_ptr()) as *const u8));
            return ret;
        }
        msm_gem = { {
}
(((((((gem) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        size = (((((((*(gem)).size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))) as u32);
        if ((((size) as u64)) < (((((align_size) as u64)).wrapping_add((255 as u64))))) {
            __drm_err(((b"invalid gem size\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        msm_gem_smmu_address_space_get(dev, (0 as u32));
        if ((__kforge_ptr_err((((*(msm_gem)).aspace) as *const core::ffi::c_void))) == (((((19 as i32)).wrapping_neg()) as i64))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"IOMMU not present, relying on VRAM.\0".as_ptr()) as *const u8));
        } else {
            if IS_ERR_OR_NULL((((*(msm_gem)).aspace) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(msm_gem)).aspace) as *const core::ffi::c_void))) as i32);
                __drm_err(((b"failed to get aspace\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
        }
        ret = msm_gem_get_iova(gem, (*(msm_gem)).aspace, (((&raw mut (*(msm_gem)).iova)) as *mut u64));
        if (ret) != 0 {
            __drm_err(((b"failed to get the iova ret %d\0".as_ptr()) as *const u8), ret);
            break '__lbl_exit;
        }
        msm_gem_get_vaddr(gem);
        if IS_ERR_OR_NULL((((*(msm_gem)).vaddr) as *const core::ffi::c_void)) {
            __drm_err(((b"failed to get vaddr\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        iova_aligned = (((((*(msm_gem)).iova).wrapping_add((255 as u64)))) & ((4294967040 as u64)));
        (*(msm_gem)).offset = ((((iova_aligned).wrapping_sub((*(msm_gem)).iova))) as u32);
        (*(msm_gem)).iova = (((*(msm_gem)).iova).wrapping_add((((*(msm_gem)).offset) as u64)));
        return (0 as i32);
    } // label: exit
    msm_gem_put_buffer(gem);
    return ret;
    0 as i32
}

