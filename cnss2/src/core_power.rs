// ===========================================================================
// LAYER 1: Module Core Logic — power
// Source: qcom/opensource/wlan/platform/cnss2/power.c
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
    pub static mut cnss_vreg_list: [cnss_vreg_cfg; 21] = unsafe { { let mut __init: [cnss_vreg_cfg; 21] = core::mem::zeroed();
__init[0].name = ((b"vdd-wlan-m2\0".as_ptr()) as *const u8);
__init[0].min_uv = (((3300000 as i32)) as u32);
__init[0].max_uv = (((3300000 as i32)) as u32);
__init[0].load_ua = (0 as u32);
__init[0].delay_us = (0 as u32);
__init[0].need_unvote = (0 as u32);
__init[1].name = ((b"vdd-wlan-core\0".as_ptr()) as *const u8);
__init[1].min_uv = (((1300000 as i32)) as u32);
__init[1].max_uv = (((1300000 as i32)) as u32);
__init[1].load_ua = (0 as u32);
__init[1].delay_us = (0 as u32);
__init[1].need_unvote = (0 as u32);
__init[2].name = ((b"vdd-wlan-io\0".as_ptr()) as *const u8);
__init[2].min_uv = (((1800000 as i32)) as u32);
__init[2].max_uv = (((1800000 as i32)) as u32);
__init[2].load_ua = (0 as u32);
__init[2].delay_us = (0 as u32);
__init[2].need_unvote = (0 as u32);
__init[3].name = ((b"vdd-wlan-io12\0".as_ptr()) as *const u8);
__init[3].min_uv = (((1200000 as i32)) as u32);
__init[3].max_uv = (((1200000 as i32)) as u32);
__init[3].load_ua = (0 as u32);
__init[3].delay_us = (0 as u32);
__init[3].need_unvote = (0 as u32);
__init[4].name = ((b"vdd-wlan-ant-share\0".as_ptr()) as *const u8);
__init[4].min_uv = (((1800000 as i32)) as u32);
__init[4].max_uv = (((1800000 as i32)) as u32);
__init[4].load_ua = (0 as u32);
__init[4].delay_us = (0 as u32);
__init[4].need_unvote = (0 as u32);
__init[5].name = ((b"vdd-wlan-xtal-aon\0".as_ptr()) as *const u8);
__init[5].min_uv = (0 as u32);
__init[5].max_uv = (0 as u32);
__init[5].load_ua = (0 as u32);
__init[5].delay_us = (0 as u32);
__init[5].need_unvote = (0 as u32);
__init[6].name = ((b"vdd-wlan-xtal\0".as_ptr()) as *const u8);
__init[6].min_uv = (((1800000 as i32)) as u32);
__init[6].max_uv = (((1800000 as i32)) as u32);
__init[6].load_ua = (0 as u32);
__init[6].delay_us = (((2 as i32)) as u32);
__init[6].need_unvote = (0 as u32);
__init[7].name = ((b"vdd-wlan\0".as_ptr()) as *const u8);
__init[7].min_uv = (0 as u32);
__init[7].max_uv = (0 as u32);
__init[7].load_ua = (0 as u32);
__init[7].delay_us = (0 as u32);
__init[7].need_unvote = (0 as u32);
__init[8].name = ((b"vdd-wlan-ctrl1\0".as_ptr()) as *const u8);
__init[8].min_uv = (0 as u32);
__init[8].max_uv = (0 as u32);
__init[8].load_ua = (0 as u32);
__init[8].delay_us = (0 as u32);
__init[8].need_unvote = (0 as u32);
__init[9].name = ((b"vdd-wlan-ctrl2\0".as_ptr()) as *const u8);
__init[9].min_uv = (0 as u32);
__init[9].max_uv = (0 as u32);
__init[9].load_ua = (0 as u32);
__init[9].delay_us = (0 as u32);
__init[9].need_unvote = (0 as u32);
__init[10].name = ((b"vdd-wlan-sp2t\0".as_ptr()) as *const u8);
__init[10].min_uv = (((2700000 as i32)) as u32);
__init[10].max_uv = (((2700000 as i32)) as u32);
__init[10].load_ua = (0 as u32);
__init[10].delay_us = (0 as u32);
__init[10].need_unvote = (0 as u32);
__init[11].name = ((b"wlan-ant-switch\0".as_ptr()) as *const u8);
__init[11].min_uv = (((1800000 as i32)) as u32);
__init[11].max_uv = (((1800000 as i32)) as u32);
__init[11].load_ua = (0 as u32);
__init[11].delay_us = (0 as u32);
__init[11].need_unvote = (0 as u32);
__init[12].name = ((b"wlan-soc-swreg\0".as_ptr()) as *const u8);
__init[12].min_uv = (((1200000 as i32)) as u32);
__init[12].max_uv = (((1200000 as i32)) as u32);
__init[12].load_ua = (0 as u32);
__init[12].delay_us = (0 as u32);
__init[12].need_unvote = (0 as u32);
__init[13].name = ((b"vdd-wlan-aon\0".as_ptr()) as *const u8);
__init[13].min_uv = (((950000 as i32)) as u32);
__init[13].max_uv = (((950000 as i32)) as u32);
__init[13].load_ua = (0 as u32);
__init[13].delay_us = (0 as u32);
__init[13].need_unvote = (0 as u32);
__init[14].name = ((b"vdd-wlan-dig\0".as_ptr()) as *const u8);
__init[14].min_uv = (((950000 as i32)) as u32);
__init[14].max_uv = (((952000 as i32)) as u32);
__init[14].load_ua = (0 as u32);
__init[14].delay_us = (0 as u32);
__init[14].need_unvote = (0 as u32);
__init[15].name = ((b"vdd-wlan-rfa1\0".as_ptr()) as *const u8);
__init[15].min_uv = (((1900000 as i32)) as u32);
__init[15].max_uv = (((1900000 as i32)) as u32);
__init[15].load_ua = (0 as u32);
__init[15].delay_us = (0 as u32);
__init[15].need_unvote = (0 as u32);
__init[16].name = ((b"vdd-wlan-rfa2\0".as_ptr()) as *const u8);
__init[16].min_uv = (((1350000 as i32)) as u32);
__init[16].max_uv = (((1350000 as i32)) as u32);
__init[16].load_ua = (0 as u32);
__init[16].delay_us = (0 as u32);
__init[16].need_unvote = (0 as u32);
__init[17].name = ((b"vdd-wlan-rfa3\0".as_ptr()) as *const u8);
__init[17].min_uv = (((1900000 as i32)) as u32);
__init[17].max_uv = (((1900000 as i32)) as u32);
__init[17].load_ua = (((450000 as i32)) as u32);
__init[17].delay_us = (0 as u32);
__init[17].need_unvote = (0 as u32);
__init[18].name = ((b"alt-sleep-clk\0".as_ptr()) as *const u8);
__init[18].min_uv = (0 as u32);
__init[18].max_uv = (0 as u32);
__init[18].load_ua = (0 as u32);
__init[18].delay_us = (0 as u32);
__init[18].need_unvote = (0 as u32);
__init[19].name = ((b"vdd-wlan-en\0".as_ptr()) as *const u8);
__init[19].min_uv = (0 as u32);
__init[19].max_uv = (0 as u32);
__init[19].load_ua = (0 as u32);
__init[19].delay_us = (((10 as i32)) as u32);
__init[19].need_unvote = (0 as u32);
__init[20].name = ((b"vdd-wlan-cx\0".as_ptr()) as *const u8);
__init[20].min_uv = (((892000 as i32)) as u32);
__init[20].max_uv = (((1000000 as i32)) as u32);
__init[20].load_ua = (0 as u32);
__init[20].delay_us = (0 as u32);
__init[20].need_unvote = (0 as u32);
__init } };
    pub static mut cnss_clk_list: [cnss_clk_cfg; 1] = unsafe { { let mut __init: [cnss_clk_cfg; 1] = core::mem::zeroed();
__init[0].name = ((b"rf_clk\0".as_ptr()) as *const u8);
__init[0].freq = (0 as u32);
__init[0].required = (0 as u32);
__init } };
}
use __globals::cnss_vreg_list;
use __globals::cnss_clk_list;

// source line 144
unsafe extern "C" fn cnss_get_vreg_single(mut plat_priv: *mut cnss_plat_data, mut vreg: *mut cnss_vreg_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut reg: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    let mut prop: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut prop_name: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: i32 = 0 as i32;
    let mut dt_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    dt_node = (if !((*(plat_priv)).dev_node).is_null() { (*(plat_priv)).dev_node } else { (*(dev)).of_node });
    reg = devm_regulator_get_optional(dev, ((*(vreg)).cfg).name);
    if __kforge_is_err(((reg) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((reg) as *const core::ffi::c_void))) as i32);
        if ((ret) == (((19 as i32)).wrapping_neg())) {
            return ret;
        } else {
            if ((ret) == (((517 as i32)).wrapping_neg())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg_single\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"EPROBE_DEFER for regulator: %s\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get regulator %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
            }
        }
        return ret;
    }
    (*(vreg)).reg = reg;
    snprintf((((&raw mut (prop_name))) as *mut u8), (((32 as i32)) as u64), ((b"qcom,%s-config\0".as_ptr()) as *const u8), ((*(vreg)).cfg).name);
    prop = ((of_get_property(((dt_node) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
    if (((!(!(prop).is_null()))) || (((((len) as u64)) != ((20 as u64))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Property %s %s, use default\n\0".as_ptr()) as *mut u8), (((&raw mut (prop_name))) as *mut u8), (if !(prop).is_null() { ((b"invalid format\0".as_ptr()) as *mut u8) } else { ((b"doesn't exist\0".as_ptr()) as *mut u8) }));
    } else {
        ((*(vreg)).cfg).min_uv = __be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32));
        ((*(vreg)).cfg).max_uv = __be32_to_cpup(((((prop).wrapping_offset(((1 as i32)) as isize))) as *const u32));
        ((*(vreg)).cfg).load_ua = __be32_to_cpup(((((prop).wrapping_offset(((2 as i32)) as isize))) as *const u32));
        ((*(vreg)).cfg).delay_us = __be32_to_cpup(((((prop).wrapping_offset(((3 as i32)) as isize))) as *const u32));
        ((*(vreg)).cfg).need_unvote = __be32_to_cpup(((((prop).wrapping_offset(((4 as i32)) as isize))) as *const u32));
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Got regulator: %s, min_uv: %u, max_uv: %u, load_ua: %u, delay_us: %u, need_unvote: %u\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).min_uv, ((*(vreg)).cfg).max_uv, ((*(vreg)).cfg).load_ua, ((*(vreg)).cfg).delay_us, ((*(vreg)).cfg).need_unvote);
    return (0 as i32);
}

// source line 197
unsafe extern "C" fn cnss_put_vreg_single(mut plat_priv: *mut cnss_plat_data, mut vreg: *mut cnss_vreg_info) {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_put_vreg_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Put regulator: %s\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
    devm_regulator_put((*(vreg)).reg);
    devm_kfree(dev, ((vreg) as *const core::ffi::c_void));
}

// source line 207
unsafe extern "C" fn cnss_vreg_on_single(mut vreg: *mut cnss_vreg_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if ((*(vreg)).enabled) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_on_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Regulator %s is already enabled\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
            return (0 as i32);
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_on_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Regulator %s is being enabled\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
        if ((((((*(vreg)).cfg).min_uv) != ((0 as u32)))) && (((((*(vreg)).cfg).max_uv) != ((0 as u32))))) {
            ret = regulator_set_voltage((*(vreg)).reg, ((((*(vreg)).cfg).min_uv) as i32), ((((*(vreg)).cfg).max_uv) as i32));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_on_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set voltage for regulator %s, min_uv: %u, max_uv: %u, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).min_uv, ((*(vreg)).cfg).max_uv, ret);
                break '__lbl_out;
            }
        }
        if (((*(vreg)).cfg).load_ua) != 0 {
            ret = regulator_set_load((*(vreg)).reg, ((((*(vreg)).cfg).load_ua) as i32));
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_on_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set load for regulator %s, load: %u, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ((*(vreg)).cfg).load_ua, ret);
                break '__lbl_out;
            }
        }
        if (((*(vreg)).cfg).delay_us) != 0 {
            udelay(((((*(vreg)).cfg).delay_us) as u64));
        }
        ret = regulator_enable((*(vreg)).reg);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_on_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable regulator %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
            break '__lbl_out;
        }
        (*(vreg)).enabled = (((1 as i32)) as u32);
    } // label: out
    return ret;
    0 as i32
}

