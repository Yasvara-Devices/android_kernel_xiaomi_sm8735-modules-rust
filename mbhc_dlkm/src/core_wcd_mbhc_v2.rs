// ===========================================================================
// LAYER 1: Module Core Logic — wcd_mbhc_v2
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd-mbhc-v2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_mbhc_dlkm_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut mbhc_debugfs_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut headset_status: [u16; 6] = unsafe { { let mut __init: [u16; 6] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (0 as u16);
__init[2] = (0 as u16);
__init[3] = (0 as u16);
__init[4] = (0 as u16);
__init[5] = (0 as u16);
__init } };
    pub static mbhc_ext_dev_supported_table: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (((20 as i32)) as u32);
__init[1] = (((21 as i32)) as u32);
__init[2] = (((23 as i32)) as u32);
__init[3] = (((62 as i32)) as u32);
__init[4] = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut hphl_pa_lock: mutex = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut hphr_pa_lock: mutex = unsafe { core::mem::zeroed() };
    pub static mbhc_headset_status_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.read = Some(headset_status_read);
__init.write = Some(headset_status_write);
__init } };
}
use __globals::mbhc_debugfs_dir;
use __globals::headset_status;
use __globals::mbhc_ext_dev_supported_table;
pub use __globals::hphl_pa_lock;
pub use __globals::hphr_pa_lock;
use __globals::mbhc_headset_status_fops;

core::arch::global_asm!(".globl init_module\n.set init_module, mbhc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, mbhc_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_jack_report: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_jack_report ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_enable_curr_micbias: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_enable_curr_micbias ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_cancel_btn_work: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_cancel_btn_work ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_swch_level_remove: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_swch_level_remove ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_get_impedance: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_get_impedance ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_hs_elec_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_hs_elec_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_report_plug: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_report_plug ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_elec_hs_report_unplug: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_elec_hs_report_unplug ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_find_plug_and_report: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_find_plug_and_report ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_get_button_mask: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_get_button_mask ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_deinit ; .previous");

// source line 70
unsafe extern "C" fn maxF(mut a: i32, mut b: i32) -> i32 {
    let mut x: i32 = (0 as i32);
    x = ((a) & ((((15 as i32)) << ((b) as u32))));
    { let __old = x; let __nv = __old.wrapping_add((((1 as i32)) << ((b) as u32))); x = __nv; __nv };
    if ((x) > ((((15 as i32)) << ((b) as u32)))) {
        x = (((15 as i32)) << ((b) as u32));
        return ((x).wrapping_add(((a) & ((!((((15 as i32)) << ((b) as u32))))))));
    } else {
        return ((a).wrapping_add((((1 as i32)) << ((b) as u32))));
    }
    0 as i32
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_jack_report(mut mbhc: *mut wcd_mbhc, mut jack: *mut snd_soc_jack, mut status: i32, mut mask: i32) {
    { {
}
_printk(((b"\x017%s: enter, jack->status: %d, status: %d, mask: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_jack_report\0".as_ptr()) as *const u8), (*(jack)).status, status, mask) };
    snd_soc_jack_report(jack, status, mask);
    add_headset_event((((*(mbhc)).hph_status) as i32), mask, (*(jack)).status);
}

// source line 102
unsafe extern "C" fn add_headset_event(mut status: i32, mut mask: i32, mut jackstatus: i32) {
    static mut headset_key_order: i32 = (0 as i32);
    (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = ((headset_key_order) as u16);
    if ((headset_key_order) == ((3 as i32))) {
        headset_key_order = (0 as i32);
    }
    { {
}
_printk(((b"\x017%s: enter, status: %d, mask: %d, jackstatus: %d\n\0".as_ptr()) as *const u8), ((b"add_headset_event\0".as_ptr()) as *const u8), status, mask, jackstatus) };
    if ((status) == ((0 as i32))) {
        (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32), (0 as i32))) as u16);
        (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32), (4 as i32))) as u16);
        return;
    } else {
        if ((status) == ((1 as i32))) {
            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (0 as i32))) as u16);
            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (8 as i32))) as u16);
            return;
        } else {
            if ((status) == ((3 as i32))) {
                match ((mask) as i128) {
                    16384 => '__kf_sw_1: {
                        if (!((jackstatus) != 0)) {
                            { let __old = headset_key_order; let __nv = (__old).wrapping_add(1); headset_key_order = __nv; __old };
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32), (0 as i32))) as u16);
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) | (((headset_key_order) << (((8 as i32)) as u32))))) as u16);
                        } else {
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32), (4 as i32))) as u16);
                        }
                        break '__kf_sw_1;
                    },
                    8192 => '__kf_sw_1: {
                        if (!((jackstatus) != 0)) {
                            { let __old = headset_key_order; let __nv = (__old).wrapping_add(1); headset_key_order = __nv; __old };
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (0 as i32))) as u16);
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) | (((headset_key_order) << (((8 as i32)) as u32))))) as u16);
                        } else {
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (4 as i32))) as u16);
                        }
                        break '__kf_sw_1;
                    },
                    4096 => '__kf_sw_1: {
                        if (!((jackstatus) != 0)) {
                            { let __old = headset_key_order; let __nv = (__old).wrapping_add(1); headset_key_order = __nv; __old };
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (0 as i32))) as u16);
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) | (((headset_key_order) << (((8 as i32)) as u32))))) as u16);
                        } else {
                            (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (4 as i32))) as u16);
                        }
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (0 as i32))) as u16);
                        (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (4 as i32))) as u16);
                        (*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = ((maxF((((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (8 as i32))) as u16);
                        break '__kf_sw_1;
                    },
                }
                return;
            }
        }
    }
}

// source line 155
unsafe extern "C" fn headset_status_read(mut filp: *mut file, mut buffer: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    static mut headset_status_read_freq: i32 = (0 as i32);
    sprintf((((&raw mut (buf))) as *mut u8), ((b"0x%04x 0x%04x 0x%04x 0x%04x 0x%04x 0x%04x\n\0".as_ptr()) as *const u8), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as i32));
    { {
}
_printk(((b"\x017%s: enter: %d, Get(%s)\n\0".as_ptr()) as *const u8), ((b"headset_status_read\0".as_ptr()) as *const u8), headset_status_read_freq, (((&raw mut (buf))) as *mut u8)) };
    { let __old = headset_status_read_freq; let __nv = __old.wrapping_add((1 as i32)); headset_status_read_freq = __nv; __nv };
    return simple_read_from_buffer(((buffer) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), strlen((((((&raw mut (buf))) as *mut u8)) as *const u8)));
}

// source line 167
unsafe extern "C" fn headset_status_write(mut filp: *mut file, mut buffer: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut buf1: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut buf_size: u64 = { let mut __UNIQUE_ID_x__539: u64 = count;
let mut __UNIQUE_ID_y__540: u64 = (3 as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__539) < (__UNIQUE_ID_y__540)) { __UNIQUE_ID_x__539 } else { __UNIQUE_ID_y__540 }) };
    static mut headset_status_write_freq: i32 = (0 as i32);
    sprintf((((&raw mut (buf1))) as *mut u8), ((b"0x%04x 0x%04x 0x%04x 0x%04x 0x%04x 0x%04x\n\0".as_ptr()) as *const u8), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (headset_status))) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as i32));
    { {
}
_printk(((b"\x017%s: enter: %d, Get(%s)\n\0".as_ptr()) as *const u8), ((b"headset_status_write\0".as_ptr()) as *const u8), headset_status_write_freq, (((&raw mut (buf1))) as *mut u8)) };
    { let __old = headset_status_write_freq; let __nv = __old.wrapping_add((1 as i32)); headset_status_write_freq = __nv; __nv };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((buffer) as *const core::ffi::c_void), buf_size)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if ((strncmp((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"0\0".as_ptr()) as *const u8), (((1 as i32)) as u64))) == ((0 as i32))) {
        memset((((((&raw mut (headset_status))) as *mut u16)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    }
    return ((count) as i64);
}

// source line 231
unsafe extern "C" fn wcd_program_hs_vref(mut mbhc: *mut wcd_mbhc) {
    let mut plug_type_cfg: *mut wcd_mbhc_plug_type_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc_plug_type_cfg);
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    let mut reg_val: u32 = 0 as u32;
    plug_type_cfg = (((((((((((((((*((*(mbhc)).mbhc_cfg)).calibration) as *mut wcd_mbhc_general_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_general_cfg)) as *mut wcd_mbhc_plug_detect_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_detect_cfg)) as *mut wcd_mbhc_plug_type_cfg);
    reg_val = (({ let __a: i32 = ((((core::ptr::read_unaligned(((&raw mut (*(plug_type_cfg)).v_hs_max)) as *const i16)) as i32)).wrapping_sub((1400 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(component)).dev) as *const device), ((b"%s: reg_val  = %x\n\0".as_ptr()) as *const u8), ((b"wcd_program_hs_vref\0".as_ptr()) as *const u8), reg_val);
 };
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).mask) as u32), ((reg_val) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).offset) as i32)) as u32)));
        }
    }
}

