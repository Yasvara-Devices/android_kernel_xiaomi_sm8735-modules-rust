// ===========================================================================
// LAYER 1: Module Core Logic — msm_mmrm
// Source: qcom/opensource/mmrm-driver/driver/src/msm_mmrm.c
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
    pub static mut drv_data: *mut mmrm_driver_data = ((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data);
    pub static mut dev_attr_debug: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"debug\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(mmrm_sysfs_debug_get);
__init.store = Some(mmrm_sysfs_debug_set);
__init } };
    pub static mut dev_attr_enable_throttle_feature: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"enable_throttle_feature\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(mmrm_sysfs_enable_throttle_get);
__init.store = Some(mmrm_sysfs_enable_throttle_set);
__init } };
    pub static mut dev_attr_allow_multiple_register: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"allow_multiple_register\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(mmrm_sysfs_allow_multiple_get);
__init.store = Some(mmrm_sysfs_allow_multiple_set);
__init } };
    pub static mut dev_attr_dump_enabled_client_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"dump_enabled_client_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(dump_enabled_client_info_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_dump_clk_res_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"dump_clk_res_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(dump_clk_res_info_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut mmrm_fs_attrs: [*mut attribute; 6] = unsafe { { let mut __init: [*mut attribute; 6] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_debug).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_enable_throttle_feature).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_allow_multiple_register).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_dump_enabled_client_info).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_dump_clk_res_info).attr)) as *mut attribute);
__init[5] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut mmrm_fs_attrs_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (mmrm_fs_attrs))) as *mut *mut attribute);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_mmrm_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 109u8;
__init[0].compatible[10] = 109u8;
__init[0].compatible[11] = 114u8;
__init[0].compatible[12] = 109u8;
__init } };
    pub static mut msm_mmrm_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_mmrm_probe);
