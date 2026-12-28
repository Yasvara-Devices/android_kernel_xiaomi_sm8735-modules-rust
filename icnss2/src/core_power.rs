// ===========================================================================
// LAYER 1: Module Core Logic — power
// Source: qcom/opensource/wlan/platform/icnss2/power.c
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
    pub static mut icnss_wcn6750_vreg_list: [icnss_vreg_cfg; 5] = unsafe { { let mut __init: [icnss_vreg_cfg; 5] = core::mem::zeroed();
__init[0].name = ((b"vdd-cx-mx\0".as_ptr()) as *const u8);
__init[0].min_uv = (((824000 as i32)) as u32);
__init[0].max_uv = (((952000 as i32)) as u32);
__init[0].load_ua = (0 as u32);
__init[0].delay_us = (0 as u32);
__init[0].need_unvote = (0 as u32);
__init[0].required = ((0 as i32)) != 0;
__init[0].is_supported = ((1 as i32)) != 0;
__init[1].name = ((b"vdd-1.8-xo\0".as_ptr()) as *const u8);
__init[1].min_uv = (((1872000 as i32)) as u32);
__init[1].max_uv = (((1872000 as i32)) as u32);
__init[1].load_ua = (0 as u32);
__init[1].delay_us = (0 as u32);
__init[1].need_unvote = (0 as u32);
__init[1].required = ((0 as i32)) != 0;
__init[1].is_supported = ((1 as i32)) != 0;
__init[2].name = ((b"vdd-1.3-rfa\0".as_ptr()) as *const u8);
__init[2].min_uv = (((1256000 as i32)) as u32);
__init[2].max_uv = (((1352000 as i32)) as u32);
__init[2].load_ua = (0 as u32);
__init[2].delay_us = (0 as u32);
__init[2].need_unvote = (0 as u32);
__init[2].required = ((0 as i32)) != 0;
__init[2].is_supported = ((1 as i32)) != 0;
__init[3].name = ((b"vdd-ipa-2p2\0".as_ptr()) as *const u8);
__init[3].min_uv = (((2200000 as i32)) as u32);
__init[3].max_uv = (((2200000 as i32)) as u32);
__init[3].load_ua = (0 as u32);
__init[3].delay_us = (0 as u32);
__init[3].need_unvote = (0 as u32);
__init[3].required = ((0 as i32)) != 0;
__init[3].is_supported = ((1 as i32)) != 0;
__init[4].name = ((b"vdd-1.8-io\0".as_ptr()) as *const u8);
__init[4].min_uv = (((1800000 as i32)) as u32);
__init[4].max_uv = (((1800000 as i32)) as u32);
__init[4].load_ua = (0 as u32);
__init[4].delay_us = (0 as u32);
__init[4].need_unvote = (0 as u32);
__init[4].required = ((0 as i32)) != 0;
__init[4].is_supported = ((1 as i32)) != 0;
__init } };
    pub static mut icnss_wcn7750_vreg_list: [icnss_vreg_cfg; 7] = unsafe { { let mut __init: [icnss_vreg_cfg; 7] = core::mem::zeroed();
__init[0].name = ((b"vdd-cx-mx\0".as_ptr()) as *const u8);
__init[0].min_uv = (((824000 as i32)) as u32);
__init[0].max_uv = (((952000 as i32)) as u32);
__init[0].load_ua = (0 as u32);
__init[0].delay_us = (0 as u32);
__init[0].need_unvote = (0 as u32);
__init[0].required = ((0 as i32)) != 0;
__init[0].is_supported = ((1 as i32)) != 0;
__init[1].name = ((b"vdd-1.8-xo\0".as_ptr()) as *const u8);
__init[1].min_uv = (((1872000 as i32)) as u32);
__init[1].max_uv = (((1872000 as i32)) as u32);
__init[1].load_ua = (0 as u32);
__init[1].delay_us = (0 as u32);
__init[1].need_unvote = (0 as u32);
__init[1].required = ((0 as i32)) != 0;
__init[1].is_supported = ((1 as i32)) != 0;
__init[2].name = ((b"vdd-1.3-rfa\0".as_ptr()) as *const u8);
__init[2].min_uv = (((1256000 as i32)) as u32);
__init[2].max_uv = (((1352000 as i32)) as u32);
__init[2].load_ua = (0 as u32);
__init[2].delay_us = (0 as u32);
__init[2].need_unvote = (0 as u32);
__init[2].required = ((0 as i32)) != 0;
__init[2].is_supported = ((1 as i32)) != 0;
__init[3].name = ((b"vdd-1.8-io\0".as_ptr()) as *const u8);
__init[3].min_uv = (((1800000 as i32)) as u32);
__init[3].max_uv = (((1800000 as i32)) as u32);
__init[3].load_ua = (0 as u32);
__init[3].delay_us = (0 as u32);
__init[3].need_unvote = (0 as u32);
__init[3].required = ((0 as i32)) != 0;
__init[3].is_supported = ((1 as i32)) != 0;
__init[4].name = ((b"vdd-1.2-io\0".as_ptr()) as *const u8);
__init[4].min_uv = (((1200000 as i32)) as u32);
__init[4].max_uv = (((1200000 as i32)) as u32);
__init[4].load_ua = (0 as u32);
__init[4].delay_us = (0 as u32);
__init[4].need_unvote = (0 as u32);
__init[4].required = ((0 as i32)) != 0;
__init[4].is_supported = ((1 as i32)) != 0;
__init[5].name = ((b"vdd-2p2\0".as_ptr()) as *const u8);
__init[5].min_uv = (((2200000 as i32)) as u32);
__init[5].max_uv = (((2200000 as i32)) as u32);
__init[5].load_ua = (0 as u32);
__init[5].delay_us = (0 as u32);
__init[5].need_unvote = (0 as u32);
__init[5].required = ((0 as i32)) != 0;
__init[5].is_supported = ((1 as i32)) != 0;
__init[6].name = ((b"vdd-2p2-ext\0".as_ptr()) as *const u8);
__init[6].min_uv = (((2200000 as i32)) as u32);
__init[6].max_uv = (((2200000 as i32)) as u32);
__init[6].load_ua = (0 as u32);
__init[6].delay_us = (0 as u32);
__init[6].need_unvote = (0 as u32);
__init[6].required = ((0 as i32)) != 0;
__init[6].is_supported = ((0 as i32)) != 0;
__init } };
    pub static mut icnss_wcn8750_vreg_list: [icnss_vreg_cfg; 5] = unsafe { { let mut __init: [icnss_vreg_cfg; 5] = core::mem::zeroed();
__init[0].name = ((b"vdd-cx-mx\0".as_ptr()) as *const u8);
__init[0].min_uv = (((824000 as i32)) as u32);
__init[0].max_uv = (((952000 as i32)) as u32);
__init[0].load_ua = (0 as u32);
__init[0].delay_us = (0 as u32);
__init[0].need_unvote = (0 as u32);
__init[0].required = ((0 as i32)) != 0;
__init[0].is_supported = ((1 as i32)) != 0;
__init[1].name = ((b"vdd-1.8-xo\0".as_ptr()) as *const u8);
__init[1].min_uv = (((1872000 as i32)) as u32);
__init[1].max_uv = (((1872000 as i32)) as u32);
__init[1].load_ua = (0 as u32);
__init[1].delay_us = (0 as u32);
__init[1].need_unvote = (0 as u32);
__init[1].required = ((0 as i32)) != 0;
__init[1].is_supported = ((1 as i32)) != 0;
__init[2].name = ((b"vdd-1.3-rfa\0".as_ptr()) as *const u8);
__init[2].min_uv = (((1256000 as i32)) as u32);
__init[2].max_uv = (((1352000 as i32)) as u32);
__init[2].load_ua = (0 as u32);
__init[2].delay_us = (0 as u32);
__init[2].need_unvote = (0 as u32);
__init[2].required = ((0 as i32)) != 0;
__init[2].is_supported = ((1 as i32)) != 0;
__init[3].name = ((b"vdd-1.8-io\0".as_ptr()) as *const u8);
__init[3].min_uv = (((1800000 as i32)) as u32);
__init[3].max_uv = (((1800000 as i32)) as u32);
__init[3].load_ua = (0 as u32);
__init[3].delay_us = (0 as u32);
__init[3].need_unvote = (0 as u32);
__init[3].required = ((0 as i32)) != 0;
__init[3].is_supported = ((1 as i32)) != 0;
__init[4].name = ((b"vdd-1.2-io\0".as_ptr()) as *const u8);
__init[4].min_uv = (((1200000 as i32)) as u32);
__init[4].max_uv = (((1200000 as i32)) as u32);
__init[4].load_ua = (0 as u32);
__init[4].delay_us = (0 as u32);
__init[4].need_unvote = (0 as u32);
__init[4].required = ((0 as i32)) != 0;
__init[4].is_supported = ((1 as i32)) != 0;
__init } };
    pub static mut icnss_adrestea_vreg_list: [icnss_vreg_cfg; 5] = unsafe { { let mut __init: [icnss_vreg_cfg; 5] = core::mem::zeroed();
__init[0].name = ((b"vdd-cx-mx\0".as_ptr()) as *const u8);
__init[0].min_uv = (((752000 as i32)) as u32);
__init[0].max_uv = (((752000 as i32)) as u32);
__init[0].load_ua = (0 as u32);
__init[0].delay_us = (0 as u32);
__init[0].need_unvote = (0 as u32);
__init[0].required = ((0 as i32)) != 0;
__init[0].is_supported = ((1 as i32)) != 0;
__init[1].name = ((b"vdd-1.8-xo\0".as_ptr()) as *const u8);
__init[1].min_uv = (((1800000 as i32)) as u32);
__init[1].max_uv = (((1800000 as i32)) as u32);
__init[1].load_ua = (0 as u32);
__init[1].delay_us = (0 as u32);
__init[1].need_unvote = (0 as u32);
__init[1].required = ((0 as i32)) != 0;
__init[1].is_supported = ((1 as i32)) != 0;
__init[2].name = ((b"vdd-1.3-rfa\0".as_ptr()) as *const u8);
__init[2].min_uv = (((1304000 as i32)) as u32);
__init[2].max_uv = (((1304000 as i32)) as u32);
__init[2].load_ua = (0 as u32);
__init[2].delay_us = (0 as u32);
__init[2].need_unvote = (0 as u32);
__init[2].required = ((0 as i32)) != 0;
__init[2].is_supported = ((1 as i32)) != 0;
__init[3].name = ((b"vdd-3.3-ch1\0".as_ptr()) as *const u8);
__init[3].min_uv = (((3312000 as i32)) as u32);
__init[3].max_uv = (((3312000 as i32)) as u32);
__init[3].load_ua = (0 as u32);
__init[3].delay_us = (0 as u32);
__init[3].need_unvote = (0 as u32);
__init[3].required = ((0 as i32)) != 0;
__init[3].is_supported = ((0 as i32)) != 0;
__init[4].name = ((b"vdd-3.3-ch0\0".as_ptr()) as *const u8);
__init[4].min_uv = (((3312000 as i32)) as u32);
__init[4].max_uv = (((3312000 as i32)) as u32);
__init[4].load_ua = (0 as u32);
__init[4].delay_us = (0 as u32);
__init[4].need_unvote = (0 as u32);
__init[4].required = ((0 as i32)) != 0;
__init[4].is_supported = ((1 as i32)) != 0;
__init } };
    pub static mut icnss_battery_level: [icnss_battery_level; 5] = unsafe { { let mut __init: [icnss_battery_level; 5] = core::mem::zeroed();
__init[0].lower_battery_threshold = (70 as i32);
__init[0].ldo_voltage = (3300000 as i32);
__init[1].lower_battery_threshold = (60 as i32);
__init[1].ldo_voltage = (3200000 as i32);
__init[2].lower_battery_threshold = (50 as i32);
__init[2].ldo_voltage = (3100000 as i32);
__init[3].lower_battery_threshold = (25 as i32);
__init[3].ldo_voltage = (3000000 as i32);
__init[4].lower_battery_threshold = (0 as i32);
__init[4].ldo_voltage = (2850000 as i32);
__init } };
    pub static mut icnss_wcn6450_vreg_list: [icnss_vreg_cfg; 7] = unsafe { { let mut __init: [icnss_vreg_cfg; 7] = core::mem::zeroed();
__init[0].name = ((b"vdd-aon\0".as_ptr()) as *const u8);
__init[0].min_uv = (((920000 as i32)) as u32);
__init[0].max_uv = (((1040000 as i32)) as u32);
__init[0].load_ua = (0 as u32);
__init[0].delay_us = (0 as u32);
__init[0].need_unvote = (0 as u32);
__init[0].required = ((0 as i32)) != 0;
__init[0].is_supported = ((1 as i32)) != 0;
__init[1].name = ((b"vdd-1.8-rfa\0".as_ptr()) as *const u8);
__init[1].min_uv = (((1856000 as i32)) as u32);
__init[1].max_uv = (((1908000 as i32)) as u32);
__init[1].load_ua = (0 as u32);
__init[1].delay_us = (0 as u32);
__init[1].need_unvote = (0 as u32);
__init[1].required = ((0 as i32)) != 0;
__init[1].is_supported = ((1 as i32)) != 0;
__init[2].name = ((b"vdd-1.2-rfa\0".as_ptr()) as *const u8);
__init[2].min_uv = (((1256000 as i32)) as u32);
__init[2].max_uv = (((1408000 as i32)) as u32);
__init[2].load_ua = (0 as u32);
__init[2].delay_us = (0 as u32);
__init[2].need_unvote = (0 as u32);
__init[2].required = ((0 as i32)) != 0;
__init[2].is_supported = ((1 as i32)) != 0;
__init[3].name = ((b"vdd-cx\0".as_ptr()) as *const u8);
__init[3].min_uv = (((620000 as i32)) as u32);
__init[3].max_uv = (((2200000 as i32)) as u32);
__init[3].load_ua = (0 as u32);
__init[3].delay_us = (0 as u32);
__init[3].need_unvote = (0 as u32);
__init[3].required = ((0 as i32)) != 0;
__init[3].is_supported = ((1 as i32)) != 0;
__init[4].name = ((b"vdd-1.8-io\0".as_ptr()) as *const u8);
__init[4].min_uv = (((1800000 as i32)) as u32);
__init[4].max_uv = (((1800000 as i32)) as u32);
__init[4].load_ua = (0 as u32);
__init[4].delay_us = (0 as u32);
__init[4].need_unvote = (0 as u32);
__init[4].required = ((0 as i32)) != 0;
__init[4].is_supported = ((1 as i32)) != 0;
__init[5].name = ((b"vdd-3p3-2g\0".as_ptr()) as *const u8);
__init[5].min_uv = (((3300000 as i32)) as u32);
__init[5].max_uv = (((3300000 as i32)) as u32);
__init[5].load_ua = (0 as u32);
__init[5].delay_us = (0 as u32);
__init[5].need_unvote = (0 as u32);
__init[5].required = ((0 as i32)) != 0;
__init[5].is_supported = ((1 as i32)) != 0;
__init[6].name = ((b"vdd-3p3-5g\0".as_ptr()) as *const u8);
__init[6].min_uv = (((3300000 as i32)) as u32);
__init[6].max_uv = (((3300000 as i32)) as u32);
__init[6].load_ua = (0 as u32);
__init[6].delay_us = (0 as u32);
__init[6].need_unvote = (0 as u32);
__init[6].required = ((0 as i32)) != 0;
__init[6].is_supported = ((1 as i32)) != 0;
__init } };
    pub static mut icnss_clk_list: [icnss_clk_cfg; 1] = unsafe { { let mut __init: [icnss_clk_cfg; 1] = core::mem::zeroed();
__init[0].name = ((b"rf_clk\0".as_ptr()) as *const u8);
__init[0].freq = (0 as u32);
__init[0].required = (0 as u32);
__init } };
    pub static mut icnss_adrestea_clk_list: [icnss_clk_cfg; 1] = unsafe { { let mut __init: [icnss_clk_cfg; 1] = core::mem::zeroed();
__init[0].name = ((b"cxo_ref_clk_pin\0".as_ptr()) as *const u8);
__init[0].freq = (0 as u32);
__init[0].required = (0 as u32);
__init } };
}
use __globals::icnss_wcn6750_vreg_list;
use __globals::icnss_wcn7750_vreg_list;
use __globals::icnss_wcn8750_vreg_list;
use __globals::icnss_adrestea_vreg_list;
use __globals::icnss_battery_level;
use __globals::icnss_wcn6450_vreg_list;
use __globals::icnss_clk_list;
use __globals::icnss_adrestea_clk_list;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_power_on: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_power_on ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_icnss_power_off: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad icnss_power_off ; .previous");

