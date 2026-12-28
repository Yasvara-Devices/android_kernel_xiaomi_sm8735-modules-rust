// ===========================================================================
// LAYER 1: Module Core Logic — debug
// Source: qcom/opensource/wlan/platform/cnss2/debug.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut cnss_kernel_log_level: u32 = (((6 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut cnss_ipc_log_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    #[unsafe(no_mangle)]
    pub static mut cnss_ipc_log_long_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    #[unsafe(no_mangle)]
    pub static mut cnss_ipc_log_level: u32 = (((7 as i32)) as u32);
    pub static cnss_pin_connect_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.release = Some(single_release);
__init.open = Some(cnss_pin_connect_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
    pub static cnss_stats_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.release = Some(single_release);
__init.open = Some(cnss_stats_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
}
pub use __globals::cnss_kernel_log_level;
pub use __globals::cnss_ipc_log_context;
pub use __globals::cnss_ipc_log_long_context;
pub use __globals::cnss_ipc_log_level;
use __globals::cnss_pin_connect_fops;
use __globals::cnss_stats_fops;

// source line 45
unsafe extern "C" fn cnss_pin_connect_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cnss_priv: *mut cnss_plat_data = (((*(s)).private) as *mut cnss_plat_data);
    seq_puts(s, ((b"Pin connect results\n\0".as_ptr()) as *const u8));
    seq_printf(s, ((b"FW power pin result: %04x\n\0".as_ptr()) as *const u8), ((*(cnss_priv)).pin_result).fw_pwr_pin_result);
    seq_printf(s, ((b"FW PHY IO pin result: %04x\n\0".as_ptr()) as *const u8), ((*(cnss_priv)).pin_result).fw_phy_io_pin_result);
    seq_printf(s, ((b"FW RF pin result: %04x\n\0".as_ptr()) as *const u8), ((*(cnss_priv)).pin_result).fw_rf_pin_result);
    seq_printf(s, ((b"Host pin result: %04x\n\0".as_ptr()) as *const u8), ((*(cnss_priv)).pin_result).host_pin_result);
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 63
unsafe extern "C" fn cnss_pin_connect_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(cnss_pin_connect_show), (*(inode)).i_private);
}

// source line 76
unsafe extern "C" fn cnss_get_serial_id(mut plat_priv: *mut cnss_plat_data) -> u64 {
    let mut msb: u32 = ((*(plat_priv)).serial_id).serial_id_msb;
    let mut lsb: u32 = ((*(plat_priv)).serial_id).serial_id_lsb;
    { let __old = msb; let __nv = (__old & ((((65535 as i32)) as u32))); msb = __nv; __nv };
    return ((((((msb) as u64)) << (((32 as i32)) as u32))) | (((lsb) as u64)));
}

