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

// Kernel ABI Surface Summary (360 total, 99 static-inline wrappers in kabi_glue.c, 85 asm helpers):
//   [driver    ] 31 symbols
//   [io        ] 5 symbols
//   [irq_work  ] 14 symbols
//   [log       ] 4 symbols
//   [mm        ] 36 symbols
//   [of        ] 17 symbols
//   [other     ] 183 symbols
//   [power_clk ] 14 symbols
//   [qcom_ipc  ] 11 symbols
//   [string    ] 8 symbols
//   [sync      ] 31 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 5 symbols

extern "C" {
    // --- subsystem: driver (31 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_attr_read(file: *mut file, buf: *mut u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_attr_write(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_attr_write_signed(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_x32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_msm_eva_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_pm_qos_add_request(dev: *mut device, req: *mut dev_pm_qos_request, r#type: u32, value: i32) -> i32;
    pub fn dev_pm_qos_remove_request(req: *mut dev_pm_qos_request) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_dev_pm_qos_request_active"]
    pub fn dev_pm_qos_request_active(req: *mut dev_pm_qos_request) -> i32;
    pub fn dev_pm_qos_update_request(req: *mut dev_pm_qos_request, new_value: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_devm_reset_control_get"]
    pub fn devm_reset_control_get(dev: *mut device, id: *const u8) -> *mut reset_control;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    pub fn platform_get_resource(arg0: *mut platform_device, arg1: u32, arg2: u32) -> *mut resource;
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: io (5 symbols) ---
    pub fn iounmap(addr: *mut core::ffi::c_void);
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    pub fn memunmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_eva_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_eva_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (14 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_msm_eva___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work(dwork: *mut delayed_work) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq_nosync(irq: u32);
    pub fn enable_irq(irq: u32);
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    pub fn request_threaded_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn hex_dump_to_buffer(buf: *const core::ffi::c_void, len: u64, rowsize: i32, groupsize: i32, linebuf: *mut u8, linebuflen: u64, ascii: bool) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (36 symbols) ---
    pub fn __kmem_cache_create_args(name: *const u8, object_size: u32, args: *mut kmem_cache_args, flags: u32) -> *mut kmem_cache;
    #[link_name = "__kabi_wrap_msm_eva__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_eva_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_begin_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_begin_cpu_access_partial(dma_buf: *mut dma_buf, dir: u32, offset: u32, len: u32) -> i32;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_end_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_end_cpu_access_partial(dma_buf: *mut dma_buf, dir: u32, offset: u32, len: u32) -> i32;
    pub fn dma_buf_fd(dmabuf: *mut dma_buf, flags: i32) -> i32;
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    pub fn dma_buf_vmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map) -> i32;
    pub fn dma_buf_vunmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map);
    #[link_name = "__kabi_wrap_msm_eva_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_heap_buffer_alloc(heap: *mut dma_heap, len: u64, fd_flags: u32, heap_flags: u64) -> *mut dma_buf;
    pub fn dma_heap_buffer_free(arg0: *mut dma_buf);
    pub fn dma_heap_find(name: *const u8) -> *mut dma_heap;
    pub fn dma_map_resource(dev: *mut device, phys_addr: u64, size: u64, dir: u32, attrs: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_eva_dma_mapping_error"]
    pub fn dma_mapping_error(dev: *mut device, dma_addr: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    #[link_name = "__kabi_wrap_msm_eva_dma_set_seg_boundary"]
    pub fn dma_set_seg_boundary(dev: *mut device, mask: u64);
    pub fn dma_unmap_resource(dev: *mut device, addr: u64, size: u64, dir: u32, attrs: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kmem_cache_alloc_noprof(cachep: *mut kmem_cache, flags: u32) -> *mut core::ffi::c_void;
    pub fn kmem_cache_destroy(s: *mut kmem_cache);
    pub fn kmem_cache_free(s: *mut kmem_cache, objp: *mut core::ffi::c_void);
    pub fn krealloc_node_align_noprof(objp: *const core::ffi::c_void, new_size: u64, align: u64, flags: u32, nid: i32) -> *mut core::ffi::c_void;
    pub fn vfree(addr: *const core::ffi::c_void);
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: of (17 symbols) ---
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_of_fdt_get_ddrtype"]
    pub fn of_fdt_get_ddrtype() -> i32;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_match_node(matches: *const of_device_id, node: *const device_node) -> *const of_device_id;
    #[link_name = "__kabi_wrap_msm_eva_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_msm_eva_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_reserved_mem_device_init_by_idx(dev: *mut device, np: *mut device_node, idx: i32) -> i32;
    // --- subsystem: other (183 symbols) ---
    #[link_name = "__kabi_wrap_msm_eva_DEINIT_DMAMAP_CACHE"]
    pub fn DEINIT_DMAMAP_CACHE(cache: *mut cvp_dmamap_cache);
    #[link_name = "__kabi_wrap_msm_eva_DEINIT_MSM_CVP_LIST"]
    pub fn DEINIT_MSM_CVP_LIST(mlist: *mut msm_cvp_list);
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __clk_is_enabled(clk: *mut clk) -> bool;
    pub fn __compiletime_assert_558();
    pub fn __compiletime_assert_559();
    pub fn __compiletime_assert_560();
    pub fn __compiletime_assert_561();
    pub fn __compiletime_assert_562();
    pub fn __compiletime_assert_563();
    pub fn __compiletime_assert_564();
    pub fn __compiletime_assert_565();
    pub fn __compiletime_assert_566();
    pub fn __compiletime_assert_567();
    pub fn __compiletime_assert_568();
    pub fn __compiletime_assert_569();
    pub fn __compiletime_assert_570();
    pub fn __compiletime_assert_571();
    pub fn __compiletime_assert_572();
    pub fn __compiletime_assert_573();
    pub fn __compiletime_assert_574();
    pub fn __compiletime_assert_575();
    pub fn __compiletime_assert_576();
    pub fn __compiletime_assert_577();
    pub fn __compiletime_assert_578();
    pub fn __compiletime_assert_579();
    pub fn __compiletime_assert_580();
    pub fn __compiletime_assert_581();
    pub fn __compiletime_assert_582();
    pub fn __compiletime_assert_583();
    pub fn __compiletime_assert_584();
    pub fn __compiletime_assert_585();
    pub fn __compiletime_assert_586();
    pub fn __compiletime_assert_587();
    pub fn __compiletime_assert_588();
    pub fn __compiletime_assert_589();
    pub fn __compiletime_assert_590();
    pub fn __compiletime_assert_591();
    pub fn __compiletime_assert_592();
    pub fn __compiletime_assert_593();
    pub fn __compiletime_assert_594();
    pub fn __compiletime_assert_595();
    pub fn __compiletime_assert_596();
    pub fn __compiletime_assert_597();
    pub fn __compiletime_assert_598();
    pub fn __compiletime_assert_599();
    pub fn __compiletime_assert_600();
    pub fn __compiletime_assert_601();
    pub fn __compiletime_assert_602();
    pub fn __compiletime_assert_603();
    pub fn __compiletime_assert_604();
    pub fn __compiletime_assert_605();
    pub fn __compiletime_assert_606();
    pub fn __compiletime_assert_607();
    pub fn __compiletime_assert_608();
    pub fn __compiletime_assert_609();
    pub fn __compiletime_assert_610();
    pub fn __compiletime_assert_611();
    pub fn __compiletime_assert_612();
    pub fn __compiletime_assert_613();
    pub fn __compiletime_assert_614();
    pub fn __compiletime_assert_615();
    pub fn __compiletime_assert_616();
    pub fn __compiletime_assert_617();
    pub fn __compiletime_assert_618();
    pub fn __compiletime_assert_619();
    pub fn __compiletime_assert_620();
    pub fn __compiletime_assert_621();
    pub fn __compiletime_assert_622();
    pub fn __compiletime_assert_623();
    pub fn __compiletime_assert_624();
    pub fn __compiletime_assert_625();
    pub fn __compiletime_assert_626();
    pub fn __register_rpmsg_driver(drv: *mut rpmsg_driver, owner: *mut module) -> i32;
    #[link_name = "__kabi_wrap_msm_eva___simple_attr_check_format"]
    pub fn __simple_attr_check_format(fmt: *const u8, ...);
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_msm_eva_add_hfi_queue_to_va_md_list"]
    pub fn add_hfi_queue_to_va_md_list(device: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_eva_add_queue_header_to_va_md_list"]
    pub fn add_queue_header_to_va_md_list(device: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_eva_add_va_node_to_list"]
    pub fn add_va_node_to_list(r#type: u32, buff_va: *mut core::ffi::c_void, buff_size: u32, region_name: *const u8, copy: bool);
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_eva_compat_ptr"]
    pub fn compat_ptr(uptr: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_cpu_possible"]
    pub fn cpu_possible(cpu: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_cvp_find_map_type"]
    pub fn cvp_find_map_type(pkt_type: i32) -> u32;
    #[link_name = "__kabi_wrap_msm_eva_cvp_free_va_md_list"]
    pub fn cvp_free_va_md_list();
    #[link_name = "__kabi_wrap_msm_eva_cvp_register_va_md_region"]
    pub fn cvp_register_va_md_region();
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn fastrpc_driver_invoke(dev: *mut fastrpc_device, invoke_num: u32, invoke_param: u64) -> i64;
    pub fn fastrpc_driver_register(drv: *mut fastrpc_driver) -> i32;
    pub fn fastrpc_driver_unregister(drv: *mut fastrpc_driver);
    #[link_name = "__kabi_wrap_msm_eva_find_first_zero_bit"]
    pub fn find_first_zero_bit(addr: *const u64, size: u64) -> u64;
    pub fn find_get_pid(nr: i32) -> *mut pid;
    pub fn fput(arg0: *mut file);
    pub fn get_cpu_device(cpu: u32) -> *mut device;
    #[link_name = "__kabi_wrap_msm_eva_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_msm_eva_get_debug_level_str"]
    pub fn get_debug_level_str(level: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_msm_eva_get_dma_buf"]
    pub fn get_dma_buf(dmabuf: *mut dma_buf);
    pub fn get_file_rcu(f: *mut *mut file) -> *mut file;
    pub fn get_pid_task(pid: *mut pid, arg1: u32) -> *mut task_struct;
    pub fn gh_msgq_recv(msgq_client_desc: *mut core::ffi::c_void, buff: *mut core::ffi::c_void, buff_size: u64, recv_size: *mut u64, flags: u64) -> i32;
    pub fn gh_msgq_register(label: i32) -> *mut core::ffi::c_void;
    pub fn gh_msgq_send(msgq_client_desc: *mut core::ffi::c_void, buff: *mut core::ffi::c_void, size: u64, flags: u64) -> i32;
    pub fn gh_rm_register_notifier(nb: *mut notifier_block) -> i32;
    pub fn ghd_rm_get_vmid(vm_name: u32, vmid: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_hash32_ptr"]
    pub fn hash32_ptr(ptr: *const core::ffi::c_void) -> u32;
    pub fn idr_alloc(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_destroy(arg0: *mut idr);
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    pub fn idr_get_next(arg0: *mut idr, nextid: *mut i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_idr_init"]
    pub fn idr_init(idr: *mut idr);
    pub fn idr_preload(gfp_mask: u32);
    #[link_name = "__kabi_wrap_msm_eva_idr_preload_end"]
    pub fn idr_preload_end();
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_set_fault_handler(domain: *mut iommu_domain, handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>, token: *mut core::ffi::c_void);
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_eva_iosys_map_set_vaddr"]
    pub fn iosys_map_set_vaddr(map: *mut iosys_map, vaddr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_eva_is_buf_param_valid"]
    pub fn is_buf_param_valid(buf_num: u32, offset: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_is_iommu_present"]
    pub fn is_iommu_present(res: *mut msm_cvp_platform_resources) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_is_params_pkt"]
    pub fn is_params_pkt(pkt_type: i32) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_kref_get_unless_zero"]
    pub fn kref_get_unless_zero(kref: *mut kref) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_eva_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_kref_read"]
    pub fn kref_read(kref: *const kref) -> u32;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_eva_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_eva_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_eva_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_md_eva_dump"]
    pub fn md_eva_dump(name: *const u8, virt: u64, phys: u64, size: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_dma_buf_copy_vmperm(dmabuf: *mut dma_buf, vmids: *mut *mut i32, perms: *mut *mut i32, nr_acl_entries: *mut i32) -> i32;
    pub fn mem_buf_lend(dmabuf: *mut dma_buf, arg: *mut mem_buf_lend_kernel_arg) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_might_fault"]
    pub fn might_fault();
    #[link_name = "__kabi_wrap_msm_eva_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_msm_eva_msm_cvp_handle_hw_error"]
    pub fn msm_cvp_handle_hw_error(core: *mut msm_cvp_core);
    #[link_name = "__kabi_wrap_msm_eva_msm_cvp_res_handle_fatal_hw_error"]
    pub fn msm_cvp_res_handle_fatal_hw_error(resources: *mut msm_cvp_platform_resources, enable_fatal: bool);
    #[link_name = "__kabi_wrap_msm_eva_phys_to_virt"]
    pub fn phys_to_virt(x: u64) -> *mut core::ffi::c_void;
    pub fn pm_relax(dev: *mut device);
    pub fn pm_stay_awake(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_eva_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    #[link_name = "__kabi_wrap_msm_eva_put_task_struct"]
    pub fn put_task_struct(t: *mut task_struct);
    pub fn qcom_scm_assign_mem(mem_addr: u64, mem_sz: u64, src: *mut u64, newvm: *const qcom_scm_vmperm, dest_cnt: u32) -> i32;
    pub fn qcom_scm_pas_auth_and_reset(peripheral: u32) -> i32;
    pub fn qcom_scm_pas_shutdown(peripheral: u32) -> i32;
    pub fn qcom_scm_set_remote_state(state: u32, id: u32) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn reset_control_acquire(rstc: *mut reset_control) -> i32;
    pub fn reset_control_assert(rstc: *mut reset_control) -> i32;
    pub fn reset_control_deassert(rstc: *mut reset_control) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_reset_control_get_exclusive_released"]
    pub fn reset_control_get_exclusive_released(dev: *mut device, id: *const u8) -> *mut reset_control;
    pub fn reset_control_release(rstc: *mut reset_control);
    #[link_name = "__kabi_wrap_msm_eva_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_eva_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_eva_show_stats"]
    pub fn show_stats(i: *mut msm_cvp_inst);
    pub fn simple_attr_open(inode: *mut inode, file: *mut file, get: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u64) -> i32>, set: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>, fmt: *const u8) -> i32;
    pub fn simple_attr_release(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    pub fn synx_get_status(session: *mut synx_session, h_synx: u32) -> i32;
    pub fn synx_import(session: *mut synx_session, params: *mut synx_import_params) -> i32;
    pub fn synx_initialize(params: *mut synx_initialization_params) -> *mut synx_session;
    pub fn synx_recover(id: u32) -> i32;
    pub fn synx_release(session: *mut synx_session, h_synx: u32) -> i32;
    pub fn synx_signal(session: *mut synx_session, h_synx: u32, status: u32) -> i32;
    pub fn synx_uninitialize(session: *mut synx_session) -> i32;
    pub fn synx_wait(session: *mut synx_session, h_synx: u32, timeout_ms: u64) -> i32;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn unregister_rpmsg_driver(drv: *mut rpmsg_driver);
    pub fn vscnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    // --- subsystem: power_clk (14 symbols) ---
    #[link_name = "__kabi_wrap_msm_eva_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_msm_eva_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_round_rate(clk: *mut clk, rate: u64) -> i64;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_is_enabled(regulator: *mut regulator) -> i32;
    pub fn regulator_put(regulator: *mut regulator);
    pub fn regulator_set_mode(regulator: *mut regulator, mode: u32) -> i32;
    // --- subsystem: qcom_ipc (11 symbols) ---
    pub fn llcc_slice_activate(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_deactivate(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_getd(uid: u32) -> *mut llcc_slice_desc;
    pub fn llcc_slice_putd(desc: *mut llcc_slice_desc);
    pub fn mmrm_client_check_scaling_supported(client_type: u32, client_domain: u32) -> bool;
    pub fn mmrm_client_deregister(client: *mut mmrm_client) -> i32;
    pub fn mmrm_client_register(desc: *mut mmrm_client_desc) -> *mut mmrm_client;
    pub fn mmrm_client_set_value_in_range(client: *mut mmrm_client, client_data: *mut mmrm_client_data, val: *mut mmrm_client_res_value) -> i32;
    pub fn qcom_mdt_get_size(fw: *const firmware) -> i64;
    pub fn qcom_mdt_load(dev: *mut device, fw: *const firmware, fw_name: *const u8, pas_id: i32, mem_region: *mut core::ffi::c_void, mem_phys: u64, mem_size: u64, reloc_base: *mut u64) -> i32;
    pub fn rpmsg_send(ept: *mut rpmsg_endpoint, data: *const core::ffi::c_void, len: i32) -> i32;
    // --- subsystem: string (8 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn memchr(arg0: *const core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    // --- subsystem: sync (31 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_eva___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_msm_eva_atomic64_inc_return"]
    pub fn atomic64_inc_return(v: *mut atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_msm_eva_atomic64_set"]
    pub fn atomic64_set(v: *mut atomic64_t, i: i64);
    #[link_name = "__kabi_wrap_msm_eva_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_eva_atomic_dec_and_test"]
    pub fn atomic_dec_and_test(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_msm_eva_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_eva_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn completion_done(x: *mut completion) -> bool;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_msm_eva_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_msm_eva_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_msm_eva_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_msm_eva_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    #[link_name = "__kabi_wrap_msm_eva_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_eva_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_eva_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_msm_eva_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_msm_eva_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (5 symbols) ---
    #[link_name = "__kabi_wrap_msm_eva___uaccess_mask_ptr"]
    pub fn __uaccess_mask_ptr(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_eva_access_ok"]
    pub fn access_ok(addr: *const core::ffi::c_void, size: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_eva_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_eva_uaccess_ttbr0_disable"]
    pub fn uaccess_ttbr0_disable() -> bool;
    #[link_name = "__kabi_wrap_msm_eva_uaccess_ttbr0_enable"]
    pub fn uaccess_ttbr0_enable() -> bool;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_msm_eva_cvp_1();
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_2(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_3(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_4(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_5(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_6(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_7(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_8(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_9(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_10(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_11(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_12(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_13(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_14(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_15(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_16(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_17(__kf_in0: *mut core::ffi::c_void, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_18(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_19(__kf_in0: *mut core::ffi::c_void, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_20(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_21(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_22(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_23(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_24(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_25(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_26(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_27(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_28(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_29(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_30(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_31(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_32(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_33(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_34(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_35(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_36(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_37(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_38(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_39(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_40(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_41(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_42(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_43(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_44(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_45(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_46(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_47(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_48(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_49(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_50(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_51(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_52(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_53(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_54(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_55(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_56(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_57(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_58(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_59(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_60(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_61(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_62(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_63(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_64(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_65(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_66(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_67(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_68(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_69(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_ioctl_70(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_msm_eva_msm_cvp_common_71();
    pub fn __kabi_asm_msm_eva_msm_cvp_common_72();
    pub fn __kabi_asm_msm_eva_msm_cvp_common_73();
    pub fn __kabi_asm_msm_eva_msm_cvp_common_74();
    pub fn __kabi_asm_msm_eva_msm_cvp_common_75();
    pub fn __kabi_asm_msm_eva_cvp_hfi_76(__kf_out0: *mut u64);
    pub fn __kabi_asm_msm_eva_cvp_hfi_77();
    pub fn __kabi_asm_msm_eva_cvp_hfi_78();
    pub fn __kabi_asm_msm_eva_cvp_hfi_79();
    pub fn __kabi_asm_msm_eva_hfi_response_handler_80();
    pub fn __kabi_asm_msm_eva_msm_cvp_dsp_81();
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_buf_82(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_buf_83(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_buf_84(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_msm_eva_msm_cvp_buf_85(__kf_out0: *mut u64, __kf_in0: *mut core::ffi::c_void) -> i32;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut cpu_topology: [cpu_topology; 32];
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
