// ===========================================================================
// LAYER 1: Module Core Logic — wcd_clsh
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd-clsh.c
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
    pub static mut clsh_state_fp: [Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>; 32] = [None; 32];
}
use __globals::clsh_state_fp;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_clsh_set_hph_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_clsh_set_hph_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_cls_h_fsm: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_cls_h_fsm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_cls_h_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_cls_h_init ; .previous");

// source line 45
unsafe extern "C" fn state_to_str(mut state: u8, mut buf: *mut u8, mut buflen: u64) -> *const u8 {
    let mut i: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    static mut states: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"STATE_EAR\0".as_ptr()) as *const u8);
__init[1] = ((b"STATE_HPH_L\0".as_ptr()) as *const u8);
__init[2] = ((b"STATE_HPH_R\0".as_ptr()) as *const u8);
__init[3] = ((b"STATE_AUX\0".as_ptr()) as *const u8);
__init } };
    '__lbl_done: {
        cnt = (0 as i32);
        if ((((state) as i32)) == ((0 as i32))) {
            snprintf(buf, buflen, ((b"[STATE_IDLE]\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        (*(buf).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
                if (!((((((state) as i32)) & ((((1 as i32)) << ((i) as u32))))) != 0)) {
                    continue '__kf_loop_1;
                }
                cnt = snprintf(buf, ((((buflen).wrapping_sub(((cnt) as u64)))).wrapping_sub((((1 as i32)) as u64))), ((b"%s%s%s\0".as_ptr()) as *const u8), buf, (if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { ((b"[\0".as_ptr()) as *mut u8) } else { ((b"|\0".as_ptr()) as *mut u8) }), (*((((&raw mut (states))) as *const *const u8)).wrapping_offset((i) as isize)));
            }
        }
        if ((cnt) > ((0 as i32))) {
            strlcat((buf).wrapping_offset((cnt) as isize), ((b"]\0".as_ptr()) as *const u8), buflen);
        }
    } // label: done
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
        snprintf(buf, buflen, ((b"[STATE_UNKNOWN]\0".as_ptr()) as *const u8));
    }
    return ((buf) as *const u8);
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 97
#[inline(always)]
unsafe extern "C" fn wcd_clsh_set_int_mode(mut clsh_d: *mut wcd_clsh_cdc_info, mut clsh_state: i32, mut mode: i32) {
    if ((((((((clsh_state) != ((1 as i32)))) && (((clsh_state) != ((2 as i32)))))) && (((clsh_state) != ((4 as i32)))))) && (((clsh_state) != ((8 as i32))))) {
        return;
    }
    (*((((&raw mut (*(clsh_d)).interpolator_modes)) as *mut i32)).wrapping_offset(({ let __v = (clsh_state) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }) as isize)) = mode;
}

// source line 109
#[inline(always)]
unsafe extern "C" fn wcd_clsh_set_buck_mode(mut component: *mut snd_soc_component, mut mode: i32) {
    if ((((((((mode) == ((1 as i32)))) || (((mode) == ((4 as i32)))))) || (((mode) == ((6 as i32)))))) || (((mode) == ((8 as i32))))) {
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
    }
}

// source line 123
#[inline(always)]
unsafe extern "C" fn wcd_clsh_set_flyback_mode(mut component: *mut snd_soc_component, mut mode: i32) {
    if ((((((((mode) == ((1 as i32)))) || (((mode) == ((4 as i32)))))) || (((mode) == ((6 as i32)))))) || (((mode) == ((8 as i32))))) {
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12456 as i32)) as u32), (((240 as i32)) as u32), (((128 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12456 as i32)) as u32), (((240 as i32)) as u32), (((112 as i32)) as u32));
    }
}

// source line 145
#[inline(always)]
unsafe extern "C" fn wcd_clsh_force_iq_ctl(mut component: *mut snd_soc_component, mut mode: i32, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12463 as i32)) as u32), (((224 as i32)) as u32), (((160 as i32)) as u32));
        usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
        snd_soc_component_update_bits(component, (((12441 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12440 as i32)) as u32), (((255 as i32)) as u32), (((28 as i32)) as u32));
        if ((((mode) == ((4 as i32)))) || (((mode) == ((8 as i32))))) {
            snd_soc_component_update_bits(component, (((12600 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12479 as i32)) as u32), (((240 as i32)) as u32), (((192 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12497 as i32)) as u32), (((14 as i32)) as u32), (((2 as i32)) as u32));
        }
    } else {
        snd_soc_component_update_bits(component, (((12600 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12479 as i32)) as u32), (((240 as i32)) as u32), (((128 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12497 as i32)) as u32), (((14 as i32)) as u32), (((6 as i32)) as u32));
    }
}

