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

// Kernel ABI Surface Summary (93 total, 46 static-inline wrappers in kabi_glue.c, 76 asm helpers):
//   [driver    ] 14 symbols
//   [io        ] 2 symbols
//   [irq_work  ] 7 symbols
//   [log       ] 5 symbols
//   [mm        ] 4 symbols
//   [of        ] 1 symbols
//   [other     ] 36 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 5 symbols
//   [sync      ] 14 symbols
//   [time      ] 2 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (14 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    pub fn devm_free_irq(dev: *mut device, irq: u32, dev_id: *mut core::ffi::c_void);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_iounmap(dev: *mut device, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_gsim_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_device_msi_free_irqs_all(dev: *mut device);
    pub fn platform_device_msi_init_and_alloc_irqs(dev: *mut device, nvec: u32, write_msi_msg: Option<unsafe extern "C" fn(*mut msi_desc, *mut msi_msg)>) -> i32;
    #[link_name = "__kabi_wrap_gsim_platform_device_register_simple"]
    pub fn platform_device_register_simple(name: *const u8, id: i32, res: *const resource, num: u32) -> *mut platform_device;
    pub fn platform_device_unregister(arg0: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: io (2 symbols) ---
    #[link_name = "__kabi_wrap_gsim_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_gsim_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (7 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_gsim_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    #[link_name = "__kabi_wrap_gsim_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_notice(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_gsim__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_gsim_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (1 symbols) ---
    #[link_name = "__kabi_wrap_gsim_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (36 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_gsim_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_gsim___arch_counter_get_cntvct"]
    pub fn __arch_counter_get_cntvct() -> u64;
    #[link_name = "__kabi_wrap_gsim___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_gsim___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_gsim___roundup_pow_of_two"]
    pub fn __roundup_pow_of_two(n: u64) -> u64;
    pub fn __warn_printk(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_gsim_arch_timer_read_cntpct_el0"]
    pub fn arch_timer_read_cntpct_el0() -> u64;
    #[link_name = "__kabi_wrap_gsim_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_gsim_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_gsim_div_u64"]
    pub fn div_u64(dividend: u64, divisor: u32) -> u64;
    #[link_name = "__kabi_wrap_gsim_emulator_hard_irq_isr"]
    pub fn emulator_hard_irq_isr(irq: i32, ctxt: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_gsim_emulator_soft_irq_isr"]
    pub fn emulator_soft_irq_isr(irq: i32, ctxt: *mut core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_gsim_find_first_zero_bit"]
    pub fn find_first_zero_bit(addr: *const u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_gsim_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_gsim_gsihal_get_reg_n_ofst"]
    pub fn gsihal_get_reg_n_ofst(reg: u32, n: u32) -> u32;
    #[link_name = "__kabi_wrap_gsim_gsihal_read_reg"]
    pub fn gsihal_read_reg(reg: u32) -> u32;
    #[link_name = "__kabi_wrap_gsim_gsihal_read_reg_n"]
    pub fn gsihal_read_reg_n(reg: u32, n: u32) -> u32;
    #[link_name = "__kabi_wrap_gsim_gsihal_write_reg"]
    pub fn gsihal_write_reg(reg: u32, val: u32);
    #[link_name = "__kabi_wrap_gsim_gsihal_write_reg_n"]
    pub fn gsihal_write_reg_n(reg: u32, n: u32, val: u32);
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_gsim_kstrtos32"]
    pub fn kstrtos32(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_gsim_kstrtos32_from_user"]
    pub fn kstrtos32_from_user(s: *const u8, count: u64, base: u32, res: *mut i32) -> i32;
    pub fn kstrtos8_from_user(s: *const u8, count: u64, base: u32, res: *mut i8) -> i32;
    #[link_name = "__kabi_wrap_gsim_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_gsim_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_gsim_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_gsim_msi_get_virq"]
    pub fn msi_get_virq(dev: *mut device, index: u32) -> u32;
    pub fn sched_clock() -> u64;
    #[link_name = "__kabi_wrap_gsim_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_gsim_setup_emulator_cntrlr"]
    pub fn setup_emulator_cntrlr(intcntrlr_base: *mut core::ffi::c_void, intcntrlr_mem_size: u32) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn qcom_va_md_add_region(entry: *mut va_md_entry) -> i32;
    pub fn qcom_va_md_register(name: *const u8, nb: *mut notifier_block) -> i32;
    // --- subsystem: string (5 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (14 symbols) ---
    #[link_name = "__kabi_wrap_gsim___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_gsim_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_gsim_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_gsim_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_gsim_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_gsim_atomic_xchg"]
    pub fn atomic_xchg(v: *mut atomic_t, new: i32) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_gsim_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_gsim_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_gsim_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (2 symbols) ---
    pub fn jiffies_to_msecs(j: u64) -> u32;
    #[link_name = "__kabi_wrap_gsim_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_gsim_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_gsim_gsi_1();
    pub fn __kabi_asm_gsim_gsi_2();
    pub fn __kabi_asm_gsim_gsi_3();
    pub fn __kabi_asm_gsim_gsi_4();
    pub fn __kabi_asm_gsim_gsi_5();
    pub fn __kabi_asm_gsim_gsi_6();
    pub fn __kabi_asm_gsim_gsi_7();
    pub fn __kabi_asm_gsim_gsi_8();
    pub fn __kabi_asm_gsim_gsi_9();
    pub fn __kabi_asm_gsim_gsi_10();
    pub fn __kabi_asm_gsim_gsi_11();
    pub fn __kabi_asm_gsim_gsi_12();
    pub fn __kabi_asm_gsim_gsi_13();
    pub fn __kabi_asm_gsim_gsi_14();
    pub fn __kabi_asm_gsim_gsi_15();
    pub fn __kabi_asm_gsim_gsi_16();
    pub fn __kabi_asm_gsim_gsi_17();
    pub fn __kabi_asm_gsim_gsi_18();
    pub fn __kabi_asm_gsim_gsi_19();
    pub fn __kabi_asm_gsim_gsi_20();
    pub fn __kabi_asm_gsim_gsi_21();
    pub fn __kabi_asm_gsim_gsi_22();
    pub fn __kabi_asm_gsim_gsi_23();
    pub fn __kabi_asm_gsim_gsi_24();
    pub fn __kabi_asm_gsim_gsi_25();
    pub fn __kabi_asm_gsim_gsi_26();
    pub fn __kabi_asm_gsim_gsi_27();
    pub fn __kabi_asm_gsim_gsi_28();
    pub fn __kabi_asm_gsim_gsi_29();
    pub fn __kabi_asm_gsim_gsi_30();
    pub fn __kabi_asm_gsim_gsi_31();
    pub fn __kabi_asm_gsim_gsi_32();
    pub fn __kabi_asm_gsim_gsi_33();
    pub fn __kabi_asm_gsim_gsi_34();
    pub fn __kabi_asm_gsim_gsi_35();
    pub fn __kabi_asm_gsim_gsi_36();
    pub fn __kabi_asm_gsim_gsi_37();
    pub fn __kabi_asm_gsim_gsi_38();
    pub fn __kabi_asm_gsim_gsi_39();
    pub fn __kabi_asm_gsim_gsi_40();
    pub fn __kabi_asm_gsim_gsi_41();
    pub fn __kabi_asm_gsim_gsi_42();
    pub fn __kabi_asm_gsim_gsi_43();
    pub fn __kabi_asm_gsim_gsi_44();
    pub fn __kabi_asm_gsim_gsi_45();
    pub fn __kabi_asm_gsim_gsihal_46();
    pub fn __kabi_asm_gsim_gsihal_reg_47();
    pub fn __kabi_asm_gsim_gsihal_reg_48();
    pub fn __kabi_asm_gsim_gsihal_reg_49();
    pub fn __kabi_asm_gsim_gsihal_reg_50();
    pub fn __kabi_asm_gsim_gsihal_reg_51();
    pub fn __kabi_asm_gsim_gsihal_reg_52();
    pub fn __kabi_asm_gsim_gsihal_reg_53();
    pub fn __kabi_asm_gsim_gsihal_reg_54();
    pub fn __kabi_asm_gsim_gsihal_reg_55();
    pub fn __kabi_asm_gsim_gsihal_reg_56();
    pub fn __kabi_asm_gsim_gsihal_reg_57();
    pub fn __kabi_asm_gsim_gsihal_reg_58();
    pub fn __kabi_asm_gsim_gsihal_reg_59();
    pub fn __kabi_asm_gsim_gsihal_reg_60();
    pub fn __kabi_asm_gsim_gsihal_reg_61();
    pub fn __kabi_asm_gsim_gsihal_reg_62();
    pub fn __kabi_asm_gsim_gsihal_reg_63();
    pub fn __kabi_asm_gsim_gsihal_reg_64();
    pub fn __kabi_asm_gsim_gsihal_reg_65();
    pub fn __kabi_asm_gsim_gsihal_reg_66();
    pub fn __kabi_asm_gsim_gsihal_reg_67();
    pub fn __kabi_asm_gsim_gsihal_reg_68();
    pub fn __kabi_asm_gsim_gsihal_reg_69();
    pub fn __kabi_asm_gsim_gsihal_reg_70();
    pub fn __kabi_asm_gsim_gsihal_reg_71();
    pub fn __kabi_asm_gsim_gsihal_reg_72();
    pub fn __kabi_asm_gsim_gsihal_reg_73();
    pub fn __kabi_asm_gsim_gsihal_reg_74();
    pub fn __kabi_asm_gsim_gsihal_reg_75();
    pub fn __kabi_asm_gsim_gsihal_reg_76();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
