// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_mmu
// Source: qcom/opensource/graphics-kernel/kgsl_mmu.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t7_trace_gpu_mem_total"]
    fn trace_gpu_mem_total(gpu_id: u32, pid: u32, size: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut attr_entries: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"entries\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(sysfs_show_entries);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut attr_mapped: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"mapped\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(sysfs_show_mapped);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut attr_max_mapped: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"max_mapped\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(sysfs_show_max_mapped);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut pagetable_attrs: [*mut attribute; 4] = unsafe { { let mut __init: [*mut attribute; 4] = core::mem::zeroed();
__init[0] = (((&raw mut (attr_entries).attr)) as *mut attribute);
__init[1] = (((&raw mut (attr_mapped).attr)) as *mut attribute);
__init[2] = (((&raw mut (attr_max_mapped).attr)) as *mut attribute);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut pagetable_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (pagetable_attrs))) as *mut *mut attribute);
__init } };
    pub static nommu_pt_ops: kgsl_mmu_pt_ops = unsafe { { let mut __init: kgsl_mmu_pt_ops = core::mem::zeroed();
__init.get_gpuaddr = Some(nommu_get_gpuaddr);
__init.addr_in_range = Some(nommu_gpuaddr_in_range);
__init.mmu_destroy_pagetable = Some(nommu_destroy_pagetable);
__init } };
    pub static mut kgsl_nommu_ops: kgsl_mmu_ops = unsafe { { let mut __init: kgsl_mmu_ops = core::mem::zeroed();
__init.mmu_getpagetable = Some(nommu_getpagetable);
__init } };
    pub static kgsl_mmu_cb_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(kgsl_mmu_cb_bind);
__init.unbind = Some(kgsl_mmu_cb_unbind);
__init } };
    pub static kgsl_mmu_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(kgsl_mmu_bind);
__init.unbind = Some(kgsl_mmu_unbind);
__init } };
    pub static mmu_match_table: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 107u8;
__init[0].compatible[6] = 103u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 108u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 109u8;
__init[0].compatible[12] = 109u8;
__init[0].compatible[13] = 117u8;
__init[0].compatible[14] = 45u8;
__init[0].compatible[15] = 118u8;
__init[0].compatible[16] = 50u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 115u8;
__init[1].compatible[6] = 109u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 117u8;
__init[1].compatible[9] = 45u8;
__init[1].compatible[10] = 107u8;
__init[1].compatible[11] = 103u8;
__init[1].compatible[12] = 115u8;
__init[1].compatible[13] = 108u8;
__init[1].compatible[14] = 45u8;
__init[1].compatible[15] = 99u8;
__init[1].compatible[16] = 98u8;
__init } };
    pub static mut kgsl_mmu_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(kgsl_mmu_dev_probe);
__init.remove = Some(kgsl_mmu_dev_remove);
__init.driver.name = ((b"kgsl-iommu\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (mmu_match_table))) as *const of_device_id);
__init } };
}
use __globals::attr_entries;
use __globals::attr_mapped;
use __globals::attr_max_mapped;
use __globals::pagetable_attrs;
use __globals::pagetable_attr_group;
use __globals::nommu_pt_ops;
use __globals::kgsl_nommu_ops;
use __globals::kgsl_mmu_cb_component_ops;
use __globals::kgsl_mmu_component_ops;
use __globals::mmu_match_table;
use __globals::kgsl_mmu_driver;

