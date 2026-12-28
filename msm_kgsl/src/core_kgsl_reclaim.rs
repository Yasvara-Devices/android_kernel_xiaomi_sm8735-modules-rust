// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_reclaim
// Source: qcom/opensource/graphics-kernel/kgsl_reclaim.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t19_trace_kgsl_reclaim_memdesc"]
    fn trace_kgsl_reclaim_memdesc(mem_entry: *mut kgsl_mem_entry, swapout: bool);
    #[link_name = "__kabi_wrap_msm_kgsl_t19_trace_kgsl_reclaim_process"]
    fn trace_kgsl_reclaim_process(process: *mut kgsl_process_private, swap_count: u32, swapout: bool);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut kgsl_reclaim_max_page_limit: u32 = (((7680 as i32)) as u32);
    pub static mut kgsl_nr_to_scan: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut reclaim_work: work_struct = unsafe { core::mem::zeroed() };
    pub static mut kgsl_nr_to_reclaim: atomic_t = unsafe { core::mem::zeroed() };
    pub static mut attr_state: kgsl_process_attribute = unsafe { { let mut __init: kgsl_process_attribute = core::mem::zeroed();
__init.attr.name = ((b"state\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(kgsl_proc_state_show);
__init.store = Some(kgsl_proc_state_store);
__init } };
    pub static mut attr_gpumem_reclaimed: kgsl_process_attribute = unsafe { { let mut __init: kgsl_process_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpumem_reclaimed\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpumem_reclaimed_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init } };
    pub static mut proc_reclaim_attrs: [*const attribute; 3] = unsafe { { let mut __init: [*const attribute; 3] = core::mem::zeroed();
__init[0] = (((((&raw mut (attr_state).attr)) as *mut attribute)) as *const attribute);
__init[1] = (((((&raw mut (attr_gpumem_reclaimed).attr)) as *mut attribute)) as *const attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
}
use __globals::kgsl_reclaim_max_page_limit;
use __globals::kgsl_nr_to_scan;
pub use __globals::reclaim_work;
use __globals::kgsl_nr_to_reclaim;
use __globals::attr_state;
use __globals::attr_gpumem_reclaimed;
use __globals::proc_reclaim_attrs;

// source line 34
unsafe extern "C" fn kgsl_memdesc_clear_unevictable(mut process: *mut kgsl_process_private, mut memdesc: *mut kgsl_memdesc) {
    let mut fbatch: folio_batch = core::mem::zeroed::<folio_batch>();
    let mut i: i32 = 0 as i32;
    mapping_clear_unevictable((*((*(memdesc)).shmem_filp)).f_mapping);
    folio_batch_init((((&raw mut (fbatch))) as *mut folio_batch));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(memdesc)).page_count))) { break '__kf_loop_1; }
            set_page_dirty_lock((*((*(memdesc)).pages).wrapping_offset((i) as isize)));
            mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
            folio_batch_add((((&raw mut (fbatch))) as *mut folio_batch), ((_compound_head((((*((*(memdesc)).pages).wrapping_offset((i) as isize))) as *const page))) as *mut folio));
            (*((*(memdesc)).pages).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
            atomic_inc((((&raw mut (*(process)).unpinned_page_count)) as *mut atomic_t));
            mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
            if ((folio_batch_count((((((&raw mut (fbatch))) as *mut folio_batch)) as *const folio_batch))) == ((((31 as i32)) as u32))) {
                check_move_unevictable_folios((((&raw mut (fbatch))) as *mut folio_batch));
                __folio_batch_release((((&raw mut (fbatch))) as *mut folio_batch));
            }
        }
    }
    if (folio_batch_count((((((&raw mut (fbatch))) as *mut folio_batch)) as *const folio_batch))) != 0 {
        check_move_unevictable_folios((((&raw mut (fbatch))) as *mut folio_batch));
        __folio_batch_release((((&raw mut (fbatch))) as *mut folio_batch));
    }
}

