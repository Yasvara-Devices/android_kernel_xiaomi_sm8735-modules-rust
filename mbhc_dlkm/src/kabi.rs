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

// Kernel ABI Surface Summary (68 total, 22 static-inline wrappers in kabi_glue.c, 8 asm helpers):
//   [driver    ] 4 symbols
//   [irq_work  ] 6 symbols
//   [log       ] 3 symbols
//   [of        ] 5 symbols
//   [other     ] 29 symbols
//   [qcom_ipc  ] 5 symbols
//   [string    ] 3 symbols
//   [sync      ] 8 symbols
//   [time      ] 4 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn devm_extcon_dev_allocate(dev: *mut device, cable: *const u32) -> *mut extcon_dev;
    pub fn devm_extcon_dev_register(dev: *mut device, edev: *mut extcon_dev) -> i32;
    // --- subsystem: irq_work (6 symbols) ---
    #[link_name = "__kabi_wrap_mbhc_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_mbhc_dlkm_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_mbhc_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_mbhc_dlkm_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: of (5 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_mbhc_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_mbhc_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_mbhc_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (29 symbols) ---
    #[link_name = "__kabi_wrap_mbhc_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __compiletime_assert_541();
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_mbhc_dlkm_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_mbhc_dlkm_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn extcon_set_state_sync(edev: *mut extcon_dev, id: u32, state: bool) -> i32;
    #[link_name = "__kabi_wrap_mbhc_dlkm_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_mbhc_dlkm_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn input_set_capability(dev: *mut input_dev, r#type: u32, code: u32);
    pub fn lpass_cdc_tx_macro_mute_hs();
    #[link_name = "__kabi_wrap_mbhc_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_cdc_pinctrl_select_active_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_sleep_state(np: *mut device_node) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_mbhc_dlkm_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn snd_jack_set_key(jack: *mut snd_jack, r#type: u32, keytype: i32) -> i32;
    pub fn snd_soc_card_jack_new(card: *mut snd_soc_card, id: *const u8, r#type: i32, jack: *mut snd_soc_jack) -> i32;
    pub fn snd_soc_component_read(component: *mut snd_soc_component, reg: u32) -> u32;
    pub fn snd_soc_component_update_bits(component: *mut snd_soc_component, reg: u32, mask: u32, val: u32) -> i32;
    pub fn snd_soc_jack_report(jack: *mut snd_soc_jack, status: i32, mask: i32);
    pub fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_mbhc_dlkm_test_and_clear_bit"]
    pub fn test_and_clear_bit(nr: i64, addr: *mut u64) -> bool;
    #[link_name = "__kabi_wrap_mbhc_dlkm_usecs_to_jiffies"]
    pub fn usecs_to_jiffies(u: u32) -> u64;
    #[link_name = "__kabi_wrap_mbhc_dlkm_wcd_mbhc_legacy_init"]
    pub fn wcd_mbhc_legacy_init(mbhc: *mut wcd_mbhc);
    // --- subsystem: qcom_ipc (5 symbols) ---
    pub fn fsa4480_reg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    pub fn fsa4480_unreg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    pub fn wcd_usbss_reg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    pub fn wcd_usbss_switch_update(ctype: u32, status: u32) -> i32;
    pub fn wcd_usbss_unreg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
    // --- subsystem: string (3 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (8 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_mbhc_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn complete(arg0: *mut completion);
    #[link_name = "__kabi_wrap_mbhc_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_mbhc_dlkm_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    // --- subsystem: time (4 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_mbhc_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_mbhc_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_1();
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_2();
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_3();
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_4();
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_5();
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_6();
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_adc_7();
    pub fn __kabi_asm_mbhc_dlkm_wcd_mbhc_adc_8();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
}
