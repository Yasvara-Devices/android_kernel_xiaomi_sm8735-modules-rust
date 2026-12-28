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

// Kernel ABI Surface Summary (101 total, 42 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 10 symbols
//   [io        ] 6 symbols
//   [irq_work  ] 6 symbols
//   [log       ] 4 symbols
//   [mm        ] 5 symbols
//   [of        ] 7 symbols
//   [other     ] 45 symbols
//   [string    ] 5 symbols
//   [sync      ] 6 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn device_create_file(device: *mut device, entry: *const device_attribute) -> i32;
    pub fn devm_gpio_request_one(dev: *mut device, gpio: u32, flags: u64, label: *const u8) -> i32;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    pub fn devm_snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: io (6 symbols) ---
    pub fn __devm_regmap_init_i2c(i2c: *mut i2c_client, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    pub fn regmap_bulk_read(map: *mut regmap, reg: u32, val: *mut core::ffi::c_void, val_count: u64) -> i32;
    pub fn regmap_bulk_write(map: *mut regmap, reg: u32, val: *const core::ffi::c_void, val_count: u64) -> i32;
    pub fn regmap_exit(map: *mut regmap);
    pub fn regmap_read(map: *mut regmap, reg: u32, val: *mut u32) -> i32;
    pub fn regmap_write(map: *mut regmap, reg: u32, val: u32) -> i32;
    // --- subsystem: irq_work (6 symbols) ---
    #[link_name = "__kabi_wrap_sia91xx_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_sia91xx_dlkm_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_sia91xx_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    pub fn devm_kstrdup(dev: *mut device, s: *const u8, gfp: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (7 symbols) ---
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_of_property_read_s32"]
    pub fn of_property_read_s32(np: *const device_node, propname: *const u8, out_value: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (45 symbols) ---
    #[link_name = "__kabi_wrap_sia91xx_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn check_smartpa_type(name: *const u8) -> bool;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_crc16_maxim"]
    pub fn crc16_maxim(data: *mut u8, length: u32) -> u16;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_crc32"]
    pub fn crc32(data: *mut u8, length: u32) -> u32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_crc4_itu"]
    pub fn crc4_itu(data: *mut u8, length: u32) -> u8;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_crc8_maxim"]
    pub fn crc8_maxim(data: *mut u8, length: u32) -> u8;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn get_smartpa_type() -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_get_value"]
    pub fn gpio_get_value(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_get_value_cansleep"]
    pub fn gpio_get_value_cansleep(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_set_value"]
    pub fn gpio_set_value(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_set_value_cansleep"]
    pub fn gpio_set_value_cansleep(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_sia91xx_dlkm_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_params_channels"]
    pub fn params_channels(p: *const snd_pcm_hw_params) -> u32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_params_format"]
    pub fn params_format(p: *const snd_pcm_hw_params) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_params_rate"]
    pub fn params_rate(p: *const snd_pcm_hw_params) -> u32;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn set_smartpa_codec(dev: *mut device, dai_name: *const u8);
    pub fn set_smartpa_type(name: *const u8, size: u32) -> i32;
    pub fn simple_strtoul(cp: *const u8, endp: *mut *mut u8, base: u32) -> u64;
    pub fn snd_pcm_format_physical_width(format: i32) -> i32;
    pub fn snd_soc_bytes_info_ext(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_bytes_tlv_callback(kcontrol: *mut snd_kcontrol, op_flag: i32, size: u32, tlv: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_dapm_add_routes(dapm: *mut snd_soc_dapm_context, route: *const snd_soc_dapm_route, num: i32) -> i32;
    pub fn snd_soc_dapm_new_controls(dapm: *mut snd_soc_dapm_context, widget: *const snd_soc_dapm_widget, num: u32) -> i32;
    pub fn snd_soc_dapm_to_component(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_component;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_timespec64_sub"]
    pub fn timespec64_sub(lhs: timespec64, rhs: timespec64) -> timespec64;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_timespec64_to_ns"]
    pub fn timespec64_to_ns(ts: *const timespec64) -> i64;
    // --- subsystem: string (5 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (6 symbols) ---
    #[link_name = "__kabi_wrap_sia91xx_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_sia91xx_dlkm_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_sia91xx_dlkm_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (5 symbols) ---
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_sia91xx_dlkm_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_sia91xx_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_sia91xx_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_sia91xx_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