// source line 133
unsafe extern "C" fn icnss_get_vreg_single(mut r#priv: *mut icnss_priv, mut vreg: *mut icnss_vreg_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut reg: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    let mut prop: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut prop_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_done: {
            ret = (0 as i32);
            dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
            reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            prop = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
            prop_name = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            len = (0 as i32);
            dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
            reg = devm_regulator_get_optional(dev, ((*(vreg)).cfg).name);
            if __kforge_is_err(((reg) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((reg) as *const core::ffi::c_void))) as i32);
                if ((ret) == (((19 as i32)).wrapping_neg())) {
                    return ret;
                } else {
                    if ((ret) == (((517 as i32)).wrapping_neg())) {
                        {
                            { {
}
_printk(((b"%sEPROBE_DEFER for regulator: %s\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sEPROBE_DEFER for regulator: %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
                        }
                        break '__lbl_out;
                    } else {
                        if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
                            if ((*(vreg)).cfg).required {
                                {
                                    { {
}
_printk(((b"%sRegulator %s doesn't exist: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sRegulator %s doesn't exist: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
                                }
                                break '__lbl_out;
                            } else {
                                {
                                    (0 as i32);
                                    ipc_log_string(icnss_ipc_log_context, ((b"Optional regulator %s doesn't exist: %d\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name, ret);
                                }
                                break '__lbl_done;
                            }
                        } else {
                            {
                                { {
}
_printk(((b"%sFailed to get regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to get regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
                            }
                            break '__lbl_out;
                        }
                    }
                }
            }
            (*(vreg)).reg = reg;
            snprintf((((&raw mut (prop_name))) as *mut u8), (((32 as i32)) as u64), ((b"qcom,%s-config\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
            prop = ((of_get_property((((*(dev)).of_node) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"Got regulator config, prop: %s, len: %d\n\0".as_ptr()) as *const u8), (((&raw mut (prop_name))) as *mut u8), len);
            }
            if (((!(!(prop).is_null()))) || (((((len) as u64)) < ((8 as u64))))) {
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"Property %s %s, use default\n\0".as_ptr()) as *const u8), (((&raw mut (prop_name))) as *mut u8), (if !(prop).is_null() { ((b"invalid format\0".as_ptr()) as *mut u8) } else { ((b"doesn't exist\0".as_ptr()) as *mut u8) }));
                }
                break '__lbl_done;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u64)).wrapping_mul((4u64)))) < (((len) as u64)))) { break '__kf_loop_1; }
                    match ((i) as i128) {
                        0 => '__kf_sw_2: {
                            ((*(vreg)).cfg).min_uv = __be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32));
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            ((*(vreg)).cfg).max_uv = __be32_to_cpup(((((prop).wrapping_offset(((1 as i32)) as isize))) as *const u32));
                            break '__kf_sw_2;
                        },
                        2 => '__kf_sw_2: {
                            ((*(vreg)).cfg).load_ua = __be32_to_cpup(((((prop).wrapping_offset(((2 as i32)) as isize))) as *const u32));
                            break '__kf_sw_2;
                        },
                        3 => '__kf_sw_2: {
                            ((*(vreg)).cfg).delay_us = __be32_to_cpup(((((prop).wrapping_offset(((3 as i32)) as isize))) as *const u32));
                            break '__kf_sw_2;
                        },
                        4 => '__kf_sw_2: {
                            if (((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                                ((*(vreg)).cfg).need_unvote = __be32_to_cpup(((((prop).wrapping_offset(((4 as i32)) as isize))) as *const u32));
                            } else {
                                ((*(vreg)).cfg).need_unvote = (0 as u32);
                            }
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            {
                                (0 as i32);
                                ipc_log_string(icnss_ipc_log_context, ((b"Property %s, ignoring value at %d\n\0".as_ptr()) as *const u8), (((&raw mut (prop_name))) as *mut u8), i);
                            }
                            break '__kf_sw_2;
                        },
                    }
                }
            }
            if ((!((*(r#priv)).wcn_ktb_info_buf).is_null()) && ((((((*((*(r#priv)).wcn_ktb_info_buf))) as i32)) == ((3 as i32))))) {
                if (!((strcmp(((*(vreg)).cfg).name, ((b"vdd-2p2\0".as_ptr()) as *const u8))) != 0)) {
                    ((*(vreg)).cfg).is_supported = ((0 as i32)) != 0;
                }
                if (!((strcmp(((*(vreg)).cfg).name, ((b"vdd-2p2-ext\0".as_ptr()) as *const u8))) != 0)) {
                    ((*(vreg)).cfg).is_supported = ((1 as i32)) != 0;
                    icnss_set_feature_list(r#priv, (7 as i32));
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"2p2_ext regulator feature supported\n\0".as_ptr()) as *const u8));
                    }
                }
            }
        } // label: done
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Got regulator: %s, min_uv: %u, max_uv: %u, load_ua: %u, delay_us: %u, need_unvote: %u, is_supported: %d\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).min_uv, ((*(vreg)).cfg).max_uv, ((*(vreg)).cfg).load_ua, ((*(vreg)).cfg).delay_us, ((*(vreg)).cfg).need_unvote, ((((*(vreg)).cfg).is_supported) as i32));
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 240
unsafe extern "C" fn icnss_vreg_on_single(mut vreg: *mut icnss_vreg_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if ((*(vreg)).enabled) != 0 {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"Regulator %s is already enabled\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
            }
            return (0 as i32);
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Regulator %s is being enabled\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
        }
        if ((((((*(vreg)).cfg).min_uv) != ((0 as u32)))) && (((((*(vreg)).cfg).max_uv) != ((0 as u32))))) {
            ret = regulator_set_voltage((*(vreg)).reg, ((((*(vreg)).cfg).min_uv) as i32), ((((*(vreg)).cfg).max_uv) as i32));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sFailed to set voltage for regulator %s, min_uv: %u, max_uv: %u, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).min_uv, ((*(vreg)).cfg).max_uv, ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to set voltage for regulator %s, min_uv: %u, max_uv: %u, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).min_uv, ((*(vreg)).cfg).max_uv, ret);
                }
                break '__lbl_out;
            }
        }
        if (((*(vreg)).cfg).load_ua) != 0 {
            ret = regulator_set_load((*(vreg)).reg, ((((*(vreg)).cfg).load_ua) as i32));
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sFailed to set load for regulator %s, load: %u, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).load_ua, ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to set load for regulator %s, load: %u, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).load_ua, ret);
                }
                break '__lbl_out;
            }
        }
        if (((*(vreg)).cfg).delay_us) != 0 {
            udelay(((((*(vreg)).cfg).delay_us) as u64));
        }
        ret = regulator_enable((*(vreg)).reg);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"%sFailed to enable regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to enable regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
            }
            break '__lbl_out;
        }
        (*(vreg)).enabled = (((1 as i32)) as u32);
    } // label: out
    return ret;
    0 as i32
}

