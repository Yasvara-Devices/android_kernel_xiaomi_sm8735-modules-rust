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

// Kernel ABI Surface Summary (1051 total, 384 static-inline wrappers in kabi_glue.c, 29 asm helpers):
//   [driver    ] 47 symbols
//   [io        ] 8 symbols
//   [irq_work  ] 31 symbols
//   [log       ] 12 symbols
//   [mm        ] 28 symbols
//   [of        ] 42 symbols
//   [other     ] 734 symbols
//   [power_clk ] 39 symbols
//   [qcom_ipc  ] 30 symbols
//   [string    ] 13 symbols
//   [sync      ] 42 symbols
//   [time      ] 23 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (47 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_symlink(name: *const u8, parent: *mut dentry, dest: *const u8) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_u64(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    pub fn debugfs_create_ulong(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    pub fn debugfs_create_x32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_x64(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_msm_drm_c0_dev_coredumpm"]
    pub fn dev_coredumpm(dev: *mut device, owner: *mut module, data: *mut core::ffi::c_void, datalen: u64, gfp: u32, read: Option<unsafe extern "C" fn(*mut u8, i64, u64, *mut core::ffi::c_void, u64) -> i64>, free: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>);
    #[link_name = "__kabi_wrap_msm_drm_c0_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn dev_pm_domain_detach(dev: *mut device, power_off: bool);
    pub fn dev_pm_qos_add_request(dev: *mut device, req: *mut dev_pm_qos_request, r#type: u32, value: i32) -> i32;
    pub fn dev_pm_qos_remove_request(req: *mut dev_pm_qos_request) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_dev_pm_qos_request_active"]
    pub fn dev_pm_qos_request_active(req: *mut dev_pm_qos_request) -> i32;
    pub fn dev_pm_qos_update_request(req: *mut dev_pm_qos_request, new_value: i32) -> i32;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_create_with_groups(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, groups: *mut *const attribute_group, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_device_init_wakeup"]
    pub fn device_init_wakeup(dev: *mut device, enable: bool) -> i32;
    pub fn device_unregister(dev: *mut device);
    pub fn devm_free_irq(dev: *mut device, irq: u32, dev_id: *mut core::ffi::c_void);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    pub fn devm_pwm_get(dev: *mut device, con_id: *const u8) -> *mut pwm_device;
    #[link_name = "__kabi_wrap_msm_drm_c0_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn devm_usb_get_phy_by_phandle(dev: *mut device, phandle: *const u8, index: u8) -> *mut usb_phy;
    pub fn platform_device_put(pdev: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_msm_drm_c0_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    #[link_name = "__kabi_wrap_msm_drm_c0_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sysfs_get_dirent"]
    pub fn sysfs_get_dirent(parent: *mut kernfs_node, name: *const u8) -> *mut kernfs_node;
    #[link_name = "__kabi_wrap_msm_drm_c0_sysfs_notify_dirent"]
    pub fn sysfs_notify_dirent(kn: *mut kernfs_node);
    #[link_name = "__kabi_wrap_msm_drm_c0_sysfs_put"]
    pub fn sysfs_put(kn: *mut kernfs_node);
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: io (8 symbols) ---
    pub fn __ioremap_prot(phys: u64, size: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    pub fn iounmap(addr: *mut core::ffi::c_void);
    pub fn memcpy_fromio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    pub fn memunmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_drm_c0_readl"]
    pub fn readl(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (31 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_msm_drm_c0___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    pub fn disable_irq_nosync(irq: u32);
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn flush_delayed_work(dwork: *mut delayed_work) -> bool;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0_irq_clear_status_flags"]
    pub fn irq_clear_status_flags(irq: u32, clr: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_irq_data_get_irq_chip_data"]
    pub fn irq_data_get_irq_chip_data(d: *mut irq_data) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0_irq_domain_create_linear"]
    pub fn irq_domain_create_linear(fwnode: *mut fwnode_handle, size: u32, ops: *const irq_domain_ops, host_data: *mut core::ffi::c_void) -> *mut irq_domain;
    pub fn irq_domain_remove(domain: *mut irq_domain);
    pub fn irq_domain_xlate_onecell(d: *mut irq_domain, ctrlr: *mut device_node, intspec: *const u32, intsize: u32, out_hwirq: *mut u64, out_type: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_irq_find_mapping"]
    pub fn irq_find_mapping(domain: *mut irq_domain, hwirq: u64) -> u32;
    pub fn irq_get_irq_data(irq: u32) -> *mut irq_data;
    pub fn irq_set_affinity_notifier(irq: u32, notify: *mut irq_affinity_notify) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_irq_set_chip_and_handler"]
    pub fn irq_set_chip_and_handler(irq: u32, chip: *const irq_chip, handle: Option<unsafe extern "C" fn(*mut irq_desc)>);
    pub fn irq_set_chip_data(irq: u32, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_irq_set_status_flags"]
    pub fn irq_set_status_flags(irq: u32, set: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    pub fn work_busy(work: *mut work_struct) -> u32;
    // --- subsystem: log (12 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn hex_dump_to_buffer(buf: *const core::ffi::c_void, len: u64, rowsize: i32, groupsize: i32, linebuf: *mut u8, linebuflen: u64, ascii: bool) -> i32;
    pub fn print_hex_dump(level: *const u8, prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    #[link_name = "__kabi_wrap_msm_drm_c0_print_hex_dump_debug"]
    pub fn print_hex_dump_debug(prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_msm_drm_c0_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (28 symbols) ---
    pub fn __kvmalloc_node_noprof(size: u64, b: *mut [*mut kmem_cache; 14], align: u64, flags: u32, node: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0__kvmalloc_array_node_noprof"]
    pub fn _kvmalloc_array_node_noprof(n: u64, size: u64, flags: u32, node: i32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_drm_c0_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_coerce_mask_and_coherent"]
    pub fn dma_coerce_mask_and_coherent(dev: *mut device, mask: u64) -> i32;
    pub fn dma_fence_array_create(num_fences: i32, fences: *mut *mut dma_fence, context: u64, seqno: u32) -> *mut dma_fence_array;
    pub fn dma_fence_context_alloc(num: u32) -> u64;
    pub fn dma_fence_default_wait(fence: *mut dma_fence, intr: bool, timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_fence_get"]
    pub fn dma_fence_get(fence: *mut dma_fence) -> *mut dma_fence;
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_fence_get_rcu"]
    pub fn dma_fence_get_rcu(fence: *mut dma_fence) -> *mut dma_fence;
    pub fn dma_fence_get_status(fence: *mut dma_fence) -> i32;
    pub fn dma_fence_init(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_fence_is_array"]
    pub fn dma_fence_is_array(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_fence_is_signaled"]
    pub fn dma_fence_is_signaled(fence: *mut dma_fence) -> bool;
    pub fn dma_fence_driver_name(fence: *mut dma_fence) -> *const u8;
    pub fn dma_fence_timeline_name(fence: *mut dma_fence) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_fence_set_error"]
    pub fn dma_fence_set_error(fence: *mut dma_fence, error: i32);
    pub fn dma_fence_signal_timestamp_locked(fence: *mut dma_fence, timestamp: i64);
    pub fn dma_fence_wait_timeout(arg0: *mut dma_fence, intr: bool, timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_mapping_error"]
    pub fn dma_mapping_error(dev: *mut device, dma_addr: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_dma_unmap_single_attrs"]
    pub fn dma_unmap_single_attrs(dev: *mut device, addr: u64, size: u64, dir: u32, attrs: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_free_reserved_page"]
    pub fn free_reserved_page(page: *mut page);
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    // --- subsystem: of (42 symbols) ---
    pub fn irq_of_parse_and_map(node: *mut device_node, index: i32) -> u32;
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_clk_add_provider(np: *mut device_node, clk_src_get: Option<unsafe extern "C" fn(*mut of_phandle_args, *mut core::ffi::c_void) -> *mut clk>, data: *mut core::ffi::c_void) -> i32;
    pub fn of_clk_src_onecell_get(clkspec: *mut of_phandle_args, data: *mut core::ffi::c_void) -> *mut clk;
    pub fn of_drm_find_bridge(np: *mut device_node) -> *mut drm_bridge;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_fdt_get_ddrtype"]
    pub fn of_fdt_get_ddrtype() -> i32;
    pub fn of_find_compatible_node(from: *mut device_node, r#type: *const u8, compat: *const u8) -> *mut device_node;
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    pub fn of_find_node_by_name(from: *mut device_node, name: *const u8) -> *mut device_node;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_find_node_by_path"]
    pub fn of_find_node_by_path(path: *const u8) -> *mut device_node;
    pub fn of_find_node_with_property(from: *mut device_node, prop_name: *const u8) -> *mut device_node;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_genpd_add_provider_simple(np: *mut device_node, genpd: *mut generic_pm_domain) -> i32;
    pub fn of_genpd_del_provider(np: *mut device_node);
    #[link_name = "__kabi_wrap_msm_drm_c0_of_get_address"]
    pub fn of_get_address(dev: *mut device_node, index: i32, size: *mut u64, flags: *mut u32) -> *const u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_get_available_child_count"]
    pub fn of_get_available_child_count(np: *const device_node) -> i32;
    pub fn of_get_child_by_name(node: *const device_node, name: *const u8) -> *mut device_node;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_get_child_count"]
    pub fn of_get_child_count(np: *const device_node) -> i32;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_next_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_graph_get_remote_node(node: *const device_node, port: u32, endpoint: u32) -> *mut device_node;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_match_node(matches: *const of_device_id, node: *const device_node) -> *const of_device_id;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_msm_drm_c0_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_phandle_iterator_init(it: *mut of_phandle_iterator, np: *const device_node, list_name: *const u8, cells_name: *const u8, cell_count: i32) -> i32;
    pub fn of_phandle_iterator_next(it: *mut of_phandle_iterator) -> i32;
    pub fn of_prop_next_u32(prop: *const property, cur: *const u32, pu: *mut u32) -> *const u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_property_count_u64_elems"]
    pub fn of_property_count_u64_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_match_string(np: *const device_node, propname: *const u8, string: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_property_read_u16"]
    pub fn of_property_read_u16(np: *const device_node, propname: *const u8, out_value: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    pub fn of_property_read_u64(np: *const device_node, propname: *const u8, out_value: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_of_read_ulong"]
    pub fn of_read_ulong(cell: *const u32, size: i32) -> u64;
    // --- subsystem: other (734 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_RGB_META_SCANLINES"]
    pub fn MMM_COLOR_FMT_RGB_META_SCANLINES(color_fmt: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_RGB_META_STRIDE"]
    pub fn MMM_COLOR_FMT_RGB_META_STRIDE(color_fmt: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_RGB_SCANLINES"]
    pub fn MMM_COLOR_FMT_RGB_SCANLINES(color_fmt: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_RGB_STRIDE"]
    pub fn MMM_COLOR_FMT_RGB_STRIDE(color_fmt: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_UV_META_SCANLINES"]
    pub fn MMM_COLOR_FMT_UV_META_SCANLINES(color_fmt: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_UV_META_STRIDE"]
    pub fn MMM_COLOR_FMT_UV_META_STRIDE(color_fmt: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_UV_SCANLINES"]
    pub fn MMM_COLOR_FMT_UV_SCANLINES(color_fmt: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_UV_STRIDE"]
    pub fn MMM_COLOR_FMT_UV_STRIDE(color_fmt: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_Y_META_SCANLINES"]
    pub fn MMM_COLOR_FMT_Y_META_SCANLINES(color_fmt: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_Y_META_STRIDE"]
    pub fn MMM_COLOR_FMT_Y_META_STRIDE(color_fmt: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_Y_SCANLINES"]
    pub fn MMM_COLOR_FMT_Y_SCANLINES(color_fmt: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_MMM_COLOR_FMT_Y_STRIDE"]
    pub fn MMM_COLOR_FMT_Y_STRIDE(color_fmt: u32, width: u32) -> u32;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_PTR_ERR_OR_ZERO"]
    pub fn PTR_ERR_OR_ZERO(ptr: *const core::ffi::c_void) -> i32;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __compiletime_assert_700();
    pub fn __compiletime_assert_721();
    pub fn __compiletime_assert_722();
    pub fn __compiletime_assert_723();
    pub fn __compiletime_assert_724();
    pub fn __compiletime_assert_725();
    pub fn __compiletime_assert_726();
    pub fn __compiletime_assert_727();
    pub fn __compiletime_assert_728();
    pub fn __compiletime_assert_729();
    pub fn __compiletime_assert_730();
    pub fn __compiletime_assert_731();
    pub fn __compiletime_assert_733();
    pub fn __compiletime_assert_734();
    pub fn __compiletime_assert_736();
    pub fn __compiletime_assert_737();
    pub fn __compiletime_assert_739();
    pub fn __compiletime_assert_742();
    pub fn __compiletime_assert_745();
    pub fn __compiletime_assert_748();
    pub fn __compiletime_assert_751();
    pub fn __compiletime_assert_753();
    pub fn __compiletime_assert_756();
    pub fn __compiletime_assert_759();
    pub fn __compiletime_assert_760();
    pub fn __compiletime_assert_761();
    pub fn __compiletime_assert_762();
    pub fn __compiletime_assert_765();
    pub fn __compiletime_assert_768();
    pub fn __compiletime_assert_769();
    pub fn __compiletime_assert_770();
    pub fn __compiletime_assert_771();
    pub fn __compiletime_assert_774();
    pub fn __compiletime_assert_777();
    pub fn __compiletime_assert_779();
    pub fn __compiletime_assert_780();
    pub fn __compiletime_assert_783();
    pub fn __compiletime_assert_849();
    pub fn __devm_drm_bridge_alloc(dev: *mut device, size: u64, offset: u64, funcs: *const drm_bridge_funcs) -> *mut core::ffi::c_void;
    pub fn __devm_drm_panel_alloc(dev: *mut device, size: u64, offset: u64, funcs: *const drm_panel_funcs, connector_type: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0___drm_atomic_get_current_plane_state"]
    pub fn __drm_atomic_get_current_plane_state(state: *const drm_atomic_commit, plane: *mut drm_plane) -> *const drm_plane_state;
    pub fn __drm_atomic_helper_connector_destroy_state(state: *mut drm_connector_state);
    pub fn __drm_atomic_helper_connector_duplicate_state(connector: *mut drm_connector, state: *mut drm_connector_state);
    pub fn __drm_atomic_helper_connector_reset(connector: *mut drm_connector, conn_state: *mut drm_connector_state);
    pub fn __drm_atomic_helper_crtc_destroy_state(state: *mut drm_crtc_state);
    pub fn __drm_atomic_helper_crtc_duplicate_state(crtc: *mut drm_crtc, state: *mut drm_crtc_state);
    pub fn __drm_atomic_helper_plane_duplicate_state(plane: *mut drm_plane, state: *mut drm_plane_state);
    pub fn __drm_atomic_helper_private_obj_create_state(obj: *mut drm_private_obj, state: *mut drm_private_state);
    pub fn __drm_atomic_helper_private_obj_duplicate_state(obj: *mut drm_private_obj, state: *mut drm_private_state);
    pub fn __drm_dev_dbg(desc: *mut _ddebug, dev: *const device, category: u32, format: *const u8, ...);
    pub fn __drm_err(format: *const u8, ...);
    #[link_name = "__kabi_wrap_msm_drm_c0___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    pub fn __kfifo_in_r(fifo: *mut __kfifo, buf: *const core::ffi::c_void, len: u32, recsize: u64) -> u32;
    pub fn __kfifo_out_peek_r(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32, recsize: u64) -> u32;
    pub fn __kfifo_out_r(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32, recsize: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0___kfifo_uint_must_check_helper"]
    pub fn __kfifo_uint_must_check_helper(val: u32) -> u32;
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_msm_drm_c0__sde_encoder_phys_is_ppsplit"]
    pub fn _sde_encoder_phys_is_ppsplit(phys_enc: *mut sde_encoder_phys) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0__sde_hw_rc_get_ajusted_roi"]
    pub fn _sde_hw_rc_get_ajusted_roi(hw_cfg: *const sde_hw_cp_cfg, pu_roi: *const sde_rect, rc_roi: *mut sde_rect) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0__sde_hw_rc_get_enable_bits"]
    pub fn _sde_hw_rc_get_enable_bits(param_a: u32, param_b: u32, param_c: *mut u32, merge_mode: u32, merge_mode_en: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0__sde_hw_rc_get_merge_mode"]
    pub fn _sde_hw_rc_get_merge_mode(hw_cfg: *const sde_hw_cp_cfg, merge_mode: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0__sde_hw_rc_get_param_rb"]
    pub fn _sde_hw_rc_get_param_rb(rc_mask_cfg: *const drm_msm_rc_mask_cfg, rc_roi: *const sde_rect, param_r: *mut u32, param_b: *mut u32) -> i32;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_arch_local_irq_restore"]
    pub fn arch_local_irq_restore(flags: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_arch_local_irq_save"]
    pub fn arch_local_irq_save() -> u64;
    pub fn backlight_cdev_register(dev: *mut device, bd: *mut backlight_device, n: *mut notifier_block) -> *mut sde_cdev;
    pub fn backlight_cdev_unregister(cdev: *mut sde_cdev);
    pub fn backlight_device_get_by_type(r#type: u32) -> *mut backlight_device;
    pub fn backlight_device_register(name: *const u8, dev: *mut device, devdata: *mut core::ffi::c_void, ops: *const backlight_ops, props: *const backlight_properties) -> *mut backlight_device;
    pub fn backlight_device_set_brightness(bd: *mut backlight_device, brightness: u64) -> i32;
    pub fn backlight_device_unregister(bd: *mut backlight_device);
    #[link_name = "__kabi_wrap_msm_drm_c0_backlight_update_status"]
    pub fn backlight_update_status(bd: *mut backlight_device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_bitmap_empty"]
    pub fn bitmap_empty(src: *const u64, nbits: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_bl_get_data"]
    pub fn bl_get_data(bl_dev: *mut backlight_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_cpu_possible"]
    pub fn cpu_possible(cpu: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_cpu_relax"]
    pub fn cpu_relax();
    #[link_name = "__kabi_wrap_msm_drm_c0_cpumask_clear"]
    pub fn cpumask_clear(dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_msm_drm_c0_cpumask_clear_cpu"]
    pub fn cpumask_clear_cpu(cpu: i32, dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_msm_drm_c0_cpumask_empty"]
    pub fn cpumask_empty(srcp: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_cpumask_set_cpu"]
    pub fn cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_msm_drm_c0_cpumask_test_cpu"]
    pub fn cpumask_test_cpu(cpu: i32, cpumask: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_cpumask_weight"]
    pub fn cpumask_weight(srcp: *const cpumask) -> u32;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_msm_drm_c0_div_s64"]
    pub fn div_s64(dividend: i64, divisor: i32) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_div_s64_rem"]
    pub fn div_s64_rem(dividend: i64, divisor: i32, remainder: *mut i32) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_div_u64"]
    pub fn div_u64(dividend: u64, divisor: u32) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_div_u64_rem"]
    pub fn div_u64_rem(dividend: u64, divisor: u32, remainder: *mut u32) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_header_get_parity"]
    pub fn dp_header_get_parity(data: u32) -> u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_link_bit_depth_to_bpp"]
    pub fn dp_link_bit_depth_to_bpp(tbd: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_link_get_phy_test_pattern"]
    pub fn dp_link_get_phy_test_pattern(phy_test_pattern_sel: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_link_get_test_name"]
    pub fn dp_link_get_test_name(test_requested: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_parser_pm_name"]
    pub fn dp_parser_pm_name(module: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_phy_aux_config_type_to_string"]
    pub fn dp_phy_aux_config_type_to_string(cfg_type: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_pll_get_revision"]
    pub fn dp_pll_get_revision(rev: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_usbpd_get"]
    pub fn dp_usbpd_get(dev: *mut device, cb: *mut dp_hpd_cb) -> *mut dp_hpd;
    #[link_name = "__kabi_wrap_msm_drm_c0_dp_usbpd_put"]
    pub fn dp_usbpd_put(pd: *mut dp_hpd);
    pub fn drm_add_edid_modes(connector: *mut drm_connector, edid: *mut edid) -> i32;
    pub fn drm_add_modes_noedid(connector: *mut drm_connector, hdisplay: u32, vdisplay: u32) -> i32;
    pub fn drm_atomic_commit(state: *mut drm_atomic_commit) -> i32;
    pub fn drm_atomic_commit_alloc(dev: *mut drm_device) -> *mut drm_atomic_commit;
    pub fn drm_atomic_commit_clear(state: *mut drm_atomic_commit);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_commit_put"]
    pub fn drm_atomic_commit_put(state: *mut drm_atomic_commit);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_crtc_needs_modeset"]
    pub fn drm_atomic_crtc_needs_modeset(state: *const drm_crtc_state) -> bool;
    pub fn drm_atomic_get_connector_state(state: *mut drm_atomic_commit, connector: *mut drm_connector) -> *mut drm_connector_state;
    pub fn drm_atomic_get_crtc_state(state: *mut drm_atomic_commit, crtc: *mut drm_crtc) -> *mut drm_crtc_state;
    pub fn drm_atomic_get_mst_payload_state(state: *mut drm_dp_mst_topology_state, port: *mut drm_dp_mst_port) -> *mut drm_dp_mst_atomic_payload;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_get_new_connector_state"]
    pub fn drm_atomic_get_new_connector_state(state: *const drm_atomic_commit, connector: *mut drm_connector) -> *mut drm_connector_state;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_get_new_crtc_state"]
    pub fn drm_atomic_get_new_crtc_state(state: *const drm_atomic_commit, crtc: *mut drm_crtc) -> *mut drm_crtc_state;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_get_new_plane_state"]
    pub fn drm_atomic_get_new_plane_state(state: *const drm_atomic_commit, plane: *mut drm_plane) -> *mut drm_plane_state;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_get_old_connector_state"]
    pub fn drm_atomic_get_old_connector_state(state: *const drm_atomic_commit, connector: *mut drm_connector) -> *mut drm_connector_state;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_get_old_crtc_state"]
    pub fn drm_atomic_get_old_crtc_state(state: *const drm_atomic_commit, crtc: *mut drm_crtc) -> *mut drm_crtc_state;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_atomic_get_old_plane_state"]
    pub fn drm_atomic_get_old_plane_state(state: *const drm_atomic_commit, plane: *mut drm_plane) -> *mut drm_plane_state;
    pub fn drm_atomic_get_plane_state(state: *mut drm_atomic_commit, plane: *mut drm_plane) -> *mut drm_plane_state;
    pub fn drm_atomic_get_private_obj_state(state: *mut drm_atomic_commit, obj: *mut drm_private_obj) -> *mut drm_private_state;
    pub fn drm_atomic_helper_bridge_create_state(bridge: *mut drm_bridge) -> *mut drm_bridge_state;
    pub fn drm_atomic_helper_bridge_destroy_state(bridge: *mut drm_bridge, state: *mut drm_bridge_state);
    pub fn drm_atomic_helper_bridge_duplicate_state(bridge: *mut drm_bridge) -> *mut drm_bridge_state;
    pub fn drm_atomic_helper_check(dev: *mut drm_device, state: *mut drm_atomic_commit) -> i32;
    pub fn drm_atomic_helper_cleanup_planes(dev: *mut drm_device, old_state: *mut drm_atomic_commit);
    pub fn drm_atomic_helper_commit_duplicated_state(state: *mut drm_atomic_commit, ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_atomic_helper_disable_plane(plane: *mut drm_plane, ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_atomic_helper_duplicate_state(dev: *mut drm_device, ctx: *mut drm_modeset_acquire_ctx) -> *mut drm_atomic_commit;
    pub fn drm_atomic_helper_page_flip(crtc: *mut drm_crtc, fb: *mut drm_framebuffer, event: *mut drm_pending_vblank_event, flags: u32, ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_atomic_helper_set_config(set: *mut drm_mode_set, ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_atomic_helper_update_plane(plane: *mut drm_plane, crtc: *mut drm_crtc, fb: *mut drm_framebuffer, crtc_x: i32, crtc_y: i32, crtc_w: u32, crtc_h: u32, src_x: u32, src_y: u32, src_w: u32, src_h: u32, ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_atomic_private_obj_init(dev: *mut drm_device, obj: *mut drm_private_obj, funcs: *const drm_private_state_funcs) -> i32;
    pub fn drm_atomic_set_crtc_for_connector(conn_state: *mut drm_connector_state, crtc: *mut drm_crtc) -> i32;
    pub fn drm_atomic_set_crtc_for_plane(plane_state: *mut drm_plane_state, crtc: *mut drm_crtc) -> i32;
    pub fn drm_atomic_set_fb_for_plane(plane_state: *mut drm_plane_state, fb: *mut drm_framebuffer);
    pub fn drm_atomic_set_mode_for_crtc(state: *mut drm_crtc_state, mode: *const drm_display_mode) -> i32;
    pub fn drm_bridge_add(bridge: *mut drm_bridge);
    pub fn drm_bridge_attach(encoder: *mut drm_encoder, bridge: *mut drm_bridge, previous: *mut drm_bridge, flags: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_bridge_chain_get_first_bridge"]
    pub fn drm_bridge_chain_get_first_bridge(encoder: *mut drm_encoder) -> *mut drm_bridge;
    pub fn drm_bridge_chain_mode_set(bridge: *mut drm_bridge, mode: *const drm_display_mode, adjusted_mode: *const drm_display_mode);
    pub fn drm_bridge_remove(bridge: *mut drm_bridge);
    pub fn drm_connector_attach_encoder(connector: *mut drm_connector, encoder: *mut drm_encoder) -> i32;
    pub fn drm_connector_cleanup(connector: *mut drm_connector);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_connector_index"]
    pub fn drm_connector_index(connector: *const drm_connector) -> u32;
    pub fn drm_connector_init(dev: *mut drm_device, connector: *mut drm_connector, funcs: *const drm_connector_funcs, connector_type: i32) -> i32;
    pub fn drm_connector_list_iter_begin(dev: *mut drm_device, iter: *mut drm_connector_list_iter);
    pub fn drm_connector_list_iter_end(iter: *mut drm_connector_list_iter);
    pub fn drm_connector_list_iter_next(iter: *mut drm_connector_list_iter) -> *mut drm_connector;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_connector_lookup"]
    pub fn drm_connector_lookup(dev: *mut drm_device, file_priv: *mut drm_file, id: u32) -> *mut drm_connector;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_connector_mask"]
    pub fn drm_connector_mask(connector: *const drm_connector) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_connector_put"]
    pub fn drm_connector_put(connector: *mut drm_connector);
    pub fn drm_connector_unregister(connector: *mut drm_connector);
    pub fn drm_connector_update_edid_property(connector: *mut drm_connector, edid: *const edid) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_coredump_printer"]
    pub fn drm_coredump_printer(iter: *mut drm_print_iterator) -> drm_printer;
    pub fn drm_crtc_cleanup(crtc: *mut drm_crtc);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_crtc_find"]
    pub fn drm_crtc_find(dev: *mut drm_device, file_priv: *mut drm_file, id: u32) -> *mut drm_crtc;
    pub fn drm_crtc_handle_vblank(crtc: *mut drm_crtc) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_crtc_helper_add"]
    pub fn drm_crtc_helper_add(crtc: *mut drm_crtc, funcs: *const drm_crtc_helper_funcs);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_crtc_index"]
    pub fn drm_crtc_index(crtc: *const drm_crtc) -> u32;
    pub fn drm_crtc_init_with_planes(dev: *mut drm_device, crtc: *mut drm_crtc, primary: *mut drm_plane, cursor: *mut drm_plane, funcs: *const drm_crtc_funcs, name: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_crtc_mask"]
    pub fn drm_crtc_mask(crtc: *const drm_crtc) -> u32;
    pub fn drm_crtc_send_vblank_event(crtc: *mut drm_crtc, e: *mut drm_pending_vblank_event);
    pub fn drm_crtc_set_max_vblank_count(crtc: *mut drm_crtc, max_vblank_count: u32);
    pub fn drm_crtc_vblank_get(crtc: *mut drm_crtc) -> i32;
    pub fn drm_crtc_vblank_off(crtc: *mut drm_crtc);
    pub fn drm_crtc_vblank_on(crtc: *mut drm_crtc);
    pub fn drm_crtc_vblank_put(crtc: *mut drm_crtc);
    pub fn drm_crtc_wait_one_vblank(crtc: *mut drm_crtc) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_debug_enabled_raw"]
    pub fn drm_debug_enabled_raw(category: u32) -> bool;
    pub fn drm_detect_hdmi_monitor(edid: *const edid) -> bool;
    pub fn drm_detect_monitor_audio(edid: *const edid) -> bool;
    pub fn drm_dev_printk(dev: *const device, level: *const u8, format: *const u8, ...);
    pub fn drm_dp_add_payload_part1(mgr: *mut drm_dp_mst_topology_mgr, mst_state: *mut drm_dp_mst_topology_state, payload: *mut drm_dp_mst_atomic_payload) -> i32;
    pub fn drm_dp_add_payload_part2(mgr: *mut drm_dp_mst_topology_mgr, payload: *mut drm_dp_mst_atomic_payload) -> i32;
    pub fn drm_dp_atomic_find_time_slots(state: *mut drm_atomic_commit, mgr: *mut drm_dp_mst_topology_mgr, port: *mut drm_dp_mst_port, pbn: i32) -> i32;
    pub fn drm_dp_atomic_release_time_slots(state: *mut drm_atomic_commit, mgr: *mut drm_dp_mst_topology_mgr, port: *mut drm_dp_mst_port) -> i32;
    pub fn drm_dp_aux_register(aux: *mut drm_dp_aux) -> i32;
    pub fn drm_dp_aux_unregister(aux: *mut drm_dp_aux);
    pub fn drm_dp_bw_code_to_link_rate(link_bw: u8) -> i32;
    pub fn drm_dp_calc_pbn_mode(clock: i32, bpp: i32) -> i32;
    pub fn drm_dp_channel_eq_ok(link_status: *mut u8, lane_count: i32) -> bool;
    pub fn drm_dp_check_act_status(mgr: *mut drm_dp_mst_topology_mgr) -> i32;
    pub fn drm_dp_clock_recovery_ok(link_status: *mut u8, lane_count: i32) -> bool;
    pub fn drm_dp_dpcd_read(aux: *mut drm_dp_aux, offset: u32, buffer: *mut core::ffi::c_void, size: u64) -> i64;
    pub fn drm_dp_dpcd_read_link_status(aux: *mut drm_dp_aux, status: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_dp_dpcd_readb"]
    pub fn drm_dp_dpcd_readb(aux: *mut drm_dp_aux, offset: u32, valuep: *mut u8) -> i64;
    pub fn drm_dp_dpcd_write(aux: *mut drm_dp_aux, offset: u32, buffer: *mut core::ffi::c_void, size: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_dp_dpcd_writeb"]
    pub fn drm_dp_dpcd_writeb(aux: *mut drm_dp_aux, offset: u32, value: u8) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_dp_enhanced_frame_cap"]
    pub fn drm_dp_enhanced_frame_cap(dpcd: *mut u8) -> bool;
    pub fn drm_dp_get_adjust_request_pre_emphasis(link_status: *mut u8, lane: i32) -> u8;
    pub fn drm_dp_get_adjust_request_voltage(link_status: *mut u8, lane: i32) -> u8;
    pub fn drm_dp_link_rate_to_bw_code(link_rate: i32) -> u8;
    pub fn drm_dp_link_train_channel_eq_delay(aux: *const drm_dp_aux, dpcd: *mut u8);
    pub fn drm_dp_link_train_clock_recovery_delay(aux: *const drm_dp_aux, dpcd: *mut u8);
    pub fn drm_dp_lttpr_count(cap: *mut u8) -> i32;
    pub fn drm_dp_mst_atomic_check(state: *mut drm_atomic_commit) -> i32;
    pub fn drm_dp_mst_detect_port(connector: *mut drm_connector, ctx: *mut drm_modeset_acquire_ctx, mgr: *mut drm_dp_mst_topology_mgr, port: *mut drm_dp_mst_port) -> i32;
    pub fn drm_dp_mst_get_edid(connector: *mut drm_connector, mgr: *mut drm_dp_mst_topology_mgr, port: *mut drm_dp_mst_port) -> *mut edid;
    pub fn drm_dp_mst_get_port_malloc(port: *mut drm_dp_mst_port);
    pub fn drm_dp_mst_hpd_irq_handle_event(mgr: *mut drm_dp_mst_topology_mgr, esi: *const u8, ack: *mut u8, handled: *mut bool) -> i32;
    pub fn drm_dp_mst_hpd_irq_send_new_request(mgr: *mut drm_dp_mst_topology_mgr);
    pub fn drm_dp_mst_put_port_malloc(port: *mut drm_dp_mst_port);
    pub fn drm_dp_mst_topology_mgr_destroy(mgr: *mut drm_dp_mst_topology_mgr);
    pub fn drm_dp_mst_topology_mgr_init(mgr: *mut drm_dp_mst_topology_mgr, dev: *mut drm_device, aux: *mut drm_dp_aux, max_dpcd_transaction_bytes: i32, max_payloads: i32, conn_base_id: i32) -> i32;
    pub fn drm_dp_mst_topology_mgr_set_mst(mgr: *mut drm_dp_mst_topology_mgr, mst_state: bool) -> i32;
    pub fn drm_dp_mst_update_slots(mst_state: *mut drm_dp_mst_topology_state, link_encoding_cap: u8);
    pub fn drm_dp_read_lttpr_common_caps(aux: *mut drm_dp_aux, dpcd: *mut u8, caps: *mut u8) -> i32;
    pub fn drm_dp_remove_payload_part1(mgr: *mut drm_dp_mst_topology_mgr, mst_state: *mut drm_dp_mst_topology_state, payload: *mut drm_dp_mst_atomic_payload);
    pub fn drm_dp_send_power_updown_phy(mgr: *mut drm_dp_mst_topology_mgr, port: *mut drm_dp_mst_port, power_up: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_dp_tps3_supported"]
    pub fn drm_dp_tps3_supported(dpcd: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_dp_tps4_supported"]
    pub fn drm_dp_tps4_supported(dpcd: *mut u8) -> bool;
    pub fn drm_edid_duplicate(edid: *const edid) -> *mut edid;
    pub fn drm_encoder_cleanup(encoder: *mut drm_encoder);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_encoder_helper_add"]
    pub fn drm_encoder_helper_add(encoder: *mut drm_encoder, funcs: *const drm_encoder_helper_funcs);
    pub fn drm_encoder_init(dev: *mut drm_device, encoder: *mut drm_encoder, funcs: *const drm_encoder_funcs, encoder_type: i32, name: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_encoder_mask"]
    pub fn drm_encoder_mask(encoder: *const drm_encoder) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_fixp2int"]
    pub fn drm_fixp2int(a: i64) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_fixp2int_ceil"]
    pub fn drm_fixp2int_ceil(a: i64) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_fixp_div"]
    pub fn drm_fixp_div(a: i64, b: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_fixp_from_fraction"]
    pub fn drm_fixp_from_fraction(a: i64, b: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_fixp_mul"]
    pub fn drm_fixp_mul(a: i64, b: i64) -> i64;
    pub fn drm_format_info(format: u32) -> *const drm_format_info;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_framebuffer_get"]
    pub fn drm_framebuffer_get(fb: *mut drm_framebuffer);
    pub fn drm_framebuffer_lookup(dev: *mut drm_device, file_priv: *mut drm_file, id: u32) -> *mut drm_framebuffer;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_framebuffer_put"]
    pub fn drm_framebuffer_put(fb: *mut drm_framebuffer);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_framebuffer_read_refcount"]
    pub fn drm_framebuffer_read_refcount(fb: *const drm_framebuffer) -> u32;
    pub fn drm_framebuffer_remove(fb: *mut drm_framebuffer);
    pub fn drm_framebuffer_unregister_private(fb: *mut drm_framebuffer);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_gem_object_put"]
    pub fn drm_gem_object_put(obj: *mut drm_gem_object);
    pub fn drm_get_connector_status_name(status: u32) -> *const u8;
    pub fn drm_get_edid(connector: *mut drm_connector, adapter: *mut i2c_adapter) -> *mut edid;
    pub fn drm_get_format_info(dev: *mut drm_device, pixel_format: u32, modifier: u64) -> *const drm_format_info;
    pub fn drm_helper_hpd_irq_event(dev: *mut drm_device) -> bool;
    pub fn drm_helper_probe_single_connector_modes(connector: *mut drm_connector, maxX: u32, maxY: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_int2fixp"]
    pub fn drm_int2fixp(a: i32) -> i64;
    pub fn drm_kms_helper_hotplug_event(dev: *mut drm_device);
    pub fn drm_kms_helper_poll_disable(dev: *mut drm_device);
    pub fn drm_kms_helper_poll_enable(dev: *mut drm_device);
    pub fn drm_mode_config_reset(dev: *mut drm_device);
    pub fn drm_mode_convert_umode(dev: *mut drm_device, out: *mut drm_display_mode, r#in: *const drm_mode_modeinfo) -> i32;
    pub fn drm_mode_copy(dst: *mut drm_display_mode, src: *const drm_display_mode);
    pub fn drm_mode_create(dev: *mut drm_device) -> *mut drm_display_mode;
    pub fn drm_mode_create_dp_colorspace_property(connector: *mut drm_connector, supported_colorspaces: u32) -> i32;
    pub fn drm_mode_debug_printmodeline(mode: *const drm_display_mode);
    pub fn drm_mode_duplicate(dev: *mut drm_device, mode: *const drm_display_mode) -> *mut drm_display_mode;
    pub fn drm_mode_equal(mode1: *const drm_display_mode, mode2: *const drm_display_mode) -> bool;
    pub fn drm_mode_is_420_only(display: *const drm_display_info, mode: *const drm_display_mode) -> bool;
    pub fn drm_mode_match(mode1: *const drm_display_mode, mode2: *const drm_display_mode, match_flags: u32) -> bool;
    pub fn drm_mode_probed_add(connector: *mut drm_connector, mode: *mut drm_display_mode);
    pub fn drm_mode_set_crtcinfo(p: *mut drm_display_mode, adjust_flags: i32);
    pub fn drm_mode_set_name(mode: *mut drm_display_mode);
    pub fn drm_mode_vrefresh(mode: *const drm_display_mode) -> i32;
    pub fn drm_modeset_acquire_fini(ctx: *mut drm_modeset_acquire_ctx);
    pub fn drm_modeset_acquire_init(ctx: *mut drm_modeset_acquire_ctx, flags: u32);
    pub fn drm_modeset_backoff(ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_modeset_drop_locks(ctx: *mut drm_modeset_acquire_ctx);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_modeset_is_locked"]
    pub fn drm_modeset_is_locked(lock: *mut drm_modeset_lock) -> bool;
    pub fn drm_modeset_lock_all(dev: *mut drm_device);
    pub fn drm_modeset_lock_all_ctx(dev: *mut drm_device, ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_modeset_unlock_all(dev: *mut drm_device);
    pub fn drm_object_attach_property(obj: *mut drm_mode_object, property: *mut drm_property, init_val: u64);
    pub fn drm_object_property_set_value(obj: *mut drm_mode_object, property: *mut drm_property, val: u64) -> i32;
    pub fn drm_panel_add(panel: *mut drm_panel);
    pub fn drm_panel_remove(panel: *mut drm_panel);
    pub fn drm_plane_cleanup(plane: *mut drm_plane);
    pub fn drm_plane_create_rotation_property(plane: *mut drm_plane, rotation: u32, supported_rotations: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_plane_find"]
    pub fn drm_plane_find(dev: *mut drm_device, file_priv: *mut drm_file, id: u32) -> *mut drm_plane;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_plane_helper_add"]
    pub fn drm_plane_helper_add(plane: *mut drm_plane, funcs: *const drm_plane_helper_funcs);
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_plane_index"]
    pub fn drm_plane_index(plane: *const drm_plane) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_drm_plane_mask"]
    pub fn drm_plane_mask(plane: *const drm_plane) -> u32;
    pub fn drm_printf(p: *mut drm_printer, f: *const u8, ...);
    pub fn drm_property_blob_put(blob: *mut drm_property_blob);
    pub fn drm_property_create(dev: *mut drm_device, flags: u32, name: *const u8, num_values: i32) -> *mut drm_property;
    pub fn drm_property_create_bitmask(dev: *mut drm_device, flags: u32, name: *const u8, props: *const drm_prop_enum_list, num_props: i32, supported_bits: u64) -> *mut drm_property;
    pub fn drm_property_create_blob(dev: *mut drm_device, length: u64, data: *const core::ffi::c_void) -> *mut drm_property_blob;
    pub fn drm_property_create_enum(dev: *mut drm_device, flags: u32, name: *const u8, props: *const drm_prop_enum_list, num_values: i32) -> *mut drm_property;
    pub fn drm_property_create_range(dev: *mut drm_device, flags: u32, name: *const u8, min: u64, max: u64) -> *mut drm_property;
    pub fn drm_property_lookup_blob(dev: *mut drm_device, id: u32) -> *mut drm_property_blob;
    pub fn drm_rotation_simplify(rotation: u32, supported_rotations: u32) -> u32;
    pub fn drm_set_preferred_mode(connector: *mut drm_connector, hpref: i32, vpref: i32);
    pub fn drm_universal_plane_init(dev: *mut drm_device, plane: *mut drm_plane, possible_crtcs: u32, funcs: *const drm_plane_funcs, formats: *const u32, format_count: u32, format_modifiers: *const u64, r#type: u32, name: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_h_active_dce"]
    pub fn dsi_h_active_dce(mode: *mut dsi_mode_info) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_h_total_dce"]
    pub fn dsi_h_total_dce(mode: *mut dsi_mode_info) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_is_type_cphy"]
    pub fn dsi_is_type_cphy(cfg: *mut dsi_host_common_cfg) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_panel_acquire_panel_lock"]
    pub fn dsi_panel_acquire_panel_lock(panel: *mut dsi_panel);
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_panel_initialized"]
    pub fn dsi_panel_initialized(panel: *mut dsi_panel) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_panel_is_type_oled"]
    pub fn dsi_panel_is_type_oled(panel: *mut dsi_panel) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_panel_release_panel_lock"]
    pub fn dsi_panel_release_panel_lock(panel: *mut dsi_panel);
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_panel_ulps_feature_enabled"]
    pub fn dsi_panel_ulps_feature_enabled(panel: *mut dsi_panel) -> bool;
    pub fn dsi_parser_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn dsi_parser_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn dsi_parser_dbg_init(parser: *mut core::ffi::c_void, parent_dir: *mut dentry) -> i32;
    pub fn dsi_parser_get(dev: *mut device) -> *mut core::ffi::c_void;
    pub fn dsi_parser_get_head_node(r#in: *mut core::ffi::c_void, data: *const u8, size: u32) -> *mut core::ffi::c_void;
    pub fn dsi_parser_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    pub fn dsi_parser_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    pub fn dsi_parser_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_pixel_format_to_bpp"]
    pub fn dsi_pixel_format_to_bpp(fmt: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_dsi_rect_is_equal"]
    pub fn dsi_rect_is_equal(r1: *mut dsi_rect, r2: *mut dsi_rect) -> bool;
    pub fn dwc3_msm_set_dp_mode(dev: *mut device, dp_connected: bool, lanes: i32, orientation: i32, svid: u16, pin_assign: i32, hpd_state: i32, hpd_irq: i32) -> i32;
    pub fn fd_install(fd: u32, file: *mut file);
    #[link_name = "__kabi_wrap_msm_drm_c0_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_fls"]
    pub fn fls(x: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_fls64"]
    pub fn fls64(x: u64) -> i32;
    pub fn generic_handle_irq(irq: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn get_cpu_device(cpu: u32) -> *mut device;
    #[link_name = "__kabi_wrap_msm_drm_c0_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_msm_drm_c0_get_ddic_mode_name"]
    pub fn get_ddic_mode_name(ddic_mode: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_get_disp_id_name"]
    pub fn get_disp_id_name(disp_id: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_get_disp_intf_type_name"]
    pub fn get_disp_intf_type_name(intf_type: i32) -> *const u8;
    pub fn get_display_power_mode_name(power_mode: i32) -> *mut u8;
    pub fn get_hw_country_version() -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_get_jiffies_64"]
    pub fn get_jiffies_64() -> u64;
    pub fn get_random_bytes(buf: *mut core::ffi::c_void, len: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_get_sde_rsc_current_state"]
    pub fn get_sde_rsc_current_state(rsc_index: i32) -> u32;
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    pub fn gh_irq_accept(label: u32, irq: i32, r#type: i32) -> i32;
    pub fn gh_irq_lend_notify(label: u32) -> i32;
    pub fn gh_irq_lend_v2(label: u32, name: u32, hw_irq: i32, cb_handle: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, u32)>, data: *mut core::ffi::c_void) -> i32;
    pub fn gh_irq_reclaim(label: u32) -> i32;
    pub fn gh_irq_release(label: u32) -> i32;
    pub fn gh_irq_release_notify(label: u32) -> i32;
    pub fn gh_irq_wait_for_lend_v2(label: u32, name: u32, on_lend: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, u32)>, data: *mut core::ffi::c_void) -> i32;
    pub fn gh_mem_notifier_register(tag: u32, notif_handler: Option<unsafe extern "C" fn(u32, u64, *mut core::ffi::c_void, *mut core::ffi::c_void)>, data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn gh_mem_notifier_unregister(cookie: *mut core::ffi::c_void);
    pub fn gh_msgq_recv(msgq_client_desc: *mut core::ffi::c_void, buff: *mut core::ffi::c_void, buff_size: u64, recv_size: *mut u64, flags: u64) -> i32;
    pub fn gh_msgq_register(label: i32) -> *mut core::ffi::c_void;
    pub fn gh_msgq_send(msgq_client_desc: *mut core::ffi::c_void, buff: *mut core::ffi::c_void, size: u64, flags: u64) -> i32;
    pub fn gh_msgq_unregister(msgq_client_desc: *mut core::ffi::c_void) -> i32;
    pub fn gh_rm_mem_accept(handle: u32, mem_type: u8, trans_type: u8, flags: u32, label: u32, acl_desc: *mut gh_acl_desc, sgl_desc: *mut gh_sgl_desc, mem_attr_desc: *mut gh_mem_attr_desc, map_vmid: u16) -> *mut gh_sgl_desc;
    pub fn gh_rm_mem_notify(handle: u32, flags: u8, mem_info_tag: u32, vmid_desc: *mut gh_notify_vmid_desc) -> i32;
    pub fn gh_rm_mem_release(handle: u32, flags: u8) -> i32;
    pub fn ghd_rm_get_vmid(vm_name: u32, vmid: *mut u16) -> i32;
    pub fn ghd_rm_mem_lend(mem_type: u8, flags: u8, label: u32, acl_desc: *mut gh_acl_desc, sgl_desc: *mut gh_sgl_desc, mem_attr_desc: *mut gh_mem_attr_desc, handle: *mut u32) -> i32;
    pub fn ghd_rm_mem_reclaim(handle: u32, flags: u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_gpio_get_value_cansleep"]
    pub fn gpio_get_value_cansleep(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_gpio_set_value"]
    pub fn gpio_set_value(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_msm_drm_c0_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    pub fn handle_level_irq(desc: *mut irq_desc);
    pub fn hdcp1_deinit(data: *mut core::ffi::c_void);
    pub fn hdcp1_feature_supported(data: *mut core::ffi::c_void) -> bool;
    pub fn hdcp1_init() -> *mut core::ffi::c_void;
    pub fn hdcp1_ops_notify(data: *mut core::ffi::c_void, topology: *mut core::ffi::c_void, is_authenticated: bool) -> i32;
    pub fn hdcp1_set_enc(data: *mut core::ffi::c_void, enable: bool) -> i32;
    pub fn hdcp1_start(data: *mut core::ffi::c_void, aksv_msb: *mut u32, aksv_lsb: *mut u32) -> i32;
    pub fn hdcp1_stop(data: *mut core::ffi::c_void);
    pub fn hdcp2_app_comm(ctx: *mut core::ffi::c_void, cmd: u32, app_data: *mut hdcp2_app_data) -> i32;
    pub fn hdcp2_close_stream(ctx: *mut core::ffi::c_void, stream_id: u32) -> i32;
    pub fn hdcp2_deinit(ctx: *mut core::ffi::c_void);
    pub fn hdcp2_feature_supported(ctx: *mut core::ffi::c_void) -> bool;
    pub fn hdcp2_force_encryption(ctx: *mut core::ffi::c_void, enable: u32) -> i32;
    pub fn hdcp2_init(device_type: u32) -> *mut core::ffi::c_void;
    pub fn hdcp2_open_stream(ctx: *mut core::ffi::c_void, vc_payload_id: u8, stream_number: u8, stream_id: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_hdcp_transport_cmd_to_str"]
    pub fn hdcp_transport_cmd_to_str(cmd: u32) -> *const u8;
    pub fn hdmi_connector_atomic_check(connector: *mut drm_connector, display: *mut core::ffi::c_void, a_state: *mut drm_atomic_commit) -> i32;
    pub fn hdmi_connector_config_hdr(connector: *mut drm_connector, display: *mut core::ffi::c_void, c_state: *mut sde_connector_state) -> i32;
    pub fn hdmi_connector_detect(conn: *mut drm_connector, force: bool, display: *mut core::ffi::c_void) -> u32;
    pub fn hdmi_connector_get_info(connector: *mut drm_connector, info: *mut msm_display_info, data: *mut core::ffi::c_void) -> i32;
    pub fn hdmi_connector_get_mode_info(connector: *mut drm_connector, drm_mode: *const drm_display_mode, sub_mode: *mut msm_sub_mode, mode_info: *mut msm_mode_info, display: *mut core::ffi::c_void, avail_res: *const msm_resource_caps_info) -> i32;
    pub fn hdmi_connector_get_modes(connector: *mut drm_connector, display: *mut core::ffi::c_void, avail_res: *const msm_resource_caps_info) -> i32;
    pub fn hdmi_connector_install_properties(display: *mut core::ffi::c_void, conn: *mut drm_connector) -> i32;
    pub fn hdmi_connector_mode_valid(connector: *mut drm_connector, mode: *mut drm_display_mode, display: *mut core::ffi::c_void, avail_res: *const msm_resource_caps_info) -> i32;
    pub fn hdmi_connector_post_init(connector: *mut drm_connector, display: *mut core::ffi::c_void) -> i32;
    pub fn hdmi_connector_post_open(connector: *mut drm_connector, display: *mut core::ffi::c_void);
    pub fn hdmi_connector_set_colorspace(connector: *mut drm_connector, display: *mut core::ffi::c_void) -> i32;
    pub fn hdmi_connector_set_info_blob(connector: *mut drm_connector, info: *mut core::ffi::c_void, display: *mut core::ffi::c_void, mode_info: *mut msm_mode_info) -> i32;
    pub fn hdmi_connector_update_pps(connector: *mut drm_connector, pps_cmd: *mut u8, display: *mut core::ffi::c_void) -> i32;
    pub fn hdmi_display_get_displays(dev: *mut drm_device, displays: *mut *mut core::ffi::c_void, count: i32) -> i32;
    pub fn hdmi_display_get_num_of_displays(dev: *mut drm_device) -> i32;
    pub fn hdmi_drm_bridge_deinit(data: *mut core::ffi::c_void);
    pub fn hdmi_drm_bridge_init(data: *mut core::ffi::c_void, encoder: *mut drm_encoder, max_mixer_count: u32, max_dsc_count: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_hweight_long"]
    pub fn hweight_long(w: u64) -> u64;
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    pub fn input_close_device(arg0: *mut input_handle);
    pub fn input_open_device(arg0: *mut input_handle) -> i32;
    pub fn input_register_handle(arg0: *mut input_handle) -> i32;
    pub fn input_register_handler(arg0: *mut input_handler) -> i32;
    pub fn input_unregister_handle(arg0: *mut input_handle);
    pub fn input_unregister_handler(arg0: *mut input_handler);
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    pub fn is_aod_and_panel_initialized(panel: *mut dsi_panel) -> bool;
    pub fn is_backlight_set_skip(panel: *mut dsi_panel, bl_lvl: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_cac_supported"]
    pub fn is_cac_supported(sde_cfg: *mut sde_mdss_cfg) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_gdsc_disabled"]
    pub fn is_gdsc_disabled(pll: *mut dp_pll) -> bool;
    pub fn is_hbm_fod_on(panel: *mut dsi_panel) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_lane_count_valid"]
    pub fn is_lane_count_valid(lane_count: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_link_rate_valid"]
    pub fn is_link_rate_valid(bw_code: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_qseed3_rev_qseed3lite"]
    pub fn is_qseed3_rev_qseed3lite(sde_cfg: *mut sde_mdss_cfg) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_sde_rsc_available"]
    pub fn is_sde_rsc_available(rsc_index: i32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_use_nt37802_dsc_config"]
    pub fn is_use_nt37802_dsc_config(mi_panel_id: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_use_nt37802_dsc_config_o11u"]
    pub fn is_use_nt37802_dsc_config_o11u(mi_panel_id: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_is_use_nvt_dsc_config"]
    pub fn is_use_nvt_dsc_config(mi_panel_id: u64) -> bool;
    pub fn kobject_uevent_env(kobj: *mut kobject, action: u32, envp: *mut *mut u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_kref_get"]
    pub fn kref_get(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_drm_c0_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_drm_c0_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    pub fn kthread_cancel_delayed_work_sync(work: *mut kthread_delayed_work) -> bool;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_delayed_work_timer_fn(t: *mut timer_list);
    pub fn kthread_flush_work(work: *mut kthread_work);
    pub fn kthread_flush_worker(worker: *mut kthread_worker);
    pub fn kthread_mod_delayed_work(worker: *mut kthread_worker, dwork: *mut kthread_delayed_work, delay: u64) -> bool;
    pub fn kthread_park(k: *mut task_struct) -> i32;
    pub fn kthread_parkme();
    pub fn kthread_queue_delayed_work(worker: *mut kthread_worker, dwork: *mut kthread_delayed_work, delay: u64) -> bool;
    pub fn kthread_queue_work(worker: *mut kthread_worker, work: *mut kthread_work) -> bool;
    pub fn kthread_should_park() -> bool;
    pub fn kthread_should_stop() -> bool;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    pub fn kthread_unpark(k: *mut task_struct);
    #[link_name = "__kabi_wrap_msm_drm_c0_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c0_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c0_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c0_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c0_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_list_move_tail"]
    pub fn list_move_tail(list: *mut list_head, head: *mut list_head);
    pub fn list_sort(r#priv: *mut core::ffi::c_void, head: *mut list_head, cmp: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const list_head, *const list_head) -> i32>);
    #[link_name = "__kabi_wrap_msm_drm_c0_list_splice"]
    pub fn list_splice(list: *const list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c0_local_clock"]
    pub fn local_clock() -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mi_disp_feature_attach_display(display: *mut core::ffi::c_void, disp_id: i32, intf_type: i32) -> i32;
    pub fn mi_disp_feature_deinit();
    pub fn mi_disp_feature_event_notify_by_type(disp_id: i32, r#type: u32, len: u32, val: u64) -> i32;
    pub fn mi_disp_feature_init() -> i32;
    pub fn mi_disp_feature_sysfs_notify(disp_id: i32, sysfs_node: i32);
    pub fn mi_disp_lhbm_fod_allow_tx_lhbm(display: *mut dsi_display, enable: bool) -> i32;
    pub fn mi_disp_lhbm_fod_enabled(panel: *mut dsi_panel) -> bool;
    pub fn mi_dsi_display_esd_irq_ctrl(display: *mut dsi_display, enable: bool) -> i32;
    pub fn mi_dsi_display_ramdump_support() -> bool;
    pub fn mi_dsi_display_read_panel_build_id(display: *mut dsi_display) -> i32;
    pub fn mi_dsi_display_wakeup_pending_doze_work(display: *mut dsi_display);
    pub fn mi_dsi_panel_auto_limit_by_dbv(panel: *mut dsi_panel, bl_lvl: u32) -> i32;
    pub fn mi_dsi_panel_csc_by_temper_comp(panel: *mut dsi_panel, temp_val: i32) -> i32;
    pub fn mi_dsi_panel_csc_by_temper_comp_locked(panel: *mut dsi_panel, temp_val: i32) -> i32;
    pub fn mi_dsi_panel_dvb_demura_compensate(panel: *mut dsi_panel, bl_lvl: u32) -> i32;
    pub fn mi_dsi_panel_gamma_by_temper_comp_locked(panel: *mut dsi_panel, temp_val: i32) -> i32;
    pub fn mi_dsi_panel_init(panel: *mut dsi_panel) -> i32;
    pub fn mi_dsi_panel_nova_csc_by_temper_comp_locked(panel: *mut dsi_panel, temp_val: i32) -> i32;
    pub fn mi_dsi_panel_parse_cmd_sets_update(panel: *mut dsi_panel, mode: *mut dsi_display_mode) -> i32;
    pub fn mi_dsi_panel_parse_dc_fps_config(panel: *mut dsi_panel, mode: *mut dsi_display_mode) -> i32;
    pub fn mi_dsi_panel_parse_esd_gpio_config(panel: *mut dsi_panel) -> i32;
    pub fn mi_dsi_panel_parse_sub_timing(mi_mode: *mut mi_mode_info, utils: *mut dsi_parser_utils) -> i32;
    pub fn mi_dsi_panel_pre_init(panel: *mut dsi_panel) -> i32;
    pub fn mi_dsi_panel_set_brightness_clone(panel: *mut dsi_panel, brightness_clone: u32) -> i32;
    pub fn mi_dsi_panel_set_dc_mode(panel: *mut dsi_panel, enable: bool) -> i32;
    pub fn mi_dsi_panel_set_dc_mode_locked(panel: *mut dsi_panel, enable: bool) -> i32;
    pub fn mi_dsi_panel_set_doze_brightness(panel: *mut dsi_panel, doze_brightness: u32) -> i32;
    pub fn mi_dsi_panel_set_nolp_locked(panel: *mut dsi_panel) -> i32;
    pub fn mi_dsi_panel_set_round_corner_locked(panel: *mut dsi_panel, enable: bool) -> i32;
    pub fn mi_dsi_panel_update_gamma_param(panel: *mut dsi_panel, cmd_update_index: u32, r#type: u32) -> i32;
    pub fn mi_dsi_panel_update_ic_dimming_by_bl(panel: *mut dsi_panel, bl_lvl: u32);
    pub fn mi_dsi_panel_update_last_bl_level(panel: *mut dsi_panel, brightness: i32);
    pub fn mi_dsi_panel_update_mafr_status(panel: *mut dsi_panel, roi: *mut dsi_rect) -> i32;
    pub fn mi_dsi_panel_write_cmd_set(panel: *mut dsi_panel, cmd_sets: *mut dsi_panel_cmd_set) -> i32;
    pub fn mi_dsi_print_register_value_log(panel: *mut dsi_panel, cmd: *mut dsi_cmd_desc) -> i32;
    pub fn mi_dsi_pwr_enable_vregs(regs: *mut dsi_regulator_info, enable: bool, index: i32) -> i32;
    pub fn mi_dsi_set_switch_cmd_before(panel: *mut dsi_panel, fps_mode: i32) -> i32;
    pub fn mi_dsi_update_switch_cmd_O3(panel: *mut dsi_panel, cmd_update_index: u32, index: u32) -> i32;
    pub fn mi_get_disp_id(display_type: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_mi_get_panel_id"]
    pub fn mi_get_panel_id(mi_panel_id: u64) -> u32;
    pub fn mi_get_panel_id_by_dsi_panel(panel: *mut dsi_panel) -> u32;
    pub fn mi_get_primary_dsi_display() -> *mut dsi_display;
    #[link_name = "__kabi_wrap_msm_drm_c0_mi_get_register_log_mask"]
    pub fn mi_get_register_log_mask(reg_val: u8) -> u32;
    pub fn mi_sde_connector_flat_fence(connector: *mut drm_connector) -> i32;
    pub fn mi_sde_connector_install_properties(c_conn: *mut sde_connector) -> i32;
    pub fn mi_sde_connector_register_esd_irq(c_conn: *mut sde_connector) -> i32;
    pub fn mi_sde_connector_state_get_mi_mode_info(conn_state: *mut drm_connector_state, mode_info: *mut mi_mode_info) -> i32;
    pub fn mi_sde_encoder_save_vsync_info(phys_enc: *mut sde_encoder_phys);
    pub fn mipi_dsi_create_packet(packet: *mut mipi_dsi_packet, msg: *const mipi_dsi_msg) -> i32;
    pub fn mipi_dsi_dcs_set_display_brightness(dsi: *mut mipi_dsi_device, brightness: u16) -> i32;
    pub fn mipi_dsi_dcs_set_tear_off_multi(ctx: *mut mipi_dsi_multi_context);
    pub fn mipi_dsi_dcs_write(dsi: *mut mipi_dsi_device, cmd: u8, data: *const core::ffi::c_void, len: u64) -> i64;
    pub fn mipi_dsi_host_register(host: *mut mipi_dsi_host) -> i32;
    pub fn mipi_dsi_host_unregister(host: *mut mipi_dsi_host);
    #[link_name = "__kabi_wrap_msm_drm_c0_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_atomic_flush_display_threads(r#priv: *mut msm_drm_private);
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_atomic_needs_modeset"]
    pub fn msm_atomic_needs_modeset(state: *mut drm_crtc_state, conn_state: *mut drm_connector_state) -> bool;
    pub fn msm_ext_disp_deregister_intf(pdev: *mut platform_device, init_data: *mut msm_ext_disp_init_data) -> i32;
    pub fn msm_ext_disp_register_intf(pdev: *mut platform_device, init_data: *mut msm_ext_disp_init_data) -> i32;
    pub fn msm_framebuffer_bo(fb: *mut drm_framebuffer, plane: i32) -> *mut drm_gem_object;
    pub fn msm_framebuffer_cleanup(fb: *mut drm_framebuffer, aspace: *mut msm_gem_address_space);
    pub fn msm_framebuffer_format(fb: *mut drm_framebuffer) -> *const msm_format;
    pub fn msm_framebuffer_get_cache_hint(fb: *mut drm_framebuffer, flags: *mut u32, rd_type: *mut u32, wr_type: *mut u32) -> i32;
    pub fn msm_framebuffer_init(dev: *mut drm_device, mode_cmd: *const drm_mode_fb_cmd2, bos: *mut *mut drm_gem_object) -> *mut drm_framebuffer;
    pub fn msm_framebuffer_iova(fb: *mut drm_framebuffer, aspace: *mut msm_gem_address_space, plane: i32) -> u32;
    pub fn msm_framebuffer_phys(fb: *mut drm_framebuffer, plane: i32) -> u32;
    pub fn msm_framebuffer_prepare(fb: *mut drm_framebuffer, aspace: *mut msm_gem_address_space) -> i32;
    pub fn msm_framebuffer_set_cache_hint(fb: *mut drm_framebuffer, flags: u32, rd_type: u32, wr_type: u32) -> i32;
    pub fn msm_gem_address_space_put(aspace: *mut msm_gem_address_space);
    pub fn msm_gem_address_space_register_cb(aspace: *mut msm_gem_address_space, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, cb_data: *mut core::ffi::c_void) -> i32;
    pub fn msm_gem_address_space_unregister_cb(aspace: *mut msm_gem_address_space, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, cb_data: *mut core::ffi::c_void) -> i32;
    pub fn msm_gem_aspace_domain_attach_detach_update(aspace: *mut msm_gem_address_space, is_detach: bool);
    pub fn msm_gem_free_object(obj: *mut drm_gem_object);
    pub fn msm_gem_get_aspace_device(aspace: *mut msm_gem_address_space) -> *mut device;
    pub fn msm_gem_get_buffer(gem: *mut drm_gem_object, dev: *mut drm_device, fb: *mut drm_framebuffer, align_size: u32) -> i32;
    pub fn msm_gem_get_iova(obj: *mut drm_gem_object, aspace: *mut msm_gem_address_space, iova: *mut u64) -> i32;
    pub fn msm_gem_get_vaddr(obj: *mut drm_gem_object) -> *mut core::ffi::c_void;
    pub fn msm_gem_new(dev: *mut drm_device, size: u32, flags: u32) -> *mut drm_gem_object;
    pub fn msm_gem_put_buffer(gem: *mut drm_gem_object);
    pub fn msm_gem_put_iova(obj: *mut drm_gem_object, aspace: *mut msm_gem_address_space);
    pub fn msm_gem_put_vaddr(obj: *mut drm_gem_object);
    pub fn msm_gem_smmu_address_space_create(dev: *mut drm_device, mmu: *mut msm_mmu, name: *const u8) -> *mut msm_gem_address_space;
    pub fn msm_gem_smmu_address_space_get(dev: *mut drm_device, domain: u32) -> *mut msm_gem_address_space;
    pub fn msm_gem_sync(obj: *mut drm_gem_object);
    pub fn msm_gem_vunmap(obj: *mut drm_gem_object, subclass: u32);
    pub fn msm_get_dsc_count(r#priv: *mut msm_drm_private, hdisplay: u32, num_dsc: *mut u32) -> i32;
    pub fn msm_get_mixer_count(r#priv: *mut msm_drm_private, mode: *const drm_display_mode, res: *const msm_resource_caps_info, num_lm: *mut u32) -> i32;
    pub fn msm_get_phys_addr(pdev: *mut platform_device, name: *const u8) -> u64;
    pub fn msm_get_src_bpc(chroma_format: i32, bpc: i32) -> i32;
    pub fn msm_gpio_get_pin_address(gpio: u32, res: *mut resource) -> bool;
    pub fn msm_hw_fence_register_error_cb(client_handle: *mut core::ffi::c_void, cb: Option<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>, data: *mut core::ffi::c_void) -> i32;
    pub fn msm_hw_fence_update_txq_error(client_handle: *mut core::ffi::c_void, handle: u64, error: u32, update_flags: u32) -> i32;
    pub fn msm_iomap_size(pdev: *mut platform_device, name: *const u8) -> u64;
    pub fn msm_ioremap(pdev: *mut platform_device, name: *const u8, dbgname: *const u8) -> *mut core::ffi::c_void;
    pub fn msm_iounmap(pdev: *mut platform_device, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_bpp_switch"]
    pub fn msm_is_mode_bpp_switch(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_dynamic_fps"]
    pub fn msm_is_mode_dynamic_fps(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_seamless"]
    pub fn msm_is_mode_seamless(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_seamless_dms"]
    pub fn msm_is_mode_seamless_dms(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_seamless_dyn_clk"]
    pub fn msm_is_mode_seamless_dyn_clk(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_seamless_poms"]
    pub fn msm_is_mode_seamless_poms(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_seamless_poms_to_cmd"]
    pub fn msm_is_mode_seamless_poms_to_cmd(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_seamless_poms_to_vid"]
    pub fn msm_is_mode_seamless_poms_to_vid(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_is_mode_seamless_vrr"]
    pub fn msm_is_mode_seamless_vrr(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_kms_init"]
    pub fn msm_kms_init(kms: *mut msm_kms, funcs: *const msm_kms_funcs);
    pub fn msm_mode_object_event_notify(obj: *mut drm_mode_object, dev: *mut drm_device, event: *mut drm_event, payload: *mut u8);
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_needs_vblank_pre_modeset"]
    pub fn msm_needs_vblank_pre_modeset(mode: *const msm_display_mode) -> bool;
    pub fn msm_property_alloc_state(info: *mut msm_property_info) -> *mut core::ffi::c_void;
    pub fn msm_property_atomic_get(info: *mut msm_property_info, property_state: *mut msm_property_state, property: *mut drm_property, val: *mut u64) -> i32;
    pub fn msm_property_atomic_set(info: *mut msm_property_info, property_state: *mut msm_property_state, property: *mut drm_property, val: u64) -> i32;
    pub fn msm_property_destroy(info: *mut msm_property_info);
    pub fn msm_property_destroy_state(info: *mut msm_property_info, state: *mut core::ffi::c_void, property_state: *mut msm_property_state);
    pub fn msm_property_duplicate_state(info: *mut msm_property_info, old_state: *mut core::ffi::c_void, state: *mut core::ffi::c_void, property_state: *mut msm_property_state, property_values: *mut msm_property_value);
    pub fn msm_property_get_blob(info: *mut msm_property_info, property_state: *mut msm_property_state, byte_len: *mut u64, property_idx: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_property_get_default"]
    pub fn msm_property_get_default(info: *mut msm_property_info, property_idx: u32) -> u64;
    pub fn msm_property_index(info: *mut msm_property_info, property: *mut drm_property) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_msm_property_index_to_drm_property"]
    pub fn msm_property_index_to_drm_property(info: *mut msm_property_info, property_idx: u32) -> *mut drm_property;
    pub fn msm_property_init(info: *mut msm_property_info, base: *mut drm_mode_object, dev: *mut drm_device, property_array: *mut *mut drm_property, property_data: *mut msm_property_data, property_count: u32, blob_count: u32, state_size: u32);
    pub fn msm_property_install_blob(info: *mut msm_property_info, name: *const u8, flags: i32, property_idx: u32);
    pub fn msm_property_install_enum(info: *mut msm_property_info, name: *const u8, flags: i32, is_bitmask: i32, values: *const drm_prop_enum_list, num_values: i32, init_idx: u32, property_idx: u32);
    pub fn msm_property_install_get_status(info: *mut msm_property_info) -> i32;
    pub fn msm_property_install_range(info: *mut msm_property_info, name: *const u8, flags: i32, min: u64, max: u64, init: u64, property_idx: u32);
    pub fn msm_property_install_volatile_enum(info: *mut msm_property_info, name: *const u8, flags: i32, is_bitmask: i32, values: *const drm_prop_enum_list, num_values: i32, init_idx: u32, property_idx: u32);
    pub fn msm_property_install_volatile_range(info: *mut msm_property_info, name: *const u8, flags: i32, min: u64, max: u64, init: u64, property_idx: u32);
    pub fn msm_property_is_dirty(info: *mut msm_property_info, property_state: *mut msm_property_state, property_idx: u32) -> bool;
    pub fn msm_property_pop_dirty(info: *mut msm_property_info, property_state: *mut msm_property_state) -> i32;
    pub fn msm_property_reset_state(info: *mut msm_property_info, state: *mut core::ffi::c_void, property_state: *mut msm_property_state, property_values: *mut msm_property_value);
    pub fn msm_property_set_blob(info: *mut msm_property_info, blob_reference: *mut *mut drm_property_blob, blob_data: *mut core::ffi::c_void, byte_len: u64, property_idx: u32) -> i32;
    pub fn msm_property_set_dirty(info: *mut msm_property_info, property_state: *mut msm_property_state, property_idx: i32) -> i32;
    pub fn msm_property_set_property(info: *mut msm_property_info, property_state: *mut msm_property_state, property_idx: u32, val: u64) -> i32;
    pub fn msm_register_fence_error_event(ddev: *mut drm_device, ops: *mut msm_fence_error_ops, priv_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn msm_smmu_new(dev: *mut device, domain: u32) -> *mut msm_mmu;
    pub fn nonseekable_open(inode: *mut inode, filp: *mut file) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_ns_to_ktime"]
    pub fn ns_to_ktime(ns: u64) -> i64;
    pub fn nvmem_cell_get(dev: *mut device, id: *const u8) -> *mut nvmem_cell;
    pub fn nvmem_cell_put(cell: *mut nvmem_cell);
    pub fn nvmem_cell_read(cell: *mut nvmem_cell, len: *mut u64) -> *mut core::ffi::c_void;
    pub fn panic(fmt: *const u8, ...);
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn pm_genpd_init(genpd: *mut generic_pm_domain, gov: *mut dev_power_governor, is_off: bool) -> i32;
    pub fn pm_genpd_remove(genpd: *mut generic_pm_domain) -> i32;
    pub fn pm_relax(dev: *mut device);
    pub fn pm_stay_awake(dev: *mut device);
    pub fn put_unused_fd(fd: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_pwm_config"]
    pub fn pwm_config(pwm: *mut pwm_device, duty_ns: i32, period_ns: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_pwm_disable"]
    pub fn pwm_disable(pwm: *mut pwm_device);
    #[link_name = "__kabi_wrap_msm_drm_c0_pwm_enable"]
    pub fn pwm_enable(pwm: *mut pwm_device) -> i32;
    pub fn qcom_clk_crmb_set_rate(clk: *mut clk, client_type: u32, client_idx: u32, nd_idx: u32, pwr_st: u32, ab_rate: u32, ib_rate: u32) -> i32;
    pub fn qcom_clk_set_flags(clk: *mut clk, flags: u64) -> i32;
    pub fn qcom_scm_mem_protect_sd_ctrl(devid: u32, mem_addr: u64, mem_size: u64, vmid: u32) -> i32;
    pub fn qtee_shmbridge_allocate_shm(size: u64, shm: *mut qtee_shm) -> i32;
    pub fn qtee_shmbridge_free_shm(shm: *mut qtee_shm);
    pub fn qtee_shmbridge_is_enabled() -> bool;
    pub fn rational_best_approximation(given_numerator: u64, given_denominator: u64, max_numerator: u64, max_denominator: u64, best_numerator: *mut u64, best_denominator: *mut u64);
    pub fn request_firmware_nowait(module: *mut module, uevent: bool, name: *const u8, device: *mut device, gfp: u32, context: *mut core::ffi::c_void, cont: Option<unsafe extern "C" fn(*const firmware, *mut core::ffi::c_void)>) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_conn_get_max_mode_width"]
    pub fn sde_conn_get_max_mode_width(conn: *mut drm_connector) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_backlight_lock"]
    pub fn sde_connector_backlight_lock(c_conn: *mut sde_connector, lock: bool);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_get_dnsc_blur_io_res"]
    pub fn sde_connector_get_dnsc_blur_io_res(state: *mut drm_connector_state, res: *mut sde_io_res);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_get_kms"]
    pub fn sde_connector_get_kms(conn: *mut drm_connector) -> *mut sde_kms;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_get_lp"]
    pub fn sde_connector_get_lp(connector: *mut drm_connector) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_get_old_topology_name"]
    pub fn sde_connector_get_old_topology_name(state: *mut drm_connector_state) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_get_topology_name"]
    pub fn sde_connector_get_topology_name(connector: *mut drm_connector) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_is_3d_merge_enabled"]
    pub fn sde_connector_is_3d_merge_enabled(conn_state: *mut drm_connector_state) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_is_dualpipe_3d_merge_enabled"]
    pub fn sde_connector_is_dualpipe_3d_merge_enabled(conn_state: *mut drm_connector_state) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_is_quadpipe_3d_merge_enabled"]
    pub fn sde_connector_is_quadpipe_3d_merge_enabled(conn_state: *mut drm_connector_state) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_panel_dead"]
    pub fn sde_connector_panel_dead(conn: *mut drm_connector) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_set_old_topology_name"]
    pub fn sde_connector_set_old_topology_name(state: *mut drm_connector_state, top: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_state_get_compression_info"]
    pub fn sde_connector_state_get_compression_info(conn_state: *mut drm_connector_state, comp_info: *mut msm_compression_info) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_connector_state_get_topology"]
    pub fn sde_connector_state_get_topology(conn_state: *mut drm_connector_state, topology: *mut msm_display_topology) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_atomic_check_has_modeset"]
    pub fn sde_crtc_atomic_check_has_modeset(state: *mut drm_atomic_commit, crtc: *mut drm_crtc) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_frame_pending"]
    pub fn sde_crtc_frame_pending(crtc: *mut drm_crtc) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_get_ai_scaler_io_res"]
    pub fn sde_crtc_get_ai_scaler_io_res(state: *mut drm_crtc_state);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_get_client_type"]
    pub fn sde_crtc_get_client_type(crtc: *mut drm_crtc) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_get_ds_io_res"]
    pub fn sde_crtc_get_ds_io_res(state: *mut drm_crtc_state, res: *mut sde_io_res);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_get_line_time"]
    pub fn sde_crtc_get_line_time(crtc: *mut drm_crtc) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_get_secure_level"]
    pub fn sde_crtc_get_secure_level(crtc: *mut drm_crtc, state: *mut drm_crtc_state) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_is_enabled"]
    pub fn sde_crtc_is_enabled(crtc: *mut drm_crtc) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_is_power_on_frame"]
    pub fn sde_crtc_is_power_on_frame(crtc: *mut drm_crtc) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_is_reset_required"]
    pub fn sde_crtc_is_reset_required(crtc: *mut drm_crtc) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_is_rt_client"]
    pub fn sde_crtc_is_rt_client(crtc: *mut drm_crtc, cstate: *mut drm_crtc_state) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_no_frame_in_progress"]
    pub fn sde_crtc_no_frame_in_progress(crtc: *mut drm_crtc) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_request_frame_reset"]
    pub fn sde_crtc_request_frame_reset(crtc: *mut drm_crtc, encoder: *mut drm_encoder) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_set_bpp"]
    pub fn sde_crtc_set_bpp(sde_crtc: *mut sde_crtc, src_bpp: i32, target_bpp: i32);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_set_needs_hw_reset"]
    pub fn sde_crtc_set_needs_hw_reset(crtc: *mut drm_crtc);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_crtc_state_in_clone_mode"]
    pub fn sde_crtc_state_in_clone_mode(encoder: *mut drm_encoder, state: *mut drm_crtc_state) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_check_ctl_done_support"]
    pub fn sde_encoder_check_ctl_done_support(drm_enc: *mut drm_encoder) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_get_cesta_client"]
    pub fn sde_encoder_get_cesta_client(drm_enc: *mut drm_encoder) -> *mut sde_cesta_client;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_get_dfps_maxfps"]
    pub fn sde_encoder_get_dfps_maxfps(drm_enc: *mut drm_encoder) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_get_kms"]
    pub fn sde_encoder_get_kms(drm_enc: *mut drm_encoder) -> *mut sde_kms;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_get_pclk_factor"]
    pub fn sde_encoder_get_pclk_factor(drm_enc: *mut drm_encoder) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_has_dpu_ctl_op_sync"]
    pub fn sde_encoder_has_dpu_ctl_op_sync(drm_enc: *mut drm_encoder) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_helper_flush_in_sync_mode"]
    pub fn sde_encoder_helper_flush_in_sync_mode(phys_enc: *mut sde_encoder_phys) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_helper_get_3d_blend_mode"]
    pub fn sde_encoder_helper_get_3d_blend_mode(phys_enc: *mut sde_encoder_phys) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_helper_get_ctl_flush"]
    pub fn sde_encoder_helper_get_ctl_flush(phys_enc: *mut sde_encoder_phys) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_in_video_psr"]
    pub fn sde_encoder_in_video_psr(drm_enc: *mut drm_encoder) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_is_loopback_display"]
    pub fn sde_encoder_is_loopback_display(drm_enc: *mut drm_encoder) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_is_widebus_enabled"]
    pub fn sde_encoder_is_widebus_enabled(drm_enc: *mut drm_encoder) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_master_in_solo_mode"]
    pub fn sde_encoder_master_in_solo_mode(phys_enc: *mut sde_encoder_phys) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_phys_has_role_master_dpu_master_intf"]
    pub fn sde_encoder_phys_has_role_master_dpu_master_intf(phys_enc: *mut sde_encoder_phys) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_phys_has_role_slave_dpu_master_intf"]
    pub fn sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc: *mut sde_encoder_phys) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_phys_inc_pending"]
    pub fn sde_encoder_phys_inc_pending(phys: *mut sde_encoder_phys) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_phys_is_cwb_disabling"]
    pub fn sde_encoder_phys_is_cwb_disabling(phys: *mut sde_encoder_phys, crtc: *mut drm_crtc) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_phys_needs_single_flush"]
    pub fn sde_encoder_phys_needs_single_flush(phys_enc: *mut sde_encoder_phys) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_encoder_register_misr_event"]
    pub fn sde_encoder_register_misr_event(drm_enc: *mut drm_encoder, val: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_hdcp_2x_cmd_to_str"]
    pub fn sde_hdcp_2x_cmd_to_str(cmd: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_hdcp_state_name"]
    pub fn sde_hdcp_state_name(hdcp_state: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_hdcp_version"]
    pub fn sde_hdcp_version(hdcp_version: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_hw_catalog_irq_offset_list_delete"]
    pub fn sde_hw_catalog_irq_offset_list_delete(head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_hw_intr_list_lookup"]
    pub fn sde_hw_intr_list_lookup(sde_cfg: *mut sde_mdss_cfg, r#type: u32, idx: u32) -> *mut sde_intr_irq_offsets;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_hw_sspp_multirect_enabled"]
    pub fn sde_hw_sspp_multirect_enabled(cfg: *const sde_sspp_cfg) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_in_trusted_vm"]
    pub fn sde_in_trusted_vm(sde_kms: *const sde_kms) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_get_hw_version"]
    pub fn sde_kms_get_hw_version(dev: *mut drm_device) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_is_cp_operation_allowed"]
    pub fn sde_kms_is_cp_operation_allowed(sde_kms: *mut sde_kms) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_is_secure_session_inprogress"]
    pub fn sde_kms_is_secure_session_inprogress(sde_kms: *mut sde_kms) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_is_suspend_blocked"]
    pub fn sde_kms_is_suspend_blocked(dev: *mut drm_device) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_is_vbif_operation_allowed"]
    pub fn sde_kms_is_vbif_operation_allowed(sde_kms: *mut sde_kms) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_power_resource_is_enabled"]
    pub fn sde_kms_power_resource_is_enabled(dev: *mut drm_device) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_rect_is_equal"]
    pub fn sde_kms_rect_is_equal(r1: *mut sde_rect, r2: *mut sde_rect) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_kms_rect_is_null"]
    pub fn sde_kms_rect_is_null(r: *const sde_rect) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_ltm_get_phase_info"]
    pub fn sde_ltm_get_phase_info(hw_cfg: *mut sde_hw_cp_cfg, info: *mut sde_ltm_phase_info);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_plane_is_cac_enabled"]
    pub fn sde_plane_is_cac_enabled(pstate: *mut sde_plane_state) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rm_topology_get_num_lm"]
    pub fn sde_rm_topology_get_num_lm(rm: *mut sde_rm, topology: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rm_topology_get_topology_def"]
    pub fn sde_rm_topology_get_topology_def(rm: *mut sde_rm, topology: u32) -> *const sde_rm_topology_def;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_create"]
    pub fn sde_rsc_client_create(rsc_index: u32, name: *mut u8, client_type: u32, vsync_source: u32) -> *mut sde_rsc_client;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_destroy"]
    pub fn sde_rsc_client_destroy(client: *mut sde_rsc_client);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_get_vsync_refcount"]
    pub fn sde_rsc_client_get_vsync_refcount(caller_client: *mut sde_rsc_client) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_is_state_update_complete"]
    pub fn sde_rsc_client_is_state_update_complete(caller_client: *mut sde_rsc_client) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_reset_vsync_refcount"]
    pub fn sde_rsc_client_reset_vsync_refcount(caller_client: *mut sde_rsc_client) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_state_update"]
    pub fn sde_rsc_client_state_update(client: *mut sde_rsc_client, state: u32, config: *mut sde_rsc_cmd_config, crtc_id: i32, wait_vblank_crtc_id: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_trigger_vote"]
    pub fn sde_rsc_client_trigger_vote(caller_client: *mut sde_rsc_client, delta_vote: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_rsc_client_vote"]
    pub fn sde_rsc_client_vote(caller_client: *mut sde_rsc_client, bus_id: u32, ab_vote: u64, ib_vote: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_vm_get_ops"]
    pub fn sde_vm_get_ops(sde_kms: *mut sde_kms) -> *mut sde_vm_ops;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_vm_is_enabled"]
    pub fn sde_vm_is_enabled(sde_kms: *mut sde_kms) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_vm_lock"]
    pub fn sde_vm_lock(sde_kms: *mut sde_kms);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_vm_owns_hw"]
    pub fn sde_vm_owns_hw(sde_kms: *mut sde_kms) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_vm_unlock"]
    pub fn sde_vm_unlock(sde_kms: *mut sde_kms);
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_wb_connector_get_wb"]
    pub fn sde_wb_connector_get_wb(connector: *mut drm_connector) -> *mut sde_wb_device;
    #[link_name = "__kabi_wrap_msm_drm_c0_sde_wb_get_index"]
    pub fn sde_wb_get_index(wb_dev: *mut sde_wb_device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_set_dma_ops"]
    pub fn set_dma_ops(dev: *mut device, dma_ops: *const dma_map_ops);
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn smmu_proxy_get_csf_version(csf_version: *mut csf_version) -> i32;
    pub fn smmu_proxy_switch_sid(client_dev: *mut device, op: u32) -> i32;
    pub fn sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    pub fn spec_sync_wait_bind_array(fence_array: *mut dma_fence_array, timeout_ms: u32) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn sync_file_create(fence: *mut dma_fence) -> *mut sync_file;
    pub fn sync_file_get_fence(fd: i32) -> *mut dma_fence;
    pub fn synx_create(session: *mut synx_session, params: *mut synx_create_params) -> i32;
    pub fn synx_enable_resources(id: u32, resource: u32, enable: bool) -> i32;
    pub fn synx_import(session: *mut synx_session, params: *mut synx_import_params) -> i32;
    pub fn synx_initialize(params: *mut synx_initialization_params) -> *mut synx_session;
    pub fn synx_recover(id: u32) -> i32;
    pub fn synx_release(session: *mut synx_session, h_synx: u32) -> i32;
    pub fn synx_signal(session: *mut synx_session, h_synx: u32, status: u32) -> i32;
    pub fn synx_uninitialize(session: *mut synx_session) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_dp_vco_hw"]
    pub fn to_dp_vco_hw(hw: *mut clk_hw) -> *mut dp_pll_vco_clk;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_drm_dp_mst_topology_state"]
    pub fn to_drm_dp_mst_topology_state(state: *mut drm_private_state) -> *mut drm_dp_mst_topology_state;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_pll_clk_hw"]
    pub fn to_pll_clk_hw(hw: *mut clk_hw) -> *mut dsi_pll_clk;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_cdm"]
    pub fn to_sde_hw_cdm(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_cdm;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_ctl"]
    pub fn to_sde_hw_ctl(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_ctl;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_dnsc_blur"]
    pub fn to_sde_hw_dnsc_blur(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_dnsc_blur;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_ds"]
    pub fn to_sde_hw_ds(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_ds;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_dsc"]
    pub fn to_sde_hw_dsc(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_dsc;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_dspp"]
    pub fn to_sde_hw_dspp(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_dspp;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_intf"]
    pub fn to_sde_hw_intf(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_intf;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_mixer"]
    pub fn to_sde_hw_mixer(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_mixer;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_pingpong"]
    pub fn to_sde_hw_pingpong(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_pingpong;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_qdss"]
    pub fn to_sde_hw_qdss(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_qdss;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_vdc"]
    pub fn to_sde_hw_vdc(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_vdc;
    #[link_name = "__kabi_wrap_msm_drm_c0_to_sde_hw_wb"]
    pub fn to_sde_hw_wb(hw: *mut sde_hw_blk_reg_map) -> *mut sde_hw_wb;
    pub fn tracing_off();
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_usb_register_notifier"]
    pub fn usb_register_notifier(x: *mut usb_phy, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: power_clk (39 symbols) ---
    pub fn clk_disable(clk: *mut clk);
    #[link_name = "__kabi_wrap_msm_drm_c0_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_enable(clk: *mut clk) -> i32;
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn clk_get_rate(clk: *mut clk) -> u64;
    pub fn clk_hw_get_name(hw: *const clk_hw) -> *const u8;
    pub fn clk_prepare(clk: *mut clk) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_register(dev: *mut device, hw: *mut clk_hw) -> *mut clk;
    pub fn clk_round_rate(clk: *mut clk, rate: u64) -> i64;
    pub fn clk_set_parent(clk: *mut clk, parent: *mut clk) -> i32;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn clk_unprepare(clk: *mut clk);
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_clk_put(dev: *mut device, clk: *mut clk);
    pub fn devm_clk_register(dev: *mut device, hw: *mut clk_hw) -> *mut clk;
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn devm_regulator_put(regulator: *mut regulator);
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    pub fn icc_set_tag(path: *mut icc_path, tag: u32);
    pub fn pm_runtime_enable(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_drm_c0_pm_runtime_get_noresume"]
    pub fn pm_runtime_get_noresume(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_drm_c0_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_pm_runtime_put_sync"]
    pub fn pm_runtime_put_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_pm_runtime_resume_and_get"]
    pub fn pm_runtime_resume_and_get(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_pm_runtime_status_suspended"]
    pub fn pm_runtime_status_suspended(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_pm_runtime_suspended"]
    pub fn pm_runtime_suspended(dev: *mut device) -> bool;
    pub fn regulator_count_voltages(regulator: *mut regulator) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_get_mode(regulator: *mut regulator) -> u32;
    pub fn regulator_is_enabled(regulator: *mut regulator) -> i32;
    pub fn regulator_put(regulator: *mut regulator);
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_mode(regulator: *mut regulator, mode: u32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (30 symbols) ---
    pub fn altmode_deregister_client(client: *mut altmode_client) -> i32;
    pub fn altmode_deregister_notifier(client_dev: *mut device, r#priv: *mut core::ffi::c_void) -> i32;
    pub fn altmode_register_client(dev: *mut device, client_data: *const altmode_client_data) -> *mut altmode_client;
    pub fn altmode_register_notifier(client_dev: *mut device, cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> i32;
    pub fn altmode_send_data(client: *mut altmode_client, data: *mut core::ffi::c_void, len: u64) -> i32;
    pub fn crm_get_device(name: *const u8) -> *const device;
    pub fn crm_write_perf_ol(dev: *const device, drv: u32, drv_id: u32, cmd: *const crm_cmd) -> i32;
    pub fn crm_write_pwr_states(dev: *const device, drv_id: u32) -> i32;
    pub fn fsa4480_reg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    pub fn fsa4480_switch_event(node: *mut device_node, event: u32) -> i32;
    pub fn fsa4480_unreg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    pub fn llcc_configure_staling_mode(desc: *mut llcc_slice_desc, p: *mut llcc_staling_mode_params) -> i32;
    pub fn llcc_get_slice_id(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_get_slice_size(desc: *mut llcc_slice_desc) -> u64;
    pub fn llcc_notif_staling_inc_counter(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_activate(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_deactivate(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_getd(uid: u32) -> *mut llcc_slice_desc;
    pub fn llcc_slice_putd(desc: *mut llcc_slice_desc);
    pub fn mmrm_client_check_scaling_supported(client_type: u32, client_domain: u32) -> bool;
    pub fn mmrm_client_deregister(client: *mut mmrm_client) -> i32;
    pub fn mmrm_client_register(desc: *mut mmrm_client_desc) -> *mut mmrm_client;
    pub fn mmrm_client_set_value(client: *mut mmrm_client, client_data: *mut mmrm_client_data, val: u64) -> i32;
    pub fn panel_event_notification_trigger(tag: u32, notification: *mut panel_event_notification);
    pub fn qcom_va_md_add_region(entry: *mut va_md_entry) -> i32;
    pub fn qcom_va_md_register(name: *const u8, nb: *mut notifier_block) -> i32;
    pub fn spmi_pmic_arb_map_address(dev: *const device, spmi_address: u32, res_out: *mut resource) -> i32;
    pub fn wcd_usbss_reg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    pub fn wcd_usbss_switch_update(ctype: u32, status: u32) -> i32;
    pub fn wcd_usbss_unreg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    // --- subsystem: string (13 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kstrdup(s: *const u8, gfp: u32) -> *mut u8;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strrchr(arg0: *const u8, c: i32) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (42 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_drm_c0___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic64_inc"]
    pub fn atomic64_inc(v: *mut atomic64_t);
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic64_inc_return"]
    pub fn atomic64_inc_return(v: *mut atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic64_read"]
    pub fn atomic64_read(v: *const atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic64_set"]
    pub fn atomic64_set(v: *mut atomic64_t, i: i64);
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_add_return"]
    pub fn atomic_add_return(i: i32, v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_add_unless"]
    pub fn atomic_add_unless(v: *mut atomic_t, a: i32, u: i32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_andnot"]
    pub fn atomic_andnot(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_cmpxchg"]
    pub fn atomic_cmpxchg(v: *mut atomic_t, old: i32, new: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_dec_return"]
    pub fn atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_or"]
    pub fn atomic_or(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_msm_drm_c0_atomic_xchg"]
    pub fn atomic_xchg(v: *mut atomic_t, new: i32) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn completion_done(x: *mut completion) -> bool;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_msm_drm_c0_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_msm_drm_c0_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    #[link_name = "__kabi_wrap_msm_drm_c0_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_drm_c0_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c0_spin_lock_irq"]
    pub fn spin_lock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c0_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c0_spin_unlock_irq"]
    pub fn spin_unlock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c0_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (23 symbols) ---
    pub fn hrtimer_cancel(timer: *mut hrtimer) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c0_hrtimer_forward_now"]
    pub fn hrtimer_forward_now(timer: *mut hrtimer, interval: i64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_hrtimer_get_expires"]
    pub fn hrtimer_get_expires(timer: *const hrtimer) -> i64;
    pub fn hrtimer_setup(timer: *mut hrtimer, function: Option<unsafe extern "C" fn(*mut hrtimer) -> u32>, clock_id: i32, mode: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_hrtimer_start"]
    pub fn hrtimer_start(timer: *mut hrtimer, tim: i64, mode: u32);
    pub fn jiffies_to_msecs(j: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_add_ms"]
    pub fn ktime_add_ms(kt: i64, msec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_add_us"]
    pub fn ktime_add_us(kt: i64, usec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_after"]
    pub fn ktime_after(cmp1: i64, cmp2: i64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_compare"]
    pub fn ktime_compare(cmp1: i64, cmp2: i64) -> i32;
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_get_ns"]
    pub fn ktime_get_ns() -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_ms_delta"]
    pub fn ktime_ms_delta(later: i64, earlier: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_set"]
    pub fn ktime_set(secs: i64, nsecs: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_to_ms"]
    pub fn ktime_to_ms(kt: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_to_ns"]
    pub fn ktime_to_ns(kt: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_to_us"]
    pub fn ktime_to_us(kt: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c0_ktime_us_delta"]
    pub fn ktime_us_delta(later: i64, earlier: i64) -> i64;
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_ndelay"]
    pub fn ndelay(nsec: u64);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_drm_c0_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_msm_drm_c0_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_msm_drm_c0_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_1();
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_2();
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_3();
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_4();
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_5();
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_6();
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_7();
    pub fn __kabi_asm_msm_drm_c0_dp_mst_drm_8();
    pub fn __kabi_asm_msm_drm_c0_sde_crtc_9();
    pub fn __kabi_asm_msm_drm_c0_sde_crtc_10();
    pub fn __kabi_asm_msm_drm_c0_sde_encoder_11();
    pub fn __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_12();
    pub fn __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_13();
    pub fn __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_14();
    pub fn __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_15();
    pub fn __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_16();
    pub fn __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_17();
    pub fn __kabi_asm_msm_drm_c0_sde_kms_18();
    pub fn __kabi_asm_msm_drm_c0_sde_kms_19();
    pub fn __kabi_asm_msm_drm_c0_sde_kms_20();
    pub fn __kabi_asm_msm_drm_c0_sde_plane_21();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_lm_22();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_lm_23();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_lm_24();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_lm_25();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_lm_26();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_lm_27();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_lm_28();
    pub fn __kabi_asm_msm_drm_c0_sde_hw_wb_29();
    // --- external kernel globals ---
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __this_module: module;
    pub static mut arch_timer_read_counter: Option<unsafe extern "C" fn() -> u64>;
    pub static mut arm64_use_ng_mappings: bool;
    pub static cpu_all_bits: [u64; 1];
    pub static mut jiffies: u64;
    pub static mut memstart_addr: i64;
    pub static param_ops_bool: kernel_param_ops;
    pub static param_ops_string: kernel_param_ops;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_wq: *mut workqueue_struct;
}