// source line 18
unsafe extern "C" fn _deferred_destroy(mut ws: *mut work_struct) {
    let mut pagetable: *mut kgsl_pagetable = { {
}
(((((((ws) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) };
    { let mut __ret_warn_on: i32 = (((!((!((!((list_empty((((((&raw mut (*(pagetable)).list)) as *mut list_head)) as *const list_head))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_mmu_14();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    (((*((*(pagetable)).pt_ops)).mmu_destroy_pagetable).unwrap_unchecked())(pagetable);
}

// source line 28
unsafe extern "C" fn kgsl_destroy_pagetable(mut kref: *mut kref) {
    let mut pagetable: *mut kgsl_pagetable = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) };
    kgsl_mmu_detach_pagetable(pagetable);
    kgsl_schedule_work((((&raw mut (*(pagetable)).destroy_ws)) as *mut work_struct));
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_pagetable(mut name: u64) -> *mut kgsl_pagetable {
    let mut pt: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut ret: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        pt = { {
}
((((((((*((((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_pagetable = { {
}
(((((((((*(pt)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) }; pt = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pt)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((name) == ((((*(pt)).name) as u64)))) && ((kref_get_unless_zero((((&raw mut (*(pt)).refcount)) as *mut kref))) != 0)) {
                ret = pt;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock), flags);
    return ret;
}

// source line 57
unsafe extern "C" fn _get_pt_from_kobj(mut kobj: *mut kobject) -> *mut kgsl_pagetable {
    let mut ptname: u32 = 0 as u32;
    if (!(!(kobj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    }
    if (kstrtou32((*(kobj)).name, (0 as u32), (((&raw mut (ptname))) as *mut u32))) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    }
    return kgsl_get_pagetable(((ptname) as u64));
}

// source line 71
unsafe extern "C" fn sysfs_show_entries(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pt: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut ret: i32 = (0 as i32);
    pt = _get_pt_from_kobj(kobj);
    if !(pt).is_null() {
        let mut val: u32 = ((atomic_read((((((&raw mut ((*(pt)).stats).entries)) as *mut atomic_t)) as *const atomic_t))) as u32);
        { let __old = ret; let __nv = __old.wrapping_add(scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), val)); ret = __nv; __nv };
    }
    kref_put((((&raw mut (*(pt)).refcount)) as *mut kref), Some(kgsl_destroy_pagetable));
    return ((ret) as i64);
}

// source line 91
unsafe extern "C" fn sysfs_show_mapped(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pt: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut ret: i32 = (0 as i32);
    pt = _get_pt_from_kobj(kobj);
    if !(pt).is_null() {
        let mut val: u64 = ((atomic_long_read((((((&raw mut ((*(pt)).stats).mapped)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
        { let __old = ret; let __nv = __old.wrapping_add(scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), val)); ret = __nv; __nv };
    }
    kref_put((((&raw mut (*(pt)).refcount)) as *mut kref), Some(kgsl_destroy_pagetable));
    return ((ret) as i64);
}

// source line 111
unsafe extern "C" fn sysfs_show_max_mapped(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut pt: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut ret: i32 = (0 as i32);
    pt = _get_pt_from_kobj(kobj);
    if !(pt).is_null() {
        let mut val: u64 = ((atomic_long_read((((((&raw mut ((*(pt)).stats).max_mapped)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
        { let __old = ret; let __nv = __old.wrapping_add(scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), val)); ret = __nv; __nv };
    }
    kref_put((((&raw mut (*(pt)).refcount)) as *mut kref), Some(kgsl_destroy_pagetable));
    return ((ret) as i64);
}

// source line 160
unsafe extern "C" fn pagetable_remove_sysfs_objects(mut pagetable: *mut kgsl_pagetable) {
    if !((*(pagetable)).kobj).is_null() {
        sysfs_remove_group((*(pagetable)).kobj, (((((&raw mut (pagetable_attr_group))) as *mut attribute_group)) as *const attribute_group));
    }
    kobject_put((*(pagetable)).kobj);
    (*(pagetable)).kobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
}

// source line 171
unsafe extern "C" fn pagetable_add_sysfs_objects(mut pagetable: *mut kgsl_pagetable) -> i32 {
    let mut ptname: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        ret = ((12 as i32)).wrapping_neg();
        snprintf((((&raw mut (ptname))) as *mut u8), (16u64), ((b"%d\0".as_ptr()) as *const u8), (*(pagetable)).name);
        (*(pagetable)).kobj = kobject_create_and_add((((((&raw mut (ptname))) as *mut u8)) as *const u8), (kgsl_driver).ptkobj);
        if (((*(pagetable)).kobj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject))) {
            break '__lbl_err;
        }
        ret = sysfs_create_group((*(pagetable)).kobj, (((((&raw mut (pagetable_attr_group))) as *mut attribute_group)) as *const attribute_group));
    } // label: err
    if (ret) != 0 {
        if !((*(pagetable)).kobj).is_null() {
            kobject_put((*(pagetable)).kobj);
        }
        (*(pagetable)).kobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
    return ret;
    0 as i32
}

// source line 196
unsafe extern "C" fn kgsl_mmu_trace_gpu_mem_pagetable(mut pagetable: *mut kgsl_pagetable) {
    if (((((*(pagetable)).name) == ((0 as u32)))) || ((((*(pagetable)).name) == ((((1 as i32)) as u32))))) {
        return;
    }
    trace_gpu_mem_total((0 as u32), (*(pagetable)).name, ((atomic_long_read((((((&raw mut ((*(pagetable)).stats).mapped)) as *mut atomic64_t)) as *const atomic64_t))) as u64));
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_detach_pagetable(mut pagetable: *mut kgsl_pagetable) {
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!((list_empty((((((&raw mut (*(pagetable)).list)) as *mut list_head)) as *const list_head))) != 0)) {
        list_del_init((((&raw mut (*(pagetable)).list)) as *mut list_head));
    }
    spin_unlock_irqrestore((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock), flags);
    pagetable_remove_sysfs_objects(pagetable);
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_log_fault_addr(mut mmu: *mut kgsl_mmu, mut pt_base: u64, mut addr: u64) -> u32 {
    let mut pt: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut ret: u32 = (0 as u32);
    spin_lock((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock));
    {
        pt = { {
}
((((((((*((((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_pagetable = { {
}
(((((((((*(pt)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) }; pt = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pt)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((kgsl_mmu_pagetable_get_ttbr0(pt)) == (((pt_base) & ((281474976710655 as u64))))) {
                if ((((addr) & ((!((4095 as u64)))))) == ((*(pt)).fault_addr)) {
                    ret = (((1 as i32)) as u32);
                    break '__kf_loop_1;
                }
                (*(pt)).fault_addr = ((addr) & ((!((4095 as u64)))));
                ret = (0 as u32);
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock));
    return ret;
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_start(mut device: *mut kgsl_device) -> i32 {
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    if ((((((mmu) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mmu)))) && ((((*(mmu)).mmu_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_ops)))))) && (((((match ((*((*(mmu)).mmu_ops)).mmu_start) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        return (((*((*(mmu)).mmu_ops)).mmu_start).unwrap_unchecked())(mmu);
    }
    return (0 as i32);
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_pagetable_init(mut mmu: *mut kgsl_mmu, mut pagetable: *mut kgsl_pagetable, mut name: u32) {
    kref_init((((&raw mut (*(pagetable)).refcount)) as *mut kref));
    {
        spinlock_check((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
        (*((((&raw mut (*(pagetable)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(pagetable)).destroy_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(pagetable)).destroy_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pagetable)).destroy_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(pagetable)).destroy_ws)) as *mut work_struct))).func = Some(_deferred_destroy);
        }
    }
    (*(pagetable)).mmu = mmu;
    (*(pagetable)).name = name;
    atomic_set((((&raw mut ((*(pagetable)).stats).entries)) as *mut atomic_t), (0 as i32));
    atomic_long_set((((&raw mut ((*(pagetable)).stats).mapped)) as *mut atomic64_t), (0 as i64));
    atomic_long_set((((&raw mut ((*(pagetable)).stats).max_mapped)) as *mut atomic64_t), (0 as i64));
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_pagetable_add(mut mmu: *mut kgsl_mmu, mut pagetable: *mut kgsl_pagetable) {
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add((((&raw mut (*(pagetable)).list)) as *mut list_head), (((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock), flags);
    pagetable_add_sysfs_objects(pagetable);
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_putpagetable(mut pagetable: *mut kgsl_pagetable) {
    if (!(IS_ERR_OR_NULL(((pagetable) as *const core::ffi::c_void)))) {
        kref_put((((&raw mut (*(pagetable)).refcount)) as *mut kref), Some(kgsl_destroy_pagetable));
    }
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_find_svm_region(mut pagetable: *mut kgsl_pagetable, mut start: u64, mut end: u64, mut size: u64, mut align: u64) -> u64 {
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).find_svm_region) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        return (((*((*(pagetable)).pt_ops)).find_svm_region).unwrap_unchecked())(pagetable, start, end, size, align);
    }
    return ((((12 as i32)).wrapping_neg()) as u64);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_set_svm_region(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut gpuaddr: u64, mut size: u64) -> i32 {
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).set_svm_region) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        return (((*((*(pagetable)).pt_ops)).set_svm_region).unwrap_unchecked())(pagetable, memdesc, gpuaddr, size);
    }
    return ((12 as i32)).wrapping_neg();
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_map(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut size: i32 = 0 as i32;
    let mut device: *mut kgsl_device = { {
}
((((((((*(pagetable)).mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if (!(((*(memdesc)).gpuaddr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(kgsl_memdesc_is_global(((memdesc) as *const kgsl_memdesc))))) && (((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(memdesc)).flags) & ((17179869184 as u64)))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    size = ((kgsl_memdesc_footprint(((memdesc) as *const kgsl_memdesc))) as i32);
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).mmu_map) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        let mut ret: i32 = (((*((*(pagetable)).pt_ops)).mmu_map).unwrap_unchecked())(pagetable, memdesc);
        if (ret) != 0 {
            return ret;
        }
        atomic_inc((((&raw mut ((*(pagetable)).stats).entries)) as *mut atomic_t));
        KGSL_STATS_ADD(((size) as u64), (((&raw mut ((*(pagetable)).stats).mapped)) as *mut atomic64_t), (((&raw mut ((*(pagetable)).stats).max_mapped)) as *mut atomic64_t));
        kgsl_mmu_trace_gpu_mem_pagetable(pagetable);
        if (((!(kgsl_memdesc_is_global(((memdesc) as *const kgsl_memdesc))))) && ((!(((((*(memdesc)).flags) & ((((128 as i32)) as u64)))) != 0)))) {
            kgsl_trace_gpu_mem_total(device, ((size) as i64));
        }
        atomic_or((((8 as u64)) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
    }
    return (0 as i32);
}

// source line 370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_map_child(mut pt: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut offset: u64, mut child: *mut kgsl_memdesc, mut child_offset: u64, mut length: u64) -> i32 {
    if (!(((((*(memdesc)).flags) & ((17179869184 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(memdesc)).gpuaddr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((pt) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pt)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pt)).pt_ops)).mmu_map_child) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        let mut ret: i32 = (((*((*(pt)).pt_ops)).mmu_map_child).unwrap_unchecked())(pt, memdesc, offset, child, child_offset, length);
        if (ret) != 0 {
            return ret;
        }
        KGSL_STATS_ADD(length, (((&raw mut ((*(pt)).stats).mapped)) as *mut atomic64_t), (((&raw mut ((*(pt)).stats).max_mapped)) as *mut atomic64_t));
    }
    return (0 as i32);
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_map_zero_page_to_range(mut pt: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut start: u64, mut length: u64) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if (!(((((*(memdesc)).flags) & ((17179869184 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(memdesc)).gpuaddr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((pt) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pt)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pt)).pt_ops)).mmu_map_zero_page_to_range) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        ret = (((*((*(pt)).pt_ops)).mmu_map_zero_page_to_range).unwrap_unchecked())(pt, memdesc, start, length);
        if (ret) != 0 {
            return ret;
        }
        KGSL_STATS_ADD(length, (((&raw mut ((*(pt)).stats).mapped)) as *mut atomic64_t), (((&raw mut ((*(pt)).stats).max_mapped)) as *mut atomic64_t));
    }
    return (0 as i32);
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_svm_range(mut pagetable: *mut kgsl_pagetable, mut lo: *mut u64, mut hi: *mut u64, mut memflags: u64) -> i32 {
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).svm_range) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        return (((*((*(pagetable)).pt_ops)).svm_range).unwrap_unchecked())(pagetable, lo, hi, memflags);
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_unmap(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut device: *mut kgsl_device = { {
}
((((((((*(pagetable)).mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if (((*(memdesc)).size) == ((0 as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(memdesc)).flags) & ((17179869184 as u64)))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).mmu_unmap) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        let mut size: u64 = kgsl_memdesc_footprint(((memdesc) as *const kgsl_memdesc));
        ret = (((*((*(pagetable)).pt_ops)).mmu_unmap).unwrap_unchecked())(pagetable, memdesc);
        if (ret) != 0 {
            return ret;
        }
        atomic_dec((((&raw mut ((*(pagetable)).stats).entries)) as *mut atomic_t));
        atomic_long_sub(((size) as i64), (((&raw mut ((*(pagetable)).stats).mapped)) as *mut atomic64_t));
        kgsl_mmu_trace_gpu_mem_pagetable(pagetable);
        if (!(kgsl_memdesc_is_global(((memdesc) as *const kgsl_memdesc)))) {
            atomic_and((!((((8 as u64)) as i32))), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
            if (!(((((*(memdesc)).flags) & ((((128 as i32)) as u64)))) != 0)) {
                kgsl_trace_gpu_mem_total(device, (((size).wrapping_neg()) as i64));
            }
        }
    }
    return ret;
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_unmap_range(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut offset: u64, mut length: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(((((*(memdesc)).flags) & ((17179869184 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).mmu_unmap_range) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        ret = (((*((*(pagetable)).pt_ops)).mmu_unmap_range).unwrap_unchecked())(pagetable, memdesc, offset, length);
        if (!((ret) != 0)) {
            atomic_long_sub(((length) as i64), (((&raw mut ((*(pagetable)).stats).mapped)) as *mut atomic64_t));
        }
    }
    return ret;
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_map_global(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut padding: u32) {
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    if ((((((mmu) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mmu)))) && ((((*(mmu)).mmu_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_ops)))))) && (((((match ((*((*(mmu)).mmu_ops)).mmu_map_global) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        (((*((*(mmu)).mmu_ops)).mmu_map_global).unwrap_unchecked())(mmu, memdesc, padding);
    }
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_pagetable_get_context_bank(mut pagetable: *mut kgsl_pagetable, mut context: *mut kgsl_context) -> i32 {
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).get_context_bank) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        return (((*((*(pagetable)).pt_ops)).get_context_bank).unwrap_unchecked())(pagetable, context);
    }
    return ((2 as i32)).wrapping_neg();
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_pagetable_get_asid(mut pagetable: *mut kgsl_pagetable, mut context: *mut kgsl_context) -> i32 {
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).get_asid) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        return (((*((*(pagetable)).pt_ops)).get_asid).unwrap_unchecked())(pagetable, context);
    }
    return ((2 as i32)).wrapping_neg();
}

// source line 527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_get_mmutype(mut device: *mut kgsl_device) -> u32 {
    return (if !(device).is_null() { ((*(device)).mmu).r#type } else { (((1 as i32)) as u32) });
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_gpuaddr_in_range(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64, mut size: u64) -> bool {
    if ((((((pagetable) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable)))) && ((((*(pagetable)).pt_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_pt_ops)))))) && (((((match ((*((*(pagetable)).pt_ops)).addr_in_range) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        return (((*((*(pagetable)).pt_ops)).addr_in_range).unwrap_unchecked())(pagetable, gpuaddr, size);
    }
    return ((0 as i32)) != 0;
}

// source line 547
unsafe extern "C" fn nommu_gpuaddr_in_range(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64, mut size: u64) -> bool {
    return ((if ((gpuaddr) != ((0 as u64))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 553
unsafe extern "C" fn nommu_get_gpuaddr(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    if ({ let mut __ret_do_once: bool = (!((!((((*((*(memdesc)).sgt)).nents) > ((((1 as i32)) as u32)))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Attempt to map non-contiguous memory with NOMMU\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_mmu_15();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (*(memdesc)).gpuaddr = sg_phys((*((*(memdesc)).sgt)).sgl);
    if ((*(memdesc)).gpuaddr) != 0 {
        (*(memdesc)).pagetable = pagetable;
        return (0 as i32);
    }
    return ((12 as i32)).wrapping_neg();
}

// source line 570
unsafe extern "C" fn nommu_destroy_pagetable(mut pt: *mut kgsl_pagetable) {
    kfree(((pt) as *const core::ffi::c_void));
}

// source line 581
unsafe extern "C" fn nommu_getpagetable(mut mmu: *mut kgsl_mmu, mut name: u64) -> *mut kgsl_pagetable {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut pagetable: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut md: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    pagetable = kgsl_get_pagetable((0 as u64));
    if ((pagetable) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable))) {
        pagetable = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_pagetable);
        if (!(!(pagetable).is_null())) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_pagetable);
        }
        kgsl_mmu_pagetable_init(mmu, pagetable, (0 as u32));
        (*(pagetable)).pt_ops = (((&raw const (nommu_pt_ops))) as *const kgsl_mmu_pt_ops);
        {
            md = { {
}
((((((((*((((&raw mut (*(device)).globals)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_global_memdesc = { {
}
(((((((((*(md)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) }; md = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(md)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).globals)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                ((*(md)).memdesc).gpuaddr = sg_phys((*(((*(md)).memdesc).sgt)).sgl);
            }
        }
        kgsl_mmu_pagetable_add(mmu, pagetable);
    }
    return pagetable;
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_map_sg(mut domain: *mut iommu_domain, mut iova: u64, mut sg: *mut scatterlist, mut nents: u32, mut prot: i32) -> i64 {
    return iommu_map_sg(domain, iova, sg, nents, prot, (3264 as u32));
}

// source line 623
unsafe extern "C" fn kgsl_mmu_cb_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    return (0 as i32);
}

// source line 628
unsafe extern "C" fn kgsl_mmu_cb_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
}

// source line 633
unsafe extern "C" fn kgsl_mmu_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    let mut ret: i32 = 0 as i32;
    ret = kgsl_iommu_bind(device, { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) });
    if (((!((ret) != 0))) || (((ret) == (((517 as i32)).wrapping_neg())))) {
        return ret;
    }
    (*(mmu)).mmu_ops = (((((&raw mut (kgsl_nommu_ops))) as *mut kgsl_mmu_ops)) as *const kgsl_mmu_ops);
    (*(mmu)).r#type = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 653
unsafe extern "C" fn kgsl_mmu_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    if ((((((mmu) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mmu)))) && ((((*(mmu)).mmu_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_mmu_ops)))))) && (((((match ((*((*(mmu)).mmu_ops)).mmu_close) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))))) {
        (((*((*(mmu)).mmu_ops)).mmu_close).unwrap_unchecked())(mmu);
    }
}

// source line 673
unsafe extern "C" fn kgsl_mmu_dev_probe(mut pdev: *mut platform_device) -> i32 {
    if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,smmu-kgsl-cb\0".as_ptr()) as *const u8))) != 0 {
        return component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (kgsl_mmu_cb_component_ops))) as *const component_ops));
    }
    of_platform_populate(((*(pdev)).dev).of_node, (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), (((&raw mut (*(pdev)).dev)) as *mut device));
    return component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (kgsl_mmu_component_ops))) as *const component_ops));
}

// source line 702
unsafe extern "C" fn kgsl_mmu_dev_remove(mut pdev: *mut platform_device) {
    if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,smmu-kgsl-cb\0".as_ptr()) as *const u8))) != 0 {
        component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (kgsl_mmu_cb_component_ops))) as *const component_ops));
        return;
    }
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (kgsl_mmu_component_ops))) as *const component_ops));
    of_platform_depopulate((((&raw mut (*(pdev)).dev)) as *mut device));
}

// source line 730
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn kgsl_mmu_init() -> i32 {
    return __platform_driver_register((((&raw mut (kgsl_mmu_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_kgsl\0".as_ptr()) as *const u8));
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mmu_exit() {
    platform_driver_unregister((((&raw mut (kgsl_mmu_driver))) as *mut platform_driver));
}