// source line 246
unsafe extern "C" fn wcd_program_btn_threshold(mut mbhc: *const wcd_mbhc, mut micbias: bool) {
    let mut btn_det: *mut wcd_mbhc_btn_detect_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc_btn_detect_cfg);
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    let mut card: *mut snd_soc_card = (*(component)).card;
    let mut btn_low: *mut i16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    let mut btn_high: *mut i16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    if (((*((*(mbhc)).mbhc_cfg)).calibration) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: calibration data is NULL\n\0".as_ptr()) as *const u8), ((b"wcd_program_btn_threshold\0".as_ptr()) as *const u8));
 };
        return;
    }
    btn_det = (((((((((((((((((((((*((*(mbhc)).mbhc_cfg)).calibration) as *mut wcd_mbhc_general_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_general_cfg)) as *mut wcd_mbhc_plug_detect_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_detect_cfg)) as *mut wcd_mbhc_plug_type_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_type_cfg)) as *mut wcd_mbhc_btn_detect_cfg);
    btn_low = (((&raw mut (*(btn_det))._v_btn_low)) as *mut i16);
    btn_high = ((((((((((&raw mut (*(btn_det))._v_btn_low)) as *mut [i16; 0])) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((2u64)).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*(btn_det)).num_btn)) as *const u8)) as u64)))) as isize) as *mut core::ffi::c_void)) as *mut i16);
    (((*((*(mbhc)).mbhc_cb)).set_btn_thr).unwrap_unchecked())(component, btn_low, btn_high, ((core::ptr::read_unaligned(((&raw mut (*(btn_det)).num_btn)) as *const u8)) as i32), micbias);
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_enable_curr_micbias(mut mbhc: *const wcd_mbhc, mut cs_mb_en: u32) {
    if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
        return;
    }
    { {
}
_printk(((b"\x017%s: enter, cs_mb_en: %d\n\0".as_ptr()) as *const u8), ((b"wcd_enable_curr_micbias\0".as_ptr()) as *const u8), cs_mb_en) };
    match ((cs_mb_en) as i128) {
        0 => '__kf_sw_1: {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            wcd_program_btn_threshold(mbhc, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).mask) as u32), (((((2 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            wcd_program_btn_threshold(mbhc, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            wcd_program_btn_threshold(mbhc, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x017%s: Invalid parameter\0".as_ptr()) as *const u8), ((b"wcd_enable_curr_micbias\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
    }
    { {
}
_printk(((b"\x017%s: exit\n\0".as_ptr()) as *const u8), ((b"wcd_enable_curr_micbias\0".as_ptr()) as *const u8)) };
}

// source line 319
unsafe extern "C" fn wcd_mbhc_get_event_string(mut event: i32) -> *const u8 {
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_MICBIAS_2_OFF\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WCD_EVENT_POST_MICBIAS_2_OFF\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_MICBIAS_2_ON\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WCD_EVENT_POST_MICBIAS_2_ON\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_HPHL_PA_ON\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"WCD_EVENT_POST_HPHL_PA_OFF\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_HPHR_PA_ON\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"WCD_EVENT_POST_HPHR_PA_OFF\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_HPHR_PA_OFF\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_HPHL_PA_OFF\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"WCD_EVENT_POST_DAPM_MICBIAS_2_ON\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_DAPM_MICBIAS_2_ON\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"WCD_EVENT_POST_DAPM_MICBIAS_2_OFF\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"WCD_EVENT_PRE_DAPM_MICBIAS_2_OFF\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"WCD_EVENT_OCP_OFF\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"WCD_EVENT_OCP_ON\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"WCD_EVENT_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 360
unsafe extern "C" fn wcd_event_notify(mut __kw_self: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut event: u32 = 0 as u32;
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut micbias2: bool = false;
    let mut micbias1: bool = false;
    let mut fsm_en: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                mbhc = ((data) as *mut wcd_mbhc);
                event = ((val) as u32);
                component = (*(mbhc)).component;
                micbias2 = ((0 as i32)) != 0;
                micbias1 = ((0 as i32)) != 0;
                fsm_en = (0 as u8);
                { {
}
_printk(((b"\x017%s: event %s (%d)\n\0".as_ptr()) as *const u8), ((b"wcd_event_notify\0".as_ptr()) as *const u8), wcd_mbhc_get_event_string(((event) as i32)), event) };
                if ((*((*(mbhc)).mbhc_cb)).micbias_enable_status).is_some() {
                    micbias2 = (((*((*(mbhc)).mbhc_cb)).micbias_enable_status).unwrap_unchecked())(mbhc, (2 as i32));
                    micbias1 = (((*((*(mbhc)).mbhc_cb)).micbias_enable_status).unwrap_unchecked())(mbhc, (1 as i32));
                }
                match ((event) as i128) {
                    8 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    4 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    6 => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                    2 => '__kf_sw_1: {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    },
                    13 => '__kf_sw_1: {
                        __kforge_lbl = 7; continue '__kforge_sm;
                    },
                    10 => '__kf_sw_1: {
                        __kforge_lbl = 8; continue '__kforge_sm;
                    },
                    14 => '__kf_sw_1: {
                        __kforge_lbl = 9; continue '__kforge_sm;
                    },
                    12 => '__kf_sw_1: {
                        __kforge_lbl = 10; continue '__kforge_sm;
                    },
                    9 => '__kf_sw_1: {
                        __kforge_lbl = 11; continue '__kforge_sm;
                    },
                    11 => '__kf_sw_1: {
                        __kforge_lbl = 12; continue '__kforge_sm;
                    },
                    15 => '__kf_sw_1: {
                        __kforge_lbl = 13; continue '__kforge_sm;
                    },
                    16 => '__kf_sw_1: {
                        __kforge_lbl = 14; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 15; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                (*(mbhc)).is_hs_recording = ((1 as i32)) != 0;
                { {
}
_printk(((b"\x017%s: is_capture: %d\n\0".as_ptr()) as *const u8), ((b"wcd_event_notify\0".as_ptr()) as *const u8), (((*(mbhc)).is_hs_recording) as i32)) };
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                if (!((*(mbhc)).micbias_enable)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).unwrap_unchecked())(component, (0 as i32), ((1 as i32)) != 0);
                    (((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).unwrap_unchecked())(component, (1 as i32), ((1 as i32)) != 0);
                    msleep((((50 as i32)) as u32));
                }
                if ((*((*(mbhc)).mbhc_cb)).set_auto_zeroing).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).set_auto_zeroing).unwrap_unchecked())(component, ((1 as i32)) != 0);
                }
                if ((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).unwrap_unchecked())(component, (0 as i32), ((0 as i32)) != 0);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: out_micb_en
            3 => {
                if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                            fsm_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u8);
                        } else {
                            fsm_en = ((((22 as i32)).wrapping_neg()) as u8);
                        }
                    }
                    if (fsm_en) != 0 {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                } else {
                    (*(mbhc)).is_hs_recording = ((1 as i32)) != 0;
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((1 as i32)) as u32));
                }
                if ((*((*(mbhc)).mbhc_cb)).set_cap_mode).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).set_cap_mode).unwrap_unchecked())(component, micbias1, ((1 as i32)) != 0);
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            4 => {
                if ((((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some()) && ((!((*(mbhc)).micbias_enable)))) {
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                            fsm_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u8);
                        } else {
                            fsm_en = ((((22 as i32)).wrapping_neg()) as u8);
                        }
                    }
                    if (fsm_en) != 0 {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            5 => {
                (*(mbhc)).is_hs_recording = ((0 as i32)) != 0;
                { {
}
_printk(((b"\x017%s: is_capture: %d\n\0".as_ptr()) as *const u8), ((b"wcd_event_notify\0".as_ptr()) as *const u8), (((*(mbhc)).is_hs_recording) as i32)) };
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_4
            6 => {
                if (!(((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some())) {
                    (*(mbhc)).is_hs_recording = ((0 as i32)) != 0;
                }
                if (*(mbhc)).micbias_enable {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((1 as i32)) as u32));
                    __kforge_lbl = 16; continue '__kforge_sm;
                }
                if ((*((*(mbhc)).mbhc_cb)).set_auto_zeroing).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).set_auto_zeroing).unwrap_unchecked())(component, ((0 as i32)) != 0);
                }
                if ((((*((*(mbhc)).mbhc_cb)).set_micbias_value).is_some()) && ((!((*(mbhc)).micbias_enable)))) {
                    (((*((*(mbhc)).mbhc_cb)).set_micbias_value).unwrap_unchecked())(component);
                }
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((2 as i32)) as u32));
                } else {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (0 as u32));
                }
                if ((*((*(mbhc)).mbhc_cb)).set_cap_mode).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).set_cap_mode).unwrap_unchecked())(component, micbias1, ((0 as i32)) != 0);
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_5
            7 => {
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_6
            8 => {
                mutex_lock((((&raw mut (hphl_pa_lock))) as *mut mutex));
                clear_bit((0 as i64), (((((&raw mut (*(mbhc)).hph_pa_dac_state)) as *mut u64)) as *mut u64));
                clear_bit((0 as i64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *mut u64));
                if micbias2 {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((1 as i32)) as u32));
                } else {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (0 as u32));
                }
                mutex_unlock((((&raw mut (hphl_pa_lock))) as *mut mutex));
                clear_bit((0 as i64), (((((&raw mut (*(mbhc)).hph_anc_state)) as *mut u64)) as *mut u64));
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_7
            9 => {
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 10;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_8
            10 => {
                mutex_lock((((&raw mut (hphr_pa_lock))) as *mut mutex));
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).hph_pa_dac_state)) as *mut u64)) as *mut u64));
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *mut u64));
                if micbias2 {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((1 as i32)) as u32));
                } else {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (0 as u32));
                }
                mutex_unlock((((&raw mut (hphr_pa_lock))) as *mut mutex));
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).hph_anc_state)) as *mut u64)) as *mut u64));
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 11;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_9
            11 => {
                set_bit((0 as i64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *mut u64));
                if micbias2 {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((1 as i32)) as u32));
                } else {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((2 as i32)) as u32));
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 12;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_10
            12 => {
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *mut u64));
                if micbias2 {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((1 as i32)) as u32));
                } else {
                    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((2 as i32)) as u32));
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 13;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_11
            13 => {
                (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).intr_ids)).hph_left_ocp, ((0 as i32)) != 0);
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 14;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_12
            14 => {
                (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).intr_ids)).hph_left_ocp, ((1 as i32)) != 0);
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 15;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_13
            15 => {
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 16;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            16 => {
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_cancel_btn_work(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut r: i32 = ((cancel_delayed_work_sync((((&raw mut (*(mbhc)).mbhc_btn_dwork)) as *mut delayed_work))) as i32);
    if (r) != 0 {
        (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
    }
    return r;
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_swch_level_remove(mut mbhc: *mut wcd_mbhc) -> bool {
    let mut result2: u16 = (0 as u16);
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((29 as i32)) as isize))).reg) != 0 {
            result2 = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((29 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((29 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((29 as i32)) as isize))).offset) as i32)) as u32))) as u16);
        } else {
            result2 = ((((22 as i32)).wrapping_neg()) as u16);
        }
    }
    return ((if (((result2) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 568
unsafe extern "C" fn wcd_mbhc_clr_and_turnon_hph_padac(mut mbhc: *mut wcd_mbhc) {
    let mut pa_turned_on: bool = ((0 as i32)) != 0;
    let mut wg_time: u8 = (0 as u8);
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).reg) != 0 {
            wg_time = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).offset) as i32)) as u32))) as u8);
        } else {
            wg_time = ((((22 as i32)).wrapping_neg()) as u8);
        }
    }
    { let __old = wg_time; let __nv = __old.wrapping_add((((1 as i32)) as u8)); wg_time = __nv; __nv };
    mutex_lock((((&raw mut (hphr_pa_lock))) as *mut mutex));
    if test_and_clear_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).hph_pa_dac_state)) as *mut u64)) as *mut u64)) {
        { {
}
_printk(((b"\x017%s: HPHR clear flag and enable PA\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_clr_and_turnon_hph_padac\0".as_ptr()) as *const u8)) };
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((26 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((26 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((26 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((26 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        pa_turned_on = ((1 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (hphr_pa_lock))) as *mut mutex));
    mutex_lock((((&raw mut (hphl_pa_lock))) as *mut mutex));
    if test_and_clear_bit((0 as i64), (((((&raw mut (*(mbhc)).hph_pa_dac_state)) as *mut u64)) as *mut u64)) {
        { {
}
_printk(((b"\x017%s: HPHL clear flag and enable PA\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_clr_and_turnon_hph_padac\0".as_ptr()) as *const u8)) };
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((27 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((27 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((27 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((27 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        pa_turned_on = ((1 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (hphl_pa_lock))) as *mut mutex));
    if pa_turned_on {
        { {
}
_printk(((b"\x017%s: PA was turned on by MBHC and not by DAPM\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_clr_and_turnon_hph_padac\0".as_ptr()) as *const u8)) };
        usleep_range(((((((wg_time) as i32)).wrapping_mul((1000 as i32)))) as u64), ((((((((wg_time) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((50 as i32)))) as u64));
    }
    if test_and_clear_bit((0 as i64), (((((&raw mut (*(mbhc)).hph_anc_state)) as *mut u64)) as *mut u64)) {
        usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
        { {
}
_printk(((b"\x017%s: HPHL ANC clear flag and enable ANC_EN\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_clr_and_turnon_hph_padac\0".as_ptr()) as *const u8)) };
        if ((*((*(mbhc)).mbhc_cb)).update_anc_state).is_some() {
            (((*((*(mbhc)).mbhc_cb)).update_anc_state).unwrap_unchecked())((*(mbhc)).component, ((1 as i32)) != 0, (0 as i32));
        }
    }
    if test_and_clear_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).hph_anc_state)) as *mut u64)) as *mut u64)) {
        usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
        { {
}
_printk(((b"\x017%s: HPHR ANC clear flag and enable ANC_EN\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_clr_and_turnon_hph_padac\0".as_ptr()) as *const u8)) };
        if ((*((*(mbhc)).mbhc_cb)).update_anc_state).is_some() {
            (((*((*(mbhc)).mbhc_cb)).update_anc_state).unwrap_unchecked())((*(mbhc)).component, ((1 as i32)) != 0, (1 as i32));
        }
    }
}

// source line 621
unsafe extern "C" fn wcd_mbhc_is_hph_pa_on(mut mbhc: *mut wcd_mbhc) -> bool {
    let mut hph_pa_on: bool = ((0 as i32)) != 0;
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) != 0 {
            hph_pa_on = (((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).offset) as i32)) as u32))) != 0;
        } else {
            hph_pa_on = (((22 as i32)).wrapping_neg()) != 0;
        }
    }
    return ((if (((hph_pa_on) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 630
unsafe extern "C" fn wcd_mbhc_set_and_turnoff_hph_padac(mut mbhc: *mut wcd_mbhc) {
    let mut wg_time: u8 = (0 as u8);
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).reg) != 0 {
            wg_time = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((25 as i32)) as isize))).offset) as i32)) as u32))) as u8);
        } else {
            wg_time = ((((22 as i32)).wrapping_neg()) as u8);
        }
    }
    { let __old = wg_time; let __nv = __old.wrapping_add((((1 as i32)) as u8)); wg_time = __nv; __nv };
    if wcd_mbhc_is_hph_pa_on(mbhc) {
        { {
}
_printk(((b"\x017%s PA is on, setting PA_OFF_ACK\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_set_and_turnoff_hph_padac\0".as_ptr()) as *const u8)) };
        set_bit((0 as i64), (((((&raw mut (*(mbhc)).hph_pa_dac_state)) as *mut u64)) as *mut u64));
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).hph_pa_dac_state)) as *mut u64)) as *mut u64));
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((37 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((37 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((37 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((37 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((38 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((38 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((38 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((38 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
    } else {
        { {
}
_printk(((b"\x017%s PA is off\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_set_and_turnoff_hph_padac\0".as_ptr()) as *const u8)) };
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    usleep_range(((((((wg_time) as i32)).wrapping_mul((1000 as i32)))) as u64), ((((((((wg_time) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((50 as i32)))) as u64));
    if ((((*((*(mbhc)).mbhc_cb)).is_anc_on).is_some()) && (((((((*((*(mbhc)).mbhc_cb)).is_anc_on).unwrap_unchecked())(mbhc)) as i32)) != 0)) {
        usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
        { {
}
_printk(((b"\x017%s ANC is on, setting ANC_OFF_ACK\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_set_and_turnoff_hph_padac\0".as_ptr()) as *const u8)) };
        set_bit((0 as i64), (((((&raw mut (*(mbhc)).hph_anc_state)) as *mut u64)) as *mut u64));
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).hph_anc_state)) as *mut u64)) as *mut u64));
        if ((*((*(mbhc)).mbhc_cb)).update_anc_state).is_some() {
            (((*((*(mbhc)).mbhc_cb)).update_anc_state).unwrap_unchecked())((*(mbhc)).component, ((0 as i32)) != 0, (0 as i32));
            (((*((*(mbhc)).mbhc_cb)).update_anc_state).unwrap_unchecked())((*(mbhc)).component, ((0 as i32)) != 0, (1 as i32));
        } else {
            { {
}
_printk(((b"\x017%s ANC is off\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_set_and_turnoff_hph_padac\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_get_impedance(mut mbhc: *mut wcd_mbhc, mut zl: *mut u32, mut zr: *mut u32) -> i32 {
    (*(zl)) = (*(mbhc)).zl;
    (*(zr)) = (*(mbhc)).zr;
    if ((((*(zl))) != 0) && (((*(zr))) != 0)) {
        return (0 as i32);
    } else {
        return ((22 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_hs_elec_irq(mut mbhc: *mut wcd_mbhc, mut irq_type: i32, mut enable: bool) {
    let mut irq: i32 = 0 as i32;
    {
        { let mut __ret_do_once: bool = (!((!((!(mutex_is_locked((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex))))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s: BCL should have acquired\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hs_elec_irq\0".as_ptr()) as *const u8));
    __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_1();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    }
    if ((irq_type) == ((0 as i32))) {
        irq = (*((*(mbhc)).intr_ids)).mbhc_hs_ins_intr;
    } else {
        if ((irq_type) == ((1 as i32))) {
            irq = (*((*(mbhc)).intr_ids)).mbhc_hs_rem_intr;
        } else {
            { {
}
_printk(((b"\x017%s: irq_type: %d, enable: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hs_elec_irq\0".as_ptr()) as *const u8), irq_type, ((enable) as i32)) };
            return;
        }
    }
    { {
}
_printk(((b"\x017%s: irq: %d, enable: %d, intr_status:%lu\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hs_elec_irq\0".as_ptr()) as *const u8), irq, ((enable) as i32), (*(mbhc)).intr_status) };
    if ((((generic_test_bit(((irq_type) as u64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *const u64))) as i32)) != (((enable) as i32))) {
        (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())((*(mbhc)).component, irq, enable);
        if enable {
            set_bit(((irq_type) as i64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *mut u64));
        } else {
            clear_bit(((irq_type) as i64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *mut u64));
        }
    }
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_report_plug(mut mbhc: *mut wcd_mbhc, mut insertion: i32, mut jack_type: u32) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    let mut is_pa_on: bool = ((0 as i32)) != 0;
    let mut fsm_en: u8 = (0 as u8);
    let mut extdev_type: i32 = (0 as i32);
    {
        { let mut __ret_do_once: bool = (!((!((!(mutex_is_locked((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex))))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s: BCL should have acquired\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8));
    __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_2();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    }
    { {
}
_printk(((b"\x017%s: enter insertion %d hph_status %x\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), insertion, (*(mbhc)).hph_status) };
    if (!((insertion) != 0)) {
        if (((*(mbhc)).hph_status) == ((((3 as i32)) as u32))) {
            lpass_cdc_tx_macro_mute_hs();
        }
        { let __lp = ((&raw mut (*(mbhc)).hph_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(jack_type)))); *__lp = __nv; __nv };
        if (wcd_cancel_btn_work(mbhc)) != 0 {
            { {
}
_printk(((b"\x017%s: button press is canceled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8)) };
        } else {
            if ((*(mbhc)).buttons_pressed) != 0 {
                { {
}
_printk(((b"\x017%s: release of button press%d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), jack_type) };
                wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).button_jack)) as *mut snd_soc_jack), (0 as i32), (*(mbhc)).buttons_pressed);
                { let __lp = ((&raw mut (*(mbhc)).buttons_pressed)) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((32256 as i32))))); *__lp = __nv; __nv };
            }
        }
        if (*(mbhc)).micbias_enable {
            if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
                (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())(component, (2 as i32), (3 as i32));
            }
            if ((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).is_some() {
                (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())(component, (2 as i32), ((0 as i32)) != 0);
            }
            if ((*((*(mbhc)).mbhc_cb)).set_micbias_value).is_some() {
                (((*((*(mbhc)).mbhc_cb)).set_micbias_value).unwrap_unchecked())(component);
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
            }
            (*(mbhc)).micbias_enable = ((0 as i32)) != 0;
        }
        (*(mbhc)).hph_type = (0 as u32);
        (*(mbhc)).zl = { let __lp = ((&raw mut (*(mbhc)).zr)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
        { {
}
_printk(((b"\x017%s: Reporting removal %d(%x)\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), jack_type, (*(mbhc)).hph_status) };
        wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack), (((*(mbhc)).hph_status) as i32), (15 as i32));
        wcd_mbhc_set_and_turnoff_hph_padac(mbhc);
        (*(mbhc)).current_plug = (0 as u8);
        (*(mbhc)).force_linein = ((0 as i32)) != 0;
    } else {
        if ((((((((*((*(mbhc)).mbhc_cfg)).detect_extn_cable) as i32)) != 0) && ((((((((*(mbhc)).current_plug) as i32)) == ((3 as i32)))) || (((jack_type) == ((((4 as i32)) as u32)))))))) && (((((*(mbhc)).hph_status) != 0) && ((((*(mbhc)).hph_status) != (jack_type)))))) {
            if ((((((*(mbhc)).micbias_enable) as i32)) != 0) && ((((*(mbhc)).hph_status) == ((((3 as i32)) as u32))))) {
                if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())(component, (2 as i32), (3 as i32));
                }
                if ((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())(component, (2 as i32), ((0 as i32)) != 0);
                }
                if ((*((*(mbhc)).mbhc_cb)).set_micbias_value).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).set_micbias_value).unwrap_unchecked())(component);
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                }
                (*(mbhc)).micbias_enable = ((0 as i32)) != 0;
            }
            (*(mbhc)).hph_type = (0 as u32);
            (*(mbhc)).zl = { let __lp = ((&raw mut (*(mbhc)).zr)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
            if (!((*(mbhc)).force_linein)) {
                { {
}
_printk(((b"\x017%s: Reporting removal (%x)\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), (*(mbhc)).hph_status) };
                wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack), (0 as i32), (15 as i32));
                if (((((*(mbhc)).current_plug) as i32)) == ((2 as i32))) {
                    extdev_type = (21 as i32);
                } else {
                    if (((((*(mbhc)).current_plug) as i32)) == ((1 as i32))) {
                        extdev_type = (20 as i32);
                    } else {
                        if (((((*(mbhc)).current_plug) as i32)) == ((3 as i32))) {
                            extdev_type = (23 as i32);
                        } else {
                            if (((((*(mbhc)).current_plug) as i32)) == ((4 as i32))) {
                                extdev_type = (62 as i32);
                            }
                        }
                    }
                }
                extcon_set_state_sync((*(mbhc)).extdev, ((extdev_type) as u32), ((0 as i32)) != 0);
            }
            if (((*(mbhc)).hph_status) == ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x017%s: Enable micbias\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8)) };
                wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((1 as i32)) as u32));
                { {
}
_printk(((b"\x017%s: set up elec removal detection\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8)) };
                usleep_range((((200 as i32)) as u64), (((210 as i32)) as u64));
                wcd_mbhc_hs_elec_irq(mbhc, (1 as i32), ((1 as i32)) != 0);
            }
            { let __lp = ((&raw mut (*(mbhc)).hph_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u32))); *__lp = __nv; __nv };
        }
        if (((((((*(mbhc)).current_plug) as i32)) == ((1 as i32)))) && (((jack_type) == ((((1 as i32)) as u32))))) {
            { let __lp = ((&raw mut (*(mbhc)).hph_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3 as i32)))) as u32))); *__lp = __nv; __nv };
        }
        if ((jack_type) == ((((1 as i32)) as u32))) {
            (*(mbhc)).current_plug = (((2 as i32)) as u8);
        } else {
            if ((jack_type) == ((((3 as i32)) as u32))) {
                (*(mbhc)).current_plug = (((1 as i32)) as u8);
                (*(mbhc)).jiffies_atreport = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
            } else {
                if ((jack_type) == ((((4 as i32)) as u32))) {
                    (*(mbhc)).current_plug = (((3 as i32)) as u8);
                } else {
                    { {
}
_printk(((b"\x017%s: invalid Jack type %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), jack_type) };
                }
            }
        }
        if ((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).is_some() {
            is_pa_on = (((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).unwrap_unchecked())(component);
        }
        if ((((((((((*(mbhc)).impedance_detect) as i32)) != 0) && (((*((*(mbhc)).mbhc_cb)).compute_impedance).is_some()))) && ((((*((*(mbhc)).mbhc_cfg)).linein_th) != ((0 as u32)))))) && ((!(is_pa_on)))) {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    fsm_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u8);
                } else {
                    fsm_en = ((((22 as i32)).wrapping_neg()) as u8);
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            (((*((*(mbhc)).mbhc_cb)).compute_impedance).unwrap_unchecked())(mbhc, (((&raw mut (*(mbhc)).zl)) as *mut u32), (((&raw mut (*(mbhc)).zr)) as *mut u32));
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), ((((((fsm_en) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            if (((((((*(mbhc)).zl) > ((*((*(mbhc)).mbhc_cfg)).linein_th))) && ((((*(mbhc)).zr) > ((*((*(mbhc)).mbhc_cfg)).linein_th))))) && (((jack_type) == ((((1 as i32)) as u32))))) {
                jack_type = (((4 as i32)) as u32);
                (*(mbhc)).force_linein = ((1 as i32)) != 0;
                (*(mbhc)).current_plug = (((3 as i32)) as u8);
                if ((*(mbhc)).hph_status) != 0 {
                    { let __lp = ((&raw mut (*(mbhc)).hph_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u32))); *__lp = __nv; __nv };
                    wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack), (((*(mbhc)).hph_status) as i32), (15 as i32));
                }
                { {
}
_printk(((b"\x017%s: Marking jack type as SND_JACK_LINEOUT\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8)) };
            }
            { {
}
_printk(((b"\x017%s: The impedance is: zl %d, zr %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), (*(mbhc)).zl, (*(mbhc)).zr) };
        }
        if (((((is_pa_on) as i32)) != 0) && ((((((*(mbhc)).force_linein) as i32)) == ((1 as i32))))) {
            jack_type = (((4 as i32)) as u32);
            (*(mbhc)).current_plug = (((3 as i32)) as u8);
            if ((*(mbhc)).hph_status) != 0 {
                { let __lp = ((&raw mut (*(mbhc)).hph_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u32))); *__lp = __nv; __nv };
                wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack), (((*(mbhc)).hph_status) as i32), (15 as i32));
            }
        }
        { let __lp = ((&raw mut (*(mbhc)).hph_status)) as *mut u32; let __old = *__lp; let __nv = (__old | (jack_type)); *__lp = __nv; __nv };
        if ((((jack_type) == ((((1 as i32)) as u32)))) && (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ramp_control).is_some())) {
            (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ramp_control).unwrap_unchecked())(component, ((0 as i32)) != 0);
        }
        { {
}
_printk(((b"\x017%s: Reporting insertion %d(%x)\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), jack_type, (*(mbhc)).hph_status) };
        wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack), (((((*(mbhc)).hph_status) | ((((8 as i32)) as u32)))) as i32), (15 as i32));
        wcd_mbhc_clr_and_turnon_hph_padac(mbhc);
    }
    { {
}
_printk(((b"\x017%s: leave hph_status %x\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_report_plug\0".as_ptr()) as *const u8), (*(mbhc)).hph_status) };
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_elec_hs_report_unplug(mut mbhc: *mut wcd_mbhc) {
    if (wcd_cancel_btn_work(mbhc)) != 0 {
        { {
}
_printk(((b"\x017%s: button press is canceled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_elec_hs_report_unplug\0".as_ptr()) as *const u8)) };
    }
    if ((*((*(mbhc)).mbhc_fn)).wcd_cancel_hs_detect_plug).is_some() {
        (((*((*(mbhc)).mbhc_fn)).wcd_cancel_hs_detect_plug).unwrap_unchecked())(mbhc, (((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct));
    } else {
        { {
}
_printk(((b"\x016%s: hs_detect_plug work not cancelled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_elec_hs_report_unplug\0".as_ptr()) as *const u8)) };
    }
    { {
}
_printk(((b"\x017%s: Report extension cable\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_elec_hs_report_unplug\0".as_ptr()) as *const u8)) };
    wcd_mbhc_report_plug(mbhc, (1 as i32), (((4 as i32)) as u32));
    extcon_set_state_sync((*(mbhc)).extdev, (((23 as i32)) as u32), ((1 as i32)) != 0);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mbhc)).event_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        wcd_mbhc_set_and_turnoff_hph_padac(mbhc);
    }
    wcd_mbhc_hs_elec_irq(mbhc, (1 as i32), ((0 as i32)) != 0);
    wcd_enable_curr_micbias(((mbhc) as *const wcd_mbhc), (((3 as i32)) as u32));
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((1 as i32)) != 0);
}

// source line 987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_find_plug_and_report(mut mbhc: *mut wcd_mbhc, mut plug_type: i32) {
    let mut anc_mic_found: bool = false;
    let mut jack_type: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    '__lbl_exit: {
        anc_mic_found = ((0 as i32)) != 0;
        ret = (0 as i32);
        if (*(mbhc)).deinit_in_progress {
            { {
}
_printk(((b"\x016%s: mbhc deinit in progess: ignore report\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_find_plug_and_report\0".as_ptr()) as *const u8)) };
            return;
        }
        { {
}
_printk(((b"\x017%s: enter current_plug(%d) new_plug(%d)\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_find_plug_and_report\0".as_ptr()) as *const u8), (((*(mbhc)).current_plug) as i32), plug_type) };
        {
            { let mut __ret_do_once: bool = (!((!((!(mutex_is_locked((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex))))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s: BCL should have acquired\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_find_plug_and_report\0".as_ptr()) as *const u8));
    __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_3();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
        }
        if (((((*(mbhc)).current_plug) as i32)) == (plug_type)) {
            { {
}
_printk(((b"\x017%s: cable already reported, exit\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_find_plug_and_report\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        if ((plug_type) == ((2 as i32))) {
            wcd_mbhc_report_plug(mbhc, (1 as i32), (((1 as i32)) as u32));
            ret = extcon_set_state_sync((*(mbhc)).extdev, (((21 as i32)) as u32), ((1 as i32)) != 0);
        } else {
            if ((plug_type) == ((4 as i32))) {
                if (((((*(mbhc)).current_plug) as i32)) == ((2 as i32))) {
                    wcd_mbhc_report_plug(mbhc, (0 as i32), (((1 as i32)) as u32));
                    ret = extcon_set_state_sync((*(mbhc)).extdev, (((21 as i32)) as u32), ((0 as i32)) != 0);
                }
                if (((((*(mbhc)).current_plug) as i32)) == ((1 as i32))) {
                    wcd_mbhc_report_plug(mbhc, (0 as i32), (((3 as i32)) as u32));
                    ret = extcon_set_state_sync((*(mbhc)).extdev, (((20 as i32)) as u32), ((0 as i32)) != 0);
                }
                ret = extcon_set_state_sync((*(mbhc)).extdev, (((62 as i32)) as u32), ((1 as i32)) != 0);
            } else {
                if ((plug_type) == ((1 as i32))) {
                    if ((((((*((*(mbhc)).mbhc_cfg)).enable_anc_mic_detect) as i32)) != 0) && (((*((*(mbhc)).mbhc_fn)).wcd_mbhc_detect_anc_plug_type).is_some())) {
                        anc_mic_found = (((*((*(mbhc)).mbhc_fn)).wcd_mbhc_detect_anc_plug_type).unwrap_unchecked())(mbhc);
                    }
                    jack_type = (((3 as i32)) as u32);
                    if (((((*(mbhc)).current_plug) as i32)) == ((2 as i32))) {
                        wcd_mbhc_report_plug(mbhc, (0 as i32), (((1 as i32)) as u32));
                    }
                    wcd_mbhc_report_plug(mbhc, (1 as i32), jack_type);
                    ret = extcon_set_state_sync((*(mbhc)).extdev, (((20 as i32)) as u32), ((1 as i32)) != 0);
                } else {
                    if ((plug_type) == ((3 as i32))) {
                        if (*((*(mbhc)).mbhc_cfg)).detect_extn_cable {
                            wcd_mbhc_report_plug(mbhc, (1 as i32), (((4 as i32)) as u32));
                            ret = extcon_set_state_sync((*(mbhc)).extdev, (((23 as i32)) as u32), ((1 as i32)) != 0);
                            { {
}
_printk(((b"\x017%s: setup mic trigger for further detection\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_find_plug_and_report\0".as_ptr()) as *const u8)) };
                            {
                                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                                }
                            }
                            {
                                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                                }
                            }
                            {
                                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).reg) != 0 {
                                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                                }
                            }
                            {
                                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
                                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                                }
                            }
                            wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((1 as i32)) != 0);
                        } else {
                            wcd_mbhc_report_plug(mbhc, (1 as i32), (((4 as i32)) as u32));
                            ret = extcon_set_state_sync((*(mbhc)).extdev, (((23 as i32)) as u32), ((1 as i32)) != 0);
                        }
                    } else {
                        { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    {
    }
    __warn_printk(((b"Unexpected current plug_type %d, plug_type %d [TF-HEADSET]\n\0".as_ptr()) as *const u8), (((*(mbhc)).current_plug) as i32), plug_type);
    __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_4();
    {
    }
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                    }
                }
            }
        }
    } // label: exit
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_find_plug_and_report\0".as_ptr()) as *const u8)) };
}

// source line 1084
unsafe extern "C" fn wcd_mbhc_moisture_detect(mut mbhc: *mut wcd_mbhc, mut detection_type: bool) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    if (((!((*((*(mbhc)).mbhc_cfg)).moisture_en))) && ((!((*((*(mbhc)).mbhc_cfg)).moisture_duty_cycle_en)))) {
        return ret;
    }
    if (((((!(((*((*(mbhc)).mbhc_cb)).mbhc_get_moisture_status).is_some()))) || ((!(((*((*(mbhc)).mbhc_cb)).mbhc_moisture_polling_ctrl).is_some()))))) || ((!(((*((*(mbhc)).mbhc_cb)).mbhc_moisture_detect_en).is_some())))) {
        return ret;
    }
    if (((*((*(mbhc)).mbhc_cb)).mbhc_get_moisture_status).unwrap_unchecked())(mbhc) {
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_polling_ctrl).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).mask) as u32), ((((((detection_type) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        ret = ((1 as i32)) != 0;
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        if (*((*(mbhc)).mbhc_cfg)).gnd_det_en {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((1 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
    } else {
        (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_polling_ctrl).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
        (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_detect_en).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 1115
unsafe extern "C" fn wcd_mbhc_set_hsj_connect(mut mbhc: *mut wcd_mbhc, mut connect: bool) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    if !((*(mbhc)).wcd_usbss_aatc_dev_np).is_null() {
        if connect {
            if ((!((*(mbhc)).mbhc_cb).is_null()) && (((*((*(mbhc)).mbhc_cb)).zdet_leakage_resistance).is_some())) {
                (((*((*(mbhc)).mbhc_cb)).zdet_leakage_resistance).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
            }
            if !(of_find_property((((*((*((*(component)).card)).dev)).of_node) as *const device_node), ((b"qcom,usbss-hsj-connect-enabled\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                wcd_usbss_switch_update((((5 as i32)) as u32), (((1 as i32)) as u32));
            }
        } else {
            if !(of_find_property((((*((*((*(component)).card)).dev)).of_node) as *const device_node), ((b"qcom,usbss-hsj-connect-enabled\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                wcd_usbss_switch_update((((5 as i32)) as u32), (0 as u32));
            }
            if ((!((*(mbhc)).mbhc_cb).is_null()) && (((*((*(mbhc)).mbhc_cb)).zdet_leakage_resistance).is_some())) {
                (((*((*(mbhc)).mbhc_cb)).zdet_leakage_resistance).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
            }
        }
    }
}

// source line 1145
unsafe extern "C" fn wcd_mbhc_swch_irq_handler(mut mbhc: *mut wcd_mbhc) {
    let mut detection_type: bool = false;
    let mut micbias1: bool = false;
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut jack_type: u32 = 0 as u32;
    let mut extdev_type: i32 = 0 as i32;
    '__lbl_done: {
        detection_type = ((0 as i32)) != 0;
        micbias1 = ((0 as i32)) != 0;
        component = (*(mbhc)).component;
        extdev_type = (0 as i32);
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(component)).dev) as *const device), ((b"%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8));
 };
        {
            { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8)) };
            mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
            { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8)) };
        }
        (*(mbhc)).in_swch_irq_handler = ((1 as i32)) != 0;
        if (wcd_cancel_btn_work(mbhc)) != 0 {
            { {
}
_printk(((b"\x017%s: button press is canceled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8)) };
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) != 0 {
                detection_type = (((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).offset) as i32)) as u32))) != 0;
            } else {
                detection_type = (((22 as i32)).wrapping_neg()) != 0;
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).mask) as u32), (((((((!(detection_type))) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        { {
}
_printk(((b"\x017%s: mbhc->current_plug: %d detection_type: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8), (((*(mbhc)).current_plug) as i32), ((detection_type) as i32)) };
        if ((*((*(mbhc)).mbhc_fn)).wcd_cancel_hs_detect_plug).is_some() {
            (((*((*(mbhc)).mbhc_fn)).wcd_cancel_hs_detect_plug).unwrap_unchecked())(mbhc, (((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct));
        } else {
            { {
}
_printk(((b"\x016%s: hs_detect_plug work not cancelled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8)) };
        }
        if ((*((*(mbhc)).mbhc_cb)).mbhc_micb_ramp_control).is_some() {
            (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ramp_control).unwrap_unchecked())(component, ((1 as i32)) != 0);
        }
        if ((*((*(mbhc)).mbhc_cb)).micbias_enable_status).is_some() {
            micbias1 = (((*((*(mbhc)).mbhc_cb)).micbias_enable_status).unwrap_unchecked())(mbhc, (1 as i32));
        }
        if (((((((*(mbhc)).current_plug) as i32)) == ((0 as i32)))) && ((((detection_type) as i32)) != 0)) {
            wcd_mbhc_set_hsj_connect(mbhc, ((1 as i32)) != 0);
            if wcd_mbhc_moisture_detect(mbhc, detection_type) {
                break '__lbl_done;
            }
            (((*((*(mbhc)).mbhc_cb)).mbhc_bias).unwrap_unchecked())(component, ((1 as i32)) != 0);
            if ((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).is_some() {
                (((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).unwrap_unchecked())(component, (2 as i32), ((1 as i32)) != 0);
            }
            if (((!((*((*(mbhc)).mbhc_cfg)).hs_ext_micbias))) && (((*((*(mbhc)).mbhc_cb)).micb_internal).is_some())) {
                (((*((*(mbhc)).mbhc_cb)).micb_internal).unwrap_unchecked())(component, (1 as i32), ((1 as i32)) != 0);
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            if ((*((*(mbhc)).mbhc_cb)).trim_btn_reg).is_some() {
                (((*((*(mbhc)).mbhc_cb)).trim_btn_reg).unwrap_unchecked())(component);
            }
            if ((*((*(mbhc)).mbhc_cb)).enable_mb_source).is_some() {
                (((*((*(mbhc)).mbhc_cb)).enable_mb_source).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
            }
            (*(mbhc)).btn_press_intr = ((0 as i32)) != 0;
            (*(mbhc)).is_btn_press = ((0 as i32)) != 0;
            (*((*(mbhc)).mbhc_cfg)).flip_switch = ((0 as i32)) != 0;
            if !((*(mbhc)).mbhc_fn).is_null() {
                (((*((*(mbhc)).mbhc_fn)).wcd_mbhc_detect_plug_type).unwrap_unchecked())(mbhc);
            }
        } else {
            if (((((((*(mbhc)).current_plug) as i32)) != ((0 as i32)))) && ((!(detection_type)))) {
                if ((*((*(mbhc)).mbhc_cb)).mbhc_force_micbias_disable).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_force_micbias_disable).unwrap_unchecked())(component, (2 as i32));
                }
                if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())(component, (2 as i32), (3 as i32));
                }
                if ((*((*(mbhc)).mbhc_cb)).enable_mb_source).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).enable_mb_source).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
                }
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                if ((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_common_micb_ctrl).unwrap_unchecked())(component, (2 as i32), ((0 as i32)) != 0);
                }
                if ((*((*(mbhc)).mbhc_cb)).set_cap_mode).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).set_cap_mode).unwrap_unchecked())(component, micbias1, ((0 as i32)) != 0);
                }
                (*(mbhc)).btn_press_intr = ((0 as i32)) != 0;
                (*(mbhc)).is_btn_press = ((0 as i32)) != 0;
                match (((((*(mbhc)).current_plug) as i32)) as i128) {
                    2 => '__kf_sw_1: {
                        jack_type = (((1 as i32)) as u32);
                        extdev_type = (21 as i32);
                        break '__kf_sw_1;
                    },
                    4 => '__kf_sw_1: {
                        jack_type = (((1 as i32)) as u32);
                        extdev_type = (62 as i32);
                        break '__kf_sw_1;
                    },
                    1 => '__kf_sw_1: {
                        if ((*((*(mbhc)).mbhc_cb)).micb_internal).is_some() {
                            (((*((*(mbhc)).mbhc_cb)).micb_internal).unwrap_unchecked())(component, (1 as i32), ((0 as i32)) != 0);
                        }
                        {
                            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).reg) != 0 {
                                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((30 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                            }
                        }
                        jack_type = (((3 as i32)) as u32);
                        extdev_type = (20 as i32);
                        break '__kf_sw_1;
                    },
                    3 => '__kf_sw_1: {
                        if (((*(mbhc)).mbhc_detection_logic) == ((((1 as i32)) as u32))) {
                            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).reg) != 0 {
                                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                            }
                        }
                        (*(mbhc)).is_extn_cable = ((0 as i32)) != 0;
                        jack_type = (((4 as i32)) as u32);
                        extdev_type = (23 as i32);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { {
}
_printk(((b"\x016%s: Invalid current plug: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8), (((*(mbhc)).current_plug) as i32)) };
                        jack_type = (((1 as i32)) as u32);
                        extdev_type = (62 as i32);
                        break '__kf_sw_1;
                    },
                }
                wcd_mbhc_hs_elec_irq(mbhc, (1 as i32), ((0 as i32)) != 0);
                wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((0 as i32)) != 0);
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((4 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                (*(mbhc)).extn_cable_hph_rem = ((0 as i32)) != 0;
                wcd_mbhc_report_plug(mbhc, (0 as i32), jack_type);
                extcon_set_state_sync((*(mbhc)).extdev, ((extdev_type) as u32), ((0 as i32)) != 0);
                if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                    if ((*((*(mbhc)).mbhc_cb)).clk_setup).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).clk_setup).unwrap_unchecked())((*(mbhc)).component, ((0 as i32)) != 0);
                    }
                }
                if ((((((*((*(mbhc)).mbhc_cfg)).moisture_en) as i32)) != 0) || (((((*((*(mbhc)).mbhc_cfg)).moisture_duty_cycle_en) as i32)) != 0)) {
                    if ((*((*(mbhc)).mbhc_cb)).mbhc_moisture_polling_ctrl).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_polling_ctrl).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
                    }
                    if ((*((*(mbhc)).mbhc_cb)).mbhc_moisture_detect_en).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_detect_en).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
                    }
                }
                wcd_mbhc_set_hsj_connect(mbhc, ((0 as i32)) != 0);
            } else {
                if (!(detection_type)) {
                    if ((*((*(mbhc)).mbhc_cb)).enable_mb_source).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).enable_mb_source).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
                    }
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                    (*(mbhc)).extn_cable_hph_rem = ((0 as i32)) != 0;
                }
            }
        }
    } // label: done
    (*(mbhc)).in_swch_irq_handler = ((0 as i32)) != 0;
    {
        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    }
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_swch_irq_handler\0".as_ptr()) as *const u8)) };
}

// source line 1332
unsafe extern "C" fn wcd_mbhc_mech_plug_detect_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut r: i32 = (1 as i32);
    let mut mbhc: *mut wcd_mbhc = ((data) as *mut wcd_mbhc);
    { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_mech_plug_detect_irq\0".as_ptr()) as *const u8)) };
    if ((mbhc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc))) {
        { {
}
_printk(((b"\x013%s: NULL irq data\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_mech_plug_detect_irq\0".as_ptr()) as *const u8)) };
        return (0 as u32);
    }
    if ((((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0) && (!((*(mbhc)).wcd_usbss_aatc_dev_np).is_null())) {
        { {
}
_printk(((b"\x017%s: leave, (irq_none)\0".as_ptr()) as *const u8), ((b"wcd_mbhc_mech_plug_detect_irq\0".as_ptr()) as *const u8)) };
        return (0 as u32);
    }
    if core::hint::unlikely((((((((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((1 as i32)) != 0)) as i32)) == ((0 as i32)))) {
        { {
}
_printk(((b"\x014%s: failed to hold suspend\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_mech_plug_detect_irq\0".as_ptr()) as *const u8)) };
        r = (0 as i32);
    } else {
        wcd_mbhc_swch_irq_handler(mbhc);
        (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
    }
    { {
}
_printk(((b"\x017%s: leave %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_mech_plug_detect_irq\0".as_ptr()) as *const u8), r) };
    return ((r) as u32);
}

// source line 1363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_get_button_mask(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut mask: i32 = (0 as i32);
    let mut btn: i32 = (((*((*(mbhc)).mbhc_cb)).map_btn_code_to_num).unwrap_unchecked())((*(mbhc)).component);
    match ((btn) as i128) {
        0 => '__kf_sw_1: {
            mask = (16384 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mask = (8192 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            mask = (4096 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            mask = (2048 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            mask = (1024 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            mask = (512 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return mask;
}

// source line 1397
unsafe extern "C" fn wcd_btn_lpress_fn(mut work: *mut work_struct) {
    let mut dwork: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut btn_result: i16 = (0 as i16);
    { {
}
_printk(((b"\x017%s: Enter\n\0".as_ptr()) as *const u8), ((b"wcd_btn_lpress_fn\0".as_ptr()) as *const u8)) };
    dwork = to_delayed_work(work);
    mbhc = { {
}
(((((((dwork) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd_mbhc) };
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((21 as i32)) as isize))).reg) != 0 {
            btn_result = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((21 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((21 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((21 as i32)) as isize))).offset) as i32)) as u32))) as i16);
        } else {
            btn_result = ((((22 as i32)).wrapping_neg()) as i16);
        }
    }
    if (((((*(mbhc)).current_plug) as i32)) == ((1 as i32))) {
        { {
}
_printk(((b"\x017%s: Reporting long button press event, btn_result: %d\n\0".as_ptr()) as *const u8), ((b"wcd_btn_lpress_fn\0".as_ptr()) as *const u8), ((btn_result) as i32)) };
        wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).button_jack)) as *mut snd_soc_jack), (*(mbhc)).buttons_pressed, (*(mbhc)).buttons_pressed);
    }
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_btn_lpress_fn\0".as_ptr()) as *const u8)) };
    (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
}

// source line 1419
unsafe extern "C" fn wcd_mbhc_fw_validate(mut data: *const core::ffi::c_void, mut size: u64) -> bool {
    let mut cfg_offset: u32 = 0 as u32;
    let mut btn_cfg: *mut wcd_mbhc_btn_detect_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc_btn_detect_cfg);
    let mut fw: firmware_cal = core::mem::zeroed::<firmware_cal>();
    (fw).data = ((((data) as *mut core::ffi::c_void)) as *mut u8);
    (fw).size = size;
    if (((fw).size) < ((106 as u64))) {
        return ((0 as i32)) != 0;
    }
    btn_cfg = (((((((((((((((((((((fw).data) as *mut wcd_mbhc_general_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_general_cfg)) as *mut wcd_mbhc_plug_detect_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_detect_cfg)) as *mut wcd_mbhc_plug_type_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_type_cfg)) as *mut wcd_mbhc_btn_detect_cfg);
    cfg_offset = (((((((((btn_cfg) as *mut core::ffi::c_void)) as usize as isize).wrapping_sub(((((fw).data) as *mut core::ffi::c_void)) as usize as isize))) as i64)) as u32);
    if (((fw).size) < (((((cfg_offset) as u64)).wrapping_add((((34u64)).wrapping_add(((((core::ptr::read_unaligned(((&raw mut (*(btn_cfg)).num_btn)) as *const u8)) as u64)).wrapping_mul((4 as u64))))))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1443
unsafe extern "C" fn wcd_mbhc_btn_press_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut mask: i32 = 0 as i32;
    let mut msec_val: u64 = 0 as u64;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_done: {
        mbhc = ((data) as *mut wcd_mbhc);
        { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
        complete((((&raw mut (*(mbhc)).btn_press_compl)) as *mut completion));
        {
            { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
            mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
            { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
        }
        wcd_cancel_btn_work(mbhc);
        if wcd_swch_level_remove(mbhc) {
            { {
}
_printk(((b"\x017%s: Switch level is low [TF-HEADSET]\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        if (*(mbhc)).is_btn_press {
            { {
}
_printk(((b"\x017%s: This button press maybe abnormal [TF-HEADSET]\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
        }
        (*(mbhc)).is_btn_press = ((1 as i32)) != 0;
        msec_val = ((jiffies_to_msecs(((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((*(mbhc)).jiffies_atreport)))) as u64);
        { {
}
_printk(((b"\x017%s: msec_val = %ld\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8), msec_val) };
        if ((msec_val) < ((((250 as i32)) as u64))) {
            { {
}
_printk(((b"\x017%s: Too short, ignore button press\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        if (*(mbhc)).in_swch_irq_handler {
            { {
}
_printk(((b"\x017%s: Swtich level changed, ignore button press\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        mask = wcd_mbhc_get_button_mask(mbhc);
        if ((mask) == ((16384 as i32))) {
            (*(mbhc)).btn_press_intr = ((1 as i32)) != 0;
        }
        if (((((*(mbhc)).current_plug) as i32)) != ((1 as i32))) {
            { {
}
_printk(((b"\x017%s: Plug isn't headset, ignore button press\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        { let __lp = ((&raw mut (*(mbhc)).buttons_pressed)) as *mut i32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
        (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
        if ((((schedule_delayed_work((((&raw mut (*(mbhc)).mbhc_btn_dwork)) as *mut delayed_work), msecs_to_jiffies((((400 as i32)) as u32)))) as i32)) == ((0 as i32))) {
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Button pressed twice without release event\n\0".as_ptr()) as *const u8));
    __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_5();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
        }
    } // label: done
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
    {
        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_btn_press_handler\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    }
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1498
unsafe extern "C" fn wcd_mbhc_release_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        mbhc = ((data) as *mut wcd_mbhc);
        { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
        {
            { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
            mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
            { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
        }
        if wcd_swch_level_remove(mbhc) {
            { {
}
_printk(((b"\x017%s: Switch level is low [TF-HEADSET]\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        if (*(mbhc)).is_btn_press {
            (*(mbhc)).is_btn_press = ((0 as i32)) != 0;
        } else {
            { {
}
_printk(((b"\x017%s: This release is for fake btn press [TF-HEADSET]\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        if (((((*(mbhc)).mbhc_detection_logic) == ((0 as u32)))) && ((((((*(mbhc)).current_plug) as i32)) == ((2 as i32))))) {
            wcd_mbhc_find_plug_and_report(mbhc, (1 as i32));
            break '__lbl_exit;
        }
        if ((((*(mbhc)).buttons_pressed) & ((32256 as i32)))) != 0 {
            ret = wcd_cancel_btn_work(mbhc);
            if ((ret) == ((0 as i32))) {
                { {
}
_printk(((b"\x017%s: Reporting long button release event\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
                wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).button_jack)) as *mut snd_soc_jack), (0 as i32), (*(mbhc)).buttons_pressed);
            } else {
                if (*(mbhc)).in_swch_irq_handler {
                    { {
}
_printk(((b"\x017%s: Switch irq kicked in, ignore\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
                } else {
                    { {
}
_printk(((b"\x017%s: Reporting btn %#x press\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8), (*(mbhc)).buttons_pressed) };
                    wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).button_jack)) as *mut snd_soc_jack), (*(mbhc)).buttons_pressed, (*(mbhc)).buttons_pressed);
                    { {
}
_printk(((b"\x017%s: Reporting btn %#x release\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8), (*(mbhc)).buttons_pressed) };
                    wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).button_jack)) as *mut snd_soc_jack), (0 as i32), (*(mbhc)).buttons_pressed);
                }
            }
            { let __lp = ((&raw mut (*(mbhc)).buttons_pressed)) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((32256 as i32))))); *__lp = __nv; __nv };
        }
    } // label: exit
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
    {
        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_release_handler\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    }
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1563
unsafe extern "C" fn wcd_mbhc_hphl_ocp_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut val: i32 = 0 as i32;
    '__lbl_done: {
        mbhc = ((data) as *mut wcd_mbhc);
        { {
}
_printk(((b"\x017%s: received HPHL OCP irq\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hphl_ocp_irq\0".as_ptr()) as *const u8)) };
        if !(mbhc).is_null() {
            if ((*((*(mbhc)).mbhc_cb)).hph_register_recovery).is_some() {
                if (((*((*(mbhc)).mbhc_cb)).hph_register_recovery).unwrap_unchecked())(mbhc) {
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((40 as i32)) as isize))).reg) != 0 {
                            val = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((40 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((40 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((40 as i32)) as isize))).offset) as i32)) as u32))) as i32);
                        } else {
                            val = ((22 as i32)).wrapping_neg();
                        }
                    }
                    if ((((val) != (((22 as i32)).wrapping_neg()))) && ((val) != 0)) {
                        (*(mbhc)).is_hph_ocp_pending = ((1 as i32)) != 0;
                    }
                    break '__lbl_done;
                }
            }
            if (((((*(mbhc)).hphlocp_cnt) as i32)) < ((20 as i32))) {
                { let __lp = ((&raw mut (*(mbhc)).hphlocp_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { {
}
_printk(((b"\x017%s: retry, hphlocp_cnt: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hphl_ocp_irq\0".as_ptr()) as *const u8), (((*(mbhc)).hphlocp_cnt) as i32)) };
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
            } else {
                (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).intr_ids)).hph_left_ocp, ((0 as i32)) != 0);
                wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack), (((*(mbhc)).hph_status) as i32), (15 as i32));
            }
        } else {
            { {
}
_printk(((b"\x013%s: Bad wcd9xxx_spmi private data\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hphl_ocp_irq\0".as_ptr()) as *const u8)) };
        }
    } // label: done
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1604
unsafe extern "C" fn wcd_mbhc_hphr_ocp_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    '__lbl_done: {
        mbhc = ((data) as *mut wcd_mbhc);
        { {
}
_printk(((b"\x017%s: received HPHR OCP irq\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hphr_ocp_irq\0".as_ptr()) as *const u8)) };
        if (!(!(mbhc).is_null())) {
            { {
}
_printk(((b"\x013%s: Bad mbhc private data\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hphr_ocp_irq\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        if (*(mbhc)).is_hph_ocp_pending {
            (*(mbhc)).is_hph_ocp_pending = ((0 as i32)) != 0;
            break '__lbl_done;
        }
        if ((*((*(mbhc)).mbhc_cb)).hph_register_recovery).is_some() {
            if (((*((*(mbhc)).mbhc_cb)).hph_register_recovery).unwrap_unchecked())(mbhc) {
                break '__lbl_done;
            }
        }
        if (((((*(mbhc)).hphrocp_cnt) as i32)) < ((20 as i32))) {
            { let __lp = ((&raw mut (*(mbhc)).hphrocp_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { {
}
_printk(((b"\x017%s: retry, hphrocp_cnt: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_hphr_ocp_irq\0".as_ptr()) as *const u8), (((*(mbhc)).hphrocp_cnt) as i32)) };
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((20 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
        } else {
            (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).intr_ids)).hph_right_ocp, ((0 as i32)) != 0);
            wcd_mbhc_jack_report(mbhc, (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack), (((*(mbhc)).hph_status) as i32), (15 as i32));
        }
    } // label: done
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1645
unsafe extern "C" fn wcd_mbhc_initialise(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_initialise\0".as_ptr()) as *const u8)) };
    {
        { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_initialise\0".as_ptr()) as *const u8)) };
        mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
        { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_initialise\0".as_ptr()) as *const u8)) };
    }
    mbhc_debugfs_dir = debugfs_create_dir(((b"mbhc\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(__kforge_is_err(((mbhc_debugfs_dir) as *const core::ffi::c_void)))) {
        debugfs_create_file_full(((b"headset_status\0".as_ptr()) as *const u8), (((438 as i32)) as u16), mbhc_debugfs_dir, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mbhc_headset_status_fops))) as *const file_operations));
    }
    if ((*((*(mbhc)).mbhc_cb)).hph_pull_up_control_v2).is_some() {
        (((*((*(mbhc)).mbhc_cb)).hph_pull_up_control_v2).unwrap_unchecked())(component, ((-1i128) as i32));
    } else {
        if ((*((*(mbhc)).mbhc_cb)).hph_pull_up_control).is_some() {
            (((*((*(mbhc)).mbhc_cb)).hph_pull_up_control).unwrap_unchecked())(component, ((-1i128) as i32));
        } else {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
    }
    if ((((((((*((*(mbhc)).mbhc_cfg)).moisture_en) as i32)) != 0) && (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_config).is_some()))) && ((!((*((*(mbhc)).mbhc_cfg)).moisture_duty_cycle_en)))) {
        (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_config).unwrap_unchecked())(mbhc);
    } else {
        if ((*((*(mbhc)).mbhc_cb)).mbhc_moisture_detect_en).is_some() {
            (((*((*(mbhc)).mbhc_cb)).mbhc_moisture_detect_en).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
        }
    }
    if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
        if ((*((*(mbhc)).mbhc_cb)).hph_pull_up_control_v2).is_some() {
            (((*((*(mbhc)).mbhc_cb)).hph_pull_up_control_v2).unwrap_unchecked())(component, (24 as i32));
        } else {
            if ((*((*(mbhc)).mbhc_cb)).hph_pull_up_control).is_some() {
                (((*((*(mbhc)).mbhc_cb)).hph_pull_up_control).unwrap_unchecked())(component, (0 as i32));
            } else {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((5 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((7 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((7 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((7 as i32)) as isize))).mask) as u32), (((((((*(mbhc)).hphl_swh) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((7 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((8 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((8 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((8 as i32)) as isize))).mask) as u32), (((((((*(mbhc)).gnd_swh) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((8 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((9 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((9 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((9 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((9 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((((((*((*(mbhc)).mbhc_cfg)).gnd_det_en) as i32)) != 0) && (((*((*(mbhc)).mbhc_cb)).mbhc_gnd_det_ctrl).is_some())) {
        (((*((*(mbhc)).mbhc_cb)).mbhc_gnd_det_ctrl).unwrap_unchecked())(component, ((1 as i32)) != 0);
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((6 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((6 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((6 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((6 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    } else {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).mask) as u32), (((((8 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
    } else {
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).mask) as u32), (((((6 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((12 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
    }
    if ((*((*(mbhc)).mbhc_cb)).mbhc_button_debounce_set).is_some() {
        (((*((*(mbhc)).mbhc_cb)).mbhc_button_debounce_set).unwrap_unchecked())(component);
    } else {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((13 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((13 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((13 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((13 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    (((*((*(mbhc)).mbhc_cb)).mbhc_bias).unwrap_unchecked())(component, ((1 as i32)) != 0);
    if ((*((*(mbhc)).mbhc_cb)).clk_setup).is_some() {
        if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
            (((*((*(mbhc)).mbhc_cb)).clk_setup).unwrap_unchecked())(component, ((0 as i32)) != 0);
        } else {
            (((*((*(mbhc)).mbhc_cb)).clk_setup).unwrap_unchecked())(component, ((1 as i32)) != 0);
        }
    }
    wcd_program_hs_vref(mbhc);
    wcd_program_btn_threshold(((mbhc) as *const wcd_mbhc), ((0 as i32)) != 0);
    reinit_completion((((&raw mut (*(mbhc)).btn_press_compl)) as *mut completion));
    {
        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_initialise\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    }
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_initialise\0".as_ptr()) as *const u8)) };
    return ret;
}

// source line 1748
unsafe extern "C" fn wcd_mbhc_fw_read(mut work: *mut work_struct) {
    let mut dwork: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_data: *mut firmware_cal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retry: i32 = (0 as i32);
    let mut use_default_cal: bool = ((0 as i32)) != 0;
    dwork = to_delayed_work(work);
    mbhc = { {
}
(((((((dwork) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd_mbhc) };
    component = (*(mbhc)).component;
    '__kf_loop_1: while ((retry) < ((15 as i32))) {
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        { {
}
_printk(((b"\x017%s:Attempt %d to request MBHC firmware\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_fw_read\0".as_ptr()) as *const u8), retry) };
        if ((*((*(mbhc)).mbhc_cb)).get_hwdep_fw_cal).is_some() {
            fw_data = (((*((*(mbhc)).mbhc_cb)).get_hwdep_fw_cal).unwrap_unchecked())(mbhc, (((2 as i32)) as u32));
        }
        if (!(!(fw_data).is_null())) {
            ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), ((b"wcd9320/wcd9320_mbhc.bin\0".as_ptr()) as *const u8), (*(component)).dev);
        }
        if ((((ret) != ((0 as i32)))) && ((!(!(fw_data).is_null())))) {
            usleep_range((((4000000 as i32)) as u64), (((4000100 as i32)) as u64));
        } else {
            { {
}
_printk(((b"\x017%s: MBHC Firmware read successful\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_fw_read\0".as_ptr()) as *const u8)) };
            break '__kf_loop_1;
        }
    }
    if (!(!(fw_data).is_null())) {
        { {
}
_printk(((b"\x017%s: using request_firmware\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_fw_read\0".as_ptr()) as *const u8)) };
    } else {
        { {
}
_printk(((b"\x017%s: using hwdep cal\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_fw_read\0".as_ptr()) as *const u8)) };
    }
    if ((((ret) != ((0 as i32)))) && ((!(!(fw_data).is_null())))) {
        { {
}
_printk(((b"\x013%s: Cannot load MBHC firmware use default cal\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_fw_read\0".as_ptr()) as *const u8)) };
        use_default_cal = ((1 as i32)) != 0;
    }
    if (!(use_default_cal)) {
        let mut data: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
        let mut size: u64 = 0 as u64;
        if !(fw_data).is_null() {
            data = (((*(fw_data)).data) as *const core::ffi::c_void);
            size = (*(fw_data)).size;
        } else {
            data = (((*(fw)).data) as *const core::ffi::c_void);
            size = (*(fw)).size;
        }
        if ((((wcd_mbhc_fw_validate(data, size)) as i32)) == ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: Invalid MBHC cal data size use default cal\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_fw_read\0".as_ptr()) as *const u8)) };
            if (!(!(fw_data).is_null())) {
                release_firmware(fw);
            }
        } else {
            if !(fw_data).is_null() {
                (*((*(mbhc)).mbhc_cfg)).calibration = (((*(fw_data)).data) as *mut core::ffi::c_void);
                (*(mbhc)).mbhc_cal = fw_data;
            } else {
                (*((*(mbhc)).mbhc_cfg)).calibration = (((*(fw)).data) as *mut core::ffi::c_void);
                (*(mbhc)).mbhc_fw = fw;
            }
        }
    }
    wcd_mbhc_initialise(mbhc);
}

// source line 1829
unsafe extern "C" fn wcd_mbhc_set_keycode(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut r#type: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut result: i32 = (0 as i32);
    let mut btn_key_code: *mut i32 = (((&raw mut (*((*(mbhc)).mbhc_cfg)).key_code)) as *mut i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (((*(btn_key_code).wrapping_offset((i) as isize))) != ((0 as i32))) {
                match ((i) as i128) {
                    0 => '__kf_sw_2: {
                        r#type = (((16384 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        r#type = (((8192 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        r#type = (((4096 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        r#type = (((2048 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        r#type = (((1024 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        r#type = (((512 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Wrong button number:%d\n\0".as_ptr()) as *const u8), i);
    __kabi_asm_mbhc_dlkm_wcd_mbhc_v2_6();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
                        result = ((1 as i32)).wrapping_neg();
                        return result;
                    },
                }
                ret = snd_jack_set_key(((*(mbhc)).button_jack).jack, r#type, (*(btn_key_code).wrapping_offset((i) as isize)));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s: Failed to set code for %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_set_keycode\0".as_ptr()) as *const u8), (*(btn_key_code).wrapping_offset((i) as isize))) };
                    result = ((1 as i32)).wrapping_neg();
                    return result;
                }
                input_set_capability((*(((*(mbhc)).button_jack).jack)).input_dev, (((1 as i32)) as u32), (((*(btn_key_code).wrapping_offset((i) as isize))) as u32));
                { {
}
_printk(((b"\x017%s: set btn%d key code:%d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_set_keycode\0".as_ptr()) as *const u8), i, (*(btn_key_code).wrapping_offset((i) as isize))) };
            }
        }
    }
    if ((*(btn_key_code).wrapping_offset(((0 as i32)) as isize))) != 0 {
        (*(mbhc)).is_btn_already_regd = ((1 as i32)) != 0;
    }
    return result;
}

// source line 1886
unsafe extern "C" fn wcd_mbhc_init_gpio(mut mbhc: *mut wcd_mbhc, mut mbhc_cfg: *mut wcd_mbhc_config, mut gpio_dt_str: *const u8, mut gpio: *mut i32, mut gpio_dn: *mut *mut device_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    if (((!(!(mbhc).is_null()))) || ((!(!(mbhc_cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    component = (*(mbhc)).component;
    card = (*(component)).card;
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"%s: gpio %s\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init_gpio\0".as_ptr()) as *const u8), gpio_dt_str);
 };
    (*(gpio_dn)) = of_parse_phandle((((*((*(card)).dev)).of_node) as *const device_node), gpio_dt_str, (0 as i32));
    if (!(!((*(gpio_dn))).is_null())) {
        (*(gpio)) = of_get_named_gpio((((*((*(card)).dev)).of_node) as *const device_node), gpio_dt_str, (0 as i32));
        if (!(gpio_is_valid((*(gpio))))) {
            { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s, property %s not in node %s\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init_gpio\0".as_ptr()) as *const u8), gpio_dt_str, (*((*((*(card)).dev)).of_node)).full_name);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 1912
unsafe extern "C" fn wcd_mbhc_usbc_ana_event_handler(mut nb: *mut notifier_block, mut mode: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut mbhc: *mut wcd_mbhc = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((792 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd_mbhc) };
    let mut config: *mut wcd_mbhc_config = (*(mbhc)).mbhc_cfg;
    let mut l_det_en: i32 = (0 as i32);
    let mut detection_type: i32 = (0 as i32);
    let mut cable_status: *mut bool = ((ptr) as *mut bool);
    if (!(!(mbhc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((mode) == ((((1 as i32)) as u64))) {
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"enter, %s: mode = %lu\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_usbc_ana_event_handler\0".as_ptr()) as *const u8), mode);
 };
        msm_cdc_pinctrl_select_active_state((*(config)).uart_audio_switch_gpio_p);
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"disable uart\n\0".as_ptr()) as *const u8));
 };
        if !((*(mbhc)).wcd_usbss_aatc_dev_np).is_null() {
            if ((cable_status) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool))) {
                wcd_usbss_switch_update((((3 as i32)) as u32), (((1 as i32)) as u32));
            } else {
                if (!((*(cable_status)))) {
                    wcd_usbss_switch_update((((3 as i32)) as u32), (((1 as i32)) as u32));
                } else {
                    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"skip AATC switch settings, cable_status= %d\0".as_ptr()) as *const u8), (((*(cable_status))) as i32));
 };
                }
            }
        }
        if ((*((*(mbhc)).mbhc_cb)).clk_setup).is_some() {
            (((*((*(mbhc)).mbhc_cb)).clk_setup).unwrap_unchecked())((*(mbhc)).component, ((0 as i32)) != 0);
            (((*((*(mbhc)).mbhc_cb)).clk_setup).unwrap_unchecked())((*(mbhc)).component, ((1 as i32)) != 0);
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        if !((*(mbhc)).wcd_usbss_aatc_dev_np).is_null() {
            if core::hint::unlikely((((((((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((1 as i32)) != 0)) as i32)) == ((0 as i32)))) {
                { {
}
_printk(((b"\x014%s: failed to hold suspend\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_usbc_ana_event_handler\0".as_ptr()) as *const u8)) };
            } else {
                if (((((*(mbhc)).current_plug) as i32)) == ((0 as i32))) {
                    wcd_mbhc_swch_irq_handler(mbhc);
                }
                (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
            }
        }
    } else {
        if ((mode) < ((((3 as i32)) as u64))) {
            msm_cdc_pinctrl_select_sleep_state((*(config)).uart_audio_switch_gpio_p);
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"enable uart\n\0".as_ptr()) as *const u8));
 };
            if !((*(mbhc)).wcd_usbss_aatc_dev_np).is_null() {
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                        l_det_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as i32);
                    } else {
                        l_det_en = ((22 as i32)).wrapping_neg();
                    }
                }
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) != 0 {
                        detection_type = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).offset) as i32)) as u32))) as i32);
                    } else {
                        detection_type = ((22 as i32)).wrapping_neg();
                    }
                }
                if ((((mode) == ((0 as u64)))) && ((!((detection_type) != 0)))) {
                    if core::hint::unlikely((((((((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((1 as i32)) != 0)) as i32)) == ((0 as i32)))) {
                        { {
}
_printk(((b"\x014%s: failed to hold suspend\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_usbc_ana_event_handler\0".as_ptr()) as *const u8)) };
                    } else {
                        wcd_mbhc_swch_irq_handler(mbhc);
                        (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
                    }
                    wcd_usbss_switch_update((((3 as i32)) as u32), (0 as u32));
                    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"leave, %s: mode = %lu\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_usbc_ana_event_handler\0".as_ptr()) as *const u8), mode);
 };
                }
            }
        } else {
            if ((mode) == ((((3 as i32)) as u64))) {
                if ((*((*(mbhc)).mbhc_cb)).surge_reset_routine).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).surge_reset_routine).unwrap_unchecked())(mbhc);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2006
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_start(mut mbhc: *mut wcd_mbhc, mut mbhc_cfg: *mut wcd_mbhc_config) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut usb_c_dt: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_err: {
        rc = (0 as i32);
        usb_c_dt = ((b"qcom,msm-mbhc-usbc-audio-supported\0".as_ptr()) as *const u8);
        if (((!(!(mbhc).is_null()))) || ((!(!(mbhc_cfg).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        component = (*(mbhc)).component;
        card = (*(component)).card;
        (*(mbhc)).mbhc_cfg = mbhc_cfg;
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8));
 };
        (*(mbhc_cfg)).enable_usbc_analog = (0 as u32);
        if !(of_find_property((((*((*(card)).dev)).of_node) as *const device_node), usb_c_dt, (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            rc = of_property_read_u32((((*((*(card)).dev)).of_node) as *const device_node), usb_c_dt, (((&raw mut (*(mbhc_cfg)).enable_usbc_analog)) as *mut u32));
        }
        if (((((*(mbhc_cfg)).enable_usbc_analog) == ((0 as u32)))) || (((rc) != ((0 as i32))))) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(card)).dev) as *const device), ((b"%s: %s in dt node is missing or false\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8), usb_c_dt);
 };
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(card)).dev) as *const device), ((b"%s: skipping USB c analog configuration\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8));
 };
        }
        if ((*(mbhc_cfg)).enable_usbc_analog) != 0 {
            if !(of_find_property((((*((*(card)).dev)).of_node) as *const device_node), ((b"qcom,uart-audio-sw-gpio\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                rc = wcd_mbhc_init_gpio(mbhc, mbhc_cfg, ((b"qcom,uart-audio-sw-gpio\0".as_ptr()) as *const u8), (((&raw mut (*(mbhc_cfg)).uart_audio_switch_gpio)) as *mut i32), (((&raw mut (*(mbhc_cfg)).uart_audio_switch_gpio_p)) as *mut *mut device_node));
                if (rc) != 0 {
                    break '__lbl_err;
                }
            }
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"%s: usbc analog enabled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8));
 };
            (*(mbhc)).swap_thr = (((2 as i32)) as u32);
            if (((!(!((*(mbhc)).wcd_usbss_aatc_dev_np).is_null()))) && ((!(!((*(mbhc)).fsa_aatc_dev_np).is_null())))) {
                { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: wcd939x or fsa i2c node not found\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        if ((*(mbhc_cfg)).enable_usbc_analog) != 0 {
            (*(mbhc_cfg)).moisture_en = ((0 as i32)) != 0;
            (*(mbhc_cfg)).moisture_duty_cycle_en = ((0 as i32)) != 0;
            { {
}
_printk(((b"\x017%s: Disable moisture detect and duty cycle of AATC\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8)) };
        }
        if (((!((*(mbhc)).is_btn_already_regd))) && ((wcd_mbhc_set_keycode(mbhc)) != 0)) {
            { {
}
_printk(((b"\x013Set btn key code error!!!\n\0".as_ptr()) as *const u8)) };
        }
        if (((((!((*((*(mbhc)).mbhc_cfg)).read_fw_bin))) || (((((((*((*(mbhc)).mbhc_cfg)).read_fw_bin) as i32)) != 0) && (!((*(mbhc)).mbhc_fw).is_null()))))) || (((((((*((*(mbhc)).mbhc_cfg)).read_fw_bin) as i32)) != 0) && (!((*(mbhc)).mbhc_cal).is_null())))) {
            rc = wcd_mbhc_initialise(mbhc);
            if (rc) != 0 {
                { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: wcd mbhc initialize failed\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8));
 };
                break '__lbl_err;
            }
        } else {
            if (((!(!((*(mbhc)).mbhc_fw).is_null()))) || ((!(!((*(mbhc)).mbhc_cal).is_null())))) {
                schedule_delayed_work((((&raw mut (*(mbhc)).mbhc_firmware_dwork)) as *mut delayed_work), usecs_to_jiffies((((4000000 as i32)) as u32)));
            } else {
                { {
}
_printk(((b"\x013%s: Skipping to read mbhc fw, 0x%pK %pK\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8), (*(mbhc)).mbhc_fw, (*(mbhc)).mbhc_cal) };
            }
        }
        if ((*(mbhc_cfg)).enable_usbc_analog) != 0 {
            ((*(mbhc)).aatc_dev_nb).notifier_call = Some(wcd_mbhc_usbc_ana_event_handler);
            ((*(mbhc)).aatc_dev_nb).priority = (0 as i32);
            if !((*(mbhc)).wcd_usbss_aatc_dev_np).is_null() {
                rc = wcd_usbss_reg_notifier((((&raw mut (*(mbhc)).aatc_dev_nb)) as *mut notifier_block), (*(mbhc)).wcd_usbss_aatc_dev_np);
            }
            if !((*(mbhc)).fsa_aatc_dev_np).is_null() {
                rc = fsa4480_reg_notifier((((&raw mut (*(mbhc)).aatc_dev_nb)) as *mut notifier_block), (*(mbhc)).fsa_aatc_dev_np);
            }
        }
        return rc;
    } // label: err
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*((*(mbhc)).component)).dev) as *const device), ((b"%s: leave %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_start\0".as_ptr()) as *const u8), rc);
 };
    return rc;
    0 as i32
}

// source line 2114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_stop(mut mbhc: *mut wcd_mbhc) {
    { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_stop\0".as_ptr()) as *const u8)) };
    if (((((*(mbhc)).current_plug) as i32)) != ((0 as i32))) {
        if ((!((*(mbhc)).mbhc_cb).is_null()) && (((*((*(mbhc)).mbhc_cb)).skip_imped_detect).is_some())) {
            (((*((*(mbhc)).mbhc_cb)).skip_imped_detect).unwrap_unchecked())((*(mbhc)).component);
        }
    }
    (*(mbhc)).current_plug = (0 as u8);
    (*(mbhc)).hph_status = (0 as u32);
    if ((!((*(mbhc)).mbhc_cb).is_null()) && (((*((*(mbhc)).mbhc_cb)).irq_control).is_some())) {
        (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).intr_ids)).hph_left_ocp, ((0 as i32)) != 0);
        (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).intr_ids)).hph_right_ocp, ((0 as i32)) != 0);
    }
    if ((!((*(mbhc)).mbhc_fw).is_null()) || (!((*(mbhc)).mbhc_cal).is_null())) {
        cancel_delayed_work_sync((((&raw mut (*(mbhc)).mbhc_firmware_dwork)) as *mut delayed_work));
        if (!(!((*(mbhc)).mbhc_cal).is_null())) {
            release_firmware((*(mbhc)).mbhc_fw);
        }
        (*(mbhc)).mbhc_fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        (*(mbhc)).mbhc_cal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    }
    if ((((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0) && (!((*(mbhc)).wcd_usbss_aatc_dev_np).is_null())) {
        wcd_usbss_unreg_notifier((((&raw mut (*(mbhc)).aatc_dev_nb)) as *mut notifier_block), (*(mbhc)).wcd_usbss_aatc_dev_np);
    }
    if ((((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0) && (!((*(mbhc)).fsa_aatc_dev_np).is_null())) {
        fsa4480_unreg_notifier((((&raw mut (*(mbhc)).aatc_dev_nb)) as *mut notifier_block), (*(mbhc)).fsa_aatc_dev_np);
    }
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_stop\0".as_ptr()) as *const u8)) };
}

// source line 2158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_init(mut mbhc: *mut wcd_mbhc, mut component: *mut snd_soc_component, mut mbhc_cb: *const wcd_mbhc_cb, mut mbhc_cdc_intr_ids: *const wcd_mbhc_intr, mut wcd_mbhc_regs: *mut wcd_mbhc_register, mut impedance_det_en: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hph_swh: i32 = 0 as i32;
    let mut gnd_swh: i32 = 0 as i32;
    let mut hph_moist_config: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut hph_switch: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut gnd_switch: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut hs_thre: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut hph_thre: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_err_mbhc_sw_irq: {
            '__lbl_err_btn_press_irq: {
                '__lbl_err_btn_release_irq: {
                    '__lbl_err_mbhc_hs_ins_irq: {
                        '__lbl_err_mbhc_hs_rem_irq: {
                            '__lbl_err_hphl_ocp_irq: {
                                '__lbl_err_hphr_ocp_irq: {
                                    '__lbl_err_ext_dev: {
                                        ret = (0 as i32);
                                        hph_swh = (0 as i32);
                                        gnd_swh = (0 as i32);
                                        card = (*(component)).card;
                                        hph_switch = ((b"qcom,msm-mbhc-hphl-swh\0".as_ptr()) as *const u8);
                                        gnd_switch = ((b"qcom,msm-mbhc-gnd-swh\0".as_ptr()) as *const u8);
                                        hs_thre = ((b"qcom,msm-mbhc-hs-mic-max-threshold-mv\0".as_ptr()) as *const u8);
                                        hph_thre = ((b"qcom,msm-mbhc-hs-mic-min-threshold-mv\0".as_ptr()) as *const u8);
                                        { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8)) };
                                        ret = of_property_read_u32((((*((*(card)).dev)).of_node) as *const device_node), hph_switch, (((((&raw mut (hph_swh))) as *mut i32)) as *mut u32));
                                        if (ret) != 0 {
                                            { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: missing %s in dt node [TF-HEADSET]\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), hph_switch);
 };
                                            break '__lbl_err;
                                        }
                                        ret = of_property_read_u32((((*((*(card)).dev)).of_node) as *const device_node), gnd_switch, (((((&raw mut (gnd_swh))) as *mut i32)) as *mut u32));
                                        if (ret) != 0 {
                                            { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: missing %s in dt node [TF-HEADSET]\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), gnd_switch);
 };
                                            break '__lbl_err;
                                        }
                                        ret = of_property_read_u32((((*((*(card)).dev)).of_node) as *const device_node), hs_thre, (((&raw mut (*(mbhc)).hs_thr)) as *mut u32));
                                        if (ret) != 0 {
                                            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(card)).dev) as *const device), ((b"%s: missing %s in dt node\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), hs_thre);
 };
                                        }
                                        ret = of_property_read_u32((((*((*(card)).dev)).of_node) as *const device_node), hph_thre, (((&raw mut (*(mbhc)).hph_thr)) as *mut u32));
                                        if (ret) != 0 {
                                            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(card)).dev) as *const device), ((b"%s: missing %s in dt node\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), hph_thre);
 };
                                        }
                                        ret = of_property_read_u32_array((((*((*(card)).dev)).of_node) as *const device_node), ((b"qcom,msm-mbhc-moist-cfg\0".as_ptr()) as *const u8), (((&raw mut (hph_moist_config))) as *mut u32), (((3 as i32)) as u64));
                                        if (ret) != 0 {
                                            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(card)).dev) as *const device), ((b"%s: no qcom,msm-mbhc-moist-cfg in DT\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8));
 };
                                            (*(mbhc)).moist_vref = (((1 as i32)) as u32);
                                            (*(mbhc)).moist_iref = (((3 as i32)) as u32);
                                            (*(mbhc)).moist_rref = (((1 as i32)) as u32);
                                        } else {
                                            (*(mbhc)).moist_vref = (*((((&raw mut (hph_moist_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                                            (*(mbhc)).moist_iref = (*((((&raw mut (hph_moist_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                                            (*(mbhc)).moist_rref = (*((((&raw mut (hph_moist_config))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
                                        }
                                        (*(mbhc)).wcd_usbss_aatc_dev_np = of_parse_phandle((((*((*(card)).dev)).of_node) as *const device_node), ((b"wcd939x-i2c-handle\0".as_ptr()) as *const u8), (0 as i32));
                                        (*(mbhc)).fsa_aatc_dev_np = of_parse_phandle((((*((*(card)).dev)).of_node) as *const device_node), ((b"fsa4480-i2c-handle\0".as_ptr()) as *const u8), (0 as i32));
                                        (*(mbhc)).in_swch_irq_handler = ((0 as i32)) != 0;
                                        (*(mbhc)).current_plug = (0 as u8);
                                        (*(mbhc)).is_btn_press = ((0 as i32)) != 0;
                                        (*(mbhc)).component = component;
                                        (*(mbhc)).intr_ids = mbhc_cdc_intr_ids;
                                        (*(mbhc)).impedance_detect = impedance_det_en;
                                        (*(mbhc)).hphl_swh = (hph_swh) != 0;
                                        (*(mbhc)).gnd_swh = (gnd_swh) != 0;
                                        (*(mbhc)).micbias_enable = ((0 as i32)) != 0;
                                        (*(mbhc)).mbhc_cb = mbhc_cb;
                                        (*(mbhc)).btn_press_intr = ((0 as i32)) != 0;
                                        (*(mbhc)).is_hs_recording = ((0 as i32)) != 0;
                                        (*(mbhc)).is_extn_cable = ((0 as i32)) != 0;
                                        (*(mbhc)).extn_cable_hph_rem = ((0 as i32)) != 0;
                                        (*(mbhc)).hph_type = (0 as u32);
                                        (*(mbhc)).wcd_mbhc_regs = wcd_mbhc_regs;
                                        (*(mbhc)).swap_thr = (((4 as i32)) as u32);
                                        (*(mbhc)).hphl_cross_conn_thr = (((100 as i32)) as u32);
                                        (*(mbhc)).hphr_cross_conn_thr = (((100 as i32)) as u32);
                                        if (((*(mbhc)).intr_ids) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const wcd_mbhc_intr))) {
                                            { {
}
_printk(((b"\x013%s: Interrupt mapping not provided\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8)) };
                                            return ((22 as i32)).wrapping_neg();
                                        }
                                        if (!(!((*(mbhc)).wcd_mbhc_regs).is_null())) {
                                            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc registers are not defined\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8));
 };
                                            return ((22 as i32)).wrapping_neg();
                                        }
                                        if (((((((((((((((!(!(mbhc_cb).is_null()))) || ((!(((*(mbhc_cb)).request_irq).is_some()))))) || ((!(((*(mbhc_cb)).irq_control).is_some()))))) || ((!(((*(mbhc_cb)).free_irq).is_some()))))) || ((!(((*(mbhc_cb)).map_btn_code_to_num).is_some()))))) || ((!(((*(mbhc_cb)).lock_sleep).is_some()))))) || ((!(((*(mbhc_cb)).mbhc_bias).is_some()))))) || ((!(((*(mbhc_cb)).set_btn_thr).is_some())))) {
                                            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: required mbhc callbacks are not defined\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8));
 };
                                            return ((22 as i32)).wrapping_neg();
                                        }
                                        if ((((*(mbhc)).headset_jack).jack) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_jack))) {
                                            ret = snd_soc_card_jack_new((*(component)).card, ((b"Headset Jack\0".as_ptr()) as *const u8), (15 as i32), (((&raw mut (*(mbhc)).headset_jack)) as *mut snd_soc_jack));
                                            if (ret) != 0 {
                                                { {
}
_printk(((b"\x013%s: Failed to create new jack\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8)) };
                                                return ret;
                                            }
                                            ret = snd_soc_card_jack_new((*(component)).card, ((b"Button Jack\0".as_ptr()) as *const u8), (32256 as i32), (((&raw mut (*(mbhc)).button_jack)) as *mut snd_soc_jack));
                                            if (ret) != 0 {
                                                { {
}
_printk(((b"\x013Failed to create new jack\n\0".as_ptr()) as *const u8)) };
                                                return ret;
                                            }
                                            ret = snd_jack_set_key(((*(mbhc)).button_jack).jack, (((16384 as i32)) as u32), (226 as i32));
                                            if (ret) != 0 {
                                                { {
}
_printk(((b"\x013%s: Failed to set code for btn-0\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8)) };
                                                return ret;
                                            }
                                            {
                                                {
                                                    {
                                                        __init_work((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_firmware_dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                                        (*((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_firmware_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_firmware_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                                        (*((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_firmware_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(wcd_mbhc_fw_read);
                                                    }
                                                }
                                                timer_init_key((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_firmware_dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                            }
                                            {
                                                {
                                                    {
                                                        __init_work((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_btn_dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                                        (*((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_btn_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_btn_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                                        (*((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_btn_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(wcd_btn_lpress_fn);
                                                    }
                                                }
                                                timer_init_key((((&raw mut (*((((&raw mut (*(mbhc)).mbhc_btn_dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                            }
                                        }
                                        init_completion((((&raw mut (*(mbhc)).btn_press_compl)) as *mut completion));
                                        ((*(mbhc)).nblock).notifier_call = Some(wcd_event_notify);
                                        if ((*((*(mbhc)).mbhc_cb)).register_notifier).is_some() {
                                            ret = (((*((*(mbhc)).mbhc_cb)).register_notifier).unwrap_unchecked())(mbhc, (((&raw mut (*(mbhc)).nblock)) as *mut notifier_block), ((1 as i32)) != 0);
                                            if (ret) != 0 {
                                                { {
}
_printk(((b"\x013%s: Failed to register notifier %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), ret) };
                                                return ret;
                                            }
                                        }
                                        {
                                            __init_waitqueue_head((((&raw mut (*(mbhc)).wait_btn_press)) as *mut wait_queue_head), ((b"&mbhc->wait_btn_press\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                                        }
                                        {
                                            __mutex_init((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex), ((b"&mbhc->codec_resource_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                                        }
                                        match (((*(mbhc)).mbhc_detection_logic) as i128) {
                                            0 => '__kf_sw_1: {
                                                wcd_mbhc_legacy_init(mbhc);
                                                break '__kf_sw_1;
                                            },
                                            1 => '__kf_sw_1: {
                                                wcd_mbhc_adc_init(mbhc);
                                                break '__kf_sw_1;
                                            },
                                            _ => '__kf_sw_1: {
                                                { {
}
_printk(((b"\x013%s: Unknown detection logic type %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*(mbhc)).mbhc_detection_logic) };
                                                break '__kf_sw_1;
                                            },
                                        }
                                        if (((((((((!(!((*(mbhc)).mbhc_fn).is_null()))) || ((!(((*((*(mbhc)).mbhc_fn)).wcd_mbhc_hs_ins_irq).is_some()))))) || ((!(((*((*(mbhc)).mbhc_fn)).wcd_mbhc_hs_rem_irq).is_some()))))) || ((!(((*((*(mbhc)).mbhc_fn)).wcd_mbhc_detect_plug_type).is_some()))))) || ((!(((*((*(mbhc)).mbhc_fn)).wcd_cancel_hs_detect_plug).is_some())))) {
                                            { {
}
_printk(((b"\x013%s: mbhc function pointer is NULL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8)) };
                                            break '__lbl_err_mbhc_sw_irq;
                                        }
                                        ret = (((*((*(mbhc)).mbhc_cb)).request_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_sw_intr, Some(wcd_mbhc_mech_plug_detect_irq), ((b"mbhc sw intr\0".as_ptr()) as *const u8), ((mbhc) as *mut core::ffi::c_void));
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013%s: Failed to request irq %d, ret = %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*((*(mbhc)).intr_ids)).mbhc_sw_intr, ret) };
                                            break '__lbl_err_mbhc_sw_irq;
                                        }
                                        ret = (((*((*(mbhc)).mbhc_cb)).request_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_btn_press_intr, Some(wcd_mbhc_btn_press_handler), ((b"Button Press detect\0".as_ptr()) as *const u8), ((mbhc) as *mut core::ffi::c_void));
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*((*(mbhc)).intr_ids)).mbhc_btn_press_intr) };
                                            break '__lbl_err_btn_press_irq;
                                        }
                                        ret = (((*((*(mbhc)).mbhc_cb)).request_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_btn_release_intr, Some(wcd_mbhc_release_handler), ((b"Button Release detect\0".as_ptr()) as *const u8), ((mbhc) as *mut core::ffi::c_void));
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*((*(mbhc)).intr_ids)).mbhc_btn_release_intr) };
                                            break '__lbl_err_btn_release_irq;
                                        }
                                        ret = (((*((*(mbhc)).mbhc_cb)).request_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_ins_intr, (*((*(mbhc)).mbhc_fn)).wcd_mbhc_hs_ins_irq, ((b"Elect Insert\0".as_ptr()) as *const u8), ((mbhc) as *mut core::ffi::c_void));
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*((*(mbhc)).intr_ids)).mbhc_hs_ins_intr) };
                                            break '__lbl_err_mbhc_hs_ins_irq;
                                        }
                                        (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_ins_intr, ((0 as i32)) != 0);
                                        clear_bit((0 as i64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *mut u64));
                                        ret = (((*((*(mbhc)).mbhc_cb)).request_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_rem_intr, (*((*(mbhc)).mbhc_fn)).wcd_mbhc_hs_rem_irq, ((b"Elect Remove\0".as_ptr()) as *const u8), ((mbhc) as *mut core::ffi::c_void));
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*((*(mbhc)).intr_ids)).mbhc_hs_rem_intr) };
                                            break '__lbl_err_mbhc_hs_rem_irq;
                                        }
                                        (((*((*(mbhc)).mbhc_cb)).irq_control).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_rem_intr, ((0 as i32)) != 0);
                                        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *mut u64));
                                        ret = (((*((*(mbhc)).mbhc_cb)).request_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).hph_left_ocp, Some(wcd_mbhc_hphl_ocp_irq), ((b"HPH_L OCP detect\0".as_ptr()) as *const u8), ((mbhc) as *mut core::ffi::c_void));
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*((*(mbhc)).intr_ids)).hph_left_ocp) };
                                            break '__lbl_err_hphl_ocp_irq;
                                        }
                                        ret = (((*((*(mbhc)).mbhc_cb)).request_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).hph_right_ocp, Some(wcd_mbhc_hphr_ocp_irq), ((b"HPH_R OCP detect\0".as_ptr()) as *const u8), ((mbhc) as *mut core::ffi::c_void));
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), (*((*(mbhc)).intr_ids)).hph_right_ocp) };
                                            break '__lbl_err_hphr_ocp_irq;
                                        }
                                        if (!(!((*(mbhc)).extdev).is_null())) {
                                            (*(mbhc)).extdev = devm_extcon_dev_allocate((*(component)).dev, (((&raw const (mbhc_ext_dev_supported_table))) as *const u32));
                                            if __kforge_is_err((((*(mbhc)).extdev) as *const core::ffi::c_void)) {
                                                break '__lbl_err_ext_dev;
                                                ret = ((__kforge_ptr_err((((*(mbhc)).extdev) as *const core::ffi::c_void))) as i32);
                                            }
                                            ret = devm_extcon_dev_register((*(component)).dev, (*(mbhc)).extdev);
                                            if (ret) != 0 {
                                                { {
}
_printk(((b"\x013%s:audio registration failed\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8)) };
                                                break '__lbl_err_ext_dev;
                                            }
                                        }
                                        (*(mbhc)).deinit_in_progress = ((0 as i32)) != 0;
                                        { {
}
_printk(((b"\x017%s: leave ret %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), ret) };
                                        return ret;
                                    } // label: err_ext_dev
                                    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).hph_right_ocp, ((mbhc) as *mut core::ffi::c_void));
                                } // label: err_hphr_ocp_irq
                                (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).hph_left_ocp, ((mbhc) as *mut core::ffi::c_void));
                            } // label: err_hphl_ocp_irq
                            (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_rem_intr, ((mbhc) as *mut core::ffi::c_void));
                        } // label: err_mbhc_hs_rem_irq
                        (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_ins_intr, ((mbhc) as *mut core::ffi::c_void));
                    } // label: err_mbhc_hs_ins_irq
                    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_btn_release_intr, ((mbhc) as *mut core::ffi::c_void));
                } // label: err_btn_release_irq
                (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_btn_press_intr, ((mbhc) as *mut core::ffi::c_void));
            } // label: err_btn_press_irq
            (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_sw_intr, ((mbhc) as *mut core::ffi::c_void));
        } // label: err_mbhc_sw_irq
        if ((*((*(mbhc)).mbhc_cb)).register_notifier).is_some() {
            (((*((*(mbhc)).mbhc_cb)).register_notifier).unwrap_unchecked())(mbhc, (((&raw mut (*(mbhc)).nblock)) as *mut notifier_block), ((0 as i32)) != 0);
        }
        mutex_destroy((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    } // label: err
    { {
}
_printk(((b"\x017%s: leave ret %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_init\0".as_ptr()) as *const u8), ret) };
    return ret;
    0 as i32
}

// source line 2454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_deinit(mut mbhc: *mut wcd_mbhc) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_sw_intr, ((mbhc) as *mut core::ffi::c_void));
    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_btn_press_intr, ((mbhc) as *mut core::ffi::c_void));
    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_btn_release_intr, ((mbhc) as *mut core::ffi::c_void));
    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_ins_intr, ((mbhc) as *mut core::ffi::c_void));
    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).mbhc_hs_rem_intr, ((mbhc) as *mut core::ffi::c_void));
    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).hph_left_ocp, ((mbhc) as *mut core::ffi::c_void));
    (((*((*(mbhc)).mbhc_cb)).free_irq).unwrap_unchecked())(component, (*((*(mbhc)).intr_ids)).hph_right_ocp, ((mbhc) as *mut core::ffi::c_void));
    if ((!((*(mbhc)).mbhc_cb).is_null()) && (((*((*(mbhc)).mbhc_cb)).register_notifier).is_some())) {
        (((*((*(mbhc)).mbhc_cb)).register_notifier).unwrap_unchecked())(mbhc, (((&raw mut (*(mbhc)).nblock)) as *mut notifier_block), ((0 as i32)) != 0);
    }
    if ((*((*(mbhc)).mbhc_fn)).wcd_cancel_hs_detect_plug).is_some() {
        {
            { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_deinit\0".as_ptr()) as *const u8)) };
            mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
            { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_deinit\0".as_ptr()) as *const u8)) };
        }
        (((*((*(mbhc)).mbhc_fn)).wcd_cancel_hs_detect_plug).unwrap_unchecked())(mbhc, (((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct));
        {
            { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_deinit\0".as_ptr()) as *const u8)) };
            mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
        }
    }
    mutex_destroy((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
}

// source line 2482
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn mbhc_init() -> i32 {
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (hphl_pa_lock))) as *mut mutex), ((b"&hphl_pa_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (hphr_pa_lock))) as *mut mutex), ((b"&hphr_pa_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 2489
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn mbhc_exit() {
    mutex_destroy((((&raw mut (hphl_pa_lock))) as *mut mutex));
    mutex_destroy((((&raw mut (hphr_pa_lock))) as *mut mutex));
}

