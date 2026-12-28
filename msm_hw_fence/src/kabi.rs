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

// Kernel ABI Surface Summary (146 total, 71 static-inline wrappers in kabi_glue.c, 3 asm helpers):
//   [driver    ] 13 symbols
//   [io        ] 6 symbols
//   [log       ] 3 symbols
//   [mm        ] 22 symbols
//   [of        ] 9 symbols
//   [other     ] 66 symbols
//   [string    ] 2 symbols
//   [sync      ] 18 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (13 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_u64(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    #[link_name = "__kabi_wrap_msm_hw_fence_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_hw_fence_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_ioremap_wc(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_hw_fence_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    // --- subsystem: io (6 symbols) ---
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    pub fn memset_io(addr: *mut core::ffi::c_void, val: i32, count: u64);
    #[link_name = "__kabi_wrap_msm_hw_fence_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_hw_fence_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_hw_fence_writeq_relaxed"]
    pub fn writeq_relaxed(value: u64, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_hw_fence_writew_relaxed"]
    pub fn writew_relaxed(value: u16, addr: *mut core::ffi::c_void);
    // --- subsystem: log (3 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (22 symbols) ---
    pub fn __kvmalloc_node_noprof(size: u64, b: *mut [*mut kmem_cache; 14], align: u64, flags: u32, node: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_hw_fence__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_hw_fence__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn dma_alloc_attrs(dev: *mut device, size: u64, dma_handle: *mut u64, flag: u32, attrs: u64) -> *mut core::ffi::c_void;
    pub fn dma_fence_add_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb, func: Option<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb)>) -> i32;
    pub fn dma_fence_array_create(num_fences: i32, fences: *mut *mut dma_fence, context: u64, seqno: u32) -> *mut dma_fence_array;
    pub fn dma_fence_context_alloc(num: u32) -> u64;
    pub fn dma_fence_default_wait(fence: *mut dma_fence, intr: bool, timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_hw_fence_dma_fence_get"]
    pub fn dma_fence_get(fence: *mut dma_fence) -> *mut dma_fence;
    pub fn dma_fence_get_status(fence: *mut dma_fence) -> i32;
    pub fn dma_fence_init(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    #[link_name = "__kabi_wrap_msm_hw_fence_dma_fence_is_array"]
    pub fn dma_fence_is_array(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_dma_fence_is_hw_dma"]
    pub fn dma_fence_is_hw_dma(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_dma_fence_is_signaled"]
    pub fn dma_fence_is_signaled(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    pub fn dma_fence_remove_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_dma_fence_set_error"]
    pub fn dma_fence_set_error(fence: *mut dma_fence, error: i32);
    pub fn dma_fence_signal_locked(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_msm_hw_fence_dma_fence_spinlock"]
    pub fn dma_fence_spinlock(fence: *mut dma_fence) -> *mut spinlock;
    pub fn dma_free_attrs(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64, attrs: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    // --- subsystem: of (9 symbols) ---
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_find_compatible_node(from: *mut device_node, r#type: *const u8, compat: *const u8) -> *mut device_node;
    #[link_name = "__kabi_wrap_msm_hw_fence_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_msm_hw_fence_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_msm_hw_fence_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (66 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_hw_fence_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_msm_hw_fence___hash_init"]
    pub fn __hash_init(ht: *mut hlist_head, sz: u32);
    #[link_name = "__kabi_wrap_msm_hw_fence___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence___preempt_count_add"]
    pub fn __preempt_count_add(val: i32);
    #[link_name = "__kabi_wrap_msm_hw_fence___preempt_count_dec_and_test"]
    pub fn __preempt_count_dec_and_test() -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_hw_fence_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn fd_install(fd: u32, file: *mut file);
    pub fn fput(arg0: *mut file);
    #[link_name = "__kabi_wrap_msm_hw_fence_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_gh_cpusys_vm_get_share_mem_info"]
    pub fn gh_cpusys_vm_get_share_mem_info(res: *mut resource) -> i32;
    pub fn gh_dbl_read_and_clean(dbl_client_desc: *mut core::ffi::c_void, clear_flags: *mut u64, flags: u64) -> i32;
    pub fn gh_dbl_rx_register(label: u32, rx_cb: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn gh_rm_register_notifier(nb: *mut notifier_block) -> i32;
    pub fn ghd_rm_get_vmid(vm_name: u32, vmid: *mut u16) -> i32;
    pub fn ghd_rm_mem_share(mem_type: u8, flags: u8, label: u32, acl_desc: *mut gh_acl_desc, sgl_desc: *mut gh_sgl_desc, mem_attr_desc: *mut gh_mem_attr_desc, handle: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_hw_fence_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_hw_fence_hash_del"]
    pub fn hash_del(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_msm_hw_fence_hash_hashed"]
    pub fn hash_hashed(node: *mut hlist_node) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_hlist_add_head"]
    pub fn hlist_add_head(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_msm_hw_fence_hw_fence_dbg_enable_signaling"]
    pub fn hw_fence_dbg_enable_signaling(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_hw_fence_dbg_get_driver_name"]
    pub fn hw_fence_dbg_get_driver_name(fence: *mut dma_fence) -> *const u8;
    #[link_name = "__kabi_wrap_msm_hw_fence_hw_fence_dbg_get_timeline_name"]
    pub fn hw_fence_dbg_get_timeline_name(fence: *mut dma_fence) -> *const u8;
    #[link_name = "__kabi_wrap_msm_hw_fence_hw_fence_dbg_release"]
    pub fn hw_fence_dbg_release(fence: *mut dma_fence);
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_kref_get_unless_zero"]
    pub fn kref_get_unless_zero(kref: *mut kref) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_hw_fence_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_kref_read"]
    pub fn kref_read(kref: *const kref) -> u32;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_hw_fence_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_msm_hw_fence_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn preempt_schedule();
    pub fn put_unused_fd(fd: u32);
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    pub fn qcom_scm_assign_mem(mem_addr: u64, mem_sz: u64, src: *mut u64, newvm: *const qcom_scm_vmperm, dest_cnt: u32) -> i32;
    pub fn qcom_unregister_ssr_notifier(notify: *mut core::ffi::c_void, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_refcount_dec"]
    pub fn refcount_dec(r: *mut refcount_struct);
    #[link_name = "__kabi_wrap_msm_hw_fence_refcount_inc"]
    pub fn refcount_inc(r: *mut refcount_struct);
    #[link_name = "__kabi_wrap_msm_hw_fence_refcount_read"]
    pub fn refcount_read(r: *const refcount_struct) -> u32;
    #[link_name = "__kabi_wrap_msm_hw_fence_refcount_set"]
    pub fn refcount_set(r: *mut refcount_struct, n: i32);
    #[link_name = "__kabi_wrap_msm_hw_fence_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn rproc_get_by_phandle(phandle: u32) -> *mut rproc;
    pub fn rproc_put(rproc: *mut rproc);
    pub fn rproc_set_state(rproc: *mut rproc, state: bool) -> i32;
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_hw_fence_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn sync_file_create(fence: *mut dma_fence) -> *mut sync_file;
    pub fn sync_file_get_fence(fd: i32) -> *mut dma_fence;
    #[link_name = "__kabi_wrap_msm_hw_fence_to_dma_fence_array"]
    pub fn to_dma_fence_array(fence: *mut dma_fence) -> *mut dma_fence_array;
    #[link_name = "__kabi_wrap_msm_hw_fence_to_hw_dma_fence"]
    pub fn to_hw_dma_fence(fence: *mut dma_fence) -> *mut hw_dma_fence;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (18 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_hw_fence___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_msm_hw_fence_atomic_add_return"]
    pub fn atomic_add_return(i: i32, v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_atomic_or"]
    pub fn atomic_or(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_hw_fence_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_hw_fence_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_msm_hw_fence_atomic_xchg"]
    pub fn atomic_xchg(v: *mut atomic_t, new: i32) -> i32;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_msm_hw_fence_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_msm_hw_fence_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (5 symbols) ---
    #[link_name = "__kabi_wrap_msm_hw_fence_ktime_add_ms"]
    pub fn ktime_add_ms(kt: i64, msec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_hw_fence_ktime_compare"]
    pub fn ktime_compare(cmp1: i64, cmp2: i64) -> i32;
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_msm_hw_fence_ktime_set"]
    pub fn ktime_set(secs: i64, nsecs: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_hw_fence_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_msm_hw_fence_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_hw_fence_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_msm_hw_fence_hw_fence_drv_utils_1(__kf_in0: *mut core::ffi::c_void);
    pub fn __kabi_asm_msm_hw_fence_hw_fence_drv_utils_2(__kf_in0: *mut core::ffi::c_void);
    pub fn __kabi_asm_msm_hw_fence_hw_fence_drv_utils_3(__kf_in0: *mut core::ffi::c_void);
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut arch_timer_read_counter: Option<unsafe extern "C" fn() -> u64>;
    pub static param_ops_bool: kernel_param_ops;
}
