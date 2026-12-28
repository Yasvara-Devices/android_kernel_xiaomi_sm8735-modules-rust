// ===========================================================================
// LAYER 1: Module Core Logic — msm_gem_vma
// Source: qcom/opensource/display-drivers/msm/msm_gem_vma.c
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
    pub static smmu_aspace_ops: msm_gem_aspace_ops = unsafe { { let mut __init: msm_gem_aspace_ops = core::mem::zeroed();
__init.map = Some(smmu_aspace_map_vma);
__init.unmap = Some(smmu_aspace_unmap_vma);
__init.destroy = Some(smmu_aspace_destroy);
__init.add_to_active = Some(smmu_aspace_add_to_active);
__init.remove_from_active = Some(smmu_aspace_remove_from_active);
__init.register_cb = Some(smmu_aspace_register_cb);
__init.unregister_cb = Some(smmu_aspace_unregister_cb);
__init } };
}
use __globals::smmu_aspace_ops;

// source line 24
unsafe extern "C" fn smmu_aspace_unmap_vma(mut aspace: *mut msm_gem_address_space, mut vma: *mut msm_gem_vma, mut sgt: *mut sg_table, mut flags: u32) {
    if (!(((*(vma)).iova) != 0)) {
        return;
    }
    if !(aspace).is_null() {
        (((*((*((*(aspace)).mmu)).funcs)).unmap_dma_buf).unwrap_unchecked())((*(aspace)).mmu, sgt, (0 as i32), flags);
    }
    (*(vma)).iova = (0 as u64);
    msm_gem_address_space_put(aspace);
}

// source line 40
unsafe extern "C" fn smmu_aspace_map_vma(mut aspace: *mut msm_gem_address_space, mut vma: *mut msm_gem_vma, mut sgt: *mut sg_table, mut npages: i32, mut flags: u32) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(aspace).is_null()))) || ((!((*(aspace)).domain_attached)))) {
        return ret;
    }
    ret = (((*((*((*(aspace)).mmu)).funcs)).map_dma_buf).unwrap_unchecked())((*(aspace)).mmu, sgt, (0 as i32), flags);
    if (!((ret) != 0)) {
        (*(vma)).iova = (*((*(sgt)).sgl)).dma_address;
    }
    kref_get((((&raw mut (*(aspace)).kref)) as *mut kref));
    return ret;
}

// source line 60
unsafe extern "C" fn smmu_aspace_destroy(mut aspace: *mut msm_gem_address_space) {
    if !((*(aspace)).mmu).is_null() {
        (((*((*((*(aspace)).mmu)).funcs)).destroy).unwrap_unchecked())((*(aspace)).mmu);
    }
}

// source line 66
unsafe extern "C" fn smmu_aspace_add_to_active(mut aspace: *mut msm_gem_address_space, mut msm_obj: *mut msm_gem_object) {
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(aspace)).list_lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_vma_24();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    list_move_tail((((&raw mut (*(msm_obj)).iova_list)) as *mut list_head), (((&raw mut (*(aspace)).active_list)) as *mut list_head));
    (*(msm_obj)).in_active_list = ((1 as i32)) != 0;
}

