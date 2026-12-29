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

// Kernel ABI Surface Summary (1323 total, 414 static-inline wrappers in kabi_glue.c, 172 asm helpers):
//   [driver    ] 64 symbols
//   [io        ] 13 symbols
//   [irq_work  ] 11 symbols
//   [log       ] 15 symbols
//   [mm        ] 68 symbols
//   [of        ] 28 symbols
//   [other     ] 982 symbols
//   [power_clk ] 30 symbols
//   [qcom_ipc  ] 32 symbols
//   [string    ] 5 symbols
//   [sync      ] 49 symbols
//   [time      ] 23 symbols
//   [uaccess   ] 3 symbols

extern "C" {
    // --- subsystem: driver (64 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_attr_read(file: *mut file, buf: *mut u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_attr_write(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_attr_write_signed(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_lookup(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    pub fn dev_driver_string(dev: *const device) -> *const u8;
    pub fn dev_err_probe(dev: *const device, err: i32, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_pm_domain_attach_by_name(dev: *mut device, name: *const u8) -> *mut device;
    pub fn dev_pm_domain_detach(dev: *mut device, power_off: bool);
    pub fn dev_pm_genpd_add_notifier(dev: *mut device, nb: *mut notifier_block) -> i32;
    pub fn dev_pm_genpd_remove_notifier(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_dev_pm_opp_add"]
    pub fn dev_pm_opp_add(dev: *mut device, freq: u64, u_volt: u64) -> i32;
    pub fn dev_pm_opp_find_freq_exact(dev: *mut device, freq: u64, available: bool) -> *mut dev_pm_opp;
    pub fn dev_pm_opp_get_opp_count(dev: *mut device) -> i32;
    pub fn dev_pm_opp_get_voltage(opp: *mut dev_pm_opp) -> u64;
    pub fn dev_pm_opp_put(opp: *mut dev_pm_opp);
    pub fn dev_pm_opp_remove_all_dynamic(dev: *mut device);
    pub fn dev_pm_qos_add_notifier(dev: *mut device, notifier: *mut notifier_block, r#type: u32) -> i32;
    pub fn dev_pm_qos_add_request(dev: *mut device, req: *mut dev_pm_qos_request, r#type: u32, value: i32) -> i32;
    pub fn dev_pm_qos_remove_notifier(dev: *mut device, notifier: *mut notifier_block, r#type: u32) -> i32;
    pub fn dev_pm_qos_remove_request(req: *mut dev_pm_qos_request) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_dev_pm_qos_request_active"]
    pub fn dev_pm_qos_request_active(req: *mut dev_pm_qos_request) -> i32;
    pub fn dev_pm_qos_update_request(req: *mut dev_pm_qos_request, new_value: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_dev_pm_syscore_device"]
    pub fn dev_pm_syscore_device(dev: *mut device, val: bool);
    #[link_name = "__kabi_wrap_msm_kgsl_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn device_link_add(consumer: *mut device, supplier: *mut device, flags: u32) -> *mut device_link;
    pub fn device_register(dev: *mut device) -> i32;
    pub fn device_show_int(dev: *mut device, attr: *const device_attribute, buf: *mut u8) -> i64;
    pub fn device_store_int(dev: *mut device, attr: *const device_attribute, buf: *const u8, count: u64) -> i64;
    pub fn device_unregister(dev: *mut device);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_ioremap_resource(dev: *mut device, res: *const resource) -> *mut core::ffi::c_void;
    pub fn devm_iounmap(dev: *mut device, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_kgsl_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_devm_reset_control_get"]
    pub fn devm_reset_control_get(dev: *mut device, id: *const u8) -> *mut reset_control;
    pub fn platform_device_put(pdev: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn platform_get_irq_byname(arg0: *mut platform_device, arg1: *const u8) -> i32;
    pub fn platform_get_irq_byname_optional(dev: *mut platform_device, name: *const u8) -> i32;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    pub fn put_device(dev: *mut device);
    pub fn sysfs_create_bin_file(kobj: *mut kobject, attr: *const bin_attribute) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    pub fn sysfs_create_files(kobj: *mut kobject, attr: *const *const attribute) -> i32;
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_create_link(kobj: *mut kobject, target: *mut kobject, name: *const u8) -> i32;
    pub fn sysfs_notify(kobj: *mut kobject, dir: *const u8, attr: *const u8);
    pub fn sysfs_remove_bin_file(kobj: *mut kobject, attr: *const bin_attribute);
    pub fn sysfs_remove_files(kobj: *mut kobject, attr: *const *const attribute);
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    pub fn sysfs_streq(s1: *const u8, s2: *const u8) -> bool;
    // --- subsystem: io (13 symbols) ---
    pub fn __ioremap_prot(phys: u64, size: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl___raw_readl"]
    pub fn __raw_readl(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl___raw_writel"]
    pub fn __raw_writel(val: u32, addr: *mut core::ffi::c_void);
    pub fn iounmap(addr: *mut core::ffi::c_void);
    pub fn memcpy_fromio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    pub fn memcpy_toio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    pub fn memunmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_kgsl_readl"]
    pub fn readl(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_readq_relaxed"]
    pub fn readq_relaxed(addr: *const core::ffi::c_void) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_writel"]
    pub fn writel(value: u32, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_kgsl_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (11 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_msm_kgsl___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    pub fn disable_irq_nosync(irq: u32);
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (15 symbols) ---
    pub fn _dev_crit(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _dev_warn(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_open(arg0: *mut file, arg1: *const seq_operations) -> i32;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    pub fn seq_putc(m: *mut seq_file, c: u8);
    #[link_name = "__kabi_wrap_msm_kgsl_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn seq_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (68 symbols) ---
    pub fn __free_pages(page: *mut page, order: u32);
    pub fn __kmem_cache_create_args(name: *const u8, object_size: u32, args: *mut kmem_cache_args, flags: u32) -> *mut kmem_cache;
    pub fn __kvmalloc_node_noprof(size: u64, b: *mut [*mut kmem_cache; 14], align: u64, flags: u32, node: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl___mk_vma_flags"]
    pub fn __mk_vma_flags(flags: vma_flags_t, count: u64, bits: *const i32) -> vma_flags_t;
    #[link_name = "__kabi_wrap_msm_kgsl__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl__kvmalloc_array_node_noprof"]
    pub fn _kvmalloc_array_node_noprof(n: u64, size: u64, flags: u32, node: i32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_alloc_pages_noprof"]
    pub fn alloc_pages_noprof(gfp_mask: u32, order: u32) -> *mut page;
    #[link_name = "__kabi_wrap_msm_kgsl_compound_order"]
    pub fn compound_order(page: *const page) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kmalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn devm_kmemdup(dev: *mut device, src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_alloc_attrs(dev: *mut device, size: u64, dma_handle: *mut u64, flag: u32, attrs: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    pub fn dma_fence_add_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb, func: Option<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb)>) -> i32;
    pub fn dma_fence_array_create(num_fences: i32, fences: *mut *mut dma_fence, context: u64, seqno: u32) -> *mut dma_fence_array;
    pub fn dma_fence_context_alloc(num: u32) -> u64;
    pub fn dma_fence_default_wait(fence: *mut dma_fence, intr: bool, timeout: i64) -> i64;
    pub fn dma_fence_free(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_msm_kgsl_dma_fence_get"]
    pub fn dma_fence_get(fence: *mut dma_fence) -> *mut dma_fence;
    pub fn dma_fence_init(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    pub fn dma_fence_init64(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_dma_fence_is_signaled"]
    pub fn dma_fence_is_signaled(fence: *mut dma_fence) -> bool;
    pub fn __rcu_read_lock();
    pub fn __rcu_read_unlock();
    pub fn dma_fence_driver_name(fence: *mut dma_fence) -> *const u8;
    pub fn dma_fence_timeline_name(fence: *mut dma_fence) -> *const u8;
    #[link_name = "__kabi_wrap_msm_kgsl_dma_fence_is_signaled_locked"]
    pub fn dma_fence_is_signaled_locked(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    pub fn dma_fence_remove_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_dma_fence_set_error"]
    pub fn dma_fence_set_error(fence: *mut dma_fence, error: i32);
    pub fn dma_fence_signal(fence: *mut dma_fence);
    pub fn dma_fence_signal_locked(fence: *mut dma_fence);
    pub fn dma_fence_wait_timeout(arg0: *mut dma_fence, intr: bool, timeout: i64) -> i64;
    pub fn dma_free_attrs(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64, attrs: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_set_coherent_mask(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_dma_sync_sg_for_cpu"]
    pub fn dma_sync_sg_for_cpu(dev: *mut device, sg: *mut scatterlist, nelems: i32, dir: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_dma_sync_sg_for_device"]
    pub fn dma_sync_sg_for_device(dev: *mut device, sg: *mut scatterlist, nelems: i32, dir: u32);
    pub fn find_vma(mm: *mut mm_struct, addr: u64) -> *mut vm_area_struct;
    pub fn find_vma_intersection(mm: *mut mm_struct, start_addr: u64, end_addr: u64) -> *mut vm_area_struct;
    #[link_name = "__kabi_wrap_msm_kgsl_get_page"]
    pub fn get_page(page: *mut page);
    #[link_name = "__kabi_wrap_msm_kgsl_get_unmapped_area"]
    pub fn get_unmapped_area(file: *mut file, addr: u64, len: u64, pgoff: u64, flags: u64) -> u64;
    pub fn get_user_pages(start: u64, nr_pages: u64, gup_flags: u32, pages: *mut *mut page) -> i64;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kmem_cache_alloc_noprof(cachep: *mut kmem_cache, flags: u32) -> *mut core::ffi::c_void;
    pub fn kmem_cache_destroy(s: *mut kmem_cache);
    pub fn kmem_cache_free(s: *mut kmem_cache, objp: *mut core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    pub fn mm_get_unmapped_area(filp: *mut file, addr: u64, len: u64, pgoff: u64, flags: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_mmdrop"]
    pub fn mmdrop(mm: *mut mm_struct);
    #[link_name = "__kabi_wrap_msm_kgsl_mmgrab"]
    pub fn mmgrab(mm: *mut mm_struct);
    #[link_name = "__kabi_wrap_msm_kgsl_put_page"]
    pub fn put_page(page: *mut page);
    pub fn reclaim_shmem_address_space(mapping: *mut address_space) -> i32;
    pub fn set_page_dirty_lock(page: *mut page) -> i32;
    pub fn split_page(page: *mut page, order: u32);
    pub fn vfree(addr: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_kgsl_vm_flags_clear"]
    pub fn vm_flags_clear(vma: *mut vm_area_struct, flags: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_vm_flags_set"]
    pub fn vm_flags_set(vma: *mut vm_area_struct, flags: u64);
    pub fn vm_insert_page(arg0: *mut vm_area_struct, addr: u64, arg2: *mut page) -> i32;
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_vmf_insert_page"]
    pub fn vmf_insert_page(vma: *mut vm_area_struct, addr: u64, page: *mut page) -> u32;
    pub fn vmf_insert_pfn(vma: *mut vm_area_struct, addr: u64, pfn: u64) -> u32;
    // --- subsystem: of (28 symbols) ---
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_device_get_match_data(dev: *const device) -> *const core::ffi::c_void;
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_of_dma_configure"]
    pub fn of_dma_configure(dev: *mut device, np: *mut device_node, force_dma: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_of_fdt_get_ddrtype"]
    pub fn of_fdt_get_ddrtype() -> i32;
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    #[link_name = "__kabi_wrap_msm_kgsl_of_find_matching_node"]
    pub fn of_find_matching_node(from: *mut device_node, matches: *const of_device_id) -> *mut device_node;
    pub fn of_find_matching_node_and_match(from: *mut device_node, matches: *const of_device_id, r#match: *mut *const of_device_id) -> *mut device_node;
    pub fn of_find_node_by_name(from: *mut device_node, name: *const u8) -> *mut device_node;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_child_by_name(node: *const device_node, name: *const u8) -> *mut device_node;
    pub fn of_get_next_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    #[link_name = "__kabi_wrap_msm_kgsl_of_node_get"]
    pub fn of_node_get(node: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_msm_kgsl_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_msm_kgsl_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_platform_depopulate(parent: *mut device);
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    pub fn of_prop_next_string(prop: *const property, cur: *const u8) -> *const u8;
    pub fn of_property_count_elems_of_size(np: *const device_node, propname: *const u8, elem_size: i32) -> i32;
    pub fn of_property_match_string(np: *const device_node, propname: *const u8, string: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    // --- subsystem: other (982 symbols) ---
    #[link_name = "__kabi_wrap_msm_kgsl_BINDOBJ"]
    pub fn BINDOBJ(obj: *mut kgsl_drawobj) -> *mut kgsl_drawobj_bind;
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_KGSL_STATS_ADD"]
    pub fn KGSL_STATS_ADD(size: u64, stat: *mut atomic64_t, max: *mut atomic64_t);
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_PTR_ERR_OR_ZERO"]
    pub fn PTR_ERR_OR_ZERO(ptr: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_SHMEM_I"]
    pub fn SHMEM_I(inode: *mut inode) -> *mut shmem_inode_info;
    #[link_name = "__kabi_wrap_msm_kgsl_TIMELINEOBJ"]
    pub fn TIMELINEOBJ(obj: *mut kgsl_drawobj) -> *mut kgsl_drawobj_timeline;
    #[link_name = "__kabi_wrap_msm_kgsl__CMD_MSG_HDR"]
    pub fn _CMD_MSG_HDR(hdr: *mut u32, id: i32, size: u64) -> i32;
    pub fn ____wrong_branch_error() -> bool;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __clk_is_enabled(clk: *mut clk) -> bool;
    pub fn __compiletime_assert_1000();
    pub fn __compiletime_assert_1001();
    pub fn __compiletime_assert_1002();
    pub fn __compiletime_assert_1003();
    pub fn __compiletime_assert_1004();
    pub fn __compiletime_assert_1005();
    pub fn __compiletime_assert_1006();
    pub fn __compiletime_assert_1007();
    pub fn __compiletime_assert_1008();
    pub fn __compiletime_assert_1009();
    pub fn __compiletime_assert_1010();
    pub fn __compiletime_assert_1011();
    pub fn __compiletime_assert_1012();
    pub fn __compiletime_assert_1013();
    pub fn __compiletime_assert_1014();
    pub fn __compiletime_assert_1015();
    pub fn __compiletime_assert_1016();
    pub fn __compiletime_assert_1017();
    pub fn __compiletime_assert_1018();
    pub fn __compiletime_assert_1019();
    pub fn __compiletime_assert_1020();
    pub fn __compiletime_assert_1021();
    pub fn __compiletime_assert_1022();
    pub fn __compiletime_assert_1023();
    pub fn __compiletime_assert_1024();
    pub fn __compiletime_assert_1025();
    pub fn __compiletime_assert_1026();
    pub fn __compiletime_assert_1027();
    pub fn __compiletime_assert_1028();
    pub fn __compiletime_assert_1029();
    pub fn __compiletime_assert_1030();
    pub fn __compiletime_assert_1031();
    pub fn __compiletime_assert_1032();
    pub fn __compiletime_assert_1033();
    pub fn __compiletime_assert_1034();
    pub fn __compiletime_assert_1035();
    pub fn __compiletime_assert_1036();
    pub fn __compiletime_assert_1037();
    pub fn __compiletime_assert_1038();
    pub fn __compiletime_assert_1039();
    pub fn __compiletime_assert_1040();
    pub fn __compiletime_assert_1041();
    pub fn __compiletime_assert_1042();
    pub fn __compiletime_assert_1043();
    pub fn __compiletime_assert_1044();
    pub fn __compiletime_assert_1045();
    pub fn __compiletime_assert_1046();
    pub fn __compiletime_assert_1047();
    pub fn __compiletime_assert_1048();
    pub fn __compiletime_assert_1049();
    pub fn __compiletime_assert_1050();
    pub fn __compiletime_assert_1051();
    pub fn __compiletime_assert_1052();
    pub fn __compiletime_assert_1053();
    pub fn __compiletime_assert_1054();
    pub fn __compiletime_assert_1055();
    pub fn __compiletime_assert_1056();
    pub fn __compiletime_assert_1057();
    pub fn __compiletime_assert_1058();
    pub fn __compiletime_assert_1059();
    pub fn __compiletime_assert_1060();
    pub fn __compiletime_assert_1061();
    pub fn __compiletime_assert_1062();
    pub fn __compiletime_assert_1063();
    pub fn __compiletime_assert_1064();
    pub fn __compiletime_assert_1065();
    pub fn __compiletime_assert_1066();
    pub fn __compiletime_assert_1067();
    pub fn __compiletime_assert_1068();
    pub fn __compiletime_assert_1069();
    pub fn __compiletime_assert_1070();
    pub fn __compiletime_assert_1071();
    pub fn __compiletime_assert_1072();
    pub fn __compiletime_assert_1073();
    pub fn __compiletime_assert_1074();
    pub fn __compiletime_assert_1075();
    pub fn __compiletime_assert_1076();
    pub fn __compiletime_assert_1077();
    pub fn __compiletime_assert_1078();
    pub fn __compiletime_assert_1079();
    pub fn __compiletime_assert_1080();
    pub fn __compiletime_assert_1081();
    pub fn __compiletime_assert_1082();
    pub fn __compiletime_assert_1083();
    pub fn __compiletime_assert_1084();
    pub fn __compiletime_assert_1085();
    pub fn __compiletime_assert_1086();
    pub fn __compiletime_assert_1087();
    pub fn __compiletime_assert_1088();
    pub fn __compiletime_assert_1089();
    pub fn __compiletime_assert_1090();
    pub fn __compiletime_assert_1091();
    pub fn __compiletime_assert_1092();
    pub fn __compiletime_assert_1093();
    pub fn __compiletime_assert_1094();
    pub fn __compiletime_assert_1095();
    pub fn __compiletime_assert_1096();
    pub fn __compiletime_assert_1097();
    pub fn __compiletime_assert_1098();
    pub fn __compiletime_assert_1099();
    pub fn __compiletime_assert_1100();
    pub fn __compiletime_assert_1101();
    pub fn __compiletime_assert_1102();
    pub fn __compiletime_assert_1103();
    pub fn __compiletime_assert_1104();
    pub fn __compiletime_assert_1105();
    pub fn __compiletime_assert_1106();
    pub fn __compiletime_assert_1107();
    pub fn __compiletime_assert_1108();
    pub fn __compiletime_assert_1109();
    pub fn __compiletime_assert_1110();
    pub fn __compiletime_assert_1111();
    pub fn __compiletime_assert_1112();
    pub fn __compiletime_assert_1113();
    pub fn __compiletime_assert_1114();
    pub fn __compiletime_assert_1115();
    pub fn __compiletime_assert_1116();
    pub fn __compiletime_assert_1117();
    pub fn __compiletime_assert_1118();
    pub fn __compiletime_assert_1119();
    pub fn __compiletime_assert_1120();
    pub fn __compiletime_assert_1121();
    pub fn __compiletime_assert_1122();
    pub fn __compiletime_assert_1123();
    pub fn __compiletime_assert_1124();
    pub fn __compiletime_assert_1125();
    pub fn __compiletime_assert_1126();
    pub fn __compiletime_assert_1127();
    pub fn __compiletime_assert_1128();
    pub fn __compiletime_assert_1129();
    pub fn __compiletime_assert_1130();
    pub fn __compiletime_assert_1131();
    pub fn __compiletime_assert_1132();
    pub fn __compiletime_assert_1133();
    pub fn __compiletime_assert_1134();
    pub fn __compiletime_assert_1135();
    pub fn __compiletime_assert_1136();
    pub fn __compiletime_assert_1137();
    pub fn __compiletime_assert_1138();
    pub fn __compiletime_assert_1139();
    pub fn __compiletime_assert_1140();
    pub fn __compiletime_assert_1141();
    pub fn __compiletime_assert_1142();
    pub fn __compiletime_assert_1143();
    pub fn __compiletime_assert_1144();
    pub fn __compiletime_assert_1145();
    pub fn __compiletime_assert_1146();
    pub fn __compiletime_assert_1147();
    pub fn __compiletime_assert_1148();
    pub fn __compiletime_assert_1149();
    pub fn __compiletime_assert_1150();
    pub fn __compiletime_assert_1151();
    pub fn __compiletime_assert_1152();
    pub fn __compiletime_assert_1153();
    pub fn __compiletime_assert_1154();
    pub fn __compiletime_assert_1155();
    pub fn __compiletime_assert_1156();
    pub fn __compiletime_assert_1157();
    pub fn __compiletime_assert_1158();
    pub fn __compiletime_assert_1159();
    pub fn __compiletime_assert_1160();
    pub fn __compiletime_assert_1161();
    pub fn __compiletime_assert_1162();
    pub fn __compiletime_assert_1163();
    pub fn __compiletime_assert_1164();
    pub fn __compiletime_assert_1165();
    pub fn __compiletime_assert_1166();
    pub fn __compiletime_assert_1167();
    pub fn __compiletime_assert_1168();
    pub fn __compiletime_assert_1169();
    pub fn __compiletime_assert_1170();
    pub fn __compiletime_assert_1171();
    pub fn __compiletime_assert_1172();
    pub fn __compiletime_assert_1173();
    pub fn __compiletime_assert_1174();
    pub fn __compiletime_assert_1175();
    pub fn __compiletime_assert_1176();
    pub fn __compiletime_assert_1177();
    pub fn __compiletime_assert_1178();
    pub fn __compiletime_assert_1184();
    pub fn __compiletime_assert_1185();
    pub fn __compiletime_assert_1186();
    pub fn __compiletime_assert_1187();
    pub fn __compiletime_assert_1188();
    pub fn __compiletime_assert_1189();
    pub fn __compiletime_assert_1190();
    pub fn __compiletime_assert_1191();
    pub fn __compiletime_assert_1192();
    pub fn __compiletime_assert_1193();
    pub fn __compiletime_assert_1194();
    pub fn __compiletime_assert_1195();
    pub fn __compiletime_assert_1196();
    pub fn __compiletime_assert_1197();
    pub fn __compiletime_assert_1198();
    pub fn __compiletime_assert_1199();
    pub fn __compiletime_assert_1200();
    pub fn __compiletime_assert_1201();
    pub fn __compiletime_assert_1202();
    pub fn __compiletime_assert_1203();
    pub fn __compiletime_assert_1204();
    pub fn __compiletime_assert_1205();
    pub fn __compiletime_assert_1206();
    pub fn __compiletime_assert_1207();
    pub fn __compiletime_assert_1208();
    pub fn __compiletime_assert_1209();
    pub fn __compiletime_assert_1210();
    pub fn __compiletime_assert_1211();
    pub fn __compiletime_assert_1212();
    pub fn __compiletime_assert_1213();
    pub fn __compiletime_assert_1214();
    pub fn __compiletime_assert_1215();
    pub fn __compiletime_assert_1216();
    pub fn __compiletime_assert_1217();
    pub fn __compiletime_assert_1218();
    pub fn __compiletime_assert_1224();
    pub fn __compiletime_assert_1225();
    pub fn __compiletime_assert_1226();
    pub fn __compiletime_assert_1227();
    pub fn __compiletime_assert_1228();
    pub fn __compiletime_assert_1229();
    pub fn __compiletime_assert_1230();
    pub fn __compiletime_assert_1231();
    pub fn __compiletime_assert_1232();
    pub fn __compiletime_assert_1233();
    pub fn __compiletime_assert_1234();
    pub fn __compiletime_assert_1235();
    pub fn __compiletime_assert_1236();
    pub fn __compiletime_assert_1237();
    pub fn __compiletime_assert_1238();
    pub fn __compiletime_assert_1239();
    pub fn __compiletime_assert_1240();
    pub fn __compiletime_assert_1241();
    pub fn __compiletime_assert_1242();
    pub fn __compiletime_assert_1243();
    pub fn __compiletime_assert_1244();
    pub fn __compiletime_assert_1245();
    pub fn __compiletime_assert_1246();
    pub fn __compiletime_assert_1247();
    pub fn __compiletime_assert_1248();
    pub fn __compiletime_assert_1249();
    pub fn __compiletime_assert_1250();
    pub fn __compiletime_assert_1251();
    pub fn __compiletime_assert_1252();
    pub fn __compiletime_assert_1253();
    pub fn __compiletime_assert_1254();
    pub fn __compiletime_assert_1255();
    pub fn __compiletime_assert_1256();
    pub fn __compiletime_assert_1257();
    pub fn __compiletime_assert_1258();
    pub fn __compiletime_assert_1259();
    pub fn __compiletime_assert_1260();
    pub fn __compiletime_assert_1261();
    pub fn __compiletime_assert_1262();
    pub fn __compiletime_assert_1263();
    pub fn __compiletime_assert_1264();
    pub fn __compiletime_assert_1265();
    pub fn __compiletime_assert_1266();
    pub fn __compiletime_assert_1267();
    pub fn __compiletime_assert_1268();
    pub fn __compiletime_assert_1269();
    pub fn __compiletime_assert_1270();
    pub fn __compiletime_assert_1271();
    pub fn __compiletime_assert_1272();
    pub fn __compiletime_assert_1273();
    pub fn __compiletime_assert_556();
    pub fn __compiletime_assert_557();
    pub fn __compiletime_assert_558();
    pub fn __compiletime_assert_559();
    pub fn __compiletime_assert_560();
    pub fn __compiletime_assert_717();
    pub fn __compiletime_assert_735();
    pub fn __compiletime_assert_736();
    pub fn __compiletime_assert_737();
    pub fn __compiletime_assert_738();
    pub fn __compiletime_assert_739();
    pub fn __compiletime_assert_758();
    pub fn __compiletime_assert_759();
    pub fn __compiletime_assert_760();
    pub fn __compiletime_assert_761();
    pub fn __compiletime_assert_762();
    pub fn __compiletime_assert_763();
    pub fn __compiletime_assert_764();
    pub fn __compiletime_assert_765();
    pub fn __compiletime_assert_766();
    pub fn __compiletime_assert_767();
    pub fn __compiletime_assert_768();
    pub fn __compiletime_assert_769();
    pub fn __compiletime_assert_770();
    pub fn __compiletime_assert_771();
    pub fn __compiletime_assert_772();
    pub fn __compiletime_assert_773();
    pub fn __compiletime_assert_774();
    pub fn __compiletime_assert_775();
    pub fn __compiletime_assert_776();
    pub fn __compiletime_assert_777();
    pub fn __compiletime_assert_778();
    pub fn __compiletime_assert_779();
    pub fn __compiletime_assert_780();
    pub fn __compiletime_assert_781();
    pub fn __compiletime_assert_782();
    pub fn __compiletime_assert_783();
    pub fn __compiletime_assert_784();
    pub fn __compiletime_assert_785();
    pub fn __compiletime_assert_786();
    pub fn __compiletime_assert_787();
    pub fn __compiletime_assert_788();
    pub fn __compiletime_assert_789();
    pub fn __compiletime_assert_790();
    pub fn __compiletime_assert_791();
    pub fn __compiletime_assert_792();
    pub fn __compiletime_assert_793();
    pub fn __compiletime_assert_794();
    pub fn __compiletime_assert_795();
    pub fn __compiletime_assert_796();
    pub fn __compiletime_assert_797();
    pub fn __compiletime_assert_798();
    pub fn __compiletime_assert_799();
    pub fn __compiletime_assert_800();
    pub fn __compiletime_assert_801();
    pub fn __compiletime_assert_802();
    pub fn __compiletime_assert_803();
    pub fn __compiletime_assert_804();
    pub fn __compiletime_assert_805();
    pub fn __compiletime_assert_806();
    pub fn __compiletime_assert_807();
    pub fn __compiletime_assert_808();
    pub fn __compiletime_assert_809();
    pub fn __compiletime_assert_810();
    pub fn __compiletime_assert_811();
    pub fn __compiletime_assert_812();
    pub fn __compiletime_assert_813();
    pub fn __compiletime_assert_814();
    pub fn __compiletime_assert_815();
    pub fn __compiletime_assert_816();
    pub fn __compiletime_assert_817();
    pub fn __compiletime_assert_818();
    pub fn __compiletime_assert_819();
    pub fn __compiletime_assert_820();
    pub fn __compiletime_assert_821();
    pub fn __compiletime_assert_822();
    pub fn __compiletime_assert_823();
    pub fn __compiletime_assert_824();
    pub fn __compiletime_assert_825();
    pub fn __compiletime_assert_826();
    pub fn __compiletime_assert_827();
    pub fn __compiletime_assert_828();
    pub fn __compiletime_assert_829();
    pub fn __compiletime_assert_830();
    pub fn __compiletime_assert_831();
    pub fn __compiletime_assert_832();
    pub fn __compiletime_assert_833();
    pub fn __compiletime_assert_834();
    pub fn __compiletime_assert_835();
    pub fn __compiletime_assert_836();
    pub fn __compiletime_assert_837();
    pub fn __compiletime_assert_838();
    pub fn __compiletime_assert_839();
    pub fn __compiletime_assert_840();
    pub fn __compiletime_assert_841();
    pub fn __compiletime_assert_842();
    pub fn __compiletime_assert_843();
    pub fn __compiletime_assert_844();
    pub fn __compiletime_assert_845();
    pub fn __compiletime_assert_846();
    pub fn __compiletime_assert_847();
    pub fn __compiletime_assert_848();
    pub fn __compiletime_assert_849();
    pub fn __compiletime_assert_850();
    pub fn __compiletime_assert_851();
    pub fn __compiletime_assert_852();
    pub fn __compiletime_assert_853();
    pub fn __compiletime_assert_854();
    pub fn __compiletime_assert_855();
    pub fn __compiletime_assert_856();
    pub fn __compiletime_assert_857();
    pub fn __compiletime_assert_858();
    pub fn __compiletime_assert_859();
    pub fn __compiletime_assert_860();
    pub fn __compiletime_assert_861();
    pub fn __compiletime_assert_862();
    pub fn __compiletime_assert_863();
    pub fn __compiletime_assert_864();
    pub fn __compiletime_assert_865();
    pub fn __compiletime_assert_866();
    pub fn __compiletime_assert_867();
    pub fn __compiletime_assert_868();
    pub fn __compiletime_assert_869();
    pub fn __compiletime_assert_870();
    pub fn __compiletime_assert_871();
    pub fn __compiletime_assert_872();
    pub fn __compiletime_assert_873();
    pub fn __compiletime_assert_874();
    pub fn __compiletime_assert_875();
    pub fn __compiletime_assert_876();
    pub fn __compiletime_assert_877();
    pub fn __compiletime_assert_878();
    pub fn __compiletime_assert_879();
    pub fn __compiletime_assert_880();
    pub fn __compiletime_assert_881();
    pub fn __compiletime_assert_882();
    pub fn __compiletime_assert_883();
    pub fn __compiletime_assert_884();
    pub fn __compiletime_assert_885();
    pub fn __compiletime_assert_886();
    pub fn __compiletime_assert_887();
    pub fn __compiletime_assert_888();
    pub fn __compiletime_assert_889();
    pub fn __compiletime_assert_890();
    pub fn __compiletime_assert_891();
    pub fn __compiletime_assert_892();
    pub fn __compiletime_assert_893();
    pub fn __compiletime_assert_894();
    pub fn __compiletime_assert_895();
    pub fn __compiletime_assert_896();
    pub fn __compiletime_assert_897();
    pub fn __compiletime_assert_898();
    pub fn __compiletime_assert_899();
    pub fn __compiletime_assert_900();
    pub fn __compiletime_assert_901();
    pub fn __compiletime_assert_902();
    pub fn __compiletime_assert_903();
    pub fn __compiletime_assert_904();
    pub fn __compiletime_assert_905();
    pub fn __compiletime_assert_906();
    pub fn __compiletime_assert_907();
    pub fn __compiletime_assert_908();
    pub fn __compiletime_assert_909();
    pub fn __compiletime_assert_910();
    pub fn __compiletime_assert_911();
    pub fn __compiletime_assert_912();
    pub fn __compiletime_assert_913();
    pub fn __compiletime_assert_914();
    pub fn __compiletime_assert_915();
    pub fn __compiletime_assert_916();
    pub fn __compiletime_assert_917();
    pub fn __compiletime_assert_918();
    pub fn __compiletime_assert_919();
    pub fn __compiletime_assert_920();
    pub fn __compiletime_assert_921();
    pub fn __compiletime_assert_922();
    pub fn __compiletime_assert_923();
    pub fn __compiletime_assert_924();
    pub fn __compiletime_assert_925();
    pub fn __compiletime_assert_926();
    pub fn __compiletime_assert_927();
    pub fn __compiletime_assert_928();
    pub fn __compiletime_assert_929();
    pub fn __compiletime_assert_930();
    pub fn __compiletime_assert_931();
    pub fn __compiletime_assert_932();
    pub fn __compiletime_assert_933();
    pub fn __compiletime_assert_934();
    pub fn __compiletime_assert_935();
    pub fn __compiletime_assert_936();
    pub fn __compiletime_assert_937();
    pub fn __compiletime_assert_938();
    pub fn __compiletime_assert_939();
    pub fn __compiletime_assert_940();
    pub fn __compiletime_assert_941();
    pub fn __compiletime_assert_942();
    pub fn __compiletime_assert_943();
    pub fn __compiletime_assert_944();
    pub fn __compiletime_assert_945();
    pub fn __compiletime_assert_946();
    pub fn __compiletime_assert_947();
    pub fn __compiletime_assert_948();
    pub fn __compiletime_assert_949();
    pub fn __compiletime_assert_950();
    pub fn __compiletime_assert_951();
    pub fn __compiletime_assert_952();
    pub fn __compiletime_assert_953();
    pub fn __compiletime_assert_954();
    pub fn __compiletime_assert_955();
    pub fn __compiletime_assert_956();
    pub fn __compiletime_assert_957();
    pub fn __compiletime_assert_958();
    pub fn __compiletime_assert_959();
    pub fn __compiletime_assert_960();
    pub fn __compiletime_assert_961();
    pub fn __compiletime_assert_962();
    pub fn __compiletime_assert_963();
    pub fn __compiletime_assert_964();
    pub fn __compiletime_assert_965();
    pub fn __compiletime_assert_966();
    pub fn __compiletime_assert_967();
    pub fn __compiletime_assert_968();
    pub fn __compiletime_assert_969();
    pub fn __compiletime_assert_970();
    pub fn __compiletime_assert_971();
    pub fn __compiletime_assert_972();
    pub fn __compiletime_assert_973();
    pub fn __compiletime_assert_974();
    pub fn __compiletime_assert_975();
    pub fn __compiletime_assert_976();
    pub fn __compiletime_assert_977();
    pub fn __compiletime_assert_978();
    pub fn __compiletime_assert_979();
    pub fn __compiletime_assert_980();
    pub fn __compiletime_assert_981();
    pub fn __compiletime_assert_982();
    pub fn __compiletime_assert_983();
    pub fn __compiletime_assert_984();
    pub fn __compiletime_assert_985();
    pub fn __compiletime_assert_986();
    pub fn __compiletime_assert_987();
    pub fn __compiletime_assert_988();
    pub fn __compiletime_assert_989();
    pub fn __compiletime_assert_990();
    pub fn __compiletime_assert_991();
    pub fn __compiletime_assert_992();
    pub fn __compiletime_assert_993();
    pub fn __compiletime_assert_994();
    pub fn __compiletime_assert_995();
    pub fn __compiletime_assert_996();
    pub fn __compiletime_assert_997();
    pub fn __compiletime_assert_998();
    pub fn __compiletime_assert_999();
    #[link_name = "__kabi_wrap_msm_kgsl___dma_fence_is_later"]
    pub fn __dma_fence_is_later(fence: *mut dma_fence, f1: u64, f2: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl___ffs"]
    pub fn __ffs(word: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl___fls"]
    pub fn __fls(word: u64) -> u32;
    pub fn __folio_batch_release(fbatch: *mut folio_batch);
    #[link_name = "__kabi_wrap_msm_kgsl___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl___preempt_count_add"]
    pub fn __preempt_count_add(val: i32);
    #[link_name = "__kabi_wrap_msm_kgsl___preempt_count_dec_and_test"]
    pub fn __preempt_count_dec_and_test() -> bool;
    pub fn __sg_page_iter_next(piter: *mut sg_page_iter) -> bool;
    pub fn __sg_page_iter_start(piter: *mut sg_page_iter, sglist: *mut scatterlist, nents: u32, pgoffset: u64);
    #[link_name = "__kabi_wrap_msm_kgsl___simple_attr_check_format"]
    pub fn __simple_attr_check_format(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_msm_kgsl___tolower"]
    pub fn __tolower(c: u8) -> u8;
    pub fn __trace_set_current_state(state_value: i32);
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_msm_kgsl__compound_head"]
    pub fn _compound_head(page: *const page) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl__kgsl_context_get"]
    pub fn _kgsl_context_get(context: *mut kgsl_context) -> i32;
    pub fn _raw_read_lock(lock: *mut rwlock);
    pub fn _raw_read_unlock(lock: *mut rwlock);
    pub fn _raw_write_lock(lock: *mut rwlock);
    pub fn _raw_write_lock_irq(lock: *mut rwlock);
    pub fn _raw_write_unlock(lock: *mut rwlock);
    pub fn _raw_write_unlock_irq(lock: *mut rwlock);
    #[link_name = "__kabi_wrap_msm_kgsl_a5xx_coresight_init"]
    pub fn a5xx_coresight_init(device: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_a5xx_has_gpmu"]
    pub fn a5xx_has_gpmu(adreno_dev: *mut adreno_device) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_a6xx_coresight_init"]
    pub fn a6xx_coresight_init(device: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_allocate_global"]
    pub fn adreno_allocate_global(device: *mut kgsl_device, memdesc: *mut *mut kgsl_memdesc, size: u64, padding: u32, flags: u64, r#priv: u32, name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_checkreg_off"]
    pub fn adreno_checkreg_off(adreno_dev: *mut adreno_device, offset_name: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_clear_gpu_fault"]
    pub fn adreno_clear_gpu_fault(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_clear_gpu_halt"]
    pub fn adreno_clear_gpu_halt(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_cmd_is_ib"]
    pub fn adreno_cmd_is_ib(adreno_dev: *mut adreno_device, cmd: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_compare_pfp_version"]
    pub fn adreno_compare_pfp_version(adreno_dev: *mut adreno_device, version: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_compat_ioctl"]
    pub fn adreno_compat_ioctl(dev_priv: *mut kgsl_device_private, cmd: u32, arg: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_coresight_patch_pwrup_reglist"]
    pub fn adreno_coresight_patch_pwrup_reglist(adreno_dev: *mut adreno_device, dest: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_coresight_remove"]
    pub fn adreno_coresight_remove(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_coresight_start"]
    pub fn adreno_coresight_start(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_coresight_stop"]
    pub fn adreno_coresight_stop(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_drawctxt_detached"]
    pub fn adreno_drawctxt_detached(drawctxt: *mut adreno_context) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_drawctxt_get_pagetable"]
    pub fn adreno_drawctxt_get_pagetable(drawctxt: *mut adreno_context) -> *mut kgsl_pagetable;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_fence_trace_array_init"]
    pub fn adreno_fence_trace_array_init(device: *mut kgsl_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_get_gpu_halt"]
    pub fn adreno_get_gpu_halt(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_get_level"]
    pub fn adreno_get_level(context: *mut kgsl_context) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_getproperty_compat"]
    pub fn adreno_getproperty_compat(device: *mut kgsl_device, param: *mut kgsl_device_getproperty) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_gpu_fault"]
    pub fn adreno_gpu_fault(adreno_dev: *mut adreno_device) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_gpu_halt"]
    pub fn adreno_gpu_halt(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_ib_init_ib_obj"]
    pub fn adreno_ib_init_ib_obj(gpuaddr: u64, size: u64, obj_type: i32, entry: *mut kgsl_mem_entry, ib_obj: *mut adreno_ib_object);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_in_preempt_state"]
    pub fn adreno_in_preempt_state(adreno_dev: *mut adreno_device, state: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_irq_free"]
    pub fn adreno_irq_free(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a505_or_a506"]
    pub fn adreno_is_a505_or_a506(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a508"]
    pub fn adreno_is_a508(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a510"]
    pub fn adreno_is_a510(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a512"]
    pub fn adreno_is_a512(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a530"]
    pub fn adreno_is_a530(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a530v2"]
    pub fn adreno_is_a530v2(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a540"]
    pub fn adreno_is_a540(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a5xx"]
    pub fn adreno_is_a5xx(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a610_family"]
    pub fn adreno_is_a610_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a611"]
    pub fn adreno_is_a611(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a612"]
    pub fn adreno_is_a612(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a612_family"]
    pub fn adreno_is_a612_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a615_family"]
    pub fn adreno_is_a615_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a618"]
    pub fn adreno_is_a618(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a619"]
    pub fn adreno_is_a619(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a619_holi"]
    pub fn adreno_is_a619_holi(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a620"]
    pub fn adreno_is_a620(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a621"]
    pub fn adreno_is_a621(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a630"]
    pub fn adreno_is_a630(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a635"]
    pub fn adreno_is_a635(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a640"]
    pub fn adreno_is_a640(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a640_family"]
    pub fn adreno_is_a640_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a640v2"]
    pub fn adreno_is_a640v2(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a650"]
    pub fn adreno_is_a650(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a650_family"]
    pub fn adreno_is_a650_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a660"]
    pub fn adreno_is_a660(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a660_shima"]
    pub fn adreno_is_a660_shima(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a662"]
    pub fn adreno_is_a662(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a663"]
    pub fn adreno_is_a663(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a680"]
    pub fn adreno_is_a680(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a6xx"]
    pub fn adreno_is_a6xx(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_a702"]
    pub fn adreno_is_a702(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen6_3_26_0"]
    pub fn adreno_is_gen6_3_26_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7"]
    pub fn adreno_is_gen7(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_0_0"]
    pub fn adreno_is_gen7_0_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_0_1"]
    pub fn adreno_is_gen7_0_1(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_0_x_family"]
    pub fn adreno_is_gen7_0_x_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_11_0"]
    pub fn adreno_is_gen7_11_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_14_0_family"]
    pub fn adreno_is_gen7_14_0_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_17_0"]
    pub fn adreno_is_gen7_17_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_2_0"]
    pub fn adreno_is_gen7_2_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_2_1"]
    pub fn adreno_is_gen7_2_1(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_2_x_family"]
    pub fn adreno_is_gen7_2_x_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_3_0"]
    pub fn adreno_is_gen7_3_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_4_0"]
    pub fn adreno_is_gen7_4_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_6_0"]
    pub fn adreno_is_gen7_6_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_9_x"]
    pub fn adreno_is_gen7_9_x(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen7_no_cb_family"]
    pub fn adreno_is_gen7_no_cb_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen8"]
    pub fn adreno_is_gen8(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen8_0_x_family"]
    pub fn adreno_is_gen8_0_x_family(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_gen8_3_0"]
    pub fn adreno_is_gen8_3_0(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_is_preemption_enabled"]
    pub fn adreno_is_preemption_enabled(adreno_dev: *mut adreno_device) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_llcc_slice_deactivate"]
    pub fn adreno_llcc_slice_deactivate(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_long_ib_detect"]
    pub fn adreno_long_ib_detect(adreno_dev: *mut adreno_device) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_move_preempt_state"]
    pub fn adreno_move_preempt_state(adreno_dev: *mut adreno_device, old: u32, new: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_perfcntr_active_oob_get"]
    pub fn adreno_perfcntr_active_oob_get(adreno_dev: *mut adreno_device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_perfcntr_active_oob_put"]
    pub fn adreno_perfcntr_active_oob_put(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_perfcounter_kernel_get"]
    pub fn adreno_perfcounter_kernel_get(adreno_dev: *mut adreno_device, group: i32, countable: i32, lo: *mut u32, hi: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_preemption_feature_set"]
    pub fn adreno_preemption_feature_set(adreno_dev: *mut adreno_device) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_profile_assignments_ready"]
    pub fn adreno_profile_assignments_ready(profile: *mut adreno_profile) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_profile_enabled"]
    pub fn adreno_profile_enabled(profile: *mut adreno_profile) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_put_gpu_halt"]
    pub fn adreno_put_gpu_halt(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_rb_empty"]
    pub fn adreno_rb_empty(rb: *mut adreno_ringbuffer) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_readreg"]
    pub fn adreno_readreg(adreno_dev: *mut adreno_device, offset_name: u32, val: *mut u32);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_reg_offset_init"]
    pub fn adreno_reg_offset_init(reg_offsets: *mut u32);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_ringbuffer_set_pagetable"]
    pub fn adreno_ringbuffer_set_pagetable(device: *mut kgsl_device, rb: *mut adreno_ringbuffer, pt: *mut kgsl_pagetable);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_scheduler_fault"]
    pub fn adreno_scheduler_fault(adreno_dev: *mut adreno_device, fault: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_scheduler_queue"]
    pub fn adreno_scheduler_queue(adreno_dev: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_set_dispatch_ops"]
    pub fn adreno_set_dispatch_ops(adreno_dev: *mut adreno_device, ops: *const adreno_dispatch_ops);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_set_gpu_fault"]
    pub fn adreno_set_gpu_fault(adreno_dev: *mut adreno_device, state: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_set_preempt_state"]
    pub fn adreno_set_preempt_state(adreno_dev: *mut adreno_device, state: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_setproperty_compat"]
    pub fn adreno_setproperty_compat(dev_priv: *mut kgsl_device_private, r#type: u32, value: *mut core::ffi::c_void, sizebytes: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_support_64bit"]
    pub fn adreno_support_64bit(adreno_dev: *mut adreno_device) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_wait_for_halt_ack"]
    pub fn adreno_wait_for_halt_ack(device: *mut kgsl_device, ack_reg: i32, mask: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_write_gmureg"]
    pub fn adreno_write_gmureg(adreno_dev: *mut adreno_device, offset_name: u32, val: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_adreno_writereg"]
    pub fn adreno_writereg(adreno_dev: *mut adreno_device, offset_name: u32, val: u32);
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_arch_local_irq_restore"]
    pub fn arch_local_irq_restore(flags: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_arch_local_irq_save"]
    pub fn arch_local_irq_save() -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_arch_static_branch"]
    pub fn arch_static_branch(key: *mut static_key, branch: bool) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_arch_static_branch_jump"]
    pub fn arch_static_branch_jump(key: *mut static_key, branch: bool) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_bitmap_empty"]
    pub fn bitmap_empty(src: *const u64, nbits: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_bitmap_find_next_zero_area"]
    pub fn bitmap_find_next_zero_area(map: *mut u64, size: u64, start: u64, nr: u32, align_mask: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_bitmap_set"]
    pub fn bitmap_set(map: *mut u64, start: u32, nbits: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_bitmap_zero"]
    pub fn bitmap_zero(dst: *mut u64, nbits: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_change_bit"]
    pub fn change_bit(nr: i64, addr: *mut u64);
    pub fn check_move_unevictable_folios(fbatch: *mut folio_batch);
    pub fn cleanup_srcu_struct(ssp: *mut srcu_struct);
    #[link_name = "__kabi_wrap_msm_kgsl_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_kgsl_clear_highpage"]
    pub fn clear_highpage(page: *mut page);
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_bind_all(parent: *mut device, data: *mut core::ffi::c_void) -> i32;
    pub fn component_del(arg0: *mut device, arg1: *const component_ops);
    pub fn component_master_add_with_match(arg0: *mut device, arg1: *const component_master_ops, arg2: *mut component_match) -> i32;
    pub fn component_master_del(arg0: *mut device, arg1: *const component_master_ops);
    pub fn component_match_add_release(parent: *mut device, matchptr: *mut *mut component_match, release: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, compare_data: *mut core::ffi::c_void);
    pub fn component_unbind_all(parent: *mut device, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_kgsl_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_counter_delta"]
    pub fn counter_delta(device: *mut kgsl_device, reg: u32, counter: *mut u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cp_gpuaddr"]
    pub fn cp_gpuaddr(adreno_dev: *mut adreno_device, cmds: *mut u32, gpuaddr: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cp_identifier"]
    pub fn cp_identifier(adreno_dev: *mut adreno_device, cmds: *mut u32, id: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cp_mem_packet"]
    pub fn cp_mem_packet(adreno_dev: *mut adreno_device, opcode: i32, size: u32, num_mem: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cp_packet"]
    pub fn cp_packet(adreno_dev: *mut adreno_device, opcode: i32, size: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cp_protected_mode"]
    pub fn cp_protected_mode(adreno_dev: *mut adreno_device, cmds: *mut u32, on: i32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cp_type4_packet"]
    pub fn cp_type4_packet(opcode: u32, cnt: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cp_type7_packet"]
    pub fn cp_type7_packet(opcode: u32, cnt: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_cpu_relax"]
    pub fn cpu_relax();
    pub fn current_is_kswapd() -> bool;
    pub fn devfreq_add_device(dev: *mut device, profile: *mut devfreq_dev_profile, governor_name: *const u8, data: *mut core::ffi::c_void) -> *mut devfreq;
    #[link_name = "__kabi_wrap_msm_kgsl_devfreq_gpubw_exit"]
    pub fn devfreq_gpubw_exit();
    #[link_name = "__kabi_wrap_msm_kgsl_devfreq_gpubw_init"]
    pub fn devfreq_gpubw_init() -> i32;
    pub fn devfreq_remove_device(devfreq: *mut devfreq) -> i32;
    pub fn devfreq_resume_device(devfreq: *mut devfreq) -> i32;
    pub fn devfreq_suspend_device(devfreq: *mut devfreq) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_div_s64"]
    pub fn div_s64(dividend: i64, divisor: i32) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_fatal_signal_pending"]
    pub fn fatal_signal_pending(p: *mut task_struct) -> i32;
    pub fn fd_install(fd: u32, file: *mut file);
    #[link_name = "__kabi_wrap_msm_kgsl_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_msm_kgsl_find_first_bit"]
    pub fn find_first_bit(addr: *const u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_fls"]
    pub fn fls(x: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_folio_batch_add"]
    pub fn folio_batch_add(fbatch: *mut folio_batch, folio: *mut folio) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_folio_batch_count"]
    pub fn folio_batch_count(fbatch: *const folio_batch) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_folio_batch_init"]
    pub fn folio_batch_init(fbatch: *mut folio_batch);
    pub fn fput(arg0: *mut file);
    #[link_name = "__kabi_wrap_msm_kgsl_gen7_coresight_init"]
    pub fn gen7_coresight_init(device: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_gen8_coresight_init"]
    pub fn gen8_coresight_init(device: *mut adreno_device);
    #[link_name = "__kabi_wrap_msm_kgsl_gen8_get_num_slices"]
    pub fn gen8_get_num_slices(adreno_dev: *mut adreno_device) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_generic___clear_bit"]
    pub fn generic___clear_bit(nr: u64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_kgsl_generic___test_and_set_bit"]
    pub fn generic___test_and_set_bit(nr: u64, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_msm_kgsl_get_file"]
    pub fn get_file(f: *mut file) -> *mut file;
    #[link_name = "__kabi_wrap_msm_kgsl_get_order"]
    pub fn get_order(size: u64) -> i32;
    pub fn get_random_u32() -> u32;
    pub fn get_task_pid(task: *mut task_struct, r#type: u32) -> *mut pid;
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    pub fn getboottime64(ts: *mut timespec64);
    #[link_name = "__kabi_wrap_msm_kgsl_hfi_get_gmu_sz_alignment"]
    pub fn hfi_get_gmu_sz_alignment(align: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_hfi_get_gmu_va_alignment"]
    pub fn hfi_get_gmu_va_alignment(align: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_hfi_get_mem_alloc_desc"]
    pub fn hfi_get_mem_alloc_desc(rcvd: *mut core::ffi::c_void, out: *mut hfi_mem_alloc_desc);
    #[link_name = "__kabi_wrap_msm_kgsl_hfi_get_minidump_string"]
    pub fn hfi_get_minidump_string(mem_kind: u32, hfi_minidump_str: *mut u8, size: u64, rb_id: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_hfi_update_read_idx"]
    pub fn hfi_update_read_idx(hdr: *mut hfi_queue_header, index: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_hfi_update_write_idx"]
    pub fn hfi_update_write_idx(write_idx: *mut u32, index: u32);
    pub fn idr_alloc(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_destroy(arg0: *mut idr);
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    pub fn idr_for_each(arg0: *const idr, r#fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void) -> i32;
    pub fn idr_get_next(arg0: *mut idr, nextid: *mut i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_idr_init"]
    pub fn idr_init(idr: *mut idr);
    pub fn idr_preload(gfp_mask: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_idr_preload_end"]
    pub fn idr_preload_end();
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    pub fn idr_replace(arg0: *mut idr, arg1: *mut core::ffi::c_void, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_iminor"]
    pub fn iminor(inode: *const inode) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_init_llist_head"]
    pub fn init_llist_head(list: *mut llist_head);
    #[link_name = "__kabi_wrap_msm_kgsl_init_utsname"]
    pub fn init_utsname() -> *mut new_utsname;
    pub fn input_close_device(arg0: *mut input_handle);
    pub fn input_open_device(arg0: *mut input_handle) -> i32;
    pub fn input_register_handle(arg0: *mut input_handle) -> i32;
    pub fn input_register_handler(arg0: *mut input_handler) -> i32;
    pub fn input_unregister_handle(arg0: *mut input_handle);
    pub fn input_unregister_handler(arg0: *mut input_handler);
    pub fn interval_tree_insert(node: *mut interval_tree_node, root: *mut rb_root_cached);
    pub fn interval_tree_iter_first(root: *mut rb_root_cached, start: u64, last: u64) -> *mut interval_tree_node;
    pub fn interval_tree_iter_next(node: *mut interval_tree_node, start: u64, last: u64) -> *mut interval_tree_node;
    pub fn interval_tree_remove(node: *mut interval_tree_node, root: *mut rb_root_cached);
    pub fn iommu_attach_device(domain: *mut iommu_domain, dev: *mut device) -> i32;
    pub fn iommu_detach_device(domain: *mut iommu_domain, dev: *mut device);
    pub fn iommu_domain_free(domain: *mut iommu_domain);
    #[link_name = "__kabi_wrap_msm_kgsl_iommu_flush_iotlb_all"]
    pub fn iommu_flush_iotlb_all(domain: *mut iommu_domain);
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_map_sg(domain: *mut iommu_domain, iova: u64, sg: *mut scatterlist, nents: u32, prot: i32, gfp: u32) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_iommu_paging_domain_alloc"]
    pub fn iommu_paging_domain_alloc(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_set_fault_handler(domain: *mut iommu_domain, handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>, token: *mut core::ffi::c_void);
    pub fn iommu_set_pgtable_quirks(domain: *mut iommu_domain, quirks: u64) -> i32;
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_is_power_of_2"]
    pub fn is_power_of_2(n: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_addr_range_overlap"]
    pub fn kgsl_addr_range_overlap(gpuaddr1: u64, size1: u64, gpuaddr2: u64, size2: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_cachemode_is_cached"]
    pub fn kgsl_cachemode_is_cached(flags: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_check_context_state"]
    pub fn kgsl_check_context_state(context: *mut kgsl_context) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_compat_ioctl"]
    pub fn kgsl_compat_ioctl(filep: *mut file, cmd: u32, arg: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_detached"]
    pub fn kgsl_context_detached(context: *mut kgsl_context) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_get"]
    pub fn kgsl_context_get(device: *mut kgsl_device, id: u32) -> *mut kgsl_context;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_get_owner"]
    pub fn kgsl_context_get_owner(dev_priv: *mut kgsl_device_private, id: u32) -> *mut kgsl_context;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_invalid"]
    pub fn kgsl_context_invalid(context: *mut kgsl_context) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_is_bad"]
    pub fn kgsl_context_is_bad(context: *mut kgsl_context) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_is_lpac"]
    pub fn kgsl_context_is_lpac(context: *mut kgsl_context) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_put"]
    pub fn kgsl_context_put(context: *mut kgsl_context);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_context_put_deferred"]
    pub fn kgsl_context_put_deferred(context: *mut kgsl_context);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_drawobj_event_pending"]
    pub fn kgsl_drawobj_event_pending(syncobj: *mut kgsl_drawobj_sync, bit: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_drawobj_events_pending"]
    pub fn kgsl_drawobj_events_pending(syncobj: *mut kgsl_drawobj_sync) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_drawobj_put"]
    pub fn kgsl_drawobj_put(drawobj: *mut kgsl_drawobj);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_exit_page_pools"]
    pub fn kgsl_exit_page_pools();
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_get_page_size"]
    pub fn kgsl_get_page_size(size: u64, align: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_gpuaddr_in_memdesc"]
    pub fn kgsl_gpuaddr_in_memdesc(memdesc: *const kgsl_memdesc, gpuaddr: u64, size: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_gpuaddr_to_vaddr"]
    pub fn kgsl_gpuaddr_to_vaddr(memdesc: *mut kgsl_memdesc, gpuaddr: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mem_entry_get"]
    pub fn kgsl_mem_entry_get(entry: *mut kgsl_mem_entry) -> *mut kgsl_mem_entry;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mem_entry_put"]
    pub fn kgsl_mem_entry_put(entry: *mut kgsl_mem_entry);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mem_entry_put_deferred"]
    pub fn kgsl_mem_entry_put_deferred(entry: *mut kgsl_mem_entry);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_footprint"]
    pub fn kgsl_memdesc_footprint(memdesc: *const kgsl_memdesc) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_get_align"]
    pub fn kgsl_memdesc_get_align(memdesc: *const kgsl_memdesc) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_get_cachemode"]
    pub fn kgsl_memdesc_get_cachemode(memdesc: *const kgsl_memdesc) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_get_memtype"]
    pub fn kgsl_memdesc_get_memtype(memdesc: *const kgsl_memdesc) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_is_global"]
    pub fn kgsl_memdesc_is_global(memdesc: *const kgsl_memdesc) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_is_reclaimed"]
    pub fn kgsl_memdesc_is_reclaimed(memdesc: *const kgsl_memdesc) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_is_secured"]
    pub fn kgsl_memdesc_is_secured(memdesc: *const kgsl_memdesc) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_map"]
    pub fn kgsl_memdesc_map(memdesc: *mut kgsl_memdesc) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_set_align"]
    pub fn kgsl_memdesc_set_align(memdesc: *mut kgsl_memdesc, align: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_unmap"]
    pub fn kgsl_memdesc_unmap(memdesc: *mut kgsl_memdesc);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_use_cpu_map"]
    pub fn kgsl_memdesc_use_cpu_map(memdesc: *const kgsl_memdesc) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_memdesc_usermem_type"]
    pub fn kgsl_memdesc_usermem_type(memdesc: *const kgsl_memdesc) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_clear_fsr"]
    pub fn kgsl_mmu_clear_fsr(mmu: *mut kgsl_mmu);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_ctx_terminated_on_fault"]
    pub fn kgsl_mmu_ctx_terminated_on_fault(mmu: *mut kgsl_mmu) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_disable_clk"]
    pub fn kgsl_mmu_disable_clk(mmu: *mut kgsl_mmu);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_enable_clk"]
    pub fn kgsl_mmu_enable_clk(mmu: *mut kgsl_mmu);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_get_current_ttbr0"]
    pub fn kgsl_mmu_get_current_ttbr0(mmu: *mut kgsl_mmu, context: *mut kgsl_context) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_get_gpuaddr"]
    pub fn kgsl_mmu_get_gpuaddr(pagetable: *mut kgsl_pagetable, memdesc: *mut kgsl_memdesc) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_getpagetable"]
    pub fn kgsl_mmu_getpagetable(mmu: *mut kgsl_mmu, name: u64) -> *mut kgsl_pagetable;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_has_feature"]
    pub fn kgsl_mmu_has_feature(device: *mut kgsl_device, feature: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_is_perprocess"]
    pub fn kgsl_mmu_is_perprocess(mmu: *mut kgsl_mmu) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_is_secured"]
    pub fn kgsl_mmu_is_secured(mmu: *mut kgsl_mmu) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_pagefault_resume"]
    pub fn kgsl_mmu_pagefault_resume(mmu: *mut kgsl_mmu, terminate: bool);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_pagetable_get_ttbr0"]
    pub fn kgsl_mmu_pagetable_get_ttbr0(pagetable: *mut kgsl_pagetable) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_put_gpuaddr"]
    pub fn kgsl_mmu_put_gpuaddr(pagetable: *mut kgsl_pagetable, memdesc: *mut kgsl_memdesc);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_send_tlb_hint"]
    pub fn kgsl_mmu_send_tlb_hint(mmu: *mut kgsl_mmu, hint: bool);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_set_feature"]
    pub fn kgsl_mmu_set_feature(device: *mut kgsl_device, feature: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_set_pagefault_policy"]
    pub fn kgsl_mmu_set_pagefault_policy(mmu: *mut kgsl_mmu, pf_policy: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_mmu_sysfs_init"]
    pub fn kgsl_mmu_sysfs_init(mmu: *mut kgsl_mmu);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_pool_page_count_get"]
    pub fn kgsl_pool_page_count_get(data: *mut core::ffi::c_void, val: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_pool_reserved_get"]
    pub fn kgsl_pool_reserved_get(data: *mut core::ffi::c_void, val: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_pool_size_total"]
    pub fn kgsl_pool_size_total() -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_probe_page_pools"]
    pub fn kgsl_probe_page_pools();
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_process_private_get"]
    pub fn kgsl_process_private_get(process: *mut kgsl_process_private) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_pwrctrl_active_freq"]
    pub fn kgsl_pwrctrl_active_freq(pwr: *mut kgsl_pwrctrl) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_regread"]
    pub fn kgsl_regread(device: *mut kgsl_device, offsetwords: u32, value: *mut u32);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_regread64"]
    pub fn kgsl_regread64(device: *mut kgsl_device, offsetwords_lo: u32, offsetwords_hi: u32, value: *mut u64);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_regrmw"]
    pub fn kgsl_regrmw(device: *mut kgsl_device, offsetwords: u32, mask: u32, bits: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_regwrite"]
    pub fn kgsl_regwrite(device: *mut kgsl_device, offsetwords: u32, value: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_schedule_work"]
    pub fn kgsl_schedule_work(work: *mut work_struct);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_sharedmem_put_bind_op"]
    pub fn kgsl_sharedmem_put_bind_op(op: *mut kgsl_sharedmem_bind_op);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_sharedmem_put_gpuaddr"]
    pub fn kgsl_sharedmem_put_gpuaddr(memdesc: *mut kgsl_memdesc);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_start_idle_timer"]
    pub fn kgsl_start_idle_timer(device: *mut kgsl_device);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_state_is_awake"]
    pub fn kgsl_state_is_awake(device: *mut kgsl_device) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_timeline_put"]
    pub fn kgsl_timeline_put(timeline: *mut kgsl_timeline);
    #[link_name = "__kabi_wrap_msm_kgsl_kgsl_trace_gpu_mem_total"]
    pub fn kgsl_trace_gpu_mem_total(device: *mut kgsl_device, delta: i64);
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_init_and_add(kobj: *mut kobject, ktype: *const kobj_type, parent: *mut kobject, fmt: *const u8, ...) -> i32;
    pub fn kobject_put(kobj: *mut kobject);
    pub fn kobject_uevent(kobj: *mut kobject, action: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kref_get"]
    pub fn kref_get(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_kgsl_kref_get_unless_zero"]
    pub fn kref_get_unless_zero(kref: *mut kref) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_kgsl_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    pub fn kstrdup_quotable_cmdline(task: *mut task_struct, gfp: u32) -> *mut u8;
    pub fn kstrtobool(s: *const u8, res: *mut bool) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_create_worker_on_node(flags: u32, node: i32, namefmt: *mut u8, ...) -> *mut kthread_worker;
    pub fn kthread_destroy_worker(worker: *mut kthread_worker);
    pub fn kthread_flush_worker(worker: *mut kthread_worker);
    pub fn kthread_queue_work(worker: *mut kthread_worker, work: *mut kthread_work) -> bool;
    pub fn kthread_should_stop() -> bool;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_kgsl_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_kgsl_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_kgsl_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_kgsl_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_list_move"]
    pub fn list_move(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_kgsl_list_move_tail"]
    pub fn list_move_tail(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_kgsl_list_replace_init"]
    pub fn list_replace_init(old: *mut list_head, new: *mut list_head);
    #[link_name = "__kabi_wrap_msm_kgsl_llist_add"]
    pub fn llist_add(new: *mut llist_node, head: *mut llist_head) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_llist_del_all"]
    pub fn llist_del_all(head: *mut llist_head) -> *mut llist_node;
    pub fn llist_reverse_order(head: *mut llist_node) -> *mut llist_node;
    #[link_name = "__kabi_wrap_msm_kgsl_local_clock"]
    pub fn local_clock() -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_mapping_clear_unevictable"]
    pub fn mapping_clear_unevictable(mapping: *mut address_space);
    #[link_name = "__kabi_wrap_msm_kgsl_mapping_set_unevictable"]
    pub fn mapping_set_unevictable(mapping: *mut address_space);
    #[link_name = "__kabi_wrap_msm_kgsl_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_dma_buf_copy_vmperm(dmabuf: *mut dma_buf, vmids: *mut *mut i32, perms: *mut *mut i32, nr_acl_entries: *mut i32) -> i32;
    pub fn mem_buf_dma_buf_exclusive_owner(dmabuf: *mut dma_buf) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_mmap_read_lock"]
    pub fn mmap_read_lock(mm: *mut mm_struct);
    #[link_name = "__kabi_wrap_msm_kgsl_mmap_read_unlock"]
    pub fn mmap_read_unlock(mm: *mut mm_struct);
    #[link_name = "__kabi_wrap_msm_kgsl_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_msm_adreno_tz_exit"]
    pub fn msm_adreno_tz_exit();
    #[link_name = "__kabi_wrap_msm_kgsl_msm_adreno_tz_init"]
    pub fn msm_adreno_tz_init() -> i32;
    pub fn noop_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    pub fn nvmem_cell_get(dev: *mut device, id: *const u8) -> *mut nvmem_cell;
    pub fn nvmem_cell_put(cell: *mut nvmem_cell);
    pub fn nvmem_cell_read(cell: *mut nvmem_cell, len: *mut u64) -> *mut core::ffi::c_void;
    pub fn nvmem_cell_read_u32(dev: *mut device, cell_id: *const u8, val: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_pd_to_genpd"]
    pub fn pd_to_genpd(pd: *mut dev_pm_domain) -> *mut generic_pm_domain;
    #[link_name = "__kabi_wrap_msm_kgsl_pid_nr"]
    pub fn pid_nr(pid: *mut pid) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_pm4_calc_odd_parity_bit"]
    pub fn pm4_calc_odd_parity_bit(val: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn preempt_schedule();
    pub fn put_pid(pid: *mut pid);
    pub fn put_unused_fd(fd: u32);
    pub fn qcom_alloc_io_pgtable_ops(fmt: u32, pgtbl_info: *mut qcom_io_pgtable_info, cookie: *mut core::ffi::c_void) -> *mut io_pgtable_ops;
    pub fn qcom_arm_lpae_map_sg(ops: *mut io_pgtable_ops, iova: u64, sg: *mut scatterlist, nents: u32, prot: i32, gfp: u32, mapped: *mut u64) -> i32;
    pub fn qcom_arm_lpae_unmap_pages(ops: *mut io_pgtable_ops, iova: u64, pgsize: u64, pgcount: u64, gather: *mut iommu_iotlb_gather) -> u64;
    pub fn qcom_clk_dump(clk: *mut clk, regulator: *mut regulator, calltrace: bool);
    pub fn qcom_free_io_pgtable_ops(ops: *mut io_pgtable_ops);
    pub fn qcom_iommu_get_asid_nr(domain: *mut iommu_domain) -> i32;
    pub fn qcom_iommu_get_context_bank_nr(domain: *mut iommu_domain) -> i32;
    pub fn qcom_iommu_set_fault_model(domain: *mut iommu_domain, fault_model: i32) -> i32;
    pub fn qcom_iommu_set_secure_vmid(domain: *mut iommu_domain, vmid: i32) -> i32;
    pub fn qcom_scm_kgsl_dcvs_tuning(mingap: u32, penalty: u32, numbusy: u32) -> i32;
    pub fn qcom_scm_kgsl_init_regs(gpu_req: u32) -> i32;
    pub fn qcom_scm_kgsl_set_smmu_aperture(num_context_bank: u32) -> i32;
    pub fn qcom_scm_kgsl_set_smmu_lpac_aperture(num_context_bank: u32) -> i32;
    pub fn qcom_scm_pas_auth_and_reset(peripheral: u32) -> i32;
    pub fn qcom_scm_pas_shutdown_retry(peripheral: u32) -> i32;
    pub fn qcom_scm_set_remote_state(state: u32, id: u32) -> i32;
    pub fn qcom_skip_tlb_management(dev: *mut device, skip: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_ratelimit_default_init"]
    pub fn ratelimit_default_init(rs: *mut ratelimit_state);
    pub fn rb_erase(arg0: *mut rb_node, arg1: *mut rb_root);
    #[link_name = "__kabi_wrap_msm_kgsl_rb_first"]
    pub fn rb_first(root: *const rb_root) -> *mut rb_node;
    pub fn rb_insert_color(arg0: *mut rb_node, arg1: *mut rb_root);
    #[link_name = "__kabi_wrap_msm_kgsl_rb_last"]
    pub fn rb_last(root: *const rb_root) -> *mut rb_node;
    #[link_name = "__kabi_wrap_msm_kgsl_rb_link_node"]
    pub fn rb_link_node(node: *mut rb_node, parent: *mut rb_node, rb_link: *mut *mut rb_node);
    pub fn rb_next(arg0: *const rb_node) -> *mut rb_node;
    pub fn rb_prev(arg0: *const rb_node) -> *mut rb_node;
    pub fn register_pm_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_register_trace_android_rvh_shmem_get_folio"]
    pub fn register_trace_android_rvh_shmem_get_folio(probe: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut shmem_inode_info, *mut *mut folio, i32)>, data: *mut core::ffi::c_void) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn reset_control_reset(rstc: *mut reset_control) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn rproc_get_by_phandle(phandle: u32) -> *mut rproc;
    pub fn rproc_set_state(rproc: *mut rproc, state: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_rt_task"]
    pub fn rt_task(p: *mut task_struct) -> bool;
    pub fn sched_set_fifo(p: *mut task_struct);
    pub fn sched_set_normal(p: *mut task_struct, nice: i32);
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_kgsl_set_dma_ops"]
    pub fn set_dma_ops(dev: *mut device, dma_ops: *const dma_map_ops);
    pub fn set_user_nice(p: *mut task_struct, nice: i64);
    pub fn sg_alloc_table(arg0: *mut sg_table, arg1: u32, arg2: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_sg_alloc_table_from_pages"]
    pub fn sg_alloc_table_from_pages(sgt: *mut sg_table, pages: *mut *mut page, n_pages: u32, offset: u32, size: u64, gfp_mask: u32) -> i32;
    pub fn sg_free_table(arg0: *mut sg_table);
    pub fn sg_init_table(arg0: *mut scatterlist, arg1: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_sg_next"]
    pub fn sg_next(sg: *mut scatterlist) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_msm_kgsl_sg_page"]
    pub fn sg_page(sg: *mut scatterlist) -> *mut page;
    #[link_name = "__kabi_wrap_msm_kgsl_sg_page_iter_page"]
    pub fn sg_page_iter_page(piter: *mut sg_page_iter) -> *mut page;
    #[link_name = "__kabi_wrap_msm_kgsl_sg_phys"]
    pub fn sg_phys(sg: *mut scatterlist) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_sg_set_page"]
    pub fn sg_set_page(sg: *mut scatterlist, page: *mut page, len: u32, offset: u32);
    pub fn shmem_file_setup(name: *const u8, size: i64, flags: vma_flags_t) -> *mut file;
    pub fn shmem_read_folio_gfp(mapping: *mut address_space, index: u64, gfp: u32) -> *mut folio;
    pub fn shmem_read_mapping_page_gfp(mapping: *mut address_space, index: u64, gfp_mask: u32) -> *mut page;
    pub fn shrinker_alloc(flags: u32, fmt: *const u8, ...) -> *mut shrinker;
    pub fn shrinker_free(shrinker: *mut shrinker);
    pub fn shrinker_register(shrinker: *mut shrinker);
    #[link_name = "__kabi_wrap_msm_kgsl_signal_pending"]
    pub fn signal_pending(p: *mut task_struct) -> i32;
    pub fn simple_attr_open(inode: *mut inode, file: *mut file, get: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u64) -> i32>, set: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>, fmt: *const u8) -> i32;
    pub fn simple_attr_release(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_size_add"]
    pub fn size_add(addend1: u64, addend2: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_size_mul"]
    pub fn size_mul(factor1: u64, factor2: u64) -> u64;
    pub fn sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    pub fn srcu_init_notifier_head(nh: *mut srcu_notifier_head);
    pub fn srcu_notifier_call_chain(nh: *mut srcu_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn srcu_notifier_chain_register(nh: *mut srcu_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn srcu_notifier_chain_unregister(nh: *mut srcu_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn sync_file_create(fence: *mut dma_fence) -> *mut sync_file;
    pub fn sync_file_get_fence(fd: i32) -> *mut dma_fence;
    pub fn synx_create(session: *mut synx_session, params: *mut synx_create_params) -> i32;
    pub fn synx_import(session: *mut synx_session, params: *mut synx_import_params) -> i32;
    pub fn synx_initialize(params: *mut synx_initialization_params) -> *mut synx_session;
    pub fn synx_release(session: *mut synx_session, h_synx: u32) -> i32;
    pub fn synx_signal(session: *mut synx_session, h_synx: u32, status: u32) -> i32;
    pub fn synx_uninitialize(session: *mut synx_session) -> i32;
    pub fn sysstats_register_kgsl_stats_cb(cb: Option<unsafe extern "C" fn(i32) -> u64>);
    pub fn sysstats_unregister_kgsl_stats_cb();
    #[link_name = "__kabi_wrap_msm_kgsl_task_nice"]
    pub fn task_nice(p: *const task_struct) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_task_pid_nr"]
    pub fn task_pid_nr(tsk: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_test_and_clear_bit"]
    pub fn test_and_clear_bit(nr: i64, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_test_and_set_bit"]
    pub fn test_and_set_bit(nr: i64, addr: *mut u64) -> bool;
    pub fn thermal_cooling_device_unregister(arg0: *mut thermal_cooling_device);
    pub fn thermal_of_cooling_device_register(np: *mut device_node, cdev_id: u32, r#type: *const u8, data: *mut core::ffi::c_void, ops: *const thermal_cooling_device_ops) -> *mut thermal_cooling_device;
    pub fn thermal_zone_get_temp(tz: *mut thermal_zone_device, temp: *mut i32) -> i32;
    pub fn thermal_zone_get_zone_by_name(name: *const u8) -> *mut thermal_zone_device;
    #[link_name = "__kabi_wrap_msm_kgsl_timestamp_cmp"]
    pub fn timestamp_cmp(a: u32, b: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_to_a5xx_core"]
    pub fn to_a5xx_core(adreno_dev: *mut adreno_device) -> *const adreno_a5xx_core;
    #[link_name = "__kabi_wrap_msm_kgsl_to_a6xx_core"]
    pub fn to_a6xx_core(adreno_dev: *mut adreno_device) -> *const adreno_a6xx_core;
    #[link_name = "__kabi_wrap_msm_kgsl_to_a6xx_gpudev"]
    pub fn to_a6xx_gpudev(gpudev: *const adreno_gpudev) -> *const a6xx_gpudev;
    #[link_name = "__kabi_wrap_msm_kgsl_to_dma_fence_array"]
    pub fn to_dma_fence_array(fence: *mut dma_fence) -> *mut dma_fence_array;
    #[link_name = "__kabi_wrap_msm_kgsl_to_gen7_core"]
    pub fn to_gen7_core(adreno_dev: *mut adreno_device) -> *const adreno_gen7_core;
    #[link_name = "__kabi_wrap_msm_kgsl_to_gen7_gpudev"]
    pub fn to_gen7_gpudev(gpudev: *const adreno_gpudev) -> *const gen7_gpudev;
    #[link_name = "__kabi_wrap_msm_kgsl_to_gen8_core"]
    pub fn to_gen8_core(adreno_dev: *mut adreno_device) -> *const adreno_gen8_core;
    #[link_name = "__kabi_wrap_msm_kgsl_to_gen8_gpudev"]
    pub fn to_gen8_gpudev(gpudev: *const adreno_gpudev) -> *const gen8_gpudev;
    pub fn trace_array_put(tr: *mut trace_array);
    #[link_name = "__kabi_wrap_msm_kgsl_u32_encode_bits"]
    pub fn u32_encode_bits(v: u32, field: u32) -> u32;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn update_devfreq(devfreq: *mut devfreq) -> i32;
    pub fn vmap(pages: *mut *mut page, count: u32, flags: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    pub fn vsnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn vunmap(addr: *const core::ffi::c_void);
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: power_clk (30 symbols) ---
    #[link_name = "__kabi_wrap_msm_kgsl_clk_bulk_disable_unprepare"]
    pub fn clk_bulk_disable_unprepare(num_clks: i32, clks: *const clk_bulk_data);
    #[link_name = "__kabi_wrap_msm_kgsl_clk_bulk_prepare_enable"]
    pub fn clk_bulk_prepare_enable(num_clks: i32, clks: *const clk_bulk_data) -> i32;
    pub fn clk_disable(clk: *mut clk);
    #[link_name = "__kabi_wrap_msm_kgsl_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn clk_get_rate(clk: *mut clk) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_round_rate(clk: *mut clk, rate: u64) -> i64;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn clk_unprepare(clk: *mut clk);
    pub fn devm_clk_bulk_get_all(dev: *mut device, clks: *mut *mut clk_bulk_data) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn devm_regulator_register_notifier(regulator: *mut regulator, nb: *mut notifier_block) -> i32;
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    pub fn icc_set_tag(path: *mut icc_path, tag: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_pm_runtime_disable"]
    pub fn pm_runtime_disable(dev: *mut device);
    pub fn pm_runtime_enable(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_kgsl_pm_runtime_enabled"]
    pub fn pm_runtime_enabled(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_pm_runtime_put"]
    pub fn pm_runtime_put(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_kgsl_pm_runtime_put_sync"]
    pub fn pm_runtime_put_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_pm_runtime_resume_and_get"]
    pub fn pm_runtime_resume_and_get(dev: *mut device) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_is_enabled(regulator: *mut regulator) -> i32;
    pub fn regulator_set_mode(regulator: *mut regulator, mode: u32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (32 symbols) ---
    pub fn cmd_db_read_addr(resource_id: *const u8) -> u32;
    pub fn cmd_db_read_aux_data(resource_id: *const u8, len: *mut u64) -> *const core::ffi::c_void;
    pub fn hyp_assign_table(table: *mut sg_table, source_vm_list: *mut u32, source_nelems: i32, dest_vmids: *mut i32, dest_perms: *mut i32, dest_nelems: i32) -> i32;
    pub fn llcc_get_slice_id(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_activate(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_getd(uid: u32) -> *mut llcc_slice_desc;
    pub fn llcc_slice_putd(desc: *mut llcc_slice_desc);
    pub fn mbox_free_channel(chan: *mut mbox_chan);
    pub fn mbox_request_channel(cl: *mut mbox_client, index: i32) -> *mut mbox_chan;
    pub fn mbox_send_message(chan: *mut mbox_chan, mssg: *mut core::ffi::c_void) -> i32;
    pub fn msm_minidump_add_region(entry: *const md_region) -> i32;
    pub fn msm_minidump_enabled() -> bool;
    pub fn msm_minidump_remove_region(entry: *const md_region) -> i32;
    pub fn msm_perf_events_update(update_typ: u32, evt_typ: u32, pid: i32, ctx_id: u32, timestamp: u32, end_of_frame: bool);
    pub fn qcom_dcvs_hw_minmax_get(hw_type: u32, min: *mut u32, max: *mut u32) -> i32;
    pub fn qcom_dcvs_register_voter(name: *const u8, hw_type: u32, path_type: u32) -> i32;
    pub fn qcom_dcvs_unregister_voter(name: *const u8, hw_type: u32, path_type: u32) -> i32;
    pub fn qcom_dcvs_update_votes(name: *const u8, votes: *mut dcvs_freq, update_mask: u32, path: u32) -> i32;
    pub fn qcom_mdt_get_size(fw: *const firmware) -> i64;
    pub fn qcom_mdt_load(dev: *mut device, fw: *const firmware, fw_name: *const u8, pas_id: i32, mem_region: *mut core::ffi::c_void, mem_phys: u64, mem_size: u64, reloc_base: *mut u64) -> i32;
    pub fn qcom_va_md_add_region(entry: *mut va_md_entry) -> i32;
    pub fn qcom_va_md_enabled() -> bool;
    pub fn qcom_va_md_register(name: *const u8, nb: *mut notifier_block) -> i32;
    pub fn qcom_va_md_unregister(name: *const u8, nb: *mut notifier_block) -> i32;
    pub fn qmp_get(dev: *mut device) -> *mut qmp;
    pub fn qmp_put(qmp: *mut qmp);
    pub fn qmp_send(qmp: *mut qmp, fmt: *const u8, ...) -> i32;
    pub fn socinfo_get_feature_code() -> i32;
    pub fn socinfo_get_partinfo_chip_id(part_id: u32) -> u32;
    pub fn socinfo_get_partinfo_part_name(part_id: u32) -> *mut u8;
    pub fn socinfo_get_partinfo_vulkan_id(part_id: u32) -> u32;
    pub fn socinfo_get_pcode() -> i32;
    // --- subsystem: string (5 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (49 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_kgsl___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic64_add"]
    pub fn atomic64_add(i: i64, v: *mut atomic64_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic64_add_return"]
    pub fn atomic64_add_return(i: i64, v: *mut atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic64_inc"]
    pub fn atomic64_inc(v: *mut atomic64_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic64_read"]
    pub fn atomic64_read(v: *const atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic64_set"]
    pub fn atomic64_set(v: *mut atomic64_t, i: i64);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic64_sub"]
    pub fn atomic64_sub(i: i64, v: *mut atomic64_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_add"]
    pub fn atomic_add(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_and"]
    pub fn atomic_and(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_dec_and_test"]
    pub fn atomic_dec_and_test(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_dec_return"]
    pub fn atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_long_read"]
    pub fn atomic_long_read(v: *const atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_long_set"]
    pub fn atomic_long_set(v: *mut atomic64_t, i: i64);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_long_sub"]
    pub fn atomic_long_sub(i: i64, v: *mut atomic64_t);
    pub fn atomic_notifier_chain_register(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn atomic_notifier_chain_unregister(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_or"]
    pub fn atomic_or(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_atomic_sub"]
    pub fn atomic_sub(i: i32, v: *mut atomic_t);
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn completion_done(x: *mut completion) -> bool;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_kgsl_spin_lock_irq"]
    pub fn spin_lock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_kgsl_spin_trylock_bh"]
    pub fn spin_trylock_bh(lock: *mut spinlock) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_kgsl_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_kgsl_spin_unlock_irq"]
    pub fn spin_unlock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_kgsl_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (23 symbols) ---
    pub fn jiffies_to_usecs(j: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_add_ms"]
    pub fn ktime_add_ms(kt: i64, msec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_add_us"]
    pub fn ktime_add_us(kt: i64, usec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_compare"]
    pub fn ktime_compare(cmp1: i64, cmp2: i64) -> i32;
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_get_ns"]
    pub fn ktime_get_ns() -> u64;
    pub fn ktime_get_raw() -> i64;
    pub fn ktime_get_real_seconds() -> i64;
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_ms_delta"]
    pub fn ktime_ms_delta(later: i64, earlier: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_set"]
    pub fn ktime_set(secs: i64, nsecs: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_sub_ms"]
    pub fn ktime_sub_ms(kt: i64, msec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_to_ms"]
    pub fn ktime_to_ms(kt: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_to_ns"]
    pub fn ktime_to_ns(kt: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_kgsl_ktime_us_delta"]
    pub fn ktime_us_delta(later: i64, earlier: i64) -> i64;
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_ndelay"]
    pub fn ndelay(nsec: u64);
    pub fn timer_delete(timer: *mut timer_list) -> i32;
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_kgsl_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (3 symbols) ---
    #[link_name = "__kabi_wrap_msm_kgsl_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_kgsl_copy_struct_from_user"]
    pub fn copy_struct_from_user(dst: *mut core::ffi::c_void, ksize: u64, src: *const core::ffi::c_void, usize: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_kgsl_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_msm_kgsl_kgsl_1();
    pub fn __kabi_asm_msm_kgsl_kgsl_2();
    pub fn __kabi_asm_msm_kgsl_kgsl_3();
    pub fn __kabi_asm_msm_kgsl_kgsl_4();
    pub fn __kabi_asm_msm_kgsl_kgsl_5();
    pub fn __kabi_asm_msm_kgsl_kgsl_bus_6();
    pub fn __kabi_asm_msm_kgsl_kgsl_events_7();
    pub fn __kabi_asm_msm_kgsl_kgsl_events_8();
    pub fn __kabi_asm_msm_kgsl_kgsl_events_9();
    pub fn __kabi_asm_msm_kgsl_kgsl_events_10();
    pub fn __kabi_asm_msm_kgsl_kgsl_gmu_core_11();
    pub fn __kabi_asm_msm_kgsl_kgsl_gmu_core_12();
    pub fn __kabi_asm_msm_kgsl_kgsl_gmu_core_13();
    pub fn __kabi_asm_msm_kgsl_kgsl_mmu_14();
    pub fn __kabi_asm_msm_kgsl_kgsl_mmu_15();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrctrl_16();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrctrl_17();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrctrl_18();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrctrl_19();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrscale_20();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrscale_21();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrscale_22();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrscale_23();
    pub fn __kabi_asm_msm_kgsl_kgsl_pwrscale_24();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_25();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_26();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_27();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_28();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_29();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_30();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_31();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_32();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_33();
    pub fn __kabi_asm_msm_kgsl_kgsl_regmap_34();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_35();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_36();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_37();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_38();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_39();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_40();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_41();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_42();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_43();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_44();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_45();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_46();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_47();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_48();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_49();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_50();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_51();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_52();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_53();
    pub fn __kabi_asm_msm_kgsl_kgsl_sharedmem_54();
    pub fn __kabi_asm_msm_kgsl_kgsl_snapshot_55();
    pub fn __kabi_asm_msm_kgsl_kgsl_snapshot_56();
    pub fn __kabi_asm_msm_kgsl_kgsl_snapshot_57();
    pub fn __kabi_asm_msm_kgsl_kgsl_snapshot_58();
    pub fn __kabi_asm_msm_kgsl_kgsl_snapshot_59();
    pub fn __kabi_asm_msm_kgsl_kgsl_snapshot_60();
    pub fn __kabi_asm_msm_kgsl_kgsl_snapshot_61();
    pub fn __kabi_asm_msm_kgsl_kgsl_timeline_62();
    pub fn __kabi_asm_msm_kgsl_kgsl_timeline_63();
    pub fn __kabi_asm_msm_kgsl_kgsl_vbo_64();
    pub fn __kabi_asm_msm_kgsl_kgsl_vbo_65();
    pub fn __kabi_asm_msm_kgsl_kgsl_debugfs_66();
    pub fn __kabi_asm_msm_kgsl_kgsl_debugfs_67();
    pub fn __kabi_asm_msm_kgsl_kgsl_debugfs_68();
    pub fn __kabi_asm_msm_kgsl_kgsl_debugfs_69();
    pub fn __kabi_asm_msm_kgsl_kgsl_debugfs_70();
    pub fn __kabi_asm_msm_kgsl_kgsl_debugfs_71();
    pub fn __kabi_asm_msm_kgsl_kgsl_sync_72();
    pub fn __kabi_asm_msm_kgsl_kgsl_reclaim_73();
    pub fn __kabi_asm_msm_kgsl_adreno_74();
    pub fn __kabi_asm_msm_kgsl_adreno_75();
    pub fn __kabi_asm_msm_kgsl_adreno_76();
    pub fn __kabi_asm_msm_kgsl_adreno_77();
    pub fn __kabi_asm_msm_kgsl_adreno_78();
    pub fn __kabi_asm_msm_kgsl_adreno_79();
    pub fn __kabi_asm_msm_kgsl_adreno_80();
    pub fn __kabi_asm_msm_kgsl_adreno_81();
    pub fn __kabi_asm_msm_kgsl_adreno_82();
    pub fn __kabi_asm_msm_kgsl_adreno_83();
    pub fn __kabi_asm_msm_kgsl_adreno_84();
    pub fn __kabi_asm_msm_kgsl_adreno_a5xx_85();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_86();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_87();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_88();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_89();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_90();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_91();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_92();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_93();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_gmu_94();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_hfi_95();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_96();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_97();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_98();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_99();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_100();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_101();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_102();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_103();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_104();
    pub fn __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_105();
    pub fn __kabi_asm_msm_kgsl_adreno_dispatch_106();
    pub fn __kabi_asm_msm_kgsl_adreno_dispatch_107();
    pub fn __kabi_asm_msm_kgsl_adreno_dispatch_108();
    pub fn __kabi_asm_msm_kgsl_adreno_dispatch_109();
    pub fn __kabi_asm_msm_kgsl_adreno_dispatch_110();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_111();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_112();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_113();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_114();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_115();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_116();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_117();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_118();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_gmu_119();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hfi_120();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_121();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_122();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_123();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_124();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_125();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_126();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_127();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_128();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_129();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_snapshot_130();
    pub fn __kabi_asm_msm_kgsl_adreno_gen7_snapshot_131();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_132();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_133();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_134();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_135();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_136();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_137();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_138();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_139();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_140();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_gmu_snapshot_141();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hfi_142();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_143();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_144();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_145();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_146();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_147();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_148();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_149();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_150();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_151();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_snapshot_152();
    pub fn __kabi_asm_msm_kgsl_adreno_gen8_snapshot_153();
    pub fn __kabi_asm_msm_kgsl_adreno_hwsched_154();
    pub fn __kabi_asm_msm_kgsl_adreno_hwsched_155();
    pub fn __kabi_asm_msm_kgsl_adreno_hwsched_156();
    pub fn __kabi_asm_msm_kgsl_adreno_hwsched_157();
    pub fn __kabi_asm_msm_kgsl_adreno_hwsched_snapshot_158();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_159();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_160();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_161();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_162();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_163();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_164();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_165();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_166();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_167();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_168();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_169();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_170();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_171();
    pub fn __kabi_asm_msm_kgsl_kgsl_iommu_172();
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut __tracepoint_sched_set_state_tp: tracepoint;
    pub static _ctype: [u8; 0];
    pub static mut arch_timer_read_counter: Option<unsafe extern "C" fn() -> u64>;
    pub static mut arm64_use_ng_mappings: bool;
    pub static mut jiffies: u64;
    pub static mut kernel_kobj: *mut kobject;
    pub static mut kimage_voffset: u64;
    pub static kobj_sysfs_ops: sysfs_ops;
    pub static mut memstart_addr: i64;
    pub static mut panic_notifier_list: atomic_notifier_head;
    pub static param_ops_bool: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_unbound_wq: *mut workqueue_struct;
}
