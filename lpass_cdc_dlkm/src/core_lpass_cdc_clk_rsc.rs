// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc_clk_rsc
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-clk-rsc.c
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
    pub static mut clk_src_name: [[u8; 30]; 8] = unsafe { { let mut __init: [[u8; 30]; 8] = core::mem::zeroed();
__init[0][0] = 116u8;
__init[0][1] = 120u8;
__init[0][2] = 95u8;
__init[0][3] = 99u8;
__init[0][4] = 111u8;
__init[0][5] = 114u8;
__init[0][6] = 101u8;
__init[0][7] = 95u8;
__init[0][8] = 99u8;
__init[0][9] = 108u8;
__init[0][10] = 107u8;
__init[1][0] = 114u8;
__init[1][1] = 120u8;
__init[1][2] = 95u8;
__init[1][3] = 99u8;
__init[1][4] = 111u8;
__init[1][5] = 114u8;
__init[1][6] = 101u8;
__init[1][7] = 95u8;
__init[1][8] = 99u8;
__init[1][9] = 108u8;
__init[1][10] = 107u8;
__init[2][0] = 119u8;
__init[2][1] = 115u8;
__init[2][2] = 97u8;
__init[2][3] = 95u8;
__init[2][4] = 99u8;
__init[2][5] = 111u8;
__init[2][6] = 114u8;
__init[2][7] = 101u8;
__init[2][8] = 95u8;
__init[2][9] = 99u8;
__init[2][10] = 108u8;
__init[2][11] = 107u8;
__init[3][0] = 118u8;
__init[3][1] = 97u8;
__init[3][2] = 95u8;
__init[3][3] = 99u8;
__init[3][4] = 111u8;
__init[3][5] = 114u8;
__init[3][6] = 101u8;
__init[3][7] = 95u8;
__init[3][8] = 99u8;
__init[3][9] = 108u8;
__init[3][10] = 107u8;
__init[4][0] = 119u8;
__init[4][1] = 115u8;
__init[4][2] = 97u8;
__init[4][3] = 50u8;
__init[4][4] = 95u8;
__init[4][5] = 99u8;
__init[4][6] = 111u8;
__init[4][7] = 114u8;
__init[4][8] = 101u8;
__init[4][9] = 95u8;
__init[4][10] = 99u8;
__init[4][11] = 108u8;
__init[4][12] = 107u8;
__init[5][0] = 114u8;
__init[5][1] = 120u8;
__init[5][2] = 95u8;
__init[5][3] = 116u8;
__init[5][4] = 120u8;
__init[5][5] = 95u8;
__init[5][6] = 99u8;
__init[5][7] = 111u8;
__init[5][8] = 114u8;
__init[5][9] = 101u8;
__init[5][10] = 95u8;
__init[5][11] = 99u8;
__init[5][12] = 108u8;
__init[5][13] = 107u8;
__init[6][0] = 119u8;
__init[6][1] = 115u8;
__init[6][2] = 97u8;
__init[6][3] = 95u8;
__init[6][4] = 116u8;
__init[6][5] = 120u8;
__init[6][6] = 95u8;
__init[6][7] = 99u8;
__init[6][8] = 111u8;
__init[6][9] = 114u8;
__init[6][10] = 101u8;
__init[6][11] = 95u8;
__init[6][12] = 99u8;
__init[6][13] = 108u8;
__init[6][14] = 107u8;
__init[7][0] = 119u8;
__init[7][1] = 115u8;
__init[7][2] = 97u8;
__init[7][3] = 50u8;
__init[7][4] = 95u8;
__init[7][5] = 116u8;
__init[7][6] = 120u8;
__init[7][7] = 95u8;
__init[7][8] = 99u8;
__init[7][9] = 111u8;
__init[7][10] = 114u8;
__init[7][11] = 101u8;
__init[7][12] = 95u8;
__init[7][13] = 99u8;
__init[7][14] = 108u8;
__init[7][15] = 107u8;
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static lpass_cdc_clk_rsc_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[14] = 45u8;
__init[0].compatible[15] = 99u8;
__init[0].compatible[16] = 108u8;
__init[0].compatible[17] = 107u8;
__init[0].compatible[18] = 45u8;
__init[0].compatible[19] = 114u8;
__init[0].compatible[20] = 115u8;
__init[0].compatible[21] = 99u8;
__init[0].compatible[22] = 45u8;
__init[0].compatible[23] = 109u8;
__init[0].compatible[24] = 110u8;
__init[0].compatible[25] = 103u8;
__init[0].compatible[26] = 114u8;
__init } };
    pub static mut lpass_cdc_clk_rsc_mgr: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"lpass-cdc-clk-rsc-mngr\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (lpass_cdc_clk_rsc_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpass_cdc_clk_rsc_probe);
