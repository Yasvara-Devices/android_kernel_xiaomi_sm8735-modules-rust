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

// Kernel ABI Surface Summary (601 total, 190 static-inline wrappers in kabi_glue.c, 27 asm helpers):
//   [driver    ] 36 symbols
//   [io        ] 4 symbols
//   [irq_work  ] 19 symbols
//   [log       ] 12 symbols
//   [mm        ] 39 symbols
//   [of        ] 31 symbols
//   [other     ] 376 symbols
//   [power_clk ] 19 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 18 symbols
//   [sync      ] 31 symbols
//   [time      ] 12 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (36 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_alloc() -> *mut cdev;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_ulong(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_msm_drm_c1_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c1_dev_is_dma_coherent"]
    pub fn dev_is_dma_coherent(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn device_find_child(parent: *mut device, data: *const core::ffi::c_void, r#match: Option<unsafe extern "C" fn(*mut device, *const core::ffi::c_void) -> i32>) -> *mut device;
    pub fn device_register(dev: *mut device) -> i32;
    pub fn device_set_wakeup_capable(dev: *mut device, capable: bool);
    pub fn device_set_wakeup_enable(dev: *mut device, enable: bool) -> i32;
    pub fn device_unregister(dev: *mut device);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_iounmap(dev: *mut device, addr: *mut core::ffi::c_void);
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    #[link_name = "__kabi_wrap_msm_drm_c1_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_device_unregister(arg0: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_msm_drm_c1_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    pub fn platform_get_resource(arg0: *mut platform_device, arg1: u32, arg2: u32) -> *mut resource;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    #[link_name = "__kabi_wrap_msm_drm_c1_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    pub fn put_device(dev: *mut device);
    pub fn sysfs_create_groups(kobj: *mut kobject, groups: *const *const attribute_group) -> i32;
    pub fn sysfs_notify(kobj: *mut kobject, dir: *const u8, attr: *const u8);
    pub fn sysfs_remove_groups(kobj: *mut kobject, groups: *const *const attribute_group);
    // --- subsystem: io (4 symbols) ---
    #[link_name = "__kabi_wrap_msm_drm_c1_readl"]
    pub fn readl(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c1_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c1_writel"]
    pub fn writel(value: u32, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_drm_c1_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (19 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_msm_drm_c1___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    pub fn disable_irq_nosync(irq: u32);
    #[link_name = "__kabi_wrap_msm_drm_c1_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_msm_drm_c1_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c1_irq_settings_is_level"]
    pub fn irq_settings_is_level(desc: *mut irq_desc) -> bool;
    pub fn irq_to_desc(irq: u32) -> *mut irq_desc;
    #[link_name = "__kabi_wrap_msm_drm_c1_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    pub fn request_threaded_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (12 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _dev_warn(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn dump_stack();
    #[link_name = "__kabi_wrap_msm_drm_c1_print_hex_dump_debug"]
    pub fn print_hex_dump_debug(prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (39 symbols) ---
    #[link_name = "__kabi_wrap_msm_drm_c1__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c1__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c1__kvmalloc_array_node_noprof"]
    pub fn _kvmalloc_array_node_noprof(n: u64, size: u64, flags: u32, node: i32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c1__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c1_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    pub fn devm_kstrdup(dev: *mut device, s: *const u8, gfp: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_alloc_attrs(dev: *mut device, size: u64, dma_handle: *mut u64, flag: u32, attrs: u64) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_begin_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_end_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    pub fn dma_buf_vmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map) -> i32;
    pub fn dma_buf_vunmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map);
    pub fn dma_fence_chain_init(chain: *mut dma_fence_chain, prev: *mut dma_fence, fence: *mut dma_fence, seqno: u64);
    #[link_name = "__kabi_wrap_msm_drm_c1_dma_fence_get"]
    pub fn dma_fence_get(fence: *mut dma_fence) -> *mut dma_fence;
    #[link_name = "__kabi_wrap_msm_drm_c1_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    pub fn dma_free_attrs(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64, attrs: u64);
    pub fn dma_map_sg_attrs(dev: *mut device, sg: *mut scatterlist, nents: i32, dir: u32, attrs: u64) -> u32;
    pub fn dma_resv_fini(obj: *mut dma_resv);
    pub fn dma_resv_get_singleton(obj: *mut dma_resv, usage: u32, fence: *mut *mut dma_fence) -> i32;
    pub fn dma_resv_init(obj: *mut dma_resv);
    pub fn dma_resv_wait_timeout(obj: *mut dma_resv, usage: u32, intr: bool, timeout: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c1_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    #[link_name = "__kabi_wrap_msm_drm_c1_dma_set_seg_boundary"]
    pub fn dma_set_seg_boundary(dev: *mut device, mask: u64);
    #[link_name = "__kabi_wrap_msm_drm_c1_dma_sync_sg_for_device"]
    pub fn dma_sync_sg_for_device(dev: *mut device, sg: *mut scatterlist, nelems: i32, dir: u32);
    pub fn dma_unmap_sg_attrs(dev: *mut device, sg: *mut scatterlist, nents: i32, dir: u32, attrs: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_drm_c1_vm_flags_mod"]
    pub fn vm_flags_mod(vma: *mut vm_area_struct, set: u64, clear: u64);
    pub fn vm_get_page_prot(vm_flags: u64) -> pgprot_t;
    pub fn vma_set_file(vma: *mut vm_area_struct, file: *mut file);
    #[link_name = "__kabi_wrap_msm_drm_c1_vmf_error"]
    pub fn vmf_error(err: i32) -> u32;
    pub fn vmf_insert_mixed(vma: *mut vm_area_struct, addr: u64, pfn: u64) -> u32;
    // --- subsystem: of (31 symbols) ---
    pub fn irq_of_parse_and_map(node: *mut device_node, index: i32) -> u32;
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_clk_add_provider(np: *mut device_node, clk_src_get: Option<unsafe extern "C" fn(*mut of_phandle_args, *mut core::ffi::c_void) -> *mut clk>, data: *mut core::ffi::c_void) -> i32;
    pub fn of_clk_src_onecell_get(clkspec: *mut of_phandle_args, data: *mut core::ffi::c_void) -> *mut clk;
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_find_compatible_node(from: *mut device_node, r#type: *const u8, compat: *const u8) -> *mut device_node;
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_msm_drm_c1_of_get_available_child_count"]
    pub fn of_get_available_child_count(np: *const device_node) -> i32;
    pub fn of_get_child_by_name(node: *const device_node, name: *const u8) -> *mut device_node;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_next_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_graph_get_next_endpoint(parent: *const device_node, previous: *mut device_node) -> *mut device_node;
    pub fn of_graph_get_remote_port_parent(node: *const device_node) -> *mut device_node;
    pub fn of_graph_parse_endpoint(node: *const device_node, endpoint: *mut of_endpoint) -> i32;
    pub fn of_match_device(matches: *const of_device_id, dev: *const device) -> *const of_device_id;
    pub fn of_match_node(matches: *const of_device_id, node: *const device_node) -> *const of_device_id;
    #[link_name = "__kabi_wrap_msm_drm_c1_of_node_check_flag"]
    pub fn of_node_check_flag(n: *const device_node, flag: u64) -> i32;
    pub fn of_node_name_eq(np: *const device_node, name: *const u8) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_msm_drm_c1_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_platform_depopulate(parent: *mut device);
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    pub fn of_prop_next_string(prop: *const property, cur: *const u8) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (376 symbols) ---
    #[link_name = "__kabi_wrap_msm_drm_c1_ERR_CAST"]
    pub fn ERR_CAST(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_drm_c1_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ____wrong_branch_error() -> bool;
    pub fn __compiletime_assert_721();
    pub fn __compiletime_assert_724();
    pub fn __compiletime_assert_751();
    pub fn __devm_drm_bridge_alloc(dev: *mut device, size: u64, offset: u64, funcs: *const drm_bridge_funcs) -> *mut core::ffi::c_void;
    pub fn __drm_dev_dbg(desc: *mut _ddebug, dev: *const device, category: u32, format: *const u8, ...);
    pub fn __drm_err(format: *const u8, ...);
    #[link_name = "__kabi_wrap_msm_drm_c1___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    pub fn __init_rwsem(sem: *mut rw_semaphore, name: *const u8, key: *mut lock_class_key);
    pub fn __kthread_init_worker(worker: *mut kthread_worker, name: *const u8, key: *mut lock_class_key);
    pub fn __pm_relax(ws: *mut wakeup_source);
    pub fn __pm_stay_awake(ws: *mut wakeup_source);
    pub fn __trace_set_current_state(state_value: i32);
    pub fn _sde_connector_report_panel_dead(conn: *mut sde_connector, skip_pre_kickoff: bool);
    pub fn _sde_edid_update_modes(connector: *mut drm_connector, input: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_align_pitch"]
    pub fn align_pitch(width: i32, bpp: i32) -> i32;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_arch_static_branch"]
    pub fn arch_static_branch(key: *mut static_key, branch: bool) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_arch_static_branch_jump"]
    pub fn arch_static_branch_jump(key: *mut static_key, branch: bool) -> bool;
    pub fn blocking_notifier_call_chain(nh: *mut blocking_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn blocking_notifier_chain_register(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn blocking_notifier_chain_unregister(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_bind_all(parent: *mut device, data: *mut core::ffi::c_void) -> i32;
    pub fn component_master_add_with_match(arg0: *mut device, arg1: *const component_master_ops, arg2: *mut component_match) -> i32;
    pub fn component_master_del(arg0: *mut device, arg1: *const component_master_ops);
    #[link_name = "__kabi_wrap_msm_drm_c1_component_match_add"]
    pub fn component_match_add(parent: *mut device, matchptr: *mut *mut component_match, compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, compare_data: *mut core::ffi::c_void);
    pub fn component_unbind_all(parent: *mut device, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_drm_c1_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn dp_display_register();
    pub fn dp_display_unregister();
    pub fn drm_atomic_bridge_chain_disable(bridge: *mut drm_bridge, state: *mut drm_atomic_commit);
    pub fn drm_atomic_bridge_chain_enable(bridge: *mut drm_bridge, state: *mut drm_atomic_commit);
    pub fn drm_atomic_bridge_chain_post_disable(bridge: *mut drm_bridge, state: *mut drm_atomic_commit);
    pub fn drm_atomic_bridge_chain_pre_enable(bridge: *mut drm_bridge, state: *mut drm_atomic_commit);
    pub fn drm_atomic_commit_default_clear(state: *mut drm_atomic_commit);
    pub fn drm_atomic_commit_default_release(state: *mut drm_atomic_commit);
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_atomic_commit_get"]
    pub fn drm_atomic_commit_get(state: *mut drm_atomic_commit) -> *mut drm_atomic_commit;
    pub fn drm_atomic_commit_init(dev: *mut drm_device, state: *mut drm_atomic_commit) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_atomic_commit_put"]
    pub fn drm_atomic_commit_put(state: *mut drm_atomic_commit);
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_atomic_get_new_connector_state"]
    pub fn drm_atomic_get_new_connector_state(state: *const drm_atomic_commit, connector: *mut drm_connector) -> *mut drm_connector_state;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_atomic_get_old_connector_state"]
    pub fn drm_atomic_get_old_connector_state(state: *const drm_atomic_commit, connector: *mut drm_connector) -> *mut drm_connector_state;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_atomic_get_old_crtc_state"]
    pub fn drm_atomic_get_old_crtc_state(state: *const drm_atomic_commit, crtc: *mut drm_crtc) -> *mut drm_crtc_state;
    pub fn drm_atomic_helper_bridge_create_state(bridge: *mut drm_bridge) -> *mut drm_bridge_state;
    pub fn drm_atomic_helper_bridge_destroy_state(bridge: *mut drm_bridge, state: *mut drm_bridge_state);
    pub fn drm_atomic_helper_bridge_duplicate_state(bridge: *mut drm_bridge) -> *mut drm_bridge_state;
    pub fn drm_atomic_helper_check(dev: *mut drm_device, state: *mut drm_atomic_commit) -> i32;
    pub fn drm_atomic_helper_cleanup_planes(dev: *mut drm_device, old_state: *mut drm_atomic_commit);
    pub fn drm_atomic_helper_commit_hw_done(state: *mut drm_atomic_commit);
    pub fn drm_atomic_helper_commit_modeset_disables(dev: *mut drm_device, state: *mut drm_atomic_commit);
    pub fn drm_atomic_helper_commit_modeset_enables(dev: *mut drm_device, old_state: *mut drm_atomic_commit);
    pub fn drm_atomic_helper_commit_planes(dev: *mut drm_device, state: *mut drm_atomic_commit, flags: u32);
    pub fn drm_atomic_helper_dirtyfb(fb: *mut drm_framebuffer, file_priv: *mut drm_file, flags: u32, color: u32, clips: *mut drm_clip_rect, num_clips: u32) -> i32;
    pub fn drm_atomic_helper_prepare_planes(dev: *mut drm_device, state: *mut drm_atomic_commit) -> i32;
    pub fn drm_atomic_helper_shutdown(dev: *mut drm_device);
    pub fn drm_atomic_helper_swap_state(state: *mut drm_atomic_commit, stall: bool) -> i32;
    pub fn drm_atomic_helper_update_legacy_modeset_state(dev: *mut drm_device, old_state: *mut drm_atomic_commit);
    pub fn drm_atomic_helper_wait_for_fences(dev: *mut drm_device, state: *mut drm_atomic_commit, pre_swap: bool) -> i32;
    pub fn drm_atomic_helper_wait_for_vblanks(dev: *mut drm_device, old_state: *mut drm_atomic_commit);
    pub fn drm_bridge_add(bridge: *mut drm_bridge);
    pub fn drm_bridge_attach(encoder: *mut drm_encoder, bridge: *mut drm_bridge, previous: *mut drm_bridge, flags: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_bridge_chain_get_first_bridge"]
    pub fn drm_bridge_chain_get_first_bridge(encoder: *mut drm_encoder) -> *mut drm_bridge;
    pub fn drm_bridge_chain_mode_set(bridge: *mut drm_bridge, mode: *const drm_display_mode, adjusted_mode: *const drm_display_mode);
    pub fn drm_bridge_remove(bridge: *mut drm_bridge);
    pub fn drm_client_init(dev: *mut drm_device, client: *mut drm_client_dev, name: *const u8, funcs: *const drm_client_funcs) -> i32;
    pub fn drm_client_modeset_commit_locked(client: *mut drm_client_dev) -> i32;
    pub fn drm_client_register(client: *mut drm_client_dev);
    pub fn drm_connector_list_iter_begin(dev: *mut drm_device, iter: *mut drm_connector_list_iter);
    pub fn drm_connector_list_iter_end(iter: *mut drm_connector_list_iter);
    pub fn drm_connector_list_iter_next(iter: *mut drm_connector_list_iter) -> *mut drm_connector;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_connector_mask"]
    pub fn drm_connector_mask(connector: *const drm_connector) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_core_check_feature"]
    pub fn drm_core_check_feature(dev: *const drm_device, feature: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_crtc_mask"]
    pub fn drm_crtc_mask(crtc: *const drm_crtc) -> u32;
    pub fn drm_crtc_vblank_reset(crtc: *mut drm_crtc);
    pub fn drm_crtc_wait_one_vblank(crtc: *mut drm_crtc) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_debug_enabled_raw"]
    pub fn drm_debug_enabled_raw(category: u32) -> bool;
    pub fn drm_dev_alloc(driver: *const drm_driver, parent: *mut device) -> *mut drm_device;
    pub fn drm_dev_printk(dev: *const device, level: *const u8, format: *const u8, ...);
    pub fn drm_dev_put(dev: *mut drm_device);
    pub fn drm_dev_register(dev: *mut drm_device, flags: u64) -> i32;
    pub fn drm_dev_unregister(dev: *mut drm_device);
    pub fn drm_event_reserve_init_locked(dev: *mut drm_device, file_priv: *mut drm_file, p: *mut drm_pending_event, e: *mut drm_event) -> i32;
    pub fn drm_format_info(format: u32) -> *const drm_format_info;
    pub fn drm_framebuffer_init(dev: *mut drm_device, fb: *mut drm_framebuffer, funcs: *const drm_framebuffer_funcs) -> i32;
    pub fn drm_framebuffer_lookup(dev: *mut drm_device, file_priv: *mut drm_file, id: u32) -> *mut drm_framebuffer;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_framebuffer_put"]
    pub fn drm_framebuffer_put(fb: *mut drm_framebuffer);
    pub fn drm_gem_create_mmap_offset(obj: *mut drm_gem_object) -> i32;
    pub fn drm_gem_fb_create_handle(fb: *mut drm_framebuffer, file: *mut drm_file, handle: *mut u32) -> i32;
    pub fn drm_gem_fb_destroy(fb: *mut drm_framebuffer);
    pub fn drm_gem_fb_get_obj(fb: *mut drm_framebuffer, plane: u32) -> *mut drm_gem_object;
    pub fn drm_gem_get_pages(obj: *mut drm_gem_object) -> *mut *mut page;
    pub fn drm_gem_handle_create(file_priv: *mut drm_file, obj: *mut drm_gem_object, handlep: *mut u32) -> i32;
    pub fn drm_gem_mmap(filp: *mut file, vma: *mut vm_area_struct) -> i32;
    pub fn drm_gem_mmap_obj(obj: *mut drm_gem_object, obj_size: u64, vma: *mut vm_area_struct) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_gem_object_get"]
    pub fn drm_gem_object_get(obj: *mut drm_gem_object);
    pub fn drm_gem_object_init(dev: *mut drm_device, obj: *mut drm_gem_object, size: u64) -> i32;
    pub fn drm_gem_object_lookup(filp: *mut drm_file, handle: u32) -> *mut drm_gem_object;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_gem_object_put"]
    pub fn drm_gem_object_put(obj: *mut drm_gem_object);
    pub fn drm_gem_object_release(obj: *mut drm_gem_object);
    pub fn drm_gem_private_object_init(dev: *mut drm_device, obj: *mut drm_gem_object, size: u64);
    pub fn drm_gem_put_pages(obj: *mut drm_gem_object, pages: *mut *mut page, dirty: bool, accessed: bool);
    pub fn drm_gem_vm_close(vma: *mut vm_area_struct);
    pub fn drm_gem_vm_open(vma: *mut vm_area_struct);
    pub fn drm_get_format_info(dev: *mut drm_device, pixel_format: u32, modifier: u64) -> *const drm_format_info;
    pub fn drm_hdmi_avi_infoframe_from_display_mode(frame: *mut hdmi_avi_infoframe, connector: *const drm_connector, mode: *const drm_display_mode) -> i32;
    pub fn drm_hdmi_avi_infoframe_quant_range(frame: *mut hdmi_avi_infoframe, connector: *const drm_connector, mode: *const drm_display_mode, rgb_quant_range: u32);
    pub fn drm_hdmi_vendor_infoframe_from_display_mode(frame: *mut hdmi_vendor_infoframe, connector: *const drm_connector, mode: *const drm_display_mode) -> i32;
    pub fn drm_helper_hpd_irq_event(dev: *mut drm_device) -> bool;
    pub fn drm_helper_mode_fill_fb_struct(dev: *mut drm_device, fb: *mut drm_framebuffer, info: *const drm_format_info, mode_cmd: *const drm_mode_fb_cmd2);
    pub fn drm_ioctl(filp: *mut file, cmd: u32, arg: u64) -> i64;
    pub fn drm_is_current_master(fpriv: *mut drm_file) -> bool;
    pub fn drm_kms_helper_poll_disable(dev: *mut drm_device);
    pub fn drm_kms_helper_poll_enable(dev: *mut drm_device);
    pub fn drm_kms_helper_poll_fini(dev: *mut drm_device);
    pub fn drm_kms_helper_poll_init(dev: *mut drm_device);
    pub fn drm_mm_init(mm: *mut drm_mm, start: u64, size: u64);
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_mm_insert_node"]
    pub fn drm_mm_insert_node(mm: *mut drm_mm, node: *mut drm_mm_node, size: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_mm_node_allocated"]
    pub fn drm_mm_node_allocated(node: *const drm_mm_node) -> bool;
    pub fn drm_mm_remove_node(node: *mut drm_mm_node);
    pub fn drm_mm_takedown(mm: *mut drm_mm);
    pub fn drm_mode_config_cleanup(dev: *mut drm_device);
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_mode_config_init"]
    pub fn drm_mode_config_init(dev: *mut drm_device) -> i32;
    pub fn drm_mode_config_reset(dev: *mut drm_device);
    pub fn drm_mode_create_hdmi_colorspace_property(connector: *mut drm_connector, supported_colorspaces: u32) -> i32;
    pub fn drm_mode_object_find(dev: *mut drm_device, file_priv: *mut drm_file, id: u32, r#type: u32) -> *mut drm_mode_object;
    pub fn drm_mode_object_put(obj: *mut drm_mode_object);
    pub fn drm_mode_vrefresh(mode: *const drm_display_mode) -> i32;
    pub fn drm_modeset_backoff(ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_modeset_lock(lock: *mut drm_modeset_lock, ctx: *mut drm_modeset_acquire_ctx) -> i32;
    pub fn drm_object_attach_property(obj: *mut drm_mode_object, property: *mut drm_property, init_val: u64);
    pub fn drm_object_property_set_value(obj: *mut drm_mode_object, property: *mut drm_property, val: u64) -> i32;
    pub fn drm_of_component_match_add(master: *mut device, matchptr: *mut *mut component_match, compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, node: *mut device_node);
    pub fn drm_open(inode: *mut inode, filp: *mut file) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_plane_index"]
    pub fn drm_plane_index(plane: *const drm_plane) -> u32;
    pub fn drm_poll(filp: *mut file, wait: *mut poll_table_struct) -> u32;
    pub fn drm_prime_gem_destroy(obj: *mut drm_gem_object, sg: *mut sg_table);
    pub fn drm_prime_pages_to_sg(dev: *mut drm_device, pages: *mut *mut page, nr_pages: u32) -> *mut sg_table;
    pub fn drm_property_blob_get(blob: *mut drm_property_blob) -> *mut drm_property_blob;
    pub fn drm_property_blob_put(blob: *mut drm_property_blob);
    pub fn drm_property_create(dev: *mut drm_device, flags: u32, name: *const u8, num_values: i32) -> *mut drm_property;
    pub fn drm_property_create_bitmask(dev: *mut drm_device, flags: u32, name: *const u8, props: *const drm_prop_enum_list, num_props: i32, supported_bits: u64) -> *mut drm_property;
    pub fn drm_property_create_blob(dev: *mut drm_device, length: u64, data: *const core::ffi::c_void) -> *mut drm_property_blob;
    pub fn drm_property_create_enum(dev: *mut drm_device, flags: u32, name: *const u8, props: *const drm_prop_enum_list, num_values: i32) -> *mut drm_property;
    pub fn drm_property_create_range(dev: *mut drm_device, flags: u32, name: *const u8, min: u64, max: u64) -> *mut drm_property;
    pub fn drm_property_lookup_blob(dev: *mut drm_device, id: u32) -> *mut drm_property_blob;
    pub fn drm_read(filp: *mut file, buffer: *mut u8, count: u64, offset: *mut i64) -> i64;
    pub fn drm_release(inode: *mut inode, filp: *mut file) -> i32;
    pub fn drm_send_event_locked(dev: *mut drm_device, e: *mut drm_pending_event);
    pub fn drm_vblank_init(dev: *mut drm_device, num_crtcs: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_drm_vma_node_offset_addr"]
    pub fn drm_vma_node_offset_addr(node: *mut drm_vma_offset_node) -> u64;
    pub fn dsi_display_cmd_receive(display: *mut core::ffi::c_void, cmd_buf: *const u8, cmd_buf_len: u32, recv_buf: *mut u8, recv_buf_len: u32, ts: *mut i64) -> i32;
    pub fn dsi_display_cmd_rx(display: *mut dsi_display, cmd: *mut dsi_cmd_desc) -> i32;
    pub fn dsi_display_cmd_rx_panel_locked(display: *mut dsi_display, cmd: *mut dsi_cmd_desc) -> i32;
    pub fn dsi_display_ctrl_get_host_init_state(dsi_display: *mut dsi_display, state: *mut bool) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_dsi_display_get_kms"]
    pub fn dsi_display_get_kms(display: *mut dsi_display) -> *mut sde_kms;
    pub fn dsi_display_register();
    pub fn dsi_display_unregister();
    pub fn dsi_host_transfer_sub(host: *mut mipi_dsi_host, cmd: *mut dsi_cmd_desc, do_peripheral_flush: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_dsi_panel_acquire_panel_lock"]
    pub fn dsi_panel_acquire_panel_lock(panel: *mut dsi_panel);
    pub fn dsi_panel_alloc_cmd_packets(cmd: *mut dsi_panel_cmd_set, packet_count: u32) -> i32;
    pub fn dsi_panel_create_cmd_packets(data: *const u8, length: u32, count: u32, cmd: *mut dsi_cmd_desc) -> i32;
    pub fn dsi_panel_dealloc_cmd_packets(set: *mut dsi_panel_cmd_set);
    pub fn dsi_panel_destroy_cmd_packets(set: *mut dsi_panel_cmd_set);
    pub fn dsi_panel_get_cmd_pkt_count(data: *const u8, length: u32, cnt: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_dsi_panel_initialized"]
    pub fn dsi_panel_initialized(panel: *mut dsi_panel) -> bool;
    pub fn dsi_panel_parse_cmd_sets_sub(cmd: *mut dsi_panel_cmd_set, r#type: u32, utils: *mut dsi_parser_utils) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_dsi_panel_release_panel_lock"]
    pub fn dsi_panel_release_panel_lock(panel: *mut dsi_panel);
    pub fn dsi_panel_tx_cmd_set(panel: *mut dsi_panel, r#type: u32, do_peripheral_flush: bool) -> i32;
    pub fn dsi_panel_update_backlight(panel: *mut dsi_panel, bl_lvl: u32) -> i32;
    pub fn dsi_panel_video_mode_post_aod_locked(panel: *mut dsi_panel) -> i32;
    pub fn dsi_phy_set_timing_params(phy: *mut msm_dsi_phy, timing: *mut u32, size: u32, commit: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    pub fn gcd(a: u64, b: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c1_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_msm_drm_c1_get_disp_feature_id_name"]
    pub fn get_disp_feature_id_name(feature_id: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_get_disp_id_name"]
    pub fn get_disp_id_name(disp_id: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_get_disp_intf_type_name"]
    pub fn get_disp_intf_type_name(intf_type: i32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_get_disp_sysfs_node_name"]
    pub fn get_disp_sysfs_node_name(sysfs_node: i32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_get_dma_buf"]
    pub fn get_dma_buf(dmabuf: *mut dma_buf);
    #[link_name = "__kabi_wrap_msm_drm_c1_get_dma_ops"]
    pub fn get_dma_ops(dev: *mut device) -> *const dma_map_ops;
    #[link_name = "__kabi_wrap_msm_drm_c1_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_msm_drm_c1_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_gpio_set_value"]
    pub fn gpio_set_value(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_msm_drm_c1_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    pub fn hdmi_infoframe_pack(frame: *mut hdmi_infoframe, buffer: *mut core::ffi::c_void, size: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c1_hdmi_parser_pm_name"]
    pub fn hdmi_parser_pm_name(module: u32) -> *const u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_hdmi_phy_read_poll_timeout"]
    pub fn hdmi_phy_read_poll_timeout(phy: *mut hdmi_phy, reg: u32, val: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_hdmi_pll_get_revision"]
    pub fn hdmi_pll_get_revision(rev: u32) -> *const u8;
    pub fn hdmi_spd_infoframe_init(frame: *mut hdmi_spd_infoframe, vendor: *const u8, product: *const u8) -> i32;
    pub fn hdmi_spd_infoframe_pack(frame: *mut hdmi_spd_infoframe, buffer: *mut core::ffi::c_void, size: u64) -> i64;
    pub fn hdmi_vendor_infoframe_pack(frame: *mut hdmi_vendor_infoframe, buffer: *mut core::ffi::c_void, size: u64) -> i64;
    pub fn i2c_add_adapter(adap: *mut i2c_adapter) -> i32;
    pub fn i2c_del_adapter(adap: *mut i2c_adapter);
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_map_sg(domain: *mut iommu_domain, iova: u64, sg: *mut scatterlist, nents: u32, prot: i32, gfp: u32) -> i64;
    pub fn iommu_set_fault_handler(domain: *mut iommu_domain, handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>, token: *mut core::ffi::c_void);
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_active"]
    pub fn is_active(msm_obj: *mut msm_gem_object) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_aod_brightness"]
    pub fn is_aod_brightness(doze_brightness: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_support_disp_count_info_type"]
    pub fn is_support_disp_count_info_type(count_info_type: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_support_disp_event_type"]
    pub fn is_support_disp_event_type(event_type: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_support_disp_feature_id"]
    pub fn is_support_disp_feature_id(feature_id: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_support_disp_id"]
    pub fn is_support_disp_id(disp_id: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_support_disp_intf_type"]
    pub fn is_support_disp_intf_type(intf_type: i32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_support_disp_sysfs_node"]
    pub fn is_support_disp_sysfs_node(sysfs_node: i32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_support_doze_brightness"]
    pub fn is_support_doze_brightness(doze_brightness: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_is_vunmapable"]
    pub fn is_vunmapable(msm_obj: *mut msm_gem_object) -> bool;
    pub fn kasprintf(gfp: u32, fmt: *const u8, ...) -> *mut u8;
    pub fn kobject_set_name(kobj: *mut kobject, name: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_kref_get"]
    pub fn kref_get(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_drm_c1_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_drm_c1_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_create_worker_on_node(flags: u32, node: i32, namefmt: *mut u8, ...) -> *mut kthread_worker;
    pub fn kthread_delayed_work_timer_fn(t: *mut timer_list);
    pub fn kthread_destroy_worker(worker: *mut kthread_worker);
    pub fn kthread_flush_work(work: *mut kthread_work);
    pub fn kthread_flush_worker(worker: *mut kthread_worker);
    pub fn kthread_queue_delayed_work(worker: *mut kthread_worker, dwork: *mut kthread_delayed_work, delay: u64) -> bool;
    pub fn kthread_queue_work(worker: *mut kthread_worker, work: *mut kthread_work) -> bool;
    pub fn kthread_should_stop() -> bool;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    pub fn kthread_worker_fn(worker_ptr: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c1_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c1_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c1_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c1_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_list_move_tail"]
    pub fn list_move_tail(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_drm_c1_mapping_set_gfp_mask"]
    pub fn mapping_set_gfp_mask(m: *mut address_space, mask: u32);
    #[link_name = "__kabi_wrap_msm_drm_c1_mdp4_kms_init"]
    pub fn mdp4_kms_init(dev: *mut drm_device) -> *mut msm_kms;
    #[link_name = "__kabi_wrap_msm_drm_c1_mdp5_kms_init"]
    pub fn mdp5_kms_init(dev: *mut drm_device) -> *mut msm_kms;
    #[link_name = "__kabi_wrap_msm_drm_c1_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_dma_buf_copy_vmperm(dmabuf: *mut dma_buf, vmids: *mut *mut i32, perms: *mut *mut i32, nr_acl_entries: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_mi_disp_debugfs_deinit"]
    pub fn mi_disp_debugfs_deinit(d_display: *mut core::ffi::c_void, disp_id: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_mi_disp_debugfs_init"]
    pub fn mi_disp_debugfs_init(d_display: *mut core::ffi::c_void, disp_id: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_mi_disp_log_deinit"]
    pub fn mi_disp_log_deinit();
    #[link_name = "__kabi_wrap_msm_drm_c1_mi_disp_log_init"]
    pub fn mi_disp_log_init() -> i32;
    pub fn mi_display_pwrkey_callback_set(arg0: Option<unsafe extern "C" fn(i32) -> i32>);
    pub fn mi_dsi_display_get_cmdline_panel_info(display: *mut dsi_display) -> *mut u8;
    #[link_name = "__kabi_wrap_msm_drm_c1_mi_get_panel_build_id"]
    pub fn mi_get_panel_build_id(mi_panel_id: u64, build_id: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c1_mi_get_panel_id"]
    pub fn mi_get_panel_id(mi_panel_id: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c1_mi_get_register_log_mask"]
    pub fn mi_get_register_log_mask(reg_val: u8) -> u32;
    pub fn mipi_dsi_dcs_set_display_brightness(dsi: *mut mipi_dsi_device, brightness: u16) -> i32;
    pub fn mipi_dsi_dcs_set_display_off(dsi: *mut mipi_dsi_device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_atomic_needs_modeset"]
    pub fn msm_atomic_needs_modeset(state: *mut drm_crtc_state, conn_state: *mut drm_connector_state) -> bool;
    pub fn msm_dma_unmap_all_for_dev(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_dsi_register"]
    pub fn msm_dsi_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_dsi_unregister"]
    pub fn msm_dsi_unregister();
    pub fn msm_dss_clk_set_rate(clk_arry: *mut dss_clk, num_clk: i32) -> i32;
    pub fn msm_dss_enable_clk(clk_arry: *mut dss_clk, num_clk: i32, enable: i32) -> i32;
    pub fn msm_dss_enable_vreg(in_vreg: *mut dss_vreg, num_vreg: i32, enable: i32) -> i32;
    pub fn msm_dss_get_clk(dev: *mut device, clk_arry: *mut dss_clk, num_clk: i32) -> i32;
    pub fn msm_dss_get_vreg(dev: *mut device, in_vreg: *mut dss_vreg, num_vreg: i32, enable: i32) -> i32;
    pub fn msm_dss_ioremap_byname(pdev: *mut platform_device, io_data: *mut dss_io_data, name: *const u8) -> i32;
    pub fn msm_dss_iounmap(io_data: *mut dss_io_data);
    pub fn msm_dss_mmrm_deregister(dev: *mut device, mp: *mut dss_module_power);
    pub fn msm_dss_put_clk(clk_arry: *mut dss_clk, num_clk: i32);
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_edp_register"]
    pub fn msm_edp_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_edp_unregister"]
    pub fn msm_edp_unregister();
    pub fn msm_ext_disp_deregister_intf(pdev: *mut platform_device, init_data: *mut msm_ext_disp_init_data) -> i32;
    pub fn msm_ext_disp_register_intf(pdev: *mut platform_device, init_data: *mut msm_ext_disp_init_data) -> i32;
    pub fn msm_hdcp_register();
    pub fn msm_hdcp_unregister();
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_is_mode_seamless"]
    pub fn msm_is_mode_seamless(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_is_mode_seamless_dms"]
    pub fn msm_is_mode_seamless_dms(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_is_mode_seamless_dyn_clk"]
    pub fn msm_is_mode_seamless_dyn_clk(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_is_mode_seamless_poms"]
    pub fn msm_is_mode_seamless_poms(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_is_mode_seamless_vrr"]
    pub fn msm_is_mode_seamless_vrr(mode: *const msm_display_mode) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_is_private_mode_changed"]
    pub fn msm_is_private_mode_changed(conn_state: *mut drm_connector_state) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_lease_drm_register"]
    pub fn msm_lease_drm_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_lease_drm_unregister"]
    pub fn msm_lease_drm_unregister();
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_mdss_destroy"]
    pub fn msm_mdss_destroy(dev: *mut drm_device);
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_mdss_disable"]
    pub fn msm_mdss_disable(mdss: *mut msm_mdss) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_mdss_enable"]
    pub fn msm_mdss_enable(mdss: *mut msm_mdss) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_mdss_init"]
    pub fn msm_mdss_init(dev: *mut drm_device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_mmu_init"]
    pub fn msm_mmu_init(mmu: *mut msm_mmu, dev: *mut device, funcs: *const msm_mmu_funcs);
    #[link_name = "__kabi_wrap_msm_drm_c1_msm_needs_vblank_pre_modeset"]
    pub fn msm_needs_vblank_pre_modeset(mode: *const msm_display_mode) -> bool;
    pub fn msm_sde_qtimer_install(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_drm_c1_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    pub fn qcom_iommu_enable_s1_translation(domain: *mut iommu_domain) -> i32;
    pub fn qcom_iommu_sid_switch(dev: *mut device, dir: u32) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn remove_proc_entry(arg0: *const u8, arg1: *mut proc_dir_entry);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn sched_set_fifo(p: *mut task_struct);
    pub fn sched_setscheduler(arg0: *mut task_struct, arg1: i32, arg2: *const sched_param) -> i32;
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    pub fn sde_cesta_get_core_clk_rate(cesta_index: u32) -> u64;
    pub fn sde_cesta_is_enabled(cesta_index: u32) -> bool;
    pub fn sde_cesta_register();
    pub fn sde_cesta_unregister();
    pub fn sde_connector_get_mode_info(conn: *mut drm_connector, drm_mode: *const drm_display_mode, sub_mode: *mut msm_sub_mode, mode_info: *mut msm_mode_info) -> i32;
    pub fn sde_connector_helper_bridge_disable(connector: *mut drm_connector);
    pub fn sde_dbg_debugfs_register(dev: *mut device) -> i32;
    pub fn sde_dbg_destroy();
    pub fn sde_dbg_init(dev: *mut device) -> i32;
    pub fn sde_detect_hdmi_monitor(input: *mut core::ffi::c_void) -> bool;
    pub fn sde_edid_deinit(input: *mut *mut core::ffi::c_void);
    pub fn sde_edid_init() -> *mut sde_edid_ctrl;
    pub fn sde_encoder_is_primary_display(drm_enc: *mut drm_encoder) -> bool;
    pub fn sde_encoder_wait_for_event(drm_enc: *mut drm_encoder, event: u32) -> i32;
    pub fn sde_evtlog_log(evtlog: *mut sde_dbg_evtlog, name: *const u8, line: i32, flag: i32, ...);
    pub fn sde_free_edid(input: *mut *mut core::ffi::c_void);
    pub fn sde_get_edid(connector: *mut drm_connector, adapter: *mut i2c_adapter, input: *mut *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_hdcp_state_name"]
    pub fn sde_hdcp_state_name(hdcp_state: u32) -> *const u8;
    pub fn sde_kms_info_add_keyint(info: *mut sde_kms_info, key: *const u8, value: i64);
    pub fn sde_kms_info_add_keystr(info: *mut sde_kms_info, key: *const u8, value: *const u8);
    pub fn sde_kms_info_reset(info: *mut sde_kms_info);
    pub fn sde_kms_init(dev: *mut drm_device) -> *mut msm_kms;
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_kms_is_suspend_blocked"]
    pub fn sde_kms_is_suspend_blocked(dev: *mut drm_device) -> bool;
    pub fn sde_power_data_bus_set_quota(phandle: *mut sde_power_handle, bus_id: u32, ab_quota: u64, ib_quota: u64) -> i32;
    pub fn sde_power_resource_deinit(pdev: *mut platform_device, phandle: *mut sde_power_handle);
    pub fn sde_power_resource_enable(phandle: *mut sde_power_handle, enable: bool, dev_idx: i32) -> i32;
    pub fn sde_power_resource_init(pdev: *mut platform_device, phandle: *mut sde_power_handle) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_rotator_register"]
    pub fn sde_rotator_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_rotator_smmu_driver_register"]
    pub fn sde_rotator_smmu_driver_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_rotator_smmu_driver_unregister"]
    pub fn sde_rotator_smmu_driver_unregister();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_rotator_unregister"]
    pub fn sde_rotator_unregister();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_rsc_register"]
    pub fn sde_rsc_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_rsc_rpmh_register"]
    pub fn sde_rsc_rpmh_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_rsc_unregister"]
    pub fn sde_rsc_unregister();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_shd_register"]
    pub fn sde_shd_register();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_shd_unregister"]
    pub fn sde_shd_unregister();
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_vm_lock"]
    pub fn sde_vm_lock(sde_kms: *mut sde_kms);
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_vm_owns_hw"]
    pub fn sde_vm_owns_hw(sde_kms: *mut sde_kms) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_sde_vm_unlock"]
    pub fn sde_vm_unlock(sde_kms: *mut sde_kms);
    pub fn sde_wb_config(drm_dev: *mut drm_device, data: *mut core::ffi::c_void, file_priv: *mut drm_file) -> i32;
    pub fn sde_wb_register();
    pub fn sde_wb_unregister();
    #[link_name = "__kabi_wrap_msm_drm_c1_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_msm_drm_c1_set_dma_ops"]
    pub fn set_dma_ops(dev: *mut device, dma_ops: *const dma_map_ops);
    pub fn sg_free_table(arg0: *mut sg_table);
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_size_mul"]
    pub fn size_mul(factor1: u64, factor2: u64) -> u64;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn thermal_cooling_device_unregister(arg0: *mut thermal_cooling_device);
    pub fn thermal_of_cooling_device_register(np: *mut device_node, cdev_id: u32, r#type: *const u8, data: *mut core::ffi::c_void, ops: *const thermal_cooling_device_ops) -> *mut thermal_cooling_device;
    #[link_name = "__kabi_wrap_msm_drm_c1_timeout_to_jiffies"]
    pub fn timeout_to_jiffies(timeout: *const i64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c1_to_hdmi_vco_hw"]
    pub fn to_hdmi_vco_hw(hw: *mut clk_hw) -> *mut hdmi_pll_vco_clk;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn vmap(pages: *mut *mut page, count: u32, flags: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    pub fn vsnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn vunmap(addr: *const core::ffi::c_void);
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: power_clk (19 symbols) ---
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn clk_get_rate(clk: *mut clk) -> u64;
    pub fn clk_hw_get_name(hw: *const clk_hw) -> *const u8;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_register(dev: *mut device, hw: *mut clk_hw) -> *mut clk;
    pub fn clk_set_parent(clk: *mut clk, parent: *mut clk) -> i32;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn devm_clk_bulk_get(dev: *mut device, num_clks: i32, clks: *mut clk_bulk_data) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn pm_runtime_enable(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_drm_c1_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_pm_runtime_put_sync"]
    pub fn pm_runtime_put_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_pm_runtime_resume_and_get"]
    pub fn pm_runtime_resume_and_get(dev: *mut device) -> i32;
    pub fn regulator_count_voltages(regulator: *mut regulator) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn panel_event_notification_trigger(tag: u32, notification: *mut panel_event_notification);
    pub fn qcom_smem_get(host: u32, item: u32, size: *mut u64) -> *mut core::ffi::c_void;
    // --- subsystem: string (18 symbols) ---
    pub fn kstrdup(s: *const u8, gfp: u32) -> *mut u8;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memparse(ptr: *const u8, retptr: *mut *mut u8) -> u64;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn skip_spaces(arg0: *const u8) -> *mut u8;
    pub fn strcasecmp(s1: *const u8, s2: *const u8) -> i32;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strim(arg0: *mut u8) -> *mut u8;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnchr(arg0: *const u8, arg1: u64, arg2: i32) -> *mut u8;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strpbrk(arg0: *const u8, arg1: *const u8) -> *mut u8;
    pub fn strrchr(arg0: *const u8, c: i32) -> *mut u8;
    pub fn strreplace(str: *mut u8, old: u8, new: u8) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (31 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_drm_c1___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_drm_c1___remove_wait_queue"]
    pub fn __remove_wait_queue(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn __wake_up_locked(wq_head: *mut wait_queue_head, mode: u32, nr: i32);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c1_atomic_add_unless"]
    pub fn atomic_add_unless(v: *mut atomic_t, a: i32, u: i32) -> bool;
    #[link_name = "__kabi_wrap_msm_drm_c1_atomic_cmpxchg"]
    pub fn atomic_cmpxchg(v: *mut atomic_t, old: i32, new: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_msm_drm_c1_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_msm_drm_c1_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn autoremove_wake_function(wq_entry: *mut wait_queue_entry, mode: u32, sync: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn complete_all(arg0: *mut completion);
    pub fn do_wait_intr(arg0: *mut wait_queue_head, arg1: *mut wait_queue_entry) -> i32;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_msm_drm_c1_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_lock_interruptible(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c1_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_drm_c1_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c1_spin_lock_irq"]
    pub fn spin_lock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c1_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c1_spin_unlock_irq"]
    pub fn spin_unlock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_msm_drm_c1_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_msm_drm_c1_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (12 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    #[link_name = "__kabi_wrap_msm_drm_c1_ktime_add_ms"]
    pub fn ktime_add_ms(kt: i64, msec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c1_ktime_compare"]
    pub fn ktime_compare(cmp1: i64, cmp2: i64) -> i32;
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c1_ktime_set"]
    pub fn ktime_set(secs: i64, nsecs: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c1_ktime_to_ns"]
    pub fn ktime_to_ns(kt: i64) -> i64;
    #[link_name = "__kabi_wrap_msm_drm_c1_ktime_us_delta"]
    pub fn ktime_us_delta(later: i64, earlier: i64) -> i64;
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_msm_drm_c1_ndelay"]
    pub fn ndelay(nsec: u64);
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_drm_c1_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_msm_drm_c1_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c1_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_msm_drm_c1_hdmi_util_1();
    pub fn __kabi_asm_msm_drm_c1_msm_atomic_2();
    pub fn __kabi_asm_msm_drm_c1_msm_atomic_3();
    pub fn __kabi_asm_msm_drm_c1_msm_drv_4();
    pub fn __kabi_asm_msm_drm_c1_msm_drv_5();
    pub fn __kabi_asm_msm_drm_c1_msm_drv_6();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_7();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_8();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_9();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_10();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_11();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_12();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_13();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_14();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_15();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_16();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_17();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_18();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_19();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_20();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_21();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_22();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_prime_23();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_vma_24();
    pub fn __kabi_asm_msm_drm_c1_msm_gem_vma_25();
    pub fn __kabi_asm_msm_drm_c1_msm_smmu_26();
    pub fn __kabi_asm_msm_drm_c1_msm_prop_27();
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut __tracepoint_sched_set_state_tp: tracepoint;
    pub static mut arm64_use_ng_mappings: bool;
    pub static mut cmd_set_prop_map: [*const u8; 151];
    pub static mut cmd_set_update_map: [*const u8; 24];
    pub static mut memstart_addr: i64;
    pub static param_ops_bool: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_string: kernel_param_ops;
    pub static mut sde_dbg_base_evtlog: *mut sde_dbg_evtlog;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