// source line 259
unsafe extern "C" fn cnss_vreg_unvote_single(mut vreg: *mut cnss_vreg_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(((*(vreg)).enabled) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_unvote_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Regulator %s is already disabled\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
        return (0 as i32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_unvote_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Removing vote for Regulator %s\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
    if (((*(vreg)).cfg).load_ua) != 0 {
        ret = regulator_set_load((*(vreg)).reg, (0 as i32));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_unvote_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set load for regulator %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    if ((((((*(vreg)).cfg).min_uv) != ((0 as u32)))) && (((((*(vreg)).cfg).max_uv) != ((0 as u32))))) {
        ret = regulator_set_voltage((*(vreg)).reg, (0 as i32), ((((*(vreg)).cfg).max_uv) as i32));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_unvote_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set voltage for regulator %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    return ret;
}

// source line 289
unsafe extern "C" fn cnss_vreg_off_single(mut vreg: *mut cnss_vreg_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(((*(vreg)).enabled) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_off_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Regulator %s is already disabled\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
        return (0 as i32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_off_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Regulator %s is being disabled\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name);
    ret = regulator_disable((*(vreg)).reg);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_off_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to disable regulator %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
    }
    if (((*(vreg)).cfg).load_ua) != 0 {
        ret = regulator_set_load((*(vreg)).reg, (0 as i32));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_off_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set load for regulator %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    if ((((((*(vreg)).cfg).min_uv) != ((0 as u32)))) && (((((*(vreg)).cfg).max_uv) != ((0 as u32))))) {
        ret = regulator_set_voltage((*(vreg)).reg, (0 as i32), ((((*(vreg)).cfg).max_uv) as i32));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_off_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set voltage for regulator %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(vreg)).cfg).name, ret);
        }
    }
    (*(vreg)).enabled = (0 as u32);
    return ret;
}

// source line 326
unsafe extern "C" fn get_vreg_list(mut vreg_list_size: *mut u32, mut r#type: u32) -> *mut cnss_vreg_cfg {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            (*(vreg_list_size)) = (((21 as u64)) as u32);
            return (((&raw mut (cnss_vreg_list))) as *mut cnss_vreg_cfg);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"get_vreg_list\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported vreg type 0x%x\n\0".as_ptr()) as *mut u8), r#type);
            (*(vreg_list_size)) = (0 as u32);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_cfg);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_cfg)
}

// source line 352
unsafe extern "C" fn cnss_get_vreg(mut plat_priv: *mut cnss_plat_data, mut vreg_list: *mut list_head, mut vreg_cfg: *mut cnss_vreg_cfg, mut vreg_list_size: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut vreg: *mut cnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_info);
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    let mut id_n: i32 = 0 as i32;
    let mut dt_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (((!((list_empty(((vreg_list) as *const list_head))) != 0))) && ((((*(plat_priv)).dt_type) != ((((2 as i32)) as u32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Vregs have already been updated\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    dt_node = (if !((*(plat_priv)).dev_node).is_null() { (*(plat_priv)).dev_node } else { (*(dev)).of_node });
    if (((*(plat_priv)).dt_type) == ((((2 as i32)) as u32))) {
        id_n = of_property_count_strings(((dt_node) as *const device_node), ((b"wlan_vregs\0".as_ptr()) as *const u8));
        if ((id_n) <= ((0 as i32))) {
            if ((((id_n) == (((61 as i32)).wrapping_neg()))) || (((id_n) == (((22 as i32)).wrapping_neg())))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"No additional vregs for: %s:%lx\n\0".as_ptr()) as *mut u8), (*(dt_node)).name, (*(plat_priv)).device_id);
                return (1 as i32);
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"property %s is invalid: %s:%lx\n\0".as_ptr()) as *mut u8), ((b"wlan_vregs\0".as_ptr()) as *mut u8), (*(dt_node)).name, (*(plat_priv)).device_id);
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        id_n = ((vreg_list_size) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (id_n))) { break '__kf_loop_1; }
            vreg = ((devm_kzalloc(dev, (64u64), (3264 as u32))) as *mut cnss_vreg_info);
            if (!(!(vreg).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            if (((*(plat_priv)).dt_type) == ((((2 as i32)) as u32))) {
                ret = of_property_read_string_index(((dt_node) as *const device_node), ((b"wlan_vregs\0".as_ptr()) as *const u8), i, (((&raw mut ((*(vreg)).cfg).name)) as *mut *const u8));
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to read vreg ids\n\0".as_ptr()) as *mut u8));
                    return ret;
                }
            } else {
                memcpy((((((&raw mut (*(vreg)).cfg)) as *mut cnss_vreg_cfg)) as *mut core::ffi::c_void), ((((((vreg_cfg).wrapping_offset((i) as isize))) as *mut cnss_vreg_cfg)) as *const core::ffi::c_void), (32u64));
            }
            ret = cnss_get_vreg_single(plat_priv, vreg);
            if ((ret) != ((0 as i32))) {
                if ((ret) == (((19 as i32)).wrapping_neg())) {
                    devm_kfree(dev, ((vreg) as *const core::ffi::c_void));
                    continue '__kf_loop_1;
                } else {
                    devm_kfree(dev, ((vreg) as *const core::ffi::c_void));
                    return ret;
                }
            }
            list_add_tail((((&raw mut (*(vreg)).list)) as *mut list_head), vreg_list);
        }
    }
    return (0 as i32);
}

