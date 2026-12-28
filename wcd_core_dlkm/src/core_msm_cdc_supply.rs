// ===========================================================================
// LAYER 1: Module Core Logic — msm_cdc_supply
// Source: qcom/opensource/audio-kernel/asoc/codecs/msm-cdc-supply.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_is_ondemand_supply: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_is_ondemand_supply ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_supply_supports_retention_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_supply_supports_retention_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_check_supply_vote: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_check_supply_vote ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_set_supply_min_voltage: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_set_supply_min_voltage ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_disable_ondemand_supply: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_disable_ondemand_supply ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_enable_ondemand_supply: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_enable_ondemand_supply ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_set_supplies_lpm_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_set_supplies_lpm_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_disable_static_supplies: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_disable_static_supplies ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_release_supplies: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_release_supplies ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_enable_static_supplies: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_enable_static_supplies ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_init_supplies: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_init_supplies ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_init_supplies_v2: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_init_supplies_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_get_power_supplies: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_get_power_supplies ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_init_wcd_supply: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_init_wcd_supply ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_enable_wcd_supply: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_enable_wcd_supply ; .previous");

// source line 19
unsafe extern "C" fn msm_cdc_dt_parse_vreg_info(mut dev: *mut device, mut cdc_vreg: *mut cdc_regulator, mut name: *const u8, mut is_ond: bool) -> i32 {
    let mut prop_name: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut regulator_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut prop: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut len: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut prop_val: u32 = 0 as u32;
    '__lbl_done: {
        regulator_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        snprintf((((&raw mut (prop_name))) as *mut u8), (((40 as i32)) as u64), ((b"%s-supply\0".as_ptr()) as *const u8), name);
        regulator_node = of_parse_phandle((((*(dev)).of_node) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (0 as i32));
        if (!(!(regulator_node).is_null())) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: Looking up %s property in node %s failed\0".as_ptr()) as *const u8), ((b"msm_cdc_dt_parse_vreg_info\0".as_ptr()) as *const u8), (((&raw mut (prop_name))) as *mut u8), (*((*(dev)).of_node)).full_name);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(cdc_vreg)).name = name;
        (*(cdc_vreg)).ondemand = is_ond;
        snprintf((((&raw mut (prop_name))) as *mut u8), (((40 as i32)) as u64), ((b"qcom,%s-voltage\0".as_ptr()) as *const u8), name);
        prop = ((of_get_property((((*(dev)).of_node) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
        if (((!(!(prop).is_null()))) || (((((len) as u64)) != ((8 as u64))))) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: %s %s property\n\0".as_ptr()) as *const u8), ((b"msm_cdc_dt_parse_vreg_info\0".as_ptr()) as *const u8), (if !(prop).is_null() { ((b"invalid format\0".as_ptr()) as *mut u8) } else { ((b"no\0".as_ptr()) as *mut u8) }), (((&raw mut (prop_name))) as *mut u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        } else {
            (*(cdc_vreg)).min_uV = ((__be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32))) as i32);
            (*(cdc_vreg)).max_uV = ((__be32_to_cpup(((((prop).wrapping_offset(((1 as i32)) as isize))) as *const u32))) as i32);
        }
        snprintf((((&raw mut (prop_name))) as *mut u8), (((40 as i32)) as u64), ((b"qcom,%s-current\0".as_ptr()) as *const u8), name);
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (rc) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: Looking up %s property in node %s failed\0".as_ptr()) as *const u8), ((b"msm_cdc_dt_parse_vreg_info\0".as_ptr()) as *const u8), (((&raw mut (prop_name))) as *mut u8), (*((*(dev)).of_node)).full_name);
 };
            break '__lbl_done;
        }
        (*(cdc_vreg)).optimum_uA = ((prop_val) as i32);
        snprintf((((&raw mut (prop_name))) as *mut u8), (((40 as i32)) as u64), ((b"qcom,%s-lpm-supported\0".as_ptr()) as *const u8), name);
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (rc) != 0 {
            {  };
            (*(cdc_vreg)).lpm_supported = ((0 as i32)) != 0;
            rc = (0 as i32);
        } else {
            (*(cdc_vreg)).lpm_supported = (prop_val) != 0;
        }
        snprintf((((&raw mut (prop_name))) as *mut u8), (((40 as i32)) as u64), ((b"qcom,%s-rem-supported\0".as_ptr()) as *const u8), name);
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (rc) != 0 {
            {  };
            (*(cdc_vreg)).rem_supported = ((0 as i32)) != 0;
            rc = (0 as i32);
        } else {
            (*(cdc_vreg)).rem_supported = (prop_val) != 0;
        }
        { {
}
_dev_info(((dev) as *const device), ((b"%s: %s: vol=[%d %d]uV, curr=[%d]uA, ond %d lpm %d rem %d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_dt_parse_vreg_info\0".as_ptr()) as *const u8), (*(cdc_vreg)).name, (*(cdc_vreg)).min_uV, (*(cdc_vreg)).max_uV, (*(cdc_vreg)).optimum_uA, (((*(cdc_vreg)).ondemand) as i32), (((*(cdc_vreg)).lpm_supported) as i32), (((*(cdc_vreg)).rem_supported) as i32));
 };
    } // label: done
    return rc;
    0 as i32
}