// source line 184
unsafe extern "C" fn wcd_clsh_buck_ctrl(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut mode: i32, mut enable: bool) {
    if (((((((enable) as i32)) != 0) && ((({ let __lp = ((&raw mut (*(clsh_d)).buck_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) == ((1 as i32)))))) || ((((!(enable))) && ((({ let __lp = ((&raw mut (*(clsh_d)).buck_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))))))) {
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((128 as i32)) as u32), ((((((enable) as i32)) << (((7 as i32)) as u32))) as u32));
        usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
        if ((((((((mode) == ((4 as i32)))) || (((mode) == ((5 as i32)))))) || (((mode) == ((1 as i32)))))) || (((mode) == ((2 as i32))))) {
            snd_soc_component_update_bits(component, (((12441 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
        }
        snd_soc_component_update_bits(component, (((12440 as i32)) as u32), (((255 as i32)) as u32), (((58 as i32)) as u32));
        usleep_range((((500 as i32)) as u64), (((550 as i32)) as u64));
    }
    {  };
}

// source line 216
unsafe extern "C" fn wcd_clsh_flyback_ctrl(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut mode: i32, mut enable: bool) {
    if (((((((enable) as i32)) != 0) && ((({ let __lp = ((&raw mut (*(clsh_d)).flyback_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) == ((1 as i32)))))) || ((((!(enable))) && ((({ let __lp = ((&raw mut (*(clsh_d)).flyback_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))))))) {
        snd_soc_component_update_bits(component, (((12453 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((64 as i32)) as u32), ((((((enable) as i32)) << (((6 as i32)) as u32))) as u32));
        usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
        snd_soc_component_update_bits(component, (((12463 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
        usleep_range((((500 as i32)) as u64), (((550 as i32)) as u64));
    }
    {  };
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_clsh_set_hph_mode(mut component: *mut snd_soc_component, mut mode: i32) {
    let mut val: u8 = (0 as u8);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            val = (0 as u8);
            break '__kf_sw_1;
        },
        3 | 5 => '__kf_sw_1: {
            val = (((12 as i32)) as u8);
            break '__kf_sw_1;
        },
        6 | 1 => '__kf_sw_1: {
            val = (((8 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 | 4 | 7 | 8 => '__kf_sw_1: {
            val = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s:Invalid mode %d\n\0".as_ptr()) as *const u8), ((b"wcd_clsh_set_hph_mode\0".as_ptr()) as *const u8), mode);
 };
            return;
        },
    }
    snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((12 as i32)) as u32), ((val) as u32));
}

// source line 284
unsafe extern "C" fn wcd_clsh_set_flyback_current(mut component: *mut snd_soc_component, mut mode: i32) {
    snd_soc_component_update_bits(component, (((12487 as i32)) as u32), (((15 as i32)) as u32), (((10 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12487 as i32)) as u32), (((240 as i32)) as u32), (((160 as i32)) as u32));
    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
}

// source line 295
unsafe extern "C" fn wcd_clsh_set_buck_regulator_mode(mut component: *mut snd_soc_component, mut mode: i32) {
    snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
}

// source line 303
unsafe extern "C" fn wcd_clsh_state_ear_aux(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
}

// source line 311
unsafe extern "C" fn wcd_clsh_state_hph_aux(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
}

// source line 319
unsafe extern "C" fn wcd_clsh_state_hph_ear(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
}

// source line 327
unsafe extern "C" fn wcd_clsh_state_hph_st(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
}

// source line 335
unsafe extern "C" fn wcd_clsh_state_hph_r(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
    if ((mode) == ((0 as i32))) {
        {  };
        return;
    }
    if is_enable {
        wcd_clsh_set_buck_regulator_mode(component, mode);
        wcd_clsh_set_flyback_mode(component, mode);
        wcd_clsh_force_iq_ctl(component, mode, ((1 as i32)) != 0);
        wcd_clsh_flyback_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
        wcd_clsh_set_flyback_current(component, mode);
        wcd_clsh_set_buck_mode(component, mode);
        wcd_clsh_buck_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
        wcd_clsh_set_hph_mode(component, mode);
    } else {
        wcd_clsh_set_hph_mode(component, (0 as i32));
        wcd_clsh_flyback_ctrl(component, clsh_d, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_buck_ctrl(component, clsh_d, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_force_iq_ctl(component, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_set_flyback_mode(component, (0 as i32));
        wcd_clsh_set_buck_mode(component, (0 as i32));
    }
}

// source line 369
unsafe extern "C" fn wcd_clsh_state_hph_l(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
    if ((mode) == ((0 as i32))) {
        {  };
        return;
    }
    if is_enable {
        wcd_clsh_set_buck_regulator_mode(component, mode);
        wcd_clsh_set_flyback_mode(component, mode);
        wcd_clsh_force_iq_ctl(component, mode, ((1 as i32)) != 0);
        wcd_clsh_flyback_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
        wcd_clsh_set_flyback_current(component, mode);
        wcd_clsh_set_buck_mode(component, mode);
        wcd_clsh_buck_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
        wcd_clsh_set_hph_mode(component, mode);
    } else {
        wcd_clsh_set_hph_mode(component, (0 as i32));
        wcd_clsh_flyback_ctrl(component, clsh_d, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_buck_ctrl(component, clsh_d, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_force_iq_ctl(component, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_set_flyback_mode(component, (0 as i32));
        wcd_clsh_set_buck_mode(component, (0 as i32));
    }
}

// source line 403
unsafe extern "C" fn wcd_clsh_state_aux(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
    if is_enable {
        wcd_clsh_set_buck_mode(component, mode);
        wcd_clsh_set_flyback_mode(component, mode);
        wcd_clsh_flyback_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
        wcd_clsh_set_flyback_current(component, mode);
        wcd_clsh_buck_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
    } else {
        wcd_clsh_buck_ctrl(component, clsh_d, mode, ((0 as i32)) != 0);
        wcd_clsh_flyback_ctrl(component, clsh_d, mode, ((0 as i32)) != 0);
        wcd_clsh_set_flyback_mode(component, (0 as i32));
        wcd_clsh_set_buck_mode(component, (0 as i32));
    }
}

// source line 424
unsafe extern "C" fn wcd_clsh_state_ear(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    {  };
    if is_enable {
        wcd_clsh_set_buck_regulator_mode(component, mode);
        wcd_clsh_set_flyback_mode(component, mode);
        wcd_clsh_force_iq_ctl(component, mode, ((1 as i32)) != 0);
        wcd_clsh_flyback_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
        wcd_clsh_set_flyback_current(component, mode);
        wcd_clsh_set_buck_mode(component, mode);
        wcd_clsh_buck_ctrl(component, clsh_d, mode, ((1 as i32)) != 0);
        wcd_clsh_set_hph_mode(component, mode);
    } else {
        wcd_clsh_set_hph_mode(component, (0 as i32));
        wcd_clsh_flyback_ctrl(component, clsh_d, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_buck_ctrl(component, clsh_d, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_force_iq_ctl(component, (0 as i32), ((0 as i32)) != 0);
        wcd_clsh_set_flyback_mode(component, (0 as i32));
        wcd_clsh_set_buck_mode(component, (0 as i32));
    }
}

// source line 453
unsafe extern "C" fn wcd_clsh_state_err(mut component: *mut snd_soc_component, mut clsh_d: *mut wcd_clsh_cdc_info, mut req_state: u8, mut is_enable: bool, mut mode: i32) {
    let mut msg: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s Wrong request for class H state machine requested to %s %s\n\0".as_ptr()) as *const u8), ((b"wcd_clsh_state_err\0".as_ptr()) as *const u8), (if (((is_enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), state_to_str(req_state, (((&raw mut (msg))) as *mut u8), (128u64)));
 };
}

// source line 471
unsafe extern "C" fn wcd_clsh_is_state_valid(mut state: u8) -> bool {
    match ((((state) as i32)) as i128) {
        0 | 1 | 2 | 4 | 6 | 8 | 10 | 12 | 14 | 9 | 3 | 5 | 7 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_cls_h_fsm(mut component: *mut snd_soc_component, mut cdc_clsh_d: *mut wcd_clsh_cdc_info, mut clsh_event: u8, mut req_state: u8, mut int_mode: i32) {
    let mut old_state: u8 = 0 as u8;
    let mut new_state: u8 = 0 as u8;
    let mut msg0: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut msg1: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    match ((((clsh_event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            old_state = (*(cdc_clsh_d)).state;
            new_state = ((((((old_state) as i32)) | (((req_state) as i32)))) as u8);
            if (!(wcd_clsh_is_state_valid(new_state))) {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Class-H not a valid new state: %s\n\0".as_ptr()) as *const u8), ((b"wcd_cls_h_fsm\0".as_ptr()) as *const u8), state_to_str(new_state, (((&raw mut (msg0))) as *mut u8), (128u64)));
 };
                return;
            }
            if ((((new_state) as i32)) == (((old_state) as i32))) {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Class-H already in requested state: %s\n\0".as_ptr()) as *const u8), ((b"wcd_cls_h_fsm\0".as_ptr()) as *const u8), state_to_str(new_state, (((&raw mut (msg0))) as *mut u8), (128u64)));
 };
                return;
            }
            (*(cdc_clsh_d)).state = new_state;
            wcd_clsh_set_int_mode(cdc_clsh_d, ((req_state) as i32), int_mode);
            (((*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset((new_state) as isize))).unwrap_unchecked())(component, cdc_clsh_d, req_state, ((1 as i32)) != 0, int_mode);
            {  };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            old_state = (*(cdc_clsh_d)).state;
            new_state = ((((((old_state) as i32)) & ((!(((req_state) as i32)))))) as u8);
            if ((((new_state) as i32)) < ((32 as i32))) {
                if (!(wcd_clsh_is_state_valid(old_state))) {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s:Invalid old state:%s\n\0".as_ptr()) as *const u8), ((b"wcd_cls_h_fsm\0".as_ptr()) as *const u8), state_to_str(old_state, (((&raw mut (msg0))) as *mut u8), (128u64)));
 };
                    return;
                }
                if ((((new_state) as i32)) == (((old_state) as i32))) {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Class-H already in requested state: %s\n\0".as_ptr()) as *const u8), ((b"wcd_cls_h_fsm\0".as_ptr()) as *const u8), state_to_str(new_state, (((&raw mut (msg0))) as *mut u8), (128u64)));
 };
                    return;
                }
                (((*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset((old_state) as isize))).unwrap_unchecked())(component, cdc_clsh_d, req_state, ((0 as i32)) != 0, int_mode);
                (*(cdc_clsh_d)).state = new_state;
                wcd_clsh_set_int_mode(cdc_clsh_d, ((req_state) as i32), (9 as i32));
                {  };
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_cls_h_init(mut clsh: *mut wcd_clsh_cdc_info) {
    let mut i: i32 = 0 as i32;
    (*(clsh)).state = (0 as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset((i) as isize)) = Some(wcd_clsh_state_err);
        }
    }
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((1 as i32)) as isize)) = Some(wcd_clsh_state_ear);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((2 as i32)) as isize)) = Some(wcd_clsh_state_hph_l);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((4 as i32)) as isize)) = Some(wcd_clsh_state_hph_r);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((6 as i32)) as isize)) = Some(wcd_clsh_state_hph_st);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((8 as i32)) as isize)) = Some(wcd_clsh_state_aux);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((10 as i32)) as isize)) = Some(wcd_clsh_state_hph_aux);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((12 as i32)) as isize)) = Some(wcd_clsh_state_hph_aux);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((14 as i32)) as isize)) = Some(wcd_clsh_state_hph_aux);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((9 as i32)) as isize)) = Some(wcd_clsh_state_ear_aux);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((3 as i32)) as isize)) = Some(wcd_clsh_state_hph_ear);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((5 as i32)) as isize)) = Some(wcd_clsh_state_hph_ear);
    (*((((&raw mut (clsh_state_fp))) as *mut Option<unsafe extern "C" fn(*mut snd_soc_component, *mut wcd_clsh_cdc_info, u8, bool, i32)>)).wrapping_offset(((7 as i32)) as isize)) = Some(wcd_clsh_state_hph_ear);
    wcd_clsh_set_int_mode(clsh, (1 as i32), (9 as i32));
    wcd_clsh_set_int_mode(clsh, (2 as i32), (9 as i32));
    wcd_clsh_set_int_mode(clsh, (4 as i32), (9 as i32));
    wcd_clsh_set_int_mode(clsh, (8 as i32), (9 as i32));
    (*(clsh)).flyback_users = (0 as i32);
    (*(clsh)).buck_users = (0 as i32);
}