// source line 429
unsafe extern "C" fn cnss_put_vreg(mut plat_priv: *mut cnss_plat_data, mut vreg_list: *mut list_head) {
    let mut vreg: *mut cnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_info);
    '__kf_loop_1: while (!((list_empty(((vreg_list) as *const list_head))) != 0)) {
        vreg = { {
}
((((((((*(vreg_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) };
        list_del((((&raw mut (*(vreg)).list)) as *mut list_head));
        if IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void)) {
            continue '__kf_loop_1;
        }
        cnss_put_vreg_single(plat_priv, vreg);
    }
}

// source line 444
unsafe extern "C" fn cnss_is_cx_rail(mut vreg: *mut cnss_vreg_info) -> i32 {
    return ((((strcmp(((*(vreg)).cfg).name, ((b"vdd-wlan-cx\0".as_ptr()) as *const u8))) == ((0 as i32)))) as i32);
}

// source line 449
unsafe extern "C" fn cnss_vreg_on(mut plat_priv: *mut cnss_plat_data, mut vreg_list: *mut list_head) -> i32 {
    let mut vreg: *mut cnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_info);
    let mut ret: i32 = (0 as i32);
    {
        vreg = { {
}
((((((((*(vreg_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cnss_vreg_info = { {
}
(((((((((*(vreg)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            if (((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64)))) && ((cnss_is_cx_rail(vreg)) != 0)) {
                continue '__kf_loop_1;
            }
            ret = cnss_vreg_on_single(vreg);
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
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cnss_vreg_info = { {
}
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (((((IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void))) as i32)) != 0) || ((!(((*(vreg)).enabled) != 0)))) {
                continue '__kf_loop_2;
            }
            cnss_vreg_off_single(vreg);
        }
    }
    return ret;
}

// source line 480
unsafe extern "C" fn cnss_vreg_off(mut plat_priv: *mut cnss_plat_data, mut vreg_list: *mut list_head) -> i32 {
    let mut vreg: *mut cnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_info);
    {
        vreg = { {
}
((((((((*(vreg_list)).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cnss_vreg_info = { {
}
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            if (((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64)))) && ((cnss_is_cx_rail(vreg)) != 0)) {
                continue '__kf_loop_1;
            }
            cnss_vreg_off_single(vreg);
        }
    }
    return (0 as i32);
}

// source line 499
unsafe extern "C" fn cnss_vreg_unvote(mut plat_priv: *mut cnss_plat_data, mut vreg_list: *mut list_head) -> i32 {
    let mut vreg: *mut cnss_vreg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_info);
    if (((*(plat_priv)).pwr_ctrl_mode) != ((0 as u32))) {
        return (0 as i32);
    }
    {
        vreg = { {
}
((((((((*(vreg_list)).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cnss_vreg_info = { {
}
(((((((((*(vreg)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_vreg_info) }; vreg = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vreg)).list)) as *mut list_head)) as *const list_head), ((vreg_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(vreg)).reg) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            if (((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64)))) && ((cnss_is_cx_rail(vreg)) != 0)) {
                continue '__kf_loop_1;
            }
            if (((*(vreg)).cfg).need_unvote) != 0 {
                cnss_vreg_unvote_single(vreg);
            }
        }
    }
    return (0 as i32);
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_vreg_type(mut plat_priv: *mut cnss_plat_data, mut r#type: u32) -> i32 {
    let mut vreg_cfg: *mut cnss_vreg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_vreg_cfg);
    let mut vreg_list_size: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    vreg_cfg = get_vreg_list((((&raw mut (vreg_list_size))) as *mut u32), r#type);
    if (!(!(vreg_cfg).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = cnss_get_vreg(plat_priv, (((&raw mut (*(plat_priv)).vreg_list)) as *mut list_head), vreg_cfg, vreg_list_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_vreg_type\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported vreg type 0x%x\n\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_put_vreg_type(mut plat_priv: *mut cnss_plat_data, mut r#type: u32) {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            cnss_put_vreg(plat_priv, (((&raw mut (*(plat_priv)).vreg_list)) as *mut list_head));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_vreg_on_type(mut plat_priv: *mut cnss_plat_data, mut r#type: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = cnss_vreg_on(plat_priv, (((&raw mut (*(plat_priv)).vreg_list)) as *mut list_head));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_on_type\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported vreg type 0x%x\n\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_vreg_off_type(mut plat_priv: *mut cnss_plat_data, mut r#type: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = cnss_vreg_off(plat_priv, (((&raw mut (*(plat_priv)).vreg_list)) as *mut list_head));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_off_type\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported vreg type 0x%x\n\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_vreg_unvote_type(mut plat_priv: *mut cnss_plat_data, mut r#type: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = cnss_vreg_unvote(plat_priv, (((&raw mut (*(plat_priv)).vreg_list)) as *mut list_head));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_vreg_unvote_type\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported vreg type 0x%x\n\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 610
unsafe extern "C" fn cnss_get_clk_single(mut plat_priv: *mut cnss_plat_data, mut clk_info: *mut cnss_clk_info) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut ret: i32 = 0 as i32;
    clk = devm_clk_get(dev, ((*(clk_info)).cfg).name);
    if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((clk) as *const core::ffi::c_void))) as i32);
        if (((*(clk_info)).cfg).required) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_clk_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get clock %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ret);
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_clk_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to get optional clock %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ret);
        }
        return ret;
    }
    (*(clk_info)).clk = clk;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_clk_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Got clock: %s, freq: %u\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ((*(clk_info)).cfg).freq);
    return (0 as i32);
}

// source line 636
unsafe extern "C" fn cnss_put_clk_single(mut plat_priv: *mut cnss_plat_data, mut clk_info: *mut cnss_clk_info) {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_put_clk_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Put clock: %s\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name);
    devm_clk_put(dev, (*(clk_info)).clk);
}

// source line 645
unsafe extern "C" fn cnss_clk_on_single(mut clk_info: *mut cnss_clk_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((*(clk_info)).enabled) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_clk_on_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Clock %s is already enabled\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name);
        return (0 as i32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_clk_on_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Clock %s is being enabled\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name);
    if (((*(clk_info)).cfg).freq) != 0 {
        ret = clk_set_rate((*(clk_info)).clk, ((((*(clk_info)).cfg).freq) as u64));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_clk_on_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set frequency %u for clock %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).freq, ((*(clk_info)).cfg).name, ret);
            return ret;
        }
    }
    ret = clk_prepare_enable((*(clk_info)).clk);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_clk_on_single\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable clock %s, err = %d\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name, ret);
        return ret;
    }
    (*(clk_info)).enabled = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 679
unsafe extern "C" fn cnss_clk_off_single(mut clk_info: *mut cnss_clk_info) -> i32 {
    if (!(((*(clk_info)).enabled) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_clk_off_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Clock %s is already disabled\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name);
        return (0 as i32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_clk_off_single\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Clock %s is being disabled\n\0".as_ptr()) as *mut u8), ((*(clk_info)).cfg).name);
    clk_disable_unprepare((*(clk_info)).clk);
    (*(clk_info)).enabled = (0 as u32);
    return (0 as i32);
}

// source line 695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_clk(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut clk_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut clk_info: *mut cnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_clk_info);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_cleanup: {
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
        clk_list = (((&raw mut (*(plat_priv)).clk_list)) as *mut list_head);
        if (!((list_empty(((clk_list) as *const list_head))) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_clk\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Clocks have already been updated\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
                clk_info = ((devm_kzalloc(dev, (48u64), (3264 as u32))) as *mut cnss_clk_info);
                if (!(!(clk_info).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_cleanup;
                }
                memcpy((((((&raw mut (*(clk_info)).cfg)) as *mut cnss_clk_cfg)) as *mut core::ffi::c_void), (((((((((&raw mut (cnss_clk_list))) as *mut cnss_clk_cfg)).wrapping_offset((i) as isize))) as *mut cnss_clk_cfg)) as *const core::ffi::c_void), (16u64));
                ret = cnss_get_clk_single(plat_priv, clk_info);
                if ((ret) != ((0 as i32))) {
                    if (((*(clk_info)).cfg).required) != 0 {
                        devm_kfree(dev, ((clk_info) as *const core::ffi::c_void));
                        break '__lbl_cleanup;
                    } else {
                        devm_kfree(dev, ((clk_info) as *const core::ffi::c_void));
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
((((((((*(clk_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) };
        list_del((((&raw mut (*(clk_info)).list)) as *mut list_head));
        if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
            continue '__kf_loop_2;
        }
        cnss_put_clk_single(plat_priv, clk_info);
        devm_kfree(dev, ((clk_info) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_put_clk(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut clk_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut clk_info: *mut cnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_clk_info);
    if (!(!(plat_priv).is_null())) {
        return;
    }
    dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    clk_list = (((&raw mut (*(plat_priv)).clk_list)) as *mut list_head);
    '__kf_loop_1: while (!((list_empty(((clk_list) as *const list_head))) != 0)) {
        clk_info = { {
}
((((((((*(clk_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) };
        list_del((((&raw mut (*(clk_info)).list)) as *mut list_head));
        if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
            continue '__kf_loop_1;
        }
        cnss_put_clk_single(plat_priv, clk_info);
        devm_kfree(dev, ((clk_info) as *const core::ffi::c_void));
    }
}

// source line 774
unsafe extern "C" fn cnss_clk_on(mut plat_priv: *mut cnss_plat_data, mut clk_list: *mut list_head) -> i32 {
    let mut clk_info: *mut cnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_clk_info);
    let mut ret: i32 = (0 as i32);
    {
        clk_info = { {
}
((((((((*(clk_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cnss_clk_info = { {
}
(((((((((*(clk_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) }; clk_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(clk_info)).list)) as *mut list_head)) as *const list_head), ((clk_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            ret = cnss_clk_on_single(clk_info);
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
(((((((((*(clk_info)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cnss_clk_info = { {
}
(((((((((*(clk_info)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) }; clk_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(clk_info)).list)) as *mut list_head)) as *const list_head), ((clk_list) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
                continue '__kf_loop_2;
            }
            cnss_clk_off_single(clk_info);
        }
    }
    return ret;
}

// source line 801
unsafe extern "C" fn cnss_clk_off(mut plat_priv: *mut cnss_plat_data, mut clk_list: *mut list_head) -> i32 {
    let mut clk_info: *mut cnss_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_clk_info);
    {
        clk_info = { {
}
((((((((*(clk_list)).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cnss_clk_info = { {
}
(((((((((*(clk_info)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_clk_info) }; clk_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(clk_info)).list)) as *mut list_head)) as *const list_head), ((clk_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if IS_ERR_OR_NULL((((*(clk_info)).clk) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            cnss_clk_off_single(clk_info);
        }
    }
    return (0 as i32);
}

// source line 817
unsafe extern "C" fn cnss_set_wakeup_cap_for_gpios(mut dev: *mut device) {
    let mut ret: i32 = 0 as i32;
    let mut gpio_id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut gpio_id_n: i32 = of_property_count_u32_elems((((*(dev)).of_node) as *const device_node), ((b"mpm_wake_set_gpios\0".as_ptr()) as *const u8));
    if ((gpio_id_n) <= ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_wakeup_cap_for_gpios\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"No GPIOs to be setup for interrupt wakeup capable\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_wakeup_cap_for_gpios\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Num of GPIOs to be setup for interrupt wakeup capable: %d\n\0".as_ptr()) as *mut u8), gpio_id_n);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((gpio_id_n) as u32)))) { break '__kf_loop_1; }
            ret = of_property_read_u32_index((((*(dev)).of_node) as *const device_node), ((b"mpm_wake_set_gpios\0".as_ptr()) as *const u8), i, (((&raw mut (gpio_id))) as *mut u32));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_wakeup_cap_for_gpios\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to read gpio_id at index: %d, ret: %d\n\0".as_ptr()) as *mut u8), i, ret);
                continue '__kf_loop_1;
            }
            ret = msm_gpio_mpm_wake_set(gpio_id, ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_wakeup_cap_for_gpios\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to setup gpio_id: %d as interrupt wakeup capable, ret: %d\n\0".as_ptr()) as *mut u8), gpio_id, ret);
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_wakeup_cap_for_gpios\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"gpio_id: %d successfully setup for interrupt wakeup capable\n\0".as_ptr()) as *mut u8), gpio_id);
            }
        }
    }
}

// source line 859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_pinctrl(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut pinctrl_info: *mut cnss_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pinctrl_info);
    '__lbl_out: {
        ret = (0 as i32);
        dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
        pinctrl_info = (((&raw mut (*(plat_priv)).pinctrl_info)) as *mut cnss_pinctrl_info);
        (*(pinctrl_info)).pinctrl = devm_pinctrl_get(dev);
        if IS_ERR_OR_NULL((((*(pinctrl_info)).pinctrl) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(pinctrl_info)).pinctrl) as *const core::ffi::c_void))) as i32);
            if ((ret) == (((19 as i32)).wrapping_neg())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"pinctrl is NOT configured\n\0".as_ptr()) as *mut u8));
                ret = (0 as i32);
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get pinctrl, err = %d\n\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,enable-bootstrap-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).bootstrap_active = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"bootstrap_active\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).bootstrap_active) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).bootstrap_active) as *const core::ffi::c_void))) as i32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get bootstrap active state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
        }
        if ((!(of_find_property((((*(dev)).of_node) as *const device_node), ((b"wlan-host-sol-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null()) && (!(of_find_property((((*(dev)).of_node) as *const device_node), ((b"wlan-dev-sol-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())) {
            (*(pinctrl_info)).sol_default = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"sol_default\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).sol_default) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).sol_default) as *const core::ffi::c_void))) as i32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get sol default state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Got sol default state\n\0".as_ptr()) as *mut u8));
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"wlan-en-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).wlan_en_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"wlan-en-gpio\0".as_ptr()) as *const u8), (0 as i32));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN_EN GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).wlan_en_gpio);
            (*(pinctrl_info)).wlan_en_active = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"wlan_en_active\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_active) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).wlan_en_active) as *const core::ffi::c_void))) as i32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get wlan_en active state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            (*(pinctrl_info)).wlan_en_sleep = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"wlan_en_sleep\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_sleep) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).wlan_en_sleep) as *const core::ffi::c_void))) as i32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get wlan_en sleep state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            cnss_set_feature_list(plat_priv, (2 as i32));
        } else {
            (*(pinctrl_info)).wlan_en_gpio = ((22 as i32)).wrapping_neg();
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,bt-en-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).bt_en_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,bt-en-gpio\0".as_ptr()) as *const u8), (0 as i32));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"BT GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).bt_en_gpio);
        } else {
            (*(pinctrl_info)).bt_en_gpio = ((22 as i32)).wrapping_neg();
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,xo-clk-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).xo_clk_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,xo-clk-gpio\0".as_ptr()) as *const u8), (0 as i32));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"QCA6490 XO_CLK GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).xo_clk_gpio);
            cnss_set_feature_list(plat_priv, (0 as i32));
        } else {
            (*(pinctrl_info)).xo_clk_gpio = ((22 as i32)).wrapping_neg();
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,sw-ctrl-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).sw_ctrl_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,sw-ctrl-gpio\0".as_ptr()) as *const u8), (0 as i32));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Switch control GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).sw_ctrl_gpio);
            if IS_ERR_OR_NULL(((devm_gpiod_get_optional(dev, ((b"qcom,sw-ctrl\0".as_ptr()) as *const u8), (((17 as u64)) as u32))) as *const core::ffi::c_void)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to get sw_ctrl GPIO reference\n\0".as_ptr()) as *mut u8));
                (*(pinctrl_info)).sw_ctrl_gpio = ((22 as i32)).wrapping_neg();
            }
            (*(pinctrl_info)).sw_ctrl = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"sw_ctrl\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).sw_ctrl) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).sw_ctrl) as *const core::ffi::c_void))) as i32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to get sw_ctrl state, err = %d\n\0".as_ptr()) as *mut u8), ret);
            } else {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).sw_ctrl);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to select sw_ctrl state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                }
            }
        } else {
            (*(pinctrl_info)).sw_ctrl_gpio = ((22 as i32)).wrapping_neg();
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-sw-ctrl-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).wlan_sw_ctrl_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-sw-ctrl-gpio\0".as_ptr()) as *const u8), (0 as i32));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN Switch control GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).wlan_sw_ctrl_gpio);
            if IS_ERR_OR_NULL(((devm_gpiod_get_optional(dev, ((b"qcom,wlan-sw-ctrl\0".as_ptr()) as *const u8), (((17 as u64)) as u32))) as *const core::ffi::c_void)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to get wlan_sw_ctrl GPIO reference\n\0".as_ptr()) as *mut u8));
                (*(pinctrl_info)).wlan_sw_ctrl_gpio = ((22 as i32)).wrapping_neg();
            }
            (*(pinctrl_info)).sw_ctrl_wl_cx = pinctrl_lookup_state((*(pinctrl_info)).pinctrl, ((b"sw_ctrl_wl_cx\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(pinctrl_info)).sw_ctrl_wl_cx) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(pinctrl_info)).sw_ctrl_wl_cx) as *const core::ffi::c_void))) as i32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to get sw_ctrl_wl_cx state, err = %d\n\0".as_ptr()) as *mut u8), ret);
            } else {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).sw_ctrl_wl_cx);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to select sw_ctrl_wl_cx state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                }
            }
        } else {
            (*(pinctrl_info)).wlan_sw_ctrl_gpio = ((22 as i32)).wrapping_neg();
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,sw-ctrl-data-0-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).sw_ctrl_data_0_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,sw-ctrl-data-0-gpio\0".as_ptr()) as *const u8), (0 as i32));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Switch control data 0 GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).sw_ctrl_data_0_gpio);
        } else {
            (*(pinctrl_info)).sw_ctrl_data_0_gpio = ((22 as i32)).wrapping_neg();
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,sw-ctrl-data-1-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (*(pinctrl_info)).sw_ctrl_data_1_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,sw-ctrl-data-1-gpio\0".as_ptr()) as *const u8), (0 as i32));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pinctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Switch control data 1 GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).sw_ctrl_data_1_gpio);
        } else {
            (*(pinctrl_info)).sw_ctrl_data_1_gpio = ((22 as i32)).wrapping_neg();
        }
        cnss_set_wakeup_cap_for_gpios(dev);
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_wlan_sw_ctrl(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut pinctrl_info: *mut cnss_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pinctrl_info);
    dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    pinctrl_info = (((&raw mut (*(plat_priv)).pinctrl_info)) as *mut cnss_pinctrl_info);
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-sw-ctrl-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        (*(pinctrl_info)).wlan_sw_ctrl_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-sw-ctrl-gpio\0".as_ptr()) as *const u8), (0 as i32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_wlan_sw_ctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN Switch control GPIO: %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).wlan_sw_ctrl_gpio);
    } else {
        (*(pinctrl_info)).wlan_sw_ctrl_gpio = ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1077
unsafe extern "C" fn cnss_set_xo_clk_gpio_state(mut plat_priv: *mut cnss_plat_data, mut enable: bool) {
    let mut xo_clk_gpio: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                xo_clk_gpio = ((*(plat_priv)).pinctrl_info).xo_clk_gpio;
                retry = (0 as i32);
                if ((((xo_clk_gpio) < ((0 as i32)))) || ((((*(plat_priv)).device_id) != ((((4355 as i32)) as u64))))) {
                    return;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry_gpio_req
            1 => {
                ret = gpio_request(((xo_clk_gpio) as u32), ((b"XO_CLK_GPIO\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((5 as i32))) {
                        usleep_range((((10000 as i32)) as u64), (((20000 as i32)) as u64));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_set_xo_clk_gpio_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QCA6490 XO CLK Gpio request failed\n\0".as_ptr()) as *mut u8));
                    return;
                }
                if enable {
                    gpio_direction_output(((xo_clk_gpio) as u32), (1 as i32));
                    usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
                } else {
                    usleep_range((((2000 as i32)) as u64), (((5000 as i32)) as u64));
                    gpio_direction_output(((xo_clk_gpio) as u32), (0 as i32));
                }
                gpio_free(((xo_clk_gpio) as u32));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1113
unsafe extern "C" fn cnss_select_pinctrl_state(mut plat_priv: *mut cnss_plat_data, mut state: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pinctrl_info: *mut cnss_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pinctrl_info);
    let mut __ms: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL!\n\0".as_ptr()) as *mut u8));
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        pinctrl_info = (((&raw mut (*(plat_priv)).pinctrl_info)) as *mut cnss_pinctrl_info);
        if state {
            if (!(IS_ERR_OR_NULL((((*(pinctrl_info)).bootstrap_active) as *const core::ffi::c_void)))) {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).bootstrap_active);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to select bootstrap active state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                udelay((((1000 as i32)) as u64));
            }
            if (!(IS_ERR_OR_NULL((((*(pinctrl_info)).sol_default) as *const core::ffi::c_void)))) {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).sol_default);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to select sol default state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Selected sol default state\n\0".as_ptr()) as *mut u8));
            }
            cnss_set_xo_clk_gpio_state(plat_priv, ((1 as i32)) != 0);
            if (!(IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_active) as *const core::ffi::c_void)))) {
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).wlan_en_active);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to select wlan_en active state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                if (((((*(plat_priv)).device_id) == ((((62 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((0 as u64))))) {
                    { let mut __ms: u64 = (((10 as i32)) as u64);
'__kf_loop_101: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
                } else {
                    if (*(plat_priv)).m2_supply_detected {
                        msleep((((50 as i32)) as u32));
                    } else {
                        udelay((((1000 as i32)) as u64));
                    }
                }
                cnss_set_xo_clk_gpio_state(plat_priv, ((0 as i32)) != 0);
            } else {
                cnss_set_xo_clk_gpio_state(plat_priv, ((0 as i32)) != 0);
                break '__lbl_out;
            }
        } else {
            if (!(IS_ERR_OR_NULL((((*(pinctrl_info)).wlan_en_sleep) as *const core::ffi::c_void)))) {
                cnss_wlan_hw_disable_check(plat_priv);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Avoid WLAN_EN low. WLAN HW Disbaled\0".as_ptr()) as *mut u8));
                    break '__lbl_out;
                }
                ret = pinctrl_select_state((*(pinctrl_info)).pinctrl, (*(pinctrl_info)).wlan_en_sleep);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to select wlan_en sleep state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
            } else {
                break '__lbl_out;
            }
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN_EN Value: %d\n\0".as_ptr()) as *mut u8), gpio_get_value((((*(pinctrl_info)).wlan_en_gpio) as u32)));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s WLAN_EN GPIO successfully\n\0".as_ptr()) as *mut u8), (if (((state) as i32)) != 0 { ((b"Assert\0".as_ptr()) as *mut u8) } else { ((b"De-assert\0".as_ptr()) as *mut u8) }));
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1216
unsafe extern "C" fn cnss_select_pinctrl_enable(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut bt_en_gpio: i32 = 0 as i32;
    let mut wlan_en_state: u8 = 0 as u8;
    '__lbl_set_wlan_en: {
        ret = (0 as i32);
        bt_en_gpio = ((*(plat_priv)).pinctrl_info).bt_en_gpio;
        wlan_en_state = (0 as u8);
        if ((bt_en_gpio) < ((0 as i32))) {
            break '__lbl_set_wlan_en;
        }
        match (((*(plat_priv)).device_id) as i128) {
            4354 | 4355 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_set_wlan_en;
            },
        }
        if (gpio_get_value(((bt_en_gpio) as u32))) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_enable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"BT_EN_GPIO State: On\n\0".as_ptr()) as *mut u8));
            ret = cnss_select_pinctrl_state(plat_priv, ((1 as i32)) != 0);
            if (!((ret) != 0)) {
                return ret;
            }
            wlan_en_state = (((1 as i32)) as u8);
        }
        if (!((gpio_get_value(((bt_en_gpio) as u32))) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_enable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"BT_EN_GPIO State: Off. Delay WLAN_GPIO enable\n\0".as_ptr()) as *mut u8));
            if (wlan_en_state) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_select_pinctrl_enable\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reset WLAN_EN as BT got turned off during enable\n\0".as_ptr()) as *mut u8));
                cnss_select_pinctrl_state(plat_priv, ((0 as i32)) != 0);
                wlan_en_state = (0 as u8);
            }
            msleep((((100 as i32)) as u32));
        }
    } // label: set_wlan_en
    if (!((wlan_en_state) != 0)) {
        ret = cnss_select_pinctrl_state(plat_priv, ((1 as i32)) != 0);
    }
    return ret;
    0 as i32
}

// source line 1255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_input_gpio_value(mut plat_priv: *mut cnss_plat_data, mut gpio_num: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((gpio_num) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = gpio_direction_input(((gpio_num) as u32));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_input_gpio_value\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set direction of GPIO(%d), err = %d\0".as_ptr()) as *mut u8), gpio_num, ret);
        return ((22 as i32)).wrapping_neg();
    }
    return gpio_get_value(((gpio_num) as u32));
}

// source line 1432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pm_notifier_init(mut plat_priv: *mut cnss_plat_data) {
    return;
}

// source line 1437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pm_notifier_deinit(mut plat_priv: *mut cnss_plat_data) {
    return;
}

// source line 1442
unsafe extern "C" fn cnss_scmi_pm_enable(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return ((95 as i32)).wrapping_neg();
}

// source line 1448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_fw_managed_power_gpio(mut plat_priv: *mut cnss_plat_data, mut enabled: bool) -> i32 {
    return ((95 as i32)).wrapping_neg();
}

// source line 1454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_fw_managed_power_regulator(mut plat_priv: *mut cnss_plat_data, mut enabled: bool) -> i32 {
    return ((95 as i32)).wrapping_neg();
}

// source line 1460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_fw_managed_domain_attach(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return ((95 as i32)).wrapping_neg();
}

// source line 1465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_fw_managed_domain_detach(mut plat_priv: *mut cnss_plat_data) {
    return;
}

// source line 1472
unsafe extern "C" fn cnss_power_on_device_host(mut plat_priv: *mut cnss_plat_data, mut reset: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_vreg_off: {
            '__lbl_clk_off: {
                ret = (0 as i32);
                if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
                    ret = cnss_set_cx_mode(plat_priv, (0 as u32));
                    if ((ret) < ((0 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set to Legacy Mode\n\0".as_ptr()) as *mut u8));
                        break '__lbl_out;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device_host\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"setting CX to OFF by default\n\0".as_ptr()) as *mut u8));
                    ret = cnss_set_cxpc_power_on_off(plat_priv, (((1 as i32)) as u32));
                    if ((ret) < ((0 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"failed to set CX to CX_OFF\n\0".as_ptr()) as *mut u8));
                        break '__lbl_out;
                    }
                }
                ret = cnss_vreg_on_type(plat_priv, (0 as u32));
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to turn on vreg, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                ret = cnss_clk_on(plat_priv, (((&raw mut (*(plat_priv)).clk_list)) as *mut list_head));
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to turn on clocks, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_vreg_off;
                }
                if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
                    ret = cnss_set_direct_cx_host_sol_value(plat_priv, (1 as i32));
                    if ((ret) < ((0 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to assert Host SOL\n\0".as_ptr()) as *mut u8));
                    }
                }
                ret = cnss_select_pinctrl_enable(plat_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to select pinctrl state, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_clk_off;
                }
                return (0 as i32);
            } // label: clk_off
            cnss_clk_off(plat_priv, (((&raw mut (*(plat_priv)).clk_list)) as *mut list_head));
        } // label: vreg_off
        cnss_vreg_off_type(plat_priv, (0 as u32));
    } // label: out
    return ret;
    0 as i32
}

// source line 1546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_power_on_device(mut plat_priv: *mut cnss_plat_data, mut reset: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((*(plat_priv)).powered_on) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Already powered up\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Device id: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
    cnss_wlan_hw_disable_check(plat_priv);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_on_device\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Avoid WLAN Power On. WLAN HW Disbaled\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    set_bit((((30 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
        ret = cnss_scmi_pm_enable(plat_priv);
    } else {
        if (((*(plat_priv)).pwr_ctrl_mode) == ((0 as u32))) {
            ret = cnss_power_on_device_host(plat_priv, reset);
        }
    }
    if (ret) != 0 {
        clear_bit((((30 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        return ret;
    }
    (*(plat_priv)).powered_on = (((1 as i32)) as u8);
    clear_bit((((28 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    clear_bit((((29 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_enable_dev_sol_irq(plat_priv);
    cnss_set_host_sol_value(plat_priv, (0 as i32));
    return (0 as i32);
}

// source line 1584
unsafe extern "C" fn cnss_aop_update_mode(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    '__lbl_out: {
        dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reading PDC Mode Vote table\n\0".as_ptr()) as *mut u8));
        (*(plat_priv)).pdc_mode_vote_table_len = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"qcom,pdc_mode_vote_table\0".as_ptr()) as *const u8));
        if (((*(plat_priv)).pdc_mode_vote_table_len) > ((0 as i32))) {
            (*(plat_priv)).pdc_mode_vote_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(plat_priv)).pdc_mode_vote_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(plat_priv)).pdc_mode_vote_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
            if !((*(plat_priv)).pdc_mode_vote_table).is_null() {
                ret = of_property_read_string_array((((*(dev)).of_node) as *const device_node), ((b"qcom,pdc_mode_vote_table\0".as_ptr()) as *const u8), (*(plat_priv)).pdc_mode_vote_table, (((*(plat_priv)).pdc_mode_vote_table_len) as u64));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get PDC Mode Vote Table\n\0".as_ptr()) as *mut u8));
                    break '__lbl_out;
                }
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc PDC Mode Vote Table mem\n\0".as_ptr()) as *mut u8));
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_out;
            }
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PDC Mode Vote Table not configured\n\0".as_ptr()) as *mut u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Updating PDC mode votes \n\0".as_ptr()) as *mut u8));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(plat_priv)).pdc_mode_vote_table_len) as u32)))) { break '__kf_loop_1; }
                buf = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                if ((strlen((*((*(plat_priv)).pdc_mode_vote_table).wrapping_offset((i) as isize)))) > ((((64 as i32)) as u64))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"msg too long: %s\n\0".as_ptr()) as *mut u8), (*((*(plat_priv)).pdc_mode_vote_table).wrapping_offset((i) as isize)));
                    continue '__kf_loop_1;
                }
                snprintf((((&raw mut (buf))) as *mut u8), (((64 as i32)) as u64), (*((*(plat_priv)).pdc_mode_vote_table).wrapping_offset((i) as isize)));
                ret = cnss_aop_send_msg(plat_priv, (((&raw mut (buf))) as *mut u8));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send QMP message for line %d\n\0".as_ptr()) as *mut u8), i);
                    break '__kf_loop_1;
                }
            }
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_update_mode\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Successfully updated regulator modes\n\0".as_ptr()) as *mut u8));
    } // label: out
    return ret;
    0 as i32
}

// source line 1648
unsafe extern "C" fn cnss_power_off_device_host(mut plat_priv: *mut cnss_plat_data) {
    let mut ret: i32 = 0 as i32;
    if (((((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4366 as i32)) as u64)))))) || ((((*(plat_priv)).device_id) == ((((4359 as i32)) as u64))))) {
        cnss_aop_update_mode(plat_priv);
    }
    if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
        ret = cnss_set_cxpc_power_on_off(plat_priv, (((1 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_off_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"failed to set cx to CX_OFF\n\0".as_ptr()) as *mut u8));
        }
        ret = cnss_set_direct_cx_host_sol_value(plat_priv, (0 as i32));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_off_device_host\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to de-assert Host SOL\n\0".as_ptr()) as *mut u8));
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_off_device_host\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"De-asserted Host SOL\n\0".as_ptr()) as *mut u8));
        usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
        if ((((cnss_get_cxpc(plat_priv)) == ((0 as i32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_off_device_host\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"CX is in RET state\n\0".as_ptr()) as *mut u8));
        }
    }
    cnss_select_pinctrl_state(plat_priv, ((0 as i32)) != 0);
    cnss_clk_off(plat_priv, (((&raw mut (*(plat_priv)).clk_list)) as *mut list_head));
    cnss_vreg_off_type(plat_priv, (0 as u32));
}

// source line 1679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_power_off_device(mut plat_priv: *mut cnss_plat_data) {
    if (!(((*(plat_priv)).powered_on) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_off_device\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Already powered down\0".as_ptr()) as *mut u8));
        return;
    }
    set_bit((((28 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_off_device\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Device_id: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
    cnss_bus_shutdown_cleanup(plat_priv);
    cnss_disable_dev_sol_irq(plat_priv);
    if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
        cnss_fw_managed_power_gpio(plat_priv, ((0 as i32)) != 0);
        cnss_fw_managed_power_regulator(plat_priv, ((0 as i32)) != 0);
    } else {
        if (((*(plat_priv)).pwr_ctrl_mode) == ((0 as u32))) {
            cnss_power_off_device_host(plat_priv);
        }
    }
    (*(plat_priv)).powered_on = (0 as u8);
}

// source line 1700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_is_device_powered_on(mut plat_priv: *mut cnss_plat_data) -> bool {
    return ((*(plat_priv)).powered_on) != 0;
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_set_pin_connect_status(mut plat_priv: *mut cnss_plat_data) {
    let mut pin_status: u64 = (0 as u64);
    set_bit((0 as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    set_bit((((2 as i32)) as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    set_bit((((4 as i32)) as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    set_bit((((3 as i32)) as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    set_bit((((6 as i32)) as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    set_bit((((5 as i32)) as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    set_bit((((7 as i32)) as i64), (((((&raw mut (pin_status))) as *mut u64)) as *mut u64));
    ((*(plat_priv)).pin_result).host_pin_result = ((pin_status) as u32);
}

// source line 1722
unsafe extern "C" fn cnss_cmd_db_ready(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return cmd_db_ready();
}

// source line 1727
unsafe extern "C" fn cnss_cmd_db_read_addr(mut plat_priv: *mut cnss_plat_data, mut res_id: *const u8) -> u32 {
    return cmd_db_read_addr(res_id);
}

// source line 1745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_tcs_info(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut plat_dev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut addr_len: u64 = 0 as u64;
    let mut tcs_cmd_base_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        plat_dev = (*(plat_priv)).plat_dev;
        ret = (0 as i32);
        res = platform_get_resource_byname(plat_dev, (((512 as i32)) as u32), ((b"tcs_cmd\0".as_ptr()) as *const u8));
        if (!(!(res).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_tcs_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TCS CMD address is not present for CPR\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        ((*(plat_priv)).tcs_info).cmd_base_addr = (*(res)).start;
        addr_len = resource_size(((res) as *const resource));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_tcs_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TCS CMD base address is %pa with length %pa\n\0".as_ptr()) as *mut u8), (((&raw mut ((*(plat_priv)).tcs_info).cmd_base_addr)) as *mut u64), (((&raw mut (addr_len))) as *mut u64));
        tcs_cmd_base_addr = devm_ioremap((((&raw mut (*(plat_dev)).dev)) as *mut device), (*(res)).start, addr_len);
        if (!(!(tcs_cmd_base_addr).is_null())) {
            ret = ((22 as i32)).wrapping_neg();
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_tcs_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to map TCS CMD address, err = %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ((*(plat_priv)).tcs_info).cmd_base_addr_io = tcs_cmd_base_addr;
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_cpr_info(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut plat_dev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut cpr_info: *mut cnss_cpr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_cpr_info);
    let mut cmd_db_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cpr_pmic_addr: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        plat_dev = (*(plat_priv)).plat_dev;
        cpr_info = (((&raw mut (*(plat_priv)).cpr_info)) as *mut cnss_cpr_info);
        cpr_pmic_addr = (0 as u32);
        ret = (0 as i32);
        if ((((*(plat_priv)).tcs_info).cmd_base_addr) == ((0 as u64))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cpr_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TCS CMD not configured\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        ret = of_property_read_string(((((*(plat_dev)).dev).of_node) as *const device_node), ((b"qcom,cmd_db_name\0".as_ptr()) as *const u8), (((&raw mut (cmd_db_name))) as *mut *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cpr_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CommandDB name is not present for CPR\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        ret = cnss_cmd_db_ready(plat_priv);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cpr_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CommandDB is not ready, err = %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        cpr_pmic_addr = cnss_cmd_db_read_addr(plat_priv, cmd_db_name);
        if ((cpr_pmic_addr) > ((0 as u32))) {
            (*(cpr_info)).cpr_pmic_addr = cpr_pmic_addr;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cpr_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get CPR PMIC address 0x%x from %s\n\0".as_ptr()) as *mut u8), (*(cpr_info)).cpr_pmic_addr, cmd_db_name);
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_cpr_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CPR PMIC address is not available for %s\n\0".as_ptr()) as *mut u8), cmd_db_name);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1829
unsafe extern "C" fn cnss_mbox_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut mbox: *mut mbox_client = (((&raw mut (*(plat_priv)).mbox_client_data)) as *mut mbox_client);
    let mut chan: *mut mbox_chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mbox_chan);
    let mut ret: i32 = (0 as i32);
    (*(plat_priv)).mbox_chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mbox_chan);
    (*(mbox)).dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    (*(mbox)).tx_block = ((1 as i32)) != 0;
    (*(mbox)).tx_tout = (((1000 as i32)) as u64);
    (*(mbox)).knows_txdone = ((0 as i32)) != 0;
    chan = mbox_request_channel(mbox, (0 as i32));
    if __kforge_is_err(((chan) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((chan) as *const core::ffi::c_void))) as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mbox_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to get mbox channel[%d]\n\0".as_ptr()) as *mut u8), ret);
    } else {
        (*(plat_priv)).mbox_chan = chan;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mbox_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Mbox channel initialized\n\0".as_ptr()) as *mut u8));
    }
    return ret;
}

// source line 1858
unsafe extern "C" fn cnss_mbox_deinit(mut plat_priv: *mut cnss_plat_data) {
    if (!(!((*(plat_priv)).mbox_chan).is_null())) {
        mbox_free_channel((*(plat_priv)).mbox_chan);
        (*(plat_priv)).mbox_chan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mbox_chan);
    }
}

// source line 1874
unsafe extern "C" fn cnss_mbox_send_msg(mut plat_priv: *mut cnss_plat_data, mut mbox_msg: *mut u8) -> i32 {
    let mut pkt: qmp_pkt = core::mem::zeroed::<qmp_pkt>();
    let mut mbox_msg_size: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (!(!((*(plat_priv)).mbox_chan).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    mbox_msg_size = ((((((((strlen(((mbox_msg) as *const u8))).wrapping_add((((1 as i32)) as u64)))).wrapping_add((((3 as i32)) as u64)))) & ((((!((3 as i32)))) as u64)))) as i32);
    if ((mbox_msg_size) > ((64 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mbox_send_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"message length greater than max length\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mbox_send_msg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending AOP Mbox msg: %s\n\0".as_ptr()) as *mut u8), mbox_msg);
    (pkt).size = ((mbox_msg_size) as u32);
    (pkt).data = ((mbox_msg) as *mut core::ffi::c_void);
    ret = mbox_send_message((*(plat_priv)).mbox_chan, (((((&raw mut (pkt))) as *mut qmp_pkt)) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mbox_send_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send AOP mbox msg: %s\n\0".as_ptr()) as *mut u8), mbox_msg);
    } else {
        ret = (0 as i32);
    }
    return ret;
}

// source line 1928
unsafe extern "C" fn cnss_qmp_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut qmp: *mut qmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp);
    (*(plat_priv)).qmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp);
    qmp = qmp_get((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device));
    if __kforge_is_err(((qmp) as *const core::ffi::c_void)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmp_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get qmp: %d\n\0".as_ptr()) as *mut u8), __kforge_ptr_err(((qmp) as *const core::ffi::c_void)));
        return ((__kforge_ptr_err(((qmp) as *const core::ffi::c_void))) as i32);
    }
    (*(plat_priv)).qmp = qmp;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmp_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"QMP initialized\n\0".as_ptr()) as *mut u8));
    return (0 as i32);
}

// source line 1951
unsafe extern "C" fn cnss_qmp_deinit(mut plat_priv: *mut cnss_plat_data) {
    if !((*(plat_priv)).qmp).is_null() {
        qmp_put((*(plat_priv)).qmp);
        (*(plat_priv)).qmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp);
    }
}

// source line 1967
unsafe extern "C" fn cnss_qmp_send_msg(mut plat_priv: *mut cnss_plat_data, mut mbox_msg: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!((*(plat_priv)).qmp).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmp_send_msg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending AOP QMP msg: %s\n\0".as_ptr()) as *mut u8), mbox_msg);
    ret = qmp_send((*(plat_priv)).qmp, ((mbox_msg) as *const u8), (64 as i32));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmp_send_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send AOP QMP msg: %d[%s]\n\0".as_ptr()) as *mut u8), ret, mbox_msg);
    }
    return ret;
}

// source line 1991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_aop_interface_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = cnss_mbox_init(plat_priv);
    if (ret) != 0 {
        ret = cnss_qmp_init(plat_priv);
        if (ret) != 0 {
            return ret;
        }
    }
    ret = cnss_aop_pdc_reconfig(plat_priv);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_interface_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to reconfig WLAN PDC, err = %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 2021
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_aop_interface_deinit(mut plat_priv: *mut cnss_plat_data) {
    cnss_mbox_deinit(plat_priv);
    cnss_qmp_deinit(plat_priv);
}

// source line 2041
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_aop_send_msg(mut plat_priv: *mut cnss_plat_data, mut mbox_msg: *mut u8) -> i32 {
    let mut ret: i32 = cnss_mbox_send_msg(plat_priv, mbox_msg);
    if (ret) != 0 {
        ret = cnss_qmp_send_msg(plat_priv, mbox_msg);
    }
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_send_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send AOP msg: %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 2054
#[inline(always)]
unsafe extern "C" fn cnss_aop_interface_ready(mut plat_priv: *mut cnss_plat_data) -> bool {
    return ((!((*(plat_priv)).mbox_chan).is_null()) || (!((*(plat_priv)).qmp).is_null()));
}

// source line 2091
unsafe extern "C" fn cnss_aop_pdc_disable_cx(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 2098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_aop_pdc_reconfig(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    '__lbl_out: {
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_pdc_reconfig\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PDC init table length: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).pdc_init_table_len);
        ret = cnss_aop_pdc_disable_cx(plat_priv);
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_pdc_reconfig\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to disable PDC control of CX, err = %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if (((((*(plat_priv)).pdc_init_table_len) <= ((0 as i32)))) || ((!(!((*(plat_priv)).pdc_init_table).is_null())))) {
            return (0 as i32);
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_pdc_reconfig\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Setting PDC defaults for device ID: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_id);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(plat_priv)).pdc_init_table_len) as u32)))) { break '__kf_loop_1; }
                buf = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                if ((strlen((*((*(plat_priv)).pdc_init_table).wrapping_offset((i) as isize)))) > ((((64 as i32)) as u64))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_pdc_reconfig\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"msg too long: %s\n\0".as_ptr()) as *mut u8), (*((*(plat_priv)).pdc_init_table).wrapping_offset((i) as isize)));
                    continue '__kf_loop_1;
                }
                snprintf((((&raw mut (buf))) as *mut u8), (((64 as i32)) as u64), (*((*(plat_priv)).pdc_init_table).wrapping_offset((i) as isize)));
                ret = cnss_aop_send_msg(plat_priv, (((&raw mut (buf))) as *mut u8));
                if ((ret) < ((0 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 2137
unsafe extern "C" fn cnss_aop_pdc_name_str(mut plat_priv: *mut cnss_plat_data, mut vreg_name: *const u8) -> *const u8 {
    let mut i: u32 = 0 as u32;
    let mut pdc: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut vreg_map_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    static mut aop_pdc_ss_str: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"rf\0".as_ptr()) as *const u8);
__init[1] = ((b"bb\0".as_ptr()) as *const u8);
__init } };
    '__lbl_end: {
        pdc = (*((((&raw mut (aop_pdc_ss_str))) as *const *const u8)).wrapping_offset(((0 as i32)) as isize));
        if (((((*(plat_priv)).vreg_pdc_map_len) <= ((0 as i32)))) || ((!(!((*(plat_priv)).vreg_pdc_map).is_null())))) {
            break '__lbl_end;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(plat_priv)).vreg_pdc_map_len) as u32)))) { break '__kf_loop_1; }
                vreg_map_name = (*((*(plat_priv)).vreg_pdc_map).wrapping_offset((i) as isize));
                if !(strnstr(vreg_map_name, vreg_name, strlen(vreg_map_name))).is_null() {
                    pdc = (*((*(plat_priv)).vreg_pdc_map).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize));
                    break '__kf_loop_1;
                }
            }
        }
    } // label: end
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_pdc_name_str\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s mapped to %s\n\0".as_ptr()) as *mut u8), vreg_name, pdc);
    return pdc;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2159
unsafe extern "C" fn cnss_aop_set_vreg_param(mut plat_priv: *mut cnss_plat_data, mut vreg_name: *const u8, mut param: u32, mut seq_param: u32, mut val: i32) -> i32 {
    let mut msg: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    static mut aop_vreg_param_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"v\0".as_ptr()) as *const u8);
__init[1] = ((b"m\0".as_ptr()) as *const u8);
__init[2] = ((b"e\0".as_ptr()) as *const u8);
__init } };
    static mut aop_tcs_seq_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"upval\0".as_ptr()) as *const u8);
