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

// Kernel ABI Surface Summary (543 total, 181 static-inline wrappers in kabi_glue.c, 13 asm helpers):
//   [driver    ] 32 symbols
//   [io        ] 11 symbols
//   [irq_work  ] 15 symbols
//   [log       ] 7 symbols
//   [mm        ] 47 symbols
//   [of        ] 36 symbols
//   [other     ] 277 symbols
//   [power_clk ] 20 symbols
//   [qcom_ipc  ] 25 symbols
//   [string    ] 14 symbols
//   [sync      ] 41 symbols
//   [time      ] 15 symbols
//   [uaccess   ] 3 symbols

extern "C" {
    // --- subsystem: driver (32 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_attr_read(file: *mut file, buf: *mut u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_attr_write(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_attr_write_signed(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn debugfs_change_name(dentry: *mut dentry, fmt: *const u8, ...) -> i32;
    pub fn debugfs_create_bool(name: *const u8, mode: u16, parent: *mut dentry, value: *mut bool);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_u8(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u8);
    pub fn debugfs_create_ulong(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    pub fn debugfs_lookup(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    pub fn dev_coredumpv(dev: *mut device, data: *mut core::ffi::c_void, datalen: u64, gfp: u32);
    #[link_name = "__kabi_wrap_camera_c0_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_pm_opp_find_freq_ceil(dev: *mut device, freq: *mut u64) -> *mut dev_pm_opp;
    pub fn dev_pm_opp_get_voltage(opp: *mut dev_pm_opp) -> u64;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    #[link_name = "__kabi_wrap_camera_c0_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_devm_reset_control_get"]
    pub fn devm_reset_control_get(dev: *mut device, id: *const u8) -> *mut reset_control;
    pub fn i3c_driver_register_with_owner(drv: *mut i3c_driver, owner: *mut module) -> i32;
    pub fn i3c_driver_unregister(drv: *mut i3c_driver);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_camera_c0_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    #[link_name = "__kabi_wrap_camera_c0_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    pub fn put_device(dev: *mut device);
    #[link_name = "__kabi_wrap_camera_c0_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_sysfs_remove_file"]
    pub fn sysfs_remove_file(kobj: *mut kobject, attr: *const attribute);
    // --- subsystem: io (11 symbols) ---
    pub fn __ioremap_prot(phys: u64, size: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    pub fn iounmap(addr: *mut core::ffi::c_void);
    pub fn memcpy_fromio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    pub fn memcpy_toio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    pub fn memremap(offset: u64, size: u64, flags: u64) -> *mut core::ffi::c_void;
    pub fn memset_io(addr: *mut core::ffi::c_void, val: i32, count: u64);
    pub fn memunmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_camera_c0_readl"]
    pub fn readl(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_camera_c0_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_camera_c0_writel"]
    pub fn writel(value: u32, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_camera_c0_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (15 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_camera_c0___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    pub fn enable_irq(irq: u32);
    pub fn irq_to_desc(irq: u32) -> *mut irq_desc;
    #[link_name = "__kabi_wrap_camera_c0_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_tasklet_disable"]
    pub fn tasklet_disable(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_camera_c0_tasklet_enable"]
    pub fn tasklet_enable(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_camera_c0_tasklet_hi_schedule"]
    pub fn tasklet_hi_schedule(t: *mut tasklet_struct);
    pub fn tasklet_init(t: *mut tasklet_struct, func: Option<unsafe extern "C" fn(u64)>, data: u64);
    pub fn tasklet_kill(t: *mut tasklet_struct);
    // --- subsystem: log (7 symbols) ---
    pub fn dump_stack();
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn vprintk(fmt: *const u8, args: __va_list) -> i32;
    // --- subsystem: mm (47 symbols) ---
    pub fn __free_pages(page: *mut page, order: u32);
    #[link_name = "__kabi_wrap_camera_c0___kmem_cache_create"]
    pub fn __kmem_cache_create(name: *const u8, size: u32, align: u32, flags: u32, ctor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>) -> *mut kmem_cache;
    pub fn __kmem_cache_create_args(name: *const u8, object_size: u32, args: *mut kmem_cache_args, flags: u32) -> *mut kmem_cache;
    pub fn __kvmalloc_node_noprof(size: u64, b: *mut [*mut kmem_cache; 14], align: u64, flags: u32, node: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c0__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c0__kvmalloc_array_node_noprof"]
    pub fn _kvmalloc_array_node_noprof(n: u64, size: u64, flags: u32, node: i32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c0__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c0_alloc_pages_noprof"]
    pub fn alloc_pages_noprof(gfp_mask: u32, order: u32) -> *mut page;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_camera_c0_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_begin_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_end_cpu_access(dma_buf: *mut dma_buf, dir: u32) -> i32;
    pub fn dma_buf_fd(dmabuf: *mut dma_buf, flags: i32) -> i32;
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_get_flags(dmabuf: *mut dma_buf, flags: *mut u64) -> i32;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    pub fn dma_buf_vmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map) -> i32;
    pub fn dma_buf_vunmap_unlocked(dmabuf: *mut dma_buf, map: *mut iosys_map);
    pub fn dma_fence_add_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb, func: Option<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb)>) -> i32;
    pub fn dma_fence_check_and_signal_locked(fence: *mut dma_fence) -> bool;
    pub fn dma_fence_context_alloc(num: u32) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_dma_fence_get"]
    pub fn dma_fence_get(fence: *mut dma_fence) -> *mut dma_fence;
    #[link_name = "__kabi_wrap_camera_c0_dma_fence_get_status_locked"]
    pub fn dma_fence_get_status_locked(fence: *mut dma_fence) -> i32;
    pub fn dma_fence_init(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    #[link_name = "__kabi_wrap_camera_c0_dma_fence_is_signaled_locked"]
    pub fn dma_fence_is_signaled_locked(fence: *mut dma_fence) -> bool;
    pub fn __rcu_read_lock();
    pub fn __rcu_read_unlock();
    pub fn dma_fence_driver_name(fence: *mut dma_fence) -> *const u8;
    #[link_name = "__kabi_wrap_camera_c0_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    pub fn dma_fence_release(kref: *mut kref);
    pub fn dma_fence_remove_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_dma_fence_set_error"]
    pub fn dma_fence_set_error(fence: *mut dma_fence, error: i32);
    #[link_name = "__kabi_wrap_camera_c0_dma_fence_spinlock"]
    pub fn dma_fence_spinlock(fence: *mut dma_fence) -> *mut spinlock;
    pub fn dma_heap_buffer_alloc(heap: *mut dma_heap, len: u64, fd_flags: u32, heap_flags: u64) -> *mut dma_buf;
    pub fn dma_heap_find(name: *const u8) -> *mut dma_heap;
    #[link_name = "__kabi_wrap_camera_c0_dma_set_mask_and_coherent"]
    pub fn dma_set_mask_and_coherent(dev: *mut device, mask: u64) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    #[link_name = "__kabi_wrap_camera_c0_dma_set_seg_boundary"]
    pub fn dma_set_seg_boundary(dev: *mut device, mask: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kfree_sensitive(objp: *const core::ffi::c_void);
    pub fn kmem_cache_alloc_noprof(cachep: *mut kmem_cache, flags: u32) -> *mut core::ffi::c_void;
    pub fn kmem_cache_destroy(s: *mut kmem_cache);
    pub fn kmem_cache_free(s: *mut kmem_cache, objp: *mut core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: of (36 symbols) ---
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_clk_get_from_provider(clkspec: *mut of_phandle_args) -> *mut clk;
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_find_compatible_node(from: *mut device_node, r#type: *const u8, compat: *const u8) -> *mut device_node;
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    #[link_name = "__kabi_wrap_camera_c0_of_find_i2c_device_by_node"]
    pub fn of_find_i2c_device_by_node(node: *mut device_node) -> *mut i2c_client;
    pub fn of_find_node_by_name(from: *mut device_node, name: *const u8) -> *mut device_node;
    #[link_name = "__kabi_wrap_camera_c0_of_find_node_by_path"]
    pub fn of_find_node_by_path(path: *const u8) -> *mut device_node;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_child_by_name(node: *const device_node, name: *const u8) -> *mut device_node;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_get_parent(node: *const device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_match_device(matches: *const of_device_id, dev: *const device) -> *const of_device_id;
    pub fn of_match_node(matches: *const of_device_id, node: *const device_node) -> *const of_device_id;
    #[link_name = "__kabi_wrap_camera_c0_of_node_full_name"]
    pub fn of_node_full_name(np: *const device_node) -> *const u8;
    #[link_name = "__kabi_wrap_camera_c0_of_node_get"]
    pub fn of_node_get(node: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_camera_c0_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_camera_c0_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_camera_c0_of_parse_phandle_with_args"]
    pub fn of_parse_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8, index: i32, out_args: *mut of_phandle_args) -> i32;
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_match_string(np: *const device_node, propname: *const u8, string: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    pub fn of_property_read_u64(np: *const device_node, propname: *const u8, out_value: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_of_property_read_u8"]
    pub fn of_property_read_u8(np: *const device_node, propname: *const u8, out_value: *mut u8) -> i32;
    // --- subsystem: other (277 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c0_IClientEnv_open"]
    pub fn IClientEnv_open(__kw_self: Object, uid_val: u32, obj_ptr: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_ITrustedCameraDriver_dynamicConfigureFDPort"]
    pub fn ITrustedCameraDriver_dynamicConfigureFDPort(__kw_self: Object, protect: u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_ITrustedCameraDriver_dynamicConfigurePortsV2"]
    pub fn ITrustedCameraDriver_dynamicConfigurePortsV2(__kw_self: Object, port_info_ptr: *const PortInfo, port_info_len: u64) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_ITrustedCameraDriver_dynamicProtectSensor"]
    pub fn ITrustedCameraDriver_dynamicProtectSensor(__kw_self: Object, phy_info_ptr: *const ITCDriverSensorInfo) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_Object_release"]
    pub fn Object_release(o: Object) -> i32;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c0___arch_hweight32"]
    pub fn __arch_hweight32(w: u32) -> u32;
    pub fn __compiletime_assert_740();
    pub fn __compiletime_assert_741();
    pub fn __compiletime_assert_742();
    pub fn __compiletime_assert_743();
    pub fn __compiletime_assert_745();
    pub fn __compiletime_assert_746();
    pub fn __compiletime_assert_747();
    pub fn __compiletime_assert_974();
    pub fn __compiletime_assert_975();
    pub fn __compiletime_assert_976();
    pub fn __compiletime_assert_978();
    pub fn __compiletime_assert_979();
    pub fn __compiletime_assert_981();
    pub fn __compiletime_assert_982();
    pub fn __compiletime_assert_984();
    pub fn __compiletime_assert_985();
    pub fn __compiletime_assert_987();
    pub fn __media_device_register(mdev: *mut media_device, owner: *mut module) -> i32;
    #[link_name = "__kabi_wrap_camera_c0___must_check_overflow"]
    pub fn __must_check_overflow(overflow: bool) -> bool;
    pub fn __release_region(arg0: *mut resource, arg1: u64, arg2: u64);
    pub fn __request_region(arg0: *mut resource, start: u64, n: u64, name: *const u8, flags: i32) -> *mut resource;
    #[link_name = "__kabi_wrap_camera_c0___simple_attr_check_format"]
    pub fn __simple_attr_check_format(fmt: *const u8, ...);
    pub fn __v4l2_device_register_subdev(v4l2_dev: *mut v4l2_device, sd: *mut v4l2_subdev, module: *mut module) -> i32;
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_camera_c0_bitmap_clear"]
    pub fn bitmap_clear(map: *mut u64, start: u32, nbits: u32);
    #[link_name = "__kabi_wrap_camera_c0_bitmap_empty"]
    pub fn bitmap_empty(src: *const u64, nbits: u32) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_bitmap_find_next_zero_area"]
    pub fn bitmap_find_next_zero_area(map: *mut u64, size: u64, start: u64, nr: u32, align_mask: u64) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_bitmap_set"]
    pub fn bitmap_set(map: *mut u64, start: u32, nbits: u32);
    #[link_name = "__kabi_wrap_camera_c0_bitmap_zero"]
    pub fn bitmap_zero(dst: *mut u64, nbits: u32);
    pub fn bus_find_device(bus: *const bus_type, start: *mut device, data: *const core::ffi::c_void, r#match: Option<unsafe extern "C" fn(*mut device, *const core::ffi::c_void) -> i32>) -> *mut device;
    #[link_name = "__kabi_wrap_camera_c0_cam_cx_ipeak_register_cx_ipeak"]
    pub fn cam_cx_ipeak_register_cx_ipeak(soc_info: *mut cam_hw_soc_info) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_cam_cx_ipeak_unvote_cx_ipeak"]
    pub fn cam_cx_ipeak_unvote_cx_ipeak(soc_info: *mut cam_hw_soc_info) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_cam_cx_ipeak_update_vote_cx_ipeak"]
    pub fn cam_cx_ipeak_update_vote_cx_ipeak(soc_info: *mut cam_hw_soc_info, apply_level: i32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_cam_debugfs_available"]
    pub fn cam_debugfs_available() -> bool;
    pub fn cam_eeprom_shutdown(e_ctrl: *mut cam_eeprom_ctrl_t);
    #[link_name = "__kabi_wrap_camera_c0_cam_get_ddr_type"]
    pub fn cam_get_ddr_type() -> i32;
    pub fn cam_hw_get_cci_ops(i2c_list: *mut i2c_settings_list) -> u32;
    pub fn cam_hw_notify_v4l2_error_event(name: *mut u8, ctrl: *mut core::ffi::c_void, id: u32, error_type: u32, error_code: u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_cam_hw_util_hw_lock"]
    pub fn cam_hw_util_hw_lock(hw_info: *mut cam_hw_info);
    #[link_name = "__kabi_wrap_camera_c0_cam_hw_util_hw_lock_irqsave"]
    pub fn cam_hw_util_hw_lock_irqsave(hw_info: *mut cam_hw_info) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_cam_hw_util_hw_unlock"]
    pub fn cam_hw_util_hw_unlock(hw_info: *mut cam_hw_info);
    #[link_name = "__kabi_wrap_camera_c0_cam_hw_util_hw_unlock_irqrestore"]
    pub fn cam_hw_util_hw_unlock_irqrestore(hw_info: *mut cam_hw_info, flags: u64);
    #[link_name = "__kabi_wrap_camera_c0_cam_hw_util_init_hw_lock"]
    pub fn cam_hw_util_init_hw_lock(hw_info: *mut cam_hw_info);
    #[link_name = "__kabi_wrap_camera_c0_cam_irq_controller_test_irq_line"]
    pub fn cam_irq_controller_test_irq_line(irq_controller: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_cam_irq_th_payload_init"]
    pub fn cam_irq_th_payload_init(th_payload: *mut cam_irq_th_payload);
    #[link_name = "__kabi_wrap_camera_c0_cam_isp_hw_evt_type_to_string"]
    pub fn cam_isp_hw_evt_type_to_string(evt_type: u32) -> *const u8;
    #[link_name = "__kabi_wrap_camera_c0_cam_mem_is_secure_buf"]
    pub fn cam_mem_is_secure_buf(buf_handle: i32) -> bool;
    pub fn cam_sensor_core_power_up(ctrl: *mut cam_sensor_power_ctrl_t, soc_info: *mut cam_hw_soc_info, i3c_probe_status: *mut completion) -> i32;
    pub fn cam_sensor_count_elems_i3c_device_id(dev: *mut device_node, num_entries: *mut i32, sensor_id_table_str: *mut u8) -> i32;
    pub fn cam_sensor_fill_i3c_device_id(dev: *mut device_node, num_entries: i32, sensor_id_table_str: *mut u8, sensor_i3c_device_id: *mut i3c_device_id) -> i32;
    pub fn cam_sensor_i2c_command_parser(io_master: *mut camera_io_master, i2c_reg_settings: *mut i2c_settings_array, cmd_desc: *mut cam_cmd_buf_desc, num_cmd_buffers: i32, io_cfg: *mut cam_buf_io_cfg) -> i32;
    pub fn cam_sensor_i2c_read_and_write_data(i2c_settings: *mut i2c_settings_array, io_master_info: *mut camera_io_master) -> i32;
    pub fn cam_sensor_module_add_i2c_device(ctrl_struct: *mut core::ffi::c_void, device_type: i32);
    pub fn cam_sensor_update_power_settings(cmd_buf: *mut core::ffi::c_void, cmd_length: u32, power_info: *mut cam_sensor_power_ctrl_t, cmd_buf_len: u64) -> i32;
    pub fn cam_sensor_util_add_read_buf_to_list(read_buf_list: *mut list_head, read_buffer_handle: i32) -> i32;
    pub fn cam_sensor_util_get_current_qtimer_ns(qtime_ns: *mut u64) -> i32;
    pub fn cam_sensor_util_init_gpio_pin_tbl(soc_info: *mut cam_hw_soc_info, pgpio_num_info: *mut *mut msm_camera_gpio_num_info) -> i32;
    pub fn cam_sensor_util_power_down(ctrl: *mut cam_sensor_power_ctrl_t, soc_info: *mut cam_hw_soc_info) -> i32;
    pub fn cam_sensor_util_release_read_buf(read_buf_list: *mut list_head);
    pub fn cam_sensor_util_write_qtimer_to_io_buffer(qtime_ns: u64, io_cfg: *mut cam_buf_io_cfg) -> i32;
    pub fn cam_sensor_utils_parse_pm_ctrl_flag(of_node: *mut device_node, io_master_info: *mut camera_io_master);
    #[link_name = "__kabi_wrap_camera_c0_cam_soc_util_r"]
    pub fn cam_soc_util_r(soc_info: *mut cam_hw_soc_info, base_index: u32, offset: u32) -> u32;
    #[link_name = "__kabi_wrap_camera_c0_cam_soc_util_r_mb"]
    pub fn cam_soc_util_r_mb(soc_info: *mut cam_hw_soc_info, base_index: u32, offset: u32) -> u32;
    #[link_name = "__kabi_wrap_camera_c0_cam_soc_util_w_mb"]
    pub fn cam_soc_util_w_mb(soc_info: *mut cam_hw_soc_info, base_index: u32, offset: u32, data: u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_cam_tfe_hw_mgr_deinit"]
    pub fn cam_tfe_hw_mgr_deinit();
    #[link_name = "__kabi_wrap_camera_c0_cam_tfe_hw_mgr_init"]
    pub fn cam_tfe_hw_mgr_init(hw_mgr_intf: *mut cam_hw_mgr_intf, iommu_hdl: *mut i32) -> i32;
    pub fn camera_io_dev_poll(io_master_info: *mut camera_io_master, addr: u32, data: u16, data_mask: u32, addr_type: u32, data_type: u32, delay_ms: u32) -> i32;
    pub fn camera_io_dev_read_seq(io_master_info: *mut camera_io_master, addr: u32, data: *mut u8, addr_type: u32, data_type: u32, num_bytes: i32) -> i32;
    pub fn camera_io_dev_write(io_master_info: *mut camera_io_master, write_setting: *mut cam_sensor_i2c_reg_setting) -> i32;
    pub fn camera_io_dev_write_continuous(io_master_info: *mut camera_io_master, write_setting: *mut cam_sensor_i2c_reg_setting, cam_sensor_i2c_write_flag: u8) -> i32;
    pub fn camera_io_init(io_master_info: *mut camera_io_master) -> i32;
    pub fn camera_io_release(io_master_info: *mut camera_io_master) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_bind_all(parent: *mut device, data: *mut core::ffi::c_void) -> i32;
    pub fn component_del(arg0: *mut device, arg1: *const component_ops);
    pub fn component_master_add_with_match(arg0: *mut device, arg1: *const component_master_ops, arg2: *mut component_match) -> i32;
    pub fn component_master_del(arg0: *mut device, arg1: *const component_master_ops);
    #[link_name = "__kabi_wrap_camera_c0_component_match_add"]
    pub fn component_match_add(parent: *mut device, matchptr: *mut *mut component_match, compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, compare_data: *mut core::ffi::c_void);
    pub fn component_unbind_all(parent: *mut device, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_camera_c0_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_cpu_relax"]
    pub fn cpu_relax();
    pub fn default_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    pub fn delete_request(i2c_array: *mut i2c_settings_array) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_div_u64_rem"]
    pub fn div_u64_rem(dividend: u64, divisor: u32, remainder: *mut u32) -> u64;
    pub fn down(sem: *mut semaphore);
    pub fn fd_install(fd: u32, file: *mut file);
    #[link_name = "__kabi_wrap_camera_c0_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_camera_c0_find_first_zero_bit"]
    pub fn find_first_zero_bit(addr: *const u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_find_next_zero_bit"]
    pub fn find_next_zero_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    pub fn firmware_request_nowarn(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_gen_pool_add"]
    pub fn gen_pool_add(pool: *mut gen_pool, addr: u64, size: u64, nid: i32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_gen_pool_alloc"]
    pub fn gen_pool_alloc(pool: *mut gen_pool, size: u64) -> u64;
    pub fn gen_pool_create(arg0: i32, arg1: i32) -> *mut gen_pool;
    pub fn gen_pool_destroy(arg0: *mut gen_pool);
    #[link_name = "__kabi_wrap_camera_c0_gen_pool_free"]
    pub fn gen_pool_free(pool: *mut gen_pool, addr: u64, size: u64);
    pub fn generic_file_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn get_client_env_object(clientEnvObj: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_camera_c0_get_dma_buf"]
    pub fn get_dma_buf(dmabuf: *mut dma_buf);
    #[link_name = "__kabi_wrap_camera_c0_get_order"]
    pub fn get_order(size: u64) -> i32;
    pub fn get_random_bytes(buf: *mut core::ffi::c_void, len: u64);
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_camera_c0_gpio_get_value_cansleep"]
    pub fn gpio_get_value_cansleep(gpio: u32) -> i32;
    pub fn gpio_request_one(gpio: u32, flags: u64, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_gpio_set_value_cansleep"]
    pub fn gpio_set_value_cansleep(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_camera_c0_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_camera_c0_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn iommu_attach_device(domain: *mut iommu_domain, dev: *mut device) -> i32;
    pub fn iommu_detach_device(domain: *mut iommu_domain, dev: *mut device);
    pub fn iommu_get_domain_for_dev(dev: *mut device) -> *mut iommu_domain;
    pub fn iommu_map(domain: *mut iommu_domain, iova: u64, paddr: u64, size: u64, prot: i32, gfp: u32) -> i32;
    pub fn iommu_map_sg(domain: *mut iommu_domain, iova: u64, sg: *mut scatterlist, nents: u32, prot: i32, gfp: u32) -> i64;
    pub fn iommu_set_fault_handler(domain: *mut iommu_domain, handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>, token: *mut core::ffi::c_void);
    pub fn iommu_unmap(domain: *mut iommu_domain, iova: u64, size: u64) -> u64;
    pub fn kobject_add(kobj: *mut kobject, parent: *mut kobject, fmt: *const u8, ...) -> i32;
    pub fn kobject_init(kobj: *mut kobject, ktype: *const kobj_type);
    pub fn kobject_put(kobj: *mut kobject);
    #[link_name = "__kabi_wrap_camera_c0_kref_get"]
    pub fn kref_get(kref: *mut kref);
    #[link_name = "__kabi_wrap_camera_c0_kref_get_unless_zero"]
    pub fn kref_get_unless_zero(kref: *mut kref) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_camera_c0_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_kref_read"]
    pub fn kref_read(kref: *const kref) -> u32;
    pub fn kstrtobool(s: *const u8, res: *mut bool) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_kstrtos32"]
    pub fn kstrtos32(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_kstrtou64"]
    pub fn kstrtou64(s: *const u8, base: u32, res: *mut u64) -> i32;
    pub fn kstrtou8(s: *const u8, base: u32, res: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_camera_c0_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_camera_c0_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_camera_c0_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_camera_c0_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_list_empty_careful"]
    pub fn list_empty_careful(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_list_rotate_left"]
    pub fn list_rotate_left(head: *mut list_head);
    pub fn list_sort(r#priv: *mut core::ffi::c_void, head: *mut list_head, cmp: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const list_head, *const list_head) -> i32>);
    #[link_name = "__kabi_wrap_camera_c0_list_splice_init"]
    pub fn list_splice_init(list: *mut list_head, head: *mut list_head);
    pub fn lock_power_sync_mutex(cci_client: *mut cam_sensor_cci_client, master: i32);
    pub fn media_device_cleanup(mdev: *mut media_device);
    pub fn media_device_init(mdev: *mut media_device);
    pub fn media_device_unregister(mdev: *mut media_device);
    #[link_name = "__kabi_wrap_camera_c0_media_entity_cleanup"]
    pub fn media_entity_cleanup(entity: *mut media_entity);
    pub fn media_entity_pads_init(entity: *mut media_entity, num_pads: u16, pads: *mut media_pad) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_lend(dmabuf: *mut dma_buf, arg: *mut mem_buf_lend_kernel_arg) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_camera_fill_vreg_params(soc_info: *mut cam_hw_soc_info, power_setting: *mut cam_sensor_power_setting, power_setting_size: u16) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_mul_u64_u32_div"]
    pub fn mul_u64_u32_div(a: u64, mul: u32, divisor: u32) -> u64;
    pub fn ns_to_timespec64(nsec: i64) -> timespec64;
    pub fn panic(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_camera_c0_parklens_atomic_read"]
    pub fn parklens_atomic_read(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_parklens_atomic_set"]
    pub fn parklens_atomic_set(v: *mut atomic_t, i: i32);
    pub fn parklens_event_create(event: *mut parklens_event) -> i32;
    pub fn parklens_event_destroy(event: *mut parklens_event) -> i32;
    pub fn parklens_event_set(event: *mut parklens_event) -> i32;
    pub fn parklens_exit_thread(status: bool) -> bool;
    pub fn parklens_thread_run(thread_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, thread_name: *mut u8) -> *mut task_struct;
    pub fn parklens_wait_single_event(event: *mut parklens_event, timeout: u32) -> i32;
    pub fn parklens_wake_lock_acquire(lock: *mut parklens_wake_lock) -> i32;
    pub fn parklens_wake_lock_create(lock: *mut parklens_wake_lock, name: *const u8) -> i32;
    pub fn parklens_wake_lock_destroy(lock: *mut parklens_wake_lock) -> i32;
    pub fn parklens_wake_lock_release(lock: *mut parklens_wake_lock) -> i32;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    #[link_name = "__kabi_wrap_camera_c0_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn put_unused_fd(fd: u32);
    pub fn qcom_clk_crm_set_rate(clk: *mut clk, client_type: u32, client_idx: u32, pwr_st: u32, rate: u64) -> i32;
    pub fn qcom_clk_crmb_set_rate(clk: *mut clk, client_type: u32, client_idx: u32, nd_idx: u32, pwr_st: u32, ab_rate: u32, ib_rate: u32) -> i32;
    pub fn qcom_iommu_get_fault_ids(domain: *mut iommu_domain, f_ids: *mut qcom_iommu_fault_ids) -> i32;
    pub fn qcom_scm_camera_update_camnoc_qos(use_case_id: u32, qos_cnt: u32, scm_buf: *mut qcom_scm_camera_qos) -> i32;
    pub fn qcom_scm_io_readl(addr: u64, val: *mut u32) -> i32;
    pub fn qcom_scm_io_writel(addr: u64, val: u32) -> i32;
    pub fn qcom_scm_pas_auth_and_reset(peripheral: u32) -> i32;
    pub fn qcom_scm_pas_shutdown(peripheral: u32) -> i32;
    pub fn qcom_scm_set_remote_state(state: u32, id: u32) -> i32;
    pub fn qcom_scm_smmu_notify_secure_lut(dev_id: u64, secure: bool) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_refcount_dec_and_test"]
    pub fn refcount_dec_and_test(r: *mut refcount_struct) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_refcount_read"]
    pub fn refcount_read(r: *const refcount_struct) -> u32;
    pub fn release_firmware(fw: *const firmware);
    pub fn reset_control_assert(rstc: *mut reset_control) -> i32;
    pub fn reset_control_deassert(rstc: *mut reset_control) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn sched_setscheduler(arg0: *mut task_struct, arg1: i32, arg2: *const sched_param) -> i32;
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn sg_alloc_table(arg0: *mut sg_table, arg1: u32, arg2: u32) -> i32;
    pub fn sg_free_table(arg0: *mut sg_table);
    #[link_name = "__kabi_wrap_camera_c0_sg_next"]
    pub fn sg_next(sg: *mut scatterlist) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_camera_c0_sg_page"]
    pub fn sg_page(sg: *mut scatterlist) -> *mut page;
    #[link_name = "__kabi_wrap_camera_c0_sg_phys"]
    pub fn sg_phys(sg: *mut scatterlist) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_sg_set_page"]
    pub fn sg_set_page(sg: *mut scatterlist, page: *mut page, len: u32, offset: u32);
    pub fn simple_attr_open(inode: *mut inode, file: *mut file, get: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u64) -> i32>, set: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>, fmt: *const u8) -> i32;
    pub fn simple_attr_read(file: *mut file, buf: *mut u8, len: u64, ppos: *mut i64) -> i64;
    pub fn simple_attr_release(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_attr_write(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn simple_attr_write_signed(file: *mut file, buf: *const u8, len: u64, ppos: *mut i64) -> i64;
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn simple_strtoul(cp: *const u8, endp: *mut *mut u8, base: u32) -> u64;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn smmu_proxy_get_csf_version(csf_version: *mut csf_version) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_spi_get_drvdata"]
    pub fn spi_get_drvdata(spi: *const spi_device) -> *mut core::ffi::c_void;
    pub fn sync_file_create(fence: *mut dma_fence) -> *mut sync_file;
    pub fn sync_file_get_fence(fd: i32) -> *mut dma_fence;
    pub fn synx_async_wait(session: *mut synx_session, params: *mut synx_callback_params) -> i32;
    pub fn synx_cancel_async_wait(session: *mut synx_session, params: *mut synx_callback_params) -> i32;
    pub fn synx_create(session: *mut synx_session, params: *mut synx_create_params) -> i32;
    pub fn synx_import(session: *mut synx_session, params: *mut synx_import_params) -> i32;
    pub fn synx_initialize(params: *mut synx_initialization_params) -> *mut synx_session;
    pub fn synx_recover(id: u32) -> i32;
    pub fn synx_release(session: *mut synx_session, h_synx: u32) -> i32;
    pub fn synx_signal(session: *mut synx_session, h_synx: u32, status: u32) -> i32;
    pub fn synx_uninitialize(session: *mut synx_session) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_task_nice"]
    pub fn task_nice(p: *const task_struct) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_test_and_set_bit"]
    pub fn test_and_set_bit(nr: i64, addr: *mut u64) -> bool;
    pub fn time64_to_tm(totalsecs: i64, offset: i32, result: *mut tm);
    pub fn tpg_1_3_layer_init(hw: *mut tpg_hw) -> i32;
    pub fn tpg_1_4_layer_init(hw: *mut tpg_hw) -> i32;
    pub fn tpg_hw_v_1_3_dump_status(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_3_init(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_3_process_cmd(hw: *mut tpg_hw, cmd: u32, arg: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_3_start(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_3_stop(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_4_dump_status(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_4_handle_irq(hw: *mut tpg_hw) -> u32;
    pub fn tpg_hw_v_1_4_init(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_4_process_cmd(hw: *mut tpg_hw, cmd: u32, arg: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_4_start(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn tpg_hw_v_1_4_stop(hw: *mut tpg_hw, data: *mut core::ffi::c_void) -> i32;
    pub fn unlock_power_sync_mutex(cci_client: *mut cam_sensor_cci_client, master: i32);
    pub fn up(sem: *mut semaphore);
    pub fn v4l2_device_register(dev: *mut device, v4l2_dev: *mut v4l2_device) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_v4l2_device_register_subdev_nodes"]
    pub fn v4l2_device_register_subdev_nodes(v4l2_dev: *mut v4l2_device) -> i32;
    pub fn v4l2_device_unregister(v4l2_dev: *mut v4l2_device);
    pub fn v4l2_device_unregister_subdev(sd: *mut v4l2_subdev);
    pub fn v4l2_event_pending(fh: *mut v4l2_fh) -> i32;
    pub fn v4l2_event_queue(vdev: *mut video_device, ev: *const v4l2_event);
    pub fn v4l2_event_subscribe(fh: *mut v4l2_fh, sub: *const v4l2_event_subscription, elems: u32, ops: *const v4l2_subscribed_event_ops) -> i32;
    pub fn v4l2_event_unsubscribe(fh: *mut v4l2_fh, sub: *const v4l2_event_subscription) -> i32;
    pub fn v4l2_fh_open(filp: *mut file) -> i32;
    pub fn v4l2_fh_release(filp: *mut file) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_v4l2_get_subdevdata"]
    pub fn v4l2_get_subdevdata(sd: *const v4l2_subdev) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_camera_c0_v4l2_set_subdevdata"]
    pub fn v4l2_set_subdevdata(sd: *mut v4l2_subdev, p: *mut core::ffi::c_void);
    pub fn v4l2_subdev_init(sd: *mut v4l2_subdev, ops: *const v4l2_subdev_ops);
    pub fn video_device_alloc() -> *mut video_device;
    #[link_name = "__kabi_wrap_camera_c0_video_device_node_name"]
    pub fn video_device_node_name(vdev: *mut video_device) -> *const u8;
    pub fn video_device_release(vdev: *mut video_device);
    pub fn video_device_release_empty(vdev: *mut video_device);
    #[link_name = "__kabi_wrap_camera_c0_video_drvdata"]
    pub fn video_drvdata(file: *mut file) -> *mut core::ffi::c_void;
    pub fn video_ioctl2(file: *mut file, cmd: u32, arg: u64) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_video_register_device"]
    pub fn video_register_device(vdev: *mut video_device, r#type: u32, nr: i32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_video_set_drvdata"]
    pub fn video_set_drvdata(vdev: *mut video_device, data: *mut core::ffi::c_void);
    pub fn video_unregister_device(vdev: *mut video_device);
    pub fn vscnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: power_clk (20 symbols) ---
    #[link_name = "__kabi_wrap_camera_c0_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn clk_get_rate(clk: *mut clk) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_round_rate(clk: *mut clk, rate: u64) -> i64;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    pub fn icc_set_tag(path: *mut icc_path, tag: u32);
    pub fn regulator_count_voltages(regulator: *mut regulator) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_is_enabled(regulator: *mut regulator) -> i32;
    pub fn regulator_put(regulator: *mut regulator);
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_mode(regulator: *mut regulator, mode: u32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (25 symbols) ---
    pub fn crm_get_device(name: *const u8) -> *const device;
    pub fn crm_write_pwr_states(dev: *const device, drv_id: u32) -> i32;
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
    pub fn mmrm_client_set_value_in_range(client: *mut mmrm_client, client_data: *mut mmrm_client_data, val: *mut mmrm_client_res_value) -> i32;
    pub fn qcom_mdt_get_size(fw: *const firmware) -> i64;
    pub fn qcom_mdt_load(dev: *mut device, fw: *const firmware, fw_name: *const u8, pas_id: i32, mem_region: *mut core::ffi::c_void, mem_phys: u64, mem_size: u64, reloc_base: *mut u64) -> i32;
    pub fn qcom_va_md_add_region(entry: *mut va_md_entry) -> i32;
    pub fn qcom_va_md_register(name: *const u8, nb: *mut notifier_block) -> i32;
    pub fn rpmh_drv_start(dev: *const device) -> i32;
    pub fn rpmh_drv_stop(dev: *const device) -> i32;
    pub fn rpmh_get_device(name: *const u8, drv_id: u32) -> *const device;
    pub fn rpmh_write_sleep_and_wake_no_child(dev: *const device) -> i32;
    pub fn socinfo_get_part_count(part: u32) -> i32;
    pub fn socinfo_get_subpart_info(part: u32, part_info: *mut u32, num_parts: u32) -> i32;
    // --- subsystem: string (14 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kstrdup(s: *const u8, gfp: u32) -> *mut u8;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memdup_user(arg0: *const core::ffi::c_void, arg1: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnchr(arg0: *const u8, arg1: u64, arg2: i32) -> *mut u8;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (41 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_camera_c0___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_atomic64_add_return"]
    pub fn atomic64_add_return(i: i64, v: *mut atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_atomic64_inc_return"]
    pub fn atomic64_inc_return(v: *mut atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_atomic64_read"]
    pub fn atomic64_read(v: *const atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_atomic64_set"]
    pub fn atomic64_set(v: *mut atomic64_t, i: i64);
    #[link_name = "__kabi_wrap_camera_c0_atomic_add"]
    pub fn atomic_add(i: i32, v: *mut atomic_t);
    #[link_name = "__kabi_wrap_camera_c0_atomic_cmpxchg"]
    pub fn atomic_cmpxchg(v: *mut atomic_t, old: i32, new: i32) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_camera_c0_atomic_dec_and_test"]
    pub fn atomic_dec_and_test(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_atomic_dec_return"]
    pub fn atomic_dec_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_atomic_fetch_inc"]
    pub fn atomic_fetch_inc(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_camera_c0_atomic_inc_not_zero"]
    pub fn atomic_inc_not_zero(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_camera_c0_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_camera_c0_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_camera_c0_atomic_sub"]
    pub fn atomic_sub(i: i32, v: *mut atomic_t);
    pub fn complete(arg0: *mut completion);
    pub fn complete_all(arg0: *mut completion);
    pub fn down_read(sem: *mut rw_semaphore);
    pub fn down_write(sem: *mut rw_semaphore);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_camera_c0_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_camera_c0_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_camera_c0_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_camera_c0_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_camera_c0_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_camera_c0_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_camera_c0_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn up_read(sem: *mut rw_semaphore);
    pub fn up_write(sem: *mut rw_semaphore);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (15 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    #[link_name = "__kabi_wrap_camera_c0_ktime_add_us"]
    pub fn ktime_add_us(kt: i64, usec: u64) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_ktime_compare"]
    pub fn ktime_compare(cmp1: i64, cmp2: i64) -> i32;
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_camera_c0_ktime_get_boottime_ns"]
    pub fn ktime_get_boottime_ns() -> u64;
    #[link_name = "__kabi_wrap_camera_c0_ktime_get_boottime_ts64"]
    pub fn ktime_get_boottime_ts64(ts: *mut timespec64);
    #[link_name = "__kabi_wrap_camera_c0_ktime_get_clocktai_ts64"]
    pub fn ktime_get_clocktai_ts64(ts: *mut timespec64);
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    #[link_name = "__kabi_wrap_camera_c0_ktime_ms_delta"]
    pub fn ktime_ms_delta(later: i64, earlier: i64) -> i64;
    #[link_name = "__kabi_wrap_camera_c0_ktime_us_delta"]
    pub fn ktime_us_delta(later: i64, earlier: i64) -> i64;
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn msleep(msecs: u32);
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_camera_c0_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (3 symbols) ---
    #[link_name = "__kabi_wrap_camera_c0___clear_user"]
    pub fn __clear_user(to: *mut core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_camera_c0_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_camera_c0_cam_context_1();
    pub fn __kabi_asm_camera_c0_cam_context_2();
    pub fn __kabi_asm_camera_c0_cam_context_utils_3();
    pub fn __kabi_asm_camera_c0_cam_cdm_intf_4();
    pub fn __kabi_asm_camera_c0_cam_cdm_core_common_5();
    pub fn __kabi_asm_camera_c0_cam_isp_context_6();
    pub fn __kabi_asm_camera_c0_cam_isp_context_7();
    pub fn __kabi_asm_camera_c0_cam_icp_hw_mgr_8();
    pub fn __kabi_asm_camera_c0_jpeg_enc_core_9();
    pub fn __kabi_asm_camera_c0_jpeg_enc_core_10();
    pub fn __kabi_asm_camera_c0_jpeg_dma_core_11();
    pub fn __kabi_asm_camera_c0_jpeg_dma_core_12();
    pub fn __kabi_asm_camera_c0_jpeg_dma_core_13();
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut arm64_use_ng_mappings: bool;
    pub static mut cam_csiphy_xm_data: cam_csiphy_xm_data_t;
    pub static mut cam_eeprom_i2c_driver: i2c_driver;
    pub static mut cam_eeprom_platform_driver: platform_driver;
    pub static mut cam_flash_i2c_driver: i2c_driver;
    pub static mut cam_flash_platform_driver: platform_driver;
    pub static mut cam_ois_i2c_driver: i2c_driver;
    pub static mut cam_ois_platform_driver: platform_driver;
    pub static mut cam_res_mgr_driver: platform_driver;
    pub static mut cam_sensor_i2c_driver: i2c_driver;
    pub static mut cam_sensor_platform_driver: platform_driver;
    pub static mut csiphy_driver: platform_driver;
    pub static i2c_bus_type: bus_type;
    pub static mut iomem_resource: resource;
    pub static mut jiffies: u64;
    pub static mut kernel_kobj: *mut kobject;
    pub static kobj_sysfs_ops: sysfs_ops;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_int: kernel_param_ops;
    pub static param_ops_long: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
    pub static param_ops_ullong: kernel_param_ops;
    pub static platform_bus_type: bus_type;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
    pub static v4l2_subdev_call_wrappers: v4l2_subdev_ops;
    pub static mut xm_mipi_kmd_setting: u64;
}
