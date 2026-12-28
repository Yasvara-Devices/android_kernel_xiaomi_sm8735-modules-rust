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

// Kernel ABI Surface Summary (126 total, 43 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 10 symbols
//   [irq_work  ] 3 symbols
//   [log       ] 2 symbols
//   [mm        ] 20 symbols
//   [of        ] 8 symbols
//   [other     ] 41 symbols
//   [power_clk ] 7 symbols
//   [qcom_ipc  ] 1 symbols
//   [string    ] 8 symbols
//   [sync      ] 16 symbols
//   [time      ] 4 symbols
//   [uaccess   ] 6 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    // --- subsystem: irq_work (3 symbols) ---
    #[link_name = "__kabi_wrap_qseecom_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_qseecom_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (20 symbols) ---
    #[link_name = "__kabi_wrap_qseecom_dlkm__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qseecom_dlkm__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qseecom_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qseecom_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qseecom_dlkm_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_begin_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_end_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    pub fn dma_buf_vmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map) -> i32;
    pub fn dma_buf_vunmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map);
    #[link_name = "__kabi_wrap_qseecom_dlkm_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_set_mask(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kfree_sensitive(objp: *const core::ffi::c_void);
    // --- subsystem: of (8 symbols) ---
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    #[link_name = "__kabi_wrap_qseecom_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qseecom_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_reserved_mem_device_init_by_idx(dev: *mut device, np: *mut device_node, idx: i32) -> i32;
    pub fn of_reserved_mem_lookup(np: *mut device_node) -> *mut reserved_mem;
    // --- subsystem: other (41 symbols) ---
    #[link_name = "__kabi_wrap_qseecom_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qseecom_dlkm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __compiletime_assert_682();
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    pub fn firmware_request_nowarn(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_should_stop() -> bool;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qseecom_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qseecom_dlkm_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_dma_buf_copy_vmperm(dmabuf: *mut dma_buf, vmids: *mut *mut i32, perms: *mut *mut i32, nr_acl_entries: *mut i32) -> i32;
    pub fn mem_buf_dma_buf_exclusive_owner(dmabuf: *mut dma_buf) -> bool;
    pub fn mem_buf_dma_buf_set_destructor(dmabuf: *mut dma_buf, dtor: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, dtor_data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_might_fault"]
    pub fn might_fault();
    #[link_name = "__kabi_wrap_qseecom_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_qseecom_dlkm_qcom_ice_set_fde_flag"]
    pub fn qcom_ice_set_fde_flag(flag: i32);
    #[link_name = "__kabi_wrap_qseecom_dlkm_qcom_ice_setup_ice_hw"]
    pub fn qcom_ice_setup_ice_hw(storage_type: *const u8, enable: i32) -> i32;
    pub fn qtee_shmbridge_allocate_shm(size: u64, shm: *mut qtee_shm) -> i32;
    pub fn qtee_shmbridge_deregister(handle: u64) -> i32;
    pub fn qtee_shmbridge_flush_shm_buf(shm: *mut qtee_shm);
    pub fn qtee_shmbridge_free_shm(shm: *mut qtee_shm);
    pub fn qtee_shmbridge_is_enabled() -> bool;
    pub fn qtee_shmbridge_query(paddr: u64) -> i32;
    pub fn qtee_shmbridge_register(paddr: u64, size: u64, ns_vmid_list: *mut u32, ns_vm_perm_list: *mut u32, ns_vmid_num: u32, tz_perm: u32, handle: *mut u64) -> i32;
    pub fn register_reboot_notifier(arg0: *mut notifier_block) -> i32;
    pub fn release_firmware(fw: *const firmware);
    #[link_name = "__kabi_wrap_qseecom_dlkm_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_qseecom_dlkm_sg_next"]
    pub fn sg_next(sg: *mut scatterlist) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_qseecom_dlkm_sg_phys"]
    pub fn sg_phys(sg: *mut scatterlist) -> u64;
    #[link_name = "__kabi_wrap_qseecom_dlkm_sigfillset"]
    pub fn sigfillset(set: *mut sigset_t);
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn unregister_reboot_notifier(arg0: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    // --- subsystem: power_clk (7 symbols) ---
    #[link_name = "__kabi_wrap_qseecom_dlkm_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_qseecom_dlkm_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    // --- subsystem: qcom_ipc (1 symbols) ---
    pub fn qcom_scm_qseecom_call(cmd_id: u32, desc: *mut qseecom_scm_desc, retry: bool) -> i32;
    // --- subsystem: string (8 symbols) ---
    pub fn get_option(str: *mut *mut u8, pint: *mut i32) -> i32;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memmove(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (16 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_qseecom_dlkm_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qseecom_dlkm_atomic_dec_if_positive"]
    pub fn atomic_dec_if_positive(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qseecom_dlkm_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_qseecom_dlkm_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_qseecom_dlkm_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (4 symbols) ---
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn msleep(msecs: u32);
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- subsystem: uaccess (6 symbols) ---
    #[link_name = "__kabi_wrap_qseecom_dlkm___uaccess_mask_ptr"]
    pub fn __uaccess_mask_ptr(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qseecom_dlkm_access_ok"]
    pub fn access_ok(addr: *const core::ffi::c_void, size: u64) -> i32;
    #[link_name = "__kabi_wrap_qseecom_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qseecom_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qseecom_dlkm_uaccess_ttbr0_disable"]
    pub fn uaccess_ttbr0_disable() -> bool;
    #[link_name = "__kabi_wrap_qseecom_dlkm_uaccess_ttbr0_enable"]
    pub fn uaccess_ttbr0_enable() -> bool;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_goto_qseecom_dlkm_qseecom_1(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
}
