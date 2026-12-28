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

// Kernel ABI Surface Summary (366 total, 134 static-inline wrappers in kabi_glue.c, 12 asm helpers):
//   [driver    ] 31 symbols
//   [io        ] 4 symbols
//   [irq_work  ] 11 symbols
//   [log       ] 4 symbols
//   [mm        ] 29 symbols
//   [of        ] 10 symbols
//   [other     ] 228 symbols
//   [power_clk ] 14 symbols
//   [qcom_ipc  ] 10 symbols
//   [string    ] 7 symbols
//   [sync      ] 10 symbols
//   [time      ] 7 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (31 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_remove(dentry: *mut dentry);
    pub fn dev_coredumpv(dev: *mut device, data: *mut core::ffi::c_void, datalen: u64, gfp: u32);
    #[link_name = "__kabi_wrap_msm_video_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_video_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_pm_domain_attach_by_name(dev: *mut device, name: *const u8) -> *mut device;
    pub fn dev_pm_domain_detach(dev: *mut device, power_off: bool);
    pub fn dev_pm_opp_find_freq_ceil(dev: *mut device, freq: *mut u64) -> *mut dev_pm_opp;
    pub fn dev_pm_opp_find_freq_floor(dev: *mut device, freq: *mut u64) -> *mut dev_pm_opp;
    pub fn dev_pm_opp_put(opp: *mut dev_pm_opp);
    pub fn dev_pm_opp_set_rate(dev: *mut device, target_freq: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_video_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn device_link_add(consumer: *mut device, supplier: *mut device, flags: u32) -> *mut device_link;
    pub fn device_link_del(link: *mut device_link);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn devm_platform_ioremap_resource(pdev: *mut platform_device, index: u32) -> *mut core::ffi::c_void;
    pub fn devm_pm_domain_attach_list(dev: *mut device, data: *const dev_pm_domain_attach_data, list: *mut *mut dev_pm_domain_list) -> i32;
    pub fn devm_pm_opp_of_add_table(dev: *mut device) -> i32;
    pub fn devm_pm_runtime_enable(dev: *mut device) -> i32;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_msm_video_devm_reset_control_get"]
    pub fn devm_reset_control_get(dev: *mut device, id: *const u8) -> *mut reset_control;
    #[link_name = "__kabi_wrap_msm_video_devm_reset_control_get_exclusive_released"]
    pub fn devm_reset_control_get_exclusive_released(dev: *mut device, id: *const u8) -> *mut reset_control;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: io (4 symbols) ---
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    pub fn memunmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_video_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_msm_video_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (11 symbols) ---
    #[link_name = "__kabi_wrap_msm_video___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work(dwork: *mut delayed_work) -> bool;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq_nosync(irq: u32);
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_msm_video_mod_delayed_work"]
    pub fn mod_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_video_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_video_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn hex_dump_to_buffer(buf: *const core::ffi::c_void, len: u64, rowsize: i32, groupsize: i32, linebuf: *mut u8, linebuflen: u64, ascii: bool) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (29 symbols) ---
    #[link_name = "__kabi_wrap_msm_video_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_alloc_attrs(dev: *mut device, size: u64, dma_handle: *mut u64, flag: u32, attrs: u64) -> *mut core::ffi::c_void;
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
    pub fn dma_fence_context_alloc(num: u32) -> u64;
    pub fn dma_fence_init(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    #[link_name = "__kabi_wrap_msm_video_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_msm_video_dma_fence_set_error"]
    pub fn dma_fence_set_error(fence: *mut dma_fence, error: i32);
    pub fn dma_fence_signal(fence: *mut dma_fence);
    pub fn dma_free_attrs(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64, attrs: u64);
    pub fn dma_heap_buffer_alloc(heap: *mut dma_heap, len: u64, fd_flags: u32, heap_flags: u64) -> *mut dma_buf;
    pub fn dma_heap_buffer_free(arg0: *mut dma_buf);
    pub fn dma_heap_find(name: *const u8) -> *mut dma_heap;
    pub fn dma_map_page_attrs(dev: *mut device, page: *mut page, offset: u64, size: u64, dir: u32, attrs: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_dma_mapping_error"]
    pub fn dma_mapping_error(dev: *mut device, dma_addr: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_video_dma_set_mask_and_coherent"]
    pub fn dma_set_mask_and_coherent(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_msm_video_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    #[link_name = "__kabi_wrap_msm_video_dma_set_seg_boundary"]
    pub fn dma_set_seg_boundary(dev: *mut device, mask: u64);
    pub fn dma_unmap_page_attrs(dev: *mut device, addr: u64, size: u64, dir: u32, attrs: u64);
    pub fn vfree(addr: *const core::ffi::c_void);
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: of (10 symbols) ---
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_video_of_fdt_get_ddrtype"]
    pub fn of_fdt_get_ddrtype() -> i32;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_msm_video_of_node_full_name"]
    pub fn of_node_full_name(np: *const device_node) -> *const u8;
    #[link_name = "__kabi_wrap_msm_video_of_node_get"]
    pub fn of_node_get(node: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_msm_video_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_msm_video_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_platform_depopulate(parent: *mut device);
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    // --- subsystem: other (228 symbols) ---
    #[link_name = "__kabi_wrap_msm_video_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_video_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_video___bpp"]
    pub fn __bpp(f: u32) -> i32;
    pub fn __clk_is_enabled(clk: *mut clk) -> bool;
    pub fn __compiletime_assert_690();
    pub fn __compiletime_assert_692();
    pub fn __compiletime_assert_694();
    pub fn __compiletime_assert_695();
    pub fn __compiletime_assert_698();
    pub fn __compiletime_assert_701();
    pub fn __compiletime_assert_704();
    pub fn __compiletime_assert_707();
    pub fn __compiletime_assert_710();
    pub fn __compiletime_assert_713();
    pub fn __compiletime_assert_714();
    pub fn __compiletime_assert_716();
    pub fn __compiletime_assert_717();
    pub fn __compiletime_assert_718();
    pub fn __compiletime_assert_719();
    pub fn __compiletime_assert_720();
    pub fn __compiletime_assert_723();
    pub fn __compiletime_assert_724();
    pub fn __compiletime_assert_726();
    pub fn __compiletime_assert_728();
    pub fn __compiletime_assert_729();
    pub fn __compiletime_assert_732();
    pub fn __compiletime_assert_735();
    pub fn __compiletime_assert_736();
    pub fn __compiletime_assert_738();
    pub fn __compiletime_assert_739();
    pub fn __compiletime_assert_741();
    pub fn __compiletime_assert_742();
    pub fn __compiletime_assert_745();
    pub fn __compiletime_assert_748();
    pub fn __compiletime_assert_751();
    pub fn __compiletime_assert_754();
    pub fn __compiletime_assert_757();
    pub fn __compiletime_assert_760();
    pub fn __compiletime_assert_763();
    pub fn __compiletime_assert_766();
    pub fn __compiletime_assert_778();
    pub fn __compiletime_assert_779();
    #[link_name = "__kabi_wrap_msm_video___devm_add_action_or_reset"]
    pub fn __devm_add_action_or_reset(dev: *mut device, action: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, data: *mut core::ffi::c_void, name: *const u8) -> i32;
    pub fn __media_device_register(mdev: *mut media_device, owner: *mut module) -> i32;
    #[link_name = "__kabi_wrap_msm_video___ubwc"]
    pub fn __ubwc(f: u32) -> bool;
    pub fn __warn_printk(fmt: *const u8, ...);
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_bind_all(parent: *mut device, data: *mut core::ffi::c_void) -> i32;
    pub fn component_del(arg0: *mut device, arg1: *const component_ops);
    pub fn component_master_add_with_match(arg0: *mut device, arg1: *const component_master_ops, arg2: *mut component_match) -> i32;
    pub fn component_master_del(arg0: *mut device, arg1: *const component_master_ops);
    pub fn component_match_add_release(parent: *mut device, matchptr: *mut *mut component_match, release: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, compare_data: *mut core::ffi::c_void);
    pub fn component_unbind_all(parent: *mut device, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_msm_video_cpu_relax"]
    pub fn cpu_relax();
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_msm_video_div64_u64"]
    pub fn div64_u64(dividend: u64, divisor: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_div_u64"]
    pub fn div_u64(dividend: u64, divisor: u32) -> u64;
    pub fn fd_install(fd: u32, file: *mut file);
    #[link_name = "__kabi_wrap_msm_video_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_msm_video_file_ref_read"]
    pub fn file_ref_read(r#ref: *mut file_ref_t) -> u64;
    #[link_name = "__kabi_wrap_msm_video_fp_div"]
    pub fn fp_div(a: u64, b: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_fp_frac"]
    pub fn fp_frac(a: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_fp_frac_base"]
    pub fn fp_frac_base() -> u64;
    #[link_name = "__kabi_wrap_msm_video_fp_int"]
    pub fn fp_int(a: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_fp_mult"]
    pub fn fp_mult(a: u64, b: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_fp_round"]
    pub fn fp_round(a: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_get_type_frm_name"]
    pub fn get_type_frm_name(name: *const u8) -> u32;
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_video_hash32_ptr"]
    pub fn hash32_ptr(ptr: *const core::ffi::c_void) -> u32;
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_set_fault_handler(domain: *mut iommu_domain, handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>, token: *mut core::ffi::c_void);
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_video_is_10bit_colorformat"]
    pub fn is_10bit_colorformat(colorformat: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_8bit_colorformat"]
    pub fn is_8bit_colorformat(colorformat: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_active_session"]
    pub fn is_active_session(prev: u64, curr: u64) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_any_meta_tx_inp_enabled"]
    pub fn is_any_meta_tx_inp_enabled(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_any_meta_tx_out_enabled"]
    pub fn is_any_meta_tx_out_enabled(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_critical_priority_session"]
    pub fn is_critical_priority_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_decode_session"]
    pub fn is_decode_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_dyn_meta_tx_inp_enabled"]
    pub fn is_dyn_meta_tx_inp_enabled(inst: *mut msm_vidc_inst, cap: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_enc_slice_delivery_mode"]
    pub fn is_enc_slice_delivery_mode(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_encode_session"]
    pub fn is_encode_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_hierb_type_requested"]
    pub fn is_hierb_type_requested(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_image_decode_session"]
    pub fn is_image_decode_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_image_encode_session"]
    pub fn is_image_encode_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_image_session"]
    pub fn is_image_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_input_buffer"]
    pub fn is_input_buffer(buffer_type: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_input_meta_enabled"]
    pub fn is_input_meta_enabled(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_internal_buffer"]
    pub fn is_internal_buffer(buffer_type: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_linear_colorformat"]
    pub fn is_linear_colorformat(colorformat: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_linear_yuv_colorformat"]
    pub fn is_linear_yuv_colorformat(colorformat: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_low_power_session"]
    pub fn is_low_power_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_lowlatency_session"]
    pub fn is_lowlatency_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_meta_cap"]
    pub fn is_meta_cap(inst: *mut msm_vidc_inst, cap: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_meta_enabled"]
    pub fn is_meta_enabled(inst: *mut msm_vidc_inst, r#type: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_meta_rx_inp_enabled"]
    pub fn is_meta_rx_inp_enabled(inst: *mut msm_vidc_inst, cap: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_meta_rx_out_enabled"]
    pub fn is_meta_rx_out_enabled(inst: *mut msm_vidc_inst, cap: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_meta_tx_inp_enabled"]
    pub fn is_meta_tx_inp_enabled(inst: *mut msm_vidc_inst, cap: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_meta_tx_out_enabled"]
    pub fn is_meta_tx_out_enabled(inst: *mut msm_vidc_inst, cap: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_mmrm_supported"]
    pub fn is_mmrm_supported(core: *mut msm_vidc_core) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_output_buffer"]
    pub fn is_output_buffer(buffer_type: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_output_meta_enabled"]
    pub fn is_output_meta_enabled(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_realtime_session"]
    pub fn is_realtime_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_rgba_colorformat"]
    pub fn is_rgba_colorformat(colorformat: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_rotation_90_or_270"]
    pub fn is_rotation_90_or_270(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_scaling_enabled"]
    pub fn is_scaling_enabled(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_secure_region"]
    pub fn is_secure_region(region: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_secure_session"]
    pub fn is_secure_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_session_error"]
    pub fn is_session_error(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_split_mode_enabled"]
    pub fn is_split_mode_enabled(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_stats_enabled"]
    pub fn is_stats_enabled() -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_sys_cache_present"]
    pub fn is_sys_cache_present(core: *mut msm_vidc_core) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_thumbnail_session"]
    pub fn is_thumbnail_session(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_ts_reorder_allowed"]
    pub fn is_ts_reorder_allowed(inst: *mut msm_vidc_inst) -> bool;
    #[link_name = "__kabi_wrap_msm_video_is_ubwc_colorformat"]
    pub fn is_ubwc_colorformat(colorformat: u32) -> bool;
    #[link_name = "__kabi_wrap_msm_video_kref_get_unless_zero"]
    pub fn kref_get_unless_zero(kref: *mut kref) -> i32;
    #[link_name = "__kabi_wrap_msm_video_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_msm_video_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_video_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_msm_video_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_video_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_video_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_video_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_video_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_video_list_is_first"]
    pub fn list_is_first(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_video_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_video_list_move_tail"]
    pub fn list_move_tail(list: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_video_list_replace_init"]
    pub fn list_replace_init(old: *mut list_head, new: *mut list_head);
    pub fn media_device_cleanup(mdev: *mut media_device);
    pub fn media_device_init(mdev: *mut media_device);
    pub fn media_device_unregister(mdev: *mut media_device);
    #[link_name = "__kabi_wrap_msm_video_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_dma_buf_exclusive_owner(dmabuf: *mut dma_buf) -> bool;
    pub fn mem_buf_lend(dmabuf: *mut dma_buf, arg: *mut mem_buf_lend_kernel_arg) -> i32;
    #[link_name = "__kabi_wrap_msm_video_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn pm_relax(dev: *mut device);
    pub fn pm_stay_awake(dev: *mut device);
    #[link_name = "__kabi_wrap_msm_video_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    pub fn put_unused_fd(fd: u32);
    pub fn qcom_clk_set_flags(clk: *mut clk, flags: u64) -> i32;
    pub fn qcom_scm_mem_protect_video_var(cp_start: u32, cp_size: u32, cp_nonpixel_start: u32, cp_nonpixel_size: u32) -> i32;
    pub fn qcom_scm_pas_auth_and_reset(peripheral: u32) -> i32;
    pub fn qcom_scm_pas_shutdown(peripheral: u32) -> i32;
    pub fn qcom_scm_set_remote_state(state: u32, id: u32) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn reset_control_acquire(rstc: *mut reset_control) -> i32;
    pub fn reset_control_assert(rstc: *mut reset_control) -> i32;
    pub fn reset_control_deassert(rstc: *mut reset_control) -> i32;
    pub fn reset_control_release(rstc: *mut reset_control);
    #[link_name = "__kabi_wrap_msm_video_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn simple_write_to_buffer(to: *mut core::ffi::c_void, available: u64, ppos: *mut i64, from: *const core::ffi::c_void, count: u64) -> i64;
    pub fn sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    pub fn sync_file_create(fence: *mut dma_fence) -> *mut sync_file;
    pub fn v4l2_ctrl_find(hdl: *mut v4l2_ctrl_handler, id: u32) -> *mut v4l2_ctrl;
    pub fn v4l2_ctrl_handler_free(hdl: *mut v4l2_ctrl_handler) -> i32;
    pub fn v4l2_ctrl_handler_init_class(hdl: *mut v4l2_ctrl_handler, nr_of_controls_hint: u32, key: *mut lock_class_key, name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_video_v4l2_ctrl_modify_range"]
    pub fn v4l2_ctrl_modify_range(ctrl: *mut v4l2_ctrl, min: i64, max: i64, step: u64, def: i64) -> i32;
    pub fn v4l2_ctrl_new_custom(hdl: *mut v4l2_ctrl_handler, cfg: *const v4l2_ctrl_config, r#priv: *mut core::ffi::c_void) -> *mut v4l2_ctrl;
    pub fn v4l2_ctrl_new_std(hdl: *mut v4l2_ctrl_handler, ops: *const v4l2_ctrl_ops, id: u32, min: i64, max: i64, step: u64, def: i64) -> *mut v4l2_ctrl;
    pub fn v4l2_ctrl_new_std_menu(hdl: *mut v4l2_ctrl_handler, ops: *const v4l2_ctrl_ops, id: u32, max: u8, mask: u64, def: u8) -> *mut v4l2_ctrl;
    pub fn v4l2_ctrl_request_complete(req: *mut media_request, parent: *mut v4l2_ctrl_handler);
    pub fn v4l2_ctrl_request_setup(req: *mut media_request, parent: *mut v4l2_ctrl_handler) -> i32;
    pub fn v4l2_ctrl_subscribe_event(fh: *mut v4l2_fh, sub: *const v4l2_event_subscription) -> i32;
    pub fn v4l2_device_register(dev: *mut device, v4l2_dev: *mut v4l2_device) -> i32;
    pub fn v4l2_device_unregister(v4l2_dev: *mut v4l2_device);
    pub fn v4l2_event_dequeue(fh: *mut v4l2_fh, event: *mut v4l2_event, nonblocking: i32) -> i32;
    pub fn v4l2_event_pending(fh: *mut v4l2_fh) -> i32;
    pub fn v4l2_event_queue_fh(fh: *mut v4l2_fh, ev: *const v4l2_event);
    pub fn v4l2_event_subscribe(fh: *mut v4l2_fh, sub: *const v4l2_event_subscription, elems: u32, ops: *const v4l2_subscribed_event_ops) -> i32;
    pub fn v4l2_event_unsubscribe(fh: *mut v4l2_fh, sub: *const v4l2_event_subscription) -> i32;
    pub fn v4l2_fh_add(fh: *mut v4l2_fh, filp: *mut file);
    pub fn v4l2_fh_del(fh: *mut v4l2_fh, filp: *mut file);
    pub fn v4l2_fh_exit(fh: *mut v4l2_fh);
    pub fn v4l2_fh_init(fh: *mut v4l2_fh, vdev: *mut video_device);
    pub fn v4l2_m2m_ctx_init(m2m_dev: *mut v4l2_m2m_dev, drv_priv: *mut core::ffi::c_void, queue_init: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut vb2_queue, *mut vb2_queue) -> i32>) -> *mut v4l2_m2m_ctx;
    pub fn v4l2_m2m_ctx_release(m2m_ctx: *mut v4l2_m2m_ctx);
    pub fn v4l2_m2m_init(m2m_ops: *const v4l2_m2m_ops) -> *mut v4l2_m2m_dev;
    pub fn v4l2_m2m_job_finish(m2m_dev: *mut v4l2_m2m_dev, m2m_ctx: *mut v4l2_m2m_ctx);
    pub fn v4l2_m2m_register_media_controller(m2m_dev: *mut v4l2_m2m_dev, vdev: *mut video_device, function: i32) -> i32;
    pub fn v4l2_m2m_release(m2m_dev: *mut v4l2_m2m_dev);
    pub fn v4l2_m2m_request_queue(req: *mut media_request);
    pub fn v4l2_m2m_unregister_media_controller(m2m_dev: *mut v4l2_m2m_dev);
    pub fn v4l2_src_change_event_subscribe(fh: *mut v4l2_fh, sub: *const v4l2_event_subscription) -> i32;
    pub fn vb2_buffer_done(vb: *mut vb2_buffer, state: u32);
    #[link_name = "__kabi_wrap_msm_video_vb2_clear_last_buffer_dequeued"]
    pub fn vb2_clear_last_buffer_dequeued(q: *mut vb2_queue);
    pub fn vb2_create_bufs(q: *mut vb2_queue, create: *mut v4l2_create_buffers) -> i32;
    pub fn vb2_dqbuf(q: *mut vb2_queue, b: *mut v4l2_buffer, nonblocking: bool) -> i32;
    #[link_name = "__kabi_wrap_msm_video_vb2_get_drv_priv"]
    pub fn vb2_get_drv_priv(q: *mut vb2_queue) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_video_vb2_get_num_buffers"]
    pub fn vb2_get_num_buffers(q: *mut vb2_queue) -> u32;
    pub fn vb2_prepare_buf(q: *mut vb2_queue, mdev: *mut media_device, b: *mut v4l2_buffer) -> i32;
    pub fn vb2_qbuf(q: *mut vb2_queue, mdev: *mut media_device, b: *mut v4l2_buffer) -> i32;
    pub fn vb2_querybuf(q: *mut vb2_queue, b: *mut v4l2_buffer) -> i32;
    pub fn vb2_queue_init(q: *mut vb2_queue) -> i32;
    pub fn vb2_queue_release(q: *mut vb2_queue);
    pub fn vb2_reqbufs(q: *mut vb2_queue, req: *mut v4l2_requestbuffers) -> i32;
    pub fn vb2_request_validate(req: *mut media_request) -> i32;
    pub fn vb2_streamoff(q: *mut vb2_queue, r#type: u32) -> i32;
    pub fn vb2_streamon(q: *mut vb2_queue, r#type: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_video_video_buffer_size"]
    pub fn video_buffer_size(colorformat: u32, pix_width: u32, pix_height: u32, interlace: u32) -> u32;
    pub fn video_devdata(file: *mut file) -> *mut video_device;
    #[link_name = "__kabi_wrap_msm_video_video_drvdata"]
    pub fn video_drvdata(file: *mut file) -> *mut core::ffi::c_void;
    pub fn video_ioctl2(file: *mut file, cmd: u32, arg: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_video_video_register_device"]
    pub fn video_register_device(vdev: *mut video_device, r#type: u32, nr: i32) -> i32;
    #[link_name = "__kabi_wrap_msm_video_video_rgb_scanlines"]
    pub fn video_rgb_scanlines(colorformat: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_rgb_stride_bytes"]
    pub fn video_rgb_stride_bytes(colorformat: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_rgb_stride_pix"]
    pub fn video_rgb_stride_pix(colorformat: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_set_drvdata"]
    pub fn video_set_drvdata(vdev: *mut video_device, data: *mut core::ffi::c_void);
    pub fn video_unregister_device(vdev: *mut video_device);
    #[link_name = "__kabi_wrap_msm_video_video_uv_meta_scanlines"]
    pub fn video_uv_meta_scanlines(colorformat: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_uv_meta_stride"]
    pub fn video_uv_meta_stride(colorformat: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_uv_scanlines"]
    pub fn video_uv_scanlines(colorformat: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_uv_stride_bytes"]
    pub fn video_uv_stride_bytes(colorformat: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_y_meta_scanlines"]
    pub fn video_y_meta_scanlines(colorformat: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_y_meta_stride"]
    pub fn video_y_meta_stride(colorformat: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_y_scanlines"]
    pub fn video_y_scanlines(colorformat: u32, height: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_y_stride_bytes"]
    pub fn video_y_stride_bytes(colorformat: u32, width: u32) -> u32;
    #[link_name = "__kabi_wrap_msm_video_video_y_stride_pix"]
    pub fn video_y_stride_pix(colorformat: u32, width: u32) -> u32;
    pub fn vscnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: power_clk (14 symbols) ---
    #[link_name = "__kabi_wrap_msm_video_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_msm_video_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_round_rate(clk: *mut clk, rate: u64) -> i64;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    #[link_name = "__kabi_wrap_msm_video_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_msm_video_pm_runtime_put_sync"]
    pub fn pm_runtime_put_sync(dev: *mut device) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get_mode(regulator: *mut regulator) -> u32;
    pub fn regulator_is_enabled(regulator: *mut regulator) -> i32;
    pub fn regulator_set_mode(regulator: *mut regulator, mode: u32) -> i32;
    // --- subsystem: qcom_ipc (10 symbols) ---
    pub fn llcc_slice_activate(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_deactivate(desc: *mut llcc_slice_desc) -> i32;
    pub fn llcc_slice_getd(uid: u32) -> *mut llcc_slice_desc;
    pub fn llcc_slice_putd(desc: *mut llcc_slice_desc);
    pub fn mmrm_client_check_scaling_supported(client_type: u32, client_domain: u32) -> bool;
    pub fn mmrm_client_deregister(client: *mut mmrm_client) -> i32;
    pub fn mmrm_client_register(desc: *mut mmrm_client_desc) -> *mut mmrm_client;
    pub fn mmrm_client_set_value(client: *mut mmrm_client, client_data: *mut mmrm_client_data, val: u64) -> i32;
    pub fn qcom_mdt_get_size(fw: *const firmware) -> i64;
    pub fn qcom_mdt_load(dev: *mut device, fw: *const firmware, fw_name: *const u8, pas_id: i32, mem_region: *mut core::ffi::c_void, mem_phys: u64, mem_size: u64, reloc_base: *mut u64) -> i32;
    // --- subsystem: string (7 symbols) ---
    pub fn memchr(arg0: *const core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (10 symbols) ---
    #[link_name = "__kabi_wrap_msm_video___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn complete(arg0: *mut completion);
    #[link_name = "__kabi_wrap_msm_video_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_msm_video_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_msm_video_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (7 symbols) ---
    #[link_name = "__kabi_wrap_msm_video_ktime_add_us"]
    pub fn ktime_add_us(kt: i64, usec: u64) -> i64;
    #[link_name = "__kabi_wrap_msm_video_ktime_compare"]
    pub fn ktime_compare(cmp1: i64, cmp2: i64) -> i32;
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_msm_video_ktime_get_ns"]
    pub fn ktime_get_ns() -> u64;
    pub fn msleep_interruptible(msecs: u32) -> u64;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_video_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_msm_video_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_msm_video_msm_vidc_vb2_1();
    pub fn __kabi_asm_msm_video_msm_vidc_driver_2();
    pub fn __kabi_asm_msm_video_msm_vidc_state_3();
    pub fn __kabi_asm_msm_video_msm_vidc_power_4();
    pub fn __kabi_asm_msm_video_msm_vidc_probe_5();
    pub fn __kabi_asm_msm_video_msm_vidc_probe_6();
    pub fn __kabi_asm_msm_video_resources_7();
    pub fn __kabi_asm_msm_video_resources_8();
    pub fn __kabi_asm_msm_video_resources_ext_9();
    pub fn __kabi_asm_msm_video_resources_ext_10();
    pub fn __kabi_asm_msm_video_venus_hfi_11();
    pub fn __kabi_asm_msm_video_venus_hfi_response_12();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut memstart_addr: i64;
}