__init[1] = ((b"dwnval\0".as_ptr()) as *const u8);
__init[2] = ((b"enable\0".as_ptr()) as *const u8);
__init } };
    if ((((((param) >= ((((3 as i32)) as u32)))) || (((seq_param) >= ((((3 as i32)) as u32)))))) || ((!(!(vreg_name).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (msg))) as *mut u8), (((64 as i32)) as u64), ((b"{class: wlan_pdc, ss: %s, res: %s.%s, %s: %d}\0".as_ptr()) as *const u8), cnss_aop_pdc_name_str(plat_priv, vreg_name), vreg_name, (*((((&raw mut (aop_vreg_param_str))) as *const *const u8)).wrapping_offset((param) as isize)), (*((((&raw mut (aop_tcs_seq_str))) as *const *const u8)).wrapping_offset((seq_param) as isize)), val);
    return cnss_aop_send_msg(plat_priv, (((&raw mut (msg))) as *mut u8));
}

// source line 2186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_aop_ol_cpr_cfg_setup(mut plat_priv: *mut cnss_plat_data, mut fw_pmu_cfg: *mut wlfw_pmu_cfg_v01) -> i32 {
    let mut pmu_pin: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut vreg: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut fw_pmu_param: *mut wlfw_pmu_param_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_pmu_param_v01);
    let mut fw_pmu_param_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut plat_vreg_param_len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut plat_vreg_param: [platform_vreg_param; 16] = core::mem::zeroed::<[platform_vreg_param; 16]>();
    let mut wake_volt: u32 = 0 as u32;
    let mut sleep_volt: u32 = 0 as u32;
    let mut __y: i32 = 0 as i32;
    let mut __y__1: i32 = 0 as i32;
    static mut config_done: bool = false;
    '__lbl_end: {
        plat_vreg_param_len = (0 as u32);
        ret = (0 as i32);
        plat_vreg_param = { let mut __init: [platform_vreg_param; 16] = core::mem::zeroed();
__init };
        if config_done {
            return (0 as i32);
        }
        if (((((((*(plat_priv)).pmu_vreg_map_len) <= ((0 as i32)))) || ((!(!((*(plat_priv)).pmu_vreg_map).is_null()))))) || ((((!(!((*(plat_priv)).mbox_chan).is_null()))) && ((!(!((*(plat_priv)).qmp).is_null())))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_ol_cpr_cfg_setup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Mbox channel / QMP / PMU VReg Map not configured\n\0".as_ptr()) as *mut u8));
            break '__lbl_end;
        }
        if (!(!(fw_pmu_cfg).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        fw_pmu_param = (((&raw mut (*(fw_pmu_cfg)).pmu_param)) as *mut wlfw_pmu_param_v01);
        fw_pmu_param_len = (*(fw_pmu_cfg)).pmu_param_len;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (fw_pmu_param_len))) { break '__kf_loop_1; }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_ol_cpr_cfg_setup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW_PMU Data: %s %d %d %d %d\n\0".as_ptr()) as *mut u8), (((&raw mut ((*(fw_pmu_param).wrapping_offset((i) as isize))).pin_name)) as *mut u8), ((*(fw_pmu_param).wrapping_offset((i) as isize))).wake_volt_valid, ((*(fw_pmu_param).wrapping_offset((i) as isize))).wake_volt, ((*(fw_pmu_param).wrapping_offset((i) as isize))).sleep_volt_valid, ((*(fw_pmu_param).wrapping_offset((i) as isize))).sleep_volt);
                if (((!((((*(fw_pmu_param).wrapping_offset((i) as isize))).wake_volt_valid) != 0))) && ((!((((*(fw_pmu_param).wrapping_offset((i) as isize))).sleep_volt_valid) != 0)))) {
                    continue '__kf_loop_1;
                }
                vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = __old.wrapping_add((((2 as i32)) as u32)); j = __nv; __nv }; }
                        if !(((j) < ((((*(plat_priv)).pmu_vreg_map_len) as u32)))) { break '__kf_loop_2; }
                        pmu_pin = (*((*(plat_priv)).pmu_vreg_map).wrapping_offset((j) as isize));
                        if !(strnstr(pmu_pin, (((((&raw mut ((*(fw_pmu_param).wrapping_offset((i) as isize))).pin_name)) as *mut u8)) as *const u8), strlen(pmu_pin))).is_null() {
                            vreg = (*((*(plat_priv)).pmu_vreg_map).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize));
                            break '__kf_loop_2;
                        }
                    }
                }
                if (!(!(vreg).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_ol_cpr_cfg_setup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"No VREG mapping for %s\n\0".as_ptr()) as *mut u8), (((&raw mut ((*(fw_pmu_param).wrapping_offset((i) as isize))).pin_name)) as *mut u8));
                    continue '__kf_loop_1;
                } else {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_ol_cpr_cfg_setup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s mapped to %s\n\0".as_ptr()) as *mut u8), (((&raw mut ((*(fw_pmu_param).wrapping_offset((i) as isize))).pin_name)) as *mut u8), vreg);
                }
                {
                    j = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((16 as i32)) as u32)))) { break '__kf_loop_3; }
                        wake_volt = (0 as u32);
                        sleep_volt = (0 as u32);
                        if (((((*((((&raw mut ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).vreg)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
                            sized_strscpy((((&raw mut ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).vreg)) as *mut u8), vreg, (32 as u64));
                        } else {
                            if (!(!(strnstr((((((&raw mut ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).vreg)) as *mut u8)) as *const u8), vreg, strlen((((((&raw mut ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).vreg)) as *mut u8)) as *const u8)))).is_null())) {
                                continue '__kf_loop_3;
                            }
                        }
                        if (((*(fw_pmu_param).wrapping_offset((i) as isize))).wake_volt_valid) != 0 {
                            wake_volt = (((({ let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((*(fw_pmu_param).wrapping_offset((i) as isize))).wake_volt).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) }).wrapping_sub((*(plat_priv)).pmic_auto_headroom))).wrapping_add((*(plat_priv)).wake_voltage_drop_adjustment));
                        }
                        if (((*(fw_pmu_param).wrapping_offset((i) as isize))).sleep_volt_valid) != 0 {
                            sleep_volt = (((({ let mut __y__1: i32 = (4 as i32);
(({ let __a: u32 = ((((*(fw_pmu_param).wrapping_offset((i) as isize))).sleep_volt).wrapping_add(((((__y__1).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y__1) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y__1) as u32))) }).wrapping_sub((*(plat_priv)).pmic_auto_headroom))).wrapping_add((*(plat_priv)).sleep_voltage_drop_adjustment));
                        }
                        ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).wake_volt = (if ((wake_volt) > (((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).wake_volt)) { wake_volt } else { ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).wake_volt });
                        ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).sleep_volt = (if ((sleep_volt) > (((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).sleep_volt)) { sleep_volt } else { ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).sleep_volt });
                        plat_vreg_param_len = (if ((plat_vreg_param_len) > (j)) { plat_vreg_param_len } else { j });
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_aop_ol_cpr_cfg_setup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Plat VReg Data: %s %d %d\n\0".as_ptr()) as *mut u8), (((&raw mut ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).vreg)) as *mut u8), ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).wake_volt, ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((j) as isize))).sleep_volt);
                        break '__kf_loop_3;
                    }
                }
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= (plat_vreg_param_len))) { break '__kf_loop_4; }
                if ((((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((i) as isize))).wake_volt) > ((0 as u32))) {
                    ret = cnss_aop_set_vreg_param(plat_priv, (((((&raw mut ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((i) as isize))).vreg)) as *mut u8)) as *const u8), (0 as u32), (0 as u32), ((((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((i) as isize))).wake_volt) as i32));
                }
                if ((((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((i) as isize))).sleep_volt) > ((0 as u32))) {
                    ret = cnss_aop_set_vreg_param(plat_priv, (((((&raw mut ((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((i) as isize))).vreg)) as *mut u8)) as *const u8), (0 as u32), (((1 as i32)) as u32), ((((*((((&raw mut (plat_vreg_param))) as *mut platform_vreg_param)).wrapping_offset((i) as isize))).sleep_volt) as i32));
                }
                if ((ret) < ((0 as i32))) {
                    break '__kf_loop_4;
                }
            }
        }
    } // label: end
    config_done = ((1 as i32)) != 0;
    return ret;
    0 as i32
}

