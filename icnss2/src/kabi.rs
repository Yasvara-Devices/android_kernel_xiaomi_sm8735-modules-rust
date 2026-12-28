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

// Kernel ABI Surface Summary (276 total, 101 static-inline wrappers in kabi_glue.c, 69 asm helpers):
//   [driver    ] 30 symbols
//   [io        ] 2 symbols
//   [irq_work  ] 11 symbols
//   [log       ] 8 symbols
//   [mm        ] 11 symbols
//   [of        ] 28 symbols
//   [other     ] 108 symbols
//   [power_clk ] 18 symbols
//   [qcom_ipc  ] 23 symbols
//   [string    ] 9 symbols
//   [sync      ] 22 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (30 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_icnss2_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    #[link_name = "__kabi_wrap_icnss2_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_add(dev: *mut device) -> i32;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_del(dev: *mut device);
    #[link_name = "__kabi_wrap_icnss2_device_init_wakeup"]
    pub fn device_init_wakeup(dev: *mut device, enable: bool) -> i32;
    pub fn device_initialize(dev: *mut device);
    pub fn device_unregister(dev: *mut device);
    pub fn devm_device_add_group(dev: *mut device, grp: *const attribute_group) -> i32;
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_nvmem_cell_get(dev: *mut device, id: *const u8) -> *mut nvmem_cell;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    #[link_name = "__kabi_wrap_icnss2_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    pub fn put_device(dev: *mut device);
    #[link_name = "__kabi_wrap_icnss2_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    pub fn sysfs_create_link(kobj: *mut kobject, target: *mut kobject, name: *const u8) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    pub fn sysfs_remove_link(kobj: *mut kobject, name: *const u8);
    // --- subsystem: io (2 symbols) ---
    #[link_name = "__kabi_wrap_icnss2_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    // --- subsystem: irq_work (11 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_icnss2___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    pub fn enable_irq(irq: u32);
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_icnss2_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_icnss2_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (8 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_hex_dump(m: *mut seq_file, prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_icnss2_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (11 symbols) ---
    #[link_name = "__kabi_wrap_icnss2__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_map_resource(dev: *mut device, phys_addr: u64, size: u64, dir: u32, attrs: u64) -> u64;
    #[link_name = "__kabi_wrap_icnss2_dma_mapping_error"]
    pub fn dma_mapping_error(dev: *mut device, dma_addr: u64) -> i32;
    #[link_name = "__kabi_wrap_icnss2_dmam_alloc_coherent"]
    pub fn dmam_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (28 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    #[link_name = "__kabi_wrap_icnss2_of_fdt_get_ddrtype"]
    pub fn of_fdt_get_ddrtype() -> i32;
    pub fn of_find_compatible_node(from: *mut device_node, r#type: *const u8, compat: *const u8) -> *mut device_node;
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    #[link_name = "__kabi_wrap_icnss2_of_find_matching_node"]
    pub fn of_find_matching_node(from: *mut device_node, matches: *const of_device_id) -> *mut device_node;
    pub fn of_find_node_by_name(from: *mut device_node, name: *const u8) -> *mut device_node;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_icnss2_of_get_address"]
    pub fn of_get_address(dev: *mut device_node, index: i32, size: *mut u64, flags: *mut u32) -> *const u32;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_irq_get_byname(dev: *mut device_node, name: *const u8) -> i32;
    pub fn of_match_device(matches: *const of_device_id, dev: *const device) -> *const of_device_id;
    #[link_name = "__kabi_wrap_icnss2_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_icnss2_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_icnss2_of_parse_phandle_with_args"]
    pub fn of_parse_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8, index: i32, out_args: *mut of_phandle_args) -> i32;
    #[link_name = "__kabi_wrap_icnss2_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_icnss2_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_icnss2_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_icnss2_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_icnss2_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    pub fn of_translate_address(np: *mut device_node, addr: *const u32) -> u64;
    pub fn of_translate_dma_region(dev: *mut device_node, addr: *const u32, start: *mut u64, length: *mut u64) -> *const u32;
    // --- subsystem: other (108 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_icnss2_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_icnss2___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn __compiletime_assert_531();
    pub fn __compiletime_assert_534();
    pub fn __compiletime_assert_537();
    pub fn __compiletime_assert_540();
    pub fn __compiletime_assert_773();
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_icnss2_arch_irqs_disabled_flags"]
    pub fn arch_irqs_disabled_flags(flags: u64) -> bool;
    #[link_name = "__kabi_wrap_icnss2_arch_local_save_flags"]
    pub fn arch_local_save_flags() -> u64;
    #[link_name = "__kabi_wrap_icnss2_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn cnss_deinitialize_prealloc_pool();
    pub fn cnss_initialize_prealloc_pool(device_id: u64);
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_del(arg0: *mut device, arg1: *const component_ops);
    #[link_name = "__kabi_wrap_icnss2_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn devres_release(dev: *mut device, release: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, r#match: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>, match_data: *mut core::ffi::c_void) -> i32;
    pub fn firmware_request_nowarn(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_icnss2_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_icnss2_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_icnss2_genlmsg_multicast"]
    pub fn genlmsg_multicast(family: *const genl_family, skb: *mut sk_buff, portid: u32, group: u32, flags: u32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_icnss2_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_icnss2_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_gpio_get_value"]
    pub fn gpio_get_value(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    #[link_name = "__kabi_wrap_icnss2_icnss_gpio_bias_str"]
    pub fn icnss_gpio_bias_str(value: i32) -> *const u8;
    #[link_name = "__kabi_wrap_icnss2_icnss_gpio_direction_str"]
    pub fn icnss_gpio_direction_str(value: i32) -> *const u8;
    #[link_name = "__kabi_wrap_icnss2_icnss_gpio_intr_trigger_str"]
    pub fn icnss_gpio_intr_trigger_str(value: i32) -> *const u8;
    #[link_name = "__kabi_wrap_icnss2_icnss_gpio_name_str"]
    pub fn icnss_gpio_name_str(value: i32) -> *const u8;
    #[link_name = "__kabi_wrap_icnss2_icnss_gpio_output_str"]
    pub fn icnss_gpio_output_str(value: i32) -> *const u8;
    #[link_name = "__kabi_wrap_icnss2_icnss_gpio_type_str"]
    pub fn icnss_gpio_type_str(value: i32) -> *const u8;
    #[link_name = "__kabi_wrap_icnss2_icnss_timer_delete"]
    pub fn icnss_timer_delete(timer: *mut timer_list) -> i32;
    #[link_name = "__kabi_wrap_icnss2_ida_alloc_max"]
    pub fn ida_alloc_max(ida: *mut ida, max: u32, gfp: u32) -> i32;
    pub fn ida_free(arg0: *mut ida, id: u32);
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_set_fault_handler(domain: *mut iommu_domain, handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>, token: *mut core::ffi::c_void);
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    pub fn kernel_connect(sock: *mut socket, addr: *mut sockaddr_unsized, addrlen: i32, flags: i32) -> i32;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_put(kobj: *mut kobject);
    #[link_name = "__kabi_wrap_icnss2_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_kstrtou32_from_user"]
    pub fn kstrtou32_from_user(s: *const u8, count: u64, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_kstrtou64"]
    pub fn kstrtou64(s: *const u8, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_icnss2_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_icnss2_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_icnss2_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_icnss2_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_icnss2_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_icnss2_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_icnss2_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_gpio_mpm_wake_set(gpio: u32, enable: bool) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_icnss2_nla_put_string"]
    pub fn nla_put_string(skb: *mut sk_buff, attrtype: i32, str: *const u8) -> i32;
    #[link_name = "__kabi_wrap_icnss2_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_icnss2_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_icnss2_nlmsg_free"]
    pub fn nlmsg_free(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_icnss2_notifier_from_errno"]
    pub fn notifier_from_errno(err: i32) -> i32;
    pub fn nvmem_cell_read(cell: *mut nvmem_cell, len: *mut u64) -> *mut core::ffi::c_void;
    pub fn nvmem_cell_write(cell: *mut nvmem_cell, buf: *mut core::ffi::c_void, len: u64) -> i32;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn pm_relax(dev: *mut device);
    #[link_name = "__kabi_wrap_icnss2_pm_request_autosuspend"]
    pub fn pm_request_autosuspend(dev: *mut device) -> i32;
    pub fn pm_stay_awake(dev: *mut device);
    pub fn power_supply_changed(psy: *mut power_supply);
    pub fn power_supply_get_by_name(name: *const u8) -> *mut power_supply;
    pub fn power_supply_get_property(psy: *mut power_supply, psp: u32, val: *mut power_supply_propval) -> i32;
    pub fn power_supply_put(psy: *mut power_supply);
    pub fn power_supply_reg_notifier(nb: *mut notifier_block) -> i32;
    pub fn power_supply_unreg_notifier(nb: *mut notifier_block);
    #[link_name = "__kabi_wrap_icnss2_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn qcom_register_early_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    pub fn qcom_unregister_early_ssr_notifier(notify: *mut core::ffi::c_void, nb: *mut notifier_block) -> i32;
    pub fn qcom_unregister_ssr_notifier(notify: *mut core::ffi::c_void, nb: *mut notifier_block) -> i32;
    pub fn register_reboot_notifier(arg0: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_icnss2_register_trace_android_vh_rproc_recovery_set"]
    pub fn register_trace_android_vh_rproc_recovery_set(probe: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut rproc)>, data: *mut core::ffi::c_void) -> i32;
    pub fn release_firmware(fw: *const firmware);
    #[link_name = "__kabi_wrap_icnss2_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn rproc_boot(rproc: *mut rproc) -> i32;
    pub fn rproc_get_by_phandle(phandle: u32) -> *mut rproc;
    pub fn rproc_put(rproc: *mut rproc);
    pub fn rproc_shutdown(rproc: *mut rproc) -> i32;
    #[link_name = "__kabi_wrap_icnss2_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_icnss2_test_and_clear_bit"]
    pub fn test_and_clear_bit(nr: i64, addr: *mut u64) -> bool;
    pub fn thermal_cooling_device_unregister(arg0: *mut thermal_cooling_device);
    pub fn thermal_of_cooling_device_register(np: *mut device_node, cdev_id: u32, r#type: *const u8, data: *mut core::ffi::c_void, ops: *const thermal_cooling_device_ops) -> *mut thermal_cooling_device;
    pub fn thermal_zone_get_temp(tz: *mut thermal_zone_device, temp: *mut i32) -> i32;
    pub fn thermal_zone_get_zone_by_name(name: *const u8) -> *mut thermal_zone_device;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn unregister_reboot_notifier(arg0: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_icnss2_unregister_trace_android_vh_rproc_recovery_set"]
    pub fn unregister_trace_android_vh_rproc_recovery_set(probe: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut rproc)>, data: *mut core::ffi::c_void) -> i32;
    // --- subsystem: power_clk (18 symbols) ---
    #[link_name = "__kabi_wrap_icnss2_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_icnss2_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_regulator_get_optional(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    pub fn pm_runtime_allow(dev: *mut device);
    #[link_name = "__kabi_wrap_icnss2_pm_runtime_disable"]
    pub fn pm_runtime_disable(dev: *mut device);
    pub fn pm_runtime_enable(dev: *mut device);
    pub fn pm_runtime_forbid(dev: *mut device);
    #[link_name = "__kabi_wrap_icnss2_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_icnss2_pm_runtime_put_sync"]
    pub fn pm_runtime_put_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_icnss2_pm_runtime_set_active"]
    pub fn pm_runtime_set_active(dev: *mut device) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (23 symbols) ---
    pub fn dump_enabled() -> bool;
    pub fn mbox_free_channel(chan: *mut mbox_chan);
    pub fn mbox_request_channel(cl: *mut mbox_client, index: i32) -> *mut mbox_chan;
    pub fn mbox_send_message(chan: *mut mbox_chan, mssg: *mut core::ffi::c_void) -> i32;
    pub fn pdr_add_lookup(pdr: *mut pdr_handle, service_name: *const u8, service_path: *const u8) -> *mut pdr_service;
    pub fn pdr_handle_alloc(status: Option<unsafe extern "C" fn(i32, *mut u8, *mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> *mut pdr_handle;
    pub fn pdr_handle_release(pdr: *mut pdr_handle);
    pub fn pdr_restart_pd(pdr: *mut pdr_handle, pds: *mut pdr_service) -> i32;
    pub fn qcom_dump(head: *mut list_head, dev: *mut device) -> i32;
    pub fn qcom_elf_dump(segs: *mut list_head, dev: *mut device, class: u8) -> i32;
    pub fn qcom_smem_state_get(dev: *mut device, con_id: *const u8, bit: *mut u32) -> *mut qcom_smem_state;
    pub fn qcom_smem_state_update_bits(state: *mut qcom_smem_state, mask: u32, value: u32) -> i32;
    pub fn qmi_add_lookup(qmi: *mut qmi_handle, service: u32, version: u32, instance: u32) -> i32;
    pub fn qmi_handle_init(qmi: *mut qmi_handle, max_msg_len: u64, ops: *const qmi_ops, handlers: *const qmi_msg_handler) -> i32;
    pub fn qmi_handle_release(qmi: *mut qmi_handle);
    pub fn qmi_send_request(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, txn: *mut qmi_txn, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    pub fn qmi_txn_cancel(txn: *mut qmi_txn);
    pub fn qmi_txn_init(qmi: *mut qmi_handle, txn: *mut qmi_txn, ei: *const qmi_elem_info, c_struct: *mut core::ffi::c_void) -> i32;
    pub fn qmi_txn_wait(txn: *mut qmi_txn, timeout: u64) -> i32;
    pub fn qmp_get(dev: *mut device) -> *mut qmp;
    pub fn qmp_put(qmp: *mut qmp);
    pub fn qmp_send(qmp: *mut qmp, fmt: *const u8, ...) -> i32;
    pub fn socinfo_get_serial_number() -> u32;
    // --- subsystem: string (9 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memmove(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (22 symbols) ---
    #[link_name = "__kabi_wrap_icnss2___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_icnss2_atomic_dec_if_positive"]
    pub fn atomic_dec_if_positive(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_icnss2_atomic_dec_return"]
    pub fn atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_icnss2_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_icnss2_atomic_inc_not_zero"]
    pub fn atomic_inc_not_zero(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_icnss2_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_icnss2_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_icnss2_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_icnss2_atomic_try_cmpxchg"]
    pub fn atomic_try_cmpxchg(v: *mut atomic_t, old: *mut i32, new: i32) -> bool;
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_icnss2_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_icnss2_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_icnss2_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_icnss2_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_icnss2_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (5 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_icnss2_udelay"]
    pub fn udelay(usec: u64);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_icnss2_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_icnss2_main_1();
    pub fn __kabi_asm_icnss2_main_2();
    pub fn __kabi_asm_icnss2_main_3();
    pub fn __kabi_asm_icnss2_main_4();
    pub fn __kabi_asm_icnss2_main_5();
    pub fn __kabi_asm_icnss2_main_6();
    pub fn __kabi_asm_icnss2_main_7();
    pub fn __kabi_asm_icnss2_main_8();
    pub fn __kabi_asm_icnss2_main_9();
    pub fn __kabi_asm_icnss2_main_10();
    pub fn __kabi_asm_icnss2_main_11();
    pub fn __kabi_asm_icnss2_main_12();
    pub fn __kabi_asm_icnss2_qmi_13();
    pub fn __kabi_asm_icnss2_qmi_14();
    pub fn __kabi_asm_icnss2_qmi_15();
    pub fn __kabi_asm_icnss2_qmi_16();
    pub fn __kabi_asm_icnss2_qmi_17();
    pub fn __kabi_asm_icnss2_qmi_18();
    pub fn __kabi_asm_icnss2_qmi_19();
    pub fn __kabi_asm_icnss2_qmi_20();
    pub fn __kabi_asm_icnss2_qmi_21();
    pub fn __kabi_asm_icnss2_qmi_22();
    pub fn __kabi_asm_icnss2_qmi_23();
    pub fn __kabi_asm_icnss2_qmi_24();
    pub fn __kabi_asm_icnss2_qmi_25();
    pub fn __kabi_asm_icnss2_qmi_26();
    pub fn __kabi_asm_icnss2_qmi_27();
    pub fn __kabi_asm_icnss2_qmi_28();
    pub fn __kabi_asm_icnss2_qmi_29();
    pub fn __kabi_asm_icnss2_qmi_30();
    pub fn __kabi_asm_icnss2_qmi_31();
    pub fn __kabi_asm_icnss2_qmi_32();
    pub fn __kabi_asm_icnss2_qmi_33();
    pub fn __kabi_asm_icnss2_qmi_34();
    pub fn __kabi_asm_icnss2_qmi_35();
    pub fn __kabi_asm_icnss2_qmi_36();
    pub fn __kabi_asm_icnss2_qmi_37();
    pub fn __kabi_asm_icnss2_qmi_38();
    pub fn __kabi_asm_icnss2_qmi_39();
    pub fn __kabi_asm_icnss2_qmi_40();
    pub fn __kabi_asm_icnss2_qmi_41();
    pub fn __kabi_asm_icnss2_qmi_42();
    pub fn __kabi_asm_icnss2_qmi_43();
    pub fn __kabi_asm_icnss2_qmi_44();
    pub fn __kabi_asm_icnss2_qmi_45();
    pub fn __kabi_asm_icnss2_qmi_46();
    pub fn __kabi_asm_icnss2_qmi_47();
    pub fn __kabi_asm_icnss2_qmi_48();
    pub fn __kabi_asm_icnss2_qmi_49();
    pub fn __kabi_asm_icnss2_qmi_50();
    pub fn __kabi_asm_icnss2_qmi_51();
    pub fn __kabi_asm_icnss2_qmi_52();
    pub fn __kabi_asm_icnss2_qmi_53();
    pub fn __kabi_asm_icnss2_qmi_54();
    pub fn __kabi_asm_icnss2_qmi_55();
    pub fn __kabi_asm_icnss2_qmi_56();
    pub fn __kabi_asm_icnss2_qmi_57();
    pub fn __kabi_asm_icnss2_qmi_58();
    pub fn __kabi_asm_icnss2_qmi_59();
    pub fn __kabi_asm_icnss2_qmi_60();
    pub fn __kabi_asm_icnss2_qmi_61();
    pub fn __kabi_asm_icnss2_qmi_62();
    pub fn __kabi_asm_icnss2_qmi_63();
    pub fn __kabi_asm_icnss2_qmi_64();
    pub fn __kabi_asm_icnss2_qmi_65();
    pub fn __kabi_asm_icnss2_qmi_66();
    pub fn __kabi_asm_icnss2_qmi_67();
    pub fn __kabi_asm_icnss2_qmi_68();
    pub fn __kabi_asm_icnss2_qmi_69();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut dms_get_mac_address_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut dms_get_mac_address_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut ims_private_service_subscribe_ind_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut ims_private_service_subscribe_ind_rsp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut ims_private_service_wfc_call_status_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut ims_private_service_wfc_call_twt_config_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut ims_private_service_wfc_call_twt_config_rsp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut jiffies: u64;
    pub static mut kernel_kobj: *mut kobject;
    pub static param_ops_ulong: kernel_param_ops;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
    pub static mut wlfw_athdiag_read_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_athdiag_read_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_athdiag_write_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_athdiag_write_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_aux_uc_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_aux_uc_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_bdf_download_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_bdf_download_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_bmps_ctrl_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_bmps_ctrl_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_cal_done_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_cal_report_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_cal_report_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_cap_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_cap_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_device_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_device_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_driver_async_data_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_dynamic_feature_mask_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_dynamic_feature_mask_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_fw_init_done_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_fw_ready_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_get_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_get_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_host_cap_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_host_cap_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ind_register_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ind_register_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ini_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ini_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_m3_dump_upload_done_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_m3_dump_upload_done_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_m3_dump_upload_segments_req_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_m3_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_m3_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_mac_addr_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_mac_addr_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_misc_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_misc_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_msa_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_msa_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_msa_ready_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_msa_ready_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_msa_ready_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_pin_connect_result_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_power_save_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_config_download_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_config_download_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_data_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_data_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_free_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_mem_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_mem_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_mode_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_mode_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_req_mem_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_qdss_trace_save_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_rejuvenate_ack_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_rejuvenate_ack_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_rejuvenate_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_respond_get_info_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_shutdown_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_shutdown_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_soc_wake_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_soc_wake_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_subsys_restart_level_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_subsys_restart_level_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_vbatt_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_vbatt_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wfc_call_status_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wfc_call_status_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wfc_call_twt_config_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_cfg_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_cfg_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_hw_init_cfg_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_hw_init_cfg_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_mode_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_mode_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_xo_trim_ind_msg_v01_ei: [qmi_elem_info; 0];
}
