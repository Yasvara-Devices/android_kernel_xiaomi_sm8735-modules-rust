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

// Kernel ABI Surface Summary (275 total, 61 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 15 symbols
//   [log       ] 3 symbols
//   [mm        ] 10 symbols
//   [of        ] 18 symbols
//   [other     ] 191 symbols
//   [power_clk ] 5 symbols
//   [string    ] 13 symbols
//   [sync      ] 13 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (15 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    #[link_name = "__kabi_wrap_camera_c1_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    pub fn i3c_device_do_xfers(dev: *mut i3c_device, xfers: *mut i3c_xfer, nxfers: i32, mode: u32) -> i32;
    pub fn i3c_driver_register_with_owner(drv: *mut i3c_driver, owner: *mut module) -> i32;
    pub fn i3c_driver_unregister(drv: *mut i3c_driver);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_camera_c1_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c1_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_camera_c1_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_sysfs_remove_file"]
    pub fn sysfs_remove_file(kobj: *mut kobject, attr: *const attribute);
    // --- subsystem: log (3 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (10 symbols) ---
    pub fn __kvmalloc_node_noprof(size: u64, b: *mut [*mut kmem_cache; 14], align: u64, flags: u32, node: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c1__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c1__kvmalloc_array_node_noprof"]
    pub fn _kvmalloc_array_node_noprof(n: u64, size: u64, flags: u32, node: i32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c1__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_camera_c1_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: of (18 symbols) ---
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_of_find_node_by_path"]
    pub fn of_find_node_by_path(path: *const u8) -> *mut device_node;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_next_parent(node: *mut device_node) -> *mut device_node;
    pub fn of_get_parent(node: *const device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c1_of_node_full_name"]
    pub fn of_node_full_name(np: *const device_node) -> *const u8;
    #[link_name = "__kabi_wrap_camera_c1_of_node_get"]
    pub fn of_node_get(node: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_camera_c1_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_camera_c1_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_camera_c1_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    // --- subsystem: other (191 symbols) ---
    #[link_name = "__kabi_wrap_camera_c1_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_camera_c1_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __compiletime_assert_742();
    pub fn __pm_relax(ws: *mut wakeup_source);
    pub fn __pm_stay_awake(ws: *mut wakeup_source);
    #[link_name = "__kabi_wrap_camera_c1___simple_attr_check_format"]
    pub fn __simple_attr_check_format(fmt: *const u8, ...);
    pub fn __spi_register_driver(owner: *mut module, sdrv: *mut spi_driver) -> i32;
    pub fn cam_actuator_driver_exit();
    pub fn cam_actuator_driver_init() -> i32;
    pub fn cam_bps_exit_module();
    pub fn cam_bps_init_module() -> i32;
    #[link_name = "__kabi_wrap_camera_c1_cam_camera_spi_get_hlen"]
    pub fn cam_camera_spi_get_hlen(inst: *mut cam_camera_spi_inst) -> u16;
    pub fn cam_cci_client_ops(sd: *mut v4l2_subdev, cmd: u32, cci_ctrl: *mut cam_cci_ctrl) -> i32;
    pub fn cam_cci_dev_create_debugfs_entry(dev_name: *mut u8, dev_index: u32, dev_type: *mut u8, io_master_info: *mut camera_io_master, cci_i2c_master: u32, cci_debug: *mut *mut core::ffi::c_void) -> i32;
    pub fn cam_cci_dev_remove_debugfs_entry(cci_debug: *mut core::ffi::c_void);
    pub fn cam_cci_dev_rename_debugfs_entry(cci_debug: *mut core::ffi::c_void, device_name: *mut u8) -> i32;
    pub fn cam_cci_exit_module();
    pub fn cam_cci_get_subdev(cci_dev_index: i32) -> *mut v4l2_subdev;
    pub fn cam_cci_init_module() -> i32;
    pub fn cam_cdm_intf_exit_module();
    pub fn cam_cdm_intf_init_module() -> i32;
    pub fn cam_common_mem_free(memory: *mut core::ffi::c_void);
    pub fn cam_common_mem_kdup(dst: *mut *mut core::ffi::c_void, src: *mut core::ffi::c_void, size: u64) -> i32;
    pub fn cam_common_read_poll_timeout(addr: *mut core::ffi::c_void, delay: u64, timeout: u64, mask: u32, check_val: u32, status: *mut u32) -> i32;
    pub fn cam_common_util_get_string_index(strings: *mut *const u8, num_strings: u32, matching_string: *const u8, index: *mut u32) -> i32;
    pub fn cam_common_wait_for_completion_timeout(complete: *mut completion, timeout_jiffies: u64) -> u64;
    pub fn cam_cpas_dev_exit_module();
    pub fn cam_cpas_dev_init_module() -> i32;
    pub fn cam_cpas_enable_clks_for_domain_id(enable: bool) -> i32;
    pub fn cam_cpas_get_cpas_hw_version(hw_version: *mut u32) -> i32;
    pub fn cam_cpas_is_feature_supported(flag: u32, hw_map: u32, fuse_val: *mut u32) -> bool;
    pub fn cam_cpas_query_domain_id_security_support() -> bool;
    pub fn cam_cpas_query_drv_enable(is_ddr_drv_enabled: *mut bool, is_clk_drv_enabled: *mut bool) -> i32;
    pub fn cam_cpas_reg_read(client_handle: u32, reg_base: u32, offset: u32, mb: bool, value: *mut u32) -> i32;
    pub fn cam_cpas_reg_write(client_handle: u32, reg_base: u32, offset: u32, mb: bool, value: u32) -> i32;
    pub fn cam_cpas_register_client(register_params: *mut cam_cpas_register_params) -> i32;
    pub fn cam_cpas_start(client_handle: u32, ahb_vote: *mut cam_ahb_vote, axi_vote: *mut cam_axi_vote) -> i32;
    pub fn cam_cpas_stop(client_handle: u32) -> i32;
    pub fn cam_cpas_unregister_client(client_handle: u32) -> i32;
    pub fn cam_create_device_hdl(hdl_data: *mut cam_create_dev_hdl) -> i32;
    pub fn cam_csiphy_notify_secure_mode(csiphy_dev: *mut csiphy_device, protect: bool, offset: i32, is_shutdown: bool) -> i32;
    pub fn cam_debug_hw_trigger(module_id: u32, status: bool) -> i32;
    pub fn cam_debug_record_key_message(subdev_id: i32, ctrl: *mut core::ffi::c_void, info: *mut core::ffi::c_void, request_id: u64, idx: i32, opcode: i32) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_cam_debugfs_available"]
    pub fn cam_debugfs_available() -> bool;
    pub fn cam_debugfs_create_subdir(name: *const u8, subdir: *mut *mut dentry) -> i32;
    pub fn cam_debugfs_deinit();
    pub fn cam_debugfs_init();
    pub fn cam_destroy_device_hdl(dev_hdl: i32) -> i32;
    pub fn cam_eeprom_spi_driver_remove(sdev: *mut spi_device);
    pub fn cam_get_device_priv(dev_hdl: i32) -> *mut core::ffi::c_void;
    pub fn cam_hw_cdm_exit_module();
    pub fn cam_hw_cdm_init_module() -> i32;
    pub fn cam_icp_exit_module();
    pub fn cam_icp_init_module() -> i32;
    pub fn cam_icp_v1_exit_module();
    pub fn cam_icp_v1_init_module() -> i32;
    pub fn cam_icp_v2_exit_module();
    pub fn cam_icp_v2_init_module() -> i32;
    pub fn cam_ife_csid_exit_module();
    pub fn cam_ife_csid_init_module() -> i32;
    pub fn cam_ife_csid_lite_exit_module();
    pub fn cam_ife_csid_lite_init_module() -> i32;
    pub fn cam_io_r(addr: *mut core::ffi::c_void) -> u32;
    pub fn cam_io_r_mb(addr: *mut core::ffi::c_void) -> u32;
    pub fn cam_io_w_mb(data: u32, addr: *mut core::ffi::c_void) -> i32;
    pub fn cam_ipe_exit_module();
    pub fn cam_ipe_init_module() -> i32;
    pub fn cam_isp_dev_exit_module();
    pub fn cam_isp_dev_init_module() -> i32;
    pub fn cam_jpeg_dev_exit_module();
    pub fn cam_jpeg_dev_init_module() -> i32;
    pub fn cam_jpeg_dma_exit_module();
    pub fn cam_jpeg_dma_init_module() -> i32;
    pub fn cam_jpeg_enc_exit_module();
    pub fn cam_jpeg_enc_init_module() -> i32;
    pub fn cam_mem_get_cpu_buf(buf_handle: i32, vaddr_ptr: *mut u64, len: *mut u64) -> i32;
    pub fn cam_mem_put_cpu_buf(buf_handle: i32);
    pub fn cam_mem_trace_alloc(size: u64, gfp_flags: u32, owner: *const u8, line: i32) -> *mut core::ffi::c_void;
    pub fn cam_mem_trace_free(vaddr_ptr: *const core::ffi::c_void);
    pub fn cam_ofe_exit_module();
    pub fn cam_ofe_init_module() -> i32;
    pub fn cam_packet_util_copy_pkt_to_kmd(packet_u: *mut cam_packet, packet: *mut *mut cam_packet, remain_len: u64) -> i32;
    pub fn cam_packet_util_process_generic_blob(length: u32, blob_ptr: *mut u32, blob_handler_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, *mut u8) -> i32>, user_data: *mut core::ffi::c_void) -> i32;
    pub fn cam_packet_util_process_generic_cmd_buffer(cmd_buf: *mut cam_cmd_buf_desc, blob_handler_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, *mut u8) -> i32>, user_data: *mut core::ffi::c_void) -> i32;
    pub fn cam_packet_util_validate_cmd_desc(cmd_desc: *mut cam_cmd_buf_desc) -> i32;
    pub fn cam_presil_mode_enabled() -> bool;
    pub fn cam_print_log(r#type: i32, module: i32, tag: i32, func: *const u8, line: i32, fmt: *const u8, ...);
    pub fn cam_print_to_buffer(buf: *mut u8, buf_size: u64, len: *mut u64, tag: u32, module_id: u64, fmt: *const u8, ...);
    pub fn cam_record_bind_latency(driver_name: *const u8, time_in_usec: u64);
    pub fn cam_register_subdev(csd: *mut cam_subdev) -> i32;
    pub fn cam_req_mgr_exit();
    pub fn cam_req_mgr_init() -> i32;
    pub fn cam_req_mgr_is_open() -> bool;
    pub fn cam_req_mgr_is_shutdown() -> bool;
    pub fn cam_req_mgr_notify_message(msg: *mut cam_req_mgr_message, id: u32, r#type: u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_cam_sensor_util_aon_ops"]
    pub fn cam_sensor_util_aon_ops(get_access: bool, phy_idx: u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_cam_sensor_util_aon_registration"]
    pub fn cam_sensor_util_aon_registration(phy_idx: u32, aon_camera_id: u32) -> i32;
    pub fn cam_sfe_exit_module();
    pub fn cam_sfe_init_module() -> i32;
    pub fn cam_smmu_exit_module();
    pub fn cam_smmu_init_module() -> i32;
    pub fn cam_soc_util_cesta_channel_switch(cesta_client_idx: u32, identifier: *const u8) -> i32;
    pub fn cam_soc_util_clk_disable(soc_info: *mut cam_hw_soc_info, cesta_client_idx: i32, optional_clk: bool, clk_idx: i32) -> i32;
    pub fn cam_soc_util_clk_enable(soc_info: *mut cam_hw_soc_info, cesta_client_idx: i32, optional_clk: bool, clk_idx: i32, apply_level: i32) -> i32;
    pub fn cam_soc_util_create_debugfs() -> i32;
    pub fn cam_soc_util_disable_platform_resource(soc_info: *mut cam_hw_soc_info, cesta_client_idx: i32, disable_clocks: bool, disable_irq: bool) -> i32;
    pub fn cam_soc_util_enable_platform_resource(soc_info: *mut cam_hw_soc_info, cesta_client_idx: i32, enable_clocks: bool, clk_level: u32, irq_enable: bool) -> i32;
    pub fn cam_soc_util_get_dt_properties(soc_info: *mut cam_hw_soc_info) -> i32;
    pub fn cam_soc_util_get_regulator_enable(rgltr: *mut regulator, name: *const u8) -> i32;
    pub fn cam_soc_util_get_string_from_level(level: u32) -> *const u8;
    pub fn cam_soc_util_regulator_disable(rgltr: *mut regulator, rgltr_name: *const u8, rgltr_min_volt: u32, rgltr_max_volt: u32, rgltr_op_mode: u32, rgltr_delay_ms: u32) -> i32;
    pub fn cam_soc_util_regulator_enable(rgltr: *mut regulator, rgltr_name: *const u8, rgltr_min_volt: u32, rgltr_max_volt: u32, rgltr_op_mode: u32, rgltr_delay: u32) -> i32;
    pub fn cam_soc_util_release_platform_resource(soc_info: *mut cam_hw_soc_info) -> i32;
    pub fn cam_soc_util_request_platform_resource(soc_info: *mut cam_hw_soc_info, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irq_data: *mut *mut core::ffi::c_void) -> i32;
    pub fn cam_soc_util_set_clk_rate_level(soc_info: *mut cam_hw_soc_info, cesta_client_idx: i32, clk_level_high: u32, clk_level_low: u32, do_not_set_src_clk: bool) -> i32;
    pub fn cam_soc_util_set_src_clk_rate(soc_info: *mut cam_hw_soc_info, cesta_client_idx: i32, clk_rate_high: u64, clk_rate_low: u64) -> i32;
    pub fn cam_sync_exit();
    pub fn cam_sync_init() -> i32;
    pub fn cam_tpg_exit_module();
    pub fn cam_tpg_init_module() -> i32;
    pub fn cam_unregister_subdev(csd: *mut cam_subdev) -> i32;
    pub fn cam_vfe_exit_module();
    pub fn cam_vfe_init_module() -> i32;
    pub fn cam_wrapper_regulator_set_load(regulator: *mut regulator, uA_load: i32, name: *const u8) -> i32;
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_del(arg0: *mut device, arg1: *const component_ops);
    pub fn generic_file_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_camera_c1_gpio_get_value_cansleep"]
    pub fn gpio_get_value_cansleep(gpio: u32) -> i32;
    pub fn gpio_request_one(gpio: u32, flags: u64, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_gpio_set_value_cansleep"]
    pub fn gpio_set_value_cansleep(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_camera_c1_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_camera_c1_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    pub fn kobject_init_and_add(kobj: *mut kobject, ktype: *const kobj_type, parent: *mut kobject, fmt: *const u8, ...) -> i32;
    pub fn kobject_put(kobj: *mut kobject);
    pub fn kobject_uevent(kobj: *mut kobject, action: u32) -> i32;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn kstrtou8(s: *const u8, base: u32, res: *mut u8) -> i32;
    pub fn kthread_complete_and_exit(arg0: *mut completion, arg1: i64);
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn led_trigger_event(trigger: *mut led_trigger, event: u32);
    pub fn led_trigger_register_simple(name: *const u8, trigger: *mut *mut led_trigger);
    pub fn led_trigger_unregister_simple(trigger: *mut led_trigger);
    #[link_name = "__kabi_wrap_camera_c1_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_camera_c1_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_camera_c1_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_camera_c1_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_camera_c1_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_camera_c1_mul_u64_u32_div"]
    pub fn mul_u64_u32_div(a: u64, mul: u32, divisor: u32) -> u64;
    pub fn ns_to_timespec64(nsec: i64) -> timespec64;
    #[link_name = "__kabi_wrap_camera_c1_parklens_atomic_read"]
    pub fn parklens_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_parklens_atomic_set"]
    pub fn parklens_atomic_set(v: *mut atomic_t, i: i32);
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn qti_flash_led_prepare(trig: *mut led_trigger, options: i32, max_current: *mut i32) -> i32;
    pub fn qti_flash_led_set_param(trig: *mut led_trigger, param: flash_led_param) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn simple_attr_open(inode: *mut inode, file: *mut file, get: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u64) -> i32>, set: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>, fmt: *const u8) -> i32;
    pub fn simple_attr_read(file: *mut file, buf: *mut u8, len: u64, ppos: *mut i64) -> i64;
    pub fn simple_attr_release(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_attr_write(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn simple_attr_write_signed(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn simple_write_to_buffer(to: *mut core::ffi::c_void, available: u64, ppos: *mut i64, from: *const core::ffi::c_void, count: u64) -> i64;
    #[link_name = "__kabi_wrap_camera_c1_spi_message_add_tail"]
    pub fn spi_message_add_tail(t: *mut spi_transfer, m: *mut spi_message);
    #[link_name = "__kabi_wrap_camera_c1_spi_message_init"]
    pub fn spi_message_init(m: *mut spi_message);
    pub fn spi_setup(spi: *mut spi_device) -> i32;
    pub fn spi_sync(spi: *mut spi_device, message: *mut spi_message) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_spi_unregister_driver"]
    pub fn spi_unregister_driver(sdrv: *mut spi_driver);
    #[link_name = "__kabi_wrap_camera_c1_spi_write"]
    pub fn spi_write(spi: *mut spi_device, buf: *const core::ffi::c_void, len: u64) -> i32;
    pub fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_v4l2_get_subdevdata"]
    pub fn v4l2_get_subdevdata(sd: *const v4l2_subdev) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c1_v4l2_set_subdevdata"]
    pub fn v4l2_set_subdevdata(sd: *mut v4l2_subdev, p: *mut core::ffi::c_void);
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: power_clk (5 symbols) ---
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_clk_put(dev: *mut device, clk: *mut clk);
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    #[link_name = "__kabi_wrap_camera_c1_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_camera_c1_pm_runtime_put_sync"]
    pub fn pm_runtime_put_sync(dev: *mut device) -> i32;
    // --- subsystem: string (13 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strcpy(arg0: *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncasecmp(s1: *const u8, s2: *const u8, n: u64) -> i32;
    pub fn strnchr(arg0: *const u8, arg1: u64, arg2: i32) -> *mut u8;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strrchr(arg0: *const u8, c: i32) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (13 symbols) ---
    #[link_name = "__kabi_wrap_camera_c1___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    #[link_name = "__kabi_wrap_camera_c1_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_camera_c1_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_camera_c1_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_camera_c1_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (5 symbols) ---
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_camera_c1_ktime_get_clocktai_ts64"]
    pub fn ktime_get_clocktai_ts64(ts: *mut timespec64);
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_camera_c1_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_camera_c1_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_camera_c1_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut arch_timer_read_counter: Option<unsafe extern "C" fn() -> u64>;
    pub static mut debug_bypass_drivers: u32;
    pub static mut debug_mdl: u64;
    pub static mut debug_priority: u32;
    pub static mut mem_trace_en: bool;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_int: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
}
