// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc.c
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
    pub static lpass_cdc: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init.probe = Some(lpass_cdc_soc_codec_probe);
__init.remove = Some(lpass_cdc_soc_codec_remove);
__init } };
    pub static mut lpass_cdc_mclk_mux_tbl: [[u16; 2]; 5] = unsafe { { let mut __init: [[u16; 2]; 5] = core::mem::zeroed();
__init[0][0] = (0 as u16);
__init[0][1] = (((3 as i32)) as u16);
__init[1][0] = (0 as u16);
__init[1][1] = (((1 as i32)) as u16);
__init[2][0] = (0 as u16);
__init[2][1] = (((2 as i32)) as u16);
__init[3][0] = (0 as u16);
__init[3][1] = (((3 as i32)) as u16);
__init } };
    pub static mut lpass_cdc_info_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(lpass_cdc_version_read);
__init } };
    pub static lpass_cdc_ssr_ops: snd_event_ops = unsafe { { let mut __init: snd_event_ops = core::mem::zeroed();
__init.enable = Some(lpass_cdc_ssr_enable);
__init.disable = Some(lpass_cdc_ssr_disable);
__init } };
    pub static lpass_cdc_proc_ops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(lpass_cdc_proc_read);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static lpass_cdc_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 108u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 97u8;
__init[0].compatible[8] = 115u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 99u8;
__init[0].compatible[12] = 100u8;
__init[0].compatible[13] = 99u8;
__init } };
    pub static mut lpass_cdc_drv: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (lpass_cdc_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpass_cdc_probe);
__init.remove = Some(lpass_cdc_remove);
__init } };
}
use __globals::lpass_cdc;
use __globals::lpass_cdc_mclk_mux_tbl;
use __globals::lpass_cdc_info_ops;
use __globals::lpass_cdc_ssr_ops;
use __globals::lpass_cdc_proc_ops;
use __globals::lpass_cdc_dt_match;
use __globals::lpass_cdc_drv;

