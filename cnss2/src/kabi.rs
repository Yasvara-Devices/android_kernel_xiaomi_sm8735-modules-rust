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

// Kernel ABI Surface Summary (367 total, 125 static-inline wrappers in kabi_glue.c, 24 asm helpers):
//   [driver    ] 24 symbols
//   [io        ] 2 symbols
//   [irq_work  ] 18 symbols
//   [log       ] 8 symbols
//   [mm        ] 15 symbols
//   [of        ] 26 symbols
//   [other     ] 189 symbols
//   [power_clk ] 20 symbols
//   [qcom_ipc  ] 22 symbols
//   [string    ] 13 symbols
//   [sync      ] 23 symbols
//   [time      ] 6 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (24 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_cnss2_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss2_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_add(dev: *mut device) -> i32;
    pub fn device_del(dev: *mut device);
    #[link_name = "__kabi_wrap_cnss2_device_init_wakeup"]
    pub fn device_init_wakeup(dev: *mut device, enable: bool) -> i32;
    pub fn device_initialize(dev: *mut device);
    pub fn devm_device_add_group(dev: *mut device, grp: *const attribute_group) -> i32;
    pub fn devm_gpiod_get_optional(dev: *mut device, con_id: *const u8, flags: u32) -> *mut gpio_desc;
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_nvmem_cell_get(dev: *mut device, id: *const u8) -> *mut nvmem_cell;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_cnss2_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    #[link_name = "__kabi_wrap_cnss2_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    pub fn put_device(dev: *mut device);
    pub fn sysfs_create_link(kobj: *mut kobject, target: *mut kobject, name: *const u8) -> i32;
    pub fn sysfs_remove_link(kobj: *mut kobject, name: *const u8);
    pub fn sysfs_streq(s1: *const u8, s2: *const u8) -> bool;
    // --- subsystem: io (2 symbols) ---
    #[link_name = "__kabi_wrap_cnss2_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_cnss2_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (18 symbols) ---
    #[link_name = "__kabi_wrap_cnss2___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    pub fn disable_irq_nosync(irq: u32);
    #[link_name = "__kabi_wrap_cnss2_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_cnss2_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss2_irq_get_msi_desc"]
    pub fn irq_get_msi_desc(irq: u32) -> *mut msi_desc;
    #[link_name = "__kabi_wrap_cnss2_irq_set_affinity_hint"]
    pub fn irq_set_affinity_hint(irq: u32, m: *const cpumask) -> i32;
    #[link_name = "__kabi_wrap_cnss2_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_cnss2_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    pub fn request_threaded_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_cnss2_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_cnss2_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (8 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_hex_dump(m: *mut seq_file, prefix_str: *const u8, prefix_type: i32, rowsize: i32, groupsize: i32, buf: *const core::ffi::c_void, len: u64, ascii: bool);
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_cnss2_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (15 symbols) ---
    #[link_name = "__kabi_wrap_cnss2__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss2__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss2__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss2_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_cnss2_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_alloc_attrs(dev: *mut device, size: u64, dma_handle: *mut u64, flag: u32, attrs: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss2_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_free_attrs(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64, attrs: u64);
    #[link_name = "__kabi_wrap_cnss2_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_get_sgtable_attrs(dev: *mut device, sgt: *mut sg_table, cpu_addr: *mut core::ffi::c_void, dma_addr: u64, size: u64, attrs: u64) -> i32;
    pub fn dma_set_coherent_mask(dev: *mut device, mask: u64) -> i32;
    pub fn dma_set_mask(dev: *mut device, mask: u64) -> i32;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    // --- subsystem: of (26 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_find_compatible_node(from: *mut device_node, r#type: *const u8, compat: *const u8) -> *mut device_node;
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    #[link_name = "__kabi_wrap_cnss2_of_find_matching_node"]
    pub fn of_find_matching_node(from: *mut device_node, matches: *const of_device_id) -> *mut device_node;
    pub fn of_find_node_by_name(from: *mut device_node, name: *const u8) -> *mut device_node;
    #[link_name = "__kabi_wrap_cnss2_of_find_node_by_path"]
    pub fn of_find_node_by_path(path: *const u8) -> *mut device_node;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_match_device(matches: *const of_device_id, dev: *const device) -> *const of_device_id;
    #[link_name = "__kabi_wrap_cnss2_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_cnss2_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_cnss2_of_parse_phandle_with_args"]
    pub fn of_parse_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8, index: i32, out_args: *mut of_phandle_args) -> i32;
    #[link_name = "__kabi_wrap_cnss2_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_cnss2_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_cnss2_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_cnss2_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_cnss2_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_of_reserved_mem_device_init"]
    pub fn of_reserved_mem_device_init(dev: *mut device) -> i32;
    pub fn of_translate_dma_region(dev: *mut device_node, addr: *const u32, start: *mut u64, length: *mut u64) -> *const u32;
    // --- subsystem: other (189 symbols) ---
    #[link_name = "__kabi_wrap_cnss2_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_cnss2_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_cnss2___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn __compiletime_assert_747();
    pub fn __compiletime_assert_750();
    pub fn __compiletime_assert_753();
    pub fn __compiletime_assert_756();
    pub fn __compiletime_assert_759();
    pub fn __compiletime_assert_762();
    pub fn __compiletime_assert_783();
    pub fn __compiletime_assert_793();
    #[link_name = "__kabi_wrap_cnss2___might_resched"]
    pub fn __might_resched(file: *const u8, line: i32, offsets: u32);
    pub fn __pci_register_driver(arg0: *mut pci_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn __pm_relax(ws: *mut wakeup_source);
    #[link_name = "__kabi_wrap_cnss2__cond_resched"]
    pub fn _cond_resched() -> i32;
    #[link_name = "__kabi_wrap_cnss2_arch_irqs_disabled_flags"]
    pub fn arch_irqs_disabled_flags(flags: u64) -> bool;
    #[link_name = "__kabi_wrap_cnss2_arch_local_save_flags"]
    pub fn arch_local_save_flags() -> u64;
    #[link_name = "__kabi_wrap_cnss2_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn cnss_deinitialize_prealloc_pool();
    #[link_name = "__kabi_wrap_cnss2_cnss_get_host_build_type"]
    pub fn cnss_get_host_build_type() -> u32;
    #[link_name = "__kabi_wrap_cnss2_cnss_get_host_timestamp"]
    pub fn cnss_get_host_timestamp(plat_priv: *mut cnss_plat_data) -> u64;
    #[link_name = "__kabi_wrap_cnss2_cnss_get_monotonic_boottime_us"]
    pub fn cnss_get_monotonic_boottime_us() -> u64;
    #[link_name = "__kabi_wrap_cnss2_cnss_get_pci_priv"]
    pub fn cnss_get_pci_priv(pci_dev: *mut pci_dev) -> *mut cnss_pci_data;
    pub fn cnss_initialize_prealloc_pool(device_id: u64);
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_get_auto_suspended"]
    pub fn cnss_pci_get_auto_suspended(bus_priv: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_get_drv_connected"]
    pub fn cnss_pci_get_drv_connected(bus_priv: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_get_drv_supported"]
    pub fn cnss_pci_get_drv_supported(pci_priv: *mut cnss_pci_data) -> bool;
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_get_monitor_wake_intr"]
    pub fn cnss_pci_get_monitor_wake_intr(bus_priv: *mut core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_priv_to_plat_priv"]
    pub fn cnss_pci_priv_to_plat_priv(bus_priv: *mut core::ffi::c_void) -> *mut cnss_plat_data;
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_set_auto_suspended"]
    pub fn cnss_pci_set_auto_suspended(bus_priv: *mut core::ffi::c_void, val: i32);
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_set_drv_connected"]
    pub fn cnss_pci_set_drv_connected(bus_priv: *mut core::ffi::c_void, val: i32);
    #[link_name = "__kabi_wrap_cnss2_cnss_pci_set_monitor_wake_intr"]
    pub fn cnss_pci_set_monitor_wake_intr(bus_priv: *mut core::ffi::c_void, val: bool);
    pub fn cnss_plat_ipc_qmi_daemon_config() -> *mut cnss_plat_ipc_daemon_config;
    pub fn cnss_plat_ipc_qmi_file_download(client_id: i32, file_name: *mut u8, buf: *mut u8, size: *mut u32, rddm_seg: *mut *mut u8, rddm_entries: u32, rddm_seg_len: u32) -> i32;
    pub fn cnss_plat_ipc_qmi_file_upload(client_id: i32, file_name: *mut u8, file_buf: *mut u8, file_size: u32, rddm_seg: *mut *mut u8, rddm_entries: u32, rddm_seg_len: u32) -> i32;
    pub fn cnss_plat_ipc_register(client_id: i32, connection_update_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, cb_ctx: *mut core::ffi::c_void) -> i32;
    pub fn cnss_plat_ipc_unregister(client_id: i32, cb_ctx: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_cnss2_cnss_set_pci_priv"]
    pub fn cnss_set_pci_priv(pci_dev: *mut pci_dev, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_cnss2_cnss_timer_delete"]
    pub fn cnss_timer_delete(timer: *mut timer_list) -> i32;
    #[link_name = "__kabi_wrap_cnss2_cnss_timer_delete_sync"]
    pub fn cnss_timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn cnss_utils_register_status_notifier(status_type: u32, status_update_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, cb_ctx: *mut core::ffi::c_void) -> i32;
    pub fn cnss_utils_update_device_type(device_type: i32) -> i32;
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_del(arg0: *mut device, arg1: *const component_ops);
    #[link_name = "__kabi_wrap_cnss2_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn cpu_latency_qos_add_request(req: *mut pm_qos_request, value: i32);
    pub fn cpu_latency_qos_remove_request(req: *mut pm_qos_request);
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn firmware_request_nowarn(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_cnss2_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_cnss2_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_cnss2_genlmsg_multicast"]
    pub fn genlmsg_multicast(family: *const genl_family, skb: *mut sk_buff, portid: u32, group: u32, flags: u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss2_get_cpu_mask"]
    pub fn get_cpu_mask(cpu: u32) -> *const cpumask;
    #[link_name = "__kabi_wrap_cnss2_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_cnss2_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_cnss2_gpio_get_value"]
    pub fn gpio_get_value(gpio: u32) -> i32;
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_cnss2_gpio_set_value"]
    pub fn gpio_set_value(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_cnss2_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_set_fault_handler(domain: *mut iommu_domain, handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>, token: *mut core::ffi::c_void);
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    pub fn kernel_connect(sock: *mut socket, addr: *mut sockaddr_unsized, addrlen: i32, flags: i32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_kstrtou64_from_user"]
    pub fn kstrtou64_from_user(s: *const u8, count: u64, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_cnss2_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_cnss2_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_cnss2_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_cnss2_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_cnss2_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_cnss2_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_cnss2_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mhi_alloc_controller() -> *mut mhi_controller;
    pub fn mhi_controller_set_base(mhi_cntrl: *mut mhi_controller, base: u64);
    pub fn mhi_controller_set_bw_scale_cb(mhi_cntrl: *mut mhi_controller, cb_func: Option<unsafe extern "C" fn(*mut mhi_controller, *mut mhi_link_info) -> i32>);
    pub fn mhi_debug_reg_dump(mhi_cntrl: *mut mhi_controller);
    pub fn mhi_device_get_sync(mhi_dev: *mut mhi_device) -> i32;
    pub fn mhi_device_get_sync_atomic(mhi_dev: *mut mhi_device, timeout_us: i32, in_panic: bool) -> i32;
    pub fn mhi_device_put(mhi_dev: *mut mhi_device);
    pub fn mhi_download_rddm_image(mhi_cntrl: *mut mhi_controller, in_panic: bool) -> i32;
    pub fn mhi_force_rddm_mode(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_force_reset(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_free_controller(mhi_cntrl: *mut mhi_controller);
    pub fn mhi_get_exec_env(mhi_cntrl: *mut mhi_controller) -> u32;
    pub fn mhi_pm_fast_resume(mhi_cntrl: *mut mhi_controller, notify_clients: bool) -> i32;
    pub fn mhi_pm_fast_suspend(mhi_cntrl: *mut mhi_controller, notify_clients: bool) -> i32;
    pub fn mhi_pm_resume(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_pm_resume_force(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_pm_suspend(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_power_down(mhi_cntrl: *mut mhi_controller, graceful: bool);
    pub fn mhi_prepare_for_power_up(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_register_controller(mhi_cntrl: *mut mhi_controller, config: *const mhi_controller_config) -> i32;
    pub fn mhi_report_error(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_scan_rddm_cookie(mhi_cntrl: *mut mhi_controller, cookie: u32) -> bool;
    pub fn mhi_set_m2_timeout_ms(mhi_cntrl: *mut mhi_controller, timeout: u32);
    pub fn mhi_sync_power_up(mhi_cntrl: *mut mhi_controller) -> i32;
    pub fn mhi_unprepare_after_power_down(mhi_cntrl: *mut mhi_controller);
    pub fn mhi_unregister_controller(mhi_cntrl: *mut mhi_controller);
    #[link_name = "__kabi_wrap_cnss2_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_gpio_mpm_wake_set(gpio: u32, enable: bool) -> i32;
    pub fn msm_pcie_allow_l1(pci_dev: *mut pci_dev) -> i32;
    pub fn msm_pcie_deregister_event(reg: *mut msm_pcie_register_event) -> i32;
    pub fn msm_pcie_enumerate(rc_idx: u32) -> i32;
    pub fn msm_pcie_pm_control(pm_opt: u32, busnr: u32, user: *mut core::ffi::c_void, data: *mut core::ffi::c_void, options: u32) -> i32;
    pub fn msm_pcie_prevent_l1(pci_dev: *mut pci_dev) -> i32;
    pub fn msm_pcie_reg_dump(pci_dev: *mut pci_dev, buff: *mut u8, len: u32) -> i32;
    pub fn msm_pcie_register_event(reg: *mut msm_pcie_register_event) -> i32;
    pub fn msm_pcie_set_link_bandwidth(pci_dev: *mut pci_dev, target_link_speed: u16, target_link_width: u16) -> i32;
    pub fn msm_pcie_set_target_link_speed(rc_idx: u32, target_link_speed: u32, force: bool) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_get_flag"]
    pub fn nla_get_flag(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_get_s32"]
    pub fn nla_get_s32(nla: *const nlattr) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_put_flag"]
    pub fn nla_put_flag(skb: *mut sk_buff, attrtype: i32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_put_s32"]
    pub fn nla_put_s32(skb: *mut sk_buff, attrtype: i32, value: i32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_put_string"]
    pub fn nla_put_string(skb: *mut sk_buff, attrtype: i32, str: *const u8) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_put_u8"]
    pub fn nla_put_u8(skb: *mut sk_buff, attrtype: i32, value: u8) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_nlmsg_free"]
    pub fn nlmsg_free(skb: *mut sk_buff);
    pub fn nvmem_cell_write(cell: *mut nvmem_cell, buf: *mut core::ffi::c_void, len: u64) -> i32;
    pub fn panic(fmt: *const u8, ...);
    pub fn pci_alloc_irq_vectors(dev: *mut pci_dev, min_vecs: u32, max_vecs: u32, flags: u32) -> i32;
    pub fn pci_assign_resource(dev: *mut pci_dev, i: i32) -> i32;
    pub fn pci_clear_master(dev: *mut pci_dev);
    pub fn pci_dev_present(ids: *const pci_device_id) -> i32;
    pub fn pci_disable_device(dev: *mut pci_dev);
    pub fn pci_enable_device(dev: *mut pci_dev) -> i32;
    pub fn pci_free_irq_vectors(dev: *mut pci_dev);
    pub fn pci_iomap(dev: *mut pci_dev, bar: i32, max: u64) -> *mut core::ffi::c_void;
    pub fn pci_iounmap(dev: *mut pci_dev, arg1: *mut core::ffi::c_void);
    pub fn pci_irq_vector(dev: *mut pci_dev, nr: u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_pci_is_enabled"]
    pub fn pci_is_enabled(pdev: *mut pci_dev) -> i32;
    pub fn pci_load_and_free_saved_state(dev: *mut pci_dev, state: *mut *mut pci_saved_state) -> i32;
    pub fn pci_load_saved_state(dev: *mut pci_dev, state: *mut pci_saved_state) -> i32;
    pub fn pci_read_config_dword(dev: *const pci_dev, r#where: i32, val: *mut u32) -> i32;
    pub fn pci_read_config_word(dev: *const pci_dev, r#where: i32, val: *mut u16) -> i32;
    pub fn pci_release_region(arg0: *mut pci_dev, arg1: i32);
    pub fn pci_request_region(arg0: *mut pci_dev, arg1: i32, arg2: *const u8) -> i32;
    pub fn pci_restore_state(dev: *mut pci_dev);
    pub fn pci_save_state(dev: *mut pci_dev) -> i32;
    pub fn pci_set_master(dev: *mut pci_dev);
    pub fn pci_set_power_state(dev: *mut pci_dev, state: i32) -> i32;
    pub fn pci_store_saved_state(dev: *mut pci_dev) -> *mut pci_saved_state;
    pub fn pci_unregister_driver(dev: *mut pci_driver);
    pub fn pcie_capability_read_word(dev: *mut pci_dev, pos: i32, val: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_cnss2_pcie_find_root_port"]
    pub fn pcie_find_root_port(dev: *mut pci_dev) -> *mut pci_dev;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn pm_relax(dev: *mut device);
    #[link_name = "__kabi_wrap_cnss2_pm_request_autosuspend"]
    pub fn pm_request_autosuspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_cnss2_pm_request_resume"]
    pub fn pm_request_resume(dev: *mut device) -> i32;
    pub fn pm_stay_awake(dev: *mut device);
    pub fn pm_system_wakeup();
    pub fn pm_wakeup_ws_event(ws: *mut wakeup_source, msec: u32, hard: bool);
    #[link_name = "__kabi_wrap_cnss2_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn register_reboot_notifier(arg0: *mut notifier_block) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware_direct(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_cnss2_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    #[link_name = "__kabi_wrap_cnss2_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn sg_free_table(arg0: *mut sg_table);
    #[link_name = "__kabi_wrap_cnss2_sg_page"]
    pub fn sg_page(sg: *mut scatterlist) -> *mut page;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn stack_trace_print(trace: *const u64, nr_entries: u32, spaces: i32);
    pub fn stack_trace_save_tsk(task: *mut task_struct, store: *mut u64, size: u32, skipnr: u32) -> u32;
    #[link_name = "__kabi_wrap_cnss2_test_and_set_bit"]
    pub fn test_and_set_bit(nr: i64, addr: *mut u64) -> bool;
    pub fn thermal_cooling_device_unregister(arg0: *mut thermal_cooling_device);
    pub fn thermal_of_cooling_device_register(np: *mut device_node, cdev_id: u32, r#type: *const u8, data: *mut core::ffi::c_void, ops: *const thermal_cooling_device_ops) -> *mut thermal_cooling_device;
    #[link_name = "__kabi_wrap_cnss2_to_pci_dev"]
    pub fn to_pci_dev(dev: *const device) -> *mut pci_dev;
    pub fn unregister_reboot_notifier(arg0: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_cnss2_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: power_clk (20 symbols) ---
    #[link_name = "__kabi_wrap_cnss2_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_cnss2_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_clk_put(dev: *mut device, clk: *mut clk);
    pub fn devm_regulator_get_optional(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn devm_regulator_put(regulator: *mut regulator);
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    #[link_name = "__kabi_wrap_cnss2_pm_runtime_get"]
    pub fn pm_runtime_get(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_cnss2_pm_runtime_get_noresume"]
    pub fn pm_runtime_get_noresume(dev: *mut device);
    #[link_name = "__kabi_wrap_cnss2_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_cnss2_pm_runtime_mark_last_busy"]
    pub fn pm_runtime_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_cnss2_pm_runtime_put_autosuspend"]
    pub fn pm_runtime_put_autosuspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_cnss2_pm_runtime_put_noidle"]
    pub fn pm_runtime_put_noidle(dev: *mut device);
    #[link_name = "__kabi_wrap_cnss2_pm_runtime_resume"]
    pub fn pm_runtime_resume(dev: *mut device) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (22 symbols) ---
    pub fn cmd_db_read_addr(resource_id: *const u8) -> u32;
    pub fn cmd_db_ready() -> i32;
    pub fn dump_enabled() -> bool;
    pub fn mbox_free_channel(chan: *mut mbox_chan);
    pub fn mbox_request_channel(cl: *mut mbox_client, index: i32) -> *mut mbox_chan;
    pub fn mbox_send_message(chan: *mut mbox_chan, mssg: *mut core::ffi::c_void) -> i32;
    pub fn msm_dump_data_register_nominidump(id: u32, entry: *mut msm_dump_entry) -> i32;
    pub fn msm_minidump_add_region(entry: *const md_region) -> i32;
    pub fn msm_minidump_remove_region(entry: *const md_region) -> i32;
    pub fn qcom_dump(head: *mut list_head, dev: *mut device) -> i32;
    pub fn qcom_elf_dump(segs: *mut list_head, dev: *mut device, class: u8) -> i32;
    pub fn qcom_smem_get(host: u32, item: u32, size: *mut u64) -> *mut core::ffi::c_void;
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
    // --- subsystem: string (13 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kstrdup(s: *const u8, gfp: u32) -> *mut u8;
    pub fn memchr(arg0: *const core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memmove(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (23 symbols) ---
    #[link_name = "__kabi_wrap_cnss2___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_cnss2_atomic_dec_return"]
    pub fn atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_cnss2_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_cnss2_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    pub fn atomic_notifier_chain_register(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn atomic_notifier_chain_unregister(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_cnss2_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_cnss2_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_cnss2_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_cnss2_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_cnss2_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_cnss2_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_cnss2_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    pub fn wait_for_completion_killable(x: *mut completion) -> i32;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (6 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_cnss2_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_cnss2_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_cnss2_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_cnss2_main_1();
    pub fn __kabi_asm_cnss2_main_2();
    pub fn __kabi_asm_cnss2_main_3();
    pub fn __kabi_asm_cnss2_main_4();
    pub fn __kabi_asm_cnss2_main_5();
    pub fn __kabi_asm_cnss2_main_6();
    pub fn __kabi_asm_cnss2_main_7();
    pub fn __kabi_asm_cnss2_main_8();
    pub fn __kabi_asm_cnss2_main_9();
    pub fn __kabi_asm_cnss2_main_10();
    pub fn __kabi_asm_cnss2_pci_11();
    pub fn __kabi_asm_cnss2_pci_12();
    pub fn __kabi_asm_cnss2_pci_13();
    pub fn __kabi_asm_cnss2_pci_14();
    pub fn __kabi_asm_cnss2_pci_15();
    pub fn __kabi_asm_cnss2_pci_16();
    pub fn __kabi_asm_cnss2_pci_17();
    pub fn __kabi_asm_cnss2_pci_18();
    pub fn __kabi_asm_cnss2_pci_19();
    pub fn __kabi_asm_cnss2_qmi_20();
    pub fn __kabi_asm_cnss2_qmi_21();
    pub fn __kabi_asm_cnss2_qmi_22();
    pub fn __kabi_asm_cnss2_qmi_23();
    pub fn __kabi_asm_cnss2_pci_qcom_24();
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
    pub static mut memstart_addr: i64;
    pub static mut panic_notifier_list: atomic_notifier_head;
    pub static qmi_response_type_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_antenna_grant_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_antenna_grant_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_antenna_switch_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_antenna_switch_resp_msg_v01_ei: [qmi_elem_info; 0];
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
    pub static mut wlfw_driver_async_data_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_dynamic_feature_mask_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_dynamic_feature_mask_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_fw_init_done_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_fw_mem_ready_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_fw_ready_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_get_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_get_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_host_cap_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_host_cap_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ind_register_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ind_register_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ini_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_ini_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_m3_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_m3_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_mac_addr_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_mac_addr_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_misc_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_misc_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_pcie_gen_switch_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_pcie_gen_switch_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_pin_connect_result_ind_msg_v01_ei: [qmi_elem_info; 0];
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
    pub static mut wlfw_request_mem_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_respond_get_info_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_respond_mem_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_respond_mem_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_soft_sku_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_soft_sku_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_subsys_restart_level_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_subsys_restart_level_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_tme_lite_info_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_tme_lite_info_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wfc_call_status_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wfc_call_status_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wfc_call_twt_config_ind_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_cfg_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_cfg_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_mode_req_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_wlan_mode_resp_msg_v01_ei: [qmi_elem_info; 0];
    pub static mut wlfw_xo_trim_ind_msg_v01_ei: [qmi_elem_info; 0];
}
