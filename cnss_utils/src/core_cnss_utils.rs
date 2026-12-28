// ===========================================================================
// LAYER 1: Module Core Logic — cnss_utils
// Source: qcom/opensource/wlan/platform/cnss_utils/cnss_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut cnss_utils_priv: *mut cnss_utils_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_utils_priv);
    pub static cnss_utils_mac_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.write = Some(cnss_utils_mac_write);
__init.release = Some(single_release);
__init.open = Some(cnss_utils_mac_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
}
use __globals::cnss_utils_priv;
use __globals::cnss_utils_mac_fops;

core::arch::global_asm!(".globl init_module\n.set init_module, cnss_utils_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, cnss_utils_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_set_wlan_unsafe_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_set_wlan_unsafe_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_get_wlan_unsafe_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_get_wlan_unsafe_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_update_device_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_update_device_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_fmd_status: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_fmd_status ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_register_status_notifier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_register_status_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_wlan_set_dfs_nol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_wlan_set_dfs_nol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_wlan_get_dfs_nol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_wlan_get_dfs_nol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_increment_driver_load_cnt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_increment_driver_load_cnt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_get_driver_load_cnt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_get_driver_load_cnt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_set_wlan_mac_address: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_set_wlan_mac_address ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_set_wlan_derived_mac_address: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_set_wlan_derived_mac_address ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_get_wlan_mac_address: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_get_wlan_mac_address ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_get_wlan_derived_mac_address: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_get_wlan_derived_mac_address ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_set_cc_source: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_set_cc_source ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_get_cc_source: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_get_cc_source ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_utils_smem_mailbox_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_utils_smem_mailbox_write ; .previous");

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_set_wlan_unsafe_channel(mut dev: *mut device, mut unsafe_ch_list: *mut u16, mut ch_count: u16) -> i32 {
    let mut r#priv: *mut cnss_utils_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_utils_priv);
    '__lbl_end: {
        r#priv = cnss_utils_priv;
        if (!(!(r#priv).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex));
        if (((!(!(unsafe_ch_list).is_null()))) || (((((ch_count) as i32)) > ((157 as i32))))) {
            mutex_unlock((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        ((*(r#priv)).unsafe_channel_list).unsafe_ch_count = ch_count;
        if ((((ch_count) as i32)) == ((0 as i32))) {
            break '__lbl_end;
        }
        memcpy((((((&raw mut ((*(r#priv)).unsafe_channel_list).unsafe_ch_list)) as *mut u16)) as *mut core::ffi::c_void), ((unsafe_ch_list) as *const core::ffi::c_void), ((((ch_count) as u64)).wrapping_mul((2u64))));
    } // label: end
    mutex_unlock((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_get_wlan_unsafe_channel(mut dev: *mut device, mut unsafe_ch_list: *mut u16, mut ch_count: *mut u16, mut buf_len: u16) -> i32 {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex));
    if (((!(!(unsafe_ch_list).is_null()))) || ((!(!(ch_count).is_null())))) {
        mutex_unlock((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((buf_len) as u64)) < (((((((*(r#priv)).unsafe_channel_list).unsafe_ch_count) as u64)).wrapping_mul((2u64))))) {
        mutex_unlock((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    (*(ch_count)) = ((*(r#priv)).unsafe_channel_list).unsafe_ch_count;
    memcpy(((unsafe_ch_list) as *mut core::ffi::c_void), (((((&raw mut ((*(r#priv)).unsafe_channel_list).unsafe_ch_list)) as *mut u16)) as *const core::ffi::c_void), ((((((*(r#priv)).unsafe_channel_list).unsafe_ch_count) as u64)).wrapping_mul((2u64))));
    mutex_unlock((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_update_device_type(mut device_type: i32) -> i32 {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).cnss_device_id_lock)) as *mut mutex));
    { {
}
_printk(((b"\x016cnss_utils: cnss_utils: device type:%d\n\0".as_ptr()) as *const u8), device_type) };
    if (((*(r#priv)).cnss_device_type) == (((-1i128) as i32))) {
        (*(r#priv)).cnss_device_type = device_type;
        { {
}
_printk(((b"\x016cnss_utils: cnss_utils: set device type:%d\n\0".as_ptr()) as *const u8), (*(r#priv)).cnss_device_type) };
    } else {
        { {
}
_printk(((b"\x016cnss_utils: cnss_utils: device type already set :%d\n\0".as_ptr()) as *const u8), (*(r#priv)).cnss_device_type) };
    }
    mutex_unlock((((&raw mut (*(r#priv)).cnss_device_id_lock)) as *mut mutex));
    return (*(r#priv)).cnss_device_type;
}

// source line 162
unsafe extern "C" fn cnss_utils_status_update_user(mut status_type: u32, mut status: bool) {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    let mut notifier_ctx: *mut cnss_utils_status_notifier = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_utils_status_notifier);
    let mut i: i32 = 0 as i32;
    notifier_ctx = (((((((&raw mut (*(r#priv)).notifier_ctx)) as *mut cnss_utils_status_notifier)).wrapping_offset((status_type) as isize))) as *mut cnss_utils_status_notifier);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(notifier_ctx)).num_user))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(notifier_ctx)).status_update_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>)).wrapping_offset((i) as isize))).is_some() {
                (((*((((&raw mut (*(notifier_ctx)).status_update_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>)).wrapping_offset((i) as isize))).unwrap_unchecked())((*((((&raw mut (*(notifier_ctx)).cb_ctx)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)), status);
            }
        }
    }
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_fmd_status(mut is_enabled: i32) -> i32 {
    { {
}
_printk(((b"\x016cnss_utils: cnss_utils: FMD status:%d\n\0".as_ptr()) as *const u8), is_enabled) };
    if (is_enabled) != 0 {
        cnss_utils_status_update_user((0 as u32), ((1 as i32)) != 0);
    } else {
        cnss_utils_status_update_user((0 as u32), ((0 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_register_status_notifier(mut status_type: u32, mut status_update_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, mut cb_ctx: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    let mut notifier_ctx: *mut cnss_utils_status_notifier = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_utils_status_notifier);
    let mut num_user: i32 = 0 as i32;
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((status_type) >= ((((1 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    notifier_ctx = (((((((&raw mut (*(r#priv)).notifier_ctx)) as *mut cnss_utils_status_notifier)).wrapping_offset((status_type) as isize))) as *mut cnss_utils_status_notifier);
    num_user = (((*(notifier_ctx)).num_user) as i32);
    if ((num_user) >= ((2 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(notifier_ctx)).status_update_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>)).wrapping_offset((num_user) as isize)) = status_update_cb;
    (*((((&raw mut (*(notifier_ctx)).cb_ctx)) as *mut *mut core::ffi::c_void)).wrapping_offset((num_user) as isize)) = cb_ctx;
    { let __lp = ((&raw mut (*(notifier_ctx)).num_user)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_wlan_set_dfs_nol(mut dev: *mut device, mut info: *const core::ffi::c_void, mut info_len: u16) -> i32 {
    let mut temp: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut old_nol_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dfs_info: *mut cnss_dfs_nol_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_dfs_nol_info);
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(info).is_null()))) || ((!((info_len) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    temp = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(info, ((info_len) as u64), (2080 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(info, ((info_len) as u64), (2080 as u32));
}
_res } };
    if (!(!(temp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    spin_lock_bh((((&raw mut (*(r#priv)).dfs_nol_info_lock)) as *mut spinlock));
    dfs_info = (((&raw mut (*(r#priv)).dfs_nol_info)) as *mut cnss_dfs_nol_info);
    old_nol_info = (*(dfs_info)).dfs_nol_info;
    (*(dfs_info)).dfs_nol_info = temp;
    (*(dfs_info)).dfs_nol_info_len = info_len;
    spin_unlock_bh((((&raw mut (*(r#priv)).dfs_nol_info_lock)) as *mut spinlock));
    kfree(((old_nol_info) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_wlan_get_dfs_nol(mut dev: *mut device, mut info: *mut core::ffi::c_void, mut info_len: u16) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut dfs_info: *mut cnss_dfs_nol_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_dfs_nol_info);
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(info).is_null()))) || ((!((info_len) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    spin_lock_bh((((&raw mut (*(r#priv)).dfs_nol_info_lock)) as *mut spinlock));
    dfs_info = (((&raw mut (*(r#priv)).dfs_nol_info)) as *mut cnss_dfs_nol_info);
    if (((!(!((*(dfs_info)).dfs_nol_info).is_null()))) || ((((((*(dfs_info)).dfs_nol_info_len) as i32)) == ((0 as i32))))) {
        spin_unlock_bh((((&raw mut (*(r#priv)).dfs_nol_info_lock)) as *mut spinlock));
        return ((2 as i32)).wrapping_neg();
    }
    len = { let mut __UNIQUE_ID_x__746: u16 = info_len;
let mut __UNIQUE_ID_y__747: u16 = (*(dfs_info)).dfs_nol_info_len;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__746) as i32)) < (((__UNIQUE_ID_y__747) as i32))) { ((__UNIQUE_ID_x__746) as i32) } else { ((__UNIQUE_ID_y__747) as i32) }) };
    memcpy(info, (((*(dfs_info)).dfs_nol_info) as *const core::ffi::c_void), ((len) as u64));
    spin_unlock_bh((((&raw mut (*(r#priv)).dfs_nol_info_lock)) as *mut spinlock));
    return len;
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_increment_driver_load_cnt(mut dev: *mut device) {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (*(r#priv)).driver_load_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_get_driver_load_cnt(mut dev: *mut device) -> i32 {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (*(r#priv)).driver_load_cnt;
}

// source line 304
unsafe extern "C" fn set_wlan_mac_address(mut mac_list: *const u8, mut len: u32, mut r#type: u32) -> i32 {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    let mut no_of_mac_addr: u32 = 0 as u32;
    let mut addr: *mut cnss_wlan_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_mac_addr);
    let mut iter: i32 = 0 as i32;
    let mut temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((len) == ((0 as u32)))) || ((({ let __a: u32 = len; let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u32))))) {
        { {
}
_printk(((b"\x013cnss_utils: Invalid length %d\n\0".as_ptr()) as *const u8), len) };
        return ((22 as i32)).wrapping_neg();
    }
    no_of_mac_addr = { let __a: u32 = len; let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((no_of_mac_addr) > ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013cnss_utils: Exceed maximum supported MAC address %u %u\n\0".as_ptr()) as *const u8), (4 as i32), no_of_mac_addr) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((r#type) == ((0 as u32))) {
        addr = (((&raw mut (*(r#priv)).wlan_mac_addr)) as *mut cnss_wlan_mac_addr);
    } else {
        addr = (((&raw mut (*(r#priv)).wlan_der_mac_addr)) as *mut cnss_wlan_mac_addr);
    }
    if ((*(addr)).no_of_mac_addr_set) != 0 {
        { {
}
_printk(((b"\x013cnss_utils: WLAN MAC address is already set, num %d type %d\n\0".as_ptr()) as *const u8), (*(addr)).no_of_mac_addr_set, r#type) };
        return (0 as i32);
    }
    (*(addr)).no_of_mac_addr_set = no_of_mac_addr;
    temp = (((((((((((&raw mut (*(addr)).mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    {
        iter = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __nv }; { let __old = temp; let __nv = __old.wrapping_offset(((6 as i32)) as isize); temp = __nv; __nv } }; { let __old = mac_list; let __nv = __old.wrapping_offset(((6 as i32)) as isize); mac_list = __nv; __nv } }; }
            if !(((((iter) as u32)) < (no_of_mac_addr))) { break '__kf_loop_1; }
            ether_addr_copy(temp, mac_list);
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_set_wlan_mac_address(mut mac_list: *const u8, mut len: u32) -> i32 {
    return set_wlan_mac_address(mac_list, len, (0 as u32));
}

// source line 358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_set_wlan_derived_mac_address(mut mac_list: *const u8, mut len: u32) -> i32 {
    return set_wlan_mac_address(mac_list, len, (((1 as i32)) as u32));
}

// source line 365
unsafe extern "C" fn get_wlan_mac_address(mut dev: *mut device, mut num: *mut u32, mut r#type: u32) -> *mut u8 {
    let mut r#priv: *mut cnss_utils_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_utils_priv);
    let mut addr: *mut cnss_wlan_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_mac_addr);
    '__lbl_out: {
        r#priv = cnss_utils_priv;
        addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_mac_addr);
        if (!(!(r#priv).is_null())) {
            break '__lbl_out;
        }
        if ((r#type) == ((0 as u32))) {
            addr = (((&raw mut (*(r#priv)).wlan_mac_addr)) as *mut cnss_wlan_mac_addr);
        } else {
            addr = (((&raw mut (*(r#priv)).wlan_der_mac_addr)) as *mut cnss_wlan_mac_addr);
        }
        if (!(((*(addr)).no_of_mac_addr_set) != 0)) {
            { {
}
_printk(((b"\x013cnss_utils: WLAN MAC address is not set, type %d\n\0".as_ptr()) as *const u8), r#type) };
            break '__lbl_out;
        }
        (*(num)) = (*(addr)).no_of_mac_addr_set;
        return (((((((((((&raw mut (*(addr)).mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    } // label: out
    (*(num)) = (0 as u32);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_get_wlan_mac_address(mut dev: *mut device, mut num: *mut u32) -> *mut u8 {
    return get_wlan_mac_address(dev, num, (0 as u32));
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_get_wlan_derived_mac_address(mut dev: *mut device, mut num: *mut u32) -> *mut u8 {
    return get_wlan_mac_address(dev, num, (((1 as i32)) as u32));
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_set_cc_source(mut dev: *mut device, mut cc_source: u32) {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return;
    }
    (*(r#priv)).cc_source = cc_source;
}

// source line 416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_get_cc_source(mut dev: *mut device) -> u32 {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    return (*(r#priv)).cc_source;
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_utils_smem_mailbox_write(mut dev: *mut device, mut flags: i32, mut data: *const u8, mut len: u32) -> i32 {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(r#priv)).smem_mailbox_initialized)) {
        if ((smem_mailbox_start((*(r#priv)).smem_mailbox_id, (Option::<unsafe extern "C" fn(u16)>::None))) != ((1 as i32))) {
            { {
}
_printk(((b"\x013cnss_utils: Didn't init smem mailbox properly\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        } else {
            (*(r#priv)).smem_mailbox_initialized = ((1 as i32)) != 0;
        }
    }
    return smem_mailbox_write((*(r#priv)).smem_mailbox_id, flags, ((data) as *mut u8), ((len) as u16));
}

// source line 448
unsafe extern "C" fn cnss_utils_mac_write(mut fp: *mut file, mut user_buf: *const u8, mut count: u64, mut off: *mut i64) -> i64 {
    let mut r#priv: *mut cnss_utils_priv = (((*((((*(fp)).private_data) as *mut seq_file))).private) as *mut cnss_utils_priv);
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut input: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_type: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_address: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dest_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val: u8 = 0 as u8;
    let mut delim: *const u8 = ((b"\n\0".as_ptr()) as *const u8);
    let mut len: u64 = (0 as u64);
    let mut temp: [u8; 3] = [0u8, 0u8, 0u8];
    len = { let mut __UNIQUE_ID_x__759: u64 = count;
let mut __UNIQUE_ID_y__760: u64 = (127 as u64);
(if ((__UNIQUE_ID_x__759) < (__UNIQUE_ID_y__760)) { __UNIQUE_ID_x__759 } else { __UNIQUE_ID_y__760 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), len)) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    input = (((&raw mut (buf))) as *mut u8);
    mac_type = strsep((((&raw mut (input))) as *mut *mut u8), delim);
    if (!(!(mac_type).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(input).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mac_address = strsep((((&raw mut (input))) as *mut *mut u8), delim);
    if (!(!(mac_address).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (strcmp(((b"0x\0".as_ptr()) as *const u8), ((mac_address) as *const u8))) != 0 {
        { {
}
_printk(((b"\x013cnss_utils: Invalid MAC prefix\n\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    len = strlen(((mac_address) as *const u8));
    { let __old = mac_address; let __nv = __old.wrapping_offset(((2 as i32)) as isize); mac_address = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u64)); len = __nv; __nv };
    if ((((((len) < ((((12 as i32)) as u64)))) || (((len) > ((((48 as i32)) as u64)))))) || ((({ let __a: u64 = len; let __b: u64 = (((12 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u64))))) {
        { {
}
_printk(((b"\x013cnss_utils: Invalid MAC address length %zu\n\0".as_ptr()) as *const u8), len) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!((strcmp(((b"provisioned\0".as_ptr()) as *const u8), ((mac_type) as *const u8))) != 0)) {
        dest_mac = (((((((((((&raw mut ((*(r#priv)).wlan_mac_addr).mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        ((*(r#priv)).wlan_mac_addr).no_of_mac_addr_set = (({ let __a: u64 = len; let __b: u64 = (((12 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    } else {
        if (!((strcmp(((b"derived\0".as_ptr()) as *const u8), ((mac_type) as *const u8))) != 0)) {
            dest_mac = (((((((((((&raw mut ((*(r#priv)).wlan_der_mac_addr).mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            ((*(r#priv)).wlan_der_mac_addr).no_of_mac_addr_set = (({ let __a: u64 = len; let __b: u64 = (((12 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        } else {
            { {
}
_printk(((b"\x013cnss_utils: Invalid MAC address type %s\n\0".as_ptr()) as *const u8), mac_type) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    '__kf_loop_1: while ({ let __old = len; let __nv = (__old).wrapping_sub(1); len = __nv; __old }) != 0 {
        (*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*({ let __old = mac_address; let __nv = (__old).wrapping_offset(1); mac_address = __nv; __old }));
        (*((((&raw mut (temp))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*({ let __old = mac_address; let __nv = (__old).wrapping_offset(1); mac_address = __nv; __old }));
        if (kstrtou8((((((&raw mut (temp))) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((&raw mut (val))) as *mut u8))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        (*({ let __old = dest_mac; let __nv = (__old).wrapping_offset(1); dest_mac = __nv; __old })) = val;
    }
    return ((count) as i64);
}

// source line 514
unsafe extern "C" fn cnss_utils_mac_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut i: i32 = 0 as i32;
    let mut r#priv: *mut cnss_utils_priv = (((*(s)).private) as *mut cnss_utils_priv);
    let mut addr: *mut cnss_wlan_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_mac_addr);
    addr = (((&raw mut (*(r#priv)).wlan_mac_addr)) as *mut cnss_wlan_mac_addr);
    if ((*(addr)).no_of_mac_addr_set) != 0 {
        seq_puts(s, ((b"\nProvisioned MAC addresseses\n\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(addr)).no_of_mac_addr_set))) { break '__kf_loop_1; }
                ether_addr_copy((((&raw mut (mac))) as *mut u8), (((((((((&raw mut (*(addr)).mac_addr)) as *mut [u8; 6])).wrapping_offset((i) as isize))) as *mut u8)) as *const u8));
                seq_printf(s, ((b"MAC_ADDR:%02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
    }
    addr = (((&raw mut (*(r#priv)).wlan_der_mac_addr)) as *mut cnss_wlan_mac_addr);
    if ((*(addr)).no_of_mac_addr_set) != 0 {
        seq_puts(s, ((b"\nDerived MAC addresseses\n\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(addr)).no_of_mac_addr_set))) { break '__kf_loop_2; }
                ether_addr_copy((((&raw mut (mac))) as *mut u8), (((((((((&raw mut (*(addr)).mac_addr)) as *mut [u8; 6])).wrapping_offset((i) as isize))) as *mut u8)) as *const u8));
                seq_printf(s, ((b"MAC_ADDR:%02x:%02x:%02x:%02x:%02x:%02x\n\0".as_ptr()) as *const u8), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 546
unsafe extern "C" fn cnss_utils_mac_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(cnss_utils_mac_show), (*(inode)).i_private);
}

// source line 560
unsafe extern "C" fn cnss_utils_debugfs_create(mut r#priv: *mut cnss_utils_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut root_dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_out: {
        ret = (0 as i32);
        root_dentry = debugfs_create_dir(((b"cnss_utils\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((root_dentry) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((root_dentry) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013cnss_utils: Unable to create debugfs %d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        (*(r#priv)).root_dentry = root_dentry;
        debugfs_create_file_full(((b"mac_address\0".as_ptr()) as *const u8), (((384 as i32)) as u16), root_dentry, ((r#priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cnss_utils_mac_fops))) as *const file_operations));
    } // label: out
    return ret;
    0 as i32
}

// source line 587
unsafe extern "C" fn cnss_utils_is_valid_dt_node_found() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_node_with_property((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,wlan\0".as_ptr()) as *const u8));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_node_with_property(dn, ((b"qcom,wlan\0".as_ptr()) as *const u8)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                break '__kf_loop_1;
            }
        }
    }
    if !(dn).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 603
unsafe extern "C" fn cnss_utils_smem_mailbox_init() {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    (*(r#priv)).smem_mailbox_id = (0 as i32);
    (*(r#priv)).smem_mailbox_initialized = ((0 as i32)) != 0;
}

// source line 611
unsafe extern "C" fn cnss_utils_smem_mailbox_deinit() {
    let mut r#priv: *mut cnss_utils_priv = cnss_utils_priv;
    smem_mailbox_stop((*(r#priv)).smem_mailbox_id);
}

// source line 627
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn cnss_utils_init() -> i32 {
    let mut r#priv: *mut cnss_utils_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_utils_priv);
    if (!(cnss_utils_is_valid_dt_node_found())) {
        { {
}
_printk(((b"\x013cnss_utils: device node not found!\n\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    r#priv = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((520u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((520u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_utils_priv);
    if (!(!(r#priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(r#priv)).cc_source = (0 as u32);
    (*(r#priv)).cnss_device_type = ((-1i128) as i32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).unsafe_channel_list_lock)) as *mut mutex), ((b"&priv->unsafe_channel_list_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).cnss_device_id_lock)) as *mut mutex), ((b"&priv->cnss_device_id_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*(r#priv)).dfs_nol_info_lock)) as *mut spinlock));
        (*((((&raw mut (*(r#priv)).dfs_nol_info_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    cnss_utils_debugfs_create(r#priv);
    cnss_utils_priv = r#priv;
    cnss_utils_smem_mailbox_init();
    return (0 as i32);
}

// source line 651
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn cnss_utils_exit() {
    cnss_utils_smem_mailbox_deinit();
    kfree(((cnss_utils_priv) as *const core::ffi::c_void));
    cnss_utils_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_utils_priv);
}