core::arch::global_asm!(".globl __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_dt_match\n.set __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_dt_match, lpass_cdc_dt_match\n.type __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_dt_match, %object\n.size __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, lpass_cdc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, lpass_cdc_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_set_port_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_set_port_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_clear_amic_tx_hold: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_clear_amic_tx_hold ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_get_device_ptr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_get_device_ptr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_get_rsc_clk_device_ptr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_get_rsc_clk_device_ptr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_register_res_clk: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_register_res_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_unregister_res_clk: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_unregister_res_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_dmic_clk_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_dmic_clk_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_is_va_macro_registered: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_is_va_macro_registered ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_register_macro: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_register_macro ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_unregister_macro: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_unregister_macro ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_notify_wcd_rx_clk: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_notify_wcd_rx_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_wsa_pa_on: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_wsa_pa_on ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_get_version: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_get_version ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_info_create_codec_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_info_create_codec_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_register_wake_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_register_wake_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_tx_mclk_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_tx_mclk_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_register_event_listener: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_register_event_listener ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_runtime_resume: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_runtime_resume ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_runtime_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_runtime_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_check_core_votes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_check_core_votes ; .previous");

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_set_port_map(mut component: *mut snd_soc_component, mut size: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut map: *mut swr_mstr_port_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_port_map);
    let mut idx: u16 = 0 as u16;
    if (((((!(!(component).is_null()))) || (((size) == ((0 as u32)))))) || ((!(!(data).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_is_valid_codec_dev((*(r#priv)).dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_set_port_map\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: invalid codec\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_set_port_map\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    map = ((data) as *mut swr_mstr_port_map);
    {
        idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < (size))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((*(map)).id) as isize))).set_port_map).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((*(map)).id) as isize))).set_port_map).unwrap_unchecked())(component, (*(map)).uc, (((13 as i32)) as u32), (((*(map)).swr_port_params) as *mut core::ffi::c_void));
            }
            { let __old = map; let __nv = __old.wrapping_offset(((1 as i32)) as isize); map = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 82
unsafe extern "C" fn lpass_cdc_ahb_write_device(mut io_base: *mut u8, mut reg: u16, mut value: u8) {
    let mut temp: u32 = ((((value) as u32)) & ((((255 as i32)) as u32)));
    iowrite32(temp, (((io_base).wrapping_offset((((reg) as i32)) as isize)) as *mut core::ffi::c_void));
}

// source line 90
unsafe extern "C" fn lpass_cdc_ahb_read_device(mut io_base: *mut u8, mut reg: u16, mut value: *mut u8) {
    let mut temp: u32 = ioread32((((io_base).wrapping_offset((((reg) as i32)) as isize)) as *const core::ffi::c_void));
    (*(value)) = ((temp) as u8);
}

// source line 99
unsafe extern "C" fn __lpass_cdc_reg_read(mut r#priv: *mut lpass_cdc_priv, mut macro_id: u16, mut reg: u16, mut val: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_ssr_err: {
        '__lbl_vote_err: {
            ret = (0 as i32);
            mutex_lock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
            if (!((*(r#priv)).dev_up)) {
                {  };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_ssr_err;
            }
            if !(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev).is_null() {
                pm_runtime_get_sync(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev);
                mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
                if ((((!((*(r#priv)).lpass_core_hw_vote).is_null()) && ((!(((*(r#priv)).core_hw_vote_count) != 0))))) || (((!((*(r#priv)).lpass_audio_hw_vote).is_null()) && ((!(((*(r#priv)).core_audio_vote_count) != 0)))))) {
                    break '__lbl_vote_err;
                }
            }
            lpass_cdc_ahb_read_device(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).io_base, reg, val);
        } // label: vote_err
        if !(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev).is_null() {
            mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
            pm_runtime_mark_last_busy(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev);
            pm_runtime_put_autosuspend(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev);
        }
    } // label: ssr_err
    mutex_unlock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 134
unsafe extern "C" fn __lpass_cdc_reg_write(mut r#priv: *mut lpass_cdc_priv, mut macro_id: u16, mut reg: u16, mut val: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_ssr_err: {
        '__lbl_vote_err: {
            ret = (0 as i32);
            mutex_lock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
            if (!((*(r#priv)).dev_up)) {
                {  };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_ssr_err;
            }
            if !(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev).is_null() {
                pm_runtime_get_sync(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev);
                mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
                if ((((!((*(r#priv)).lpass_core_hw_vote).is_null()) && ((!(((*(r#priv)).core_hw_vote_count) != 0))))) || (((!((*(r#priv)).lpass_audio_hw_vote).is_null()) && ((!(((*(r#priv)).core_audio_vote_count) != 0)))))) {
                    break '__lbl_vote_err;
                }
            }
            lpass_cdc_ahb_write_device(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).io_base, reg, val);
        } // label: vote_err
        if !(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev).is_null() {
            mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
            pm_runtime_mark_last_busy(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev);
            pm_runtime_put_autosuspend(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).dev);
        }
    } // label: ssr_err
    mutex_unlock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 168
unsafe extern "C" fn lpass_cdc_update_wcd_event(mut handle: *mut core::ffi::c_void, mut event: u16, mut data: u32) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = ((handle) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_update_wcd_event\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s:Invalid lpass_cdc priv handle\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_update_wcd_event\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((((event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((1 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((2 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((3 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((9 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((0 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((0 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((10 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((13 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((14 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((1 as i32)) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((15 as i32)) as u16), data);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_update_wcd_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: Invalid event %d trigger from wcd\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_update_wcd_event\0".as_ptr()) as *const u8), ((event) as i32));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 235
unsafe extern "C" fn lpass_cdc_register_notifier(mut handle: *mut core::ffi::c_void, mut nblock: *mut notifier_block, mut enable: bool) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = ((handle) as *mut lpass_cdc_priv);
    if (((!(!(r#priv).is_null()))) || ((!(!(nblock).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_register_notifier\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: lpass_cdc priv or nblock is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_notifier\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        return blocking_notifier_chain_register((((&raw mut (*(r#priv)).notifier)) as *mut blocking_notifier_head), nblock);
    }
    return blocking_notifier_chain_unregister((((&raw mut (*(r#priv)).notifier)) as *mut blocking_notifier_head), nblock);
}

// source line 253
unsafe extern "C" fn lpass_cdc_notifier_call(mut r#priv: *mut lpass_cdc_priv, mut data: u32) {
    {  };
    blocking_notifier_call_chain((((&raw mut (*(r#priv)).notifier)) as *mut blocking_notifier_head), ((data) as u64), (((*(r#priv)).wcd_dev) as *mut core::ffi::c_void));
}

// source line 261
unsafe extern "C" fn lpass_cdc_is_valid_child_dev(mut dev: *mut device) -> bool {
    if (of_device_is_compatible((((*((*(dev)).parent)).of_node) as *const device_node), ((b"qcom,lpass-cdc\0".as_ptr()) as *const u8))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 269
unsafe extern "C" fn lpass_cdc_is_valid_codec_dev(mut dev: *mut device) -> bool {
    if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,lpass-cdc\0".as_ptr()) as *const u8))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_clear_amic_tx_hold(mut dev: *mut device, mut adc_n: u16) {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut event: u16 = 0 as u16;
    let mut amic: u16 = (0 as u16);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clear_amic_tx_hold\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!(lpass_cdc_is_valid_codec_dev(dev))) {
        { {
}
_printk(((b"\x013%s: invalid codec\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clear_amic_tx_hold\0".as_ptr()) as *const u8)) };
        return;
    }
    r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clear_amic_tx_hold\0".as_ptr()) as *const u8));
 };
        return;
    }
    event = (((1 as i32)) as u16);
    if ((((adc_n) as i32)) == ((1 as i32))) {
        amic = (((1 as i32)) as u16);
    } else {
        if ((((adc_n) as i32)) == ((2 as i32))) {
            amic = (((2 as i32)) as u16);
        } else {
            if ((((adc_n) as i32)) == ((3 as i32))) {
                amic = (((2 as i32)) as u16);
            } else {
                if ((((adc_n) as i32)) == ((4 as i32))) {
                    amic = (((3 as i32)) as u16);
                } else {
                    return;
                }
            }
        }
    }
    lpass_cdc_notifier_call(r#priv, ((((((((amic) as i32)) << (((16 as i32)) as u32))) | (((event) as i32)))) as u32));
}

// source line 327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_get_device_ptr(mut dev: *mut device, mut macro_id: u16) -> *mut device {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_get_device_ptr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_device_ptr\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    if (!(lpass_cdc_is_valid_codec_dev(dev))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_get_device_ptr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid codec\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_device_ptr\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut lpass_cdc_priv);
    if (((!(!(r#priv).is_null()))) || (((((macro_id) as i32)) >= ((5 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_get_device_ptr\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null or invalid macro\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_device_ptr\0".as_ptr()) as *const u8));
 };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    return ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).dev;
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_get_rsc_clk_device_ptr(mut dev: *mut device) -> *mut device {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_get_rsc_clk_device_ptr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_rsc_clk_device_ptr\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    if (!(lpass_cdc_is_valid_codec_dev(dev))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_get_rsc_clk_device_ptr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid codec\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_rsc_clk_device_ptr\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_get_rsc_clk_device_ptr\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_rsc_clk_device_ptr\0".as_ptr()) as *const u8));
 };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    return (*(r#priv)).clk_dev;
}

// source line 380
unsafe extern "C" fn lpass_cdc_copy_dais_from_macro(mut r#priv: *mut lpass_cdc_priv) -> i32 {
    let mut dai_ptr: *mut snd_soc_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    let mut macro_idx: u16 = 0 as u16;
    if (!(!((*(r#priv)).lpass_cdc_dais).is_null())) {
        (*(r#priv)).lpass_cdc_dais = ((devm_kzalloc((*(r#priv)).dev, (((((*(r#priv)).num_dais) as u64)).wrapping_mul((208u64))), (3264 as u32))) as *mut snd_soc_dai_driver);
    }
    if (!(!((*(r#priv)).lpass_cdc_dais).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    dai_ptr = (*(r#priv)).lpass_cdc_dais;
    {
        macro_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = macro_idx; let __nv = (__old).wrapping_add(1); macro_idx = __nv; __old }; }
            if !(((((macro_idx) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).dai_ptr).is_null() {
                memcpy(((dai_ptr) as *mut core::ffi::c_void), ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).dai_ptr) as *const core::ffi::c_void), ((((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).num_dais) as u64)).wrapping_mul((208u64))));
                { let __old = dai_ptr; let __nv = __old.wrapping_offset((((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).num_dais) as i32)) as isize); dai_ptr = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_register_res_clk(mut dev: *mut device, mut rsc_clk_cb: Option<unsafe extern "C" fn(*mut device, u16) -> i32>) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (((!(!(dev).is_null()))) || ((!((rsc_clk_cb).is_some())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_register_res_clk\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev or rsc_clk_cb is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_res_clk\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_register_res_clk\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: child device :%pK not added yet\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_res_clk\0".as_ptr()) as *const u8), dev);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_register_res_clk\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_res_clk\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).clk_dev = dev;
    (*(r#priv)).rsc_clk_cb = rsc_clk_cb;
    return (0 as i32);
}

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_unregister_res_clk(mut dev: *mut device) {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_unregister_res_clk\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_unregister_res_clk\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_unregister_res_clk\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: child device :%pK not added\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_unregister_res_clk\0".as_ptr()) as *const u8), dev);
 };
            }
        }
        return;
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_unregister_res_clk\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_unregister_res_clk\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    (*(r#priv)).clk_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    (*(r#priv)).rsc_clk_cb = (Option::<unsafe extern "C" fn(*mut device, u16) -> i32>::None);
}

// source line 472
unsafe extern "C" fn lpass_cdc_dmic_clk_div_get(mut component: *mut snd_soc_component, mut mode: u32, mut mic_pair: u32) -> u8 {
    let mut r#priv: *mut lpass_cdc_priv = ((snd_soc_component_get_drvdata(component)) as *mut lpass_cdc_priv);
    let mut r#macro: i32 = (if (mode) != 0 { (3 as i32) } else { (0 as i32) });
    let mut ret: i32 = (0 as i32);
    if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((r#macro) as isize))).clk_div_get).is_some() {
        ret = ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((r#macro) as isize))).clk_div_get).unwrap_unchecked())(component, mic_pair);
        if ((ret) >= ((0 as i32))) {
            return ((ret) as u8);
        }
    }
    return (((1 as i32)) as u8);
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_dmic_clk_enable(mut component: *mut snd_soc_component, mut dmic: u32, mut tx_mode: u32, mut enable: bool) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = ((snd_soc_component_get_drvdata(component)) as *mut lpass_cdc_priv);
    let mut dmic_clk_en: u8 = (((1 as i32)) as u8);
    let mut dmic_clk_reg: u16 = (0 as u16);
    let mut dmic_clk_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut dmic_tx_clk_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut dmic_va_clk_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut dmic_clk_div: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut freq_change_mask: u8 = (0 as u8);
    let mut clk_div: u8 = (0 as u8);
    let mut mic_pair: u32 = (0 as u32);
    {  };
    match ((dmic) as i128) {
        0 | 1 => '__kf_sw_1: {
            dmic_va_clk_cnt = (((&raw mut (*(r#priv)).dmic_0_1_va_clk_cnt)) as *mut i32);
            dmic_tx_clk_cnt = (((&raw mut (*(r#priv)).dmic_0_1_tx_clk_cnt)) as *mut i32);
            dmic_clk_div = (((&raw mut (*(r#priv)).dmic_0_1_clk_div)) as *mut u8);
            dmic_clk_reg = (((12420 as i32)) as u16);
            freq_change_mask = (((1 as i32)) as u8);
            mic_pair = (0 as u32);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            dmic_va_clk_cnt = (((&raw mut (*(r#priv)).dmic_2_3_va_clk_cnt)) as *mut i32);
            dmic_tx_clk_cnt = (((&raw mut (*(r#priv)).dmic_2_3_tx_clk_cnt)) as *mut i32);
            dmic_clk_div = (((&raw mut (*(r#priv)).dmic_2_3_clk_div)) as *mut u8);
            dmic_clk_reg = (((12424 as i32)) as u16);
            freq_change_mask = (((2 as i32)) as u8);
            mic_pair = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            dmic_va_clk_cnt = (((&raw mut (*(r#priv)).dmic_4_5_va_clk_cnt)) as *mut i32);
            dmic_tx_clk_cnt = (((&raw mut (*(r#priv)).dmic_4_5_tx_clk_cnt)) as *mut i32);
            dmic_clk_div = (((&raw mut (*(r#priv)).dmic_4_5_clk_div)) as *mut u8);
            dmic_clk_reg = (((12428 as i32)) as u16);
            freq_change_mask = (((4 as i32)) as u8);
            mic_pair = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 | 7 => '__kf_sw_1: {
            dmic_va_clk_cnt = (((&raw mut (*(r#priv)).dmic_6_7_va_clk_cnt)) as *mut i32);
            dmic_tx_clk_cnt = (((&raw mut (*(r#priv)).dmic_6_7_tx_clk_cnt)) as *mut i32);
            dmic_clk_div = (((&raw mut (*(r#priv)).dmic_6_7_clk_div)) as *mut u8);
            dmic_clk_reg = (((12432 as i32)) as u16);
            freq_change_mask = (((8 as i32)) as u8);
            mic_pair = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_dmic_clk_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid DMIC Selection\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_dmic_clk_enable\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    dmic_clk_cnt = (if (tx_mode) != 0 { dmic_va_clk_cnt } else { dmic_tx_clk_cnt });
    {  };
    if enable {
        clk_div = lpass_cdc_dmic_clk_div_get(component, tx_mode, mic_pair);
        { let __lp = (dmic_clk_cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((*(dmic_va_clk_cnt))).wrapping_add((*(dmic_tx_clk_cnt))))) == ((1 as i32))) {
            snd_soc_component_update_bits(component, (((12436 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), (((14 as i32)) as u32), ((((((clk_div) as i32)) << (((1 as i32)) as u32))) as u32));
            snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), ((dmic_clk_en) as u32), ((dmic_clk_en) as u32));
        } else {
            if (((((*(dmic_clk_div))) as i32)) > (((clk_div) as i32))) {
                snd_soc_component_update_bits(component, (((12436 as i32)) as u32), ((freq_change_mask) as u32), ((freq_change_mask) as u32));
                snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), (((14 as i32)) as u32), ((((((clk_div) as i32)) << (((1 as i32)) as u32))) as u32));
                snd_soc_component_update_bits(component, (((12436 as i32)) as u32), ((freq_change_mask) as u32), (0 as u32));
            } else {
                clk_div = (*(dmic_clk_div));
            }
        }
        (*(dmic_clk_div)) = clk_div;
    } else {
        { let __lp = (dmic_clk_cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((((*(dmic_va_clk_cnt))).wrapping_add((*(dmic_tx_clk_cnt))))) == ((0 as i32))) {
            snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), ((dmic_clk_en) as u32), (0 as u32));
            clk_div = (0 as u8);
            snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), (((14 as i32)) as u32), ((((((clk_div) as i32)) << (((1 as i32)) as u32))) as u32));
        } else {
            if (((*(dmic_clk_cnt))) == ((0 as i32))) {
                clk_div = lpass_cdc_dmic_clk_div_get(component, (((!((tx_mode) != 0))) as u32), mic_pair);
                if (((((*(dmic_clk_div))) as i32)) != (((clk_div) as i32))) {
                    snd_soc_component_update_bits(component, (((12436 as i32)) as u32), ((freq_change_mask) as u32), ((freq_change_mask) as u32));
                    snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), (((14 as i32)) as u32), ((((((clk_div) as i32)) << (((1 as i32)) as u32))) as u32));
                    snd_soc_component_update_bits(component, (((12436 as i32)) as u32), ((freq_change_mask) as u32), (0 as u32));
                }
            }
        }
        (*(dmic_clk_div)) = clk_div;
    }
    return (0 as i32);
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_is_va_macro_registered(mut dev: *mut device) -> bool {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_is_va_macro_registered\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_is_va_macro_registered\0".as_ptr()) as *const u8)) };
}
 };
        return ((0 as i32)) != 0;
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_is_va_macro_registered\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: child device calling is not added yet\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_is_va_macro_registered\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_is_va_macro_registered\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_is_va_macro_registered\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    return (*((((&raw mut (*(r#priv)).macros_supported)) as *mut bool)).wrapping_offset(((3 as i32)) as isize));
}

// source line 643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_register_macro(mut dev: *mut device, mut macro_id: u16, mut ops: *mut macro_ops) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(dev).is_null()))) || ((!(!(ops).is_null())))) {
        { {
}
_printk(((b"\x013%s: dev or ops is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_macro\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: child device for macro:%d not added yet\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_macro\0".as_ptr()) as *const u8), ((macro_id) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (((!(!(r#priv).is_null()))) || (((((macro_id) as i32)) >= ((5 as i32))))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null or invalid macro\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_macro\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).clk_id_req = (*(ops)).clk_id_req;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).default_clk_id = (*(ops)).default_clk_id;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).init = (*(ops)).init;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).exit = (*(ops)).exit;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).io_base = (*(ops)).io_base;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).num_dais = (*(ops)).num_dais;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).dai_ptr = (*(ops)).dai_ptr;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).event_handler = (*(ops)).event_handler;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).set_port_map = (*(ops)).set_port_map;
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).dev = dev;
    (*((((&raw mut (*(r#priv)).current_mclk_mux_macro)) as *mut u16)).wrapping_offset((macro_id) as isize)) = (*((((((((&raw mut (lpass_cdc_mclk_mux_tbl))) as *mut [u16; 2])).wrapping_offset((macro_id) as isize))) as *mut u16)).wrapping_offset(((0 as i32)) as isize));
    if ((((macro_id) as i32)) == ((0 as i32))) {
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).reg_wake_irq = (*(ops)).reg_wake_irq;
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).reg_evt_listener = (*(ops)).reg_evt_listener;
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).clk_enable = (*(ops)).clk_enable;
    }
    if ((((((macro_id) as i32)) == ((0 as i32)))) || (((((macro_id) as i32)) == ((3 as i32))))) {
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).clk_div_get = (*(ops)).clk_div_get;
    }
    if ((((macro_id) as i32)) == ((3 as i32))) {
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).reg_wake_irq = (*(ops)).reg_wake_irq;
    }
    mutex_lock((((&raw mut (*(r#priv)).macro_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(r#priv)).num_dais)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((((*(ops)).num_dais) as i32)) as u16)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(r#priv)).num_macros_registered)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*((((&raw mut (*(r#priv)).macros_supported)) as *mut bool)).wrapping_offset((macro_id) as isize)) = ((1 as i32)) != 0;
    { {
}
_dev_info(((dev) as *const device), ((b"%s: register macro successful:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_macro\0".as_ptr()) as *const u8), ((macro_id) as i32));
 };
    if (((((*(r#priv)).num_macros_registered) as i32)) == ((((*(r#priv)).num_macros) as i32))) {
        ret = lpass_cdc_copy_dais_from_macro(r#priv);
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: copy_dais failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_macro\0".as_ptr()) as *const u8));
 };
            mutex_unlock((((&raw mut (*(r#priv)).macro_lock)) as *mut mutex));
            return ret;
        }
        if (((((*((((&raw mut (*(r#priv)).macros_supported)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
            (*((((((((&raw mut (lpass_cdc_mclk_mux_tbl))) as *mut [u16; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u16);
            (*((((&raw mut (*(r#priv)).current_mclk_mux_macro)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((2 as i32)) as u16);
            (*((((((((&raw mut (lpass_cdc_mclk_mux_tbl))) as *mut [u16; 2])).wrapping_offset(((3 as i32)) as isize))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u16);
            (*((((&raw mut (*(r#priv)).current_mclk_mux_macro)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((3 as i32)) as u16);
        }
        ret = snd_soc_register_component((*(dev)).parent, (((&raw const (lpass_cdc))) as *const snd_soc_component_driver), (*(r#priv)).lpass_cdc_dais, (((*(r#priv)).num_dais) as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: register codec failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_macro\0".as_ptr()) as *const u8));
 };
            mutex_unlock((((&raw mut (*(r#priv)).macro_lock)) as *mut mutex));
            return ret;
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).macro_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_unregister_macro(mut dev: *mut device, mut macro_id: u16) {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_unregister_macro\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_unregister_macro\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_unregister_macro\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: macro:%d not in valid registered macro-list\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_unregister_macro\0".as_ptr()) as *const u8), ((macro_id) as i32));
 };
            }
        }
        return;
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (((!(!(r#priv).is_null()))) || (((((macro_id) as i32)) >= ((5 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_unregister_macro\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null or invalid macro\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_unregister_macro\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).init = (Option::<unsafe extern "C" fn(*mut snd_soc_component) -> i32>::None);
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).num_dais = (0 as u16);
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).dai_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).event_handler = (Option::<unsafe extern "C" fn(*mut snd_soc_component, u16, u32) -> i32>::None);
    ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if ((((macro_id) as i32)) == ((0 as i32))) {
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).reg_wake_irq = (Option::<unsafe extern "C" fn(*mut snd_soc_component, u32) -> i32>::None);
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).reg_evt_listener = (Option::<unsafe extern "C" fn(*mut snd_soc_component, bool) -> i32>::None);
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).clk_enable = (Option::<unsafe extern "C" fn(*mut snd_soc_component, bool) -> i32>::None);
    }
    if ((((((macro_id) as i32)) == ((0 as i32)))) || (((((macro_id) as i32)) == ((3 as i32))))) {
        ((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).clk_div_get = (Option::<unsafe extern "C" fn(*mut snd_soc_component, u32) -> i32>::None);
    }
    { let __lp = ((&raw mut (*(r#priv)).num_dais)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_id) as isize))).num_dais) as i32)) as u16)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(r#priv)).num_macros_registered)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((((((*(r#priv)).num_macros) as i32)).wrapping_sub((1 as i32)))) == ((((*(r#priv)).num_macros_registered) as i32))) {
        snd_soc_unregister_component_by_driver((*(dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    }
}

// source line 769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_notify_wcd_rx_clk(mut dev: *mut device, mut is_native_on: bool) {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut val: u32 = 0 as u32;
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_notify_wcd_rx_clk\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_notify_wcd_rx_clk\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_notify_wcd_rx_clk\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: not a valid child dev\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_notify_wcd_rx_clk\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_notify_wcd_rx_clk\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_notify_wcd_rx_clk\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    if is_native_on {
        val = (((2 as i32)) as u32);
    } else {
        val = (0 as u32);
    }
    lpass_cdc_notifier_call(r#priv, ((((val) << (((16 as i32)) as u32))) | ((((7 as i32)) as u32))));
}

// source line 799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_wsa_pa_on(mut dev: *mut device, mut adie_lb: bool) {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_pa_on\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_pa_on\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_pa_on\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: not a valid child dev\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_pa_on\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_pa_on\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_pa_on\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    if adie_lb {
        lpass_cdc_notifier_call(r#priv, (((6 as i32)) as u32));
    } else {
        lpass_cdc_notifier_call(r#priv, (((5 as i32)) as u32));
    }
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_get_version(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_version\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_is_valid_child_dev(dev))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: child device for macro not added yet\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_version\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_get_version\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(r#priv)).version) as i32);
}

// source line 848
unsafe extern "C" fn lpass_cdc_version_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    r#priv = (((*(entry)).private_data) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_version_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: lpass_cdc priv is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_version_read\0".as_ptr()) as *const u8)) };
}
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(r#priv)).version) as i128) {
        1 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"LPASS-CDC_1_0\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"LPASS-CDC_1_1\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"LPASS-CDC_1_2\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"LPASS-CDC_2_1\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"LPASS-CDC_2_5\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"LPASS-CDC_2_6\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"VER_UNDEFINED\n\0".as_ptr()) as *const u8));
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 890
unsafe extern "C" fn lpass_cdc_ssr_enable(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = ((data) as *mut lpass_cdc_priv);
    let mut macro_idx: i32 = 0 as i32;
    if (*(r#priv)).initial_boot {
        (*(r#priv)).initial_boot = ((0 as i32)) != 0;
        return (0 as i32);
    }
    if ((*(r#priv)).rsc_clk_cb).is_some() {
        (((*(r#priv)).rsc_clk_cb).unwrap_unchecked())((*(r#priv)).clk_dev, (((5 as i32)) as u16));
    }
    {
        macro_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = macro_idx; let __nv = (__old).wrapping_add(1); macro_idx = __nv; __old }; }
            if !(((macro_idx) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((7 as i32)) as u16), (0 as u32));
            }
        }
    }
    mutex_lock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    (*(r#priv)).pre_dev_up = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    if ((*(r#priv)).rsc_clk_cb).is_some() {
        (((*(r#priv)).rsc_clk_cb).unwrap_unchecked())((*(r#priv)).clk_dev, (((11 as i32)) as u16));
    }
    {
        macro_idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = macro_idx; let __nv = (__old).wrapping_add(1); macro_idx = __nv; __old }; }
            if !(((macro_idx) < ((5 as i32)))) { break '__kf_loop_2; }
            if (!((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).is_some())) {
                continue '__kf_loop_2;
            }
            ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((12 as i32)) as u16), (0 as u32));
        }
    }
    regcache_cache_only((*(r#priv)).regmap, ((0 as i32)) != 0);
    mutex_lock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    (*(r#priv)).dev_up = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    regcache_mark_dirty((*(r#priv)).regmap);
    lpass_cdc_clk_rsc_enable_all_clocks((*(r#priv)).clk_dev, ((1 as i32)) != 0);
    regcache_sync((*(r#priv)).regmap);
    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
    lpass_cdc_clk_rsc_enable_all_clocks((*(r#priv)).clk_dev, ((0 as i32)) != 0);
    {
        macro_idx = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = macro_idx; let __nv = (__old).wrapping_add(1); macro_idx = __nv; __old }; }
            if !(((macro_idx) < ((5 as i32)))) { break '__kf_loop_3; }
            if (!((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).is_some())) {
                continue '__kf_loop_3;
            }
            ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((5 as i32)) as u16), (0 as u32));
        }
    }
    lpass_cdc_notifier_call(r#priv, (((4 as i32)) as u32));
    return (0 as i32);
}

// source line 947
unsafe extern "C" fn lpass_cdc_ssr_disable(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut r#priv: *mut lpass_cdc_priv = ((data) as *mut lpass_cdc_priv);
    let mut macro_idx: i32 = 0 as i32;
    if (!((*(r#priv)).dev_up)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_ssr_disable\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_ssr_disable\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    regcache_cache_only((*(r#priv)).regmap, ((1 as i32)) != 0);
    mutex_lock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    (*(r#priv)).dev_up = ((0 as i32)) != 0;
    (*(r#priv)).pre_dev_up = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    if ((*(r#priv)).rsc_clk_cb).is_some() {
        (((*(r#priv)).rsc_clk_cb).unwrap_unchecked())((*(r#priv)).clk_dev, (((4 as i32)) as u16));
    }
    {
        macro_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = macro_idx; let __nv = (__old).wrapping_add(1); macro_idx = __nv; __old }; }
            if !(((macro_idx) < ((5 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).is_some())) {
                continue '__kf_loop_1;
            }
            ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).event_handler).unwrap_unchecked())((*(r#priv)).component, (((4 as i32)) as u16), (0 as u32));
        }
    }
    lpass_cdc_notifier_call(r#priv, (((3 as i32)) as u32));
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_info_create_codec_entry(mut codec_root: *mut snd_info_entry, mut component: *mut snd_soc_component) -> i32 {
    let mut version_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    if (((!(!(codec_root).is_null()))) || ((!(!(component).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut lpass_cdc_priv);
    if !((*(r#priv)).entry).is_null() {
        {  };
        return (0 as i32);
    }
    card = (*(component)).card;
    (*(r#priv)).entry = snd_info_create_module_entry((*(codec_root)).module, ((b"lpass-cdc\0".as_ptr()) as *const u8), codec_root);
    if (!(!((*(r#priv)).entry).is_null())) {
        {  };
        return ((12 as i32)).wrapping_neg();
    }
    (*((*(r#priv)).entry)).mode = (((16749 as i32)) as u16);
    if ((snd_info_register((*(r#priv)).entry)) < ((0 as i32))) {
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    version_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"version\0".as_ptr()) as *const u8), (*(r#priv)).entry);
    if (!(!(version_entry).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_info_create_codec_entry\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: failed to create lpass_cdc version entry\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_info_create_codec_entry\0".as_ptr()) as *const u8));
 };
            }
        }
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(version_entry)).private_data = ((r#priv) as *mut core::ffi::c_void);
    (*(version_entry)).size = (((32 as i32)) as i64);
    (*(version_entry)).content = (((1 as i32)) as u16);
    ((*(version_entry)).c).ops = (((((&raw mut (lpass_cdc_info_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(version_entry)) < ((0 as i32))) {
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(r#priv)).version_entry = version_entry;
    return (0 as i32);
}

// source line 1060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_register_wake_irq(mut component: *mut snd_soc_component, mut ipc_wakeup: u32) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_is_valid_codec_dev((*(r#priv)).dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_register_wake_irq\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid codec\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_wake_irq\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).reg_wake_irq).is_some() {
        ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((3 as i32)) as isize))).reg_wake_irq).unwrap_unchecked())(component, ipc_wakeup);
    }
    return (0 as i32);
}

// source line 1093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_tx_mclk_enable(mut component: *mut snd_soc_component, mut enable: bool) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut ret: i32 = (0 as i32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_is_valid_codec_dev((*(r#priv)).dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid codec\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_mclk_enable\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((0 as i32)) as isize))).clk_enable).is_some() {
        ret = ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((0 as i32)) as isize))).clk_enable).unwrap_unchecked())(component, enable);
    }
    return ret;
}

// source line 1128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_register_event_listener(mut component: *mut snd_soc_component, mut enable: bool) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut ret: i32 = (0 as i32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_is_valid_codec_dev((*(r#priv)).dev))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_register_event_listener\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid codec\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_register_event_listener\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((0 as i32)) as isize))).reg_evt_listener).is_some() {
        ret = ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset(((0 as i32)) as isize))).reg_evt_listener).unwrap_unchecked())(component, enable);
    }
    return ret;
}

// source line 1154
unsafe extern "C" fn lpass_cdc_soc_codec_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut macro_idx: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut core_id_0: u8 = 0 as u8;
    let mut core_id_1: u8 = 0 as u8;
    let mut core_id_2: u8 = 0 as u8;
    '__lbl_err: {
        r#priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut lpass_cdc_priv);
        ret = (0 as i32);
        core_id_0 = (0 as u8);
        core_id_1 = (0 as u8);
        core_id_2 = (0 as u8);
        snd_soc_component_init_regmap(component, (*(r#priv)).regmap);
        if (!(((*(r#priv)).version) != 0)) {
            if (((((*(r#priv)).num_macros_registered) as i32)) == ((1 as i32))) {
                (*(r#priv)).version = (((1 as i32)) as u32);
            } else {
                if (((((*(r#priv)).num_macros_registered) as i32)) == ((2 as i32))) {
                    (*(r#priv)).version = (((2 as i32)) as u32);
                } else {
                    if (((((*(r#priv)).num_macros_registered) as i32)) > ((2 as i32))) {
                        (*(r#priv)).version = (((3 as i32)) as u32);
                    }
                }
            }
        }
        core_id_0 = ((snd_soc_component_read(component, (((12480 as i32)) as u32))) as u8);
        core_id_1 = ((snd_soc_component_read(component, (((12484 as i32)) as u32))) as u8);
        core_id_2 = ((snd_soc_component_read(component, (((12488 as i32)) as u32))) as u8);
        if ((((((core_id_0) as i32)) == ((1 as i32)))) && (((((core_id_1) as i32)) == ((15 as i32))))) {
            (*(r#priv)).version = (((4 as i32)) as u32);
        }
        if ((((((core_id_0) as i32)) == ((2 as i32)))) && (((((core_id_1) as i32)) == ((14 as i32))))) {
            (*(r#priv)).version = (((5 as i32)) as u32);
        }
        if ((((((core_id_0) as i32)) == ((2 as i32)))) && (((((core_id_1) as i32)) == ((15 as i32))))) {
            (*(r#priv)).version = (((6 as i32)) as u32);
        }
        if ((((((((core_id_0) as i32)) == ((2 as i32)))) && (((((core_id_1) as i32)) == ((15 as i32)))))) && (((((((core_id_2) as i32)) == ((96 as i32)))) || (((((core_id_2) as i32)) == ((97 as i32))))))) {
            (*(r#priv)).version = (((7 as i32)) as u32);
        }
        {
            macro_idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = macro_idx; let __nv = (__old).wrapping_add(1); macro_idx = __nv; __old }; }
                if !(((macro_idx) < ((5 as i32)))) { break '__kf_loop_1; }
                if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).init).is_some() {
                    ret = ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).init).unwrap_unchecked())(component);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: init for macro %d failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_soc_codec_probe\0".as_ptr()) as *const u8), macro_idx);
 };
                        break '__lbl_err;
                    }
                }
            }
        }
        (*(r#priv)).component = component;
        ret = snd_event_client_register((*(r#priv)).dev, (((&raw const (lpass_cdc_ssr_ops))) as *const snd_event_ops), ((r#priv) as *mut core::ffi::c_void));
        if (!((ret) != 0)) {
            snd_event_notify((*(r#priv)).dev, (((1 as i32)) as u32));
        } else {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Registration with SND event FWK failed ret = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_soc_codec_probe\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_err;
        }
        if !(of_find_property((((*((*((*(component)).card)).dev)).of_node) as *const device_node), ((b"qcom,unsupported-typec-analog-acc\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s: typec_analog_acc is unsupported\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_soc_codec_probe\0".as_ptr()) as *const u8));
 };
            ret = typec_analog_acc_init(component);
            if (!((ret) != 0)) {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: init typec analog accessory failed ret = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_soc_codec_probe\0".as_ptr()) as *const u8), ret);
 };
            }
        }
        {  };
    } // label: err
    return ret;
    0 as i32
}

// source line 1236
unsafe extern "C" fn lpass_cdc_soc_codec_remove(mut component: *mut snd_soc_component) {
    let mut r#priv: *mut lpass_cdc_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut lpass_cdc_priv);
    let mut macro_idx: i32 = 0 as i32;
    snd_event_client_deregister((*(r#priv)).dev);
    {
        macro_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = macro_idx; let __nv = (__old).wrapping_add(1); macro_idx = __nv; __old }; }
            if !(((macro_idx) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).exit).is_some() {
                ((((*((((&raw mut (*(r#priv)).macro_params)) as *mut macro_ops)).wrapping_offset((macro_idx) as isize))).exit).unwrap_unchecked())(component);
            }
        }
    }
    return;
}

// source line 1256
unsafe extern "C" fn lpass_cdc_add_child_devices(mut work: *mut work_struct) {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut split_codec: bool = false;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut platdata: *mut wcd_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_ctrl_platform_data);
    let mut plat_dev_name: [u8; 80] = core::mem::zeroed::<[u8; 80]>();
    '__lbl_err: {
        '__lbl_fail_pdev_add: {
            split_codec = ((0 as i32)) != 0;
            ret = (0 as i32);
            count = (0 as i32);
            platdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_ctrl_platform_data);
            plat_dev_name = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
            r#priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((720 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lpass_cdc_priv) };
            if (!(!(r#priv).is_null())) {
                { {
}
_printk(((b"\x013%s: Memory for lpass_cdc priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_add_child_devices\0".as_ptr()) as *const u8)) };
                return;
            }
            if (((!(!((*(r#priv)).dev).is_null()))) || ((!(!((*((*(r#priv)).dev)).of_node).is_null())))) {
                { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: DT node for lpass_cdc does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_add_child_devices\0".as_ptr()) as *const u8));
 };
                return;
            }
            platdata = (((&raw mut (*(r#priv)).plat_data)) as *mut wcd_ctrl_platform_data);
            (*(r#priv)).child_count = (0 as u16);
            {
                node = of_get_next_available_child((((*((*(r#priv)).dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child((((*((*(r#priv)).dev)).of_node) as *const device_node), node); node = __v; __v }; }
                    if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    split_codec = ((0 as i32)) != 0;
                    if !(of_find_property(((node) as *const device_node), ((b"qcom,split-codec\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                        split_codec = ((1 as i32)) != 0;
                        {  };
                    }
                    sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), (*(node)).name, (((79 as i32)) as u64));
                    pdev = platform_device_alloc((((((&raw mut (plat_dev_name))) as *mut u8)) as *const u8), ((1 as i32)).wrapping_neg());
                    if (!(!(pdev).is_null())) {
                        { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: pdev memory alloc failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_add_child_devices\0".as_ptr()) as *const u8));
 };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ((*(pdev)).dev).parent = (*(r#priv)).dev;
                    ((*(pdev)).dev).of_node = node;
                    (*((*(r#priv)).dev)).platform_data = ((platdata) as *mut core::ffi::c_void);
                    if split_codec {
                        (*(r#priv)).wcd_dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    }
                    ret = platform_device_add(pdev);
                    if (ret) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot add platform device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_add_child_devices\0".as_ptr()) as *const u8));
 };
                        platform_device_put(pdev);
                        break '__lbl_fail_pdev_add;
                    }
                    if (((((*(r#priv)).child_count) as i32)) < ((6 as i32))) {
                        (*((((&raw mut (*(r#priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).child_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = pdev;
                    } else {
                        break '__lbl_err;
                    }
                }
            }
            return;
        } // label: fail_pdev_add
        {
            count = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((((*(r#priv)).child_count) as i32)))) { break '__kf_loop_2; }
                platform_device_put((*((((&raw mut (*(r#priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
            }
        }
    } // label: err
    return;
}

// source line 1329
unsafe extern "C" fn regdump_read(mut map: *mut regmap, mut baseReg: i32, mut endReg: i32, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut pos: u64 = (0 as u64);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg_val: u32 = (0 as u32);
    let mut reg_len: u32 = (0 as u32);
    let mut reg_val_len: u32 = (0 as u32);
    let mut regdump_wr_len: u32 = (0 as u32);
    i = (((((*(ppos))) as i32)).wrapping_add(baseReg));
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    reg_len = ((scnprintf(buf, count, ((b"%x\0".as_ptr()) as *const u8), endReg)) as u32);
    reg_val_len = (((2 as i32)) as u32);
    regdump_wr_len = ((((reg_len).wrapping_add(reg_val_len))).wrapping_add((((3 as i32)) as u32)));
    regcache_cache_bypass(map, ((1 as i32)) != 0);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((((i) >= ((0 as i32)))) && (((i) <= (endReg))))) { break '__kf_loop_1; }
            if ((((pos).wrapping_add(((regdump_wr_len) as u64)))) >= (count)) {
                (0 as i32);
                break '__kf_loop_1;
            }
            scnprintf((buf).wrapping_offset((pos) as isize), ((count).wrapping_sub(pos)), ((b"%.*x: \0".as_ptr()) as *const u8), reg_len, i);
            { let __old = pos; let __nv = __old.wrapping_add(((((reg_len).wrapping_add((((2 as i32)) as u32)))) as u64)); pos = __nv; __nv };
            ret = regmap_read(map, ((i) as u32), (((&raw mut (reg_val))) as *mut u32));
            if ((ret) == ((0 as i32))) {
                scnprintf((buf).wrapping_offset((pos) as isize), ((count).wrapping_sub(pos)), ((b"%.*x\0".as_ptr()) as *const u8), reg_val_len, reg_val);
            } else {
                memset((((buf).wrapping_offset((pos) as isize)) as *mut core::ffi::c_void), (88 as i32), ((reg_val_len) as u64));
            }
            { let __old = pos; let __nv = __old.wrapping_add(((reg_val_len) as u64)); pos = __nv; __nv };
            (*(buf).wrapping_offset(({ let __old = pos; let __nv = (__old).wrapping_add(1); pos = __nv; __old }) as isize)) = (((10 as i32)) as u8);
        }
    }
    regcache_cache_bypass(map, ((0 as i32)) != 0);
    (*(ppos)) = ((i) as i64);
    ret = ((pos) as i32);
    if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), pos)) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ret;
}

// source line 1386
unsafe extern "C" fn lpass_cdc_proc_read(mut filep: *mut file, mut buf: *mut u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    if (((((((((!((size) != 0))) || ((!(!(filep).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(buf).is_null()))))) || ((((*(ppos))) < ((0 as i64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    r#priv = ((pde_data(((file_inode(((filep) as *const file))) as *const inode))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = ((regdump_read((*(r#priv)).regmap, (0 as i32), (19428 as i32), buf, size, ppos)) as i64);
    return ret;
}

// source line 1406
unsafe extern "C" fn lpass_cdc_probe(mut pdev: *mut platform_device) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut num_macros: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    let mut lpass_core_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut lpass_audio_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut cdc_proc_regdump_file: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    r#priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (1016u64), (3264 as u32))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,num-macros\0".as_ptr()) as *const u8), (((&raw mut (num_macros))) as *mut u32));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:num-macros property not found\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_probe\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    (*(r#priv)).num_macros = ((num_macros) as u16);
    if (((((*(r#priv)).num_macros) as i32)) > ((5 as i32))) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:num_macros(%d) > MAX_MACRO(%d) than supported\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_probe\0".as_ptr()) as *const u8), (((*(r#priv)).num_macros) as i32), (5 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,lpass-cdc-version\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).version)) as *mut u32));
    if (ret) != 0 {
        {  };
        ret = (0 as i32);
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __init_rwsem((((&raw mut (*((((&raw mut (*(r#priv)).notifier)) as *mut blocking_notifier_head))).rwsem)) as *mut rw_semaphore), ((b"&(&priv->notifier)->rwsem\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*((((&raw mut (*(r#priv)).notifier)) as *mut blocking_notifier_head))).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    }
    (*(r#priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(r#priv)).dev_up = ((1 as i32)) != 0;
    (*(r#priv)).pre_dev_up = ((1 as i32)) != 0;
    (*(r#priv)).initial_boot = ((1 as i32)) != 0;
    (*(r#priv)).regmap = lpass_cdc_regmap_init((*(r#priv)).dev, (((&raw const (lpass_cdc_regmap_config))) as *const regmap_config));
    if IS_ERR_OR_NULL((((((*(r#priv)).regmap) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:regmap init failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_probe\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    devm_regmap_qti_debugfs_register((*(r#priv)).dev, (*(r#priv)).regmap);
    (*(r#priv)).lpass_cdc_proc_entry = proc_mkdir(((b"lpass_cdc_reginfo\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    if !((*(r#priv)).lpass_cdc_proc_entry).is_null() {
        cdc_proc_regdump_file = proc_create_data(((b"lpass_cdc_regdump\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(r#priv)).lpass_cdc_proc_entry, (((&raw const (lpass_cdc_proc_ops))) as *const proc_ops), ((r#priv) as *mut core::ffi::c_void));
        if (!(!(cdc_proc_regdump_file).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error creating proc read file interface\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_probe\0".as_ptr()) as *const u8));
 };
            proc_remove((*(r#priv)).lpass_cdc_proc_entry);
            (*(r#priv)).lpass_cdc_proc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        }
    } else {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error creating proc dir interface\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_probe\0".as_ptr()) as *const u8));
 };
    }
    (*(r#priv)).read_dev = Some(__lpass_cdc_reg_read);
    (*(r#priv)).write_dev = Some(__lpass_cdc_reg_write);
    ((*(r#priv)).plat_data).handle = ((r#priv) as *mut core::ffi::c_void);
    ((*(r#priv)).plat_data).update_wcd_event = Some(lpass_cdc_update_wcd_event);
    ((*(r#priv)).plat_data).register_notifier = Some(lpass_cdc_register_notifier);
    (*(r#priv)).core_hw_vote_count = (0 as i32);
    (*(r#priv)).core_audio_vote_count = (0 as i32);
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((r#priv) as *mut core::ffi::c_void));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).macro_lock)) as *mut mutex), ((b"&priv->macro_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).io_lock)) as *mut mutex), ((b"&priv->io_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex), ((b"&priv->clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex), ((b"&priv->vote_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(r#priv)).lpass_cdc_add_child_devices_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(r#priv)).lpass_cdc_add_child_devices_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).lpass_cdc_add_child_devices_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(r#priv)).lpass_cdc_add_child_devices_work)) as *mut work_struct))).func = Some(lpass_cdc_add_child_devices);
        }
    }
    lpass_core_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_core_hw_vote\0".as_ptr()) as *const u8));
    if __kforge_is_err(((lpass_core_hw_vote) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((lpass_core_hw_vote) as *const core::ffi::c_void))) as i32);
        {  };
        lpass_core_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        ret = (0 as i32);
    }
    (*(r#priv)).lpass_core_hw_vote = lpass_core_hw_vote;
    lpass_audio_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_audio_hw_vote\0".as_ptr()) as *const u8));
    if __kforge_is_err(((lpass_audio_hw_vote) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((lpass_audio_hw_vote) as *const core::ffi::c_void))) as i32);
        {  };
        lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        ret = (0 as i32);
    }
    (*(r#priv)).lpass_audio_hw_vote = lpass_audio_hw_vote;
    schedule_work((((&raw mut (*(r#priv)).lpass_cdc_add_child_devices_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 1516
unsafe extern "C" fn lpass_cdc_remove(mut pdev: *mut platform_device) {
    let mut r#priv: *mut lpass_cdc_priv = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return;
    }
    if !((*(r#priv)).lpass_cdc_proc_entry).is_null() {
        proc_remove((*(r#priv)).lpass_cdc_proc_entry);
    }
    of_platform_depopulate((((&raw mut (*(pdev)).dev)) as *mut device));
    mutex_destroy((((&raw mut (*(r#priv)).macro_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(r#priv)).io_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(r#priv)).clk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
}

// source line 1534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_runtime_resume(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_priv);
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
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
    '__lbl_done: {
        '__lbl_core_clk_vote: {
            '__lbl_audio_vote: {
                r#priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
                ret = (0 as i32);
                {  };
                mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
                if (((*(r#priv)).lpass_core_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                    {  };
                    break '__lbl_audio_vote;
                }
                if (((*(r#priv)).core_hw_vote_count) == ((0 as i32))) {
                    ret = digital_cdc_rsc_mgr_hw_vote_enable((*(r#priv)).lpass_core_hw_vote, dev);
                    if ((ret) < ((0 as i32))) {
                        {
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass core hw enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_runtime_resume\0".as_ptr()) as *const u8));
 };
                            }
                        }
                        break '__lbl_audio_vote;
                    }
                }
                { let __lp = ((&raw mut (*(r#priv)).core_hw_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } // label: audio_vote
            if (((*(r#priv)).lpass_audio_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                {  };
                break '__lbl_done;
            }
            if (((*(r#priv)).core_audio_vote_count) == ((0 as i32))) {
                ret = digital_cdc_rsc_mgr_hw_vote_enable((*(r#priv)).lpass_audio_hw_vote, dev);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass audio hw enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_runtime_resume\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_core_clk_vote;
                }
            }
            { let __lp = ((&raw mut (*(r#priv)).core_audio_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } // label: core_clk_vote
        if (((*(r#priv)).core_clk_vote_count) == ((0 as i32))) {
            ret = lpass_cdc_clk_rsc_request_clock(dev, (0 as i32), (0 as i32), ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass Tx core clk enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_runtime_resume\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_done;
            }
        }
        { let __lp = ((&raw mut (*(r#priv)).core_clk_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: done
    mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    {  };
    pm_runtime_set_autosuspend_delay((*(r#priv)).dev, (100 as i32));
    return (0 as i32);
    0 as i32
}

// source line 1594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut lpass_cdc_priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    {  };
    mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    if (((*(r#priv)).lpass_core_hw_vote) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        if (({ let __lp = ((&raw mut (*(r#priv)).core_hw_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            digital_cdc_rsc_mgr_hw_vote_disable((*(r#priv)).lpass_core_hw_vote, dev);
        }
        if (((*(r#priv)).core_hw_vote_count) < ((0 as i32))) {
            (*(r#priv)).core_hw_vote_count = (0 as i32);
        }
    } else {
        {  };
    }
    if (((*(r#priv)).lpass_audio_hw_vote) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        if (({ let __lp = ((&raw mut (*(r#priv)).core_audio_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            digital_cdc_rsc_mgr_hw_vote_disable((*(r#priv)).lpass_audio_hw_vote, dev);
        }
        if (((*(r#priv)).core_audio_vote_count) < ((0 as i32))) {
            (*(r#priv)).core_audio_vote_count = (0 as i32);
        }
    } else {
        {  };
    }
    if (({ let __lp = ((&raw mut (*(r#priv)).core_clk_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
        lpass_cdc_clk_rsc_request_clock(dev, (0 as i32), (0 as i32), ((0 as i32)) != 0);
    }
    if (((*(r#priv)).core_clk_vote_count) < ((0 as i32))) {
        (*(r#priv)).core_clk_vote_count = (0 as i32);
    }
    mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    {  };
    return (0 as i32);
}

// source line 1638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_check_core_votes(mut dev: *mut device) -> bool {
    let mut r#priv: *mut lpass_cdc_priv = ((dev_get_drvdata((((*(dev)).parent) as *const device))) as *mut lpass_cdc_priv);
    let mut ret: bool = ((1 as i32)) != 0;
    mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    if (((((!((*(r#priv)).pre_dev_up))) || (((!((*(r#priv)).lpass_core_hw_vote).is_null()) && ((!(((*(r#priv)).core_hw_vote_count) != 0))))))) || (((!((*(r#priv)).lpass_audio_hw_vote).is_null()) && ((!(((*(r#priv)).core_audio_vote_count) != 0)))))) {
        ret = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    return ret;
}

// source line 1670
unsafe extern "C" fn lpass_cdc_drv_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpass_cdc_drv))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"lpass_cdc_dlkm\0".as_ptr()) as *const u8));
}

// source line 1675
unsafe extern "C" fn lpass_cdc_drv_exit() {
    platform_driver_unregister((((&raw mut (lpass_cdc_drv))) as *mut platform_driver));
}

// source line 1680
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn lpass_cdc_init() -> i32 {
    lpass_cdc_drv_init();
    lpass_cdc_clk_rsc_mgr_init();
    return (0 as i32);
}

// source line 1688
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn lpass_cdc_exit() {
    lpass_cdc_clk_rsc_mgr_exit();
    lpass_cdc_drv_exit();
}