// source line 98
unsafe extern "C" fn msm_cdc_parse_supplies(mut dev: *mut device, mut cdc_reg: *mut cdc_regulator, mut sup_list: *const u8, mut sup_cnt: i32, mut is_ond: bool) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_done: {
        rc = (0 as i32);
        name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < (sup_cnt))) { break '__kf_loop_1; }
                rc = of_property_read_string_index((((*(dev)).of_node) as *const device_node), sup_list, idx, (((&raw mut (name))) as *mut *const u8));
                if (rc) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: read string %s[%d] error (%d)\n\0".as_ptr()) as *const u8), ((b"msm_cdc_parse_supplies\0".as_ptr()) as *const u8), sup_list, idx, rc);
 };
                    break '__lbl_done;
                }
                {  };
                rc = msm_cdc_dt_parse_vreg_info(dev, ((((cdc_reg).wrapping_offset((idx) as isize))) as *mut cdc_regulator), name, is_ond);
                if (rc) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: parse %s vreg info failed (%d)\n\0".as_ptr()) as *const u8), ((b"msm_cdc_parse_supplies\0".as_ptr()) as *const u8), name, rc);
 };
                    break '__lbl_done;
                }
            }
        }
    } // label: done
    return rc;
    0 as i32
}

// source line 131
unsafe extern "C" fn msm_cdc_check_supply_param(mut dev: *mut device, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32) -> i32 {
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_check_supply_param\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: device is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_check_supply_param\0".as_ptr()) as *const u8)) };
}
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((!(!(cdc_vreg).is_null()))) || (((num_supplies) <= ((0 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_check_supply_param\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: supply check failed: vreg: %pK, num_supplies: %d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_check_supply_param\0".as_ptr()) as *const u8), cdc_vreg, num_supplies);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_is_ondemand_supply(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut supply_name: *mut u8) -> bool {
    let mut rc: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((!(!(supply_name).is_null()))) || ((!(!(supplies).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_is_ondemand_supply\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_is_ondemand_supply\0".as_ptr()) as *const u8)) };
}
 };
        return rc;
    }
    ret = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (ret) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if (((((((*(cdc_vreg).wrapping_offset((i) as isize))).ondemand) as i32)) != 0) && ((!((strcmp(((*(cdc_vreg).wrapping_offset((i) as isize))).name, ((supply_name) as *const u8))) != 0)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return rc;
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_supply_supports_retention_mode(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut supply_name: *mut u8) -> bool {
    let mut rc: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((!(!(supply_name).is_null()))) || ((!(!(supplies).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_supply_supports_retention_mode\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_supply_supports_retention_mode\0".as_ptr()) as *const u8)) };
}
 };
        return rc;
    }
    ret = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (ret) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if (((((((*(cdc_vreg).wrapping_offset((i) as isize))).rem_supported) as i32)) != 0) && ((!((strcmp(((*(cdc_vreg).wrapping_offset((i) as isize))).name, ((supply_name) as *const u8))) != 0)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return rc;
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_check_supply_vote(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut supply_name: *mut u8) -> bool {
    let mut rc: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((!(!(supply_name).is_null()))) || ((!(!(supplies).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_check_supply_vote\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_check_supply_vote\0".as_ptr()) as *const u8)) };
}
 };
        return rc;
    }
    ret = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (ret) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if ((strcmp(((*(cdc_vreg).wrapping_offset((i) as isize))).name, ((supply_name) as *const u8))) != ((0 as i32))) {
                continue '__kf_loop_1;
            }
            return ((*(cdc_vreg).wrapping_offset((i) as isize))).vote;
        }
    }
    return rc;
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_set_supply_min_voltage(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut supply_name: *mut u8, mut vval_min: i32, mut override_min_vol: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (((!(!(supply_name).is_null()))) || ((!(!(supplies).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_set_supply_min_voltage\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_set_supply_min_voltage\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if (!((strcmp(((*(cdc_vreg).wrapping_offset((i) as isize))).name, ((supply_name) as *const u8))) != 0)) {
                if override_min_vol {
                    regulator_set_voltage(((*(supplies).wrapping_offset((i) as isize))).consumer, vval_min, ((*(cdc_vreg).wrapping_offset((i) as isize))).max_uV);
                } else {
                    regulator_set_voltage(((*(supplies).wrapping_offset((i) as isize))).consumer, ((*(cdc_vreg).wrapping_offset((i) as isize))).min_uV, ((*(cdc_vreg).wrapping_offset((i) as isize))).max_uV);
                }
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_disable_ondemand_supply(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut supply_name: *mut u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((!(!(supply_name).is_null()))) || ((!(!(supplies).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_disable_ondemand_supply\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_disable_ondemand_supply\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if (((((((*(cdc_vreg).wrapping_offset((i) as isize))).ondemand) as i32)) != 0) && ((!((strcmp(((*(cdc_vreg).wrapping_offset((i) as isize))).name, ((supply_name) as *const u8))) != 0)))) {
                rc = regulator_disable(((*(supplies).wrapping_offset((i) as isize))).consumer);
                if (rc) != 0 {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_disable_ondemand_supply\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to disable supply %s, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_disable_ondemand_supply\0".as_ptr()) as *const u8), ((*(supplies).wrapping_offset((i) as isize))).supply, rc);
 };
                    }
                }
                ((*(cdc_vreg).wrapping_offset((i) as isize))).vote = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (num_supplies)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_disable_ondemand_supply\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: not able to find supply %s\n\0".as_ptr()) as *const u8), ((b"msm_cdc_disable_ondemand_supply\0".as_ptr()) as *const u8), supply_name);
 };
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_enable_ondemand_supply(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut supply_name: *mut u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((!(!(supply_name).is_null()))) || ((!(!(supplies).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_enable_ondemand_supply\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_ondemand_supply\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if (((((((*(cdc_vreg).wrapping_offset((i) as isize))).ondemand) as i32)) != 0) && ((!((strcmp(((*(cdc_vreg).wrapping_offset((i) as isize))).name, ((supply_name) as *const u8))) != 0)))) {
                rc = regulator_enable(((*(supplies).wrapping_offset((i) as isize))).consumer);
                if (rc) != 0 {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_enable_ondemand_supply\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to enable supply %s, rc: %d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_ondemand_supply\0".as_ptr()) as *const u8), ((*(supplies).wrapping_offset((i) as isize))).supply, rc);
 };
                    }
                }
                ((*(cdc_vreg).wrapping_offset((i) as isize))).vote = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (num_supplies)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_enable_ondemand_supply\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: not able to find supply %s\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_ondemand_supply\0".as_ptr()) as *const u8), supply_name);
 };
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_set_supplies_lpm_mode(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut flag: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (!(!(supplies).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_set_supplies_lpm_mode\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: supplies is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_set_supplies_lpm_mode\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if ((*(cdc_vreg).wrapping_offset((i) as isize))).lpm_supported {
                rc = regulator_set_load(((*(supplies).wrapping_offset((i) as isize))).consumer, (if (((flag) as i32)) != 0 { (0 as i32) } else { ((*(cdc_vreg).wrapping_offset((i) as isize))).optimum_uA }));
                if (rc) != 0 {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_set_supplies_lpm_mode\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to set supply %s to %s, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_set_supplies_lpm_mode\0".as_ptr()) as *const u8), ((*(supplies).wrapping_offset((i) as isize))).supply, (if (((flag) as i32)) != 0 { ((b"LPM\0".as_ptr()) as *mut u8) } else { ((b"NOM\0".as_ptr()) as *mut u8) }), rc);
 };
                    }
                } else {
                    {  };
                }
            }
        }
    }
    return rc;
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_disable_static_supplies(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((((!(!(dev).is_null()))) || ((!(!(supplies).is_null()))))) || ((!(!(cdc_vreg).is_null())))) {
        { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_disable_static_supplies\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if ((*(cdc_vreg).wrapping_offset((i) as isize))).ondemand {
                continue '__kf_loop_1;
            }
            rc = regulator_disable(((*(supplies).wrapping_offset((i) as isize))).consumer);
            if (rc) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to disable supply %s, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_disable_static_supplies\0".as_ptr()) as *const u8), ((*(supplies).wrapping_offset((i) as isize))).supply, rc);
 };
            } else {
                ((*(cdc_vreg).wrapping_offset((i) as isize))).vote = ((0 as i32)) != 0;
                {  };
            }
        }
    }
    return rc;
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_release_supplies(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (((((!(!(dev).is_null()))) || ((!(!(supplies).is_null()))))) || ((!(!(cdc_vreg).is_null())))) {
        { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_release_supplies\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (rc) != 0 {
        return rc;
    }
    msm_cdc_disable_static_supplies(dev, supplies, cdc_vreg, num_supplies);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if ((regulator_count_voltages(((*(supplies).wrapping_offset((i) as isize))).consumer)) < ((0 as i32))) {
                continue '__kf_loop_1;
            }
            regulator_set_voltage(((*(supplies).wrapping_offset((i) as isize))).consumer, (0 as i32), ((*(cdc_vreg).wrapping_offset((i) as isize))).max_uV);
            regulator_set_load(((*(supplies).wrapping_offset((i) as isize))).consumer, (0 as i32));
        }
    }
    return rc;
}

// source line 582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_enable_static_supplies(mut dev: *mut device, mut supplies: *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((((!(!(dev).is_null()))) || ((!(!(supplies).is_null()))))) || ((!(!(cdc_vreg).is_null())))) {
        { {
}
_printk(((b"\x013%s: either dev or supplies or cdc_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_static_supplies\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_supplies))) { break '__kf_loop_1; }
            if ((*(cdc_vreg).wrapping_offset((i) as isize))).ondemand {
                continue '__kf_loop_1;
            }
            rc = regulator_enable(((*(supplies).wrapping_offset((i) as isize))).consumer);
            if (rc) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to enable supply %s, rc: %d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_static_supplies\0".as_ptr()) as *const u8), ((*(supplies).wrapping_offset((i) as isize))).supply, rc);
 };
                break '__kf_loop_1;
            }
            ((*(cdc_vreg).wrapping_offset((i) as isize))).vote = ((1 as i32)) != 0;
        }
    }
    if (rc) != 0 {
        '__kf_loop_2: while ({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }) != 0 {
            if ((*(cdc_vreg).wrapping_offset((i) as isize))).ondemand {
                continue '__kf_loop_2;
            }
            if ((regulator_disable(((*(supplies).wrapping_offset((i) as isize))).consumer)) == ((0 as i32))) {
                ((*(cdc_vreg).wrapping_offset((i) as isize))).vote = ((0 as i32)) != 0;
            } else {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to disable supply %s during unwind\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_static_supplies\0".as_ptr()) as *const u8), ((*(supplies).wrapping_offset((i) as isize))).supply);
 };
            }
        }
    }
    return rc;
}

// source line 640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_init_supplies(mut dev: *mut device, mut supplies: *mut *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32) -> i32 {
    return msm_cdc_init_supplies_v2(dev, supplies, cdc_vreg, num_supplies, (0 as u32));
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_init_supplies_v2(mut dev: *mut device, mut supplies: *mut *mut regulator_bulk_data, mut cdc_vreg: *mut cdc_regulator, mut num_supplies: i32, mut vote_regulator_on_demand: u32) -> i32 {
    let mut vsup: *mut regulator_bulk_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_bulk_data);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_err_supply: {
        if (((!(!(dev).is_null()))) || ((!(!(cdc_vreg).is_null())))) {
            { {
}
_printk(((b"\x013%s: device pointer or dce_vreg is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_init_supplies_v2\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = msm_cdc_check_supply_param(dev, cdc_vreg, num_supplies);
        if (rc) != 0 {
            return rc;
        }
        vsup = ((devm_kcalloc(dev, ((num_supplies) as u64), (24u64), (3264 as u32))) as *mut regulator_bulk_data);
        if (!(!(vsup).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_supplies))) { break '__kf_loop_1; }
                if (!(!(((*(cdc_vreg).wrapping_offset((i) as isize))).name).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: supply name not defined\n\0".as_ptr()) as *const u8), ((b"msm_cdc_init_supplies_v2\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_supply;
                }
                ((*(vsup).wrapping_offset((i) as isize))).supply = ((*(cdc_vreg).wrapping_offset((i) as isize))).name;
            }
        }
        rc = devm_regulator_bulk_get(dev, num_supplies, vsup);
        if (rc) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to get supplies (%d)\n\0".as_ptr()) as *const u8), ((b"msm_cdc_init_supplies_v2\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err_supply;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_supplies))) { break '__kf_loop_2; }
                if ((regulator_count_voltages(((*(vsup).wrapping_offset((i) as isize))).consumer)) < ((0 as i32))) {
                    continue '__kf_loop_2;
                }
                if (((((((*(cdc_vreg).wrapping_offset((i) as isize))).ondemand) as i32)) != 0) && ((vote_regulator_on_demand) != 0)) {
                    continue '__kf_loop_2;
                }
                ((*(cdc_vreg).wrapping_offset((i) as isize))).regulator = ((*(vsup).wrapping_offset((i) as isize))).consumer;
                rc = regulator_set_voltage(((*(vsup).wrapping_offset((i) as isize))).consumer, ((*(cdc_vreg).wrapping_offset((i) as isize))).min_uV, ((*(cdc_vreg).wrapping_offset((i) as isize))).max_uV);
                if (rc) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: set regulator voltage failed for %s, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_init_supplies_v2\0".as_ptr()) as *const u8), ((*(vsup).wrapping_offset((i) as isize))).supply, rc);
 };
                    break '__lbl_err_supply;
                }
                rc = regulator_set_load(((*(vsup).wrapping_offset((i) as isize))).consumer, ((*(cdc_vreg).wrapping_offset((i) as isize))).optimum_uA);
                if ((rc) < ((0 as i32))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: set regulator optimum mode failed for %s, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_init_supplies_v2\0".as_ptr()) as *const u8), ((*(vsup).wrapping_offset((i) as isize))).supply, rc);
 };
                    break '__lbl_err_supply;
                }
            }
        }
        (*(supplies)) = vsup;
        return (0 as i32);
    } // label: err_supply
    return rc;
    0 as i32
}

// source line 753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_get_power_supplies(mut dev: *mut device, mut cdc_vreg: *mut *mut cdc_regulator, mut total_num_supplies: *mut i32) -> i32 {
    let mut static_prop_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ond_prop_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cp_prop_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut static_sup_cnt: i32 = 0 as i32;
    let mut ond_sup_cnt: i32 = 0 as i32;
    let mut cp_sup_cnt: i32 = 0 as i32;
    let mut num_supplies: i32 = 0 as i32;
    let mut cdc_reg: *mut cdc_regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdc_regulator);
    let mut rc: i32 = 0 as i32;
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err_mem_alloc: {
        '__lbl_err_supply_cnt: {
            '__lbl_err_sup: {
                static_prop_name = ((b"qcom,cdc-static-supplies\0".as_ptr()) as *const u8);
                ond_prop_name = ((b"qcom,cdc-on-demand-supplies\0".as_ptr()) as *const u8);
                cp_prop_name = ((b"qcom,cdc-cp-supplies\0".as_ptr()) as *const u8);
                static_sup_cnt = (0 as i32);
                ond_sup_cnt = (0 as i32);
                cp_sup_cnt = (0 as i32);
                num_supplies = (0 as i32);
                if (!(!(dev).is_null())) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: device pointer is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8)) };
}
 };
                    return ((22 as i32)).wrapping_neg();
                }
                static_sup_cnt = of_property_count_strings((((*(dev)).of_node) as *const device_node), static_prop_name);
                if ((static_sup_cnt) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: Failed to get static supplies(%d)\n\0".as_ptr()) as *const u8), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8), static_sup_cnt);
 };
                        }
                    }
                    rc = static_sup_cnt;
                    break '__lbl_err_supply_cnt;
                }
                ond_sup_cnt = of_property_count_strings((((*(dev)).of_node) as *const device_node), ond_prop_name);
                if ((ond_sup_cnt) < ((0 as i32))) {
                    ond_sup_cnt = (0 as i32);
                }
                cp_sup_cnt = of_property_count_strings((((*(dev)).of_node) as *const device_node), cp_prop_name);
                if ((cp_sup_cnt) < ((0 as i32))) {
                    cp_sup_cnt = (0 as i32);
                }
                num_supplies = ((((static_sup_cnt).wrapping_add(ond_sup_cnt))).wrapping_add(cp_sup_cnt));
                if ((num_supplies) <= ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: supply count is 0 or negative\n\0".as_ptr()) as *const u8), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_supply_cnt;
                }
                cdc_reg = ((devm_kcalloc(dev, ((num_supplies) as u64), (32u64), (3264 as u32))) as *mut cdc_regulator);
                if (!(!(cdc_reg).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_mem_alloc;
                }
                rc = msm_cdc_parse_supplies(dev, cdc_reg, static_prop_name, static_sup_cnt, ((0 as i32)) != 0);
                if (rc) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to parse static supplies(%d)\n\0".as_ptr()) as *const u8), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    break '__lbl_err_sup;
                }
                rc = msm_cdc_parse_supplies(dev, ((((cdc_reg).wrapping_offset((static_sup_cnt) as isize))) as *mut cdc_regulator), ond_prop_name, ond_sup_cnt, ((1 as i32)) != 0);
                if (rc) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to parse demand supplies(%d)\n\0".as_ptr()) as *const u8), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    break '__lbl_err_sup;
                }
                rc = msm_cdc_parse_supplies(dev, ((((cdc_reg).wrapping_offset((((static_sup_cnt).wrapping_add(ond_sup_cnt))) as isize))) as *mut cdc_regulator), cp_prop_name, cp_sup_cnt, ((1 as i32)) != 0);
                if (rc) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to parse cp supplies(%d)\n\0".as_ptr()) as *const u8), ((b"msm_cdc_get_power_supplies\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    break '__lbl_err_sup;
                }
                (*(cdc_vreg)) = cdc_reg;
                (*(total_num_supplies)) = num_supplies;
                return (0 as i32);
            } // label: err_sup
        } // label: err_supply_cnt
    } // label: err_mem_alloc
    return rc;
    0 as i32
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_init_wcd_supply(mut np: *mut device_node, mut name: *const u8, mut cdc_supply: *mut cdc_wcd_supply) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    if (((!(!(np).is_null()))) || ((!(!(cdc_supply).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    pdev = of_find_device_by_node(np);
    if (!(!(pdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(cdc_supply)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(cdc_supply)).name = name;
    (*(cdc_supply)).component = snd_soc_component_lookup((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    return (0 as i32);
}

// source line 880
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_enable_wcd_supply(mut cdc_supply: *mut cdc_wcd_supply, mut enable: bool) -> i32 {
    let mut component: *mut snd_soc_component = (*(cdc_supply)).component;
    let mut rc: i32 = 0 as i32;
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_enable_wcd_supply\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Component memory is NULL\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_wcd_supply\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        rc = snd_soc_dapm_force_enable_pin(snd_soc_component_to_dapm(component), (*(cdc_supply)).name);
    } else {
        rc = snd_soc_dapm_disable_pin(snd_soc_component_to_dapm(component), (*(cdc_supply)).name);
    }
    if (!((rc) != 0)) {
        snd_soc_dapm_sync(snd_soc_component_to_dapm(component));
    } else {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_enable_wcd_supply\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: micbias %s force %s pin failed\n\0".as_ptr()) as *const u8), ((b"msm_cdc_enable_wcd_supply\0".as_ptr()) as *const u8), (*(cdc_supply)).name, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }));
 };
        }
    }
    return rc;
}