// source line 71
unsafe extern "C" fn kgsl_read_mapping(mut memdesc: *mut kgsl_memdesc, mut page: *mut *mut page, mut i: i32) -> i32 {
    let mut folio: *mut folio = shmem_read_folio_gfp((*((*(memdesc)).shmem_filp)).f_mapping, ((i) as u64), kgsl_gfp_mask((0 as i32)));
    if (!(__kforge_is_err(((folio) as *const core::ffi::c_void)))) {
        (*(page)) = ((((&raw mut (*(folio)).page)) as *mut page)).wrapping_offset(((0 as i32)) as isize);
        return (0 as i32);
    }
    return ((__kforge_ptr_err(((folio) as *const core::ffi::c_void))) as i32);
}

// source line 129
unsafe extern "C" fn kgsl_memdesc_get_reclaimed_pages(mut entry: *mut kgsl_mem_entry) -> i32 {
    let mut memdesc: *mut kgsl_memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(memdesc)).page_count))) { break '__kf_loop_1; }
            if !((*((*(memdesc)).pages).wrapping_offset((i) as isize))).is_null() {
                continue '__kf_loop_1;
            }
            mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
            ret = kgsl_read_mapping(memdesc, (((&raw mut (page))) as *mut *mut page), i);
            if (ret) != 0 {
                return ret;
            }
            kgsl_page_sync((*(memdesc)).dev, page, (4096 as u64), (0 as u32));
            mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
            if (!(!((*((*(memdesc)).pages).wrapping_offset((i) as isize))).is_null())) {
                (*((*(memdesc)).pages).wrapping_offset((i) as isize)) = page;
                atomic_dec((((&raw mut (*((*(entry)).r#priv)).unpinned_page_count)) as *mut atomic_t));
            } else {
                put_page(page);
            }
        }
    }
    mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    ret = kgsl_mmu_map((*(memdesc)).pagetable, memdesc);
    if (ret) != 0 {
        return ret;
    }
    trace_kgsl_reclaim_memdesc(entry, ((0 as i32)) != 0);
    atomic_and((!((((6144 as u64)) as i32))), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
    return (0 as i32);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_reclaim_to_pinned_state(mut process: *mut kgsl_process_private) -> i32 {
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut valid_entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut next: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    '__lbl_done: {
        next = (0 as i32);
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(process)).reclaim_lock)) as *mut mutex));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(process)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        count = atomic_read((((((&raw mut (*(process)).unpinned_page_count)) as *mut atomic_t)) as *const atomic_t));
        {
            '__kf_loop_1: loop {
                valid_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
                spin_lock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
                entry = ((idr_get_next((((&raw mut (*(process)).mem_idr)) as *mut idr), (((&raw mut (next))) as *mut i32))) as *mut kgsl_mem_entry);
                if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
                    spin_unlock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
                    break '__kf_loop_1;
                }
                if ((((((atomic_read((((((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((2048 as u64)))) != ((0 as u64))) {
                    valid_entry = kgsl_mem_entry_get(entry);
                }
                spin_unlock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
                if !(valid_entry).is_null() {
                    ret = kgsl_memdesc_get_reclaimed_pages(entry);
                    kgsl_mem_entry_put(entry);
                    if (ret) != 0 {
                        break '__lbl_done;
                    }
                }
                { let __old = next; let __nv = (__old).wrapping_add(1); next = __nv; __old };
            }
        }
        trace_kgsl_reclaim_process(process, ((count) as u32), ((0 as i32)) != 0);
        set_bit((0 as i64), (((((&raw mut (*(process)).state)) as *mut u64)) as *mut u64));
    } // label: done
    mutex_unlock((((&raw mut (*(process)).reclaim_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 214
unsafe extern "C" fn kgsl_reclaim_foreground_work(mut work: *mut work_struct) {
    let mut process: *mut kgsl_process_private = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((384 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(process)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        kgsl_reclaim_to_pinned_state(process);
    }
    kgsl_process_private_put(process);
}

// source line 224
unsafe extern "C" fn kgsl_proc_state_show(mut kobj: *mut kobject, mut attr: *mut kgsl_process_attribute, mut buf: *mut u8) -> i64 {
    let mut process: *mut kgsl_process_private = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(process)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((scnprintf(buf, (4096 as u64), ((b"foreground\n\0".as_ptr()) as *const u8))) as i64);
    } else {
        return ((scnprintf(buf, (4096 as u64), ((b"background\n\0".as_ptr()) as *const u8))) as i64);
    }
    0 as i64
}

// source line 236
unsafe extern "C" fn kgsl_proc_state_store(mut kobj: *mut kobject, mut attr: *mut kgsl_process_attribute, mut buf: *const u8, mut count: i64) -> i64 {
    let mut process: *mut kgsl_process_private = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
    if sysfs_streq(buf, ((b"foreground\0".as_ptr()) as *const u8)) {
        if (((!(test_and_set_bit((((1 as i32)) as i64), (((((&raw mut (*(process)).state)) as *mut u64)) as *mut u64))))) && ((kgsl_process_private_get(process)) != 0)) {
            kgsl_schedule_work((((&raw mut (*(process)).fg_work)) as *mut work_struct));
        }
    } else {
        if sysfs_streq(buf, ((b"background\0".as_ptr()) as *const u8)) {
            clear_bit((((1 as i32)) as i64), (((((&raw mut (*(process)).state)) as *mut u64)) as *mut u64));
        } else {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    return count;
}

// source line 254
unsafe extern "C" fn gpumem_reclaimed_show(mut kobj: *mut kobject, mut attr: *mut kgsl_process_attribute, mut buf: *mut u8) -> i64 {
    let mut process: *mut kgsl_process_private = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((atomic_read((((((&raw mut (*(process)).unpinned_page_count)) as *mut atomic_t)) as *const atomic_t))) << (((12 as i32)) as u32)))) as i64);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_reclaim_proc_sysfs_init(mut process: *mut kgsl_process_private) {
    { let mut __ret_warn_on: i32 = (((!((!((sysfs_create_files((((&raw mut (*(process)).kobj)) as *mut kobject), (((((&raw mut (proc_reclaim_attrs))) as *mut *const attribute)) as *const *const attribute))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_reclaim_73();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_proc_max_reclaim_limit_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (kgsl_reclaim_max_page_limit))) as *mut u32));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_proc_max_reclaim_limit_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), kgsl_reclaim_max_page_limit)) as i64);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_nr_to_scan_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (kgsl_nr_to_scan))) as *mut u32));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_nr_to_scan_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), kgsl_nr_to_scan)) as i64);
}

// source line 308
unsafe extern "C" fn kgsl_reclaim_process(mut process: *mut kgsl_process_private, mut pages_to_reclaim: u32) -> u32 {
    let mut memdesc: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut valid_entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut next: u32 = (0 as u32);
    let mut remaining: u32 = pages_to_reclaim;
    let mut r#priv: u32 = (0 as u32);
    if (!((mutex_trylock((((&raw mut (*(process)).reclaim_lock)) as *mut mutex))) != 0)) {
        return (0 as u32);
    }
    '__kf_loop_1: while (remaining) != 0 {
        if ((((atomic_read((((((&raw mut (*(process)).unpinned_page_count)) as *mut atomic_t)) as *const atomic_t))) as u32)) >= (kgsl_reclaim_max_page_limit)) {
            break '__kf_loop_1;
        }
        if (atomic_read((((((&raw mut (*(process)).cmd_count)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__kf_loop_1;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(process)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__kf_loop_1;
        }
        valid_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
        spin_lock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
        entry = ((idr_get_next((((&raw mut (*(process)).mem_idr)) as *mut idr), (((((&raw mut (next))) as *mut u32)) as *mut i32))) as *mut kgsl_mem_entry);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
            spin_unlock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
            break '__kf_loop_1;
        }
        memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
        r#priv = ((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u32);
        if (((((((!(((*(entry)).pending_free) != 0))) && ((((((r#priv) as u64)) & ((1024 as u64)))) != 0))) && ((!((((((r#priv) as u64)) & ((2048 as u64)))) != 0))))) && ((!((((((r#priv) as u64)) & ((4096 as u64)))) != 0)))) {
            valid_entry = kgsl_mem_entry_get(entry);
        }
        spin_unlock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
        if (!(!(valid_entry).is_null())) {
            { let __old = next; let __nv = (__old).wrapping_add(1); next = __nv; __old };
            continue '__kf_loop_1;
        }
        if (atomic_read((((((&raw mut (*(valid_entry)).vbo_count)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            kgsl_mem_entry_put(entry);
            { let __old = next; let __nv = (__old).wrapping_add(1); next = __nv; __old };
            continue '__kf_loop_1;
        }
        if ((((((atomic_read((((((&raw mut (*(process)).unpinned_page_count)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_add((*(memdesc)).page_count))) > (kgsl_reclaim_max_page_limit)) {
            kgsl_mem_entry_put(entry);
            { let __old = next; let __nv = (__old).wrapping_add(1); next = __nv; __old };
            continue '__kf_loop_1;
        }
        if (((*(memdesc)).page_count) > (remaining)) {
            kgsl_mem_entry_put(entry);
            { let __old = next; let __nv = (__old).wrapping_add(1); next = __nv; __old };
            continue '__kf_loop_1;
        }
        if (!((kgsl_mmu_unmap((*(memdesc)).pagetable, memdesc)) != 0)) {
            kgsl_memdesc_clear_unevictable(process, memdesc);
            { let __old = remaining; let __nv = __old.wrapping_sub((*(memdesc)).page_count); remaining = __nv; __nv };
            reclaim_shmem_address_space((*((*(memdesc)).shmem_filp)).f_mapping);
            mapping_set_unevictable((*((*(memdesc)).shmem_filp)).f_mapping);
            atomic_or((((2048 as u64)) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
            trace_kgsl_reclaim_memdesc(entry, ((1 as i32)) != 0);
        }
        kgsl_mem_entry_put(entry);
        { let __old = next; let __nv = (__old).wrapping_add(1); next = __nv; __old };
    }
    if (next) != 0 {
        clear_bit((0 as i64), (((((&raw mut (*(process)).state)) as *mut u64)) as *mut u64));
    }
    trace_kgsl_reclaim_process(process, ((pages_to_reclaim).wrapping_sub(remaining)), ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(process)).reclaim_lock)) as *mut mutex));
    return ((pages_to_reclaim).wrapping_sub(remaining));
}

// source line 401
unsafe extern "C" fn kgsl_reclaim_background_work(mut work: *mut work_struct) {
    let mut bg_proc: u32 = (0 as u32);
    let mut nr_pages: u32 = ((atomic_read((((((&raw mut (kgsl_nr_to_reclaim))) as *mut atomic_t)) as *const atomic_t))) as u32);
    let mut pp_nr_pages: u64 = 0 as u64;
    let mut kgsl_reclaim_process_list: list_head = core::mem::zeroed::<list_head>();
    let mut process: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut next: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    INIT_LIST_HEAD((((&raw mut (kgsl_reclaim_process_list))) as *mut list_head));
    _raw_read_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    {
        process = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(process)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; process = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(process)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(process)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!((kgsl_process_private_get(process)) != 0)))) {
                continue '__kf_loop_1;
            }
            { let __old = bg_proc; let __nv = (__old).wrapping_add(1); bg_proc = __nv; __old };
            list_add((((&raw mut (*(process)).reclaim_list)) as *mut list_head), (((&raw mut (kgsl_reclaim_process_list))) as *mut list_head));
        }
    }
    _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    {
        process = { {
}
((((((((*((((&raw mut (kgsl_reclaim_process_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(process)).reclaim_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; process = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(process)).reclaim_list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_reclaim_process_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!((nr_pages) != 0)) {
                break '__kf_loop_2;
            }
            pp_nr_pages = ((nr_pages) as u64);
            { let mut __base: u32 = { let __old = bg_proc; let __nv = (__old).wrapping_sub(1); bg_proc = __nv; __old };
let mut __rem: u32 = (({ let __a: u64 = pp_nr_pages; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pp_nr_pages = { let __a: u64 = pp_nr_pages; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            { let __old = nr_pages; let __nv = __old.wrapping_sub(kgsl_reclaim_process(process, ((pp_nr_pages) as u32))); nr_pages = __nv; __nv };
        }
    }
    {
        { { let __v: *mut kgsl_process_private = { {
}
((((((((*((((&raw mut (kgsl_reclaim_process_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; process = __v; __v }; { let __v: *mut kgsl_process_private = { {
}
(((((((((*(process)).reclaim_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; next = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut kgsl_process_private = next; process = __v; __v }; { let __v: *mut kgsl_process_private = { {
}
(((((((((*(next)).reclaim_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(process)).reclaim_list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_reclaim_process_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            list_del((((&raw mut (*(process)).reclaim_list)) as *mut list_head));
            kgsl_process_private_put(process);
        }
    }
}

// source line 438
unsafe extern "C" fn kgsl_reclaim_shrink_scan_objects(mut shrinker: *mut shrinker, mut sc: *mut shrink_control) -> u64 {
    if (!(current_is_kswapd())) {
        return (0 as u64);
    }
    atomic_set((((&raw mut (kgsl_nr_to_reclaim))) as *mut atomic_t), (((if (kgsl_nr_to_scan) != 0 { ((kgsl_nr_to_scan) as u64) } else { (*(sc)).nr_to_scan })) as i32));
    kgsl_schedule_work((((&raw mut (reclaim_work))) as *mut work_struct));
    return ((atomic_read((((((&raw mut (kgsl_nr_to_reclaim))) as *mut atomic_t)) as *const atomic_t))) as u64);
}

// source line 452
unsafe extern "C" fn kgsl_reclaim_shrink_count_objects(mut shrinker: *mut shrinker, mut sc: *mut shrink_control) -> u64 {
    let mut process: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut count_reclaimable: u64 = (0 as u64);
    if (!(current_is_kswapd())) {
        return (0 as u64);
    }
    _raw_read_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    {
        process = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(process)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; process = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(process)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(process)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(process)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                { let __old = count_reclaimable; let __nv = __old.wrapping_add(((((kgsl_reclaim_max_page_limit).wrapping_sub(((atomic_read((((((&raw mut (*(process)).unpinned_page_count)) as *mut atomic_t)) as *const atomic_t))) as u32)))) as u64)); count_reclaimable = __nv; __nv };
            }
        }
    }
    _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    return count_reclaimable;
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_reclaim_proc_private_init(mut process: *mut kgsl_process_private) {
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(process)).reclaim_lock)) as *mut mutex), ((b"&process->reclaim_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(process)).fg_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(process)).fg_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(process)).fg_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(process)).fg_work)) as *mut work_struct))).func = Some(kgsl_reclaim_foreground_work);
        }
    }
    set_bit((0 as i64), (((((&raw mut (*(process)).state)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(process)).state)) as *mut u64)) as *mut u64));
    atomic_set((((&raw mut (*(process)).unpinned_page_count)) as *mut atomic_t), (0 as i32));
}

// source line 482
unsafe extern "C" fn kgsl_reclaim_shrinker_init() -> i32 {
    (kgsl_driver).reclaim_shrinker = shrinker_alloc((0 as u32), ((b"kgsl_reclaim_shrinker\0".as_ptr()) as *const u8));
    if (!(!((kgsl_driver).reclaim_shrinker).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*((kgsl_driver).reclaim_shrinker)).count_objects = Some(kgsl_reclaim_shrink_count_objects);
    (*((kgsl_driver).reclaim_shrinker)).scan_objects = Some(kgsl_reclaim_shrink_scan_objects);
    (*((kgsl_driver).reclaim_shrinker)).seeks = (2 as i32);
    (*((kgsl_driver).reclaim_shrinker)).batch = (0 as i64);
    shrinker_register((kgsl_driver).reclaim_shrinker);
    return (0 as i32);
}

// source line 499
unsafe extern "C" fn kgsl_reclaim_shrinker_close() {
    if !((kgsl_driver).reclaim_shrinker).is_null() {
        shrinker_free((kgsl_driver).reclaim_shrinker);
    }
    (kgsl_driver).reclaim_shrinker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut shrinker);
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_reclaim_start() -> i32 {
    return kgsl_reclaim_shrinker_init();
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_reclaim_init() -> i32 {
    let mut ret: i32 = kgsl_reclaim_start();
    if (ret) != 0 {
        { {
}
_printk(((b"\x013kgsl: reclaim: Failed to register shrinker\n\0".as_ptr()) as *const u8)) };
        return ret;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (reclaim_work))) as *mut work_struct), (0 as i32));
            (*((((&raw mut (reclaim_work))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (reclaim_work))) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (reclaim_work))) as *mut work_struct))).func = Some(kgsl_reclaim_background_work);
        }
    }
    return (0 as i32);
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_reclaim_close() {
    kgsl_reclaim_shrinker_close();
    cancel_work_sync((((&raw mut (reclaim_work))) as *mut work_struct));
}

