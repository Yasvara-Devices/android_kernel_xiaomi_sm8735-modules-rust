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

// Kernel ABI Surface Summary (163 total, 63 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 15 symbols
//   [irq_work  ] 2 symbols
//   [log       ] 9 symbols
//   [mm        ] 22 symbols
//   [of        ] 11 symbols
//   [other     ] 62 symbols
//   [qcom_ipc  ] 4 symbols
//   [string    ] 5 symbols
//   [sync      ] 28 symbols
//   [time      ] 3 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (15 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_frpc_adsprpc_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_frpc_adsprpc_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_pm_qos_add_request(dev: *mut device, req: *mut dev_pm_qos_request, r#type: u32, value: i32) -> i32;
    pub fn dev_pm_qos_remove_request(req: *mut dev_pm_qos_request) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_dev_pm_qos_request_active"]
    pub fn dev_pm_qos_request_active(req: *mut dev_pm_qos_request) -> i32;
    pub fn dev_pm_qos_update_request(req: *mut dev_pm_qos_request, new_value: i32) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn devm_gen_pool_create(dev: *mut device, min_alloc_order: i32, nid: i32, name: *const u8) -> *mut gen_pool;
    pub fn misc_deregister(misc: *mut miscdevice);
    pub fn misc_register(misc: *mut miscdevice) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: irq_work (2 symbols) ---
    #[link_name = "__kabi_wrap_frpc_adsprpc___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (9 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _dev_warn(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (22 symbols) ---
    #[link_name = "__kabi_wrap_frpc_adsprpc__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_frpc_adsprpc__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kasprintf(dev: *mut device, gfp: u32, fmt: *const u8, ...) -> *mut u8;
    #[link_name = "__kabi_wrap_frpc_adsprpc_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_frpc_adsprpc_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_export(exp_info: *const dma_buf_export_info) -> *mut dma_buf;
    pub fn dma_buf_fd(dmabuf: *mut dma_buf, flags: i32) -> i32;
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_get_sgtable_attrs(dev: *mut device, sgt: *mut sg_table, cpu_addr: *mut core::ffi::c_void, dma_addr: u64, size: u64, attrs: u64) -> i32;
    pub fn dma_map_sgtable(dev: *mut device, sgt: *mut sg_table, dir: u32, attrs: u64) -> i32;
    pub fn dma_mmap_attrs(dev: *mut device, vma: *mut vm_area_struct, cpu_addr: *mut core::ffi::c_void, dma_addr: u64, size: u64, attrs: u64) -> i32;
    pub fn dma_set_mask(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_dma_set_mask_and_coherent"]
    pub fn dma_set_mask_and_coherent(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_dma_unmap_sgtable"]
    pub fn dma_unmap_sgtable(dev: *mut device, sgt: *mut sg_table, dir: u32, attrs: u64);
    pub fn find_vma(mm: *mut mm_struct, addr: u64) -> *mut vm_area_struct;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (11 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_platform_depopulate(parent: *mut device);
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    pub fn of_property_read_variable_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz_min: u64, sz_max: u64) -> i32;
    pub fn of_reserved_mem_device_init_by_idx(dev: *mut device, np: *mut device_node, idx: i32) -> i32;
    // --- subsystem: other (62 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_frpc_adsprpc_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_frpc_adsprpc_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __compiletime_assert_1010();
    #[link_name = "__kabi_wrap_frpc_adsprpc___kgid_val"]
    pub fn __kgid_val(gid: kgid_t) -> u32;
    pub fn __pm_relax(ws: *mut wakeup_source);
    #[link_name = "__kabi_wrap_frpc_adsprpc___preempt_count_add"]
    pub fn __preempt_count_add(val: i32);
    #[link_name = "__kabi_wrap_frpc_adsprpc___preempt_count_dec_and_test"]
    pub fn __preempt_count_dec_and_test() -> bool;
    pub fn __register_rpmsg_driver(drv: *mut rpmsg_driver, owner: *mut module) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_cpumask_first"]
    pub fn cpumask_first(srcp: *const cpumask) -> u32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_frpc_adsprpc_gen_pool_add_virt"]
    pub fn gen_pool_add_virt(pool: *mut gen_pool, addr: u64, phys: u64, size: u64, nid: i32) -> i32;
    pub fn gen_pool_destroy(arg0: *mut gen_pool);
    pub fn get_cpu_device(cpu: u32) -> *mut device;
    #[link_name = "__kabi_wrap_frpc_adsprpc_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_frpc_adsprpc_get_dma_buf"]
    pub fn get_dma_buf(dmabuf: *mut dma_buf);
    pub fn ida_alloc_range(arg0: *mut ida, min: u32, max: u32, arg3: u32) -> i32;
    pub fn ida_destroy(ida: *mut ida);
    pub fn ida_free(arg0: *mut ida, id: u32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_ida_init"]
    pub fn ida_init(ida: *mut ida);
    pub fn idr_alloc_cyclic(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_frpc_adsprpc_idr_init"]
    pub fn idr_init(idr: *mut idr);
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map_sg(domain: *mut iommu_domain, iova: u64, sg: *mut scatterlist, nents: u32, prot: i32, gfp: u32) -> i64;
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_frpc_adsprpc_iosys_map_set_vaddr"]
    pub fn iosys_map_set_vaddr(map: *mut iosys_map, vaddr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_frpc_adsprpc_kref_get"]
    pub fn kref_get(kref: *mut kref);
    #[link_name = "__kabi_wrap_frpc_adsprpc_kref_get_unless_zero"]
    pub fn kref_get_unless_zero(kref: *mut kref) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_frpc_adsprpc_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_frpc_adsprpc_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_frpc_adsprpc_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_frpc_adsprpc_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_frpc_adsprpc_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_current_vmid() -> i32;
    pub fn mem_buf_dma_buf_get_vmperm(dmabuf: *mut dma_buf, vmids: *mut *const i32, perms: *mut *const i32, nr_acl_entries: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_mmap_read_lock"]
    pub fn mmap_read_lock(mm: *mut mm_struct);
    #[link_name = "__kabi_wrap_frpc_adsprpc_mmap_read_unlock"]
    pub fn mmap_read_unlock(mm: *mut mm_struct);
    pub fn pm_wakeup_ws_event(ws: *mut wakeup_source, msec: u32, hard: bool);
    pub fn preempt_schedule();
    pub fn qcom_scm_assign_mem(mem_addr: u64, mem_sz: u64, src: *mut u64, newvm: *const qcom_scm_vmperm, dest_cnt: u32) -> i32;
    pub fn qcom_scm_is_available() -> bool;
    pub fn schedule();
    pub fn sg_free_table(arg0: *mut sg_table);
    #[link_name = "__kabi_wrap_frpc_adsprpc_sg_next"]
    pub fn sg_next(sg: *mut scatterlist) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_frpc_adsprpc_sg_phys"]
    pub fn sg_phys(sg: *mut scatterlist) -> u64;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    #[link_name = "__kabi_wrap_frpc_adsprpc_timespec64_sub"]
    pub fn timespec64_sub(lhs: timespec64, rhs: timespec64) -> timespec64;
    #[link_name = "__kabi_wrap_frpc_adsprpc_timespec64_to_ns"]
    pub fn timespec64_to_ns(ts: *const timespec64) -> i64;
    pub fn unregister_rpmsg_driver(drv: *mut rpmsg_driver);
    #[link_name = "__kabi_wrap_frpc_adsprpc_usecs_to_jiffies"]
    pub fn usecs_to_jiffies(u: u32) -> u64;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: qcom_ipc (4 symbols) ---
    pub fn pdr_add_lookup(pdr: *mut pdr_handle, service_name: *const u8, service_path: *const u8) -> *mut pdr_service;
    pub fn pdr_handle_alloc(status: Option<unsafe extern "C" fn(i32, *mut u8, *mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> *mut pdr_handle;
    pub fn pdr_handle_release(pdr: *mut pdr_handle);
    pub fn rpmsg_send(ept: *mut rpmsg_endpoint, data: *const core::ffi::c_void, len: i32) -> i32;
    // --- subsystem: string (5 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memdup_user_nul(arg0: *const core::ffi::c_void, arg1: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (28 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_frpc_adsprpc___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_frpc_adsprpc_atomic_add"]
    pub fn atomic_add(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_frpc_adsprpc_atomic_add_unless"]
    pub fn atomic_add_unless(v: *mut atomic_t, a: i32, u: i32) -> bool;
    #[link_name = "__kabi_wrap_frpc_adsprpc_atomic_cmpxchg"]
    pub fn atomic_cmpxchg(v: *mut atomic_t, old: i32, new: i32) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_atomic_cmpxchg_release"]
    pub fn atomic_cmpxchg_release(v: *mut atomic_t, old: i32, new: i32) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_frpc_adsprpc_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_atomic_sub"]
    pub fn atomic_sub(i: i32, v: *mut atomic_t);
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_frpc_adsprpc_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_frpc_adsprpc_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_frpc_adsprpc_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_frpc_adsprpc_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_frpc_adsprpc_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_frpc_adsprpc_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn try_wait_for_completion(x: *mut completion) -> bool;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    pub fn wait_for_completion_interruptible_timeout(x: *mut completion, timeout: u64) -> i64;
    // --- subsystem: time (3 symbols) ---
    #[link_name = "__kabi_wrap_frpc_adsprpc_ktime_get_boottime_ts64"]
    pub fn ktime_get_boottime_ts64(ts: *mut timespec64);
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    #[link_name = "__kabi_wrap_frpc_adsprpc_udelay"]
    pub fn udelay(usec: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_frpc_adsprpc_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_frpc_adsprpc_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_frpc_adsprpc_fastrpc_1();
    // --- external kernel globals ---
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __this_module: module;
    pub static mut cpu_topology: [cpu_topology; 32];
}