// source line 85
unsafe extern "C" fn cnss_stats_show_state(mut s: *mut seq_file, mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut skip: i32 = (0 as i32);
    let mut state: u64 = 0 as u64;
    seq_printf(s, ((b"\nSerial Number: 0x%llx\0".as_ptr()) as *const u8), cnss_get_serial_id(plat_priv));
    seq_printf(s, ((b"\nState: 0x%lx(\0".as_ptr()) as *const u8), (*(plat_priv)).driver_state);
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u64 = (*(plat_priv)).driver_state; state = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = state; let __nv = (__old >> (((1 as i32)) as u32)); state = __nv; __nv }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
            if !(((state) != ((0 as u64)))) { break '__kf_loop_1; }
            if (!((((state) & ((((1 as i32)) as u64)))) != 0)) {
                continue '__kf_loop_1;
            }
            if ({ let __old = skip; let __nv = (__old).wrapping_add(1); skip = __nv; __old }) != 0 {
                seq_puts(s, ((b" | \0".as_ptr()) as *const u8));
            }
            match ((i) as i128) {
                0 => '__kf_sw_2: {
                    seq_puts(s, ((b"QMI_WLFW_CONNECTED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                1 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW_MEM_READY\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                2 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW_READY\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                3 => '__kf_sw_2: {
                    seq_puts(s, ((b"IN_COLD_BOOT_CAL\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                4 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER_LOADING\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                5 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER_UNLOADING\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                6 => '__kf_sw_2: {
                    seq_puts(s, ((b"IDLE_RESTART\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                7 => '__kf_sw_2: {
                    seq_puts(s, ((b"IDLE_SHUTDOWN\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                8 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER_PROBED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                9 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER_RECOVERY\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                10 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW_BOOT_RECOVERY\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                11 => '__kf_sw_2: {
                    seq_puts(s, ((b"DEV_ERR\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                12 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER_DEBUG\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                13 => '__kf_sw_2: {
                    seq_puts(s, ((b"COEX_CONNECTED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                14 => '__kf_sw_2: {
                    seq_puts(s, ((b"IMS_CONNECTED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                15 => '__kf_sw_2: {
                    seq_puts(s, ((b"IN_SUSPEND_RESUME\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                16 => '__kf_sw_2: {
                    seq_puts(s, ((b"IN_REBOOT\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                17 => '__kf_sw_2: {
                    seq_puts(s, ((b"COLD_BOOT_CAL_DONE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                18 => '__kf_sw_2: {
                    seq_puts(s, ((b"IN_PANIC\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                19 => '__kf_sw_2: {
                    seq_puts(s, ((b"DEL_SERVER_IN_PROGRESS\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                20 => '__kf_sw_2: {
                    seq_puts(s, ((b"DMS_CONNECTED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                27 => '__kf_sw_2: {
                    seq_puts(s, ((b"DMS_DEL_SERVER\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                21 => '__kf_sw_2: {
                    seq_puts(s, ((b"DAEMON_CONNECTED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                22 => '__kf_sw_2: {
                    seq_puts(s, ((b"PCI PROBE DONE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                23 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER REGISTERED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                24 => '__kf_sw_2: {
                    seq_puts(s, ((b"WLAN HW DISABLED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                25 => '__kf_sw_2: {
                    seq_puts(s, ((b"FS READY\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                26 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER REGISTERED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                28 => '__kf_sw_2: {
                    seq_puts(s, ((b"POWER OFF\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                29 => '__kf_sw_2: {
                    seq_puts(s, ((b"SHUTDOWN DEVICE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                30 => '__kf_sw_2: {
                    seq_puts(s, ((b"POWERING ON\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                31 => '__kf_sw_2: {
                    seq_puts(s, ((b"DOWNLOAD SEC_IN_BOOTUP\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                32 => '__kf_sw_2: {
                    seq_puts(s, ((b"RADIO OFF\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                _ => {}
            }
            seq_printf(s, ((b"UNKNOWN-%d\0".as_ptr()) as *const u8), i);
        }
    }
    seq_puts(s, ((b")\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 212
unsafe extern "C" fn cnss_stats_show_gpio_state(mut s: *mut seq_file, mut plat_priv: *mut cnss_plat_data) -> i32 {
    seq_printf(s, ((b"\nHost SOL: %d\0".as_ptr()) as *const u8), cnss_get_host_sol_value(plat_priv));
    seq_printf(s, ((b"\nDev SOL: %d\0".as_ptr()) as *const u8), cnss_get_dev_sol_value(plat_priv));
    seq_printf(s, ((b"\nDirect CX Host SOL: %d\0".as_ptr()) as *const u8), cnss_get_direct_cx_host_sol_value(plat_priv));
    return (0 as i32);
}

// source line 223
unsafe extern "C" fn cnss_stats_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (((*(s)).private) as *mut cnss_plat_data);
    cnss_stats_show_state(s, plat_priv);
    cnss_stats_show_gpio_state(s, plat_priv);
    return (0 as i32);
}

// source line 233
unsafe extern "C" fn cnss_stats_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(cnss_stats_show), (*(inode)).i_private);
}

// source line 1177
unsafe extern "C" fn cnss_create_debug_only_node(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 1183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_debugfs_create(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut root_dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut name: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    '__lbl_out: {
        ret = (0 as i32);
        if cnss_is_dual_wlan_enabled() {
            snprintf((((&raw mut (name))) as *mut u8), (((15 as i32)) as u64), ((b"cnss_%d\0".as_ptr()) as *const u8), (*(plat_priv)).plat_idx);
        } else {
            snprintf((((&raw mut (name))) as *mut u8), (((15 as i32)) as u64), ((b"cnss\0".as_ptr()) as *const u8));
        }
        root_dentry = debugfs_create_dir((((((&raw mut (name))) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((root_dentry) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((root_dentry) as *const core::ffi::c_void))) as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_debugfs_create\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to create debugfs %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        (*(plat_priv)).root_dentry = root_dentry;
        debugfs_create_file_full(((b"pin_connect_result\0".as_ptr()) as *const u8), (((420 as i32)) as u16), root_dentry, ((plat_priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cnss_pin_connect_fops))) as *const file_operations));
        debugfs_create_file_full(((b"stats\0".as_ptr()) as *const u8), (((420 as i32)) as u16), root_dentry, ((plat_priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cnss_stats_fops))) as *const file_operations));
        cnss_create_debug_only_node(plat_priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 1215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_debugfs_destroy(mut plat_priv: *mut cnss_plat_data) {
    debugfs_remove((*(plat_priv)).root_dentry);
}

// source line 1232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_debug_ipc_log_print(mut log_ctx: *mut core::ffi::c_void, mut process: *mut u8, mut r#fn: *const u8, mut kern_log_level: u32, mut ipc_log_level: u32, mut fmt: *mut u8, mut __kforge_va: ...) {
    let mut vaf: va_format = core::mem::zeroed::<va_format>();
    let mut va_args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (va_args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    (vaf).fmt = ((fmt) as *const u8);
    (vaf).va = (((&raw mut (va_args))) as *mut __va_list);
    if ((kern_log_level) <= (cnss_kernel_log_level)) {
        match ((kern_log_level) as i128) {
            0 => '__kf_sw_1: {
                { {
}
_printk(((b"\x010cnss: %pV\0".as_ptr()) as *const u8), (((&raw mut (vaf))) as *mut va_format)) };
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                { {
}
_printk(((b"\x011cnss: %pV\0".as_ptr()) as *const u8), (((&raw mut (vaf))) as *mut va_format)) };
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                { {
}
_printk(((b"\x012cnss: %pV\0".as_ptr()) as *const u8), (((&raw mut (vaf))) as *mut va_format)) };
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                { {
}
_printk(((b"\x013cnss: %pV\0".as_ptr()) as *const u8), (((&raw mut (vaf))) as *mut va_format)) };
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                { {
}
_printk(((b"\x014cnss: %pV\0".as_ptr()) as *const u8), (((&raw mut (vaf))) as *mut va_format)) };
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                { {
}
_printk(((b"\x015cnss: %pV\0".as_ptr()) as *const u8), (((&raw mut (vaf))) as *mut va_format)) };
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                { {
}
_printk(((b"\x016cnss: %pV\0".as_ptr()) as *const u8), (((&raw mut (vaf))) as *mut va_format)) };
                break '__kf_sw_1;
            },
            7 | 8 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
    if ((ipc_log_level) <= (cnss_ipc_log_level)) {
        ipc_log_string(log_ctx, ((b"[%s] %s: %pV\0".as_ptr()) as *const u8), process, r#fn, (((&raw mut (vaf))) as *mut va_format));
    }
    ();
}

// source line 1281
unsafe extern "C" fn cnss_ipc_logging_init() -> i32 {
    cnss_ipc_log_context = ipc_log_context_create((50 as i32), ((b"cnss\0".as_ptr()) as *const u8), (0 as u32));
    if (!(!(cnss_ipc_log_context).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipc_logging_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to create IPC log context\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_ipc_log_long_context = ipc_log_context_create((50 as i32), ((b"cnss-long\0".as_ptr()) as *const u8), (0 as u32));
    if (!(!(cnss_ipc_log_long_context).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ipc_logging_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to create IPC long log context\n\0".as_ptr()) as *mut u8));
        ipc_log_context_destroy(cnss_ipc_log_context);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1301
unsafe extern "C" fn cnss_ipc_logging_deinit() {
    if !(cnss_ipc_log_long_context).is_null() {
        ipc_log_context_destroy(cnss_ipc_log_long_context);
        cnss_ipc_log_long_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !(cnss_ipc_log_context).is_null() {
        ipc_log_context_destroy(cnss_ipc_log_context);
        cnss_ipc_log_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 1363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_debug_init() -> i32 {
    return cnss_ipc_logging_init();
}

// source line 1368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_debug_deinit() {
    cnss_ipc_logging_deinit();
}