// source line 293
unsafe extern "C" fn icnss_vreg_unvote_single(mut vreg: *mut icnss_vreg_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(((*(vreg)).enabled) != 0)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Regulator %s is already disabled\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Removing vote for Regulator %s\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
    }
    if (((*(vreg)).cfg).load_ua) != 0 {
        ret = regulator_set_load((*(vreg)).reg, (0 as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"%sFailed to set load for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to set load for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    if ((((((*(vreg)).cfg).min_uv) != ((0 as u32)))) && (((((*(vreg)).cfg).max_uv) != ((0 as u32))))) {
        ret = regulator_set_voltage((*(vreg)).reg, (0 as i32), ((((*(vreg)).cfg).max_uv) as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"%sFailed to set voltage for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to set voltage for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    return ret;
}

// source line 323
unsafe extern "C" fn icnss_vreg_off_single(mut vreg: *mut icnss_vreg_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(((*(vreg)).enabled) != 0)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Regulator %s is already disabled\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Regulator %s is being disabled\n\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
    }
    ret = regulator_disable((*(vreg)).reg);
    if (ret) != 0 {
        { {
}
_printk(((b"%sFailed to disable regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to disable regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
    }
    if (((*(vreg)).cfg).load_ua) != 0 {
        ret = regulator_set_load((*(vreg)).reg, (0 as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"%sFailed to set load for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to set load for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    if ((((((*(vreg)).cfg).min_uv) != ((0 as u32)))) && (((((*(vreg)).cfg).max_uv) != ((0 as u32))))) {
        ret = regulator_set_voltage((*(vreg)).reg, (0 as i32), ((((*(vreg)).cfg).max_uv) as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"%sFailed to set voltage for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to set voltage for regulator %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    (*(vreg)).enabled = (0 as u32);
    return ret;
}

// source line 360
unsafe extern "C" fn get_vreg_list(mut vreg_list_size: *mut u32, mut device_id: u64) -> *mut icnss_vreg_cfg {
    match ((device_id) as i128) {
        26448 => '__kf_sw_1: {
            (*(vreg_list_size)) = (((5 as u64)) as u32);
            return (((&raw mut (icnss_wcn6750_vreg_list))) as *mut icnss_vreg_cfg);
        },
        43981 => '__kf_sw_1: {
            (*(vreg_list_size)) = (((5 as u64)) as u32);
            return (((&raw mut (icnss_adrestea_vreg_list))) as *mut icnss_vreg_cfg);
        },
        25680 => '__kf_sw_1: {
            (*(vreg_list_size)) = (((7 as u64)) as u32);
            return (((&raw mut (icnss_wcn6450_vreg_list))) as *mut icnss_vreg_cfg);
        },
        30544 => '__kf_sw_1: {
            (*(vreg_list_size)) = (((7 as u64)) as u32);
            return (((&raw mut (icnss_wcn7750_vreg_list))) as *mut icnss_vreg_cfg);
        },
        34640 => '__kf_sw_1: {
            (*(vreg_list_size)) = (((5 as u64)) as u32);
            return (((&raw mut (icnss_wcn8750_vreg_list))) as *mut icnss_vreg_cfg);
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"%sUnsupported device_id 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), device_id) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sUnsupported device_id 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), device_id);
            }
            (*(vreg_list_size)) = (0 as u32);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_cfg);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_cfg)
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_vreg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut vreg: *mut icnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_info);
    let mut vreg_cfg: *mut icnss_vreg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_cfg);
    let mut vreg_list: *mut list_head = (((&raw mut (*(r#priv)).vreg_list)) as *mut list_head);
    let mut dev: *mut device = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
    let mut vreg_list_size: u32 = (0 as u32);
    vreg_cfg = get_vreg_list((((&raw mut (vreg_list_size))) as *mut u32), (*(r#priv)).device_id);
    if (!(!(vreg_cfg).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (vreg_list_size))) { break '__kf_loop_1; }
            vreg = ((devm_kzalloc(dev, (64u64), (3264 as u32))) as *mut icnss_vreg_info);
            if (!(!(vreg).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            memcpy((((((&raw mut (*(vreg)).cfg)) as *mut icnss_vreg_cfg)) as *mut core::ffi::c_void), ((((((vreg_cfg).wrapping_offset((i) as isize))) as *mut icnss_vreg_cfg)) as *const core::ffi::c_void), (32u64));
            ret = icnss_get_vreg_single(r#priv, vreg);
            if ((ret) != ((0 as i32))) {
                if ((ret) == (((19 as i32)).wrapping_neg())) {
                    continue '__kf_loop_1;
                } else {
                    return ret;
                }
            }
            list_add_tail((((&raw mut (*(vreg)).list)) as *mut list_head), vreg_list);
        }
    }
    return (0 as i32);
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_put_vreg(mut r#priv: *mut icnss_priv) {
    let mut vreg_list: *mut list_head = (((&raw mut (*(r#priv)).vreg_list)) as *mut list_head);
    let mut vreg: *mut icnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_info);
    '__kf_loop_1: while (!((list_empty(((vreg_list) as *const list_head))) != 0)) {
        vreg = { {
}
((((((((*(vreg_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) };
        list_del((((&raw mut (*(vreg)).list)) as *mut list_head));
    }
}

// source line 436
unsafe extern "C" fn icnss_vreg_on(mut r#priv: *mut icnss_priv) -> i32 {
    let mut vreg_list: *mut list_head = (((&raw mut (*(r#priv)).vreg_list)) as *mut list_head);
    let mut vreg: *mut icnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_info);
    let mut ret: i32 = (0 as i32);
    {
        vreg = { {
}
((((((((*(vreg_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_vreg_info = { {
}
(((((((((*(vreg)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void))) as i32)) != 0) || ((!(((*(vreg)).cfg).is_supported)))) {
                continue '__kf_loop_1;
            }
            ret = icnss_vreg_on_single(vreg);
            if (ret) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if (!((ret) != 0)) {
        return (0 as i32);
    }
    {
        vreg = { {
}
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut icnss_vreg_info = { {
}
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (((((IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void))) as i32)) != 0) || ((!(((*(vreg)).enabled) != 0)))) {
                continue '__kf_loop_2;
            }
            icnss_vreg_off_single(vreg);
        }
    }
    return ret;
}

// source line 464
unsafe extern "C" fn icnss_vreg_off(mut r#priv: *mut icnss_priv) -> i32 {
    let mut vreg_list: *mut list_head = (((&raw mut (*(r#priv)).vreg_list)) as *mut list_head);
    let mut vreg: *mut icnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_info);
    {
        vreg = { {
}
((((((((*(vreg_list)).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_vreg_info = { {
}
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            icnss_vreg_off_single(vreg);
        }
    }
    return (0 as i32);
}

// source line 479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_vreg_unvote(mut r#priv: *mut icnss_priv) -> i32 {
    let mut vreg_list: *mut list_head = (((&raw mut (*(r#priv)).vreg_list)) as *mut list_head);
    let mut vreg: *mut icnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_info);
    {
        vreg = { {
}
((((((((*(vreg_list)).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_vreg_info = { {
}
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            if (((*(vreg)).cfg).need_unvote) != 0 {
                icnss_vreg_unvote_single(vreg);
            }
        }
    }
    return (0 as i32);
}

// source line 495
unsafe extern "C" fn icnss_get_clk_single(mut r#priv: *mut icnss_priv, mut clk_info: *mut icnss_clk_info) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut ret: i32 = 0 as i32;
    clk = devm_clk_get(dev, ((*(clk_info)).cfg).name);
    if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((clk) as *const core::ffi::c_void))) as i32);
        if (((*(clk_info)).cfg).required) != 0 {
            { {
}
_printk(((b"%sFailed to get clock %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to get clock %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ret);
        } else {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Failed to get optional clock %s, err = %d\n\0".as_ptr()) as *const u8), ((*(clk_info)).cfg).name, ret);
        }
        return ret;
    }
    (*(clk_info)).clk = clk;
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Got clock: %s, freq: %u\n\0".as_ptr()) as *const u8), ((*(clk_info)).cfg).name, ((*(clk_info)).cfg).freq);
    }
    return (0 as i32);
}

// source line 521
unsafe extern "C" fn icnss_clk_on_single(mut clk_info: *mut icnss_clk_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((*(clk_info)).enabled) != 0 {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Clock %s is already enabled\n\0".as_ptr()) as *const u8), ((*(clk_info)).cfg).name);
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Clock %s is being enabled\n\0".as_ptr()) as *const u8), ((*(clk_info)).cfg).name);
    }
    if (((*(clk_info)).cfg).freq) != 0 {
        ret = clk_set_rate((*(clk_info)).clk, ((((*(clk_info)).cfg).freq) as u64));
        if (ret) != 0 {
            {
                { {
}
_printk(((b"%sFailed to set frequency %u for clock %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).freq, ((*(clk_info)).cfg).name, ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to set frequency %u for clock %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).freq, ((*(clk_info)).cfg).name, ret);
            }
            return ret;
        }
    }
    ret = clk_prepare_enable((*(clk_info)).clk);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"%sFailed to enable clock %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to enable clock %s, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ret);
        }
        return ret;
    }
    (*(clk_info)).enabled = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 555
unsafe extern "C" fn icnss_clk_off_single(mut clk_info: *mut icnss_clk_info) -> i32 {
    if (!(((*(clk_info)).enabled) != 0)) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Clock %s is already disabled\n\0".as_ptr()) as *const u8), ((*(clk_info)).cfg).name);
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Clock %s is being disabled\n\0".as_ptr()) as *const u8), ((*(clk_info)).cfg).name);
    }
    clk_disable_unprepare((*(clk_info)).clk);
    (*(clk_info)).enabled = (0 as u32);
    return (0 as i32);
}

// source line 571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_clk(mut r#priv: *mut icnss_priv) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut clk_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut clk_info: *mut icnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_clk_info);
    let mut clk_cfg: *mut icnss_clk_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_clk_cfg);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut clk_list_size: u32 = 0 as u32;
    '__lbl_cleanup: {
        clk_list_size = (0 as u32);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
        clk_list = (((&raw mut (*(r#priv)).clk_list)) as *mut list_head);
        if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
            clk_cfg = (((&raw mut (icnss_adrestea_clk_list))) as *mut icnss_clk_cfg);
            clk_list_size = (((1 as u64)) as u32);
        } else {
            if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                clk_cfg = (((&raw mut (icnss_clk_list))) as *mut icnss_clk_cfg);
                clk_list_size = (((1 as u64)) as u32);
            }
        }
        if (!((list_empty(((clk_list) as *const list_head))) != 0)) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"Clocks have already been updated\n\0".as_ptr()) as *const u8));
            }
            return (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (clk_list_size))) { break '__kf_loop_1; }
                clk_info = ((devm_kzalloc(dev, (48u64), (3264 as u32))) as *mut icnss_clk_info);
                if (!(!(clk_info).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_cleanup;
                }
                memcpy((((((&raw mut (*(clk_info)).cfg)) as *mut icnss_clk_cfg)) as *mut core::ffi::c_void), ((((((clk_cfg).wrapping_offset((i) as isize))) as *mut icnss_clk_cfg)) as *const core::ffi::c_void), (16u64));
                ret = icnss_get_clk_single(r#priv, clk_info);
                if ((ret) != ((0 as i32))) {
                    if (((*(clk_info)).cfg).required) != 0 {
                        break '__lbl_cleanup;
                    } else {
                        continue '__kf_loop_1;
                    }
                }
                list_add_tail((((&raw mut (*(clk_info)).list)) as *mut list_head), clk_list);
            }
        }
        return (0 as i32);
    } // label: cleanup
    '__kf_loop_2: while (!((list_empty(((clk_list) as *const list_head))) != 0)) {
        clk_info = { {
}
((((((((*(clk_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) };
        list_del((((&raw mut (*(clk_info)).list)) as *mut list_head));
    }
    return ret;
    0 as i32
}

// source line 633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_put_clk(mut r#priv: *mut icnss_priv) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut clk_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut clk_info: *mut icnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_clk_info);
    if (!(!(r#priv).is_null())) {
        return;
    }
    dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
    clk_list = (((&raw mut (*(r#priv)).clk_list)) as *mut list_head);
    '__kf_loop_1: while (!((list_empty(((clk_list) as *const list_head))) != 0)) {
        clk_info = { {
}
((((((((*(clk_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) };
        list_del((((&raw mut (*(clk_info)).list)) as *mut list_head));
    }
}

// source line 652
unsafe extern "C" fn icnss_clk_on(mut clk_list: *mut list_head) -> i32 {
    let mut clk_info: *mut icnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_clk_info);
    let mut ret: i32 = (0 as i32);
    {
        clk_info = { {
}
((((((((*(clk_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_clk_info = { {
}
(((((((((*(clk_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) }; clk_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(clk_info)).list)) as *mut list_head)) as *const list_head), ((clk_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            ret = icnss_clk_on_single(clk_info);
            if (ret) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if (!((ret) != 0)) {
        return (0 as i32);
    }
    {
        clk_info = { {
}
(((((((((*(clk_info)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut icnss_clk_info = { {
}
(((((((((*(clk_info)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) }; clk_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(clk_info)).list)) as *mut list_head)) as *const list_head), ((clk_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
                continue '__kf_loop_2;
            }
            icnss_clk_off_single(clk_info);
        }
    }
    return ret;
}

// source line 678
unsafe extern "C" fn icnss_clk_off(mut clk_list: *mut list_head) -> i32 {
    let mut clk_info: *mut icnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_clk_info);
    {
        clk_info = { {
}
((((((((*(clk_list)).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_clk_info = { {
}
(((((((((*(clk_info)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_clk_info) }; clk_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(clk_info)).list)) as *mut list_head)) as *const list_head), ((clk_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            icnss_clk_off_single(clk_info);
        }
    }
    return (0 as i32);
}

// source line 692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_pinctrl(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut pinctrl_info: *mut icnss_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_pinctrl_info);
    let mut gpio_id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut gpio_id_n: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
        pinctrl_info = (((&raw mut (*(r#priv)).pinctrl_info)) as *mut icnss_pinctrl_info);
        (*(pinctrl_info)).sw_ctrl_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"pin_sw-ctrl-gpio\0".as_ptr()) as *const u8), (0 as i32));
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Switch control GPIO: %d\n\0".as_ptr()) as *const u8), (*(pinctrl_info)).sw_ctrl_gpio);
        }
        (*(pinctrl_info)).wlan_en_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"pin_wlan-en-gpio\0".as_ptr()) as *const u8), (0 as i32));
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"WLAN_EN GPIO: %d\n\0".as_ptr()) as *const u8), (*(pinctrl_info)).wlan_en_gpio);
        }
        (*(pinctrl_info)).bt_en_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"pin_bt-en-gpio\0".as_ptr()) as *const u8), (0 as i32));
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"BT_EN GPIO: %d\n\0".as_ptr()) as *const u8), (*(pinctrl_info)).bt_en_gpio);
        }
        if of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"pin-ctrl-support\0".as_ptr()) as *const u8)) {
            (*(pinctrl_info)).pinctrl = devm_pinctrl_get(dev);
            if IS_ERR_OR_NULL((((*(pinctrl_info)).pinctrl) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).pinctrl) as *const core::ffi::c_void))) as i32);
                {
                    { {
}
_printk(((b"%sFailed to get pinctrl, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to get pinctrl, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                break '__lbl_out;
            }
            (*(pinctrl_info)).sw_ctrl = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"sw_ctrl\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).sw_ctrl) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).sw_ctrl) as *const core::ffi::c_void))) as i32);
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"Failed to get sw_ctrl state, err = %d\n\0".as_ptr()) as *const u8), ret);
                }
            } else {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).sw_ctrl);
                if (ret) != 0 {
                    { {
}
_printk(((b"%sFailed to select sw_ctrl state, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to select sw_ctrl state, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
            }
            (*(pinctrl_info)).wlan_en_active = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"wlan_en_active\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_active) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).wlan_en_active) as *const core::ffi::c_void))) as i32);
                {
                    { {
}
_printk(((b"%sFailed to get wlan_en active state, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to get wlan_en active state, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
            }
            (*(pinctrl_info)).wlan_en_sleep = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"wlan_en_sleep\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_sleep) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).wlan_en_sleep) as *const core::ffi::c_void))) as i32);
                {
                    { {
}
_printk(((b"%sFailed to get wlan_en sleep state, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to get wlan_en sleep state, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
            }
        }
        gpio_id_n = of_property_count_u32_elems((((*(dev)).of_node) as *const device_node), ((b"mpm_wake_set_gpios\0".as_ptr()) as *const u8));
        if ((gpio_id_n) > ((0 as i32))) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"Num of GPIOs to be setup for interrupt wakeup capable: %d\n\0".as_ptr()) as *const u8), gpio_id_n);
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((gpio_id_n) as u32)))) { break '__kf_loop_1; }
                    ret = of_property_read_u32_index((((*(dev)).of_node) as *const device_node), ((b"mpm_wake_set_gpios\0".as_ptr()) as *const u8), i, (((&raw mut (gpio_id))) as *mut u32));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"%sFailed to read gpio_id at index: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), i) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to read gpio_id at index: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), i);
                        }
                        continue '__kf_loop_1;
                    }
                    ret = msm_gpio_mpm_wake_set(gpio_id, ((1 as i32)) != 0);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sFailed to setup gpio_id: %d as interrupt wakeup capable, ret: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), gpio_id, ret) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to setup gpio_id: %d as interrupt wakeup capable, ret: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), gpio_id, ret);
                        }
                    } else {
                        {
                            (0 as i32);
                            ipc_log_string(icnss_ipc_log_context, ((b"gpio_id: %d successfully setup for interrupt wakeup capable\n\0".as_ptr()) as *const u8), gpio_id);
                        }
                    }
                }
            }
        } else {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"No GPIOs to be setup for interrupt wakeup capable\n\0".as_ptr()) as *const u8));
            }
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_select_pinctrl_state(mut plat_priv: *mut icnss_priv, mut state: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pinctrl_info: *mut icnss_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_pinctrl_info);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            {
                { {
}
_printk(((b"%splat_priv is NULL!\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%splat_priv is NULL!\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        pinctrl_info = (((&raw mut (*(plat_priv)).pinctrl_info)) as *mut icnss_pinctrl_info);
        if state {
            if (!(IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_active) as *const core::ffi::c_void)))) {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).wlan_en_active);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"%sFailed to select wlan_en active state, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to select wlan_en active state, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_out;
                }
            } else {
                break '__lbl_out;
            }
        } else {
            if (!(IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_sleep) as *const core::ffi::c_void)))) {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).wlan_en_sleep);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"%sFailed to select wlan_en sleep state, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to select wlan_en sleep state, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_out;
                }
            } else {
                break '__lbl_out;
            }
        }
        {
            { {
}
_printk(((b"%sWLAN_EN Value: %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), gpio_get_value((((*(pinctrl_info)).wlan_en_gpio) as u32))) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sWLAN_EN Value: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), gpio_get_value((((*(pinctrl_info)).wlan_en_gpio) as u32)));
        }
        {
            { {
}
_printk(((b"%s%s WLAN_EN GPIO successfully\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (if (((state) as i32)) != 0 { ((b"Assert\0".as_ptr()) as *mut u8) } else { ((b"De-assert\0".as_ptr()) as *mut u8) })) };
            ipc_log_string(icnss_ipc_log_context, ((b"%s%s WLAN_EN GPIO successfully\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (if (((state) as i32)) != 0 { ((b"Assert\0".as_ptr()) as *mut u8) } else { ((b"De-assert\0".as_ptr()) as *mut u8) }));
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_hw_power_on(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_vreg_off: {
            ret = (0 as i32);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"HW Power on: state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
            }
            spin_lock((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                spin_unlock((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock));
                return ret;
            }
            set_bit((((1 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            spin_unlock((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock));
            ret = icnss_vreg_on(r#priv);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sFailed to turn on vreg, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to turn on vreg, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                break '__lbl_out;
            }
            ret = icnss_clk_on((((&raw mut (*(r#priv)).clk_list)) as *mut list_head));
            if (ret) != 0 {
                break '__lbl_vreg_off;
            }
            return ret;
        } // label: vreg_off
        icnss_vreg_off(r#priv);
    } // label: out
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    return ret;
    0 as i32
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_hw_power_off(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"HW Power off: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    spin_lock((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        spin_unlock((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock));
        return ret;
    }
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    spin_unlock((((&raw mut (*(r#priv)).on_off_lock)) as *mut spinlock));
    icnss_clk_off((((&raw mut (*(r#priv)).clk_list)) as *mut list_head));
    ret = icnss_vreg_off(r#priv);
    return ret;
}

// source line 894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_power_on(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sInvalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sInvalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv);
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Power On: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    return icnss_hw_power_on(r#priv);
}

// source line 910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_power_off(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut icnss_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut icnss_priv);
    if (!(!(r#priv).is_null())) {
        {
            { {
}
_printk(((b"%sInvalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), dev, r#priv) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sInvalid drvdata: dev %pK, data %pK\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dev, r#priv);
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Power Off: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    return icnss_hw_power_off(r#priv);
}

// source line 926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_power_on_chain1_reg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut vreg_list: *mut list_head = (((&raw mut (*(r#priv)).vreg_list)) as *mut list_head);
    let mut vreg: *mut icnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_vreg_info);
    let mut ret: i32 = (0 as i32);
    {
        vreg = { {
}
((((((((*(vreg_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut icnss_vreg_info = { {
}
(((((((((*(vreg)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((!((strcmp(((b"vdd-3.3-ch1\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name)) != 0))) && (((((*(r#priv)).is_chain1_supported) as i32)) != 0)) {
                ((*(vreg)).cfg).is_supported = ((1 as i32)) != 0;
                ret = icnss_vreg_on_single(vreg);
                break '__kf_loop_1;
            }
        }
    }
    (*(r#priv)).is_chain1_supported = ((0 as i32)) != 0;
    return ret;
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_put_resources(mut r#priv: *mut icnss_priv) {
    icnss_xo_trim_deinit(r#priv);
    icnss_put_clk(r#priv);
    icnss_put_vreg(r#priv);
}

// source line 964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_aop_interface_init(mut r#priv: *mut icnss_priv) -> i32 {
    let mut mbox: *mut mbox_client = (((&raw mut (*(r#priv)).mbox_client_data)) as *mut mbox_client);
    let mut chan: *mut mbox_chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mbox_chan);
    let mut ret: i32 = (0 as i32);
    let mut ol_cpr: i32 = (0 as i32);
    ol_cpr = of_property_read_string(((((*((*(r#priv)).pdev)).dev).of_node) as *const device_node), ((b"qcom,vreg_ol_cpr\0".as_ptr()) as *const u8), (((&raw mut ((*(r#priv)).cpr_info).vreg_ol_cpr)) as *mut *const u8));
    if (((ol_cpr) != 0) && ((!(!((*(r#priv)).pdc_init_table).is_null())))) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Vreg for OL CPR and pdc_init table not configured\n\0".as_ptr()) as *const u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(mbox)).dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
    (*(mbox)).tx_block = ((1 as i32)) != 0;
    (*(mbox)).tx_tout = (((1000 as i32)) as u64);
    (*(mbox)).knows_txdone = ((0 as i32)) != 0;
    (*(r#priv)).mbox_chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mbox_chan);
    (*(r#priv)).qmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp);
    (*(r#priv)).use_direct_qmp = ((0 as i32)) != 0;
    chan = mbox_request_channel(mbox, (0 as i32));
    if __kforge_is_err(((chan) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((chan) as *const core::ffi::c_void))) as i32);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Failed to get mbox channel with err %d\n\0".as_ptr()) as *const u8), ret);
        }
        (*(r#priv)).qmp = qmp_get((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        if __kforge_is_err((((*(r#priv)).qmp) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"%sFailed to get qmp\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to get qmp\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((__kforge_ptr_err((((*(r#priv)).qmp) as *const core::ffi::c_void))) as i32);
        } else {
            (*(r#priv)).use_direct_qmp = ((1 as i32)) != 0;
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"QMP initialized\n\0".as_ptr()) as *const u8));
            }
        }
    } else {
        (*(r#priv)).mbox_chan = chan;
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Mbox channel initialized\n\0".as_ptr()) as *const u8));
        }
    }
    ret = icnss_aop_pdc_reconfig(r#priv);
    if (ret) != 0 {
        { {
}
_printk(((b"%sFailed to reconfig WLAN PDC, err = %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to reconfig WLAN PDC, err = %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_aop_interface_deinit(mut r#priv: *mut icnss_priv) {
    if (!(IS_ERR_OR_NULL((((*(r#priv)).mbox_chan) as *const core::ffi::c_void)))) {
        mbox_free_channel((*(r#priv)).mbox_chan);
    }
    if (!(IS_ERR_OR_NULL((((*(r#priv)).qmp) as *const core::ffi::c_void)))) {
        qmp_put((*(r#priv)).qmp);
        (*(r#priv)).use_direct_qmp = ((0 as i32)) != 0;
    }
}

// source line 1033
unsafe extern "C" fn icnss_aop_set_vreg_param(mut r#priv: *mut icnss_priv, mut vreg_name: *const u8, mut param: u32, mut seq: u32, mut val: i32) -> i32 {
    let mut pkt: qmp_pkt = core::mem::zeroed::<qmp_pkt>();
    let mut mbox_msg: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    static mut vreg_param_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"v\0".as_ptr()) as *const u8);
__init[1] = ((b"m\0".as_ptr()) as *const u8);
__init[2] = ((b"e\0".as_ptr()) as *const u8);
__init } };
    static mut tcs_seq_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"upval\0".as_ptr()) as *const u8);
__init[1] = ((b"dwnval\0".as_ptr()) as *const u8);
__init[2] = ((b"enable\0".as_ptr()) as *const u8);
__init } };
    let mut ret: i32 = (0 as i32);
    if ((((((param) > ((((2 as i32)) as u32)))) || (((seq) > ((((2 as i32)) as u32)))))) || ((!(!(vreg_name).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (mbox_msg))) as *mut u8), (((64 as i32)) as u64), ((b"{class: wlan_pdc, res: %s.%s, %s: %d}\0".as_ptr()) as *const u8), vreg_name, (*((((&raw mut (vreg_param_str))) as *const *const u8)).wrapping_offset((param) as isize)), (*((((&raw mut (tcs_seq_str))) as *const *const u8)).wrapping_offset((seq) as isize)), val);
    if (*(r#priv)).use_direct_qmp {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Sending AOP QMP msg: %s\n\0".as_ptr()) as *const u8), (((&raw mut (mbox_msg))) as *mut u8));
        }
        ret = qmp_send((*(r#priv)).qmp, (((((&raw mut (mbox_msg))) as *mut u8)) as *const u8), (64 as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"%sFailed to send AOP QMP msg: %s\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (mbox_msg))) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to send AOP QMP msg: %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (mbox_msg))) as *mut u8));
        } else {
            ret = (0 as i32);
        }
    } else {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Sending AOP Mbox msg: %s\n\0".as_ptr()) as *const u8), (((&raw mut (mbox_msg))) as *mut u8));
        }
        (pkt).size = (((64 as i32)) as u32);
        (pkt).data = (((((&raw mut (mbox_msg))) as *mut u8)) as *mut core::ffi::c_void);
        ret = mbox_send_message((*(r#priv)).mbox_chan, (((((&raw mut (pkt))) as *mut qmp_pkt)) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"%sFailed to send AOP mbox msg: %s,ret: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (mbox_msg))) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to send AOP mbox msg: %s,ret: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (mbox_msg))) as *mut u8), ret);
        } else {
            ret = (0 as i32);
        }
    }
    return ret;
}

// source line 1080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_aop_pdc_reconfig(mut r#priv: *mut icnss_priv) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut mbox_msg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pkt: qmp_pkt = core::mem::zeroed::<qmp_pkt>();
    if (((((*(r#priv)).pdc_init_table_len) <= ((0 as i32)))) || ((!(!((*(r#priv)).pdc_init_table).is_null())))) {
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"Setting PDC defaults for device ID: (0x%lx)\n\0".as_ptr()) as *const u8), (*(r#priv)).device_id);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(r#priv)).pdc_init_table_len) as u32)))) { break '__kf_loop_1; }
            mbox_msg = (((*((*(r#priv)).pdc_init_table).wrapping_offset((i) as isize))) as *mut u8);
            if (*(r#priv)).use_direct_qmp {
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"Sending AOP QMP msg: %s\n\0".as_ptr()) as *const u8), mbox_msg);
                }
                ret = qmp_send((*(r#priv)).qmp, ((mbox_msg) as *const u8), (64 as i32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"%sFailed to send AOP QMP msg: %s\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), mbox_msg) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to send AOP QMP msg: %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), mbox_msg);
                } else {
                    ret = (0 as i32);
                }
            } else {
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"Sending AOP Mbox msg: %s\n\0".as_ptr()) as *const u8), mbox_msg);
                }
                (pkt).size = (((64 as i32)) as u32);
                (pkt).data = ((mbox_msg) as *mut core::ffi::c_void);
                ret = mbox_send_message((*(r#priv)).mbox_chan, (((((&raw mut (pkt))) as *mut qmp_pkt)) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"%sFailed to send AOP mbox msg: %s,ret: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), mbox_msg, ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to send AOP mbox msg: %s,ret: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), mbox_msg, ret);
                } else {
                    ret = (0 as i32);
                }
            }
        }
    }
    return ret;
}

// source line 1144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_power_misc_params_init(mut r#priv: *mut icnss_priv) {
    let mut dev: *mut device = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
    let mut prop_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    if ((!((*(r#priv)).wcn_ktb_info_buf).is_null()) && ((((((*((*(r#priv)).wcn_ktb_info_buf))) as i32)) == ((3 as i32))))) {
        prop_name = ((b"qcom,pdc_init_table_v1\0".as_ptr()) as *const u8);
    } else {
        prop_name = ((b"qcom,pdc_init_table\0".as_ptr()) as *const u8);
    }
    (*(r#priv)).pdc_init_table_len = of_property_count_strings((((*(dev)).of_node) as *const device_node), prop_name);
    if (((*(r#priv)).pdc_init_table_len) <= ((0 as i32))) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"PDC Init Table not configured\n\0".as_ptr()) as *const u8));
        }
    } else {
        (*(r#priv)).pdc_init_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(r#priv)).pdc_init_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(r#priv)).pdc_init_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if (!(!((*(r#priv)).pdc_init_table).is_null())) {
            {
                { {
}
_printk(((b"%sFailed to alloc PDC Init Table mem\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to alloc PDC Init Table mem\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            (*(r#priv)).pdc_init_table_len = (0 as i32);
        } else {
            ret = of_property_read_string_array((((*(dev)).of_node) as *const device_node), prop_name, (*(r#priv)).pdc_init_table, (((*(r#priv)).pdc_init_table_len) as u64));
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sFailed to get PDC Init Table\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFailed to get PDC Init Table\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                kfree((((*(r#priv)).pdc_init_table) as *const core::ffi::c_void));
                (*(r#priv)).pdc_init_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
                (*(r#priv)).pdc_init_table_len = (0 as i32);
            }
        }
    }
}

// source line 1183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_update_cpr_info(mut r#priv: *mut icnss_priv) -> i32 {
    let mut cpr_info: *mut icnss_cpr_info = (((&raw mut (*(r#priv)).cpr_info)) as *mut icnss_cpr_info);
    if (((!(!((*(cpr_info)).vreg_ol_cpr).is_null()))) || ((((!(!((*(r#priv)).mbox_chan).is_null()))) && ((!((*(r#priv)).use_direct_qmp)))))) {
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"Mbox channel / QMP / OL CPR Vreg not configured\n\0".as_ptr()) as *const u8));
        }
        return (0 as i32);
    }
    if (((*(cpr_info)).voltage) == ((0 as u32))) {
        {
            { {
}
_printk(((b"%sVoltage %dmV is not valid\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(cpr_info)).voltage) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sVoltage %dmV is not valid\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(cpr_info)).voltage);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(r#priv)).device_id) != ((((25680 as i32)) as u64))) {
        (*(cpr_info)).voltage = (if (((*(cpr_info)).voltage) > ((((900 as i32)) as u32))) { (*(cpr_info)).voltage } else { (((900 as i32)) as u32) });
    }
    return icnss_aop_set_vreg_param(r#priv, (*(cpr_info)).vreg_ol_cpr, (0 as u32), (0 as u32), (((*(cpr_info)).voltage) as i32));
}

// source line 1212
unsafe extern "C" fn icnss_get_battery_level(mut r#priv: *mut icnss_priv) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut battery_percentage: i32 = 0 as i32;
    let mut psp: power_supply_propval = core::mem::zeroed::<power_supply_propval>();
    '__lbl_out: {
        err = (0 as i32);
        battery_percentage = (0 as i32);
        psp = { let mut __init: power_supply_propval = core::mem::zeroed();
__init.intval = (0 as i32);
__init };
        if (!(!((*(r#priv)).batt_psy).is_null())) {
            (*(r#priv)).batt_psy = power_supply_get_by_name(((b"battery\0".as_ptr()) as *const u8));
        }
        if !((*(r#priv)).batt_psy).is_null() {
            err = power_supply_get_property((*(r#priv)).batt_psy, (((48 as i32)) as u32), (((&raw mut (psp))) as *mut power_supply_propval));
            if (err) != 0 {
                {
                    { {
}
_printk(((b"%sbattery percentage read error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), err) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sbattery percentage read error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), err);
                }
                break '__lbl_out;
            }
            battery_percentage = (psp).intval;
        }
        {
            { {
}
_printk(((b"%sBattery Percentage: %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), battery_percentage) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sBattery Percentage: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), battery_percentage);
        }
    } // label: out
    return battery_percentage;
    0 as i32
}

// source line 1236
unsafe extern "C" fn icnss_update_soc_level(mut work: *mut work_struct) {
    let mut battery_percentage: i32 = (0 as i32);
    let mut current_updated_voltage: i32 = (0 as i32);
    let mut err: i32 = (0 as i32);
    let mut level_count: i32 = 0 as i32;
    let mut r#priv: *mut icnss_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5728 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    battery_percentage = icnss_get_battery_level(r#priv);
    if (((!((battery_percentage) != 0))) || (((battery_percentage) > ((100 as i32))))) {
        {
            { {
}
_printk(((b"%sBattery percentage read failure\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sBattery percentage read failure\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        level_count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = level_count; let __nv = (__old).wrapping_add(1); level_count = __nv; __old }; }
            if !(((((level_count) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            if ((battery_percentage) >= (((*((((&raw mut (icnss_battery_level))) as *mut icnss_battery_level)).wrapping_offset((level_count) as isize))).lower_battery_threshold)) {
                current_updated_voltage = ((*((((&raw mut (icnss_battery_level))) as *mut icnss_battery_level)).wrapping_offset((level_count) as isize))).ldo_voltage;
                break '__kf_loop_1;
            }
        }
    }
    if ((((((level_count) as u64)) != ((5 as u64)))) && ((((*(r#priv)).last_updated_voltage) != (current_updated_voltage)))) {
        err = icnss_send_vbatt_update(r#priv, ((current_updated_voltage) as u64));
        if ((err) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sUnable to update ldo voltage\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sUnable to update ldo voltage\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return;
        }
        (*(r#priv)).last_updated_voltage = current_updated_voltage;
    }
}

// source line 1270
unsafe extern "C" fn icnss_battery_supply_callback(mut nb: *mut notifier_block, mut event: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut psy: *mut power_supply = ((data) as *mut power_supply);
    let mut r#priv: *mut icnss_priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5688 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    if (strcmp((*((*(psy)).desc)).name, ((b"battery\0".as_ptr()) as *const u8))) != 0 {
        return (1 as i32);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        queue_work((*(r#priv)).soc_update_wq, (((&raw mut (*(r#priv)).soc_update_work)) as *mut work_struct));
    }
    return (1 as i32);
}

// source line 1286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_psf_info(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_out: {
        '__lbl_err_psf_registration: {
            ret = (0 as i32);
            (*(r#priv)).soc_update_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"icnss_soc_update\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"icnss_soc_update\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
}
_res } };
            if (!(!((*(r#priv)).soc_update_wq).is_null())) {
                {
                    { {
}
_printk(((b"%sWorkqueue creation failed for soc update\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sWorkqueue creation failed for soc update\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            ((*(r#priv)).psf_nb).notifier_call = Some(icnss_battery_supply_callback);
            ret = power_supply_reg_notifier((((&raw mut (*(r#priv)).psf_nb)) as *mut notifier_block));
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sPower supply framework registration err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sPower supply framework registration err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                break '__lbl_err_psf_registration;
            }
            {
                {
                    __init_work((((&raw mut (*(r#priv)).soc_update_work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(r#priv)).soc_update_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).soc_update_work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(r#priv)).soc_update_work)) as *mut work_struct))).func = Some(icnss_update_soc_level);
                }
            }
            return (0 as i32);
        } // label: err_psf_registration
        destroy_workqueue((*(r#priv)).soc_update_wq);
    } // label: out
    return ret;
    0 as i32
}

