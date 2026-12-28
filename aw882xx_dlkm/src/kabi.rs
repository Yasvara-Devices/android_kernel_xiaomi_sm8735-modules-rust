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

// Kernel ABI Surface Summary (90 total, 31 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 19 symbols
//   [irq_work  ] 5 symbols
//   [log       ] 3 symbols
//   [mm        ] 6 symbols
//   [of        ] 4 symbols
//   [other     ] 37 symbols
//   [string    ] 7 symbols
//   [sync      ] 3 symbols
//   [time      ] 4 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (19 symbols) ---
    pub fn cdev_tevent_add_str(event: *mut misight_mievent, key: *const u8, value: *const u8) -> i32;
    pub fn cdev_tevent_alloc(eventid: u32) -> *mut misight_mievent;
    pub fn cdev_tevent_destroy(event: *mut misight_mievent);
    pub fn cdev_tevent_write(event: *mut misight_mievent) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_class_create_file"]
    pub fn class_create_file(class: *const class, attr: *const class_attribute) -> i32;
    pub fn class_register(class: *const class) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_class_remove_file"]
    pub fn class_remove_file(class: *const class, attr: *const class_attribute);
    pub fn class_unregister(class: *const class);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn devm_free_irq(dev: *mut device, irq: u32, dev_id: *mut core::ffi::c_void);
    pub fn devm_gpio_request_one(dev: *mut device, gpio: u32, flags: u64, label: *const u8) -> i32;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn misc_deregister(misc: *mut miscdevice);
    pub fn misc_register(misc: *mut miscdevice) -> i32;
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (5 symbols) ---
    #[link_name = "__kabi_wrap_aw882xx_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    #[link_name = "__kabi_wrap_aw882xx_dlkm__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_aw882xx_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    // --- subsystem: of (4 symbols) ---
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (37 symbols) ---
    #[link_name = "__kabi_wrap_aw882xx_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn check_smartpa_type(name: *const u8) -> bool;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_gpio_get_value_cansleep"]
    pub fn gpio_get_value_cansleep(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_gpio_set_value_cansleep"]
    pub fn gpio_set_value_cansleep(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_i2c_master_send"]
    pub fn i2c_master_send(client: *const i2c_client, buf: *const u8, count: i32) -> i32;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn power_supply_get_by_name(name: *const u8) -> *mut power_supply;
    pub fn power_supply_get_property(psy: *mut power_supply, psp: u32, val: *mut power_supply_propval) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn set_smartpa_codec(dev: *mut device, dai_name: *const u8);
    pub fn set_smartpa_type(name: *const u8, size: u32) -> i32;
    pub fn snd_soc_component_add_controls(component: *mut snd_soc_component, controls: *const snd_kcontrol_new, num_controls: u32) -> i32;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    pub fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: string (7 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    // --- subsystem: sync (3 symbols) ---
    #[link_name = "__kabi_wrap_aw882xx_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (4 symbols) ---
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_aw882xx_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_aw882xx_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_aw882xx_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