// source line 2542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_ol_cpr_cfg_ext_setup(mut plat_priv: *mut cnss_plat_data, mut fw_pmu_cfg_ext: *mut wlfw_pmu_cfg_ext_v01) -> i32 {
    return (0 as i32);
}

// source line 2553
unsafe extern "C" fn cnss_detect_m2_supply(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"vdd-wlan-m2-supply\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        (*(plat_priv)).m2_supply_detected = ((1 as i32)) != 0;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_detect_m2_supply\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"M.2 supply detected\n\0".as_ptr()) as *mut u8));
    } else {
        (*(plat_priv)).m2_supply_detected = ((0 as i32)) != 0;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_detect_m2_supply\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"M.2 supply not present\n\0".as_ptr()) as *mut u8));
    }
}

// source line 2570
unsafe extern "C" fn cnss_detect_msix_support(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"msix-match-addr\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        (*(plat_priv)).msix_supported = ((1 as i32)) != 0;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_detect_msix_support\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"MSI-X supported\n\0".as_ptr()) as *mut u8));
    } else {
        (*(plat_priv)).msix_supported = ((0 as i32)) != 0;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_detect_msix_support\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MSI-X not supported\n\0".as_ptr()) as *mut u8));
    }
}

// source line 2583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_power_misc_params_init(mut plat_priv: *mut cnss_plat_data) {
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut cfg_arr_size: u32 = (0 as u32);
    let mut cfg_arr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,pmic-auto-headroom\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).pmic_auto_headroom)) as *mut u32));
    if (ret) != 0 {
        (*(plat_priv)).pmic_auto_headroom = (((16 as i32)) as u32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"PMIC auto headroom not set, using default: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).pmic_auto_headroom);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"PMIC auto headroom configured: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).pmic_auto_headroom);
    }
    ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,wake-voltage-drop-adjustment\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).wake_voltage_drop_adjustment)) as *mut u32));
    if (ret) != 0 {
        (*(plat_priv)).wake_voltage_drop_adjustment = (((30 as i32)) as u32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Wake voltage drop not set, using default: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).wake_voltage_drop_adjustment);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Wake voltage drop configured: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).wake_voltage_drop_adjustment);
    }
    ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,sleep-voltage-drop-adjustment\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).sleep_voltage_drop_adjustment)) as *mut u32));
    if (ret) != 0 {
        (*(plat_priv)).sleep_voltage_drop_adjustment = (((10 as i32)) as u32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Sleep voltage drop not set, using default: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).sleep_voltage_drop_adjustment);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Sleep voltage drop configured: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).sleep_voltage_drop_adjustment);
    }
    (*(plat_priv)).pdc_init_table_len = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"qcom,pdc_init_table\0".as_ptr()) as *const u8));
    if (((*(plat_priv)).pdc_init_table_len) > ((0 as i32))) {
        (*(plat_priv)).pdc_init_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(plat_priv)).pdc_init_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(plat_priv)).pdc_init_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if !((*(plat_priv)).pdc_init_table).is_null() {
            ret = of_property_read_string_array((((*(dev)).of_node) as *const device_node), ((b"qcom,pdc_init_table\0".as_ptr()) as *const u8), (*(plat_priv)).pdc_init_table, (((*(plat_priv)).pdc_init_table_len) as u64));
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get PDC Init Table\n\0".as_ptr()) as *mut u8));
            }
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc PDC Init Table mem\n\0".as_ptr()) as *mut u8));
        }
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PDC Init Table not configured\n\0".as_ptr()) as *mut u8));
    }
    ret = of_property_read_string((((*(dev)).of_node) as *const device_node), ((b"cx-reg-name\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).cx_reg_name)) as *mut *const u8));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"cx-reg-name not found in device tree, using default\n\0".as_ptr()) as *mut u8));
        (*(plat_priv)).cx_reg_name = ((b"S1J1\0".as_ptr()) as *const u8);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"cx-reg-name found in device tree: %s\n\0".as_ptr()) as *mut u8), (*(plat_priv)).cx_reg_name);
    }
    (*(plat_priv)).vreg_pdc_map_len = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"qcom,vreg_pdc_map\0".as_ptr()) as *const u8));
    if (((*(plat_priv)).vreg_pdc_map_len) > ((0 as i32))) {
        (*(plat_priv)).vreg_pdc_map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(plat_priv)).vreg_pdc_map_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(plat_priv)).vreg_pdc_map_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if !((*(plat_priv)).vreg_pdc_map).is_null() {
            ret = of_property_read_string_array((((*(dev)).of_node) as *const device_node), ((b"qcom,vreg_pdc_map\0".as_ptr()) as *const u8), (*(plat_priv)).vreg_pdc_map, (((*(plat_priv)).vreg_pdc_map_len) as u64));
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get VReg PDC Mapping\n\0".as_ptr()) as *mut u8));
            }
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc VReg PDC mem\n\0".as_ptr()) as *mut u8));
        }
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"VReg PDC Mapping not configured\n\0".as_ptr()) as *mut u8));
    }
    (*(plat_priv)).pmu_vreg_map_len = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"qcom,pmu_vreg_map\0".as_ptr()) as *const u8));
    if (((*(plat_priv)).pmu_vreg_map_len) > ((0 as i32))) {
        (*(plat_priv)).pmu_vreg_map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(plat_priv)).pmu_vreg_map_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(plat_priv)).pmu_vreg_map_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if !((*(plat_priv)).pmu_vreg_map).is_null() {
            ret = of_property_read_string_array((((*(dev)).of_node) as *const device_node), ((b"qcom,pmu_vreg_map\0".as_ptr()) as *const u8), (*(plat_priv)).pmu_vreg_map, (((*(plat_priv)).pmu_vreg_map_len) as u64));
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to get PMU VReg Mapping\n\0".as_ptr()) as *mut u8));
            }
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc PMU VReg mem\n\0".as_ptr()) as *mut u8));
        }
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PMU VReg Mapping not configured\n\0".as_ptr()) as *mut u8));
    }
    if (((((*(plat_priv)).device_id) == ((((4353 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4355 as i32)) as u64))))) {
        ret = of_property_read_string((((*(dev)).of_node) as *const device_node), ((b"qcom,vreg_ol_cpr\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).vreg_ol_cpr)) as *mut *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"VReg for QCA6490 OL CPR not configured\n\0".as_ptr()) as *mut u8));
        }
        ret = of_property_read_string((((*(dev)).of_node) as *const device_node), ((b"qcom,vreg_ipa\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).vreg_ipa)) as *mut *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"VReg for QCA6490 Int Power Amp not configured\n\0".as_ptr()) as *mut u8));
        }
    }
    ret = of_property_count_u32_elems(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,on-chip-pmic-support\0".as_ptr()) as *const u8));
    if ((ret) > ((0 as i32))) {
        cfg_arr_size = ((ret) as u32);
        cfg_arr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((cfg_arr_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((cfg_arr_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if !(cfg_arr).is_null() {
            ret = of_property_read_u32_array(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"qcom,on-chip-pmic-support\0".as_ptr()) as *const u8), cfg_arr, ((cfg_arr_size) as u64));
            if (!((ret) != 0)) {
                (*(plat_priv)).on_chip_pmic_devices_count = cfg_arr_size;
                (*(plat_priv)).on_chip_pmic_board_ids = cfg_arr;
            }
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to alloc cfg table mem\n\0".as_ptr()) as *mut u8));
        }
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_misc_params_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"On chip PMIC device ids not configured\n\0".as_ptr()) as *mut u8));
    }
    cnss_detect_m2_supply(plat_priv);
    cnss_detect_msix_support(plat_priv);
}

// source line 2738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_update_cpr_info(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut cpr_info: *mut cnss_cpr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_cpr_info);
    let mut pmic_addr: u32 = 0 as u32;
    let mut voltage: u32 = 0 as u32;
    let mut voltage_tmp: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut tcs_cmd_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tcs_cmd_data_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_update_cpr: {
        cpr_info = (((&raw mut (*(plat_priv)).cpr_info)) as *mut cnss_cpr_info);
        voltage = (0 as u32);
        if (((*(cpr_info)).voltage) == ((0 as u32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_cpr_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"OL CPR Voltage %dm is not valid\n\0".as_ptr()) as *mut u8), (*(cpr_info)).voltage);
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(plat_priv)).device_id) != ((((4355 as i32)) as u64))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(!((*(plat_priv)).vreg_ol_cpr).is_null()))) || ((!(cnss_aop_interface_ready(plat_priv))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_cpr_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"AOP interface / OL CPR Vreg not configured\n\0".as_ptr()) as *mut u8));
        } else {
            return cnss_aop_set_vreg_param(plat_priv, (*(plat_priv)).vreg_ol_cpr, (0 as u32), (((1 as i32)) as u32), (((*(cpr_info)).voltage) as i32));
        }
        if ((((*(plat_priv)).tcs_info).cmd_base_addr) == ((0 as u64))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_cpr_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TCS CMD not configured for OL CPR update\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        if (((*(cpr_info)).cpr_pmic_addr) == ((0 as u32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_cpr_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PMIC address 0x%x is not valid\n\0".as_ptr()) as *mut u8), (*(cpr_info)).cpr_pmic_addr);
            return ((22 as i32)).wrapping_neg();
        }
        if !((*(cpr_info)).tcs_cmd_data_addr_io).is_null() {
            break '__lbl_update_cpr;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((5 as i32)))) { break '__kf_loop_2; }
                        offset = ((((((i).wrapping_mul((200 as i32)))).wrapping_add(((j).wrapping_mul((16 as i32)))))) as u32);
                        tcs_cmd_addr = (((((*(plat_priv)).tcs_info).cmd_base_addr_io) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
                        pmic_addr = readl_relaxed(((tcs_cmd_addr) as *const core::ffi::c_void));
                        if ((pmic_addr) == ((*(cpr_info)).cpr_pmic_addr)) {
                            tcs_cmd_data_addr = (((tcs_cmd_addr) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void);
                            voltage_tmp = readl_relaxed(((tcs_cmd_data_addr) as *const core::ffi::c_void));
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_cpr_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Got voltage %dmV from i: %d, j: %d\n\0".as_ptr()) as *mut u8), voltage_tmp, i, j);
                            if ((voltage_tmp) > (voltage)) {
                                voltage = voltage_tmp;
                                (*(cpr_info)).tcs_cmd_data_addr = ((((((*(plat_priv)).tcs_info).cmd_base_addr).wrapping_add(((offset) as u64)))).wrapping_add((((4 as i32)) as u64)));
                                (*(cpr_info)).tcs_cmd_data_addr_io = tcs_cmd_data_addr;
                            }
                        }
                    }
                }
            }
        }
        if (!(!((*(cpr_info)).tcs_cmd_data_addr_io).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_cpr_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to find proper TCS CMD data address\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
    } // label: update_cpr
    (*(cpr_info)).voltage = (if (((*(cpr_info)).voltage) > ((((950 as i32)) as u32))) { (*(cpr_info)).voltage } else { (((950 as i32)) as u32) });
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_cpr_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Update TCS CMD data address %pa with voltage %dmV\n\0".as_ptr()) as *mut u8), (((&raw mut (*(cpr_info)).tcs_cmd_data_addr)) as *mut u64), (*(cpr_info)).voltage);
    writel_relaxed((*(cpr_info)).voltage, (((*(cpr_info)).tcs_cmd_data_addr_io) as *mut core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 2819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_enable_int_pow_amp_vreg(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut plat_dev: *mut platform_device = (*(plat_priv)).plat_dev;
    let mut offset: u32 = 0 as u32;
    let mut addr_val: u32 = 0 as u32;
    let mut data_val: u32 = 0 as u32;
    let mut tcs_cmd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    static mut config_done: bool = false;
    if (((*(plat_priv)).device_id) != ((((4355 as i32)) as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if config_done {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_enable_int_pow_amp_vreg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IPA Vreg already configured\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    if (((!(!((*(plat_priv)).vreg_ipa).is_null()))) || ((!(cnss_aop_interface_ready(plat_priv))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_enable_int_pow_amp_vreg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"AOP interface / IPA Vreg not configured\n\0".as_ptr()) as *mut u8));
    } else {
        ret = cnss_aop_set_vreg_param(plat_priv, (*(plat_priv)).vreg_ipa, (((2 as i32)) as u32), (0 as u32), (1 as i32));
        if ((ret) == ((0 as i32))) {
            config_done = ((1 as i32)) != 0;
        }
        return ret;
    }
    if (!(!(((*(plat_priv)).tcs_info).cmd_base_addr_io).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_enable_int_pow_amp_vreg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"TCS CMD not configured for IPA Vreg enable\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((((*(plat_dev)).dev).of_node) as *const device_node), ((b"qcom,tcs_offset_int_pow_amp_vreg\0".as_ptr()) as *const u8), (((&raw mut (offset))) as *mut u32));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_enable_int_pow_amp_vreg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Internal Power Amp Vreg not configured\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    tcs_cmd = (((((*(plat_priv)).tcs_info).cmd_base_addr_io) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
    addr_val = readl_relaxed(((tcs_cmd) as *const core::ffi::c_void));
    { let __old = tcs_cmd; let __nv = (((__old) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void); tcs_cmd = __nv; __nv };
    writel_relaxed((((1 as i32)) as u32), ((tcs_cmd) as *mut core::ffi::c_void));
    data_val = readl_relaxed(((tcs_cmd) as *const core::ffi::c_void));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_enable_int_pow_amp_vreg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Setup S3E TCS Addr: %x Data: %d\n\0".as_ptr()) as *mut u8), addr_val, data_val);
    config_done = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 2874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_dev_specific_power_on(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((((*(plat_priv)).dt_type) != ((((2 as i32)) as u32)))) || ((((*(plat_priv)).pwr_ctrl_mode) != ((0 as u32))))) {
        return (0 as i32);
    }
    ret = cnss_get_vreg_type(plat_priv, (0 as u32));
    if (ret) != 0 {
        return ret;
    }
    (*(plat_priv)).powered_on = (0 as u8);
    return cnss_power_on_device(plat_priv, ((0 as i32)) != 0);
}

// source line 2890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_read_gpio_status_on_link_down(mut plat_priv: *mut cnss_plat_data) {
    let mut pinctrl_info: *mut cnss_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pinctrl_info);
    let mut wlan_sw_ctrl_status: i32 = ((1 as i32)).wrapping_neg();
    let mut sw_ctrl_status: i32 = ((1 as i32)).wrapping_neg();
    let mut sw_ctrl_data_0_status: i32 = ((1 as i32)).wrapping_neg();
    let mut sw_ctrl_data_1_status: i32 = ((1 as i32)).wrapping_neg();
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_read_gpio_status_on_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return;
    }
    pinctrl_info = (((&raw mut (*(plat_priv)).pinctrl_info)) as *mut cnss_pinctrl_info);
    if (((*(pinctrl_info)).wlan_sw_ctrl_gpio) >= ((0 as i32))) {
        wlan_sw_ctrl_status = gpio_get_value((((*(pinctrl_info)).wlan_sw_ctrl_gpio) as u32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_read_gpio_status_on_link_down\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"wlan-sw-ctrl GPIO(%d) status = %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).wlan_sw_ctrl_gpio, wlan_sw_ctrl_status);
    }
    if (((*(pinctrl_info)).sw_ctrl_gpio) >= ((0 as i32))) {
        sw_ctrl_status = gpio_get_value((((*(pinctrl_info)).sw_ctrl_gpio) as u32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_read_gpio_status_on_link_down\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"sw-ctrl GPIO(%d) status = %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).sw_ctrl_gpio, sw_ctrl_status);
    }
    if (((*(pinctrl_info)).sw_ctrl_data_0_gpio) >= ((0 as i32))) {
        sw_ctrl_data_0_status = gpio_get_value((((*(pinctrl_info)).sw_ctrl_data_0_gpio) as u32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_read_gpio_status_on_link_down\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"sw-ctrl-data-0 GPIO(%d) status = %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).sw_ctrl_data_0_gpio, sw_ctrl_data_0_status);
    }
    if (((*(pinctrl_info)).sw_ctrl_data_1_gpio) >= ((0 as i32))) {
        sw_ctrl_data_1_status = gpio_get_value((((*(pinctrl_info)).sw_ctrl_data_1_gpio) as u32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_read_gpio_status_on_link_down\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"sw-ctrl-data-1 GPIO(%d) status = %d\n\0".as_ptr()) as *mut u8), (*(pinctrl_info)).sw_ctrl_data_1_gpio, sw_ctrl_data_1_status);
    }
}

// source line 2940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_power_ctrl_mode_init(mut plat_priv: *mut cnss_plat_data) {
    let mut ret: i32 = of_property_read_u32(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"power-ctrl-mode\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).pwr_ctrl_mode)) as *mut u32));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_ctrl_mode_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Failed to get power ctrl mode, ret %d\n\0".as_ptr()) as *mut u8), ret);
        (*(plat_priv)).pwr_ctrl_mode = (0 as u32);
    } else {
        if (((*(plat_priv)).pwr_ctrl_mode) >= ((((3 as i32)) as u32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_ctrl_mode_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Invalid power ctrl mode: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).pwr_ctrl_mode);
            (*(plat_priv)).pwr_ctrl_mode = (0 as u32);
        }
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_power_ctrl_mode_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Get power ctrl mode: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).pwr_ctrl_mode);
}