__init.remove = Some(msm_mmrm_remove);
__init.driver.name = ((b"msm-mmrm\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_mmrm_dt_match))) as *const of_device_id);
__init } };
}
pub use __globals::drv_data;
use __globals::dev_attr_debug;
use __globals::dev_attr_enable_throttle_feature;
use __globals::dev_attr_allow_multiple_register;
use __globals::dev_attr_dump_enabled_client_info;
use __globals::dev_attr_dump_clk_res_info;
use __globals::mmrm_fs_attrs;
use __globals::mmrm_fs_attrs_group;
use __globals::msm_mmrm_dt_match;
use __globals::msm_mmrm_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_mmrm__of__msm_mmrm_dt_match\n.set __mod_device_table__kmod_msm_mmrm__of__msm_mmrm_dt_match, msm_mmrm_dt_match\n.type __mod_device_table__kmod_msm_mmrm__of__msm_mmrm_dt_match, %object\n.size __mod_device_table__kmod_msm_mmrm__of__msm_mmrm_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, msm_mmrm_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_mmrm_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mmrm_client_check_scaling_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mmrm_client_check_scaling_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mmrm_client_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mmrm_client_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mmrm_client_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mmrm_client_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mmrm_client_set_value: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mmrm_client_set_value ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mmrm_client_set_value_in_range: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mmrm_client_set_value_in_range ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mmrm_client_get_value: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mmrm_client_get_value ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mmrm_client_get_clk_count: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mmrm_client_get_clk_count ; .previous");

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_client_check_scaling_supported(mut client_type: u32, mut client_domain: u32) -> bool {
    '__lbl_skip_mmrm: {
        '__lbl_err_exit: {
            if ((drv_data) == (((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm probe_init not done\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_check_scaling_supported\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
            if ((client_type) == ((0 as u32))) {
                {
                    if (!((*(drv_data)).is_clk_scaling_supported)) {
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm clk rsrc not supported\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_client_check_scaling_supported\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                        break '__lbl_skip_mmrm;
                    }
                }
            }
            return ((1 as i32)) != 0;
        } // label: err_exit
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error exit\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_check_scaling_supported\0".as_ptr()) as *const u8)) };
                }
            }
        }
    } // label: skip_mmrm
    return ((0 as i32)) != 0;
    false
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_client_register(mut client_desc: *mut mmrm_client_desc) -> *mut mmrm_client {
    let mut client: *mut mmrm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    '__lbl_err_exit: {
        '__lbl_skip_mmrm: {
            client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
            if (!(!(client_desc).is_null())) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: null input descriptor\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_register\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
            if ((drv_data) == (((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm probe_init not done\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_register\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
            if (((*(client_desc)).client_type) == ((0 as u32))) {
                {
                    if (!((*(drv_data)).is_clk_scaling_supported)) {
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm clk rsrc not supported\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_client_register\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                        break '__lbl_skip_mmrm;
                    }
                }
                client = mmrm_clk_client_register((*(drv_data)).clk_mgr, client_desc);
                if (!(!(client).is_null())) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to register client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_register\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    break '__lbl_err_exit;
                }
            } else {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unknown client_type %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_register\0".as_ptr()) as *const u8), (*(client_desc)).client_type) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
        } // label: skip_mmrm
        return client;
    } // label: err_exit
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error exit\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_register\0".as_ptr()) as *const u8)) };
            }
        }
    }
    return client;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client)
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_client_deregister(mut client: *mut mmrm_client) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_exit: {
        '__lbl_skip_mmrm: {
            rc = (0 as i32);
            if (!(!(client).is_null())) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid input client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_deregister\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_exit;
            }
            if ((drv_data) == (((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm probe_init not done\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_deregister\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
            if (((*(client)).client_type) == ((0 as u32))) {
                {
                    if (!((*(drv_data)).is_clk_scaling_supported)) {
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm clk rsrc not supported\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_client_deregister\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                        break '__lbl_skip_mmrm;
                    }
                }
                rc = mmrm_clk_client_deregister((*(drv_data)).clk_mgr, client);
                if ((rc) != ((0 as i32))) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to deregister client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_deregister\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    break '__lbl_err_exit;
                }
            } else {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unknown client_type %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_deregister\0".as_ptr()) as *const u8), (*(client)).client_type) };
                        }
                    }
                }
            }
        } // label: skip_mmrm
        return rc;
    } // label: err_exit
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_deregister\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_client_set_value(mut client: *mut mmrm_client, mut client_data: *mut mmrm_client_data, mut val: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_exit: {
        '__lbl_skip_mmrm: {
            rc = (0 as i32);
            if (((!(!(client).is_null()))) || ((!(!(client_data).is_null())))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid input client(%pK) client_data(%pK)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value\0".as_ptr()) as *const u8), client, client_data) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_exit;
            }
            if ((drv_data) == (((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm probe_init not done\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
            if (((*(client)).client_type) == ((0 as u32))) {
                {
                    if (!((*(drv_data)).is_clk_scaling_supported)) {
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm clk rsrc not supported\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_client_set_value\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                        break '__lbl_skip_mmrm;
                    }
                }
                rc = mmrm_clk_client_setval((*(drv_data)).clk_mgr, client, client_data, val);
                if ((rc) != ((0 as i32))) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to set value for client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    break '__lbl_err_exit;
                }
            } else {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unknown client_type %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value\0".as_ptr()) as *const u8), (*(client)).client_type) };
                        }
                    }
                }
            }
        } // label: skip_mmrm
        return rc;
    } // label: err_exit
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_client_set_value_in_range(mut client: *mut mmrm_client, mut client_data: *mut mmrm_client_data, mut val: *mut mmrm_client_res_value) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_exit: {
        '__lbl_skip_mmrm: {
            rc = (0 as i32);
            if (((((!(!(client).is_null()))) || ((!(!(client_data).is_null()))))) || ((!(!(val).is_null())))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid input client(%pK) client_data(%pK) val(%pK)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value_in_range\0".as_ptr()) as *const u8), client, client_data, val) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_exit;
            }
            if ((drv_data) == (((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm probe_init not done\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value_in_range\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
            if (((*(client)).client_type) == ((0 as u32))) {
                {
                    if (!((*(drv_data)).is_clk_scaling_supported)) {
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm clk rsrc not supported\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_client_set_value_in_range\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                        break '__lbl_skip_mmrm;
                    }
                }
                rc = mmrm_clk_client_setval_inrange((*(drv_data)).clk_mgr, client, client_data, val);
                if ((rc) != ((0 as i32))) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to set value for client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value_in_range\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    break '__lbl_err_exit;
                }
            } else {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unknown client_type %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value_in_range\0".as_ptr()) as *const u8), (*(client)).client_type) };
                        }
                    }
                }
            }
        } // label: skip_mmrm
        return rc;
    } // label: err_exit
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_set_value_in_range\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_client_get_value(mut client: *mut mmrm_client, mut val: *mut mmrm_client_res_value) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_exit: {
        '__lbl_skip_mmrm: {
            rc = (0 as i32);
            if (((!(!(client).is_null()))) || ((!(!(val).is_null())))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid input client(%pK) val(%pK)\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_get_value\0".as_ptr()) as *const u8), client, val) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_exit;
            }
            if ((drv_data) == (((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm probe_init not done\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_get_value\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
            if (((*(client)).client_type) == ((0 as u32))) {
                {
                    if (!((*(drv_data)).is_clk_scaling_supported)) {
                        {
                            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: mmrm clk rsrc not supported\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"mmrm_client_get_value\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                        break '__lbl_skip_mmrm;
                    }
                }
                rc = mmrm_clk_client_getval((*(drv_data)).clk_mgr, client, val);
                if ((rc) != ((0 as i32))) {
                    {
                        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to get value for client\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_get_value\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                    break '__lbl_err_exit;
                }
            } else {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unknown client_type %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_get_value\0".as_ptr()) as *const u8), (*(client)).client_type) };
                        }
                    }
                }
            }
        } // label: skip_mmrm
        return rc;
    } // label: err_exit
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_client_get_value\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_client_get_clk_count() -> i32 {
    let mut sinfo: *mut mmrm_sw_clk_mgr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_sw_clk_mgr_info);
    if ((drv_data) == (((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data))) {
        return (0 as i32);
    }
    sinfo = (((&raw mut ((*((*(drv_data)).clk_mgr)).data).sw_info)) as *mut mmrm_sw_clk_mgr_info);
    return (((*(sinfo)).tot_clk_clients) as i32);
}

// source line 295
unsafe extern "C" fn sysfs_get_param(mut buf: *const u8, mut param: *mut u32) -> i32 {
    let mut base: i32 = 0 as i32;
    if !(buf).is_null() {
        if (((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((120 as i32)))) || ((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((88 as i32))))) {
            base = (16 as i32);
        } else {
            base = (10 as i32);
        }
        if ((kstrtou32(buf, ((base) as u32), param)) != ((0 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 311
unsafe extern "C" fn mmrm_sysfs_debug_get(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = scnprintf(buf, (4096 as u64), ((b"0x%x\n\0".as_ptr()) as *const u8), msm_mmrm_debug);
    { {
}
_printk(((b"\x016%s: 0x%04X\n\0".as_ptr()) as *const u8), ((b"mmrm_sysfs_debug_get\0".as_ptr()) as *const u8), msm_mmrm_debug) };
    return ((ret) as i64);
}

// source line 322
unsafe extern "C" fn mmrm_sysfs_debug_set(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut reg_addr: u32 = 0 as u32;
    ret = sysfs_get_param(buf, (((&raw mut (reg_addr))) as *mut u32));
    if ((ret) == ((0 as i32))) {
        msm_mmrm_debug = ((reg_addr) as i32);
    }
    return ((count) as i64);
}

// source line 335
unsafe extern "C" fn mmrm_sysfs_enable_throttle_get(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = scnprintf(buf, (4096 as u64), ((b"0x%x\n\0".as_ptr()) as *const u8), ((msm_mmrm_enable_throttle_feature) as i32));
    { {
}
_printk(((b"\x016%s: 0x%04X\n\0".as_ptr()) as *const u8), ((b"mmrm_sysfs_enable_throttle_get\0".as_ptr()) as *const u8), ((msm_mmrm_enable_throttle_feature) as i32)) };
    return ((ret) as i64);
}

// source line 346
unsafe extern "C" fn mmrm_sysfs_enable_throttle_set(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut reg_addr: u32 = 0 as u32;
    let mut ret: i32 = sysfs_get_param(buf, (((&raw mut (reg_addr))) as *mut u32));
    if ((ret) == ((0 as i32))) {
        msm_mmrm_enable_throttle_feature = ((reg_addr) as u8);
    }
    return ((count) as i64);
}

// source line 359
unsafe extern "C" fn mmrm_sysfs_allow_multiple_get(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = scnprintf(buf, (4096 as u64), ((b"0x%x\n\0".as_ptr()) as *const u8), ((msm_mmrm_allow_multiple_register) as i32));
    { {
}
_printk(((b"\x016%s: 0x%04X\n\0".as_ptr()) as *const u8), ((b"mmrm_sysfs_allow_multiple_get\0".as_ptr()) as *const u8), ((msm_mmrm_allow_multiple_register) as i32)) };
    return ((ret) as i64);
}

// source line 370
unsafe extern "C" fn mmrm_sysfs_allow_multiple_set(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut reg_addr: u32 = 0 as u32;
    let mut ret: i32 = sysfs_get_param(buf, (((&raw mut (reg_addr))) as *mut u32));
    if ((ret) == ((0 as i32))) {
        msm_mmrm_allow_multiple_register = ((reg_addr) as u8);
    }
    return ((count) as i64);
}

// source line 384
unsafe extern "C" fn dump_enabled_client_info_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut rc: i32 = mmrm_clk_print_enabled_client_info((*(drv_data)).clk_mgr, buf, (((4096 as u64)) as i32));
    if ((rc) == ((0 as i32))) {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to dump client info\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"dump_enabled_client_info_show\0".as_ptr()) as *const u8)) };
            }
        }
    }
    return ((rc) as i64);
}

