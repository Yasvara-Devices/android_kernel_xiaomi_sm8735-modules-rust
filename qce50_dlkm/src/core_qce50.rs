// ===========================================================================
// LAYER 1: Module Core Logic — qce50
// Source: qcom/opensource/securemsm-kernel/crypto-qti/qce50.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

extern "C" {
    #[link_name = "__kabi_wrap_qce50_dlkm_t0_dma_map_single_attrs"]
    fn dma_map_single_attrs(dev: *mut device, ptr: *mut core::ffi::c_void, size: u64, dir: u32, attrs: u64) -> u64;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut bam_register_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut qce_iomap_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut qce50_bam_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (qce50_bam_list))) as *mut list_head);
__init.prev = (((&raw mut (qce50_bam_list))) as *mut list_head);
__init } };
    pub static mut _qce50_disp_stats: i32 = 0 as i32;
    pub static mut _std_init_vector_sha1: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (((1732584193 as i32)) as u32);
__init[1] = (4023233417 as u32);
__init[2] = (2562383102 as u32);
__init[3] = (((271733878 as i32)) as u32);
__init[4] = (3285377520 as u32);
__init } };
    pub static mut _std_init_vector_sha256: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((1779033703 as i32)) as u32);
__init[1] = (3144134277 as u32);
__init[2] = (((1013904242 as i32)) as u32);
__init[3] = (2773480762 as u32);
__init[4] = (((1359893119 as i32)) as u32);
__init[5] = (2600822924 as u32);
__init[6] = (((528734635 as i32)) as u32);
__init[7] = (((1541459225 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut qce_pm_table: qce_pm_table = unsafe { { let mut __init: qce_pm_table = core::mem::zeroed();
__init.suspend = Some(_qce_suspend);
__init.resume = Some(_qce_resume);
__init } };
}
use __globals::bam_register_lock;
use __globals::qce_iomap_mutex;
use __globals::qce50_bam_list;
use __globals::_qce50_disp_stats;
use __globals::_std_init_vector_sha1;
use __globals::_std_init_vector_sha256;
pub use __globals::qce_pm_table;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_get_crypto_status: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_get_crypto_status ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_set_irqs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_set_irqs ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_manage_timeout: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_manage_timeout ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_get_driver_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_get_driver_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_clear_driver_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_clear_driver_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_pm_table: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_pm_table ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_aead_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_aead_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_ablk_cipher_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_ablk_cipher_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_process_sha_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_process_sha_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_f8_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_f8_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_f8_multi_pkt_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_f8_multi_pkt_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_f9_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_f9_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_enable_clk: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_enable_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_disable_clk: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_disable_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_open: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_open ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_close: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_close ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_hw_support: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_hw_support ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qce_dump_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qce_dump_req ; .previous");

// source line 208
unsafe extern "C" fn is_offload_op(mut op: i32) -> bool {
    return ((((((((((op) == ((1 as i32)))) || (((op) == ((2 as i32)))))) || (((op) == ((5 as i32)))))) || (((op) == ((3 as i32)))))) || (((op) == ((4 as i32)))));
}

// source line 215
unsafe extern "C" fn qce_get_config_be(mut pce_dev: *mut qce_device, mut pipe_pair: u32) -> u32 {
    let mut beats: u32 = ((((((((*(pce_dev)).ce_bam_info).ce_burst_size) >> (((3 as i32)) as u32))).wrapping_sub((1 as i32)))) as u32);
    return ((((((((((((((beats) << (((17 as i32)) as u32))) as u64)) | ((8 as u64)))) | ((4 as u64)))) | ((2 as u64)))) | (((((pipe_pair) << (((5 as i32)) as u32))) as u64)))) as u32);
}

// source line 226
unsafe extern "C" fn dump_status_regs(mut status: *mut u32) {
    { {
}
_printk(((b"\x016QCE50: %s: %s: CRYPTO_STATUS_REG = 0x%x\n\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), (*(status).wrapping_offset(((0 as i32)) as isize))) };
    { {
}
_printk(((b"\x016QCE50: %s: %s: CRYPTO_STATUS2_REG = 0x%x\n\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), (*(status).wrapping_offset(((1 as i32)) as isize))) };
    { {
}
_printk(((b"\x016QCE50: %s: %s: CRYPTO_STATUS3_REG = 0x%x\n\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), (*(status).wrapping_offset(((2 as i32)) as isize))) };
    { {
}
_printk(((b"\x016QCE50: %s: %s: CRYPTO_STATUS4_REG = 0x%x\n\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), (*(status).wrapping_offset(((3 as i32)) as isize))) };
    { {
}
_printk(((b"\x016QCE50: %s: %s: CRYPTO_STATUS5_REG = 0x%x\n\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), (*(status).wrapping_offset(((4 as i32)) as isize))) };
    { {
}
_printk(((b"\x016QCE50: %s: %s: CRYPTO_STATUS6_REG = 0x%x\n\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), ((b"dump_status_regs\0".as_ptr()) as *const u8), (*(status).wrapping_offset(((5 as i32)) as isize))) };
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_get_crypto_status(mut handle: *mut core::ffi::c_void, mut error: *mut qce_error) {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    let mut status: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106752 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106756 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106780 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106788 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106792 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106812 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((((33554438 as i32)) as u32)))) && ((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((((33554436 as i32)) as u32))))) {
        if ((((*(pce_dev)).ce_bam_info).minor_version) >= ((((8 as i32)) as u32))) {
            if ((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((16 as i32)) as u32)))) != 0 {
                (*(error)).timer_error = ((1 as i32)) != 0;
                { {
}
_printk(((b"\x013QCE50: %s: %s: timer expired, index = 0x%x\n\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), (((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((16 as i32)) as u32))) };
            } else {
                if ((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((4096 as i32)) as u32)))) != 0 {
                    (*(error)).key_paused = ((1 as i32)) != 0;
                    { {
}
_printk(((b"\x013QCE50: %s: %s: key paused, index = 0x%x\n\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), (((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((16 as i32)) as u32))) };
                } else {
                    { {
}
_printk(((b"\x013QCE50: %s: %s: generic error, refer all status\n\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8)) };
                    (*(error)).generic_error = ((1 as i32)) != 0;
                }
            }
        } else {
            if ((((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((65280 as i32)) as u32)))) != 0) || (((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & ((((768 as i32)) as u32)))) != 0)) {
                (*(error)).timer_error = ((1 as i32)) != 0;
                { {
}
_printk(((b"\x013QCE50: %s: %s: timer expired, refer status 3 and 6\n\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8)) };
            } else {
                if ((((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((4278190080 as u32)))) != 0) || (((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) & ((((50331648 as i32)) as u32)))) != 0)) {
                    (*(error)).key_paused = ((1 as i32)) != 0;
                    { {
}
_printk(((b"\x013QCE50: %s: %s: key paused, reder status 3 and 6\n\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8)) };
                } else {
                    { {
}
_printk(((b"\x013QCE50: %s: %s: generic error, refer all status\n\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8)) };
                    (*(error)).generic_error = ((1 as i32)) != 0;
                }
            }
        }
        dump_status_regs((((&raw mut (status))) as *mut u32));
        return;
    }
    (*(error)).no_error = ((1 as i32)) != 0;
    { {
}
_printk(((b"\x016QCE50: %s: %s: No crypto error, status1 = 0x%x\n\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), ((b"qce_get_crypto_status\0".as_ptr()) as *const u8), (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
    return;
}

// source line 297
unsafe extern "C" fn qce_crypto_config(mut pce_dev: *mut qce_device, mut offload_op: u32) -> i32 {
    let mut config_be: u32 = (0 as u32);
    config_be = qce_get_config_be(pce_dev, (*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((offload_op) as isize)));
    ((*(pce_dev)).reg).crypto_cfg_be = config_be;
    ((*(pce_dev)).reg).crypto_cfg_le = ((config_be) | ((((512 as i32)) as u32)));
    return (0 as i32);
}

// source line 311
unsafe extern "C" fn qce_enable_clock_gating(mut pce_dev: *mut qce_device) {
    if (*(pce_dev)).no_clock_gating {
        { {
}
_printk(((b"\x016QCE50: %s: Clock gating is either not supported or disabled.\n\0".as_ptr()) as *const u8), ((b"qce_enable_clock_gating\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((((((*(pce_dev)).ce_bam_info).major_version) == ((((5 as i32)) as u32)))) && (((((*(pce_dev)).ce_bam_info).minor_version) >= ((((9 as i32)) as u32))))) {
        writel((((1 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107528 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    return;
}

// source line 329
unsafe extern "C" fn qce_set_iv_ctr_mask(mut pce_dev: *mut qce_device, mut creq: *mut qce_req) {
    if (((*(creq)).iv_ctr_size) == ((((64 as i32)) as u32))) {
        ((*(pce_dev)).reg).encr_cntr_mask_0 = (0 as u32);
        ((*(pce_dev)).reg).encr_cntr_mask_1 = (0 as u32);
        ((*(pce_dev)).reg).encr_cntr_mask_2 = (4294967295 as u32);
        ((*(pce_dev)).reg).encr_cntr_mask_3 = (4294967295 as u32);
    } else {
        ((*(pce_dev)).reg).encr_cntr_mask_0 = (4294967295 as u32);
        ((*(pce_dev)).reg).encr_cntr_mask_1 = (4294967295 as u32);
        ((*(pce_dev)).reg).encr_cntr_mask_2 = (4294967295 as u32);
        ((*(pce_dev)).reg).encr_cntr_mask_3 = (4294967295 as u32);
    }
    return;
}

// source line 347
unsafe extern "C" fn _byte_stream_to_net_words(mut iv: *mut u32, mut b: *mut u8, mut len: u32) {
    let mut n: u32 = (({ let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
            if !(((n) > ((0 as u32)))) { break '__kf_loop_1; }
            (*(iv)) = (((((((((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))) | ((((((((((*((b).wrapping_offset(((1 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)))) | ((((((((((*((b).wrapping_offset(((2 as i32)) as isize)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32)))) | ((((((((*((b).wrapping_offset(((3 as i32)) as isize)))) as i32)) & ((255 as i32)))) as u32)));
            { let __old = b; let __nv = __old.wrapping_offset(((4u64)) as isize); b = __nv; __nv };
            { let __old = iv; let __nv = (__old).wrapping_offset(1); iv = __nv; __old };
        }
    }
    n = (({ let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    if ((n) == ((((3 as i32)) as u32))) {
        (*(iv)) = (((((((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))) | ((((((((((*((b).wrapping_offset(((1 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)))) | ((((((((((*((b).wrapping_offset(((2 as i32)) as isize)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32)));
    } else {
        if ((n) == ((((2 as i32)) as u32))) {
            (*(iv)) = (((((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))) | ((((((((((*((b).wrapping_offset(((1 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)));
        } else {
            if ((n) == ((((1 as i32)) as u32))) {
                (*(iv)) = (((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)));
            }
        }
    }
}

// source line 375
unsafe extern "C" fn _byte_stream_swap_to_net_words(mut iv: *mut u32, mut b: *mut u8, mut len: u32) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut swap_iv: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    memset((((((&raw mut (swap_iv))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((16 as i32)) as u64));
    {
        { { let __v: u32 = (((((16 as i32)) as u32)).wrapping_sub(len)); i = __v; __v }; { let __v: u32 = ((len).wrapping_sub((((1 as i32)) as u32))); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old } }; }
            if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (swap_iv))) as *mut u8)).wrapping_offset((i) as isize)) = (*(b).wrapping_offset((j) as isize));
        }
    }
    _byte_stream_to_net_words(iv, (((&raw mut (swap_iv))) as *mut u8), (((16 as i32)) as u32));
}

// source line 387
unsafe extern "C" fn count_sg(mut sg: *mut scatterlist, mut nbytes: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((nbytes) > ((0 as i32)))) { break '__kf_loop_1; }
            { let __old = nbytes; let __nv = __old.wrapping_sub((((*(sg)).length) as i32)); nbytes = __nv; __nv };
        }
    }
    return i;
}

// source line 396
unsafe extern "C" fn qce_dma_map_sg(mut dev: *mut device, mut sg: *mut scatterlist, mut nents: i32, mut direction: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (nents))) { break '__kf_loop_1; }
            if (!(!(sg).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            dma_map_sg_attrs(dev, sg, (1 as i32), direction, (0 as u64));
            sg = sg_next(sg);
        }
    }
    return nents;
}

// source line 412
unsafe extern "C" fn qce_dma_unmap_sg(mut dev: *mut device, mut sg: *mut scatterlist, mut nents: i32, mut direction: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (nents))) { break '__kf_loop_1; }
            if (!(!(sg).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            dma_unmap_sg_attrs(dev, sg, (1 as i32), direction, (0 as u64));
            sg = sg_next(sg);
        }
    }
    return nents;
}

// source line 428
unsafe extern "C" fn _probe_ce_engine(mut pce_dev: *mut qce_device) -> i32 {
    let mut rev: u32 = 0 as u32;
    let mut maj_rev: u32 = 0 as u32;
    let mut min_rev: u32 = 0 as u32;
    let mut step_rev: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    rev = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106496 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    maj_rev = ((((rev) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
    min_rev = ((((rev) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32));
    step_rev = ((rev) & ((((65535 as i32)) as u32)));
    if ((maj_rev) != ((((5 as i32)) as u32))) {
        { {
}
_printk(((b"\x013QCE50: %s: Unsupported QTI crypto device at 0x%x, rev %d.%d.%d\n\0".as_ptr()) as *const u8), ((b"_probe_ce_engine\0".as_ptr()) as *const u8), (*(pce_dev)).phy_iobase, maj_rev, min_rev, step_rev) };
        return ((5 as i32)).wrapping_neg();
    }
    (*(pce_dev)).no_get_around = ((if ((min_rev) >= ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    if ((min_rev) > ((((3 as i32)) as u32))) {
        (*(pce_dev)).no_ccm_mac_status_get_around = ((1 as i32)) != 0;
    } else {
        if ((((min_rev) == ((((3 as i32)) as u32)))) && (((step_rev) >= ((((1 as i32)) as u32))))) {
            (*(pce_dev)).no_ccm_mac_status_get_around = ((1 as i32)) != 0;
        } else {
            (*(pce_dev)).no_ccm_mac_status_get_around = ((0 as i32)) != 0;
        }
    }
    ((*(pce_dev)).ce_bam_info).minor_version = min_rev;
    ((*(pce_dev)).ce_bam_info).major_version = maj_rev;
    (*(pce_dev)).engines_avail = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106760 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { {
}
_dev_info((((*(pce_dev)).pdev) as *const device), ((b"QTI Crypto %d.%d.%d device found @0x%x\n\0".as_ptr()) as *const u8), maj_rev, min_rev, step_rev, (*(pce_dev)).phy_iobase);
 };
    ((*(pce_dev)).ce_bam_info).ce_burst_size = (64 as i32);
    {  };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            {  };
        }
    }
    return (0 as i32);
}

// source line 493
unsafe extern "C" fn _ce_get_hash_cmdlistinfo(mut pce_dev: *mut qce_device, mut req_info: i32, mut sreq: *mut qce_sha_req) -> *mut qce_cmdlist_info {
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    pce_sps_data = (((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).ce_sps)) as *mut ce_sps_data);
    cmdlistptr = (((&raw mut (*(pce_sps_data)).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    match (((*(sreq)).alg) as i128) {
        0 => '__kf_sw_1: {
            return (((&raw mut (*(cmdlistptr)).auth_sha1)) as *mut qce_cmdlist_info);
        },
        1 => '__kf_sw_1: {
            return (((&raw mut (*(cmdlistptr)).auth_sha256)) as *mut qce_cmdlist_info);
        },
        2 => '__kf_sw_1: {
            return (((&raw mut (*(cmdlistptr)).auth_sha1_hmac)) as *mut qce_cmdlist_info);
        },
        3 => '__kf_sw_1: {
            return (((&raw mut (*(cmdlistptr)).auth_sha256_hmac)) as *mut qce_cmdlist_info);
        },
        4 => '__kf_sw_1: {
            if (((*(sreq)).authklen) == ((((16 as i32)) as u32))) {
                return (((&raw mut (*(cmdlistptr)).auth_aes_128_cmac)) as *mut qce_cmdlist_info);
            }
            return (((&raw mut (*(cmdlistptr)).auth_aes_256_cmac)) as *mut qce_cmdlist_info);
        },
        _ => '__kf_sw_1: {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
        },
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
}

// source line 521
unsafe extern "C" fn _ce_setup_hash(mut pce_dev: *mut qce_device, mut sreq: *mut qce_sha_req, mut cmdlistinfo: *mut qce_cmdlist_info) -> i32 {
    let mut auth32: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut diglen: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut mackey32: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut sha1: bool = false;
    let mut pce: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut use_hw_key: bool = false;
    let mut use_pipe_key: bool = false;
    let mut authk_size_in_word: u32 = 0 as u32;
    let mut auth_cfg: u32 = 0 as u32;
    '__lbl_go_proc: {
        mackey32 = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (0 as u32);
__init[9] = (0 as u32);
__init[10] = (0 as u32);
__init[11] = (0 as u32);
__init[12] = (0 as u32);
__init[13] = (0 as u32);
__init[14] = (0 as u32);
__init[15] = (0 as u32);
__init };
        sha1 = ((0 as i32)) != 0;
        pce = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
        use_hw_key = ((0 as i32)) != 0;
        use_pipe_key = ((0 as i32)) != 0;
        authk_size_in_word = (({ let __a: u64 = (((*(sreq)).authklen) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if (qce_crypto_config(pce_dev, (0 as u32))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        pce = (*(cmdlistinfo)).crypto_cfg;
        (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_be;
        pce = (*(cmdlistinfo)).crypto_cfg_le;
        (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_le;
        if (((((((*(sreq)).alg) == ((((2 as i32)) as u32)))) || ((((*(sreq)).alg) == ((((3 as i32)) as u32)))))) || ((((*(sreq)).alg) == ((((4 as i32)) as u32))))) {
            if (((((*(sreq)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                use_hw_key = ((1 as i32)) != 0;
            } else {
                if (((((*(sreq)).flags) & ((((2 as i32)) as u32)))) == ((((2 as i32)) as u32))) {
                    use_pipe_key = ((1 as i32)) != 0;
                }
            }
            pce = (*(cmdlistinfo)).go_proc;
            if use_hw_key {
                sps_command_element::__bf_set_addr(((pce) as *mut sps_command_element), (((((110592 as i32)) as u32)).wrapping_add((*(pce_dev)).phy_iobase)));
            } else {
                sps_command_element::__bf_set_addr(((pce) as *mut sps_command_element), (((((106784 as i32)) as u32)).wrapping_add((*(pce_dev)).phy_iobase)));
                pce = (*(cmdlistinfo)).auth_key;
                if (!(use_pipe_key)) {
                    _byte_stream_to_net_words((((&raw mut (mackey32))) as *mut u32), (*(sreq)).authkey, (*(sreq)).authklen);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                            if !(((((i) as u32)) < (authk_size_in_word))) { break '__kf_loop_1; }
                            (*(pce)).data = (*((((&raw mut (mackey32))) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                }
            }
        }
        if (((*(sreq)).alg) == ((((4 as i32)) as u32))) {
            break '__lbl_go_proc;
        }
        if (((!((*(sreq)).last_blk))) && (({ let __a: u32 = (*(sreq)).size; let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            return ((5 as i32)).wrapping_neg();
        }
        match (((*(sreq)).alg) as i128) {
            0 | 2 => '__kf_sw_2: {
                diglen = (((20 as i32)) as u32);
                sha1 = ((1 as i32)) != 0;
                break '__kf_sw_2;
            },
            1 | 3 => '__kf_sw_2: {
                diglen = (((32 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        if (*(sreq)).first_blk {
            if sha1 {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((5 as i32)))) { break '__kf_loop_3; }
                        (*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (_std_init_vector_sha1))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            } else {
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((8 as i32)))) { break '__kf_loop_4; }
                        (*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (_std_init_vector_sha256))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            }
        } else {
            _byte_stream_to_net_words((((&raw mut (auth32))) as *mut u32), (*(sreq)).digest, diglen);
        }
        pce = (*(cmdlistinfo)).auth_iv;
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_5; }
                (*(pce)).data = (*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        if (((((*(sreq)).alg) == ((((1 as i32)) as u32)))) || ((((*(sreq)).alg) == ((((3 as i32)) as u32))))) {
            {
                i = (5 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                    if !(((i) < ((8 as i32)))) { break '__kf_loop_6; }
                    (*(pce)).data = (*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize));
                }
            }
        }
        pce = (*(cmdlistinfo)).auth_bytecount;
        {
            i = (0 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_7; }
                (*(pce)).data = (*((((&raw mut (*(sreq)).auth_data)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        pce = (*(cmdlistinfo)).auth_seg_cfg;
        auth_cfg = (((*(pce)).data) & ((((!((983040 as i32)))) as u32)));
        if (*(sreq)).last_blk {
            { let __old = auth_cfg; let __nv = (__old | ((((65536 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
        if (*(sreq)).first_blk {
            { let __old = auth_cfg; let __nv = (__old | ((((131072 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
        if use_hw_key {
            { let __old = auth_cfg; let __nv = (__old | ((((262144 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
        if use_pipe_key {
            { let __old = auth_cfg; let __nv = (__old | ((((524288 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
        (*(pce)).data = auth_cfg;
    } // label: go_proc
    pce = (*(cmdlistinfo)).auth_seg_size;
    (*(pce)).data = (*(sreq)).size;
    pce = (*(cmdlistinfo)).encr_seg_cfg;
    (*(pce)).data = (0 as u32);
    pce = (*(cmdlistinfo)).auth_seg_start;
    (*(pce)).data = (0 as u32);
    pce = (*(cmdlistinfo)).seg_size;
    if ((*(sreq)).size) != 0 {
        (*(pce)).data = (*(sreq)).size;
    } else {
        (*(pce)).data = ((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32);
    }
    return (0 as i32);
    0 as i32
}

// source line 664
unsafe extern "C" fn _ce_get_aead_cmdlistinfo(mut pce_dev: *mut qce_device, mut req_info: i32, mut creq: *mut qce_req) -> *mut qce_cmdlist_info {
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    pce_sps_data = (((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).ce_sps)) as *mut ce_sps_data);
    cmdlistptr = (((&raw mut (*(pce_sps_data)).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    match (((*(creq)).alg) as i128) {
        0 => '__kf_sw_1: {
            match (((*(creq)).mode) as i128) {
                0 => '__kf_sw_2: {
                    if (((*(creq)).auth_alg) == ((((2 as i32)) as u32))) {
                        return (((&raw mut (*(cmdlistptr)).aead_hmac_sha1_cbc_des)) as *mut qce_cmdlist_info);
                    } else {
                        if (((*(creq)).auth_alg) == ((((3 as i32)) as u32))) {
                            return (((&raw mut (*(cmdlistptr)).aead_hmac_sha256_cbc_des)) as *mut qce_cmdlist_info);
                        } else {
                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                        }
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                },
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            match (((*(creq)).mode) as i128) {
                0 => '__kf_sw_3: {
                    if (((*(creq)).auth_alg) == ((((2 as i32)) as u32))) {
                        return (((&raw mut (*(cmdlistptr)).aead_hmac_sha1_cbc_3des)) as *mut qce_cmdlist_info);
                    } else {
                        if (((*(creq)).auth_alg) == ((((3 as i32)) as u32))) {
                            return (((&raw mut (*(cmdlistptr)).aead_hmac_sha256_cbc_3des)) as *mut qce_cmdlist_info);
                        } else {
                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                        }
                    }
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                },
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            match (((*(creq)).mode) as i128) {
                0 => '__kf_sw_4: {
                    if (((*(creq)).encklen) == ((((16 as i32)) as u32))) {
                        if (((*(creq)).auth_alg) == ((((2 as i32)) as u32))) {
                            return (((&raw mut (*(cmdlistptr)).aead_hmac_sha1_cbc_aes_128)) as *mut qce_cmdlist_info);
                        } else {
                            if (((*(creq)).auth_alg) == ((((3 as i32)) as u32))) {
                                return (((&raw mut (*(cmdlistptr)).aead_hmac_sha256_cbc_aes_128)) as *mut qce_cmdlist_info);
                            } else {
                                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                            }
                        }
                    } else {
                        if (((*(creq)).encklen) == ((((32 as i32)) as u32))) {
                            if (((*(creq)).auth_alg) == ((((2 as i32)) as u32))) {
                                return (((&raw mut (*(cmdlistptr)).aead_hmac_sha1_cbc_aes_256)) as *mut qce_cmdlist_info);
                            } else {
                                if (((*(creq)).auth_alg) == ((((3 as i32)) as u32))) {
                                    return (((&raw mut (*(cmdlistptr)).aead_hmac_sha256_cbc_aes_256)) as *mut qce_cmdlist_info);
                                } else {
                                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                                }
                            }
                        } else {
                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                        }
                    }
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
        },
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
}

// source line 736
unsafe extern "C" fn _ce_setup_aead(mut pce_dev: *mut qce_device, mut q_req: *mut qce_req, mut totallen_in: u32, mut coffset: u32, mut cmdlistinfo: *mut qce_cmdlist_info) -> i32 {
    let mut authk_size_in_word: i32 = (((16 as u64)) as i32);
    let mut i: i32 = 0 as i32;
    let mut mackey32: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut pce: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut a_cfg: u32 = 0 as u32;
    let mut enckey32: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut enciv32: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut enck_size_in_word: u32 = (0 as u32);
    let mut enciv_in_word: u32 = 0 as u32;
    let mut key_size: u32 = 0 as u32;
    let mut encr_cfg: u32 = (0 as u32);
    let mut ivsize: u32 = (*(q_req)).ivsize;
    key_size = (*(q_req)).encklen;
    enck_size_in_word = (({ let __a: u64 = ((key_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if (qce_crypto_config(pce_dev, (*(q_req)).offload_op)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    pce = (*(cmdlistinfo)).crypto_cfg;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_be;
    pce = (*(cmdlistinfo)).crypto_cfg_le;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_le;
    match (((*(q_req)).alg) as i128) {
        0 => '__kf_sw_1: {
            enciv_in_word = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            enciv_in_word = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((key_size) != ((((16 as i32)) as u32)))) && (((key_size) != ((((32 as i32)) as u32))))) {
                return ((22 as i32)).wrapping_neg();
            }
            enciv_in_word = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((*(q_req)).mode) != ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(q_req)).iv, ivsize);
    pce = (*(cmdlistinfo)).encr_cntr_iv;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
            if !(((((i) as u32)) < (enciv_in_word))) { break '__kf_loop_2; }
            (*(pce)).data = (*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    _byte_stream_to_net_words((((&raw mut (enckey32))) as *mut u32), (*(q_req)).enckey, key_size);
    pce = (*(cmdlistinfo)).encr_key;
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
            if !(((((i) as u32)) < (enck_size_in_word))) { break '__kf_loop_3; }
            (*(pce)).data = (*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    pce = (*(cmdlistinfo)).encr_seg_cfg;
    encr_cfg = (*(pce)).data;
    if (((*(q_req)).dir) == ((0 as u32))) {
        { let __old = encr_cfg; let __nv = (__old | ((((1024 as i32)) as u32))); encr_cfg = __nv; __nv };
    } else {
        { let __old = encr_cfg; let __nv = (__old & ((((!((1024 as i32)))) as u32))); encr_cfg = __nv; __nv };
    }
    (*(pce)).data = encr_cfg;
    _byte_stream_to_net_words((((&raw mut (mackey32))) as *mut u32), (*(q_req)).authkey, (*(q_req)).authklen);
    pce = (*(cmdlistinfo)).auth_key;
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
            if !(((i) < (authk_size_in_word))) { break '__kf_loop_4; }
            (*(pce)).data = (*((((&raw mut (mackey32))) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    pce = (*(cmdlistinfo)).auth_iv;
    if (((*(q_req)).auth_alg) == ((((2 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_5; }
                (*(pce)).data = (*((((&raw mut (_std_init_vector_sha1))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_6; }
                (*(pce)).data = (*((((&raw mut (_std_init_vector_sha256))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
    pce = (*(cmdlistinfo)).auth_bytecount;
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_7; }
            (*(pce)).data = (0 as u32);
        }
    }
    pce = (*(cmdlistinfo)).auth_seg_cfg;
    a_cfg = (*(pce)).data;
    { let __old = a_cfg; let __nv = (__old & ((((!((49152 as i32)))) as u32))); a_cfg = __nv; __nv };
    if (((*(q_req)).dir) == ((0 as u32))) {
        { let __old = a_cfg; let __nv = (__old | ((((16384 as i32)) as u32))); a_cfg = __nv; __nv };
    } else {
        { let __old = a_cfg; let __nv = (__old | ((0 as u32))); a_cfg = __nv; __nv };
    }
    (*(pce)).data = a_cfg;
    pce = (*(cmdlistinfo)).auth_seg_size;
    (*(pce)).data = totallen_in;
    pce = (*(cmdlistinfo)).auth_seg_start;
    (*(pce)).data = (0 as u32);
    pce = (*(cmdlistinfo)).seg_size;
    (*(pce)).data = totallen_in;
    pce = (*(cmdlistinfo)).encr_seg_size;
    (*(pce)).data = (*(q_req)).cryptlen;
    pce = (*(cmdlistinfo)).encr_seg_start;
    (*(pce)).data = ((coffset) & ((((65535 as i32)) as u32)));
    return (0 as i32);
}

// source line 862
unsafe extern "C" fn _ce_get_cipher_cmdlistinfo(mut pce_dev: *mut qce_device, mut req_info: i32, mut creq: *mut qce_req) -> *mut qce_cmdlist_info {
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    cmdlistptr = (((&raw mut (*(pce_sps_data)).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    if (((*(creq)).alg) != ((((2 as i32)) as u32))) {
        match (((*(creq)).alg) as i128) {
            0 => '__kf_sw_1: {
                if (((*(creq)).mode) == ((((1 as i32)) as u32))) {
                    return (((&raw mut (*(cmdlistptr)).cipher_des_ecb)) as *mut qce_cmdlist_info);
                }
                return (((&raw mut (*(cmdlistptr)).cipher_des_cbc)) as *mut qce_cmdlist_info);
            },
            1 => '__kf_sw_1: {
                if (((*(creq)).mode) == ((((1 as i32)) as u32))) {
                    return (((&raw mut (*(cmdlistptr)).cipher_3des_ecb)) as *mut qce_cmdlist_info);
                }
                return (((&raw mut (*(cmdlistptr)).cipher_3des_cbc)) as *mut qce_cmdlist_info);
            },
            _ => '__kf_sw_1: {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
            },
        }
    } else {
        match (((*(creq)).mode) as i128) {
            1 => '__kf_sw_2: {
                if (((*(creq)).encklen) == ((((16 as i32)) as u32))) {
                    return (((&raw mut (*(cmdlistptr)).cipher_aes_128_ecb)) as *mut qce_cmdlist_info);
                }
                return (((&raw mut (*(cmdlistptr)).cipher_aes_256_ecb)) as *mut qce_cmdlist_info);
            },
            0 | 2 => '__kf_sw_2: {
                if (((*(creq)).encklen) == ((((16 as i32)) as u32))) {
                    return (((&raw mut (*(cmdlistptr)).cipher_aes_128_cbc_ctr)) as *mut qce_cmdlist_info);
                }
                return (((&raw mut (*(cmdlistptr)).cipher_aes_256_cbc_ctr)) as *mut qce_cmdlist_info);
            },
            3 => '__kf_sw_2: {
                if (({ let __a: u32 = (*(creq)).encklen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) == ((((16 as i32)) as u32))) {
                    return (((&raw mut (*(cmdlistptr)).cipher_aes_128_xts)) as *mut qce_cmdlist_info);
                }
                return (((&raw mut (*(cmdlistptr)).cipher_aes_256_xts)) as *mut qce_cmdlist_info);
            },
            4 => '__kf_sw_2: {
                if (((*(creq)).encklen) == ((((16 as i32)) as u32))) {
                    return (((&raw mut (*(cmdlistptr)).aead_aes_128_ccm)) as *mut qce_cmdlist_info);
                }
                return (((&raw mut (*(cmdlistptr)).aead_aes_256_ccm)) as *mut qce_cmdlist_info);
            },
            _ => '__kf_sw_2: {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
            },
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
}

// source line 912
unsafe extern "C" fn _ce_setup_cipher(mut pce_dev: *mut qce_device, mut creq: *mut qce_req, mut totallen_in: u32, mut coffset: u32, mut cmdlistinfo: *mut qce_cmdlist_info) -> i32 {
    let mut enckey32: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (0 as u32);
__init[9] = (0 as u32);
__init[10] = (0 as u32);
__init[11] = (0 as u32);
__init[12] = (0 as u32);
__init[13] = (0 as u32);
__init[14] = (0 as u32);
__init[15] = (0 as u32);
__init };
    let mut enciv32: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init };
    let mut enck_size_in_word: u32 = (0 as u32);
    let mut key_size: u32 = 0 as u32;
    let mut use_hw_key: bool = ((0 as i32)) != 0;
    let mut use_pipe_key: bool = ((0 as i32)) != 0;
    let mut encr_cfg: u32 = (0 as u32);
    let mut ivsize: u32 = (*(creq)).ivsize;
    let mut i: i32 = 0 as i32;
    let mut pce: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut is_des_cipher: bool = ((0 as i32)) != 0;
    if (((*(creq)).mode) == ((((3 as i32)) as u32))) {
        key_size = { let __a: u32 = (*(creq)).encklen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        key_size = (*(creq)).encklen;
    }
    if (qce_crypto_config(pce_dev, (*(creq)).offload_op)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    pce = (*(cmdlistinfo)).crypto_cfg;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_be;
    pce = (*(cmdlistinfo)).crypto_cfg_le;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_le;
    pce = (*(cmdlistinfo)).go_proc;
    if (((((*(creq)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
        use_hw_key = ((1 as i32)) != 0;
    } else {
        if (((((*(creq)).flags) & ((((2 as i32)) as u32)))) == ((((2 as i32)) as u32))) {
            use_pipe_key = ((1 as i32)) != 0;
        }
    }
    if use_hw_key {
        sps_command_element::__bf_set_addr(((pce) as *mut sps_command_element), (((((110592 as i32)) as u32)).wrapping_add((*(pce_dev)).phy_iobase)));
    } else {
        sps_command_element::__bf_set_addr(((pce) as *mut sps_command_element), (((((106784 as i32)) as u32)).wrapping_add((*(pce_dev)).phy_iobase)));
    }
    if (((!(use_pipe_key))) && ((!(use_hw_key)))) {
        _byte_stream_to_net_words((((&raw mut (enckey32))) as *mut u32), (*(creq)).enckey, key_size);
        enck_size_in_word = (({ let __a: u64 = ((key_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    if (((((*(creq)).op) == ((((2 as i32)) as u32)))) && ((((*(creq)).mode) == ((((4 as i32)) as u32))))) {
        let mut authklen32: u32 = (({ let __a: u64 = (((*(creq)).encklen) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        let mut noncelen32: u32 = (((4 as u64)) as u32);
        let mut nonce32: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init };
        let mut auth_cfg: u32 = (0 as u32);
        _byte_stream_to_net_words((((&raw mut (nonce32))) as *mut u32), (((&raw mut (*(creq)).nonce)) as *mut u8), (((16 as i32)) as u32));
        pce = (*(cmdlistinfo)).auth_nonce_info;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                if !(((((i) as u32)) < (noncelen32))) { break '__kf_loop_1; }
                (*(pce)).data = (*((((&raw mut (nonce32))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        if (((*(creq)).authklen) == ((((16 as i32)) as u32))) {
            auth_cfg = ((*(pce_dev)).reg).auth_cfg_aes_ccm_128;
        } else {
            if (((*(creq)).authklen) == ((((32 as i32)) as u32))) {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_aes_ccm_256;
            }
        }
        if (((*(creq)).dir) == ((0 as u32))) {
            { let __old = auth_cfg; let __nv = (__old | ((0 as u32))); auth_cfg = __nv; __nv };
        } else {
            { let __old = auth_cfg; let __nv = (__old | ((((16384 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
        { let __old = auth_cfg; let __nv = (__old | ((((((*(creq)).authsize).wrapping_sub((((1 as i32)) as u32)))) << (((9 as i32)) as u32)))); auth_cfg = __nv; __nv };
        if use_hw_key {
            { let __old = auth_cfg; let __nv = (__old | ((((262144 as i32)) as u32))); auth_cfg = __nv; __nv };
        } else {
            { let __old = auth_cfg; let __nv = (__old & ((((!((262144 as i32)))) as u32))); auth_cfg = __nv; __nv };
            pce = (*(cmdlistinfo)).auth_key;
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                    if !(((((i) as u32)) < (authklen32))) { break '__kf_loop_2; }
                    (*(pce)).data = (*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset((i) as isize));
                }
            }
        }
        pce = (*(cmdlistinfo)).auth_seg_cfg;
        (*(pce)).data = auth_cfg;
        pce = (*(cmdlistinfo)).auth_seg_size;
        if (((*(creq)).dir) == ((0 as u32))) {
            (*(pce)).data = totallen_in;
        } else {
            (*(pce)).data = ((totallen_in).wrapping_sub((*(creq)).authsize));
        }
        pce = (*(cmdlistinfo)).auth_seg_start;
        (*(pce)).data = (0 as u32);
    } else {
        if (((*(creq)).op) != ((((2 as i32)) as u32))) {
            pce = (*(cmdlistinfo)).auth_seg_cfg;
            (*(pce)).data = (0 as u32);
        }
    }
    match (((*(creq)).mode) as i128) {
        1 => '__kf_sw_3: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ecb_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ecb_256;
            }
            break '__kf_sw_3;
        },
        0 => '__kf_sw_3: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_cbc_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_cbc_256;
            }
            break '__kf_sw_3;
        },
        3 => '__kf_sw_3: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_xts_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_xts_256;
            }
            break '__kf_sw_3;
        },
        4 => '__kf_sw_3: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ccm_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ccm_256;
            }
            { let __old = encr_cfg; let __nv = (__old | ((((8448 as i32)) as u32))); encr_cfg = __nv; __nv };
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ctr_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ctr_256;
            }
            break '__kf_sw_3;
        },
    }
    match (((*(creq)).alg) as i128) {
        0 => '__kf_sw_4: {
            if (((*(creq)).mode) != ((((1 as i32)) as u32))) {
                if ((ivsize) > ((((16 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QCE50: %s: %s: error: Invalid length parameter\n\0".as_ptr()) as *const u8), ((b"_ce_setup_cipher\0".as_ptr()) as *const u8), ((b"_ce_setup_cipher\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                pce = (*(cmdlistinfo)).encr_cntr_iv;
                (*(pce)).data = (*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old };
                (*(pce)).data = (*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            }
            if (!(use_hw_key)) {
                pce = (*(cmdlistinfo)).encr_key;
                (*(pce)).data = (*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old };
                (*(pce)).data = (*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            }
            is_des_cipher = ((1 as i32)) != 0;
            break '__kf_sw_4;
        },
        1 => '__kf_sw_4: {
            if (((*(creq)).mode) != ((((1 as i32)) as u32))) {
                if ((ivsize) > ((((16 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QCE50: %s: %s: error: Invalid length parameter\n\0".as_ptr()) as *const u8), ((b"_ce_setup_cipher\0".as_ptr()) as *const u8), ((b"_ce_setup_cipher\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                pce = (*(cmdlistinfo)).encr_cntr_iv;
                (*(pce)).data = (*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old };
                (*(pce)).data = (*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            }
            if (!(use_hw_key)) {
                pce = (*(cmdlistinfo)).encr_key;
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                        if !(((i) < ((6 as i32)))) { break '__kf_loop_5; }
                        (*(pce)).data = (*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            }
            is_des_cipher = ((1 as i32)) != 0;
            break '__kf_sw_4;
        },
        _ => '__kf_sw_4: {
            if (((*(creq)).mode) == ((((3 as i32)) as u32))) {
                let mut xtskey32: [u32; 8] = { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init };
                let mut xtsklen: u32 = (({ let __a: u64 = (((*(creq)).encklen) as u64); let __b: u64 = (8 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if (((!(use_hw_key))) && ((!(use_pipe_key)))) {
                    _byte_stream_to_net_words((((&raw mut (xtskey32))) as *mut u32), ((*(creq)).enckey).wrapping_offset(({ let __a: u32 = (*(creq)).encklen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize), { let __a: u32 = (*(creq)).encklen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                    pce = (*(cmdlistinfo)).encr_xts_key;
                    {
                        i = (0 as i32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                            if !(((((i) as u32)) < (xtsklen))) { break '__kf_loop_6; }
                            (*(pce)).data = (*((((&raw mut (xtskey32))) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                }
                pce = (*(cmdlistinfo)).encr_xts_du_size;
                match (((((*(creq)).flags) & ((((65280 as i32)) as u32)))) as i128) {
                    256 => '__kf_sw_7: {
                        (*(pce)).data = { let mut __UNIQUE_ID_x__575: u32 = (((512 as i32)) as u32);
let mut __UNIQUE_ID_y__576: u32 = (*(creq)).cryptlen;
{
    {
    }
}
(if ((__UNIQUE_ID_x__575) < (__UNIQUE_ID_y__576)) { __UNIQUE_ID_x__575 } else { __UNIQUE_ID_y__576 }) };
                        break '__kf_sw_7;
                    },
                    512 => '__kf_sw_7: {
                        (*(pce)).data = { let mut __UNIQUE_ID_x__578: u32 = (1024 as u32);
let mut __UNIQUE_ID_y__579: u32 = (*(creq)).cryptlen;
{
    {
    }
}
(if ((__UNIQUE_ID_x__578) < (__UNIQUE_ID_y__579)) { __UNIQUE_ID_x__578 } else { __UNIQUE_ID_y__579 }) };
                        break '__kf_sw_7;
                    },
                    _ => '__kf_sw_7: {
                        (*(pce)).data = (*(creq)).cryptlen;
                        break '__kf_sw_7;
                    },
                }
            }
            if (((*(creq)).mode) != ((((1 as i32)) as u32))) {
                if ((ivsize) > ((((16 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013QCE50: %s: %s: error: Invalid length parameter\n\0".as_ptr()) as *const u8), ((b"_ce_setup_cipher\0".as_ptr()) as *const u8), ((b"_ce_setup_cipher\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(creq)).mode) == ((((3 as i32)) as u32))) {
                    _byte_stream_swap_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                } else {
                    _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                }
                pce = (*(cmdlistinfo)).encr_cntr_iv;
                {
                    i = (0 as i32);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_8; }
                        (*(pce)).data = (*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
                if (((*(creq)).mode) == ((((4 as i32)) as u32))) {
                    pce = (*(cmdlistinfo)).encr_ccm_cntr_iv;
                    {
                        i = (0 as i32);
                        let mut __kf_first_9: bool = true;
                        '__kf_loop_9: loop {
                            if __kf_first_9 { __kf_first_9 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                            if !(((i) < ((4 as i32)))) { break '__kf_loop_9; }
                            (*(pce)).data = (*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                    pce = (*(cmdlistinfo)).encr_cntr_iv;
                    { let __old = pce; let __nv = __old.wrapping_offset(((3 as i32)) as isize); pce = __nv; __nv };
                    { let __lp = ((&raw mut (*(pce)).data)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            if (((*(creq)).op) == ((((1 as i32)) as u32))) {
                { let __old = encr_cfg; let __nv = (__old | ((0 as u32))); encr_cfg = __nv; __nv };
            } else {
                if (!(use_hw_key)) {
                    pce = (*(cmdlistinfo)).encr_key;
                    {
                        i = (0 as i32);
                        let mut __kf_first_10: bool = true;
                        '__kf_loop_10: loop {
                            if __kf_first_10 { __kf_first_10 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
                            if !(((((i) as u32)) < (enck_size_in_word))) { break '__kf_loop_10; }
                            (*(pce)).data = (*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                }
            }
            break '__kf_sw_4;
        },
    }
    if use_pipe_key {
        { let __old = encr_cfg; let __nv = (__old | ((((32768 as i32)) as u32))); encr_cfg = __nv; __nv };
    }
    pce = (*(cmdlistinfo)).encr_seg_cfg;
    if (((((*(creq)).alg) == ((0 as u32)))) || ((((*(creq)).alg) == ((((1 as i32)) as u32))))) {
        if (((*(creq)).dir) == ((0 as u32))) {
            { let __lp = ((&raw mut (*(pce)).data)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u32))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut (*(pce)).data)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1024 as i32)))) as u32))); *__lp = __nv; __nv };
        }
        encr_cfg = (*(pce)).data;
    } else {
        { let __old = encr_cfg; let __nv = (__old | ((((((if (((*(creq)).dir) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); encr_cfg = __nv; __nv };
    }
    if use_hw_key {
        { let __old = encr_cfg; let __nv = (__old | ((((16384 as i32)) as u32))); encr_cfg = __nv; __nv };
    } else {
        { let __old = encr_cfg; let __nv = (__old & ((((!((16384 as i32)))) as u32))); encr_cfg = __nv; __nv };
    }
    (*(pce)).data = encr_cfg;
    pce = (*(cmdlistinfo)).encr_seg_size;
    if (*(creq)).is_copy_op {
        (*(pce)).data = (0 as u32);
    } else {
        if (((((*(creq)).mode) == ((((4 as i32)) as u32)))) && ((((*(creq)).dir) == ((((1 as i32)) as u32))))) {
            (*(pce)).data = (((*(creq)).cryptlen).wrapping_add((*(creq)).authsize));
        } else {
            (*(pce)).data = (*(creq)).cryptlen;
        }
    }
    pce = (*(cmdlistinfo)).encr_seg_start;
    (*(pce)).data = ((coffset) & ((((65535 as i32)) as u32)));
    pce = (*(cmdlistinfo)).seg_size;
    (*(pce)).data = totallen_in;
    if (!(is_des_cipher)) {
        pce = (*(cmdlistinfo)).pattern_info;
        (*(pce)).data = (*(creq)).pattern_info;
        pce = (*(cmdlistinfo)).block_offset;
        (*(pce)).data = (((((*(creq)).block_offset) << (((4 as i32)) as u32))) | ((((if ((*(creq)).block_offset) != 0 { (1 as i32) } else { (0 as i32) })) as u32)));
        qce_set_iv_ctr_mask(pce_dev, creq);
        pce = (*(cmdlistinfo)).encr_mask_3;
        (*(pce)).data = ((*(pce_dev)).reg).encr_cntr_mask_3;
        pce = (*(cmdlistinfo)).encr_mask_2;
        (*(pce)).data = ((*(pce_dev)).reg).encr_cntr_mask_2;
        pce = (*(cmdlistinfo)).encr_mask_1;
        (*(pce)).data = ((*(pce_dev)).reg).encr_cntr_mask_1;
        pce = (*(cmdlistinfo)).encr_mask_0;
        (*(pce)).data = ((*(pce_dev)).reg).encr_cntr_mask_0;
    }
    pce = (*(cmdlistinfo)).go_proc;
    (*(pce)).data = (0 as u32);
    if is_offload_op((((*(creq)).offload_op) as i32)) {
        (*(pce)).data = (((3 as i32)) as u32);
    } else {
        (*(pce)).data = (((7 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 1246
unsafe extern "C" fn _ce_f9_setup(mut pce_dev: *mut qce_device, mut req: *mut qce_f9_req, mut cmdlistinfo: *mut qce_cmdlist_info) -> i32 {
    let mut ikey32: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut key_size_in_word: u32 = (((4 as u64)) as u32);
    let mut cfg: u32 = 0 as u32;
    let mut pce: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut i: i32 = 0 as i32;
    match (((*(req)).algorithm) as i128) {
        0 => '__kf_sw_1: {
            cfg = ((*(pce_dev)).reg).auth_cfg_kasumi;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cfg = ((*(pce_dev)).reg).auth_cfg_snow3g;
            break '__kf_sw_1;
        },
    }
    if (qce_crypto_config(pce_dev, (0 as u32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    pce = (*(cmdlistinfo)).crypto_cfg;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_be;
    pce = (*(cmdlistinfo)).crypto_cfg_le;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_le;
    _byte_stream_to_net_words((((&raw mut (ikey32))) as *mut u32), (((((((&raw mut (*(req)).ikey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((16 as i32)) as u32));
    pce = (*(cmdlistinfo)).auth_iv;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
            if !(((((i) as u32)) < (key_size_in_word))) { break '__kf_loop_2; }
            (*(pce)).data = (*((((&raw mut (ikey32))) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    (*(pce)).data = (((*(req)).last_bits) as u32);
    pce = (*(cmdlistinfo)).auth_bytecount;
    (*(pce)).data = (*(req)).fresh;
    { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old };
    (*(pce)).data = (*(req)).count_i;
    pce = (*(cmdlistinfo)).auth_seg_cfg;
    if (((*(req)).direction) == ((((1 as i32)) as u32))) {
        { let __old = cfg; let __nv = (__old | ((((8388608 as u64)) as u32))); cfg = __nv; __nv };
    }
    (*(pce)).data = cfg;
    pce = (*(cmdlistinfo)).auth_seg_size;
    (*(pce)).data = (((*(req)).msize) as u32);
    pce = (*(cmdlistinfo)).auth_seg_start;
    (*(pce)).data = (0 as u32);
    pce = (*(cmdlistinfo)).seg_size;
    (*(pce)).data = (((*(req)).msize) as u32);
    pce = (*(cmdlistinfo)).go_proc;
    sps_command_element::__bf_set_addr(((pce) as *mut sps_command_element), (((((106784 as i32)) as u32)).wrapping_add((*(pce_dev)).phy_iobase)));
    return (0 as i32);
}

// source line 1316
unsafe extern "C" fn _ce_f8_setup(mut pce_dev: *mut qce_device, mut req: *mut qce_f8_req, mut key_stream_mode: bool, mut npkts: u16, mut cipher_offset: u16, mut cipher_size: u16, mut cmdlistinfo: *mut qce_cmdlist_info) -> i32 {
    let mut ckey32: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut key_size_in_word: u32 = (((4 as u64)) as u32);
    let mut cfg: u32 = 0 as u32;
    let mut pce: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut i: i32 = 0 as i32;
    match (((*(req)).algorithm) as i128) {
        0 => '__kf_sw_1: {
            cfg = ((*(pce_dev)).reg).encr_cfg_kasumi;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cfg = ((*(pce_dev)).reg).encr_cfg_snow3g;
            break '__kf_sw_1;
        },
    }
    if (qce_crypto_config(pce_dev, (0 as u32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    pce = (*(cmdlistinfo)).crypto_cfg;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_be;
    pce = (*(cmdlistinfo)).crypto_cfg_le;
    (*(pce)).data = ((*(pce_dev)).reg).crypto_cfg_le;
    _byte_stream_to_net_words((((&raw mut (ckey32))) as *mut u32), (((((((&raw mut (*(req)).ckey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((16 as i32)) as u32));
    pce = (*(cmdlistinfo)).encr_key;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old } }; }
            if !(((((i) as u32)) < (key_size_in_word))) { break '__kf_loop_2; }
            (*(pce)).data = (*((((&raw mut (ckey32))) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    pce = (*(cmdlistinfo)).encr_seg_cfg;
    if key_stream_mode {
        { let __old = cfg; let __nv = (__old | ((((131072 as u64)) as u32))); cfg = __nv; __nv };
    }
    if (((*(req)).direction) == ((((1 as i32)) as u32))) {
        { let __old = cfg; let __nv = (__old | ((((65536 as u64)) as u32))); cfg = __nv; __nv };
    }
    (*(pce)).data = cfg;
    pce = (*(cmdlistinfo)).encr_seg_start;
    (*(pce)).data = ((((((cipher_offset) as i32)) & ((65535 as i32)))) as u32);
    pce = (*(cmdlistinfo)).encr_seg_size;
    (*(pce)).data = ((cipher_size) as u32);
    pce = (*(cmdlistinfo)).seg_size;
    (*(pce)).data = (((*(req)).data_len) as u32);
    pce = (*(cmdlistinfo)).encr_cntr_iv;
    (*(pce)).data = (*(req)).count_c;
    { let __old = pce; let __nv = (__old).wrapping_offset(1); pce = __nv; __old };
    if ((((npkts) as i32)) == ((1 as i32))) {
        npkts = (0 as u16);
    }
    (*(pce)).data = (((((((*(req)).bearer) as i32)) | (((((npkts) as i32)) << (((16 as i32)) as u32))))) as u32);
    pce = (*(cmdlistinfo)).go_proc;
    sps_command_element::__bf_set_addr(((pce) as *mut sps_command_element), (((((106784 as i32)) as u32)).wrapping_add((*(pce_dev)).phy_iobase)));
    return (0 as i32);
}

// source line 1389
unsafe extern "C" fn _qce_dump_descr_fifos(mut pce_dev: *mut qce_device, mut req_info: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ents: i32 = 0 as i32;
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut iovec: *mut sps_iovec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_iovec);
    let mut cmd_flags: u32 = (((2048 as i32)) as u32);
    pce_sps_data = (((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).ce_sps)) as *mut ce_sps_data);
    iovec = ((*(pce_sps_data)).in_transfer).iovec;
    { {
}
_printk(((b"\x016QCE50: %s: ==============================================\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x016QCE50: %s: CONSUMER (TX/IN/DEST) PIPE DESCRIPTOR\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x016QCE50: %s: ==============================================\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8)) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(pce_sps_data)).in_transfer).iovec_count))) { break '__kf_loop_1; }
            { {
}
_printk(((b"\x016QCE50: %s:  [%d] addr=0x%x  size=0x%x  flags=0x%x\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8), i, (*(iovec)).addr, ((sps_iovec::__bf_get_size(((iovec) as *const sps_iovec))) as i32), ((sps_iovec::__bf_get_flags(((iovec) as *const sps_iovec))) as i32)) };
            if (((sps_iovec::__bf_get_flags(((iovec) as *const sps_iovec))) & (cmd_flags))) != 0 {
                let mut pced: *mut sps_command_element = (((((((*(pce_dev)).coh_vmem) as u64)).wrapping_add((((((*(iovec)).addr) as u64)).wrapping_sub((*(pce_dev)).coh_pmem))))) as *mut sps_command_element);
                ents = (({ let __a: u64 = ((sps_iovec::__bf_get_size(((iovec) as *const sps_iovec))) as u64); let __b: u64 = (16u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (ents))) { break '__kf_loop_2; }
                        { {
}
_printk(((b"\x016QCE50: %s:       [%d] [0x%x] 0x%x\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8), j, ((sps_command_element::__bf_get_addr(((pced) as *const sps_command_element))) as i32), (*(pced)).data) };
                        { let __old = pced; let __nv = (__old).wrapping_offset(1); pced = __nv; __old };
                    }
                }
            }
            { let __old = iovec; let __nv = (__old).wrapping_offset(1); iovec = __nv; __old };
        }
    }
    { {
}
_printk(((b"\x016QCE50: %s: ==============================================\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x016QCE50: %s: PRODUCER (RX/OUT/SRC) PIPE DESCRIPTOR\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x016QCE50: %s: ==============================================\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8)) };
    iovec = ((*(pce_sps_data)).out_transfer).iovec;
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(pce_sps_data)).out_transfer).iovec_count))) { break '__kf_loop_3; }
            { {
}
_printk(((b"\x016QCE50: %s:  [%d] addr=0x%x  size=0x%x  flags=0x%x\n\0".as_ptr()) as *const u8), ((b"_qce_dump_descr_fifos\0".as_ptr()) as *const u8), i, (*(iovec)).addr, ((sps_iovec::__bf_get_size(((iovec) as *const sps_iovec))) as i32), ((sps_iovec::__bf_get_flags(((iovec) as *const sps_iovec))) as i32)) };
            { let __old = iovec; let __nv = (__old).wrapping_offset(1); iovec = __nv; __old };
        }
    }
}

// source line 1445
unsafe extern "C" fn _qce_dump_descr_fifos_dbg(mut pce_dev: *mut qce_device, mut req_info: i32) {
}

// source line 1454
unsafe extern "C" fn _ce_setup_hash_direct(mut pce_dev: *mut qce_device, mut sreq: *mut qce_sha_req) -> i32 {
    let mut auth32: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut diglen: u32 = 0 as u32;
    let mut use_hw_key: bool = false;
    let mut use_pipe_key: bool = false;
    let mut i: i32 = 0 as i32;
    let mut mackey32: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut authk_size_in_word: u32 = 0 as u32;
    let mut sha1: bool = false;
    let mut auth_cfg: u32 = 0 as u32;
    '__lbl_go_proc: {
        use_hw_key = ((0 as i32)) != 0;
        use_pipe_key = ((0 as i32)) != 0;
        mackey32 = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (0 as u32);
__init[9] = (0 as u32);
__init[10] = (0 as u32);
__init[11] = (0 as u32);
__init[12] = (0 as u32);
__init[13] = (0 as u32);
__init[14] = (0 as u32);
__init[15] = (0 as u32);
__init };
        authk_size_in_word = (({ let __a: u64 = (((*(sreq)).authklen) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        sha1 = ((0 as i32)) != 0;
        auth_cfg = (0 as u32);
        writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106752 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        if (qce_crypto_config(pce_dev, (0 as u32))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        writel_relaxed(((*(pce_dev)).reg).crypto_cfg_be, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        if (((*(sreq)).alg) == ((((4 as i32)) as u32))) {
            writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107008 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107012 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                    writel_relaxed((0 as u32), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107408 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                }
            }
            if (((*(sreq)).authklen) == ((((16 as i32)) as u32))) {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_cmac_128;
            } else {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_cmac_256;
            }
        }
        if (((((((*(sreq)).alg) == ((((2 as i32)) as u32)))) || ((((*(sreq)).alg) == ((((3 as i32)) as u32)))))) || ((((*(sreq)).alg) == ((((4 as i32)) as u32))))) {
            _byte_stream_to_net_words((((&raw mut (mackey32))) as *mut u32), (*(sreq)).authkey, (*(sreq)).authklen);
            if (((((*(sreq)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                use_hw_key = ((1 as i32)) != 0;
            } else {
                if (((((*(sreq)).flags) & ((((2 as i32)) as u32)))) == ((((2 as i32)) as u32))) {
                    use_pipe_key = ((1 as i32)) != 0;
                } else {
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < (authk_size_in_word))) { break '__kf_loop_3; }
                            writel_relaxed((*((((&raw mut (mackey32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        }
                    }
                }
            }
        }
        if (((*(sreq)).alg) == ((((4 as i32)) as u32))) {
            break '__lbl_go_proc;
        }
        if (((!((*(sreq)).last_blk))) && (({ let __a: u32 = (*(sreq)).size; let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            return ((5 as i32)).wrapping_neg();
        }
        match (((*(sreq)).alg) as i128) {
            0 => '__kf_sw_4: {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_sha1;
                diglen = (((20 as i32)) as u32);
                sha1 = ((1 as i32)) != 0;
                break '__kf_sw_4;
            },
            2 => '__kf_sw_4: {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_hmac_sha1;
                diglen = (((20 as i32)) as u32);
                sha1 = ((1 as i32)) != 0;
                break '__kf_sw_4;
            },
            1 => '__kf_sw_4: {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_sha256;
                diglen = (((32 as i32)) as u32);
                break '__kf_sw_4;
            },
            3 => '__kf_sw_4: {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_hmac_sha256;
                diglen = (((32 as i32)) as u32);
                break '__kf_sw_4;
            },
            _ => '__kf_sw_4: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        if (*(sreq)).first_blk {
            if sha1 {
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((5 as i32)))) { break '__kf_loop_5; }
                        (*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (_std_init_vector_sha1))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            } else {
                {
                    i = (0 as i32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((8 as i32)))) { break '__kf_loop_6; }
                        (*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (_std_init_vector_sha256))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            }
        } else {
            _byte_stream_to_net_words((((&raw mut (auth32))) as *mut u32), (*(sreq)).digest, diglen);
        }
        {
            i = (0 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_7; }
                writel_relaxed((*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
        if (((((*(sreq)).alg) == ((((1 as i32)) as u32)))) || ((((*(sreq)).alg) == ((((3 as i32)) as u32))))) {
            {
                i = (5 as i32);
                let mut __kf_first_8: bool = true;
                '__kf_loop_8: loop {
                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((8 as i32)))) { break '__kf_loop_8; }
                    writel_relaxed((*((((&raw mut (auth32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_9; }
                writel_relaxed((*((((&raw mut (*(sreq)).auth_data)) as *mut u32)).wrapping_offset((i) as isize)), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107408 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
        if (*(sreq)).last_blk {
            { let __old = auth_cfg; let __nv = (__old | ((((65536 as i32)) as u32))); auth_cfg = __nv; __nv };
        } else {
            { let __old = auth_cfg; let __nv = (__old & ((((!((65536 as i32)))) as u32))); auth_cfg = __nv; __nv };
        }
        if (*(sreq)).first_blk {
            { let __old = auth_cfg; let __nv = (__old | ((((131072 as i32)) as u32))); auth_cfg = __nv; __nv };
        } else {
            { let __old = auth_cfg; let __nv = (__old & ((((!((131072 as i32)))) as u32))); auth_cfg = __nv; __nv };
        }
        if use_hw_key {
            { let __old = auth_cfg; let __nv = (__old | ((((262144 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
        if use_pipe_key {
            { let __old = auth_cfg; let __nv = (__old | ((((524288 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
    } // label: go_proc
    writel_relaxed(auth_cfg, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(sreq)).size, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107008 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(sreq)).size, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_le, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (!(use_hw_key)) {
        writel_relaxed((((7 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed((((5 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((110592 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return (0 as i32);
    0 as i32
}

// source line 1643
unsafe extern "C" fn _ce_setup_aead_direct(mut pce_dev: *mut qce_device, mut q_req: *mut qce_req, mut totallen_in: u32, mut coffset: u32) -> i32 {
    let mut authk_size_in_word: i32 = (((16 as u64)) as i32);
    let mut i: i32 = 0 as i32;
    let mut mackey32: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut a_cfg: u32 = 0 as u32;
    let mut enckey32: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut enciv32: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut enck_size_in_word: u32 = (0 as u32);
    let mut enciv_in_word: u32 = 0 as u32;
    let mut key_size: u32 = 0 as u32;
    let mut ivsize: u32 = (*(q_req)).ivsize;
    let mut encr_cfg: u32 = 0 as u32;
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106752 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (qce_crypto_config(pce_dev, (*(q_req)).offload_op)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_be, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    key_size = (*(q_req)).encklen;
    enck_size_in_word = (({ let __a: u64 = ((key_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    match (((*(q_req)).alg) as i128) {
        0 => '__kf_sw_1: {
            match (((*(q_req)).mode) as i128) {
                0 => '__kf_sw_2: {
                    encr_cfg = ((*(pce_dev)).reg).encr_cfg_des_cbc;
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return ((22 as i32)).wrapping_neg();
                },
            }
            enciv_in_word = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            match (((*(q_req)).mode) as i128) {
                0 => '__kf_sw_3: {
                    encr_cfg = ((*(pce_dev)).reg).encr_cfg_3des_cbc;
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    return ((22 as i32)).wrapping_neg();
                },
            }
            enciv_in_word = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            match (((*(q_req)).mode) as i128) {
                0 => '__kf_sw_4: {
                    if ((key_size) == ((((16 as i32)) as u32))) {
                        encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_cbc_128;
                    } else {
                        if ((key_size) == ((((32 as i32)) as u32))) {
                            encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_cbc_256;
                        } else {
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    return ((22 as i32)).wrapping_neg();
                },
            }
            enciv_in_word = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((*(q_req)).mode) != ((((1 as i32)) as u32))) {
        _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(q_req)).iv, ivsize);
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (enciv_in_word))) { break '__kf_loop_5; }
                writel_relaxed((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107020 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    _byte_stream_to_net_words((((&raw mut (enckey32))) as *mut u32), (*(q_req)).enckey, key_size);
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (enck_size_in_word))) { break '__kf_loop_6; }
            writel_relaxed((*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    if (((*(q_req)).dir) == ((0 as u32))) {
        { let __old = encr_cfg; let __nv = (__old | ((((1024 as i32)) as u32))); encr_cfg = __nv; __nv };
    }
    writel_relaxed(encr_cfg, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107008 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    _byte_stream_to_net_words((((&raw mut (mackey32))) as *mut u32), (*(q_req)).authkey, (*(q_req)).authklen);
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (authk_size_in_word))) { break '__kf_loop_7; }
            writel_relaxed((*((((&raw mut (mackey32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    if (((*(q_req)).auth_alg) == ((((2 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_8; }
                writel_relaxed((*((((&raw mut (_std_init_vector_sha1))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_9; }
                writel_relaxed((*((((&raw mut (_std_init_vector_sha256))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107408 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107412 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(q_req)).cryptlen, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107012 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((coffset) & ((((65535 as i32)) as u32))), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107016 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (((*(q_req)).auth_alg) == ((((2 as i32)) as u32))) {
        a_cfg = ((*(pce_dev)).reg).auth_cfg_aead_sha1_hmac;
    } else {
        a_cfg = ((*(pce_dev)).reg).auth_cfg_aead_sha256_hmac;
    }
    if (((*(q_req)).dir) == ((0 as u32))) {
        { let __old = a_cfg; let __nv = (__old | ((((16384 as i32)) as u32))); a_cfg = __nv; __nv };
    } else {
        { let __old = a_cfg; let __nv = (__old | ((0 as u32))); a_cfg = __nv; __nv };
    }
    writel_relaxed(a_cfg, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(totallen_in, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(totallen_in, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_le, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((7 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return (0 as i32);
}

// source line 1823
unsafe extern "C" fn _ce_setup_cipher_direct(mut pce_dev: *mut qce_device, mut creq: *mut qce_req, mut totallen_in: u32, mut coffset: u32) -> i32 {
    let mut enckey32: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (0 as u32);
__init[9] = (0 as u32);
__init[10] = (0 as u32);
__init[11] = (0 as u32);
__init[12] = (0 as u32);
__init[13] = (0 as u32);
__init[14] = (0 as u32);
__init[15] = (0 as u32);
__init };
    let mut enciv32: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init };
    let mut enck_size_in_word: u32 = (0 as u32);
    let mut key_size: u32 = 0 as u32;
    let mut use_hw_key: bool = ((0 as i32)) != 0;
    let mut use_pipe_key: bool = ((0 as i32)) != 0;
    let mut encr_cfg: u32 = (0 as u32);
    let mut ivsize: u32 = (*(creq)).ivsize;
    let mut i: i32 = 0 as i32;
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106752 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (qce_crypto_config(pce_dev, (*(creq)).offload_op)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_be, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_le, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    if (((*(creq)).mode) == ((((3 as i32)) as u32))) {
        key_size = { let __a: u32 = (*(creq)).encklen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        key_size = (*(creq)).encklen;
    }
    if (((((*(creq)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
        use_hw_key = ((1 as i32)) != 0;
    } else {
        if (((((*(creq)).flags) & ((((2 as i32)) as u32)))) == ((((2 as i32)) as u32))) {
            use_pipe_key = ((1 as i32)) != 0;
        }
    }
    if (((!(use_pipe_key))) && ((!(use_hw_key)))) {
        _byte_stream_to_net_words((((&raw mut (enckey32))) as *mut u32), (*(creq)).enckey, key_size);
        enck_size_in_word = (({ let __a: u64 = ((key_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    if (((((*(creq)).op) == ((((2 as i32)) as u32)))) && ((((*(creq)).mode) == ((((4 as i32)) as u32))))) {
        let mut authklen32: u32 = (({ let __a: u64 = (((*(creq)).encklen) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        let mut noncelen32: u32 = (((4 as u64)) as u32);
        let mut nonce32: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init };
        let mut auth_cfg: u32 = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                writel_relaxed((0 as u32), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107408 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
        _byte_stream_to_net_words((((&raw mut (nonce32))) as *mut u32), (((&raw mut (*(creq)).nonce)) as *mut u8), (((16 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (noncelen32))) { break '__kf_loop_3; }
                writel_relaxed((*((((&raw mut (nonce32))) as *mut u32)).wrapping_offset((i) as isize)), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107344 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
        if (((*(creq)).authklen) == ((((16 as i32)) as u32))) {
            auth_cfg = ((*(pce_dev)).reg).auth_cfg_aes_ccm_128;
        } else {
            if (((*(creq)).authklen) == ((((32 as i32)) as u32))) {
                auth_cfg = ((*(pce_dev)).reg).auth_cfg_aes_ccm_256;
            }
        }
        if (((*(creq)).dir) == ((0 as u32))) {
            { let __old = auth_cfg; let __nv = (__old | ((0 as u32))); auth_cfg = __nv; __nv };
        } else {
            { let __old = auth_cfg; let __nv = (__old | ((((16384 as i32)) as u32))); auth_cfg = __nv; __nv };
        }
        { let __old = auth_cfg; let __nv = (__old | ((((((*(creq)).authsize).wrapping_sub((((1 as i32)) as u32)))) << (((9 as i32)) as u32)))); auth_cfg = __nv; __nv };
        if use_hw_key {
            { let __old = auth_cfg; let __nv = (__old | ((((262144 as i32)) as u32))); auth_cfg = __nv; __nv };
        } else {
            { let __old = auth_cfg; let __nv = (__old & ((((!((262144 as i32)))) as u32))); auth_cfg = __nv; __nv };
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (authklen32))) { break '__kf_loop_4; }
                    writel_relaxed((*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset((i) as isize)), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((118848 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                }
            }
        }
        writel_relaxed(auth_cfg, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        if (((*(creq)).dir) == ((0 as u32))) {
            writel_relaxed(totallen_in, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        } else {
            writel_relaxed(((totallen_in).wrapping_sub((*(creq)).authsize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        if (((*(creq)).op) != ((((2 as i32)) as u32))) {
            writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    match (((*(creq)).mode) as i128) {
        1 => '__kf_sw_5: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ecb_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ecb_256;
            }
            break '__kf_sw_5;
        },
        0 => '__kf_sw_5: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_cbc_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_cbc_256;
            }
            break '__kf_sw_5;
        },
        3 => '__kf_sw_5: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_xts_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_xts_256;
            }
            break '__kf_sw_5;
        },
        4 => '__kf_sw_5: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ccm_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ccm_256;
            }
            break '__kf_sw_5;
        },
        _ => '__kf_sw_5: {
            if ((key_size) == ((((16 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ctr_128;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_aes_ctr_256;
            }
            break '__kf_sw_5;
        },
    }
    match (((*(creq)).alg) as i128) {
        0 => '__kf_sw_6: {
            if (((*(creq)).mode) != ((((1 as i32)) as u32))) {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_des_cbc;
                _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                writel_relaxed((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107020 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                writel_relaxed((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107024 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_des_ecb;
            }
            if (!(use_hw_key)) {
                writel_relaxed((*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((118784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                writel_relaxed((*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((118788 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_6;
        },
        1 => '__kf_sw_6: {
            if (((*(creq)).mode) != ((((1 as i32)) as u32))) {
                _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                writel_relaxed((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107020 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                writel_relaxed((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107024 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_3des_cbc;
            } else {
                encr_cfg = ((*(pce_dev)).reg).encr_cfg_3des_ecb;
            }
            if (!(use_hw_key)) {
                {
                    i = (0 as i32);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((6 as i32)))) { break '__kf_loop_7; }
                        writel_relaxed((*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                    }
                }
            }
            break '__kf_sw_6;
        },
        _ => '__kf_sw_6: {
            if (((*(creq)).mode) == ((((3 as i32)) as u32))) {
                let mut xtskey32: [u32; 8] = { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init };
                let mut xtsklen: u32 = (({ let __a: u64 = (((*(creq)).encklen) as u64); let __b: u64 = (8 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if (((!(use_hw_key))) && ((!(use_pipe_key)))) {
                    _byte_stream_to_net_words((((&raw mut (xtskey32))) as *mut u32), ((*(creq)).enckey).wrapping_offset(({ let __a: u32 = (*(creq)).encklen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize), { let __a: u32 = (*(creq)).encklen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                    {
                        i = (0 as i32);
                        let mut __kf_first_8: bool = true;
                        '__kf_loop_8: loop {
                            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < (xtsklen))) { break '__kf_loop_8; }
                            writel_relaxed((*((((&raw mut (xtskey32))) as *mut u32)).wrapping_offset((i) as isize)), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((118816 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        }
                    }
                }
                match (((((*(creq)).flags) & ((((65280 as i32)) as u32)))) as i128) {
                    256 => '__kf_sw_9: {
                        writel_relaxed({ let mut __UNIQUE_ID_x__581: u32 = (((512 as i32)) as u32);
let mut __UNIQUE_ID_y__582: u32 = (*(creq)).cryptlen;
{
    {
    }
}
(if ((__UNIQUE_ID_x__581) < (__UNIQUE_ID_y__582)) { __UNIQUE_ID_x__581 } else { __UNIQUE_ID_y__582 }) }, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107056 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        break '__kf_sw_9;
                    },
                    512 => '__kf_sw_9: {
                        writel_relaxed({ let mut __UNIQUE_ID_x__584: u32 = (((1024 as i32)) as u32);
let mut __UNIQUE_ID_y__585: u32 = (*(creq)).cryptlen;
{
    {
    }
}
(if ((__UNIQUE_ID_x__584) < (__UNIQUE_ID_y__585)) { __UNIQUE_ID_x__584 } else { __UNIQUE_ID_y__585 }) }, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107056 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        break '__kf_sw_9;
                    },
                    _ => '__kf_sw_9: {
                        writel_relaxed((*(creq)).cryptlen, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107056 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        break '__kf_sw_9;
                    },
                }
            }
            if (((*(creq)).mode) != ((((1 as i32)) as u32))) {
                if (((*(creq)).mode) == ((((3 as i32)) as u32))) {
                    _byte_stream_swap_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                } else {
                    _byte_stream_to_net_words((((&raw mut (enciv32))) as *mut u32), (*(creq)).iv, ivsize);
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) <= ((3 as i32)))) { break '__kf_loop_10; }
                        writel_relaxed((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset((i) as isize)), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107020 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                    }
                }
                if (((*(creq)).mode) == ((((4 as i32)) as u32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_11: bool = true;
                        '__kf_loop_11: loop {
                            if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) <= ((3 as i32)))) { break '__kf_loop_11; }
                            writel_relaxed((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset((i) as isize)), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107040 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        }
                    }
                    writel_relaxed((((*((((&raw mut (enciv32))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))).wrapping_add((((1 as i32)) as u32))), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107020 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((12 as u64)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                }
            }
            if (((*(creq)).op) == ((((1 as i32)) as u32))) {
                { let __old = encr_cfg; let __nv = (__old | ((0 as u32))); encr_cfg = __nv; __nv };
            } else {
                if (((!(use_hw_key))) && ((!(use_pipe_key)))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_12: bool = true;
                        '__kf_loop_12: loop {
                            if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < (enck_size_in_word))) { break '__kf_loop_12; }
                            writel_relaxed((*((((&raw mut (enckey32))) as *mut u32)).wrapping_offset((i) as isize)), (((((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((118784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                        }
                    }
                }
            }
            break '__kf_sw_6;
        },
    }
    if use_pipe_key {
        { let __old = encr_cfg; let __nv = (__old | ((((32768 as i32)) as u32))); encr_cfg = __nv; __nv };
    }
    { let __old = encr_cfg; let __nv = (__old | ((((((if (((*(creq)).dir) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); encr_cfg = __nv; __nv };
    if use_hw_key {
        { let __old = encr_cfg; let __nv = (__old | ((((16384 as i32)) as u32))); encr_cfg = __nv; __nv };
    } else {
        { let __old = encr_cfg; let __nv = (__old & ((((!((16384 as i32)))) as u32))); encr_cfg = __nv; __nv };
    }
    writel_relaxed(encr_cfg, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107008 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (((((*(creq)).mode) == ((((4 as i32)) as u32)))) && ((((*(creq)).dir) == ((((1 as i32)) as u32))))) {
        writel_relaxed((((*(creq)).cryptlen).wrapping_add((*(creq)).authsize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107012 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed((*(creq)).cryptlen, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107012 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (*(creq)).is_pattern_valid {
        writel_relaxed((*(creq)).pattern_info, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107776 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    writel_relaxed((((((*(creq)).block_offset) << (((4 as i32)) as u32))) | ((((if ((*(creq)).block_offset) != 0 { (1 as i32) } else { (0 as i32) })) as u32))), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107780 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((coffset) & ((((65535 as i32)) as u32))), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107016 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    qce_set_iv_ctr_mask(pce_dev, creq);
    writel_relaxed(((*(pce_dev)).reg).encr_cntr_mask_3, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107036 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).encr_cntr_mask_2, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107060 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).encr_cntr_mask_1, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107064 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).encr_cntr_mask_0, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107068 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(totallen_in, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (!(use_hw_key)) {
        writel_relaxed((((7 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed((((5 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((110592 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return (0 as i32);
}

// source line 2160
unsafe extern "C" fn _ce_f9_setup_direct(mut pce_dev: *mut qce_device, mut req: *mut qce_f9_req) -> i32 {
    let mut ikey32: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut key_size_in_word: u32 = (((4 as u64)) as u32);
    let mut auth_cfg: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    match (((*(req)).algorithm) as i128) {
        0 => '__kf_sw_1: {
            auth_cfg = ((*(pce_dev)).reg).auth_cfg_kasumi;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            auth_cfg = ((*(pce_dev)).reg).auth_cfg_snow3g;
            break '__kf_sw_1;
        },
    }
    if (qce_crypto_config(pce_dev, (0 as u32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106752 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_be, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107008 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107012 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    _byte_stream_to_net_words((((&raw mut (ikey32))) as *mut u32), (((((((&raw mut (*(req)).ikey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((16 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (key_size_in_word))) { break '__kf_loop_2; }
            writel_relaxed((*((((&raw mut (ikey32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    writel_relaxed((((*(req)).last_bits) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107296 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(req)).fresh, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107408 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(req)).count_i, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107412 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (((*(req)).direction) == ((((1 as i32)) as u32))) {
        { let __old = auth_cfg; let __nv = (__old | ((((8388608 as u64)) as u32))); auth_cfg = __nv; __nv };
    }
    writel_relaxed(auth_cfg, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((*(req)).msize) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((*(req)).msize) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_le, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((7 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return (0 as i32);
}

// source line 2247
unsafe extern "C" fn _ce_f8_setup_direct(mut pce_dev: *mut qce_device, mut req: *mut qce_f8_req, mut key_stream_mode: bool, mut npkts: u16, mut cipher_offset: u16, mut cipher_size: u16) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut encr_cfg: u32 = (0 as u32);
    let mut ckey32: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut key_size_in_word: u32 = (((4 as u64)) as u32);
    match (((*(req)).algorithm) as i128) {
        0 => '__kf_sw_1: {
            encr_cfg = ((*(pce_dev)).reg).encr_cfg_kasumi;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            encr_cfg = ((*(pce_dev)).reg).encr_cfg_snow3g;
            break '__kf_sw_1;
        },
    }
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106752 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (qce_crypto_config(pce_dev, (0 as u32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_be, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    _byte_stream_to_net_words((((&raw mut (ckey32))) as *mut u32), (((((((&raw mut (*(req)).ckey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((16 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (key_size_in_word))) { break '__kf_loop_2; }
            writel_relaxed((*((((&raw mut (ckey32))) as *mut u32)).wrapping_offset((i) as isize)), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    if key_stream_mode {
        { let __old = encr_cfg; let __nv = (__old | ((((131072 as u64)) as u32))); encr_cfg = __nv; __nv };
    }
    if (((*(req)).direction) == ((((1 as i32)) as u32))) {
        { let __old = encr_cfg; let __nv = (__old | ((((65536 as u64)) as u32))); encr_cfg = __nv; __nv };
    }
    writel_relaxed(encr_cfg, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107008 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((((((cipher_offset) as i32)) & ((65535 as i32)))) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107016 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((cipher_size) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107012 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((*(req)).data_len) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((*(req)).count_c, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107020 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if ((((npkts) as i32)) == ((1 as i32))) {
        npkts = (0 as u16);
    }
    writel_relaxed((((((((*(req)).bearer) as i32)) | (((((npkts) as i32)) << (((16 as i32)) as u32))))) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107024 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((*(pce_dev)).reg).crypto_cfg_le, ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((107520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((7 as i32)) as u32), ((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    return (0 as i32);
}

// source line 2328
unsafe extern "C" fn _qce_unlock_other_pipes(mut pce_dev: *mut qce_device, mut req_info: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pce_sps_data: *mut ce_sps_data = (((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).ce_sps)) as *mut ce_sps_data);
    let mut op: u16 = ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).offload_op) as u16);
    if ((((((*(pce_dev)).no_get_around) as i32)) != 0) || ((!((*(pce_dev)).support_cmd_dscr)))) {
        return rc;
    }
    rc = sps_transfer_one(((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe, (((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).cmdlistptr).unlock_all_pipes).cmdlist).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((2560 as i32)) as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: sps_xfr_one() fail rc=%d\n\0".as_ptr()) as *const u8), ((b"_qce_unlock_other_pipes\0".as_ptr()) as *const u8), rc) };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 2349
unsafe extern "C" fn qce_sps_set_irqs(mut pce_dev: *mut qce_device, mut enable: bool) -> i32 {
    if enable {
        return sps_bam_enable_irqs(((*(pce_dev)).ce_bam_info).bam_handle);
    } else {
        return sps_bam_disable_irqs(((*(pce_dev)).ce_bam_info).bam_handle);
    }
    0 as i32
}

// source line 2357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_set_irqs(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    return qce_sps_set_irqs(((handle) as *mut qce_device), enable);
}

// source line 2366
unsafe extern "C" fn qce_sps_pipe_reset(mut pce_dev: *mut qce_device, mut op: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sps_pipe_info: *mut sps_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_pipe);
    let mut sps_connect_info: *mut sps_connect = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_connect);
    '__lbl_exit: {
        rc = ((1 as i32)).wrapping_neg();
        sps_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_pipe);
        sps_connect_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_connect);
        sps_pipe_reset(((*(pce_dev)).ce_bam_info).bam_handle, (*((((&raw mut ((*(pce_dev)).ce_bam_info).dest_pipe_index)) as *mut u32)).wrapping_offset((op) as isize)));
        sps_pipe_reset(((*(pce_dev)).ce_bam_info).bam_handle, (*((((&raw mut ((*(pce_dev)).ce_bam_info).src_pipe_index)) as *mut u32)).wrapping_offset((op) as isize)));
        sps_pipe_info = ((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe;
        sps_connect_info = (((&raw mut ((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).connect)) as *mut sps_connect);
        rc = sps_disconnect(sps_pipe_info);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: sps_disconnect() fail pipe=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_pipe_reset\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
            break '__lbl_exit;
        }
        memset(((*(sps_connect_info)).desc).base, (0 as i32), ((((*(sps_connect_info)).desc).size) as u64));
        rc = sps_connect(sps_pipe_info, sps_connect_info);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: sps_connect() fail pipe=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_pipe_reset\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
            break '__lbl_exit;
        }
        sps_pipe_info = ((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe;
        sps_connect_info = (((&raw mut ((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).connect)) as *mut sps_connect);
        rc = sps_disconnect(sps_pipe_info);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: sps_connect() fail pipe=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_pipe_reset\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
            break '__lbl_exit;
        }
        memset(((*(sps_connect_info)).desc).base, (0 as i32), ((((*(sps_connect_info)).desc).size) as u64));
        rc = sps_connect(sps_pipe_info, sps_connect_info);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: sps_connect() fail pipe=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_pipe_reset\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
            break '__lbl_exit;
        }
        rc = sps_register_event(sps_pipe_info, (((&raw mut ((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).event)) as *mut sps_register_event));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: Producer cb registration failed rc = %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_pipe_reset\0".as_ptr()) as *const u8), rc) };
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 2426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_manage_timeout(mut handle: *mut core::ffi::c_void, mut req_info: i32) -> i32 {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    let mut areq: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut qce_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>::None);
    let mut op: u16 = ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).offload_op) as u16);
    let mut error: qce_error = { let mut __init: qce_error = core::mem::zeroed();
__init.no_error = ((0 as i32)) != 0;
__init };
    let mut retries: i32 = (0 as i32);
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    qce_callback = (*(preq_info)).qce_cb;
    areq = (((*(preq_info)).areq) as *mut skcipher_request);
    { {
}
_printk(((b"\x016QCE50: %s: %s: req info = %d, offload op = %d\n\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8), req_info, ((op) as i32)) };
    if (qce_sps_pipe_reset(pce_dev, ((op) as i32))) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: %s: pipe reset failed\n\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8)) };
    }
    qce_get_crypto_status(((pce_dev) as *mut core::ffi::c_void), (((&raw mut (error))) as *mut qce_error));
    '__kf_loop_1: while (((!((error).no_error))) && (((retries) < ((1000 as i32))))) {
        usleep_range((((3000 as i32)) as u64), (((5000 as i32)) as u64));
        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
        qce_get_crypto_status(((pce_dev) as *mut core::ffi::c_void), (((&raw mut (error))) as *mut qce_error));
        { {
}
_printk(((b"\x016QCE50: %s: %s: waiting for reset to complete\n\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8)) };
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (_qce_unlock_other_pipes(pce_dev, req_info)) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: %s: fail unlock other pipes\n\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8)) };
    }
    if (!((atomic_read((((((&raw mut (*(preq_info)).in_use)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { {
}
_printk(((b"\x013QCE50: %s: request information %d already done\n\0".as_ptr()) as *const u8), ((b"qce_manage_timeout\0".as_ptr()) as *const u8), req_info) };
        return ((6 as i32)).wrapping_neg();
    }
    qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 2468
unsafe extern "C" fn _aead_complete(mut pce_dev: *mut qce_device, mut req_info: i32) -> i32 {
    let mut areq: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut mac: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut ccm_fail_status: u32 = (0 as u32);
    let mut result_dump_status: u32 = (0 as u32);
    let mut result_status: i32 = (0 as i32);
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut qce_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>::None);
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    qce_callback = (*(preq_info)).qce_cb;
    areq = (((*(preq_info)).areq) as *mut aead_request);
    if (((*(areq)).src) != ((*(areq)).dst)) {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
    }
    qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
    if !((*(preq_info)).asg).is_null() {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(preq_info)).asg, (*(preq_info)).assoc_nents, (((1 as i32)) as u32));
    }
    memcpy((((((&raw mut (mac))) as *mut u8)) as *mut core::ffi::c_void), (((((((((((&raw mut (*((*(pce_sps_data)).result)).auth_iv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    if (((*(preq_info)).dir) == ((1 as i32))) {
        if (*(pce_dev)).no_get_around {
            if (*(pce_dev)).no_ccm_mac_status_get_around {
                ccm_fail_status = __fswab32((*((*(pce_sps_data)).result)).status);
            } else {
                ccm_fail_status = __fswab32((*((*(pce_sps_data)).result_null)).status);
            }
        } else {
            ccm_fail_status = readl_relaxed(((((((*(pce_dev)).iobase) as *mut u8).wrapping_offset(((106752 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        }
    }
    if (_qce_unlock_other_pipes(pce_dev, req_info)) != 0 {
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (((&raw mut (mac))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((6 as i32)).wrapping_neg());
        return ((6 as i32)).wrapping_neg();
    }
    result_dump_status = __fswab32((*((*(pce_sps_data)).result)).status);
    (*((*(pce_sps_data)).result)).status = (0 as u32);
    if (((result_dump_status) & ((((1064961 as i32)) as u32)))) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: aead operation error. Status %x\n\0".as_ptr()) as *const u8), ((b"_aead_complete\0".as_ptr()) as *const u8), result_dump_status) };
        result_status = ((6 as i32)).wrapping_neg();
    } else {
        if ((((*(pce_sps_data)).consumer_status) | ((*(pce_sps_data)).producer_status))) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: aead sps operation error. sps status %x %x\n\0".as_ptr()) as *const u8), ((b"_aead_complete\0".as_ptr()) as *const u8), (*(pce_sps_data)).consumer_status, (*(pce_sps_data)).producer_status) };
            result_status = ((6 as i32)).wrapping_neg();
        }
    }
    if (!((atomic_read((((((&raw mut (*(preq_info)).in_use)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { {
}
_printk(((b"\x013QCE50: %s: request information %d already done\n\0".as_ptr()) as *const u8), ((b"_aead_complete\0".as_ptr()) as *const u8), req_info) };
        return ((6 as i32)).wrapping_neg();
    }
    if (((*(preq_info)).mode) == ((((4 as i32)) as u32))) {
        if ((((((result_status) == ((0 as i32)))) && ((((*(preq_info)).dir) == ((1 as i32)))))) && ((((ccm_fail_status) & (((((-2147483648i128) as i32)) as u32)))) != 0)) {
            result_status = ((74 as i32)).wrapping_neg();
        }
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (((&raw mut (mac))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), result_status);
    } else {
        let mut ivsize: u32 = (0 as u32);
        let mut aead: *mut crypto_aead = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_aead);
        let mut iv: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
        aead = crypto_aead_reqtfm(areq);
        ivsize = crypto_aead_ivsize(aead);
        memcpy((((((&raw mut (iv))) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*((*(pce_sps_data)).result)).encr_cntr_iv)) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (16u64));
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (((&raw mut (mac))) as *mut u8), (((&raw mut (iv))) as *mut u8), result_status);
    }
    return (0 as i32);
}

// source line 2562
unsafe extern "C" fn _sha_complete(mut pce_dev: *mut qce_device, mut req_info: i32) -> i32 {
    let mut areq: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    let mut digest: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut bytecount32: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut result_status: i32 = (0 as i32);
    let mut result_dump_status: u32 = 0 as u32;
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut qce_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>::None);
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    qce_callback = (*(preq_info)).qce_cb;
    areq = (((*(preq_info)).areq) as *mut ahash_request);
    if (!(!(areq).is_null())) {
        { {
}
_printk(((b"\x013QCE50: %s: sha operation error. areq is NULL\n\0".as_ptr()) as *const u8), ((b"_sha_complete\0".as_ptr()) as *const u8)) };
        return ((6 as i32)).wrapping_neg();
    }
    qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((1 as i32)) as u32));
    memcpy((((((&raw mut (digest))) as *mut u8)) as *mut core::ffi::c_void), (((((((((((&raw mut (*((*(pce_sps_data)).result)).auth_iv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    _byte_stream_to_net_words((((&raw mut (bytecount32))) as *mut u32), (((((&raw mut (*((*(pce_sps_data)).result)).auth_byte_count)) as *mut u32)) as *mut u8), (((8 as i32)) as u32));
    if (_qce_unlock_other_pipes(pce_dev, req_info)) != 0 {
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (((&raw mut (digest))) as *mut u8), (((((&raw mut (bytecount32))) as *mut u32)) as *mut u8), ((6 as i32)).wrapping_neg());
        return ((6 as i32)).wrapping_neg();
    }
    result_dump_status = __fswab32((*((*(pce_sps_data)).result)).status);
    (*((*(pce_sps_data)).result)).status = (0 as u32);
    if (((result_dump_status) & ((((1064961 as i32)) as u32)))) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: sha operation error. Status %x\n\0".as_ptr()) as *const u8), ((b"_sha_complete\0".as_ptr()) as *const u8), result_dump_status) };
        result_status = ((6 as i32)).wrapping_neg();
    } else {
        if ((*(pce_sps_data)).consumer_status) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: sha sps operation error. sps status %x\n\0".as_ptr()) as *const u8), ((b"_sha_complete\0".as_ptr()) as *const u8), (*(pce_sps_data)).consumer_status) };
            result_status = ((6 as i32)).wrapping_neg();
        }
    }
    if (!((atomic_read((((((&raw mut (*(preq_info)).in_use)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { {
}
_printk(((b"\x013QCE50: %s: request information %d already done\n\0".as_ptr()) as *const u8), ((b"_sha_complete\0".as_ptr()) as *const u8), req_info) };
        return ((6 as i32)).wrapping_neg();
    }
    qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
    ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (((&raw mut (digest))) as *mut u8), (((((&raw mut (bytecount32))) as *mut u32)) as *mut u8), result_status);
    return (0 as i32);
}

// source line 2618
unsafe extern "C" fn _f9_complete(mut pce_dev: *mut qce_device, mut req_info: i32) -> i32 {
    let mut mac_i: u32 = 0 as u32;
    let mut result_status: i32 = (0 as i32);
    let mut result_dump_status: u32 = 0 as u32;
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut qce_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>::None);
    let mut areq: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    qce_callback = (*(preq_info)).qce_cb;
    areq = (*(preq_info)).areq;
    dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_src, (((*(preq_info)).ota_size) as u64), (((1 as i32)) as u32), (0 as u64));
    _byte_stream_to_net_words((((&raw mut (mac_i))) as *mut u32), (((((((((&raw mut (*((*(pce_sps_data)).result)).auth_iv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8), (((4 as i32)) as u32));
    if (_qce_unlock_other_pipes(pce_dev, req_info)) != 0 {
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(areq, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((6 as i32)).wrapping_neg());
        return ((6 as i32)).wrapping_neg();
    }
    result_dump_status = __fswab32((*((*(pce_sps_data)).result)).status);
    (*((*(pce_sps_data)).result)).status = (0 as u32);
    if (((result_dump_status) & ((((1064961 as i32)) as u32)))) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: f9 operation error. Status %x\n\0".as_ptr()) as *const u8), ((b"_f9_complete\0".as_ptr()) as *const u8), result_dump_status) };
        result_status = ((6 as i32)).wrapping_neg();
    } else {
        if ((((*(pce_sps_data)).consumer_status) | ((*(pce_sps_data)).producer_status))) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: f9 sps operation error. sps status %x %x\n\0".as_ptr()) as *const u8), ((b"_f9_complete\0".as_ptr()) as *const u8), (*(pce_sps_data)).consumer_status, (*(pce_sps_data)).producer_status) };
            result_status = ((6 as i32)).wrapping_neg();
        }
    }
    qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
    ((qce_callback).unwrap_unchecked())(areq, (((((&raw mut (mac_i))) as *mut u32)) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), result_status);
    return (0 as i32);
}

// source line 2663
unsafe extern "C" fn _ablk_cipher_complete(mut pce_dev: *mut qce_device, mut req_info: i32) -> i32 {
    let mut areq: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut iv: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut result_status: i32 = (0 as i32);
    let mut result_dump_status: u32 = 0 as u32;
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut qce_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>::None);
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    qce_callback = (*(preq_info)).qce_cb;
    areq = (((*(preq_info)).areq) as *mut skcipher_request);
    if (!(is_offload_op((((*(preq_info)).offload_op) as i32)))) {
        if (((*(areq)).src) != ((*(areq)).dst)) {
            qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
        }
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
    }
    if (_qce_unlock_other_pipes(pce_dev, req_info)) != 0 {
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((6 as i32)).wrapping_neg());
        return ((6 as i32)).wrapping_neg();
    }
    result_dump_status = __fswab32((*((*(pce_sps_data)).result)).status);
    (*((*(pce_sps_data)).result)).status = (0 as u32);
    if (!(is_offload_op((((*(preq_info)).offload_op) as i32)))) {
        if (((result_dump_status) & ((((1064961 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: ablk_cipher operation error. Status %x\n\0".as_ptr()) as *const u8), ((b"_ablk_cipher_complete\0".as_ptr()) as *const u8), result_dump_status) };
            result_status = ((6 as i32)).wrapping_neg();
        }
    }
    if ((((*(pce_sps_data)).consumer_status) | ((*(pce_sps_data)).producer_status))) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: ablk_cipher sps operation error. sps status %x %x\n\0".as_ptr()) as *const u8), ((b"_ablk_cipher_complete\0".as_ptr()) as *const u8), (*(pce_sps_data)).consumer_status, (*(pce_sps_data)).producer_status) };
        result_status = ((6 as i32)).wrapping_neg();
    }
    if (((*(preq_info)).mode) == ((((1 as i32)) as u32))) {
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (((*(pce_sps_data)).consumer_status) | (result_status)));
    } else {
        if ((((*(pce_dev)).ce_bam_info).minor_version) == ((0 as u32))) {
            if (((*(preq_info)).mode) == ((0 as u32))) {
                if (((*(preq_info)).dir) == ((1 as i32))) {
                    memcpy((((((&raw mut (iv))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(preq_info)).dec_iv)) as *mut u8)) as *const core::ffi::c_void), (16u64));
                } else {
                    memcpy((((((&raw mut (iv))) as *mut u8)) as *mut core::ffi::c_void), ((((((((((sg_virt((*(areq)).src)) as *mut u8).wrapping_offset(((*((*(areq)).src)).length) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as i32)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut u8)) as *const core::ffi::c_void), (16u64));
                }
            }
            if (((((*(preq_info)).mode) == ((((2 as i32)) as u32)))) || ((((*(preq_info)).mode) == ((((3 as i32)) as u32))))) {
                let mut num_blk: u32 = (0 as u32);
                let mut cntr_iv3: u32 = (0 as u32);
                let mut cntr_iv64: u64 = (0 as u64);
                let mut b: *mut u8 = (((((&raw mut (cntr_iv3))) as *mut u32)) as *mut u8);
                memcpy((((((&raw mut (iv))) as *mut u8)) as *mut core::ffi::c_void), (((*(areq)).iv) as *const core::ffi::c_void), (16u64));
                if (((*(preq_info)).mode) != ((((3 as i32)) as u32))) {
                    num_blk = { let __a: u32 = (*(areq)).cryptlen; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                } else {
                    num_blk = (((1 as i32)) as u32);
                }
                cntr_iv3 = (((((((((((((((*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((12 as i32)) as isize)))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))) | ((((((((((*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((13 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)))) | ((((((((((*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((14 as i32)) as isize)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32)))) | ((((((((*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((15 as i32)) as isize)))) as i32)) & ((255 as i32)))) as u32)));
                cntr_iv64 = { let __a: u64 = ((((((cntr_iv3) as u64)) & ((4294967295 as u64)))).wrapping_add(((num_blk) as u64))); let __b: u64 = (4294967296 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                cntr_iv3 = ((((cntr_iv64) & ((((4294967295 as u32)) as u64)))) as u32);
                (*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) = (*(b));
                (*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((14 as i32)) as isize))) = (*((b).wrapping_offset(((1 as i32)) as isize)));
                (*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) = (*((b).wrapping_offset(((2 as i32)) as isize)));
                (*(((((&raw mut (iv))) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) = (*((b).wrapping_offset(((3 as i32)) as isize)));
            }
        } else {
            memcpy((((((&raw mut (iv))) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*((*(pce_sps_data)).result)).encr_cntr_iv)) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (16u64));
        }
        if (!((atomic_read((((((&raw mut (*(preq_info)).in_use)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { {
}
_printk(((b"\x013QCE50: %s: request information %d already done\n\0".as_ptr()) as *const u8), ((b"_ablk_cipher_complete\0".as_ptr()) as *const u8), req_info) };
            return ((6 as i32)).wrapping_neg();
        }
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (((&raw mut (iv))) as *mut u8), result_status);
    }
    return (0 as i32);
}

// source line 2773
unsafe extern "C" fn _f8_complete(mut pce_dev: *mut qce_device, mut req_info: i32) -> i32 {
    let mut result_status: i32 = (0 as i32);
    let mut result_dump_status: u32 = 0 as u32;
    let mut result_dump_status2: u32 = 0 as u32;
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut qce_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>::None);
    let mut areq: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    qce_callback = (*(preq_info)).qce_cb;
    areq = (*(preq_info)).areq;
    if ((*(preq_info)).phy_ota_dst) != 0 {
        dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_dst, (((*(preq_info)).ota_size) as u64), (((2 as i32)) as u32), (0 as u64));
    }
    if ((*(preq_info)).phy_ota_src) != 0 {
        dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_src, (((*(preq_info)).ota_size) as u64), (((if ((*(preq_info)).phy_ota_dst) != 0 { (1 as i32) } else { (0 as i32) })) as u32), (0 as u64));
    }
    if (_qce_unlock_other_pipes(pce_dev, req_info)) != 0 {
        qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
        ((qce_callback).unwrap_unchecked())(areq, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((6 as i32)).wrapping_neg());
        return ((6 as i32)).wrapping_neg();
    }
    result_dump_status = __fswab32((*((*(pce_sps_data)).result)).status);
    result_dump_status2 = __fswab32((*((*(pce_sps_data)).result)).status2);
    if (((result_dump_status) & ((((1064961 as i32)) as u32)))) != 0 {
        { {
}
_printk(((b"\x013QCE50: %s: f8 oper error. Dump Sta %x Sta2 %x req %d\n\0".as_ptr()) as *const u8), ((b"_f8_complete\0".as_ptr()) as *const u8), result_dump_status, result_dump_status2, req_info) };
        result_status = ((6 as i32)).wrapping_neg();
    } else {
        if ((((*(pce_sps_data)).consumer_status) | ((*(pce_sps_data)).producer_status))) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: f8 sps operation error. sps status %x %x\n\0".as_ptr()) as *const u8), ((b"_f8_complete\0".as_ptr()) as *const u8), (*(pce_sps_data)).consumer_status, (*(pce_sps_data)).producer_status) };
            result_status = ((6 as i32)).wrapping_neg();
        }
    }
    (*((*(pce_sps_data)).result)).status = (0 as u32);
    (*((*(pce_sps_data)).result)).status2 = (0 as u32);
    qce_free_req_info(pce_dev, req_info, ((1 as i32)) != 0);
    ((qce_callback).unwrap_unchecked())(areq, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), result_status);
    return (0 as i32);
}

// source line 2823
unsafe extern "C" fn _qce_sps_iovec_count_init(mut pce_dev: *mut qce_device, mut req_info: i32) {
    let mut pce_sps_data: *mut ce_sps_data = (((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).ce_sps)) as *mut ce_sps_data);
    ((*(pce_sps_data)).in_transfer).iovec_count = (0 as u32);
    ((*(pce_sps_data)).out_transfer).iovec_count = (0 as u32);
}

// source line 2831
unsafe extern "C" fn _qce_set_flag(mut sps_bam_pipe: *mut sps_transfer, mut flag: u32) {
    let mut iovec: *mut sps_iovec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_iovec);
    if (((*(sps_bam_pipe)).iovec_count) == ((0 as u32))) {
        return;
    }
    iovec = ((*(sps_bam_pipe)).iovec).wrapping_offset(((((*(sps_bam_pipe)).iovec_count).wrapping_sub((((1 as i32)) as u32)))) as isize);
    { let __bp = ((iovec) as *mut sps_iovec); let __old = sps_iovec::__bf_get_flags(__bp as *const sps_iovec); let __nv = (__old | (flag)); sps_iovec::__bf_set_flags(__bp, __nv); __nv };
}

// source line 2841
unsafe extern "C" fn _qce_sps_add_data(mut paddr: u64, mut len: u32, mut sps_bam_pipe: *mut sps_transfer) -> i32 {
    let mut iovec: *mut sps_iovec = ((*(sps_bam_pipe)).iovec).wrapping_offset(((*(sps_bam_pipe)).iovec_count) as isize);
    let mut data_cnt: u32 = 0 as u32;
    '__kf_loop_1: while ((len) > ((0 as u32))) {
        if (((*(sps_bam_pipe)).iovec_count) == ((((512 as i32)) as u32))) {
            { {
}
_printk(((b"\x013QCE50: %s: Num of descrptor %d exceed max (%d)\n\0".as_ptr()) as *const u8), ((b"_qce_sps_add_data\0".as_ptr()) as *const u8), (*(sps_bam_pipe)).iovec_count, (((512 as i32)) as u32)) };
            return ((12 as i32)).wrapping_neg();
        }
        if ((len) > ((((32704 as i32)) as u32))) {
            data_cnt = (((32704 as i32)) as u32);
        } else {
            data_cnt = len;
        }
        sps_iovec::__bf_set_size(((iovec) as *mut sps_iovec), data_cnt);
        (*(iovec)).addr = ((((paddr) & ((((4294967295 as u32)) as u64)))) as u32);
        sps_iovec::__bf_set_flags(((iovec) as *mut sps_iovec), ((((((paddr) & ((64424509440 as u64)))) >> (((32 as i32)) as u32))) as u32));
        { let __lp = ((&raw mut (*(sps_bam_pipe)).iovec_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __old = iovec; let __nv = (__old).wrapping_offset(1); iovec = __nv; __old };
        { let __old = paddr; let __nv = __old.wrapping_add(((data_cnt) as u64)); paddr = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_sub(data_cnt); len = __nv; __nv };
    }
    return (0 as i32);
}

// source line 2870
unsafe extern "C" fn _qce_sps_add_sg_data(mut pce_dev: *mut qce_device, mut sg_src: *mut scatterlist, mut nbytes: u32, mut sps_bam_pipe: *mut sps_transfer) -> i32 {
    let mut data_cnt: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut addr: u64 = 0 as u64;
    let mut iovec: *mut sps_iovec = ((*(sps_bam_pipe)).iovec).wrapping_offset(((*(sps_bam_pipe)).iovec_count) as isize);
    '__kf_loop_1: while ((((nbytes) > ((0 as u32)))) && (!(sg_src).is_null())) {
        len = { let mut __UNIQUE_ID_x__589: u32 = nbytes;
let mut __UNIQUE_ID_y__590: u32 = (*(sg_src)).dma_length;
{
    {
    }
}
(if ((__UNIQUE_ID_x__589) < (__UNIQUE_ID_y__590)) { __UNIQUE_ID_x__589 } else { __UNIQUE_ID_y__590 }) };
        { let __old = nbytes; let __nv = __old.wrapping_sub(len); nbytes = __nv; __nv };
        addr = (*(sg_src)).dma_address;
        if ((((*(pce_dev)).ce_bam_info).minor_version) == ((0 as u32))) {
            len = ((((len).wrapping_add(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32)).wrapping_sub((((1 as i32)) as u32)))))));
        }
        '__kf_loop_2: while ((len) > ((0 as u32))) {
            if (((*(sps_bam_pipe)).iovec_count) == ((((512 as i32)) as u32))) {
                { {
}
_printk(((b"\x013QCE50: %s: Num of descrptor %d exceed max (%d)\n\0".as_ptr()) as *const u8), ((b"_qce_sps_add_sg_data\0".as_ptr()) as *const u8), (*(sps_bam_pipe)).iovec_count, (((512 as i32)) as u32)) };
                return ((12 as i32)).wrapping_neg();
            }
            if ((len) > ((((32704 as i32)) as u32))) {
                data_cnt = (((32704 as i32)) as u32);
                sps_iovec::__bf_set_size(((iovec) as *mut sps_iovec), data_cnt);
                (*(iovec)).addr = ((((addr) & ((((4294967295 as u32)) as u64)))) as u32);
                sps_iovec::__bf_set_flags(((iovec) as *mut sps_iovec), ((((((addr) & ((64424509440 as u64)))) >> (((32 as i32)) as u32))) as u32));
            } else {
                data_cnt = len;
                sps_iovec::__bf_set_size(((iovec) as *mut sps_iovec), data_cnt);
                (*(iovec)).addr = ((((addr) & ((((4294967295 as u32)) as u64)))) as u32);
                sps_iovec::__bf_set_flags(((iovec) as *mut sps_iovec), ((((((addr) & ((64424509440 as u64)))) >> (((32 as i32)) as u32))) as u32));
            }
            { let __old = iovec; let __nv = (__old).wrapping_offset(1); iovec = __nv; __old };
            { let __lp = ((&raw mut (*(sps_bam_pipe)).iovec_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __old = addr; let __nv = __old.wrapping_add(((data_cnt) as u64)); addr = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_sub(data_cnt); len = __nv; __nv };
        }
        sg_src = sg_next(sg_src);
    }
    return (0 as i32);
}

// source line 2913
unsafe extern "C" fn _qce_sps_add_sg_data_off(mut pce_dev: *mut qce_device, mut sg_src: *mut scatterlist, mut nbytes: u32, mut off: u32, mut sps_bam_pipe: *mut sps_transfer) -> i32 {
    let mut data_cnt: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut addr: u64 = 0 as u64;
    let mut iovec: *mut sps_iovec = ((*(sps_bam_pipe)).iovec).wrapping_offset(((*(sps_bam_pipe)).iovec_count) as isize);
    let mut res_within_sg: u32 = 0 as u32;
    if (!(!(sg_src).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    res_within_sg = (*(sg_src)).dma_length;
    '__kf_loop_1: while ((off) > ((0 as u32))) {
        if (!(!(sg_src).is_null())) {
            { {
}
_printk(((b"\x013QCE50: %s: broken sg list off %d nbytes %d\n\0".as_ptr()) as *const u8), ((b"_qce_sps_add_sg_data_off\0".as_ptr()) as *const u8), off, nbytes) };
            return ((2 as i32)).wrapping_neg();
        }
        len = (*(sg_src)).dma_length;
        if ((off) < (len)) {
            res_within_sg = ((len).wrapping_sub(off));
            break '__kf_loop_1;
        }
        { let __old = off; let __nv = __old.wrapping_sub(len); off = __nv; __nv };
        sg_src = sg_next(sg_src);
        if !(sg_src).is_null() {
            res_within_sg = (*(sg_src)).dma_length;
        }
    }
    '__kf_loop_2: while ((((nbytes) > ((0 as u32)))) && (!(sg_src).is_null())) {
        len = { let mut __UNIQUE_ID_x__592: u32 = nbytes;
let mut __UNIQUE_ID_y__593: u32 = res_within_sg;
{
    {
    }
}
(if ((__UNIQUE_ID_x__592) < (__UNIQUE_ID_y__593)) { __UNIQUE_ID_x__592 } else { __UNIQUE_ID_y__593 }) };
        { let __old = nbytes; let __nv = __old.wrapping_sub(len); nbytes = __nv; __nv };
        addr = (((*(sg_src)).dma_address).wrapping_add(((off) as u64)));
        if ((((*(pce_dev)).ce_bam_info).minor_version) == ((0 as u32))) {
            len = ((((len).wrapping_add(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32)).wrapping_sub((((1 as i32)) as u32)))))));
        }
        '__kf_loop_3: while ((len) > ((0 as u32))) {
            if (((*(sps_bam_pipe)).iovec_count) == ((((512 as i32)) as u32))) {
                { {
}
_printk(((b"\x013QCE50: %s: Num of descrptor %d exceed max (%d)\n\0".as_ptr()) as *const u8), ((b"_qce_sps_add_sg_data_off\0".as_ptr()) as *const u8), (*(sps_bam_pipe)).iovec_count, (((512 as i32)) as u32)) };
                return ((12 as i32)).wrapping_neg();
            }
            if ((len) > ((((32704 as i32)) as u32))) {
                data_cnt = (((32704 as i32)) as u32);
                sps_iovec::__bf_set_size(((iovec) as *mut sps_iovec), data_cnt);
                (*(iovec)).addr = ((((addr) & ((((4294967295 as u32)) as u64)))) as u32);
                sps_iovec::__bf_set_flags(((iovec) as *mut sps_iovec), ((((((addr) & ((64424509440 as u64)))) >> (((32 as i32)) as u32))) as u32));
            } else {
                data_cnt = len;
                sps_iovec::__bf_set_size(((iovec) as *mut sps_iovec), data_cnt);
                (*(iovec)).addr = ((((addr) & ((((4294967295 as u32)) as u64)))) as u32);
                sps_iovec::__bf_set_flags(((iovec) as *mut sps_iovec), ((((((addr) & ((64424509440 as u64)))) >> (((32 as i32)) as u32))) as u32));
            }
            { let __old = iovec; let __nv = (__old).wrapping_offset(1); iovec = __nv; __old };
            { let __lp = ((&raw mut (*(sps_bam_pipe)).iovec_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __old = addr; let __nv = __old.wrapping_add(((data_cnt) as u64)); addr = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_sub(data_cnt); len = __nv; __nv };
        }
        if (nbytes) != 0 {
            sg_src = sg_next(sg_src);
            if (!(!(sg_src).is_null())) {
                { {
}
_printk(((b"\x013QCE50: %s: more data bytes %d\n\0".as_ptr()) as *const u8), ((b"_qce_sps_add_sg_data_off\0".as_ptr()) as *const u8), nbytes) };
                return ((12 as i32)).wrapping_neg();
            }
            res_within_sg = (*(sg_src)).dma_length;
            off = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 2985
unsafe extern "C" fn _qce_sps_add_cmd(mut pce_dev: *mut qce_device, mut flag: u32, mut cmdptr: *mut qce_cmdlist_info, mut sps_bam_pipe: *mut sps_transfer) -> i32 {
    let mut paddr: u64 = (((*(pce_dev)).coh_pmem).wrapping_add((((*(cmdptr)).cmdlist).wrapping_sub((((*(pce_dev)).coh_vmem) as u64)))));
    let mut iovec: *mut sps_iovec = ((*(sps_bam_pipe)).iovec).wrapping_offset(((*(sps_bam_pipe)).iovec_count) as isize);
    sps_iovec::__bf_set_size(((iovec) as *mut sps_iovec), (((*(cmdptr)).size) as u32));
    (*(iovec)).addr = ((((paddr) & ((((4294967295 as u32)) as u64)))) as u32);
    sps_iovec::__bf_set_flags(((iovec) as *mut sps_iovec), ((((((((((paddr) & ((64424509440 as u64)))) >> (((32 as i32)) as u32))) | ((((2048 as i32)) as u64)))) | (((flag) as u64)))) as u32));
    { let __lp = ((&raw mut (*(sps_bam_pipe)).iovec_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((*(sps_bam_pipe)).iovec_count) >= ((((512 as i32)) as u32))) {
        { {
}
_printk(((b"\x013QCE50: %s: Num of descrptor %d exceed max (%d)\n\0".as_ptr()) as *const u8), ((b"_qce_sps_add_cmd\0".as_ptr()) as *const u8), (*(sps_bam_pipe)).iovec_count, (((512 as i32)) as u32)) };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3004
unsafe extern "C" fn _qce_sps_transfer(mut pce_dev: *mut qce_device, mut req_info: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut op: u16 = 0 as u16;
    '__lbl_ret: {
        rc = (0 as i32);
        op = ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).offload_op) as u16);
        pce_sps_data = (((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).ce_sps)) as *mut ce_sps_data);
        ((*(pce_sps_data)).out_transfer).user = (((((((3735879680 as u32)) | (((req_info) as u32)))) as u64)) as *mut core::ffi::c_void);
        ((*(pce_sps_data)).in_transfer).user = (((((((3735879680 as u32)) | (((req_info) as u32)))) as u64)) as *mut core::ffi::c_void);
        _qce_dump_descr_fifos_dbg(pce_dev, req_info);
        if (((*(pce_sps_data)).in_transfer).iovec_count) != 0 {
            rc = sps_transfer(((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QCE50: %s: sps_xfr() fail (cons pipe=0x%lx) rc = %d\n\0".as_ptr()) as *const u8), ((b"_qce_sps_transfer\0".as_ptr()) as *const u8), ((((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe) as u64), rc) };
                break '__lbl_ret;
            }
        }
        rc = sps_transfer(((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: sps_xfr() fail (producer pipe=0x%lx) rc = %d\n\0".as_ptr()) as *const u8), ((b"_qce_sps_transfer\0".as_ptr()) as *const u8), ((((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe) as u64), rc) };
        }
    } // label: ret
    return rc;
    0 as i32
}

// source line 3060
unsafe extern "C" fn qce_sps_init_ep_conn(mut pce_dev: *mut qce_device, mut ep: *mut qce_sps_ep_conn_data, mut index: i32, mut is_producer: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sps_pipe_info: *mut sps_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_pipe);
    let mut sps_connect_info: *mut sps_connect = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_connect);
    let mut sps_event: *mut sps_register_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_register_event);
    '__lbl_out: {
        '__lbl_get_config_err: {
            '__lbl_sps_connect_err: {
                rc = (0 as i32);
                sps_connect_info = (((&raw mut (*(ep)).connect)) as *mut sps_connect);
                sps_event = (((&raw mut (*(ep)).event)) as *mut sps_register_event);
                sps_pipe_info = sps_alloc_endpoint();
                if (!(!(sps_pipe_info).is_null())) {
                    { {
}
_printk(((b"\x013QCE50: %s: sps_alloc_endpoint() failed!!! is_producer=%d\n\0".as_ptr()) as *const u8), ((b"qce_sps_init_ep_conn\0".as_ptr()) as *const u8), ((is_producer) as i32)) };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                (*(ep)).pipe = sps_pipe_info;
                rc = sps_get_config(sps_pipe_info, sps_connect_info);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013QCE50: %s: sps_get_config() fail pipe_handle=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_init_ep_conn\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
                    break '__lbl_get_config_err;
                }
                if is_producer {
                    (*(sps_connect_info)).source = ((*(pce_dev)).ce_bam_info).bam_handle;
                    (*(sps_connect_info)).destination = (9223372036854775807 as u64);
                    (*(sps_connect_info)).mode = (0 as u32);
                    (*(sps_connect_info)).options = (536870913 as u32);
                } else {
                    (*(sps_connect_info)).source = (9223372036854775807 as u64);
                    (*(sps_connect_info)).destination = ((*(pce_dev)).ce_bam_info).bam_handle;
                    (*(sps_connect_info)).mode = (((1 as i32)) as u32);
                    (*(sps_connect_info)).options = (536870912 as u32);
                }
                (*(sps_connect_info)).src_pipe_index = (*((((&raw mut ((*(pce_dev)).ce_bam_info).src_pipe_index)) as *mut u32)).wrapping_offset((index) as isize));
                (*(sps_connect_info)).dest_pipe_index = (*((((&raw mut ((*(pce_dev)).ce_bam_info).dest_pipe_index)) as *mut u32)).wrapping_offset((index) as isize));
                (*(sps_connect_info)).lock_group = (*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((index) as isize));
                (*(sps_connect_info)).event_thresh = (((16 as i32)) as u32);
                ((*(sps_connect_info)).desc).size = (((36864 as u64)) as u32);
                if ((((*(sps_connect_info)).desc).size) > ((((65520 as i32)) as u32))) {
                    ((*(sps_connect_info)).desc).size = (((65520 as i32)) as u32);
                }
                ((*(sps_connect_info)).desc).base = dma_alloc_coherent((*(pce_dev)).pdev, ((((*(sps_connect_info)).desc).size) as u64), (((&raw mut ((*(sps_connect_info)).desc).phys_base)) as *mut u64), (3520 as u32));
                if ((((*(sps_connect_info)).desc).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    rc = ((12 as i32)).wrapping_neg();
                    { {
}
_printk(((b"\x013QCE50: %s: Can not allocate coherent memory for sps data\n\0".as_ptr()) as *const u8), ((b"qce_sps_init_ep_conn\0".as_ptr()) as *const u8)) };
                    break '__lbl_get_config_err;
                }
                rc = sps_connect(sps_pipe_info, sps_connect_info);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013QCE50: %s: sps_connect() fail pipe_handle=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_init_ep_conn\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
                    break '__lbl_sps_connect_err;
                }
                (*(sps_event)).mode = (0 as u32);
                (*(sps_event)).xfer_done = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
                (*(sps_event)).user = ((pce_dev) as *mut core::ffi::c_void);
                if is_producer {
                    (*(sps_event)).options = (33 as u32);
                    (*(sps_event)).callback = Some(_sps_producer_callback);
                    rc = sps_register_event((*(ep)).pipe, sps_event);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QCE50: %s: Producer callback registration failed rc=%d\n\0".as_ptr()) as *const u8), ((b"qce_sps_init_ep_conn\0".as_ptr()) as *const u8), rc) };
                        break '__lbl_sps_connect_err;
                    }
                } else {
                    (*(sps_event)).options = (32 as u32);
                    (*(sps_event)).callback = (Option::<unsafe extern "C" fn(*mut sps_event_notify)>::None);
                }
                (0 as i32);
                break '__lbl_out;
            } // label: sps_connect_err
            dma_free_coherent((*(pce_dev)).pdev, ((((*(sps_connect_info)).desc).size) as u64), ((*(sps_connect_info)).desc).base, ((*(sps_connect_info)).desc).phys_base);
        } // label: get_config_err
        sps_free_endpoint(sps_pipe_info);
    } // label: out
    return rc;
    0 as i32
}

// source line 3202
unsafe extern "C" fn qce_sps_exit_ep_conn(mut pce_dev: *mut qce_device, mut ep: *mut qce_sps_ep_conn_data) {
    let mut sps_pipe_info: *mut sps_pipe = (*(ep)).pipe;
    let mut sps_connect_info: *mut sps_connect = (((&raw mut (*(ep)).connect)) as *mut sps_connect);
    sps_disconnect(sps_pipe_info);
    dma_free_coherent((*(pce_dev)).pdev, ((((*(sps_connect_info)).desc).size) as u64), ((*(sps_connect_info)).desc).base, ((*(sps_connect_info)).desc).phys_base);
    sps_free_endpoint(sps_pipe_info);
}

// source line 3216
unsafe extern "C" fn qce_sps_release_bam(mut pce_dev: *mut qce_device) {
    let mut pbam: *mut bam_registration_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bam_registration_info);
    '__lbl_ret: {
        mutex_lock((((&raw mut (bam_register_lock))) as *mut mutex));
        pbam = (*(pce_dev)).pbam;
        if ((pbam) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut bam_registration_info))) {
            break '__lbl_ret;
        }
        { let __lp = ((&raw mut (*(pbam)).cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*(pbam)).cnt) > ((0 as u32))) {
            break '__lbl_ret;
        }
        if (((*(pce_dev)).ce_bam_info).bam_handle) != 0 {
            sps_deregister_bam_device(((*(pce_dev)).ce_bam_info).bam_handle);
            (0 as i32);
            ((*(pce_dev)).ce_bam_info).bam_handle = (0 as u64);
        }
        iounmap((((*(pbam)).bam_iobase) as *mut core::ffi::c_void));
        (0 as i32);
        list_del((((&raw mut (*(pbam)).qlist)) as *mut list_head));
        kfree(((pbam) as *const core::ffi::c_void));
    } // label: ret
    (*(pce_dev)).pbam = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bam_registration_info);
    mutex_unlock((((&raw mut (bam_register_lock))) as *mut mutex));
}

// source line 3246
unsafe extern "C" fn qce_sps_get_bam(mut pce_dev: *mut qce_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bam: sps_bam_props = core::mem::zeroed::<sps_bam_props>();
    let mut pbam: *mut bam_registration_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bam_registration_info);
    let mut p: *mut bam_registration_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bam_registration_info);
    let mut bam_cfg: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ret: {
        rc = (0 as i32);
        bam = { let mut __init: sps_bam_props = core::mem::zeroed();
__init.options = (0 as u32);
__init };
        pbam = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bam_registration_info);
        bam_cfg = (0 as u32);
        mutex_lock((((&raw mut (bam_register_lock))) as *mut mutex));
        {
            p = { {
}
((((((((*((((&raw mut (qce50_bam_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut bam_registration_info) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut bam_registration_info = { {
}
(((((((((*(p)).qlist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut bam_registration_info) }; p = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(p)).qlist)) as *mut list_head)) as *const list_head), (((((&raw mut (qce50_bam_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(p)).bam_mem) == ((*(pce_dev)).bam_mem)) {
                    pbam = p;
                    break '__kf_loop_1;
                }
            }
        }
        if !(pbam).is_null() {
            (0 as i32);
            { let __lp = ((&raw mut (*(pbam)).cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ((*(pce_dev)).ce_bam_info).bam_handle = (*(pbam)).handle;
            ((*(pce_dev)).ce_bam_info).bam_mem = (*(pbam)).bam_mem;
            ((*(pce_dev)).ce_bam_info).bam_iobase = (*(pbam)).bam_iobase;
            (*(pce_dev)).pbam = pbam;
            (*(pce_dev)).support_cmd_dscr = (*(pbam)).support_cmd_dscr;
            break '__lbl_ret;
        }
        pbam = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut bam_registration_info);
        if (!(!(pbam).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        (*(pbam)).cnt = (((1 as i32)) as u32);
        (*(pbam)).bam_mem = (*(pce_dev)).bam_mem;
        (*(pbam)).bam_iobase = __ioremap_prot((((*(pce_dev)).bam_mem) as u64), (((*(pce_dev)).bam_mem_size) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
        if (!(!((*(pbam)).bam_iobase).is_null())) {
            kfree(((pbam) as *const core::ffi::c_void));
            rc = ((12 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013QCE50: %s: Can not map BAM io memory\n\0".as_ptr()) as *const u8), ((b"qce_sps_get_bam\0".as_ptr()) as *const u8)) };
            break '__lbl_ret;
        }
        ((*(pce_dev)).ce_bam_info).bam_mem = (*(pbam)).bam_mem;
        ((*(pce_dev)).ce_bam_info).bam_iobase = (*(pbam)).bam_iobase;
        (*(pbam)).handle = (0 as u64);
        (0 as i32);
        bam_cfg = readl_relaxed((((((((*(pce_dev)).ce_bam_info).bam_iobase) as *mut u8).wrapping_offset(((124 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        (*(pbam)).support_cmd_dscr = ((if (((bam_cfg) & ((((134217728 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        if (!((*(pbam)).support_cmd_dscr)) {
            { {
}
_printk(((b"\x016QCE50: %s: qce50 don't support command descriptor. bam_cfg%x\n\0".as_ptr()) as *const u8), ((b"qce_sps_get_bam\0".as_ptr()) as *const u8), bam_cfg) };
            (*(pce_dev)).no_get_around = ((0 as i32)) != 0;
        }
        (*(pce_dev)).support_cmd_dscr = (*(pbam)).support_cmd_dscr;
        (bam).phys_addr = ((((*(pce_dev)).ce_bam_info).bam_mem) as u64);
        (bam).virt_addr = ((*(pce_dev)).ce_bam_info).bam_iobase;
        (bam).event_threshold = (((16 as i32)) as u32);
        (bam).summing_threshold = (((64 as i32)) as u32);
        (bam).irq = ((*(pce_dev)).ce_bam_info).bam_irq;
        if (((!((*(pce_dev)).support_cmd_dscr))) || (((*(pce_dev)).is_shared) != 0)) {
            (bam).manage = (((1 as u64)) as u32);
        } else {
            (bam).manage = (0 as u32);
        }
        (bam).ee = ((*(pce_dev)).ce_bam_info).bam_ee;
        (bam).ipc_loglevel = (((2 as i32)) as u32);
        { let __lp = ((&raw mut (bam).options)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as u64)) as u32))); *__lp = __nv; __nv };
        (0 as i32);
        (0 as i32);
        rc = sps_register_bam_device((((((&raw mut (bam))) as *mut sps_bam_props)) as *const sps_bam_props), (((&raw mut (*(pbam)).handle)) as *mut u64));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013QCE50: %s: sps_register_bam_device() failed! err=%d\n\0".as_ptr()) as *const u8), ((b"qce_sps_get_bam\0".as_ptr()) as *const u8), rc) };
            rc = ((5 as i32)).wrapping_neg();
            iounmap((((*(pbam)).bam_iobase) as *mut core::ffi::c_void));
            kfree(((pbam) as *const core::ffi::c_void));
            break '__lbl_ret;
        }
        (*(pce_dev)).pbam = pbam;
        list_add_tail((((&raw mut (*(pbam)).qlist)) as *mut list_head), (((&raw mut (qce50_bam_list))) as *mut list_head));
        ((*(pce_dev)).ce_bam_info).bam_handle = (*(pbam)).handle;
    } // label: ret
    mutex_unlock((((&raw mut (bam_register_lock))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3370
unsafe extern "C" fn qce_sps_init(mut pce_dev: *mut qce_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_sps_connect_producer_err: {
        '__lbl_sps_connect_consumer_err: {
            rc = (0 as i32);
            i = (0 as i32);
            rc = qce_sps_get_bam(pce_dev);
            if (rc) != 0 {
                return rc;
            }
            (0 as i32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                    if ((((i) == ((0 as i32)))) && ((!((*(pce_dev)).kernel_pipes_support)))) {
                        continue '__kf_loop_1;
                    } else {
                        if ((((i) > ((0 as i32)))) && ((!((*(pce_dev)).offload_pipes_support)))) {
                            break '__kf_loop_1;
                        }
                    }
                    if (!(((*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                        continue '__kf_loop_1;
                    }
                    rc = qce_sps_init_ep_conn(pce_dev, (((((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))) as *mut qce_sps_ep_conn_data), i, ((1 as i32)) != 0);
                    if (rc) != 0 {
                        break '__lbl_sps_connect_producer_err;
                    }
                    rc = qce_sps_init_ep_conn(pce_dev, (((((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))) as *mut qce_sps_ep_conn_data), i, ((0 as i32)) != 0);
                    if (rc) != 0 {
                        break '__lbl_sps_connect_consumer_err;
                    }
                }
            }
            { {
}
_printk(((b"\x016QCE50: %s:  QTI MSM CE-BAM at 0x%016llx irq %d\n\0".as_ptr()) as *const u8), ((b"qce_sps_init\0".as_ptr()) as *const u8), ((((*(pce_dev)).ce_bam_info).bam_mem) as u64), ((*(pce_dev)).ce_bam_info).bam_irq) };
            return rc;
        } // label: sps_connect_consumer_err
        qce_sps_exit_ep_conn(pce_dev, (((((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))) as *mut qce_sps_ep_conn_data));
    } // label: sps_connect_producer_err
    qce_sps_release_bam(pce_dev);
    return rc;
    0 as i32
}

// source line 3409
#[inline(always)]
unsafe extern "C" fn qce_alloc_req_info(mut pce_dev: *mut qce_device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut request_index: i32 = (((*(pce_dev)).ce_request_index) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = request_index; let __nv = (__old).wrapping_add(1); request_index = __nv; __old };
            if ((request_index) >= ((8 as i32))) {
                request_index = (0 as i32);
            }
            if (!((atomic_xchg((((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((request_index) as isize))).in_use)) as *mut atomic_t), (1 as i32))) != 0)) {
                (*(pce_dev)).ce_request_index = ((request_index) as u32);
                return request_index;
            }
        }
    }
    { {
}
_printk(((b"\x014QCE50: %s: pcedev %d no reqs available no_of_queued_req %d\n\0".as_ptr()) as *const u8), ((b"qce_alloc_req_info\0".as_ptr()) as *const u8), (*(pce_dev)).dev_no, atomic_read((((((&raw mut (*(pce_dev)).no_of_queued_req)) as *mut atomic_t)) as *const atomic_t))) };
    return ((16 as i32)).wrapping_neg();
}

// source line 3431
#[inline(always)]
unsafe extern "C" fn qce_free_req_info(mut pce_dev: *mut qce_device, mut req_info: i32, mut is_complete: bool) {
    ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).xfer_type = (((5 as i32)) as u32);
    if (atomic_xchg((((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).in_use)) as *mut atomic_t), (0 as i32))) != 0 {
        if ((((req_info) < ((8 as i32)))) && ((((is_complete) as i32)) != 0)) {
            atomic_dec((((&raw mut (*(pce_dev)).no_of_queued_req)) as *mut atomic_t));
        }
    } else {
        { {
}
_printk(((b"\x014QCE50: %s: request info %d free already\n\0".as_ptr()) as *const u8), ((b"qce_free_req_info\0".as_ptr()) as *const u8), req_info) };
    }
}

// source line 3443
unsafe extern "C" fn print_notify_debug(mut notify: *mut sps_event_notify) {
    let mut addr: u64 = ((((((((sps_iovec::__bf_get_flags((((&raw mut (((*(notify)).data).transfer).iovec)) as *const sps_iovec))) as u64)) & ((((15 as i32)) as u64)))) << (((32 as i32)) as u32))) | (((((((*(notify)).data).transfer).iovec).addr) as u64)));
    (0 as i32);
}

// source line 3455
unsafe extern "C" fn _qce_req_complete(mut pce_dev: *mut qce_device, mut req_info: u32) {
    let mut preq_info: *mut ce_request_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    match (((*(preq_info)).xfer_type) as i128) {
        1 => '__kf_sw_1: {
            _ablk_cipher_complete(pce_dev, ((req_info) as i32));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            _sha_complete(pce_dev, ((req_info) as i32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            _aead_complete(pce_dev, ((req_info) as i32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            _f8_complete(pce_dev, ((req_info) as i32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            _f9_complete(pce_dev, ((req_info) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qce_free_req_info(pce_dev, ((req_info) as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
    }
}

// source line 3483
unsafe extern "C" fn qce_multireq_timeout(mut data: *mut timer_list) {
    let mut pce_dev: *mut qce_device = { {
}
(((((((data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((67072 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qce_device) };
    let mut ret: i32 = (0 as i32);
    let mut last_seq: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    last_seq = atomic_read((((((&raw mut (*(pce_dev)).bunch_cmd_seq)) as *mut atomic_t)) as *const atomic_t));
    if ((((last_seq) == ((0 as i32)))) || (((last_seq) != (atomic_read((((((&raw mut (*(pce_dev)).last_intr_seq)) as *mut atomic_t)) as *const atomic_t)))))) {
        atomic_set((((&raw mut (*(pce_dev)).last_intr_seq)) as *mut atomic_t), last_seq);
        mod_timer((((&raw mut (*(pce_dev)).timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((5 as i32)) as u64))));
        return;
    }
    {
        {
            (1 as i32);
            flags = arch_local_irq_save();
        }
    }
    if (({ let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (0 as u64), (((2 as i32)) as u64), (((4u64)) as i32))) as u32);
__ret } }) != ((0 as u32))) {
        {
            {
                (1 as i32);
                {
                }
                arch_local_irq_restore(flags);
            }
        }
        mod_timer((((&raw mut (*(pce_dev)).timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((5 as i32)) as u64))));
        return;
    }
    ret = qce_dummy_req(pce_dev);
    if (ret) != 0 {
        { {
}
_printk(((b"\x014QCE50: %s: pcedev %d: Failed to insert dummy req\n\0".as_ptr()) as *const u8), ((b"qce_multireq_timeout\0".as_ptr()) as *const u8), (*(pce_dev)).dev_no) };
    }
    { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((2 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
    (*(pce_dev)).mode = (0 as u32);
    {
        {
            (1 as i32);
            {
            }
            arch_local_irq_restore(flags);
        }
    }
    timer_delete((((&raw mut (*(pce_dev)).timer)) as *mut timer_list));
    { let __lp = ((&raw mut ((*(pce_dev)).qce_stats).no_of_timeouts)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (0 as i32);
}

// source line 3527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_get_driver_stats(mut handle: *mut core::ffi::c_void) {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    if (!((_qce50_disp_stats) != 0)) {
        return;
    }
    { {
}
_printk(((b"\x016QCE50: %s: Engine %d timeout occuured %d\n\0".as_ptr()) as *const u8), ((b"qce_get_driver_stats\0".as_ptr()) as *const u8), (*(pce_dev)).dev_no, ((*(pce_dev)).qce_stats).no_of_timeouts) };
    { {
}
_printk(((b"\x016QCE50: %s: Engine %d dummy request inserted %d\n\0".as_ptr()) as *const u8), ((b"qce_get_driver_stats\0".as_ptr()) as *const u8), (*(pce_dev)).dev_no, ((*(pce_dev)).qce_stats).no_of_dummy_reqs) };
    if ((*(pce_dev)).mode) != 0 {
        { {
}
_printk(((b"\x016QCE50: %s: Engine %d is in BUNCH MODE\n\0".as_ptr()) as *const u8), ((b"qce_get_driver_stats\0".as_ptr()) as *const u8), (*(pce_dev)).dev_no) };
    } else {
        { {
}
_printk(((b"\x016QCE50: %s: Engine %d is in INTERRUPT MODE\n\0".as_ptr()) as *const u8), ((b"qce_get_driver_stats\0".as_ptr()) as *const u8), (*(pce_dev)).dev_no) };
    }
    { {
}
_printk(((b"\x016QCE50: %s: Engine %d outstanding request %d\n\0".as_ptr()) as *const u8), ((b"qce_get_driver_stats\0".as_ptr()) as *const u8), (*(pce_dev)).dev_no, atomic_read((((((&raw mut (*(pce_dev)).no_of_queued_req)) as *mut atomic_t)) as *const atomic_t))) };
}

// source line 3546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_clear_driver_stats(mut handle: *mut core::ffi::c_void) {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    ((*(pce_dev)).qce_stats).no_of_timeouts = (0 as i32);
    ((*(pce_dev)).qce_stats).no_of_dummy_reqs = (0 as i32);
}

// source line 3555
unsafe extern "C" fn _sps_producer_callback(mut notify: *mut sps_event_notify) {
    let mut pce_dev: *mut qce_device = (((*(notify)).user) as *mut qce_device);
    let mut rc: i32 = (0 as i32);
    let mut req_info: u32 = 0 as u32;
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut op: u16 = 0 as u16;
    print_notify_debug(notify);
    req_info = (((((((*(notify)).data).transfer).user) as u64)) as u32);
    if ((((req_info) & ((4294901760 as u32)))) != ((3735879680 as u32))) {
        { {
}
_printk(((b"\x014QCE50: %s: request information %d out of range\n\0".as_ptr()) as *const u8), ((b"_sps_producer_callback\0".as_ptr()) as *const u8), req_info) };
        return;
    }
    req_info = ((req_info) & ((((255 as i32)) as u32)));
    if ((((req_info) < ((0 as u32)))) || (((req_info) >= ((((9 as i32)) as u32))))) {
        { {
}
_printk(((b"\x014QCE50: %s: request information %d out of range\n\0".as_ptr()) as *const u8), ((b"_sps_producer_callback\0".as_ptr()) as *const u8), req_info) };
        return;
    }
    preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
    if (!((atomic_read((((((&raw mut (*(preq_info)).in_use)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        { {
}
_printk(((b"\x013QCE50: %s: request information %d already done\n\0".as_ptr()) as *const u8), ((b"_sps_producer_callback\0".as_ptr()) as *const u8), req_info) };
        return;
    }
    op = ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))).offload_op) as u16);
    pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    if (((((((*(preq_info)).xfer_type) == ((((1 as i32)) as u32)))) || ((((*(preq_info)).xfer_type) == ((((2 as i32)) as u32)))))) && ((((*(pce_sps_data)).producer_state) == ((0 as u32))))) {
        (*(pce_sps_data)).producer_state = (((2 as i32)) as u32);
        if (((!(is_offload_op(((op) as i32))))) && (((((op) as i32)) < ((6 as i32))))) {
            ((*(pce_sps_data)).out_transfer).iovec_count = (0 as u32);
            _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
            _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
            rc = sps_transfer(((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QCE50: %s: sps_xfr fail (prod pipe=0x%lx) rc = %d\n\0".as_ptr()) as *const u8), ((b"_sps_producer_callback\0".as_ptr()) as *const u8), ((((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((op) as isize))).pipe) as u64), rc) };
            }
        }
        return;
    }
    _qce_req_complete(pce_dev, req_info);
}

// source line 3626
unsafe extern "C" fn qce_sps_exit(mut pce_dev: *mut qce_device) {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((i) == ((0 as i32)))) && ((!((*(pce_dev)).kernel_pipes_support)))) {
                continue '__kf_loop_1;
            } else {
                if ((((i) > ((0 as i32)))) && ((!((*(pce_dev)).offload_pipes_support)))) {
                    break '__kf_loop_1;
                }
            }
            if (!(((*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            qce_sps_exit_ep_conn(pce_dev, (((((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))) as *mut qce_sps_ep_conn_data));
            qce_sps_exit_ep_conn(pce_dev, (((((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))) as *mut qce_sps_ep_conn_data));
        }
    }
    qce_sps_release_bam(pce_dev);
}

// source line 3645
unsafe extern "C" fn qce_add_cmd_element(mut pdev: *mut qce_device, mut cmd_ptr: *mut *mut sps_command_element, mut addr: u32, mut data: u32, mut populate: *mut *mut sps_command_element) {
    sps_command_element::__bf_set_addr((((*(cmd_ptr))) as *mut sps_command_element), ((addr).wrapping_add((*(pdev)).phy_iobase)));
    sps_command_element::__bf_set_command((((*(cmd_ptr))) as *mut sps_command_element), (0 as u32));
    (*((*(cmd_ptr)))).data = data;
    (*((*(cmd_ptr)))).mask = (4294967295 as u32);
    (*((*(cmd_ptr)))).reserved = (0 as u32);
    if ((populate) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element))) {
        (*(populate)) = (*(cmd_ptr));
    }
    { let __lp = (cmd_ptr) as *mut *mut sps_command_element; let __old = *__lp; let __nv = (__old).wrapping_offset(1); *__lp = __nv; __old };
}

// source line 3659
unsafe extern "C" fn _setup_cipher_aes_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8, mut mode: u32, mut key_128: bool) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut i: i32 = (0 as i32);
    let mut encr_cfg: u32 = (0 as u32);
    let mut key_reg: u32 = (0 as u32);
    let mut xts_key_reg: u32 = (0 as u32);
    let mut iv_reg: u32 = (0 as u32);
    cmdlistptr = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    match ((mode) as i128) {
        0 | 2 => '__kf_sw_1: {
            if key_128 {
                ((*(cmdlistptr)).cipher_aes_128_cbc_ctr).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_aes_128_cbc_ctr)) as *mut qce_cmdlist_info);
                if ((mode) == ((0 as u32))) {
                    encr_cfg = ((*(pdev)).reg).encr_cfg_aes_cbc_128;
                } else {
                    encr_cfg = ((*(pdev)).reg).encr_cfg_aes_ctr_128;
                }
                iv_reg = (((4 as i32)) as u32);
                key_reg = (((4 as i32)) as u32);
                xts_key_reg = (0 as u32);
            } else {
                ((*(cmdlistptr)).cipher_aes_256_cbc_ctr).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_aes_256_cbc_ctr)) as *mut qce_cmdlist_info);
                if ((mode) == ((0 as u32))) {
                    encr_cfg = ((*(pdev)).reg).encr_cfg_aes_cbc_256;
                } else {
                    encr_cfg = ((*(pdev)).reg).encr_cfg_aes_ctr_256;
                }
                iv_reg = (((4 as i32)) as u32);
                key_reg = (((8 as i32)) as u32);
                xts_key_reg = (0 as u32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if key_128 {
                ((*(cmdlistptr)).cipher_aes_128_ecb).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_aes_128_ecb)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_aes_ecb_128;
                iv_reg = (0 as u32);
                key_reg = (((4 as i32)) as u32);
                xts_key_reg = (0 as u32);
            } else {
                ((*(cmdlistptr)).cipher_aes_256_ecb).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_aes_256_ecb)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_aes_ecb_256;
                iv_reg = (0 as u32);
                key_reg = (((8 as i32)) as u32);
                xts_key_reg = (0 as u32);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if key_128 {
                ((*(cmdlistptr)).cipher_aes_128_xts).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_aes_128_xts)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_aes_xts_128;
                iv_reg = (((4 as i32)) as u32);
                key_reg = (((4 as i32)) as u32);
                xts_key_reg = (((4 as i32)) as u32);
            } else {
                ((*(cmdlistptr)).cipher_aes_256_xts).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_aes_256_xts)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_aes_xts_256;
                iv_reg = (((4 as i32)) as u32);
                key_reg = (((8 as i32)) as u32);
                xts_key_reg = (((8 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QCE50: %s: Unknown mode of operation %d received, exiting now\n\0".as_ptr()) as *const u8), ((b"_setup_cipher_aes_cmdlistptrs\0".as_ptr()) as *const u8), mode) };
            return ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106756 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106780 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106788 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106792 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106812 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), encr_cfg, (((&raw mut (*(pcl_info)).encr_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107016 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_start)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107036 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_3, (((&raw mut (*(pcl_info)).encr_mask_3)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107060 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_2, (((&raw mut (*(pcl_info)).encr_mask_2)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107064 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_1, (((&raw mut (*(pcl_info)).encr_mask_1)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107068 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_0, (((&raw mut (*(pcl_info)).encr_mask_0)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107776 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).pattern_info)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107780 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).block_offset)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118784 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_key)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (key_reg))) { break '__kf_loop_2; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    if (xts_key_reg) != 0 {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118816 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_xts_key)) as *mut *mut sps_command_element));
        {
            i = (1 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (xts_key_reg))) { break '__kf_loop_3; }
                qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118816 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            }
        }
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107056 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_xts_du_size)) as *mut *mut sps_command_element));
    }
    if (iv_reg) != 0 {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107020 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_cntr_iv)) as *mut *mut sps_command_element));
        {
            i = (1 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (iv_reg))) { break '__kf_loop_4; }
                qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107020 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            }
        }
    }
    if ((mode) == ((((3 as i32)) as u32))) {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
    } else {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107272 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_le, (((&raw mut (*(pcl_info)).crypto_cfg_le)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 3842
unsafe extern "C" fn _setup_cipher_des_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8, mut alg: u32, mut mode_cbc: bool) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut i: i32 = (0 as i32);
    let mut encr_cfg: u32 = (0 as u32);
    let mut key_reg: u32 = (0 as u32);
    let mut iv_reg: u32 = (0 as u32);
    cmdlistptr = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    match ((alg) as i128) {
        0 => '__kf_sw_1: {
            if mode_cbc {
                ((*(cmdlistptr)).cipher_des_cbc).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_des_cbc)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_des_cbc;
                iv_reg = (((2 as i32)) as u32);
                key_reg = (((2 as i32)) as u32);
            } else {
                ((*(cmdlistptr)).cipher_des_ecb).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_des_ecb)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_des_ecb;
                iv_reg = (0 as u32);
                key_reg = (((2 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if mode_cbc {
                ((*(cmdlistptr)).cipher_3des_cbc).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_3des_cbc)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_3des_cbc;
                iv_reg = (((2 as i32)) as u32);
                key_reg = (((6 as i32)) as u32);
            } else {
                ((*(cmdlistptr)).cipher_3des_ecb).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).cipher_3des_ecb)) as *mut qce_cmdlist_info);
                encr_cfg = ((*(pdev)).reg).encr_cfg_3des_ecb;
                iv_reg = (0 as u32);
                key_reg = (((6 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QCE50: %s: Unknown algorithms %d received, exiting now\n\0".as_ptr()) as *const u8), ((b"_setup_cipher_des_cmdlistptrs\0".as_ptr()) as *const u8), alg) };
            return ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), encr_cfg, (((&raw mut (*(pcl_info)).encr_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107016 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_start)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118784 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_key)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (key_reg))) { break '__kf_loop_2; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    if (iv_reg) != 0 {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107020 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_cntr_iv)) as *mut *mut sps_command_element));
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107024 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_le, (((&raw mut (*(pcl_info)).crypto_cfg_le)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 3956
unsafe extern "C" fn _setup_cipher_null_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    ((*(cmdlistptr)).cipher_null).cmdlist = ((ce_vaddr) as u64);
    pcl_info = (((&raw mut (*(cmdlistptr)).cipher_null)) as *mut qce_cmdlist_info);
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), ((((*(pdev)).ce_bam_info).ce_burst_size) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), ((*(pdev)).reg).encr_cfg_aes_ecb_128, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107016 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107272 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 3999
unsafe extern "C" fn _setup_auth_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8, mut alg: u32, mut key_128: bool) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut i: i32 = (0 as i32);
    let mut key_reg: u32 = (0 as u32);
    let mut auth_cfg: u32 = (0 as u32);
    let mut iv_reg: u32 = (0 as u32);
    cmdlistptr = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    match ((alg) as i128) {
        0 => '__kf_sw_1: {
            ((*(cmdlistptr)).auth_sha1).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).auth_sha1)) as *mut qce_cmdlist_info);
            auth_cfg = ((*(pdev)).reg).auth_cfg_sha1;
            iv_reg = (((5 as i32)) as u32);
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(cmdlistptr)).auth_sha256).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).auth_sha256)) as *mut qce_cmdlist_info);
            auth_cfg = ((*(pdev)).reg).auth_cfg_sha256;
            iv_reg = (((8 as i32)) as u32);
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(cmdlistptr)).auth_sha1_hmac).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).auth_sha1_hmac)) as *mut qce_cmdlist_info);
            auth_cfg = ((*(pdev)).reg).auth_cfg_hmac_sha1;
            key_reg = (((16 as i32)) as u32);
            iv_reg = (((5 as i32)) as u32);
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((*(cmdlistptr)).auth_sha256_hmac).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).auth_sha256_hmac)) as *mut qce_cmdlist_info);
            auth_cfg = ((*(pdev)).reg).auth_cfg_hmac_sha256;
            key_reg = (((16 as i32)) as u32);
            iv_reg = (((8 as i32)) as u32);
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if key_128 {
                ((*(cmdlistptr)).auth_aes_128_cmac).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).auth_aes_128_cmac)) as *mut qce_cmdlist_info);
                auth_cfg = ((*(pdev)).reg).auth_cfg_cmac_128;
                key_reg = (((4 as i32)) as u32);
            } else {
                ((*(cmdlistptr)).auth_aes_256_cmac).cmdlist = ((ce_vaddr) as u64);
                pcl_info = (((&raw mut (*(cmdlistptr)).auth_aes_256_cmac)) as *mut qce_cmdlist_info);
                auth_cfg = ((*(pdev)).reg).auth_cfg_cmac_256;
                key_reg = (((8 as i32)) as u32);
            }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013QCE50: %s: Unknown algorithms %d received, exiting now\n\0".as_ptr()) as *const u8), ((b"_setup_auth_cmdlistptrs\0".as_ptr()) as *const u8), alg) };
            return ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), auth_cfg, (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107272 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_start)) as *mut *mut sps_command_element));
    if ((alg) == ((((4 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
                qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
                qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            }
        }
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107408 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    } else {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107280 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_iv)) as *mut *mut sps_command_element));
        {
            i = (1 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (iv_reg))) { break '__kf_loop_4; }
                qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            }
        }
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107408 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_bytecount)) as *mut *mut sps_command_element));
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107412 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    if (key_reg) != 0 {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118848 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_key)) as *mut *mut sps_command_element));
        {
            i = (1 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (key_reg))) { break '__kf_loop_5; }
                qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            }
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_le, (((&raw mut (*(pcl_info)).crypto_cfg_le)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 4178
unsafe extern "C" fn _setup_aead_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8, mut alg: u32, mut mode: u32, mut key_size: u32, mut sha1: bool) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmd: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut key_reg: u32 = 0 as u32;
    let mut iv_reg: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut enciv_in_word: u32 = 0 as u32;
    let mut encr_cfg: u32 = 0 as u32;
    cmd = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    match ((alg) as i128) {
        0 => '__kf_sw_1: {
            match ((mode) as i128) {
                0 => '__kf_sw_2: {
                    if sha1 {
                        ((*(cmd)).aead_hmac_sha1_cbc_des).cmdlist = ((ce_vaddr) as u64);
                        pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha1_cbc_des)) as *mut qce_cmdlist_info);
                    } else {
                        ((*(cmd)).aead_hmac_sha256_cbc_des).cmdlist = ((ce_vaddr) as u64);
                        pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha256_cbc_des)) as *mut qce_cmdlist_info);
                    }
                    encr_cfg = ((*(pdev)).reg).encr_cfg_des_cbc;
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return ((22 as i32)).wrapping_neg();
                },
            }
            enciv_in_word = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            match ((mode) as i128) {
                0 => '__kf_sw_3: {
                    if sha1 {
                        ((*(cmd)).aead_hmac_sha1_cbc_3des).cmdlist = ((ce_vaddr) as u64);
                        pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha1_cbc_3des)) as *mut qce_cmdlist_info);
                    } else {
                        ((*(cmd)).aead_hmac_sha256_cbc_3des).cmdlist = ((ce_vaddr) as u64);
                        pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha256_cbc_3des)) as *mut qce_cmdlist_info);
                    }
                    encr_cfg = ((*(pdev)).reg).encr_cfg_3des_cbc;
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    return ((22 as i32)).wrapping_neg();
                },
            }
            enciv_in_word = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            match ((mode) as i128) {
                0 => '__kf_sw_4: {
                    if ((key_size) == ((((16 as i32)) as u32))) {
                        if sha1 {
                            ((*(cmd)).aead_hmac_sha1_cbc_aes_128).cmdlist = ((ce_vaddr) as u64);
                            pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha1_cbc_aes_128)) as *mut qce_cmdlist_info);
                        } else {
                            ((*(cmd)).aead_hmac_sha256_cbc_aes_128).cmdlist = ((ce_vaddr) as u64);
                            pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha256_cbc_aes_128)) as *mut qce_cmdlist_info);
                        }
                        encr_cfg = ((*(pdev)).reg).encr_cfg_aes_cbc_128;
                    } else {
                        if ((key_size) == ((((32 as i32)) as u32))) {
                            if sha1 {
                                ((*(cmd)).aead_hmac_sha1_cbc_aes_256).cmdlist = ((ce_vaddr) as u64);
                                pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha1_cbc_aes_256)) as *mut qce_cmdlist_info);
                            } else {
                                ((*(cmd)).aead_hmac_sha256_cbc_aes_256).cmdlist = ((ce_vaddr) as u64);
                                pcl_info = (((&raw mut (*(cmd)).aead_hmac_sha256_cbc_aes_256)) as *mut qce_cmdlist_info);
                            }
                            encr_cfg = ((*(pdev)).reg).encr_cfg_aes_cbc_256;
                        } else {
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    return ((22 as i32)).wrapping_neg();
                },
            }
            enciv_in_word = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
    key_reg = (({ let __a: u64 = ((key_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118784 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_key)) as *mut *mut sps_command_element));
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (key_reg))) { break '__kf_loop_5; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    if ((mode) != ((((1 as i32)) as u32))) {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107020 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_cntr_iv)) as *mut *mut sps_command_element));
        {
            i = (((1 as i32)) as u32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (enciv_in_word))) { break '__kf_loop_6; }
                qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107020 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
            }
        }
    }
    if sha1 {
        iv_reg = (((5 as i32)) as u32);
    } else {
        iv_reg = (((8 as i32)) as u32);
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107280 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_iv)) as *mut *mut sps_command_element));
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (iv_reg))) { break '__kf_loop_7; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107408 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_bytecount)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107412 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    key_reg = (((16 as u64)) as u32);
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118848 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_key)) as *mut *mut sps_command_element));
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (key_reg))) { break '__kf_loop_8; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), encr_cfg, (((&raw mut (*(pcl_info)).encr_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107016 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_start)) as *mut *mut sps_command_element));
    if sha1 {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), ((*(pdev)).reg).auth_cfg_aead_sha1_hmac, (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    } else {
        qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), ((*(pdev)).reg).auth_cfg_aead_sha256_hmac, (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107272 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_start)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_le, (((&raw mut (*(pcl_info)).crypto_cfg_le)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 4390
unsafe extern "C" fn _setup_aead_ccm_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8, mut key_128: bool) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut i: i32 = (0 as i32);
    let mut encr_cfg: u32 = (0 as u32);
    let mut auth_cfg: u32 = (0 as u32);
    let mut key_reg: u32 = (0 as u32);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    if key_128 {
        ((*(cmdlistptr)).aead_aes_128_ccm).cmdlist = ((ce_vaddr) as u64);
        pcl_info = (((&raw mut (*(cmdlistptr)).aead_aes_128_ccm)) as *mut qce_cmdlist_info);
        auth_cfg = ((*(pdev)).reg).auth_cfg_aes_ccm_128;
        encr_cfg = ((*(pdev)).reg).encr_cfg_aes_ccm_128;
        key_reg = (((4 as i32)) as u32);
    } else {
        ((*(cmdlistptr)).aead_aes_256_ccm).cmdlist = ((ce_vaddr) as u64);
        pcl_info = (((&raw mut (*(cmdlistptr)).aead_aes_256_ccm)) as *mut qce_cmdlist_info);
        auth_cfg = ((*(pdev)).reg).auth_cfg_aes_ccm_256;
        encr_cfg = ((*(pdev)).reg).encr_cfg_aes_ccm_256;
        key_reg = (((8 as i32)) as u32);
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107016 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), encr_cfg, (((&raw mut (*(pcl_info)).encr_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107016 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_start)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107036 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_3, (((&raw mut (*(pcl_info)).encr_mask_3)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107068 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_2, (((&raw mut (*(pcl_info)).encr_mask_2)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107064 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_1, (((&raw mut (*(pcl_info)).encr_mask_1)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107060 as i32)) as u32), ((*(pdev)).reg).encr_cntr_mask_0, (((&raw mut (*(pcl_info)).encr_mask_0)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), auth_cfg, (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107272 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_start)) as *mut *mut sps_command_element));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107408 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107412 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118848 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_key)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (key_reg))) { break '__kf_loop_3; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118848 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107344 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_nonce_info)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_4; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107344 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118784 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_key)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (key_reg))) { break '__kf_loop_5; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107020 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_cntr_iv)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_6; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107020 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107040 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_ccm_cntr_iv)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_7; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107040 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_le, (((&raw mut (*(pcl_info)).crypto_cfg_le)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 4524
unsafe extern "C" fn _setup_f8_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8, mut alg: u32) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut i: i32 = (0 as i32);
    let mut encr_cfg: u32 = (0 as u32);
    let mut key_reg: u32 = (((4 as i32)) as u32);
    cmdlistptr = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    match ((alg) as i128) {
        0 => '__kf_sw_1: {
            ((*(cmdlistptr)).f8_kasumi).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).f8_kasumi)) as *mut qce_cmdlist_info);
            encr_cfg = ((*(pdev)).reg).encr_cfg_kasumi;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((*(cmdlistptr)).f8_snow3g).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).f8_snow3g)) as *mut qce_cmdlist_info);
            encr_cfg = ((*(pdev)).reg).encr_cfg_snow3g;
            break '__kf_sw_1;
        },
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), encr_cfg, (((&raw mut (*(pcl_info)).encr_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107012 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107016 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_start)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107272 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_start)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((118784 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_key)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (key_reg))) { break '__kf_loop_2; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((118784 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107020 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_cntr_iv)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107024 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_le, (((&raw mut (*(pcl_info)).crypto_cfg_le)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 4610
unsafe extern "C" fn _setup_f9_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8, mut alg: u32) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = 0 as u64;
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut i: i32 = (0 as i32);
    let mut auth_cfg: u32 = (0 as u32);
    let mut iv_reg: u32 = (0 as u32);
    cmdlistptr = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr_start = (((*(pvaddr))) as u64);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    match ((alg) as i128) {
        0 => '__kf_sw_1: {
            ((*(cmdlistptr)).f9_kasumi).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).f9_kasumi)) as *mut qce_cmdlist_info);
            auth_cfg = ((*(pdev)).reg).auth_cfg_kasumi;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((*(cmdlistptr)).f9_snow3g).cmdlist = ((ce_vaddr) as u64);
            pcl_info = (((&raw mut (*(cmdlistptr)).f9_snow3g)) as *mut qce_cmdlist_info);
            auth_cfg = ((*(pdev)).reg).auth_cfg_snow3g;
        },
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106752 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_be, (((&raw mut (*(pcl_info)).crypto_cfg)) as *mut *mut sps_command_element));
    iv_reg = (((5 as i32)) as u32);
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106768 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107008 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).encr_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107264 as i32)) as u32), auth_cfg, (((&raw mut (*(pcl_info)).auth_seg_cfg)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107268 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_size)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107272 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_seg_start)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107280 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_iv)) as *mut *mut sps_command_element));
    {
        i = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (iv_reg))) { break '__kf_loop_2; }
            qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((((((107280 as i32)) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
        }
    }
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107408 as i32)) as u32), (0 as u32), (((&raw mut (*(pcl_info)).auth_bytecount)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107412 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), ((*(pdev)).reg).crypto_cfg_le, (((&raw mut (*(pcl_info)).crypto_cfg_le)) as *mut *mut sps_command_element));
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((106784 as i32)) as u32), (((7 as i32)) as u32), (((&raw mut (*(pcl_info)).go_proc)) as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 4692
unsafe extern "C" fn _setup_unlock_pipe_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_command_element);
    let mut ce_vaddr_start: u64 = (((*(pvaddr))) as u64);
    let mut cmdlistptr: *mut qce_cmdlistptr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlistptr_ops);
    let mut pcl_info: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    cmdlistptr = (((&raw mut (((*((((&raw mut (*(pdev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((cri_index) as isize))).ce_sps).cmdlistptr)) as *mut qce_cmdlistptr_ops);
    (*(pvaddr)) = (((((((((*(pvaddr))) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    ce_vaddr = (((*(pvaddr))) as *mut sps_command_element);
    ((*(cmdlistptr)).unlock_all_pipes).cmdlist = ((ce_vaddr) as u64);
    pcl_info = (((&raw mut (*(cmdlistptr)).unlock_all_pipes)) as *mut qce_cmdlist_info);
    qce_add_cmd_element(pdev, (((&raw mut (ce_vaddr))) as *mut *mut sps_command_element), (((107520 as i32)) as u32), (((917999 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sps_command_element));
    (*(pcl_info)).size = ((((((ce_vaddr) as u64)).wrapping_sub(ce_vaddr_start))) as i64);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    return (0 as i32);
}

// source line 4719
unsafe extern "C" fn qce_setup_cmdlistptrs(mut pdev: *mut qce_device, mut cri_index: i32, mut pvaddr: *mut *mut u8) -> i32 {
    let mut ce_vaddr: *mut sps_command_element = (((*(pvaddr))) as *mut sps_command_element);
    ce_vaddr = ((((((((ce_vaddr) as u64)).wrapping_add(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pdev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut sps_command_element);
    (*(pvaddr)) = ((ce_vaddr) as *mut u8);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32), ((1 as i32)) != 0);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (((2 as i32)) as u32), ((1 as i32)) != 0);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32), ((1 as i32)) != 0);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (((3 as i32)) as u32), ((1 as i32)) != 0);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32), ((0 as i32)) != 0);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (((2 as i32)) as u32), ((0 as i32)) != 0);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32), ((0 as i32)) != 0);
    _setup_cipher_aes_cmdlistptrs(pdev, cri_index, pvaddr, (((3 as i32)) as u32), ((0 as i32)) != 0);
    _setup_cipher_des_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32), ((1 as i32)) != 0);
    _setup_cipher_des_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32), ((0 as i32)) != 0);
    _setup_cipher_des_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32), ((1 as i32)) != 0);
    _setup_cipher_des_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32), ((0 as i32)) != 0);
    _setup_auth_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32), ((0 as i32)) != 0);
    _setup_auth_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32), ((0 as i32)) != 0);
    _setup_auth_cmdlistptrs(pdev, cri_index, pvaddr, (((2 as i32)) as u32), ((0 as i32)) != 0);
    _setup_auth_cmdlistptrs(pdev, cri_index, pvaddr, (((3 as i32)) as u32), ((0 as i32)) != 0);
    _setup_auth_cmdlistptrs(pdev, cri_index, pvaddr, (((4 as i32)) as u32), ((1 as i32)) != 0);
    _setup_auth_cmdlistptrs(pdev, cri_index, pvaddr, (((4 as i32)) as u32), ((0 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32), (0 as u32), (((8 as i32)) as u32), ((1 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32), (0 as u32), (((24 as i32)) as u32), ((1 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (((2 as i32)) as u32), (0 as u32), (((16 as i32)) as u32), ((1 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (((2 as i32)) as u32), (0 as u32), (((32 as i32)) as u32), ((1 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32), (0 as u32), (((8 as i32)) as u32), ((0 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32), (0 as u32), (((24 as i32)) as u32), ((0 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (((2 as i32)) as u32), (0 as u32), (((16 as i32)) as u32), ((0 as i32)) != 0);
    _setup_aead_cmdlistptrs(pdev, cri_index, pvaddr, (((2 as i32)) as u32), (0 as u32), (((32 as i32)) as u32), ((0 as i32)) != 0);
    _setup_cipher_null_cmdlistptrs(pdev, cri_index, pvaddr);
    _setup_aead_ccm_cmdlistptrs(pdev, cri_index, pvaddr, ((1 as i32)) != 0);
    _setup_aead_ccm_cmdlistptrs(pdev, cri_index, pvaddr, ((0 as i32)) != 0);
    _setup_f8_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32));
    _setup_f8_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32));
    _setup_f9_cmdlistptrs(pdev, cri_index, pvaddr, (0 as u32));
    _setup_f9_cmdlistptrs(pdev, cri_index, pvaddr, (((1 as i32)) as u32));
    _setup_unlock_pipe_cmdlistptrs(pdev, cri_index, pvaddr);
    return (0 as i32);
}

// source line 4805
unsafe extern "C" fn qce_setup_ce_sps_data(mut pce_dev: *mut qce_device) -> i32 {
    let mut vaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut iovec_vaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut iovec_memsize: i32 = 0 as i32;
    vaddr = (*(pce_dev)).coh_vmem;
    vaddr = ((((((((vaddr) as u64)).wrapping_add(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
    iovec_vaddr = (*(pce_dev)).iovec_vmem;
    iovec_memsize = (*(pce_dev)).iovec_memsize;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).in_transfer).iovec = ((iovec_vaddr) as *mut sps_iovec);
            ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).in_transfer).iovec_phys = virt_to_phys(((((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).in_transfer).iovec) as *const core::ffi::c_void));
            { let __old = iovec_vaddr; let __nv = __old.wrapping_offset(((4096 as u64)) as isize); iovec_vaddr = __nv; __nv };
            { let __old = iovec_memsize; let __nv = __old.wrapping_sub((((4096 as u64)) as i32)); iovec_memsize = __nv; __nv };
            ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).out_transfer).iovec = ((iovec_vaddr) as *mut sps_iovec);
            ((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).out_transfer).iovec_phys = virt_to_phys(((((((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).out_transfer).iovec) as *const core::ffi::c_void));
            { let __old = iovec_vaddr; let __nv = __old.wrapping_offset(((4096 as u64)) as isize); iovec_vaddr = __nv; __nv };
            { let __old = iovec_memsize; let __nv = __old.wrapping_sub((((4096 as u64)) as i32)); iovec_memsize = __nv; __nv };
            if (*(pce_dev)).support_cmd_dscr {
                qce_setup_cmdlistptrs(pce_dev, i, (((&raw mut (vaddr))) as *mut *mut u8));
            }
            vaddr = ((((((((vaddr) as u64)).wrapping_add(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((((*(pce_dev)).ce_bam_info).ce_burst_size) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut u8);
            (((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).result_dump = ((((vaddr) as u64)) as u32);
            (((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).result_dump_phy = (((((*(pce_dev)).coh_pmem).wrapping_add(((((vaddr) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64)))))) as u32);
            (((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).result = ((vaddr) as *mut ce_result_dump_format);
            { let __old = vaddr; let __nv = __old.wrapping_offset(((128 as i32)) as isize); vaddr = __nv; __nv };
            (((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).result_dump_null = ((((vaddr) as u64)) as u32);
            (((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).result_dump_null_phy = (((((*(pce_dev)).coh_pmem).wrapping_add(((((vaddr) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64)))))) as u32);
            (((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).result_null = ((vaddr) as *mut ce_result_dump_format);
            { let __old = vaddr; let __nv = __old.wrapping_offset(((128 as i32)) as isize); vaddr = __nv; __nv };
            (((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).ce_sps).ignore_buffer = ((((vaddr) as u64)) as u32);
            { let __old = vaddr; let __nv = __old.wrapping_offset((((((*(pce_dev)).ce_bam_info).ce_burst_size).wrapping_mul((2 as i32)))) as isize); vaddr = __nv; __nv };
        }
    }
    if ((((((((((vaddr) as usize as isize).wrapping_sub(((*(pce_dev)).coh_vmem) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) > ((((*(pce_dev)).memsize) as i64)))) || (((iovec_memsize) < ((0 as i32))))) {
        panic(((b"qce50: Not enough coherent memory. Allocate %x , need %lx\n\0".as_ptr()) as *const u8), (*(pce_dev)).memsize, ((((vaddr) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))));
    }
    return (0 as i32);
}

// source line 4865
unsafe extern "C" fn qce_init_ce_cfg_val(mut pce_dev: *mut qce_device) -> i32 {
    let mut pipe_pair: u32 = (*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((*(pce_dev)).reg).crypto_cfg_be = qce_get_config_be(pce_dev, pipe_pair);
    ((*(pce_dev)).reg).crypto_cfg_le = ((((*(pce_dev)).reg).crypto_cfg_be) | ((((512 as i32)) as u32)));
    ((*(pce_dev)).reg).encr_cfg_aes_cbc_128 = (((66 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_cbc_256 = (((82 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_ctr_128 = (((130 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_ctr_256 = (((146 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_xts_128 = (((194 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_xts_256 = (((210 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_ecb_128 = (((2 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_ecb_256 = (((18 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_ccm_128 = (((8450 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_aes_ccm_256 = (((8466 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_des_ecb = (((1 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_des_cbc = (((65 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_3des_ecb = (((9 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_3des_cbc = (((73 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_kasumi = (((4 as i32)) as u32);
    ((*(pce_dev)).reg).encr_cfg_snow3g = (((5 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_cmac_128 = (((204354 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_cmac_256 = (((204370 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_hmac_sha1 = (((65 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_hmac_sha256 = (((577 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_sha1 = (((1 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_sha256 = (((513 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_aead_sha1_hmac = (((196673 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_aead_sha256_hmac = (((197185 as i32)) as u32);
    ((*(pce_dev)).reg).auth_cfg_aes_ccm_128 = (((4390914 as u64)) as u32);
    { let __lp = ((&raw mut ((*(pce_dev)).reg).auth_cfg_aes_ccm_128)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((262144 as i32)))) as u32))); *__lp = __nv; __nv };
    ((*(pce_dev)).reg).auth_cfg_aes_ccm_256 = (((4390930 as u64)) as u32);
    { let __lp = ((&raw mut ((*(pce_dev)).reg).auth_cfg_aes_ccm_256)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((262144 as i32)))) as u32))); *__lp = __nv; __nv };
    ((*(pce_dev)).reg).auth_cfg_kasumi = (((196611 as u64)) as u32);
    ((*(pce_dev)).reg).auth_cfg_snow3g = (((196612 as u64)) as u32);
    ((*(pce_dev)).reg).encr_cntr_mask_3 = (4294967295 as u32);
    ((*(pce_dev)).reg).encr_cntr_mask_2 = (4294967295 as u32);
    ((*(pce_dev)).reg).encr_cntr_mask_1 = (4294967295 as u32);
    ((*(pce_dev)).reg).encr_cntr_mask_0 = (4294967295 as u32);
    return (0 as i32);
}

// source line 5043
unsafe extern "C" fn _qce_ccm_get_around_input(mut pce_dev: *mut qce_device, mut preq_info: *mut ce_request_info, mut dir: u32) {
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut pce_sps_data: *mut ce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    if ((((((dir) == ((((1 as i32)) as u32)))) && (((((*(pce_dev)).no_get_around) as i32)) != 0))) && ((!((*(pce_dev)).no_ccm_mac_status_get_around)))) {
        cmdlistinfo = (((&raw mut ((*(pce_sps_data)).cmdlistptr).cipher_null)) as *mut qce_cmdlist_info);
        _qce_sps_add_cmd(pce_dev, (0 as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).ignore_buffer) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), ((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
    }
}

// source line 5063
unsafe extern "C" fn _qce_ccm_get_around_output(mut pce_dev: *mut qce_device, mut preq_info: *mut ce_request_info, mut dir: u32) {
    let mut pce_sps_data: *mut ce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
    if ((((((dir) == ((((1 as i32)) as u32)))) && (((((*(pce_dev)).no_get_around) as i32)) != 0))) && ((!((*(pce_dev)).no_ccm_mac_status_get_around)))) {
        _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).ignore_buffer) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), ((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump_null) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
    }
}

// source line 5081
unsafe extern "C" fn qce_dummy_complete(mut cookie: *mut core::ffi::c_void, mut digest: *mut u8, mut authdata: *mut u8, mut ret: i32) {
    if (!(!(cookie).is_null())) {
        { {
}
_printk(((b"\x013QCE50: %s: invalid cookie\n\0".as_ptr()) as *const u8), ((b"qce_dummy_complete\0".as_ptr()) as *const u8)) };
    }
}

// source line 5088
unsafe extern "C" fn qce_dummy_req(mut pce_dev: *mut qce_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (atomic_xchg((((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset(((8 as i32)) as isize))).in_use)) as *mut atomic_t), (1 as i32))) != 0 {
        return ((16 as i32)).wrapping_neg();
    }
    ret = qce_process_sha_req(((pce_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_sha_req));
    { let __lp = ((&raw mut ((*(pce_dev)).qce_stats).no_of_dummy_reqs)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
}

// source line 5100
unsafe extern "C" fn select_mode(mut pce_dev: *mut qce_device, mut preq_info: *mut ce_request_info) -> i32 {
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut no_of_queued_req: u32 = 0 as u32;
    let mut cadence: u32 = 0 as u32;
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
                if (!((*(pce_dev)).no_get_around)) {
                    _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
                    return (0 as i32);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: again
            1 => {
                if (({ let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (0 as u64), (((1 as i32)) as u64), (((4u64)) as i32))) as u32);
__ret } }) != ((0 as u32))) {
                    ndelay((((40 as i32)) as u64));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                no_of_queued_req = ((atomic_inc_return((((&raw mut (*(pce_dev)).no_of_queued_req)) as *mut atomic_t))) as u32);
                if (((*(pce_dev)).mode) == ((0 as u32))) {
                    if ((no_of_queued_req) >= ((((2 as i32)) as u32))) {
                        (*(pce_dev)).mode = (((1 as i32)) as u32);
                        (0 as i32);
                        _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
                        (*(pce_dev)).intr_cadence = (0 as u32);
                        atomic_set((((&raw mut (*(pce_dev)).bunch_cmd_seq)) as *mut atomic_t), (1 as i32));
                        atomic_set((((&raw mut (*(pce_dev)).last_intr_seq)) as *mut atomic_t), (1 as i32));
                        mod_timer((((&raw mut (*(pce_dev)).timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((5 as i32)) as u64))));
                    } else {
                        _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
                    }
                } else {
                    { let __lp = ((&raw mut (*(pce_dev)).intr_cadence)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    cadence = (((((*(preq_info)).req_len) >> (((7 as i32)) as u32))).wrapping_add((((1 as i32)) as u32)));
                    if ((cadence) > ((((4 as i32)) as u32))) {
                        cadence = (((4 as i32)) as u32);
                    }
                    if (((((*(pce_dev)).intr_cadence) < (cadence))) || ((((((*(pce_dev)).intr_cadence) == (cadence))) && (((((*(pce_dev)).cadence_flag) as i32)) != 0)))) {
                        atomic_inc((((&raw mut (*(pce_dev)).bunch_cmd_seq)) as *mut atomic_t));
                    } else {
                        _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
                        (*(pce_dev)).intr_cadence = (0 as u32);
                        atomic_set((((&raw mut (*(pce_dev)).bunch_cmd_seq)) as *mut atomic_t), (0 as i32));
                        atomic_set((((&raw mut (*(pce_dev)).last_intr_seq)) as *mut atomic_t), (0 as i32));
                        (*(pce_dev)).cadence_flag = (!((*(pce_dev)).cadence_flag));
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 5159
unsafe extern "C" fn _qce_aead_ccm_req(mut handle: *mut core::ffi::c_void, mut q_req: *mut qce_req) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut areq: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut authsize: u32 = 0 as u32;
    let mut totallen_in: u32 = 0 as u32;
    let mut out_len: u32 = 0 as u32;
    let mut hw_pad_out: u32 = 0 as u32;
    let mut ce_burst_size: i32 = 0 as i32;
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut req_info: i32 = 0 as i32;
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    '__lbl_bad: {
        rc = (0 as i32);
        pce_dev = ((handle) as *mut qce_device);
        areq = (((*(q_req)).areq) as *mut aead_request);
        authsize = (*(q_req)).authsize;
        hw_pad_out = (0 as u32);
        cmdlistinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
        req_info = ((1 as i32)).wrapping_neg();
        req_info = qce_alloc_req_info(pce_dev);
        if ((req_info) < ((0 as i32))) {
            return ((16 as i32)).wrapping_neg();
        }
        (*(q_req)).current_req_info = req_info;
        preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
        pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
        ce_burst_size = ((*(pce_dev)).ce_bam_info).ce_burst_size;
        totallen_in = (((*(areq)).cryptlen).wrapping_add((*(q_req)).assoclen));
        if (((*(q_req)).dir) == ((0 as u32))) {
            (*(q_req)).cryptlen = (*(areq)).cryptlen;
            out_len = (((*(areq)).cryptlen).wrapping_add(authsize));
            hw_pad_out = ((((((authsize).wrapping_add(((((ce_burst_size) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((ce_burst_size) as u32)).wrapping_sub((((1 as i32)) as u32)))))))).wrapping_sub(authsize));
        } else {
            (*(q_req)).cryptlen = (((*(areq)).cryptlen).wrapping_sub(authsize));
            out_len = (*(q_req)).cryptlen;
            hw_pad_out = authsize;
        }
        if ((((*(pce_dev)).ce_bam_info).minor_version) == ((0 as u32))) {
            (*(preq_info)).src_nents = count_sg((*(areq)).src, ((totallen_in) as i32));
        } else {
            (*(preq_info)).src_nents = count_sg((*(areq)).src, (((((*(areq)).cryptlen).wrapping_add((*(areq)).assoclen))) as i32));
        }
        if ((*(q_req)).assoclen) != 0 {
            (*(preq_info)).assoc_nents = count_sg((*(q_req)).asg, (((*(q_req)).assoclen) as i32));
            qce_dma_map_sg((*(pce_dev)).pdev, (*(q_req)).asg, (*(preq_info)).assoc_nents, (((1 as i32)) as u32));
            (*(preq_info)).asg = (*(q_req)).asg;
        } else {
            (*(preq_info)).assoc_nents = (0 as i32);
            (*(preq_info)).asg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
        }
        qce_dma_map_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
        if (((*(areq)).src) != ((*(areq)).dst)) {
            (*(preq_info)).dst_nents = count_sg((*(areq)).dst, ((((out_len).wrapping_add((*(areq)).assoclen))) as i32));
            qce_dma_map_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
        } else {
            (*(preq_info)).dst_nents = (*(preq_info)).src_nents;
        }
        if (*(pce_dev)).support_cmd_dscr {
            cmdlistinfo = _ce_get_cipher_cmdlistinfo(pce_dev, req_info, q_req);
            if ((cmdlistinfo) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info))) {
                { {
}
_printk(((b"\x013QCE50: %s: Unsupported cipher algorithm %d, mode %d\n\0".as_ptr()) as *const u8), ((b"_qce_aead_ccm_req\0".as_ptr()) as *const u8), (*(q_req)).alg, (*(q_req)).mode) };
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            }
            rc = _ce_setup_cipher(pce_dev, q_req, totallen_in, (*(q_req)).assoclen, cmdlistinfo);
        } else {
            rc = _ce_setup_cipher_direct(pce_dev, q_req, totallen_in, (*(q_req)).assoclen);
        }
        if ((rc) < ((0 as i32))) {
            break '__lbl_bad;
        }
        (*(preq_info)).mode = (*(q_req)).mode;
        (*(preq_info)).areq = (*(q_req)).areq;
        (*(preq_info)).qce_cb = (*(q_req)).qce_cb;
        (*(preq_info)).dir = (((*(q_req)).dir) as i32);
        (*(preq_info)).xfer_type = (((2 as i32)) as u32);
        (*(preq_info)).req_len = totallen_in;
        _qce_sps_iovec_count_init(pce_dev, req_info);
        if ((((((*(pce_dev)).support_cmd_dscr) as i32)) != 0) && (!(cmdlistinfo).is_null())) {
            rc = _qce_sps_add_cmd(pce_dev, (((1024 as i32)) as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        if ((((*(pce_dev)).ce_bam_info).minor_version) == ((0 as u32))) {
            break '__lbl_bad;
        } else {
            if ((*(q_req)).assoclen) != 0 {
                rc = _qce_sps_add_sg_data(pce_dev, (*(q_req)).asg, (*(q_req)).assoclen, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
                if (rc) != 0 {
                    break '__lbl_bad;
                }
            }
            rc = _qce_sps_add_sg_data_off(pce_dev, (*(areq)).src, (*(areq)).cryptlen, (*(areq)).assoclen, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
            _qce_ccm_get_around_input(pce_dev, preq_info, (*(q_req)).dir);
            if (*(pce_dev)).no_get_around {
                rc = _qce_sps_add_cmd(pce_dev, (((512 as i32)) as u32), (((&raw mut ((*(pce_sps_data)).cmdlistptr).unlock_all_pipes)) as *mut qce_cmdlist_info), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
                if (rc) != 0 {
                    break '__lbl_bad;
                }
            }
            rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).ignore_buffer) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (*(q_req)).assoclen, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            rc = _qce_sps_add_sg_data_off(pce_dev, (*(areq)).dst, out_len, (*(areq)).assoclen, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).ignore_buffer) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), hw_pad_out, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            if ((((((*(pce_dev)).no_get_around) as i32)) != 0) || (((totallen_in) <= ((((32704 as i32)) as u32))))) {
                rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
                if (rc) != 0 {
                    break '__lbl_bad;
                }
                (*(pce_sps_data)).producer_state = (((2 as i32)) as u32);
            } else {
                (*(pce_sps_data)).producer_state = (0 as u32);
            }
            _qce_ccm_get_around_output(pce_dev, preq_info, (*(q_req)).dir);
            select_mode(pce_dev, preq_info);
            rc = _qce_sps_transfer(pce_dev, req_info);
            { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
        }
        if (rc) != 0 {
            break '__lbl_bad;
        }
        return (0 as i32);
    } // label: bad
    if ((*(preq_info)).assoc_nents) != 0 {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(q_req)).asg, (*(preq_info)).assoc_nents, (((1 as i32)) as u32));
    }
    if ((*(preq_info)).src_nents) != 0 {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
    }
    if (((*(areq)).src) != ((*(areq)).dst)) {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
    }
    qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 5365
unsafe extern "C" fn _qce_suspend(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    let mut sps_pipe_info: *mut sps_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_pipe);
    let mut i: i32 = (0 as i32);
    if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return ((19 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((i) == ((0 as i32)))) && ((!((*(pce_dev)).kernel_pipes_support)))) {
                continue '__kf_loop_1;
            } else {
                if ((((i) > ((0 as i32)))) && ((!((*(pce_dev)).offload_pipes_support)))) {
                    break '__kf_loop_1;
                }
            }
            if (!(((*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            sps_pipe_info = ((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))).pipe;
            sps_disconnect(sps_pipe_info);
            sps_pipe_info = ((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))).pipe;
            sps_disconnect(sps_pipe_info);
        }
    }
    return (0 as i32);
}

// source line 5391
unsafe extern "C" fn _qce_resume(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    let mut sps_pipe_info: *mut sps_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_pipe);
    let mut sps_connect_info: *mut sps_connect = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sps_connect);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    rc = ((19 as i32)).wrapping_neg();
    if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((i) == ((0 as i32)))) && ((!((*(pce_dev)).kernel_pipes_support)))) {
                continue '__kf_loop_1;
            } else {
                if ((((i) > ((0 as i32)))) && ((!((*(pce_dev)).offload_pipes_support)))) {
                    break '__kf_loop_1;
                }
            }
            if (!(((*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            sps_pipe_info = ((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))).pipe;
            sps_connect_info = (((&raw mut ((*((((&raw mut ((*(pce_dev)).ce_bam_info).consumer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))).connect)) as *mut sps_connect);
            memset(((*(sps_connect_info)).desc).base, (0 as i32), ((((*(sps_connect_info)).desc).size) as u64));
            rc = sps_connect(sps_pipe_info, sps_connect_info);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QCE50: %s: sps_connect() fail pipe=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"_qce_resume\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
                return rc;
            }
            sps_pipe_info = ((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))).pipe;
            sps_connect_info = (((&raw mut ((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))).connect)) as *mut sps_connect);
            memset(((*(sps_connect_info)).desc).base, (0 as i32), ((((*(sps_connect_info)).desc).size) as u64));
            rc = sps_connect(sps_pipe_info, sps_connect_info);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QCE50: %s: sps_connect() fail pipe=0x%lx, rc = %d\n\0".as_ptr()) as *const u8), ((b"_qce_resume\0".as_ptr()) as *const u8), ((sps_pipe_info) as u64), rc) };
            }
            rc = sps_register_event(sps_pipe_info, (((&raw mut ((*((((&raw mut ((*(pce_dev)).ce_bam_info).producer)) as *mut qce_sps_ep_conn_data)).wrapping_offset((i) as isize))).event)) as *mut sps_register_event));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013QCE50: %s: Producer cb registration failed rc = %d\n\0".as_ptr()) as *const u8), ((b"_qce_resume\0".as_ptr()) as *const u8), rc) };
            }
        }
    }
    qce_enable_clock_gating(pce_dev);
    return rc;
}

// source line 5442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_aead_req(mut handle: *mut core::ffi::c_void, mut q_req: *mut qce_req) -> i32 {
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut areq: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut authsize: u32 = 0 as u32;
    let mut aead: *mut crypto_aead = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_aead);
    let mut ivsize: u32 = 0 as u32;
    let mut totallen: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut req_info: i32 = 0 as i32;
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    '__lbl_bad: {
        pce_dev = ((handle) as *mut qce_device);
        rc = (0 as i32);
        cmdlistinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
        req_info = ((1 as i32)).wrapping_neg();
        if (((*(q_req)).mode) == ((((4 as i32)) as u32))) {
            return _qce_aead_ccm_req(handle, q_req);
        }
        req_info = qce_alloc_req_info(pce_dev);
        if ((req_info) < ((0 as i32))) {
            return ((16 as i32)).wrapping_neg();
        }
        (*(q_req)).current_req_info = req_info;
        preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
        pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
        areq = (((*(q_req)).areq) as *mut aead_request);
        aead = crypto_aead_reqtfm(areq);
        ivsize = crypto_aead_ivsize(aead);
        (*(q_req)).ivsize = ivsize;
        authsize = (*(q_req)).authsize;
        if (((*(q_req)).dir) == ((0 as u32))) {
            (*(q_req)).cryptlen = (*(areq)).cryptlen;
        } else {
            (*(q_req)).cryptlen = (((*(areq)).cryptlen).wrapping_sub(authsize));
        }
        if (((*(q_req)).cryptlen) > ((((!((0 as u32)))).wrapping_sub((*(areq)).assoclen)))) {
            { {
}
_printk(((b"\x013QCE50: %s: Integer overflow on total aead req length.\n\0".as_ptr()) as *const u8), ((b"qce_aead_req\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        totallen = (((*(q_req)).cryptlen).wrapping_add((*(areq)).assoclen));
        if (*(pce_dev)).support_cmd_dscr {
            cmdlistinfo = _ce_get_aead_cmdlistinfo(pce_dev, req_info, q_req);
            if ((cmdlistinfo) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info))) {
                { {
}
_printk(((b"\x013QCE50: %s: Unsupported aead ciphering algorithm %d, mode %d, ciphering key length %d, auth digest size %d\n\0".as_ptr()) as *const u8), ((b"qce_aead_req\0".as_ptr()) as *const u8), (*(q_req)).alg, (*(q_req)).mode, (*(q_req)).encklen, (*(q_req)).authsize) };
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            }
            rc = _ce_setup_aead(pce_dev, q_req, totallen, (*(areq)).assoclen, cmdlistinfo);
            if ((rc) < ((0 as i32))) {
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            }
        }
        (*(preq_info)).src_nents = count_sg((*(areq)).src, ((totallen) as i32));
        qce_dma_map_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
        if (((*(areq)).src) != ((*(areq)).dst)) {
            (*(preq_info)).dst_nents = count_sg((*(areq)).dst, ((totallen) as i32));
            qce_dma_map_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
        }
        (*(preq_info)).areq = (*(q_req)).areq;
        (*(preq_info)).qce_cb = (*(q_req)).qce_cb;
        (*(preq_info)).dir = (((*(q_req)).dir) as i32);
        (*(preq_info)).asg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
        (*(preq_info)).offload_op = (0 as u32);
        (*(preq_info)).xfer_type = (((2 as i32)) as u32);
        (*(preq_info)).req_len = totallen;
        _qce_sps_iovec_count_init(pce_dev, req_info);
        if (*(pce_dev)).support_cmd_dscr {
            rc = _qce_sps_add_cmd(pce_dev, (((1024 as i32)) as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        } else {
            rc = _ce_setup_aead_direct(pce_dev, q_req, totallen, (*(areq)).assoclen);
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        (*(preq_info)).mode = (*(q_req)).mode;
        if ((((*(pce_dev)).ce_bam_info).minor_version) == ((0 as u32))) {
            rc = _qce_sps_add_sg_data(pce_dev, (*(areq)).src, totallen, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
            rc = _qce_sps_add_sg_data(pce_dev, (*(areq)).dst, totallen, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            if ((totallen) > ((((32704 as i32)) as u32))) {
                _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
                (*(pce_sps_data)).producer_state = (0 as u32);
            } else {
                rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
                if (rc) != 0 {
                    break '__lbl_bad;
                }
                _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
                (*(pce_sps_data)).producer_state = (((2 as i32)) as u32);
            }
            rc = _qce_sps_transfer(pce_dev, req_info);
        } else {
            rc = _qce_sps_add_sg_data(pce_dev, (*(areq)).src, totallen, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
            if (*(pce_dev)).no_get_around {
                rc = _qce_sps_add_cmd(pce_dev, (((512 as i32)) as u32), (((&raw mut ((*(pce_sps_data)).cmdlistptr).unlock_all_pipes)) as *mut qce_cmdlist_info), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
                if (rc) != 0 {
                    break '__lbl_bad;
                }
            }
            rc = _qce_sps_add_sg_data(pce_dev, (*(areq)).dst, totallen, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
            if ((((((*(pce_dev)).no_get_around) as i32)) != 0) || (((totallen) <= ((((32704 as i32)) as u32))))) {
                rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
                if (rc) != 0 {
                    break '__lbl_bad;
                }
                (*(pce_sps_data)).producer_state = (((2 as i32)) as u32);
            } else {
                (*(pce_sps_data)).producer_state = (0 as u32);
            }
            select_mode(pce_dev, preq_info);
            rc = _qce_sps_transfer(pce_dev, req_info);
            { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
        }
        if (rc) != 0 {
            break '__lbl_bad;
        }
        return (0 as i32);
    } // label: bad
    if ((*(preq_info)).src_nents) != 0 {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
    }
    if (((*(areq)).src) != ((*(areq)).dst)) {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
    }
    qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 5634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_ablk_cipher_req(mut handle: *mut core::ffi::c_void, mut c_req: *mut qce_req) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut areq: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut req_info: i32 = 0 as i32;
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    '__lbl_bad: {
        rc = (0 as i32);
        pce_dev = ((handle) as *mut qce_device);
        areq = (((*(c_req)).areq) as *mut skcipher_request);
        cmdlistinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
        req_info = ((1 as i32)).wrapping_neg();
        req_info = qce_alloc_req_info(pce_dev);
        if ((req_info) < ((0 as i32))) {
            return ((16 as i32)).wrapping_neg();
        }
        (*(c_req)).current_req_info = req_info;
        preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
        pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
        (*(preq_info)).src_nents = (0 as i32);
        (*(preq_info)).dst_nents = (0 as i32);
        (*(preq_info)).src_nents = count_sg((*(areq)).src, (((*(areq)).cryptlen) as i32));
        if (!(is_offload_op((((*(c_req)).offload_op) as i32)))) {
            qce_dma_map_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
        }
        if (((*(areq)).src) != ((*(areq)).dst)) {
            (*(preq_info)).dst_nents = count_sg((*(areq)).dst, (((*(areq)).cryptlen) as i32));
            if (!(is_offload_op((((*(c_req)).offload_op) as i32)))) {
                qce_dma_map_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
            }
        } else {
            (*(preq_info)).dst_nents = (*(preq_info)).src_nents;
        }
        (*(preq_info)).dir = (((*(c_req)).dir) as i32);
        if ((((((((*(pce_dev)).ce_bam_info).minor_version) == ((0 as u32)))) && ((((*(preq_info)).dir) == ((1 as i32)))))) && ((((*(c_req)).mode) == ((0 as u32))))) {
            memcpy((((((&raw mut (*(preq_info)).dec_iv)) as *mut u8)) as *mut core::ffi::c_void), ((((((sg_virt((*(areq)).src)) as *mut u8)).wrapping_offset(((*((*(areq)).src)).length) as isize)).wrapping_offset((((16 as i32)) as isize).wrapping_neg())) as *const core::ffi::c_void), (((16 as i32)) as u64));
        }
        if (*(pce_dev)).support_cmd_dscr {
            cmdlistinfo = _ce_get_cipher_cmdlistinfo(pce_dev, req_info, c_req);
            if ((cmdlistinfo) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info))) {
                { {
}
_printk(((b"\x013QCE50: %s: Unsupported cipher algorithm %d, mode %d\n\0".as_ptr()) as *const u8), ((b"qce_ablk_cipher_req\0".as_ptr()) as *const u8), (*(c_req)).alg, (*(c_req)).mode) };
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            }
            rc = _ce_setup_cipher(pce_dev, c_req, (*(areq)).cryptlen, (0 as u32), cmdlistinfo);
        } else {
            rc = _ce_setup_cipher_direct(pce_dev, c_req, (*(areq)).cryptlen, (0 as u32));
        }
        if ((rc) < ((0 as i32))) {
            break '__lbl_bad;
        }
        (*(preq_info)).mode = (*(c_req)).mode;
        (*(preq_info)).offload_op = (*(c_req)).offload_op;
        (*(preq_info)).areq = ((areq) as *mut core::ffi::c_void);
        (*(preq_info)).qce_cb = (*(c_req)).qce_cb;
        (*(preq_info)).xfer_type = (((1 as i32)) as u32);
        (*(preq_info)).req_len = (*(areq)).cryptlen;
        _qce_sps_iovec_count_init(pce_dev, req_info);
        if ((((((*(pce_dev)).support_cmd_dscr) as i32)) != 0) && (!(cmdlistinfo).is_null())) {
            rc = _qce_sps_add_cmd(pce_dev, (((1024 as i32)) as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        rc = _qce_sps_add_data((*((*(areq)).src)).dma_address, (*(areq)).cryptlen, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
        if (*(pce_dev)).no_get_around {
            rc = _qce_sps_add_cmd(pce_dev, (((512 as i32)) as u32), (((&raw mut ((*(pce_sps_data)).cmdlistptr).unlock_all_pipes)) as *mut qce_cmdlist_info), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        rc = _qce_sps_add_data((*((*(areq)).dst)).dma_address, (*(areq)).cryptlen, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        if ((((((*(pce_dev)).no_get_around) as i32)) != 0) || ((((*(areq)).cryptlen) <= ((((32704 as i32)) as u32))))) {
            (*(pce_sps_data)).producer_state = (((2 as i32)) as u32);
            if (!(is_offload_op((((*(c_req)).offload_op) as i32)))) {
                rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
                if (rc) != 0 {
                    break '__lbl_bad;
                }
            }
        } else {
            (*(pce_sps_data)).producer_state = (0 as u32);
        }
        select_mode(pce_dev, preq_info);
        rc = _qce_sps_transfer(pce_dev, req_info);
        { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
        if (rc) != 0 {
            break '__lbl_bad;
        }
        return (0 as i32);
    } // label: bad
    if (!(is_offload_op((((*(c_req)).offload_op) as i32)))) {
        if (((*(areq)).src) != ((*(areq)).dst)) {
            if ((*(preq_info)).dst_nents) != 0 {
                qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).dst, (*(preq_info)).dst_nents, (((2 as i32)) as u32));
            }
        }
        if ((*(preq_info)).src_nents) != 0 {
            qce_dma_unmap_sg((*(pce_dev)).pdev, (*(areq)).src, (*(preq_info)).src_nents, (((if (((*(areq)).src) == ((*(areq)).dst)) { (0 as i32) } else { (1 as i32) })) as u32));
        }
    }
    qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 5778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_process_sha_req(mut handle: *mut core::ffi::c_void, mut sreq: *mut qce_sha_req) -> i32 {
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut rc: i32 = 0 as i32;
    let mut areq: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut req_info: i32 = 0 as i32;
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut is_dummy: bool = false;
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    '__lbl_bad: {
        pce_dev = ((handle) as *mut qce_device);
        cmdlistinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
        req_info = ((1 as i32)).wrapping_neg();
        is_dummy = ((0 as i32)) != 0;
        if (!(!(sreq).is_null())) {
            sreq = (((&raw mut ((*(pce_dev)).dummyreq).sreq)) as *mut qce_sha_req);
            req_info = (8 as i32);
            is_dummy = ((1 as i32)) != 0;
        } else {
            req_info = qce_alloc_req_info(pce_dev);
            if ((req_info) < ((0 as i32))) {
                return ((16 as i32)).wrapping_neg();
            }
        }
        (*(sreq)).current_req_info = req_info;
        areq = (((*(sreq)).areq) as *mut ahash_request);
        preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
        pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
        (*(preq_info)).src_nents = count_sg((*(sreq)).src, (((*(sreq)).size) as i32));
        qce_dma_map_sg((*(pce_dev)).pdev, (*(sreq)).src, (*(preq_info)).src_nents, (((1 as i32)) as u32));
        if (*(pce_dev)).support_cmd_dscr {
            cmdlistinfo = _ce_get_hash_cmdlistinfo(pce_dev, req_info, sreq);
            if ((cmdlistinfo) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info))) {
                { {
}
_printk(((b"\x013QCE50: %s: Unsupported hash algorithm %d\n\0".as_ptr()) as *const u8), ((b"qce_process_sha_req\0".as_ptr()) as *const u8), (*(sreq)).alg) };
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            }
            rc = _ce_setup_hash(pce_dev, sreq, cmdlistinfo);
        } else {
            rc = _ce_setup_hash_direct(pce_dev, sreq);
        }
        if ((rc) < ((0 as i32))) {
            break '__lbl_bad;
        }
        (*(preq_info)).areq = ((areq) as *mut core::ffi::c_void);
        (*(preq_info)).qce_cb = (*(sreq)).qce_cb;
        (*(preq_info)).offload_op = (0 as u32);
        (*(preq_info)).xfer_type = (0 as u32);
        (*(preq_info)).req_len = (*(sreq)).size;
        _qce_sps_iovec_count_init(pce_dev, req_info);
        if ((((((*(pce_dev)).support_cmd_dscr) as i32)) != 0) && (!(cmdlistinfo).is_null())) {
            rc = _qce_sps_add_cmd(pce_dev, (((1024 as i32)) as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        rc = _qce_sps_add_sg_data(pce_dev, (*(areq)).src, (*(areq)).nbytes, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        if (!(((*(areq)).nbytes) != 0)) {
            rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).ignore_buffer) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), ((((*(pce_dev)).ce_bam_info).ce_burst_size) as u32), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
        if (*(pce_dev)).no_get_around {
            rc = _qce_sps_add_cmd(pce_dev, (((512 as i32)) as u32), (((&raw mut ((*(pce_sps_data)).cmdlistptr).unlock_all_pipes)) as *mut qce_cmdlist_info), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        if is_dummy {
            _qce_set_flag((((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer), (((32768 as i32)) as u32));
            rc = _qce_sps_transfer(pce_dev, req_info);
        } else {
            select_mode(pce_dev, preq_info);
            rc = _qce_sps_transfer(pce_dev, req_info);
            { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
        }
        if (rc) != 0 {
            break '__lbl_bad;
        }
        return (0 as i32);
    } // label: bad
    if ((*(preq_info)).src_nents) != 0 {
        qce_dma_unmap_sg((*(pce_dev)).pdev, (*(sreq)).src, (*(preq_info)).src_nents, (((1 as i32)) as u32));
    }
    qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 5891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_f8_req(mut handle: *mut core::ffi::c_void, mut req: *mut qce_f8_req, mut cookie: *mut core::ffi::c_void, mut qce_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>) -> i32 {
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut key_stream_mode: bool = false;
    let mut dst: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut req_info: i32 = 0 as i32;
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    '__lbl_bad: {
        pce_dev = ((handle) as *mut qce_device);
        req_info = ((1 as i32)).wrapping_neg();
        req_info = qce_alloc_req_info(pce_dev);
        if ((req_info) < ((0 as i32))) {
            return ((16 as i32)).wrapping_neg();
        }
        (*(req)).current_req_info = req_info;
        preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
        pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
        match (((*(req)).algorithm) as i128) {
            0 => '__kf_sw_1: {
                cmdlistinfo = (((&raw mut ((*(pce_sps_data)).cmdlistptr).f8_kasumi)) as *mut qce_cmdlist_info);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                cmdlistinfo = (((&raw mut ((*(pce_sps_data)).cmdlistptr).f8_snow3g)) as *mut qce_cmdlist_info);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            },
        }
        key_stream_mode = (((*(req)).data_in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)));
        if (((((key_stream_mode) as i32)) != 0) || ((((((*(req)).bearer) as i32)) >= ((31 as i32))))) {
            qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
            return ((22 as i32)).wrapping_neg();
        }
        (*(preq_info)).phy_ota_src = dma_map_single_attrs((*(pce_dev)).pdev, (((*(req)).data_in) as *mut core::ffi::c_void), (((*(req)).data_len) as u64), (((if (((*(req)).data_in) == ((*(req)).data_out)) { (0 as i32) } else { (1 as i32) })) as u32), (0 as u64));
        if (((*(req)).data_in) != ((*(req)).data_out)) {
            dst = dma_map_single_attrs((*(pce_dev)).pdev, (((*(req)).data_out) as *mut core::ffi::c_void), (((*(req)).data_len) as u64), (((2 as i32)) as u32), (0 as u64));
            (*(preq_info)).phy_ota_dst = dst;
        } else {
            dst = (*(preq_info)).phy_ota_src;
            (*(preq_info)).phy_ota_dst = (0 as u64);
        }
        (*(preq_info)).ota_size = (((*(req)).data_len) as u32);
        if (*(pce_dev)).support_cmd_dscr {
            rc = _ce_f8_setup(pce_dev, req, key_stream_mode, (((1 as i32)) as u16), (0 as u16), (*(req)).data_len, cmdlistinfo);
        } else {
            rc = _ce_f8_setup_direct(pce_dev, req, key_stream_mode, (((1 as i32)) as u16), (0 as u16), (*(req)).data_len);
        }
        if ((rc) < ((0 as i32))) {
            break '__lbl_bad;
        }
        (*(preq_info)).areq = cookie;
        (*(preq_info)).qce_cb = qce_cb;
        (*(preq_info)).offload_op = (0 as u32);
        (*(preq_info)).xfer_type = (((3 as i32)) as u32);
        (*(preq_info)).req_len = (((*(req)).data_len) as u32);
        _qce_sps_iovec_count_init(pce_dev, req_info);
        if (*(pce_dev)).support_cmd_dscr {
            rc = _qce_sps_add_cmd(pce_dev, (((1024 as i32)) as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        rc = _qce_sps_add_data((((((*(preq_info)).phy_ota_src) as u32)) as u64), (((*(req)).data_len) as u32), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
        rc = _qce_sps_add_cmd(pce_dev, (((512 as i32)) as u32), (((&raw mut ((*(pce_sps_data)).cmdlistptr).unlock_all_pipes)) as *mut qce_cmdlist_info), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        rc = _qce_sps_add_data(((((dst) as u32)) as u64), (((*(req)).data_len) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        select_mode(pce_dev, preq_info);
        rc = _qce_sps_transfer(pce_dev, req_info);
        { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
        if (rc) != 0 {
            break '__lbl_bad;
        }
        return (0 as i32);
    } // label: bad
    if (((*(preq_info)).phy_ota_dst) != ((0 as u64))) {
        dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_dst, (((*(req)).data_len) as u64), (((2 as i32)) as u32), (0 as u64));
    }
    if (((*(preq_info)).phy_ota_src) != ((0 as u64))) {
        dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_src, (((*(req)).data_len) as u64), (((if (((*(req)).data_in) == ((*(req)).data_out)) { (0 as i32) } else { (1 as i32) })) as u32), (0 as u64));
    }
    qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 6024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_f8_multi_pkt_req(mut handle: *mut core::ffi::c_void, mut mreq: *mut qce_f8_multi_pkt_req, mut cookie: *mut core::ffi::c_void, mut qce_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>) -> i32 {
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut num_pkt: u16 = 0 as u16;
    let mut cipher_start: u16 = 0 as u16;
    let mut cipher_size: u16 = 0 as u16;
    let mut req: *mut qce_f8_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_f8_req);
    let mut total: u32 = 0 as u32;
    let mut dst: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut req_info: i32 = 0 as i32;
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    '__lbl_bad: {
        pce_dev = ((handle) as *mut qce_device);
        num_pkt = (*(mreq)).num_pkt;
        cipher_start = (*(mreq)).cipher_start;
        cipher_size = (*(mreq)).cipher_size;
        req = (((&raw mut (*(mreq)).qce_f8_req)) as *mut qce_f8_req);
        dst = (0 as u64);
        rc = (0 as i32);
        req_info = ((1 as i32)).wrapping_neg();
        req_info = qce_alloc_req_info(pce_dev);
        if ((req_info) < ((0 as i32))) {
            return ((16 as i32)).wrapping_neg();
        }
        (*(req)).current_req_info = req_info;
        preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
        pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
        match (((*(req)).algorithm) as i128) {
            0 => '__kf_sw_1: {
                cmdlistinfo = (((&raw mut ((*(pce_sps_data)).cmdlistptr).f8_kasumi)) as *mut qce_cmdlist_info);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                cmdlistinfo = (((&raw mut ((*(pce_sps_data)).cmdlistptr).f8_snow3g)) as *mut qce_cmdlist_info);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            },
        }
        total = ((((((num_pkt) as i32)).wrapping_mul((((*(req)).data_len) as i32)))) as u32);
        (*(preq_info)).phy_ota_src = dma_map_single_attrs((*(pce_dev)).pdev, (((*(req)).data_in) as *mut core::ffi::c_void), ((total) as u64), (((if (((*(req)).data_in) == ((*(req)).data_out)) { (0 as i32) } else { (1 as i32) })) as u32), (0 as u64));
        if (((*(req)).data_in) != ((*(req)).data_out)) {
            dst = dma_map_single_attrs((*(pce_dev)).pdev, (((*(req)).data_out) as *mut core::ffi::c_void), ((total) as u64), (((2 as i32)) as u32), (0 as u64));
            (*(preq_info)).phy_ota_dst = dst;
        } else {
            dst = (*(preq_info)).phy_ota_src;
            (*(preq_info)).phy_ota_dst = (0 as u64);
        }
        (*(preq_info)).ota_size = total;
        if (*(pce_dev)).support_cmd_dscr {
            rc = _ce_f8_setup(pce_dev, req, ((0 as i32)) != 0, num_pkt, cipher_start, cipher_size, cmdlistinfo);
        } else {
            rc = _ce_f8_setup_direct(pce_dev, req, ((0 as i32)) != 0, num_pkt, cipher_start, cipher_size);
        }
        if (rc) != 0 {
            break '__lbl_bad;
        }
        (*(preq_info)).areq = cookie;
        (*(preq_info)).qce_cb = qce_cb;
        (*(preq_info)).offload_op = (0 as u32);
        (*(preq_info)).xfer_type = (((3 as i32)) as u32);
        (*(preq_info)).req_len = total;
        _qce_sps_iovec_count_init(pce_dev, req_info);
        if (*(pce_dev)).support_cmd_dscr {
            rc = _qce_sps_add_cmd(pce_dev, (((1024 as i32)) as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            break '__lbl_bad;
        }
        rc = _qce_sps_add_data((((((*(preq_info)).phy_ota_src) as u32)) as u64), total, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
        rc = _qce_sps_add_cmd(pce_dev, (((512 as i32)) as u32), (((&raw mut ((*(pce_sps_data)).cmdlistptr).unlock_all_pipes)) as *mut qce_cmdlist_info), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        rc = _qce_sps_add_data(((((dst) as u32)) as u64), total, (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        select_mode(pce_dev, preq_info);
        rc = _qce_sps_transfer(pce_dev, req_info);
        { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
        if ((rc) == ((0 as i32))) {
            return (0 as i32);
        }
    } // label: bad
    if ((*(preq_info)).phy_ota_dst) != 0 {
        dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_dst, ((total) as u64), (((2 as i32)) as u32), (0 as u64));
    }
    dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_src, ((total) as u64), (((if (((*(req)).data_in) == ((*(req)).data_out)) { (0 as i32) } else { (1 as i32) })) as u32), (0 as u64));
    qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 6150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_f9_req(mut handle: *mut core::ffi::c_void, mut req: *mut qce_f9_req, mut cookie: *mut core::ffi::c_void, mut qce_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>) -> i32 {
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut rc: i32 = 0 as i32;
    let mut cmdlistinfo: *mut qce_cmdlist_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_cmdlist_info);
    let mut req_info: i32 = 0 as i32;
    let mut pce_sps_data: *mut ce_sps_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sps_data);
    let mut preq_info: *mut ce_request_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_request_info);
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    '__lbl_bad: {
        pce_dev = ((handle) as *mut qce_device);
        req_info = ((1 as i32)).wrapping_neg();
        req_info = qce_alloc_req_info(pce_dev);
        if ((req_info) < ((0 as i32))) {
            return ((16 as i32)).wrapping_neg();
        }
        (*(req)).current_req_info = req_info;
        preq_info = (((((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((req_info) as isize))) as *mut ce_request_info);
        pce_sps_data = (((&raw mut (*(preq_info)).ce_sps)) as *mut ce_sps_data);
        match (((*(req)).algorithm) as i128) {
            0 => '__kf_sw_1: {
                cmdlistinfo = (((&raw mut ((*(pce_sps_data)).cmdlistptr).f9_kasumi)) as *mut qce_cmdlist_info);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                cmdlistinfo = (((&raw mut ((*(pce_sps_data)).cmdlistptr).f9_snow3g)) as *mut qce_cmdlist_info);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            },
        }
        (*(preq_info)).phy_ota_src = dma_map_single_attrs((*(pce_dev)).pdev, (((*(req)).message) as *mut core::ffi::c_void), (((*(req)).msize) as u64), (((1 as i32)) as u32), (0 as u64));
        (*(preq_info)).ota_size = (((*(req)).msize) as u32);
        if (*(pce_dev)).support_cmd_dscr {
            rc = _ce_f9_setup(pce_dev, req, cmdlistinfo);
        } else {
            rc = _ce_f9_setup_direct(pce_dev, req);
        }
        if ((rc) < ((0 as i32))) {
            break '__lbl_bad;
        }
        (*(preq_info)).areq = cookie;
        (*(preq_info)).qce_cb = qce_cb;
        (*(preq_info)).offload_op = (0 as u32);
        (*(preq_info)).xfer_type = (((4 as i32)) as u32);
        (*(preq_info)).req_len = (((*(req)).msize) as u32);
        _qce_sps_iovec_count_init(pce_dev, req_info);
        if (*(pce_dev)).support_cmd_dscr {
            rc = _qce_sps_add_cmd(pce_dev, (((1024 as i32)) as u32), cmdlistinfo, (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
            if (rc) != 0 {
                break '__lbl_bad;
            }
        }
        rc = _qce_sps_add_data((((((*(preq_info)).phy_ota_src) as u32)) as u64), (((*(req)).msize) as u32), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        _qce_set_flag((((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer), (((20480 as i32)) as u32));
        rc = _qce_sps_add_cmd(pce_dev, (((512 as i32)) as u32), (((&raw mut ((*(pce_sps_data)).cmdlistptr).unlock_all_pipes)) as *mut qce_cmdlist_info), (((&raw mut (*(pce_sps_data)).in_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        rc = _qce_sps_add_data((((*(pce_dev)).coh_pmem).wrapping_add((((((*(pce_sps_data)).result_dump) as u64)).wrapping_sub((((*(pce_dev)).coh_vmem) as u64))))), (((128 as i32)) as u32), (((&raw mut (*(pce_sps_data)).out_transfer)) as *mut sps_transfer));
        if (rc) != 0 {
            break '__lbl_bad;
        }
        select_mode(pce_dev, preq_info);
        rc = _qce_sps_transfer(pce_dev, req_info);
        { let mut __ai_ptr: *mut u32 = (((&raw mut (*(pce_dev)).owner)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } };
        if (rc) != 0 {
            break '__lbl_bad;
        }
        return (0 as i32);
    } // label: bad
    dma_unmap_single_attrs((*(pce_dev)).pdev, (*(preq_info)).phy_ota_src, (((*(req)).msize) as u64), (((1 as i32)) as u32), (0 as u64));
    qce_free_req_info(pce_dev, req_info, ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 6240
unsafe extern "C" fn __qce_get_device_tree_data(mut pdev: *mut platform_device, mut pce_dev: *mut qce_device) -> i32 {
    let mut resource: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_err_getting_bam_info: {
        '__lbl_err_dev: {
            rc = (0 as i32);
            i = (0 as i32);
            (*(pce_dev)).is_shared = ((of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,ce-hw-shared\0".as_ptr()) as *const u8))) as i32);
            (*(pce_dev)).support_hw_key = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,ce-hw-key\0".as_ptr()) as *const u8));
            (*(pce_dev)).use_sw_aes_cbc_ecb_ctr_algo = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,use-sw-aes-cbc-ecb-ctr-algo\0".as_ptr()) as *const u8));
            (*(pce_dev)).use_sw_aead_algo = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,use-sw-aead-algo\0".as_ptr()) as *const u8));
            (*(pce_dev)).use_sw_aes_xts_algo = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,use-sw-aes-xts-algo\0".as_ptr()) as *const u8));
            (*(pce_dev)).use_sw_ahash_algo = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,use-sw-ahash-algo\0".as_ptr()) as *const u8));
            (*(pce_dev)).use_sw_hmac_algo = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,use-sw-hmac-algo\0".as_ptr()) as *const u8));
            (*(pce_dev)).use_sw_aes_ccm_algo = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,use-sw-aes-ccm-algo\0".as_ptr()) as *const u8));
            (*(pce_dev)).support_clk_mgmt_sus_res = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,clk-mgmt-sus-res\0".as_ptr()) as *const u8));
            (*(pce_dev)).support_only_core_src_clk = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,support-core-clk-only\0".as_ptr()) as *const u8));
            (*(pce_dev)).request_bw_before_clk = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,request-bw-before-clk\0".as_ptr()) as *const u8));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                }
            }
            (*(pce_dev)).kernel_pipes_support = ((1 as i32)) != 0;
            if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,bam-pipe-pair\0".as_ptr()) as *const u8), (((((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32))) != 0 {
                { {
}
_printk(((b"\x014QCE50: %s: Kernel pipes not supported.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                (*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
                (*(pce_dev)).kernel_pipes_support = ((0 as i32)) != 0;
            }
            if of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,offload-ops-support\0".as_ptr()) as *const u8)) {
                (*(pce_dev)).offload_pipes_support = ((1 as i32)) != 0;
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,bam-pipe-offload-cpb-hlos\0".as_ptr()) as *const u8), (((((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x013QCE50: %s: Fail to get bam offload cpb-hlos pipe pair info.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,bam-pipe-offload-hlos-hlos\0".as_ptr()) as *const u8), (((((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x013QCE50: %s: Fail to get bam offload hlos-hlos info.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,bam-pipe-offload-hlos-hlos-1\0".as_ptr()) as *const u8), (((((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x016QCE50: %s: No bam offload hlos-hlos-1 info.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                }
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,bam-pipe-offload-hlos-cpb\0".as_ptr()) as *const u8), (((((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x013QCE50: %s: Fail to get bam offload hlos-cpb info\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,bam-pipe-offload-hlos-cpb-1\0".as_ptr()) as *const u8), (((((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x016QCE50: %s: No bam offload hlos-cpb-1 info\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                }
            }
            if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,ce-device\0".as_ptr()) as *const u8), (((&raw mut ((*(pce_dev)).ce_bam_info).ce_device)) as *mut u32))) != 0 {
                { {
}
_printk(((b"\x013QCE50: %s: Fail to get CE device information.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,ce-hw-instance\0".as_ptr()) as *const u8), (((&raw mut ((*(pce_dev)).ce_bam_info).ce_hw_instance)) as *mut u32))) != 0 {
                { {
}
_printk(((b"\x013QCE50: %s: Fail to get CE hw instance information.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,bam-ee\0".as_ptr()) as *const u8), (((&raw mut ((*(pce_dev)).ce_bam_info).bam_ee)) as *mut u32))) != 0 {
                { {
}
_printk(((b"\x016QCE50: %s: BAM Apps EE is not defined, setting to default 1\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                ((*(pce_dev)).ce_bam_info).bam_ee = (((1 as i32)) as u32);
            }
            if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,ce-opp-freq\0".as_ptr()) as *const u8), (((&raw mut (*(pce_dev)).ce_opp_freq_hz)) as *mut u32))) != 0 {
                { {
}
_printk(((b"\x016QCE50: %s: CE operating frequency is not defined, setting to default 100MHZ\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                (*(pce_dev)).ce_opp_freq_hz = (((100000000 as i32)) as u32);
            }
            if of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,smmu-s1-enable\0".as_ptr()) as *const u8)) {
                (*(pce_dev)).enable_s1_smmu = ((1 as i32)) != 0;
            }
            (*(pce_dev)).no_clock_support = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,no-clock-support\0".as_ptr()) as *const u8));
            (*(pce_dev)).no_clock_gating = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,no-clk-gating\0".as_ptr()) as *const u8));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut ((*(pce_dev)).ce_bam_info).dest_pipe_index)) as *mut u32)).wrapping_offset((i) as isize)) = (((((2 as i32)) as u32)).wrapping_mul((*((((&raw mut ((*(pce_dev)).ce_bam_info).pipe_pair_index)) as *mut u32)).wrapping_offset((i) as isize))));
                    (*((((&raw mut ((*(pce_dev)).ce_bam_info).src_pipe_index)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((*(pce_dev)).ce_bam_info).dest_pipe_index)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_add((((1 as i32)) as u32)));
                }
            }
            resource = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"crypto-base\0".as_ptr()) as *const u8));
            if !(resource).is_null() {
                (*(pce_dev)).phy_iobase = (((*(resource)).start) as u32);
                (*(pce_dev)).iobase = __ioremap_prot((*(resource)).start, resource_size(((resource) as *const resource)), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                if (!(!((*(pce_dev)).iobase).is_null())) {
                    { {
}
_printk(((b"\x013QCE50: %s: Can not map CRYPTO io memory\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                    return ((12 as i32)).wrapping_neg();
                }
            } else {
                { {
}
_printk(((b"\x013QCE50: %s: CRYPTO HW mem unavailable.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                return ((19 as i32)).wrapping_neg();
            }
            resource = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"crypto-bam-base\0".as_ptr()) as *const u8));
            if !(resource).is_null() {
                (*(pce_dev)).bam_mem = (((*(resource)).start) as u32);
                (*(pce_dev)).bam_mem_size = ((resource_size(((resource) as *const resource))) as u32);
            } else {
                { {
}
_printk(((b"\x013QCE50: %s: CRYPTO BAM mem unavailable.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                rc = ((19 as i32)).wrapping_neg();
                break '__lbl_err_getting_bam_info;
            }
            ((*(pce_dev)).ce_bam_info).bam_irq = ((platform_get_irq(pdev, (0 as u32))) as u32);
            if ((((*(pce_dev)).ce_bam_info).bam_irq) < ((0 as u32))) {
                { {
}
_printk(((b"\x013QCE50: %s: CRYPTO BAM IRQ unavailable.\n\0".as_ptr()) as *const u8), ((b"__qce_get_device_tree_data\0".as_ptr()) as *const u8)) };
                break '__lbl_err_dev;
            }
            return rc;
        } // label: err_dev
        if !(((*(pce_dev)).ce_bam_info).bam_iobase).is_null() {
            iounmap(((((*(pce_dev)).ce_bam_info).bam_iobase) as *mut core::ffi::c_void));
        }
    } // label: err_getting_bam_info
    if !((*(pce_dev)).iobase).is_null() {
        iounmap((((*(pce_dev)).iobase) as *mut core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 6409
unsafe extern "C" fn __qce_init_clk(mut pce_dev: *mut qce_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit_put_core_src_clk: {
        '__lbl_exit_put_core_clk: {
            '__lbl_exit_put_iface_clk: {
                '__lbl_skip_set_rate: {
                    rc = (0 as i32);
                    if (*(pce_dev)).no_clock_support {
                        (0 as i32);
                        return rc;
                    }
                    (*(pce_dev)).ce_core_src_clk = clk_get((*(pce_dev)).pdev, ((b"core_clk_src\0".as_ptr()) as *const u8));
                    if (!(__kforge_is_err((((*(pce_dev)).ce_core_src_clk) as *const core::ffi::c_void)))) {
                        if (*(pce_dev)).request_bw_before_clk {
                            break '__lbl_skip_set_rate;
                        }
                        rc = clk_set_rate((*(pce_dev)).ce_core_src_clk, (((*(pce_dev)).ce_opp_freq_hz) as u64));
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013QCE50: %s: Unable to set the core src clk @%uMhz.\n\0".as_ptr()) as *const u8), ((b"__qce_init_clk\0".as_ptr()) as *const u8), { let __a: u32 = (*(pce_dev)).ce_opp_freq_hz; let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) };
                            break '__lbl_exit_put_core_src_clk;
                        }
                    } else {
                        if (*(pce_dev)).support_only_core_src_clk {
                            rc = ((__kforge_ptr_err((((*(pce_dev)).ce_core_src_clk) as *const core::ffi::c_void))) as i32);
                            (*(pce_dev)).ce_core_src_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                            { {
}
_printk(((b"\x013QCE50: %s: Unable to get CE core src clk\n\0".as_ptr()) as *const u8), ((b"__qce_init_clk\0".as_ptr()) as *const u8)) };
                            return rc;
                        }
                        { {
}
_printk(((b"\x014QCE50: %s: Unable to get CE core src clk, set to NULL\n\0".as_ptr()) as *const u8), ((b"__qce_init_clk\0".as_ptr()) as *const u8)) };
                        (*(pce_dev)).ce_core_src_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                    }
                } // label: skip_set_rate
                if (*(pce_dev)).support_only_core_src_clk {
                    (*(pce_dev)).ce_core_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                    (*(pce_dev)).ce_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                    (*(pce_dev)).ce_bus_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                } else {
                    (*(pce_dev)).ce_core_clk = clk_get((*(pce_dev)).pdev, ((b"core_clk\0".as_ptr()) as *const u8));
                    if __kforge_is_err((((*(pce_dev)).ce_core_clk) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(pce_dev)).ce_core_clk) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013QCE50: %s: Unable to get CE core clk\n\0".as_ptr()) as *const u8), ((b"__qce_init_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_put_core_src_clk;
                    }
                    (*(pce_dev)).ce_clk = clk_get((*(pce_dev)).pdev, ((b"iface_clk\0".as_ptr()) as *const u8));
                    if __kforge_is_err((((*(pce_dev)).ce_clk) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(pce_dev)).ce_clk) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013QCE50: %s: Unable to get CE interface clk\n\0".as_ptr()) as *const u8), ((b"__qce_init_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_put_core_clk;
                    }
                    (*(pce_dev)).ce_bus_clk = clk_get((*(pce_dev)).pdev, ((b"bus_clk\0".as_ptr()) as *const u8));
                    if __kforge_is_err((((*(pce_dev)).ce_bus_clk) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(pce_dev)).ce_bus_clk) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013QCE50: %s: Unable to get CE BUS interface clk\n\0".as_ptr()) as *const u8), ((b"__qce_init_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_put_iface_clk;
                    }
                }
                return rc;
            } // label: exit_put_iface_clk
            if !((*(pce_dev)).ce_clk).is_null() {
                clk_put((*(pce_dev)).ce_clk);
            }
        } // label: exit_put_core_clk
        if !((*(pce_dev)).ce_core_clk).is_null() {
            clk_put((*(pce_dev)).ce_core_clk);
        }
    } // label: exit_put_core_src_clk
    if !((*(pce_dev)).ce_core_src_clk).is_null() {
        clk_put((*(pce_dev)).ce_core_src_clk);
    }
    { {
}
_printk(((b"\x013QCE50: %s: Unable to init CE clks, rc = %d\n\0".as_ptr()) as *const u8), ((b"__qce_init_clk\0".as_ptr()) as *const u8), rc) };
    return rc;
    0 as i32
}

// source line 6482
unsafe extern "C" fn __qce_deinit_clk(mut pce_dev: *mut qce_device) {
    if (*(pce_dev)).no_clock_support {
        (0 as i32);
        return;
    }
    if !((*(pce_dev)).ce_bus_clk).is_null() {
        clk_put((*(pce_dev)).ce_bus_clk);
    }
    if !((*(pce_dev)).ce_clk).is_null() {
        clk_put((*(pce_dev)).ce_clk);
    }
    if !((*(pce_dev)).ce_core_clk).is_null() {
        clk_put((*(pce_dev)).ce_core_clk);
    }
    if !((*(pce_dev)).ce_core_src_clk).is_null() {
        clk_put((*(pce_dev)).ce_core_src_clk);
    }
}

// source line 6499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_enable_clk(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit_disable_core_src_clk: {
        '__lbl_exit_disable_core_clk: {
            '__lbl_exit_disable_ce_clk: {
                pce_dev = ((handle) as *mut qce_device);
                rc = (0 as i32);
                if (*(pce_dev)).no_clock_support {
                    (0 as i32);
                    return rc;
                }
                if !((*(pce_dev)).ce_core_src_clk).is_null() {
                    rc = clk_prepare_enable((*(pce_dev)).ce_core_src_clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QCE50: %s: Unable to enable/prepare CE core src clk\n\0".as_ptr()) as *const u8), ((b"qce_enable_clk\0".as_ptr()) as *const u8)) };
                        return rc;
                    }
                }
                if (*(pce_dev)).support_only_core_src_clk {
                    return rc;
                }
                if !((*(pce_dev)).ce_core_clk).is_null() {
                    rc = clk_prepare_enable((*(pce_dev)).ce_core_clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QCE50: %s: Unable to enable/prepare CE core clk\n\0".as_ptr()) as *const u8), ((b"qce_enable_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_disable_core_src_clk;
                    }
                }
                if !((*(pce_dev)).ce_clk).is_null() {
                    rc = clk_prepare_enable((*(pce_dev)).ce_clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QCE50: %s: Unable to enable/prepare CE iface clk\n\0".as_ptr()) as *const u8), ((b"qce_enable_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_disable_core_clk;
                    }
                }
                if !((*(pce_dev)).ce_bus_clk).is_null() {
                    rc = clk_prepare_enable((*(pce_dev)).ce_bus_clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013QCE50: %s: Unable to enable/prepare CE BUS clk\n\0".as_ptr()) as *const u8), ((b"qce_enable_clk\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_disable_ce_clk;
                    }
                }
                return rc;
            } // label: exit_disable_ce_clk
            if !((*(pce_dev)).ce_clk).is_null() {
                clk_disable_unprepare((*(pce_dev)).ce_clk);
            }
        } // label: exit_disable_core_clk
        if !((*(pce_dev)).ce_core_clk).is_null() {
            clk_disable_unprepare((*(pce_dev)).ce_core_clk);
        }
    } // label: exit_disable_core_src_clk
    if !((*(pce_dev)).ce_core_src_clk).is_null() {
        clk_disable_unprepare((*(pce_dev)).ce_core_src_clk);
    }
    return rc;
    0 as i32
}

// source line 6558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_disable_clk(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    if (*(pce_dev)).no_clock_support {
        (0 as i32);
        return (0 as i32);
    }
    if !((*(pce_dev)).ce_bus_clk).is_null() {
        clk_disable_unprepare((*(pce_dev)).ce_bus_clk);
    }
    if !((*(pce_dev)).ce_clk).is_null() {
        clk_disable_unprepare((*(pce_dev)).ce_clk);
    }
    if !((*(pce_dev)).ce_core_clk).is_null() {
        clk_disable_unprepare((*(pce_dev)).ce_core_clk);
    }
    if !((*(pce_dev)).ce_core_src_clk).is_null() {
        clk_disable_unprepare((*(pce_dev)).ce_core_src_clk);
    }
    return (0 as i32);
}

// source line 6581
unsafe extern "C" fn setup_dummy_req(mut pce_dev: *mut qce_device) -> i32 {
    let mut input: *mut u8 = ((b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopqopqrpqrs\0".as_ptr()) as *mut u8);
    let mut len: i32 = (64 as i32);
    memcpy((((*(pce_dev)).dummyreq_in_buf) as *mut core::ffi::c_void), ((input) as *const core::ffi::c_void), ((len) as u64));
    sg_init_one((((&raw mut ((*(pce_dev)).dummyreq).sg)) as *mut scatterlist), (((*(pce_dev)).dummyreq_in_buf) as *const core::ffi::c_void), ((len) as u32));
    (((*(pce_dev)).dummyreq).sreq).alg = (0 as u32);
    (((*(pce_dev)).dummyreq).sreq).qce_cb = Some(qce_dummy_complete);
    (((*(pce_dev)).dummyreq).sreq).src = (((&raw mut ((*(pce_dev)).dummyreq).sg)) as *mut scatterlist);
    (*((((&raw mut (((*(pce_dev)).dummyreq).sreq).auth_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (((*(pce_dev)).dummyreq).sreq).auth_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (((*(pce_dev)).dummyreq).sreq).auth_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (((*(pce_dev)).dummyreq).sreq).auth_data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (0 as u32);
    (((*(pce_dev)).dummyreq).sreq).first_blk = ((1 as i32)) != 0;
    (((*(pce_dev)).dummyreq).sreq).last_blk = ((1 as i32)) != 0;
    (((*(pce_dev)).dummyreq).sreq).size = ((len) as u32);
    (((*(pce_dev)).dummyreq).sreq).areq = (((((&raw mut ((*(pce_dev)).dummyreq).areq)) as *mut ahash_request)) as *mut core::ffi::c_void);
    (((*(pce_dev)).dummyreq).sreq).flags = (0 as u32);
    (((*(pce_dev)).dummyreq).sreq).authkey = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (((*(pce_dev)).dummyreq).areq).src = (((*(pce_dev)).dummyreq).sreq).src;
    (((*(pce_dev)).dummyreq).areq).nbytes = (((*(pce_dev)).dummyreq).sreq).size;
    return (0 as i32);
}

// source line 6610
unsafe extern "C" fn qce_smmu_init(mut pce_dev: *mut qce_device) -> i32 {
    let mut dev: *mut device = (*(pce_dev)).pdev;
    if (!(!((*(dev)).dma_parms).is_null())) {
        (*(dev)).dma_parms = ((devm_kzalloc(dev, (16u64), (3264 as u32))) as *mut device_dma_parameters);
        if (!(!((*(dev)).dma_parms).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    }
    dma_set_max_seg_size(dev, (((4294967295 as u64)) as u32));
    dma_set_seg_boundary(dev, (18446744073709551615 as u64));
    return (0 as i32);
}

// source line 6626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_open(mut pdev: *mut platform_device, mut rc: *mut i32) -> *mut core::ffi::c_void {
    let mut pce_dev: *mut qce_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qce_device);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut pcedev_no: i32 = (1 as i32);
    '__lbl_err_pce_dev: {
        '__lbl_err_iobase: {
            '__lbl_err_mem: {
                '__lbl_err_enable_clk: {
                    '__lbl_err: {
                        pce_dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((67448u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((67448u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qce_device);
                        if (!(!(pce_dev).is_null())) {
                            (*(rc)) = ((12 as i32)).wrapping_neg();
                            { {
}
_printk(((b"\x013QCE50: %s: Can not allocate memory: %d\n\0".as_ptr()) as *const u8), ((b"qce_open\0".as_ptr()) as *const u8), (*(rc))) };
                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        }
                        (*(pce_dev)).pdev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        mutex_lock((((&raw mut (qce_iomap_mutex))) as *mut mutex));
                        if !(((*(pdev)).dev).of_node).is_null() {
                            (*(rc)) = __qce_get_device_tree_data(pdev, pce_dev);
                            if ((*(rc))) != 0 {
                                break '__lbl_err_pce_dev;
                            }
                        } else {
                            (*(rc)) = ((22 as i32)).wrapping_neg();
                            { {
}
_printk(((b"\x013QCE50: %s: Device Node not found.\n\0".as_ptr()) as *const u8), ((b"qce_open\0".as_ptr()) as *const u8)) };
                            break '__lbl_err_pce_dev;
                        }
                        if (*(pce_dev)).enable_s1_smmu {
                            if (qce_smmu_init(pce_dev)) != 0 {
                                (*(rc)) = ((5 as i32)).wrapping_neg();
                                break '__lbl_err_pce_dev;
                            }
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
                                atomic_set((((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).in_use)) as *mut atomic_t), (0 as i32));
                            }
                        }
                        (*(pce_dev)).ce_request_index = (0 as u32);
                        (*(pce_dev)).memsize = (((368640 as u64)) as i32);
                        (*(pce_dev)).coh_vmem = ((dma_alloc_coherent((*(pce_dev)).pdev, (((*(pce_dev)).memsize) as u64), (((&raw mut (*(pce_dev)).coh_pmem)) as *mut u64), (3264 as u32))) as *mut u8);
                        if (((*(pce_dev)).coh_vmem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                            (*(rc)) = ((12 as i32)).wrapping_neg();
                            { {
}
_printk(((b"\x013QCE50: %s: Can not allocate coherent memory for sps data\n\0".as_ptr()) as *const u8), ((b"qce_open\0".as_ptr()) as *const u8)) };
                            break '__lbl_err_iobase;
                        }
                        (*(pce_dev)).iovec_memsize = (((73728 as u64)) as i32);
                        (*(pce_dev)).iovec_vmem = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((*(pce_dev)).iovec_memsize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((*(pce_dev)).iovec_memsize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                        if (((*(pce_dev)).iovec_vmem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                            break '__lbl_err_mem;
                        }
                        (*(pce_dev)).dummyreq_in_buf = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((((64 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((((64 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
                        if (((*(pce_dev)).dummyreq_in_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                            break '__lbl_err_mem;
                        }
                        (*(rc)) = __qce_init_clk(pce_dev);
                        if ((*(rc))) != 0 {
                            break '__lbl_err_mem;
                        }
                        (*(rc)) = qce_enable_clk(((pce_dev) as *mut core::ffi::c_void));
                        if ((*(rc))) != 0 {
                            break '__lbl_err_enable_clk;
                        }
                        if (_probe_ce_engine(pce_dev)) != 0 {
                            (*(rc)) = ((6 as i32)).wrapping_neg();
                            break '__lbl_err;
                        }
                        (*(rc)) = (0 as i32);
                        qce_init_ce_cfg_val(pce_dev);
                        (*(rc)) = qce_sps_init(pce_dev);
                        if ((*(rc))) != 0 {
                            break '__lbl_err;
                        }
                        qce_setup_ce_sps_data(pce_dev);
                        qce_disable_clk(((pce_dev) as *mut core::ffi::c_void));
                        setup_dummy_req(pce_dev);
                        atomic_set((((&raw mut (*(pce_dev)).no_of_queued_req)) as *mut atomic_t), (0 as i32));
                        (*(pce_dev)).mode = (0 as u32);
                        timer_init_key((((&raw mut (*(pce_dev)).timer)) as *mut timer_list), Some(qce_multireq_timeout), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                        ((*(pce_dev)).timer).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((5 as i32)) as u64)));
                        (*(pce_dev)).intr_cadence = (0 as u32);
                        (*(pce_dev)).dev_no = ((pcedev_no) as u32);
                        { let __old = pcedev_no; let __nv = (__old).wrapping_add(1); pcedev_no = __nv; __old };
                        (*(pce_dev)).owner = (0 as u32);
                        qce_enable_clock_gating(pce_dev);
                        mutex_unlock((((&raw mut (qce_iomap_mutex))) as *mut mutex));
                        return ((pce_dev) as *mut core::ffi::c_void);
                    } // label: err
                    qce_disable_clk(((pce_dev) as *mut core::ffi::c_void));
                } // label: err_enable_clk
                __qce_deinit_clk(pce_dev);
            } // label: err_mem
            kfree((((*(pce_dev)).dummyreq_in_buf) as *const core::ffi::c_void));
            kfree((((*(pce_dev)).iovec_vmem) as *const core::ffi::c_void));
            if !((*(pce_dev)).coh_vmem).is_null() {
                dma_free_coherent((*(pce_dev)).pdev, (((*(pce_dev)).memsize) as u64), (((*(pce_dev)).coh_vmem) as *mut core::ffi::c_void), (*(pce_dev)).coh_pmem);
            }
        } // label: err_iobase
        if !((*(pce_dev)).iobase).is_null() {
            iounmap((((*(pce_dev)).iobase) as *mut core::ffi::c_void));
        }
    } // label: err_pce_dev
    mutex_unlock((((&raw mut (qce_iomap_mutex))) as *mut mutex));
    kfree(((pce_dev) as *const core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 6738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_close(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (qce_iomap_mutex))) as *mut mutex));
    qce_enable_clk(((pce_dev) as *mut core::ffi::c_void));
    qce_sps_exit(pce_dev);
    if !((*(pce_dev)).iobase).is_null() {
        iounmap((((*(pce_dev)).iobase) as *mut core::ffi::c_void));
    }
    if !((*(pce_dev)).coh_vmem).is_null() {
        dma_free_coherent((*(pce_dev)).pdev, (((*(pce_dev)).memsize) as u64), (((*(pce_dev)).coh_vmem) as *mut core::ffi::c_void), (*(pce_dev)).coh_pmem);
    }
    kfree((((*(pce_dev)).dummyreq_in_buf) as *const core::ffi::c_void));
    kfree((((*(pce_dev)).iovec_vmem) as *const core::ffi::c_void));
    qce_disable_clk(((pce_dev) as *mut core::ffi::c_void));
    __qce_deinit_clk(pce_dev);
    mutex_unlock((((&raw mut (qce_iomap_mutex))) as *mut mutex));
    kfree(((handle) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 6771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_hw_support(mut handle: *mut core::ffi::c_void, mut ce_support: *mut ce_hw_support) -> i32 {
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    if ((ce_support) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_hw_support))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(ce_support)).sha1_hmac_20 = ((0 as i32)) != 0;
    (*(ce_support)).sha1_hmac = ((0 as i32)) != 0;
    (*(ce_support)).sha256_hmac = ((0 as i32)) != 0;
    (*(ce_support)).sha_hmac = ((1 as i32)) != 0;
    (*(ce_support)).cmac = ((1 as i32)) != 0;
    (*(ce_support)).aes_key_192 = ((0 as i32)) != 0;
    (*(ce_support)).aes_xts = ((1 as i32)) != 0;
    if (((((*(pce_dev)).engines_avail) & ((((396 as i32)) as u32)))) == ((((396 as i32)) as u32))) {
        (*(ce_support)).ota = ((1 as i32)) != 0;
    } else {
        (*(ce_support)).ota = ((0 as i32)) != 0;
    }
    (*(ce_support)).bam = ((1 as i32)) != 0;
    (*(ce_support)).is_shared = ((if (((*(pce_dev)).is_shared) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
    (*(ce_support)).hw_key = (*(pce_dev)).support_hw_key;
    (*(ce_support)).aes_ccm = ((1 as i32)) != 0;
    (*(ce_support)).clk_mgmt_sus_res = (*(pce_dev)).support_clk_mgmt_sus_res;
    (*(ce_support)).req_bw_before_clk = (*(pce_dev)).request_bw_before_clk;
    if (((*(pce_dev)).ce_bam_info).minor_version) != 0 {
        (*(ce_support)).aligned_only = ((0 as i32)) != 0;
    } else {
        (*(ce_support)).aligned_only = ((1 as i32)) != 0;
    }
    (*(ce_support)).use_sw_aes_cbc_ecb_ctr_algo = (*(pce_dev)).use_sw_aes_cbc_ecb_ctr_algo;
    (*(ce_support)).use_sw_aead_algo = (*(pce_dev)).use_sw_aead_algo;
    (*(ce_support)).use_sw_aes_xts_algo = (*(pce_dev)).use_sw_aes_xts_algo;
    (*(ce_support)).use_sw_ahash_algo = (*(pce_dev)).use_sw_ahash_algo;
    (*(ce_support)).use_sw_hmac_algo = (*(pce_dev)).use_sw_hmac_algo;
    (*(ce_support)).use_sw_aes_ccm_algo = (*(pce_dev)).use_sw_aes_ccm_algo;
    (*(ce_support)).ce_device = ((*(pce_dev)).ce_bam_info).ce_device;
    (*(ce_support)).ce_hw_instance = ((*(pce_dev)).ce_bam_info).ce_hw_instance;
    if (*(pce_dev)).no_get_around {
        (*(ce_support)).max_request = (((8 as i32)) as u32);
    } else {
        (*(ce_support)).max_request = (((1 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 6822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qce_dump_req(mut handle: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut req_in_use: bool = false;
    let mut pce_dev: *mut qce_device = ((handle) as *mut qce_device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            req_in_use = (atomic_read((((((&raw mut ((*((((&raw mut (*(pce_dev)).ce_request_info)) as *mut ce_request_info)).wrapping_offset((i) as isize))).in_use)) as *mut atomic_t)) as *const atomic_t))) != 0;
            { {
}
_printk(((b"\x016QCE50: %s: %s: %d %d\n\0".as_ptr()) as *const u8), ((b"qce_dump_req\0".as_ptr()) as *const u8), ((b"qce_dump_req\0".as_ptr()) as *const u8), i, ((req_in_use) as i32)) };
            if req_in_use {
                _qce_dump_descr_fifos(pce_dev, i);
            }
        }
    }
}