__init.remove = Some(lpass_cdc_clk_rsc_remove);
__init } };
}
use __globals::clk_src_name;
use __globals::lpass_cdc_clk_rsc_dt_match;
use __globals::lpass_cdc_clk_rsc_mgr;

core::arch::global_asm!(".globl __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_clk_rsc_dt_match\n.set __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_clk_rsc_dt_match, lpass_cdc_clk_rsc_dt_match\n.type __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_clk_rsc_dt_match, %object\n.size __mod_device_table__kmod_lpass_cdc_dlkm__of__lpass_cdc_clk_rsc_dt_match, 400");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_rsc_clk_reset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_rsc_clk_reset ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_clk_rsc_enable_all_clocks: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_clk_rsc_enable_all_clocks ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_clk_rsc_fs_gen_request: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_clk_rsc_fs_gen_request ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_clk_rsc_request_clock: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_clk_rsc_request_clock ; .previous");

// source line 51
unsafe extern "C" fn lpass_cdc_clk_rsc_cb(mut dev: *mut device, mut event: u16) -> i32 {
    let mut r#priv: *mut lpass_cdc_clk_rsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid device pointer\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_cb\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut lpass_cdc_clk_rsc);
    if (!(!(r#priv).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid clk rsc priviate data\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_cb\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    if ((((event) as i32)) == ((5 as i32))) {
        (*(r#priv)).dev_up = ((1 as i32)) != 0;
    } else {
        if ((((event) as i32)) == ((4 as i32))) {
            (*(r#priv)).dev_up = ((0 as i32)) != 0;
            (*(r#priv)).dev_up_gfmux = ((0 as i32)) != 0;
        } else {
            if ((((event) as i32)) == ((11 as i32))) {
                (*(r#priv)).dev_up_gfmux = ((1 as i32)) != 0;
            }
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 82
unsafe extern "C" fn lpass_cdc_clk_rsc_get_clk_muxsel(mut r#priv: *mut lpass_cdc_clk_rsc, mut clk_id: i32) -> *mut u8 {
    match ((clk_id) as i128) {
        1 => '__kf_sw_1: {
            return (*(r#priv)).rx_clk_muxsel;
        },
        2 | 4 => '__kf_sw_1: {
            return (*(r#priv)).wsa_clk_muxsel;
        },
        3 => '__kf_sw_1: {
            return (*(r#priv)).va_clk_muxsel;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_clk_rsc_get_clk_muxsel\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: Invalid case\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_get_clk_muxsel\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_rsc_clk_reset(mut dev: *mut device, mut clk_id: i32) -> i32 {
    let mut clk_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: *mut lpass_cdc_clk_rsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
    let mut count: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rsc_clk_reset\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((clk_id) < ((0 as i32)))) || (((clk_id) >= ((8 as i32))))) {
        { {
}
_printk(((b"\x013%s: Invalid clk_id: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rsc_clk_reset\0".as_ptr()) as *const u8), clk_id) };
        return ((22 as i32)).wrapping_neg();
    }
    clk_dev = lpass_cdc_get_rsc_clk_device_ptr((*(dev)).parent);
    if (!(!(clk_dev).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid rsc clk device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rsc_clk_reset\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((dev_get_drvdata(((clk_dev) as *const device))) as *mut lpass_cdc_clk_rsc);
    if (!(!(r#priv).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid rsc clk priviate data\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rsc_clk_reset\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    '__kf_loop_1: while __clk_is_enabled((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((clk_id) as isize))) {
        clk_disable_unprepare((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((clk_id) as isize)));
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    {  };
    '__kf_loop_2: while ({ let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __old }) != 0 {
        clk_prepare_enable((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((clk_id) as isize)));
    }
    mutex_unlock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_clk_rsc_enable_all_clocks(mut dev: *mut device, mut enable: bool) {
    let mut clk_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: *mut lpass_cdc_clk_rsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
    let mut i: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_enable_all_clocks\0".as_ptr()) as *const u8)) };
        return;
    }
    clk_dev = lpass_cdc_get_rsc_clk_device_ptr((*(dev)).parent);
    if (!(!(clk_dev).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid rsc clk device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_enable_all_clocks\0".as_ptr()) as *const u8)) };
        return;
    }
    r#priv = ((dev_get_drvdata(((clk_dev) as *const device))) as *mut lpass_cdc_clk_rsc);
    if (!(!(r#priv).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid rsc clk private data\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_enable_all_clocks\0".as_ptr()) as *const u8)) };
        return;
    }
    mutex_lock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if enable {
                if !((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null() {
                    clk_prepare_enable((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)));
                }
            } else {
                if ((!((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null()) && ((((__clk_is_enabled((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    clk_disable_unprepare((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    return;
}

// source line 186
unsafe extern "C" fn lpass_cdc_clk_rsc_mux0_clk_request(mut r#priv: *mut lpass_cdc_clk_rsc, mut clk_id: i32, mut enable: bool) -> i32 {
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
    '__lbl_done: {
        ret = (0 as i32);
        if enable {
            if (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) == ((0 as i32))) {
                ret = clk_prepare_enable((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((clk_id) as isize)));
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_clk_rsc_mux0_clk_request\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s:clk_id %d enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_mux0_clk_request\0".as_ptr()) as *const u8), clk_id);
 };
                        }
                    }
                    break '__lbl_done;
                }
            }
            { let __lp = ((((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_clk_rsc_mux0_clk_request\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: clk_id: %d is already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_mux0_clk_request\0".as_ptr()) as *const u8), clk_id);
 };
                    }
                }
                (*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize)) = (0 as i32);
                break '__lbl_done;
            }
            { let __lp = ((((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) == ((0 as i32))) {
                clk_disable_unprepare((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((clk_id) as isize)));
            }
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 218
unsafe extern "C" fn lpass_cdc_clk_rsc_mux1_clk_request(mut r#priv: *mut lpass_cdc_clk_rsc, mut clk_id: i32, mut enable: bool) -> i32 {
    let mut clk_muxsel: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut default_clk_id: i32 = 0 as i32;
    let mut muxsel: u32 = 0 as u32;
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
    '__lbl_done: {
        '__lbl_err_clk: {
            clk_muxsel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            ret = (0 as i32);
            default_clk_id = (*((((&raw mut (*(r#priv)).default_clk_id)) as *mut i32)).wrapping_offset((clk_id) as isize));
            muxsel = (0 as u32);
            clk_muxsel = lpass_cdc_clk_rsc_get_clk_muxsel(r#priv, clk_id);
            if (((!(!(clk_muxsel).is_null()))) && (((clk_id) != ((3 as i32))))) {
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            }
            if enable {
                if (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) == ((0 as i32))) {
                    if ((clk_id) != ((3 as i32))) {
                        ret = lpass_cdc_clk_rsc_mux0_clk_request(r#priv, default_clk_id, ((1 as i32)) != 0);
                        if ((ret) < ((0 as i32))) {
                            break '__lbl_done;
                        }
                    }
                    ret = clk_prepare_enable((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((clk_id) as isize)));
                    if ((ret) < ((0 as i32))) {
                        {
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_clk_rsc_mux1_clk_request\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s:clk_id %d enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_mux1_clk_request\0".as_ptr()) as *const u8), clk_id);
 };
                            }
                        }
                        break '__lbl_err_clk;
                    }
                    if ((clk_id) != ((3 as i32))) {
                        if (*(r#priv)).dev_up_gfmux {
                            iowrite32((((1 as i32)) as u32), ((clk_muxsel) as *mut core::ffi::c_void));
                            muxsel = ioread32(((clk_muxsel) as *const core::ffi::c_void));
                        }
                        lpass_cdc_clk_rsc_mux0_clk_request(r#priv, default_clk_id, ((0 as i32)) != 0);
                    }
                }
                { let __lp = ((((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) <= ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_clk_rsc_mux1_clk_request\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: clk_id: %d is already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_mux1_clk_request\0".as_ptr()) as *const u8), clk_id);
 };
                        }
                    }
                    (*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize)) = (0 as i32);
                    break '__lbl_done;
                }
                { let __lp = ((((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                if (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset((clk_id) as isize))) == ((0 as i32))) {
                    if ((clk_id) != ((3 as i32))) {
                        ret = lpass_cdc_clk_rsc_mux0_clk_request(r#priv, default_clk_id, ((1 as i32)) != 0);
                        if (((!((ret) != 0))) && (((((*(r#priv)).dev_up_gfmux) as i32)) != 0)) {
                            iowrite32((0 as u32), ((clk_muxsel) as *mut core::ffi::c_void));
                            muxsel = ioread32(((clk_muxsel) as *const core::ffi::c_void));
                        }
                    }
                    clk_disable_unprepare((*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((clk_id) as isize)));
                    if ((((clk_id) != ((3 as i32)))) && ((!((ret) != 0)))) {
                        lpass_cdc_clk_rsc_mux0_clk_request(r#priv, default_clk_id, ((0 as i32)) != 0);
                    }
                }
            }
            return ret;
        } // label: err_clk
        if ((clk_id) != ((3 as i32))) {
            lpass_cdc_clk_rsc_mux0_clk_request(r#priv, default_clk_id, ((0 as i32)) != 0);
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 304
unsafe extern "C" fn lpass_cdc_clk_rsc_check_and_update_va_clk(mut r#priv: *mut lpass_cdc_clk_rsc, mut mux_switch: bool, mut clk_id: i32, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        ret = (0 as i32);
        if enable {
            if ((((clk_id) == ((3 as i32)))) && ((((mux_switch) as i32)) != 0)) {
                if (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) == ((0 as i32))) {
                    ret = lpass_cdc_clk_rsc_mux1_clk_request(r#priv, (3 as i32), enable);
                    if ((ret) < ((0 as i32))) {
                        break '__lbl_err;
                    }
                } else {
                    ret = lpass_cdc_clk_rsc_mux0_clk_request(r#priv, (0 as i32), enable);
                    if ((ret) < ((0 as i32))) {
                        break '__lbl_err;
                    }
                    { let __lp = ((&raw mut (*(r#priv)).va_tx_clk_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            } else {
                if (((((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) > ((0 as i32)))) && ((((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) > ((0 as i32))))) {
                    '__kf_loop_1: while (((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) > ((0 as i32))) {
                        ret = lpass_cdc_clk_rsc_mux0_clk_request(r#priv, (0 as i32), ((1 as i32)) != 0);
                        if ((ret) < ((0 as i32))) {
                            break '__lbl_err;
                        }
                        lpass_cdc_clk_rsc_mux1_clk_request(r#priv, (3 as i32), ((0 as i32)) != 0);
                        { let __lp = ((&raw mut (*(r#priv)).va_tx_clk_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
        } else {
            if ((((clk_id) == ((3 as i32)))) && ((((mux_switch) as i32)) != 0)) {
                if ((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) != 0 {
                    lpass_cdc_clk_rsc_mux1_clk_request(r#priv, (3 as i32), enable);
                } else {
                    if ((*(r#priv)).va_tx_clk_cnt) != 0 {
                        lpass_cdc_clk_rsc_mux0_clk_request(r#priv, (0 as i32), enable);
                        { let __lp = ((&raw mut (*(r#priv)).va_tx_clk_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                }
            } else {
                if (((*(r#priv)).va_tx_clk_cnt) == ((*((((&raw mut (*(r#priv)).clk_cnt)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)))) {
                    '__kf_loop_2: while ((*(r#priv)).va_tx_clk_cnt) != 0 {
                        ret = lpass_cdc_clk_rsc_mux1_clk_request(r#priv, (3 as i32), ((1 as i32)) != 0);
                        if ((ret) < ((0 as i32))) {
                            break '__lbl_err;
                        }
                        lpass_cdc_clk_rsc_mux0_clk_request(r#priv, (0 as i32), ((0 as i32)) != 0);
                        { let __lp = ((&raw mut (*(r#priv)).va_tx_clk_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                }
            }
        }
    } // label: err
    return ret;
    0 as i32
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_clk_rsc_fs_gen_request(mut dev: *mut device, mut enable: bool) {
    let mut i: i32 = 0 as i32;
    let mut regmap: *mut regmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap);
    let mut clk_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: *mut lpass_cdc_clk_rsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_fs_gen_request\0".as_ptr()) as *const u8)) };
        return;
    }
    clk_dev = lpass_cdc_get_rsc_clk_device_ptr((*(dev)).parent);
    if (!(!(clk_dev).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid rsc clk device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_fs_gen_request\0".as_ptr()) as *const u8)) };
        return;
    }
    r#priv = ((dev_get_drvdata(((clk_dev) as *const device))) as *mut lpass_cdc_clk_rsc);
    if (!(!(r#priv).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid rsc clk priviate data\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_fs_gen_request\0".as_ptr()) as *const u8)) };
        return;
    }
    regmap = dev_get_regmap((*((*(r#priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if (!(!(regmap).is_null())) {
        { {
}
_printk(((b"\x013%s: regmap is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_fs_gen_request\0".as_ptr()) as *const u8)) };
        return;
    }
    mutex_lock((((&raw mut (*(r#priv)).fs_gen_lock)) as *mut mutex));
    if enable {
        if (({ let __lp = ((&raw mut (*(r#priv)).reg_seq_en_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) == ((0 as i32))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((3 as i32)); i = __nv; __nv }; }
                    if !(((((i) as u32)) < ((((*(r#priv)).num_fs_reg).wrapping_mul((((3 as i32)) as u32)))))) { break '__kf_loop_1; }
                    {  };
                    regmap_update_bits(regmap, (*((*(r#priv)).fs_gen_seq).wrapping_offset((i) as isize)), (*((*(r#priv)).fs_gen_seq).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)), (*((*(r#priv)).fs_gen_seq).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize)));
                }
            }
        }
    } else {
        if (((*(r#priv)).reg_seq_en_cnt) <= ((0 as i32))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_clk_rsc_fs_gen_request\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: req_seq_cnt: %d is already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_fs_gen_request\0".as_ptr()) as *const u8), (*(r#priv)).reg_seq_en_cnt);
 };
                }
            }
            (*(r#priv)).reg_seq_en_cnt = (0 as i32);
            mutex_unlock((((&raw mut (*(r#priv)).fs_gen_lock)) as *mut mutex));
            return;
        }
        if (({ let __lp = ((&raw mut (*(r#priv)).reg_seq_en_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            {
                i = (((((((*(r#priv)).num_fs_reg).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((3 as i32)) as u32)))) as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_sub((3 as i32)); i = __nv; __nv }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                    {  };
                    regmap_update_bits(regmap, (*((*(r#priv)).fs_gen_seq).wrapping_offset((i) as isize)), (*((*(r#priv)).fs_gen_seq).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)), (0 as u32));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).fs_gen_lock)) as *mut mutex));
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_clk_rsc_request_clock(mut dev: *mut device, mut default_clk_id: i32, mut clk_id_req: i32, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut clk_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: *mut lpass_cdc_clk_rsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
    let mut mux_switch: bool = false;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        ret = (0 as i32);
        clk_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
        mux_switch = ((0 as i32)) != 0;
        if (!(!(dev).is_null())) {
            { {
}
_printk(((b"\x013%s: dev is null\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_request_clock\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((clk_id_req) < ((0 as i32)))) || (((clk_id_req) >= ((8 as i32)))))) && (((((default_clk_id) < ((0 as i32)))) || (((default_clk_id) >= ((8 as i32))))))) {
            { {
}
_printk(((b"\x013%s: Invalid clk_id_req: %d or default_clk_id: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_request_clock\0".as_ptr()) as *const u8), clk_id_req, default_clk_id) };
            return ((22 as i32)).wrapping_neg();
        }
        clk_dev = lpass_cdc_get_rsc_clk_device_ptr((*(dev)).parent);
        if (!(!(clk_dev).is_null())) {
            { {
}
_printk(((b"\x013%s: Invalid rsc clk device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_request_clock\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        r#priv = ((dev_get_drvdata(((clk_dev) as *const device))) as *mut lpass_cdc_clk_rsc);
        if (!(!(r#priv).is_null())) {
            { {
}
_printk(((b"\x013%s: Invalid rsc clk priviate data\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_request_clock\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
        if (((!((*(r#priv)).dev_up))) && ((((enable) as i32)) != 0)) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_clk_rsc_request_clock\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: SSR is in progress..\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_request_clock\0".as_ptr()) as *const u8));
 };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*((((&raw mut (*(r#priv)).default_clk_id)) as *mut i32)).wrapping_offset((clk_id_req) as isize)) = default_clk_id;
        if ((default_clk_id) != (clk_id_req)) {
            mux_switch = ((1 as i32)) != 0;
        }
        if mux_switch {
            if ((clk_id_req) != ((3 as i32))) {
                ret = lpass_cdc_clk_rsc_mux1_clk_request(r#priv, clk_id_req, enable);
                if ((ret) < ((0 as i32))) {
                    break '__lbl_err;
                }
            }
        } else {
            ret = lpass_cdc_clk_rsc_mux0_clk_request(r#priv, clk_id_req, enable);
            if ((ret) < ((0 as i32))) {
                break '__lbl_err;
            }
        }
        ret = lpass_cdc_clk_rsc_check_and_update_va_clk(r#priv, mux_switch, clk_id_req, enable);
        if ((ret) < ((0 as i32))) {
            break '__lbl_err;
        }
        {  };
        mutex_unlock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
        return (0 as i32);
    } // label: err
    mutex_unlock((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 541
unsafe extern "C" fn lpass_cdc_clk_rsc_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut fs_gen_size: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut clk_name_array: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut clk_cnt: i32 = 0 as i32;
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut r#priv: *mut lpass_cdc_clk_rsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
    let mut muxsel: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        ret = (0 as i32);
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_clk_rsc);
        muxsel = (0 as u32);
        r#priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (240u64), (3264 as u32))) as *mut lpass_cdc_clk_rsc);
        if (!(!(r#priv).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,fs-gen-sequence\0".as_ptr()) as *const u8), (((&raw mut (fs_gen_size))) as *mut i32))).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: unable to find qcom,fs-gen-sequence property\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(r#priv)).num_fs_reg = (({ let __a: u64 = ((fs_gen_size) as u64); let __b: u64 = (12 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        (*(r#priv)).fs_gen_seq = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((fs_gen_size) as u64), (3264 as u32))) as *mut u32);
        if (!(!((*(r#priv)).fs_gen_seq).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        {  };
        ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,fs-gen-sequence\0".as_ptr()) as *const u8), (*(r#priv)).fs_gen_seq, (((((*(r#priv)).num_fs_reg).wrapping_mul((((3 as i32)) as u32)))) as u64));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: unable to parse fs-gen-sequence, ret = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_err;
        }
        clk_cnt = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
        if ((((clk_cnt) <= ((0 as i32)))) || (((clk_cnt) > ((8 as i32))))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Invalid number of clocks %d\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8), clk_cnt);
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        clk_name_array = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((clk_cnt) as u64)).wrapping_mul((8u64))), (3264 as u32))) as *mut *const u8);
        if (!(!(clk_name_array).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        ret = of_property_read_string_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), clk_name_array, ((clk_cnt) as u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (clk_cnt))) { break '__kf_loop_2; }
                        if (!((strcmp((((((((((&raw mut (clk_src_name))) as *mut [u8; 30])).wrapping_offset((i) as isize))) as *mut u8)) as *const u8), (*(clk_name_array).wrapping_offset((j) as isize)))) != 0)) {
                            clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((((((&raw mut (clk_src_name))) as *mut [u8; 30])).wrapping_offset((i) as isize))) as *mut u8)) as *const u8));
                            if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
                                ret = ((__kforge_ptr_err(((clk) as *const core::ffi::c_void))) as i32);
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: clk get failed for %s with ret %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8), (((((((&raw mut (clk_src_name))) as *mut [u8; 30])).wrapping_offset((i) as isize))) as *mut u8), ret);
 };
                                break '__lbl_err;
                            }
                            (*((((&raw mut (*(r#priv)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = clk;
                            {  };
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,rx_mclk_mode_muxsel\0".as_ptr()) as *const u8), (((&raw mut (muxsel))) as *mut u32));
        if (ret) != 0 {
            {  };
        } else {
            (*(r#priv)).rx_clk_muxsel = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((muxsel) as u64), (((4 as i32)) as u64))) as *mut u8);
            if (!(!((*(r#priv)).rx_clk_muxsel).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed for rx muxsel\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
        }
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wsa_mclk_mode_muxsel\0".as_ptr()) as *const u8), (((&raw mut (muxsel))) as *mut u32));
        if (ret) != 0 {
            {  };
        } else {
            (*(r#priv)).wsa_clk_muxsel = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((muxsel) as u64), (((4 as i32)) as u64))) as *mut u8);
            if (!(!((*(r#priv)).wsa_clk_muxsel).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed for wsa muxsel\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
        }
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,va_mclk_mode_muxsel\0".as_ptr()) as *const u8), (((&raw mut (muxsel))) as *mut u32));
        if (ret) != 0 {
            {  };
        } else {
            (*(r#priv)).va_clk_muxsel = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((muxsel) as u64), (((4 as i32)) as u64))) as *mut u8);
            if (!(!((*(r#priv)).va_clk_muxsel).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed for va muxsel\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
        }
        ret = lpass_cdc_register_res_clk((((&raw mut (*(pdev)).dev)) as *mut device), Some(lpass_cdc_clk_rsc_cb));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to register cb %d\0".as_ptr()) as *const u8), ((b"lpass_cdc_clk_rsc_probe\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_err;
        }
        (*(r#priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        (*(r#priv)).dev_up = ((1 as i32)) != 0;
        (*(r#priv)).dev_up_gfmux = ((1 as i32)) != 0;
        {
            __mutex_init((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex), ((b"&priv->rsc_clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(r#priv)).fs_gen_lock)) as *mut mutex), ((b"&priv->fs_gen_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((r#priv) as *mut core::ffi::c_void));
    } // label: err
    return ret;
    0 as i32
}

// source line 674
unsafe extern "C" fn lpass_cdc_clk_rsc_remove(mut pdev: *mut platform_device) {
    let mut r#priv: *mut lpass_cdc_clk_rsc = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut lpass_cdc_clk_rsc);
    lpass_cdc_unregister_res_clk((((&raw mut (*(pdev)).dev)) as *mut device));
    of_platform_depopulate((((&raw mut (*(pdev)).dev)) as *mut device));
    if (!(!(r#priv).is_null())) {
        return;
    }
    mutex_destroy((((&raw mut (*(r#priv)).rsc_clk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(r#priv)).fs_gen_lock)) as *mut mutex));
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_clk_rsc_mgr_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpass_cdc_clk_rsc_mgr))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"lpass_cdc_dlkm\0".as_ptr()) as *const u8));
}

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_clk_rsc_mgr_exit() {
    platform_driver_unregister((((&raw mut (lpass_cdc_clk_rsc_mgr))) as *mut platform_driver));
}