// source line 396
unsafe extern "C" fn dump_clk_res_info_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut cres: *mut mmrm_clk_platform_resources = (((&raw mut (*(drv_data)).clk_res)) as *mut mmrm_clk_platform_resources);
    let mut clk_set: *mut nom_clk_src_set = (((&raw mut (*(cres)).nom_clk_set)) as *mut nom_clk_src_set);
    let mut pclk: *mut nom_clk_src_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nom_clk_src_info);
    let mut left_spaces: i32 = (((4096 as u64)) as i32);
    len = scnprintf(buf, ((left_spaces) as u64), ((b"threshold: %d\n\0".as_ptr()) as *const u8), (*(cres)).peak_threshold);
    { let __old = left_spaces; let __nv = __old.wrapping_sub(len); left_spaces = __nv; __nv };
    { let __old = buf; let __nv = __old.wrapping_offset((len) as isize); buf = __nv; __nv };
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut nom_clk_src_info = (*(clk_set)).clk_src_tbl; pclk = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pclk; let __nv = (__old).wrapping_offset(1); pclk = __nv; __old } }; }
            if !(((((((i) as u32)) < ((*(clk_set)).count))) && (((left_spaces) > ((1 as i32)))))) { break '__kf_loop_1; }
            len = scnprintf(buf, ((left_spaces) as u64), ((b"%d\t%d\t% 8d\t%d\t%d\n\0".as_ptr()) as *const u8), (*(pclk)).domain, (*(pclk)).clk_src_id, (*(pclk)).nom_dyn_pwr, (*(pclk)).nom_leak_pwr, (*(pclk)).num_hw_block);
            { let __old = left_spaces; let __nv = __old.wrapping_sub(len); left_spaces = __nv; __nv };
            { let __old = buf; let __nv = __old.wrapping_offset((len) as isize); buf = __nv; __nv };
        }
    }
    return (((((4096 as u64)).wrapping_sub(((left_spaces) as u64)))) as i64);
}