// source line 75
unsafe extern "C" fn smmu_aspace_remove_from_active(mut aspace: *mut msm_gem_address_space, mut obj: *mut msm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut next: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(aspace)).list_lock)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_gem_vma_25();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        { { let __v: *mut msm_gem_object = { {
}
((((((((*((((&raw mut (*(aspace)).active_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) }; msm_obj = __v; __v }; { let __v: *mut msm_gem_object = { {
}
(((((((((*(msm_obj)).iova_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_gem_object = next; msm_obj = __v; __v }; { let __v: *mut msm_gem_object = { {
}
(((((((((*(next)).iova_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(msm_obj)).iova_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(aspace)).active_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((msm_obj) == (obj)) {
                (*(msm_obj)).in_active_list = ((0 as i32)) != 0;
                list_del((((&raw mut (*(msm_obj)).iova_list)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
    }
}

// source line 93
unsafe extern "C" fn smmu_aspace_register_cb(mut aspace: *mut msm_gem_address_space, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, mut cb_data: *mut core::ffi::c_void) -> i32 {
    let mut aclient: *mut aspace_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aspace_client);
    let mut temp: *mut aspace_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aspace_client);
    if (!(!(aspace).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(aspace)).domain_attached)) {
        return ((13 as i32)).wrapping_neg();
    }
    aclient = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut aspace_client);
    if (!(!(aclient).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(aclient)).cb = cb;
    (*(aclient)).cb_data = cb_data;
    INIT_LIST_HEAD((((&raw mut (*(aclient)).list)) as *mut list_head));
    mutex_lock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
    {
        temp = { {
}
((((((((*((((&raw mut (*(aspace)).clients)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aspace_client) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut aspace_client = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aspace_client) }; temp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(aspace)).clients)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((match ((*(temp)).cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match ((*(aclient)).cb) { Some(__f) => __f as usize, None => 0usize }) as u64)))) && ((((*(temp)).cb_data) == ((*(aclient)).cb_data)))) {
                kfree(((aclient) as *const core::ffi::c_void));
                mutex_unlock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
                return ((17 as i32)).wrapping_neg();
            }
        }
    }
    list_move_tail((((&raw mut (*(aclient)).list)) as *mut list_head), (((&raw mut (*(aspace)).clients)) as *mut list_head));
    mutex_unlock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 132
unsafe extern "C" fn smmu_aspace_unregister_cb(mut aspace: *mut msm_gem_address_space, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, mut cb_data: *mut core::ffi::c_void) -> i32 {
    let mut aclient: *mut aspace_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aspace_client);
    let mut rc: i32 = ((2 as i32)).wrapping_neg();
    if (((!(!(aspace).is_null()))) || ((!((cb).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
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
            if ((((((match ((*(aclient)).cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (cb) { Some(__f) => __f as usize, None => 0usize }) as u64)))) && ((((*(aclient)).cb_data) == (cb_data)))) {
                list_del((((&raw mut (*(aclient)).list)) as *mut list_head));
                kfree(((aclient) as *const core::ffi::c_void));
                rc = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(aspace)).list_lock)) as *mut mutex));
    return rc;
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_smmu_address_space_create(mut dev: *mut drm_device, mut mmu: *mut msm_mmu, mut name: *const u8) -> *mut msm_gem_address_space {
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    if (!(!(mmu).is_null())) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_gem_address_space);
    }
    aspace = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((344u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((344u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_gem_address_space);
    if (!(!(aspace).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_gem_address_space);
    }
    {
        spinlock_check((((&raw mut (*(aspace)).lock)) as *mut spinlock));
        (*((((&raw mut (*(aspace)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(aspace)).dev = dev;
    (*(aspace)).name = name;
    (*(aspace)).mmu = mmu;
    (*(aspace)).ops = (((&raw const (smmu_aspace_ops))) as *const msm_gem_aspace_ops);
    INIT_LIST_HEAD((((&raw mut (*(aspace)).active_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(aspace)).clients)) as *mut list_head));
    kref_init((((&raw mut (*(aspace)).kref)) as *mut kref));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(aspace)).list_lock)) as *mut mutex), ((b"&aspace->list_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return aspace;
}

// source line 195
unsafe extern "C" fn msm_gem_address_space_destroy(mut kref: *mut kref) {
    let mut aspace: *mut msm_gem_address_space = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_address_space) };
    drm_mm_takedown((((&raw mut (*(aspace)).mm)) as *mut drm_mm));
    if !((*(aspace)).mmu).is_null() {
        (((*((*((*(aspace)).mmu)).funcs)).destroy).unwrap_unchecked())((*(aspace)).mmu);
    }
    kfree(((aspace) as *const core::ffi::c_void));
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_address_space_put(mut aspace: *mut msm_gem_address_space) {
    if !(aspace).is_null() {
        kref_put((((&raw mut (*(aspace)).kref)) as *mut kref), Some(msm_gem_address_space_destroy));
    }
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_unmap_vma(mut aspace: *mut msm_gem_address_space, mut vma: *mut msm_gem_vma, mut sgt: *mut sg_table, mut flags: u32) {
    if ((!(aspace).is_null()) && (((*((*(aspace)).ops)).unmap).is_some())) {
        (((*((*(aspace)).ops)).unmap).unwrap_unchecked())(aspace, vma, sgt, flags);
    }
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_map_vma(mut aspace: *mut msm_gem_address_space, mut vma: *mut msm_gem_vma, mut sgt: *mut sg_table, mut npages: i32, mut flags: u32) -> i32 {
    if ((!(aspace).is_null()) && (((*((*(aspace)).ops)).map).is_some())) {
        return (((*((*(aspace)).ops)).map).unwrap_unchecked())(aspace, vma, sgt, npages, flags);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_get_aspace_device(mut aspace: *mut msm_gem_address_space) -> *mut device {
    let mut client_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if ((((!(aspace).is_null()) && (!((*(aspace)).mmu).is_null()))) && (((*((*((*(aspace)).mmu)).funcs)).get_dev).is_some())) {
        client_dev = (((*((*((*(aspace)).mmu)).funcs)).get_dev).unwrap_unchecked())((*(aspace)).mmu);
    }
    return client_dev;
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_add_obj_to_aspace_active_list(mut aspace: *mut msm_gem_address_space, mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    if ((((!(aspace).is_null()) && (!((*(aspace)).ops).is_null()))) && (((*((*(aspace)).ops)).add_to_active).is_some())) {
        (((*((*(aspace)).ops)).add_to_active).unwrap_unchecked())(aspace, msm_obj);
    }
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_remove_obj_from_aspace_active_list(mut aspace: *mut msm_gem_address_space, mut obj: *mut drm_gem_object) {
    let mut msm_obj: *mut msm_gem_object = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    if ((((!(aspace).is_null()) && (!((*(aspace)).ops).is_null()))) && (((*((*(aspace)).ops)).remove_from_active).is_some())) {
        (((*((*(aspace)).ops)).remove_from_active).unwrap_unchecked())(aspace, msm_obj);
    }
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_address_space_register_cb(mut aspace: *mut msm_gem_address_space, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, mut cb_data: *mut core::ffi::c_void) -> i32 {
    if ((((!(aspace).is_null()) && (!((*(aspace)).ops).is_null()))) && (((*((*(aspace)).ops)).register_cb).is_some())) {
        return (((*((*(aspace)).ops)).register_cb).unwrap_unchecked())(aspace, cb, cb_data);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_address_space_unregister_cb(mut aspace: *mut msm_gem_address_space, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, mut cb_data: *mut core::ffi::c_void) -> i32 {
    if ((((!(aspace).is_null()) && (!((*(aspace)).ops).is_null()))) && (((*((*(aspace)).ops)).unregister_cb).is_some())) {
        return (((*((*(aspace)).ops)).unregister_cb).unwrap_unchecked())(aspace, cb, cb_data);
    }
    return ((22 as i32)).wrapping_neg();
}

