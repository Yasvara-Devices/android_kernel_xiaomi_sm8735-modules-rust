// ===========================================================================
// LAYER 2: Thin Kernel ABI Boundary (kabi.rs)
// Auto-discovered by kforge. When migrating Linux 6.12 -> 7.4-rc,
// only signatures in this file need reconciliation.
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;

#[inline(always)]
pub unsafe fn __kforge_is_err<T>(ptr: *const T) -> bool {
    (ptr as usize) >= (usize::MAX - 4094)
}
#[inline(always)]
pub unsafe fn __kforge_ptr_err<T>(ptr: *const T) -> i64 {
    ptr as isize as i64
}
#[inline(always)]
pub unsafe fn __kforge_err_ptr<T>(err: i64) -> *mut T {
    err as isize as *mut T
}
#[repr(transparent)]
pub struct __KfUsedPtr(pub *const ());
unsafe impl Sync for __KfUsedPtr {}

// Kernel ABI Surface Summary (40 total, 11 static-inline wrappers in kabi_glue.c, 3 asm helpers):
//   [driver    ] 5 symbols
//   [log       ] 3 symbols
//   [mm        ] 5 symbols
//   [of        ] 2 symbols
//   [other     ] 19 symbols
//   [string    ] 2 symbols
//   [sync      ] 3 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (5 symbols) ---
    #[link_name = "__kabi_wrap_cnss_prealloc_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_emit(buf: *mut u8, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_cnss_prealloc_sysfs_remove_file"]
    pub fn sysfs_remove_file(kobj: *mut kobject, attr: *const attribute);
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: log (3 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_cnss_prealloc__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_cnss_prealloc_kmem_cache_create_usercopy"]
    pub fn kmem_cache_create_usercopy(name: *const u8, size: u32, align: u32, flags: u32, useroffset: u32, usersize: u32, ctor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>) -> *mut kmem_cache;
    pub fn kmem_cache_destroy(s: *mut kmem_cache);
    pub fn krealloc_node_align_noprof(objp: *const core::ffi::c_void, new_size: u64, align: u64, flags: u32, nid: i32) -> *mut core::ffi::c_void;
    // --- subsystem: of (2 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_find_node_with_property(from: *mut device_node, prop_name: *const u8) -> *mut device_node;
    // --- subsystem: other (19 symbols) ---
    pub fn __compiletime_assert_519();
    #[link_name = "__kabi_wrap_cnss_prealloc_arch_irqs_disabled_flags"]
    pub fn arch_irqs_disabled_flags(flags: u64) -> bool;
    #[link_name = "__kabi_wrap_cnss_prealloc_arch_local_save_flags"]
    pub fn arch_local_save_flags() -> u64;
    #[link_name = "__kabi_wrap_cnss_prealloc_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_del(kobj: *mut kobject);
    pub fn kobject_init_and_add(kobj: *mut kobject, ktype: *const kobj_type, parent: *mut kobject, fmt: *const u8, ...) -> i32;
    pub fn kobject_put(kobj: *mut kobject);
    pub fn kstrtobool(s: *const u8, res: *mut bool) -> i32;
    #[link_name = "__kabi_wrap_cnss_prealloc_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mempool_alloc_noprof(pool: *mut mempool, gfp_mask: u32) -> *mut core::ffi::c_void;
    pub fn mempool_alloc_slab(gfp_mask: u32, pool_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn mempool_create_node_noprof(min_nr: i32, alloc_fn: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void) -> *mut core::ffi::c_void>, free_fn: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>, pool_data: *mut core::ffi::c_void, gfp_mask: u32, nid: i32) -> *mut mempool;
    pub fn mempool_destroy(pool: *mut mempool);
    pub fn mempool_free(element: *mut core::ffi::c_void, pool: *mut mempool);
    pub fn mempool_free_slab(element: *mut core::ffi::c_void, pool_data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_cnss_prealloc_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn sprint_symbol(buffer: *mut u8, address: u64) -> i32;
    pub fn stack_trace_save(store: *mut u64, size: u32, skipnr: u32) -> u32;
    // --- subsystem: string (2 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: sync (3 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_cnss_prealloc_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_cnss_prealloc_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (1 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_cnss_prealloc_cnss_prealloc_1();
    pub fn __kabi_asm_cnss_prealloc_cnss_prealloc_2();
    pub fn __kabi_asm_cnss_prealloc_cnss_prealloc_3();
    // --- external kernel globals ---
    pub static mut jiffies: u64;
    pub static mut kernel_kobj: *mut kobject;
    pub static kobj_sysfs_ops: sysfs_ops;
}