// source line 453
unsafe extern "C" fn msm_mmrm_probe_init(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut clk_clients: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_no_mem: {
        '__lbl_err_get_drv_data: {
            '__lbl_err_read_pltfrm_rsc: {
                '__lbl_err_mmrm_init: {
                    '__lbl_skip_mmrm: {
                        rc = (0 as i32);
                        clk_clients = (0 as u32);
                        drv_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut mmrm_driver_data);
                        if (!(!(drv_data).is_null())) {
                            {
                                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unable to allocate memory for mmrm driver\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_no_mem;
                        }
                        clk_clients = ((mmrm_count_clk_clients_frm_dt(pdev)) as u32);
                        if (clk_clients) != 0 {
                            {
                                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: %d clk clients managed for admission control\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8), clk_clients) };
                                    }
                                }
                            }
                            (*(drv_data)).is_clk_scaling_supported = ((1 as i32)) != 0;
                        } else {
                            {
                                if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: no clk clients managed for admission control\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                            (*(drv_data)).is_clk_scaling_supported = ((0 as i32)) != 0;
                            break '__lbl_skip_mmrm;
                        }
                        (*(drv_data)).platform_data = mmrm_get_platform_data((((&raw mut (*(pdev)).dev)) as *mut device));
                        if (!(!((*(drv_data)).platform_data).is_null())) {
                            {
                                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unable to get platform data\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_err_get_drv_data;
                        }
                        (*(drv_data)).debugfs_root = msm_mmrm_debugfs_init();
                        if (!(!((*(drv_data)).debugfs_root).is_null())) {
                            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to create debugfs for mmrm\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((drv_data) as *mut core::ffi::c_void));
                        rc = mmrm_read_platform_resources(pdev, drv_data);
                        if (rc) != 0 {
                            {
                                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unable to read platform resources for mmrm\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                            break '__lbl_err_read_pltfrm_rsc;
                        }
                        rc = mmrm_init(drv_data);
                        if (rc) != 0 {
                            {
                                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to init mmrm\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                            break '__lbl_err_mmrm_init;
                        }
                        if (sysfs_create_group((((&raw mut ((*(pdev)).dev).kobj)) as *mut kobject), (((((&raw mut (mmrm_fs_attrs_group))) as *mut attribute_group)) as *const attribute_group))) != 0 {
                            {
                                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to create sysfs\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                    } // label: skip_mmrm
                    return rc;
                } // label: err_mmrm_init
                msm_mmrm_debugfs_deinit((*(drv_data)).debugfs_root);
            } // label: err_read_pltfrm_rsc
            mmrm_free_platform_resources(drv_data);
        } // label: err_get_drv_data
        {
            kfree(((drv_data) as *const core::ffi::c_void));
            drv_data = ((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data);
        }
    } // label: err_no_mem
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe_init\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 526
unsafe extern "C" fn msm_mmrm_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_exit: {
        rc = ((22 as i32)).wrapping_neg();
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"msm_mmrm_probe\0".as_ptr()) as *const u8)) };
                }
            }
        }
        {
            if (!(!(pdev).is_null())) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: null platform dev\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_exit;
            }
        }
        if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-mmrm\0".as_ptr()) as *const u8))) != 0 {
            return msm_mmrm_probe_init(pdev);
        }
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: no compatible device node\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return rc;
    } // label: err_exit
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_probe\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 545
unsafe extern "C" fn msm_mmrm_remove(mut pdev: *mut platform_device) {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_exit: {
        rc = (0 as i32);
        {
            if (!(!(pdev).is_null())) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: null platform dev\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_remove\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_exit;
            }
        }
        drv_data = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut mmrm_driver_data);
        if (!(!(drv_data).is_null())) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: null driver data\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_remove\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            return;
        }
        if (*(drv_data)).is_clk_scaling_supported {
            sysfs_remove_group((((&raw mut ((*(pdev)).dev).kobj)) as *mut kobject), (((((&raw mut (mmrm_fs_attrs_group))) as *mut attribute_group)) as *const attribute_group));
            msm_mmrm_debugfs_deinit((*(drv_data)).debugfs_root);
            mmrm_deinit(drv_data);
            mmrm_free_platform_resources(drv_data);
        }
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        {
            kfree(((drv_data) as *const core::ffi::c_void));
            drv_data = ((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mmrm_driver_data);
        }
        return;
    } // label: err_exit
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_remove\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
}

// source line 589
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_mmrm_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_platform_drv_reg: {
        rc = (0 as i32);
        rc = __platform_driver_register((((&raw mut (msm_mmrm_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_mmrm\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: failed to register platform driver\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_init\0".as_ptr()) as *const u8)) };
                    }
                }
            }
            break '__lbl_err_platform_drv_reg;
        }
        {
            if (((msm_mmrm_debug) & ((2 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: success\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32)), ((b"msm_mmrm_init\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return rc;
    } // label: err_platform_drv_reg
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_init\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 608
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_mmrm_exit() {
    platform_driver_unregister((((&raw mut (msm_mmrm_driver))) as *mut platform_driver));
}

