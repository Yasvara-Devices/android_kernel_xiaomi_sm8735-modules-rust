// ===========================================================================
// LAYER 1: Module Core Logic — debug
// Source: qcom/opensource/wlan/platform/icnss2/debug.c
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
    pub static mut icnss_ipc_log_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    #[unsafe(no_mangle)]
    pub static mut icnss_ipc_log_long_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    #[unsafe(no_mangle)]
    pub static mut icnss_ipc_log_smp2p_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    #[unsafe(no_mangle)]
    pub static mut icnss_ipc_soc_wake_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static icnss_regwrite_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.write = Some(icnss_regwrite_write);
__init.open = Some(icnss_regwrite_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
    pub static icnss_regread_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.write = Some(icnss_regread_write);
__init.open = Some(icnss_regread_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
    pub static icnss_stats_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.write = Some(icnss_stats_write);
__init.release = Some(single_release);
__init.open = Some(icnss_stats_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
    pub static icnss_fw_debug_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.write = Some(icnss_fw_debug_write);
__init.release = Some(single_release);
__init.open = Some(icnss_fw_debug_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
    pub static icnss_control_params_debug_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(seq_read);
__init.write = Some(icnss_control_params_debug_write);
__init.release = Some(single_release);
__init.open = Some(icnss_control_params_debug_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(seq_lseek);
__init } };
}
pub use __globals::icnss_ipc_log_context;
pub use __globals::icnss_ipc_log_long_context;
pub use __globals::icnss_ipc_log_smp2p_context;
pub use __globals::icnss_ipc_soc_wake_context;
use __globals::icnss_regwrite_fops;
use __globals::icnss_regread_fops;
use __globals::icnss_stats_fops;
use __globals::icnss_fw_debug_fops;
use __globals::icnss_control_params_debug_fops;

// source line 21
unsafe extern "C" fn icnss_regwrite_write(mut fp: *mut file, mut user_buf: *const u8, mut count: u64, mut off: *mut i64) -> i64 {
    let mut r#priv: *mut icnss_priv = (((*((((*(fp)).private_data) as *mut seq_file))).private) as *mut icnss_priv);
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut reg_offset: u32 = 0 as u32;
    let mut mem_type: u32 = 0 as u32;
    let mut reg_val: u32 = 0 as u32;
    let mut delim: *const u8 = ((b" \0".as_ptr()) as *const u8);
    let mut ret: i32 = (0 as i32);
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    len = (({ let mut __UNIQUE_ID_x__529: u64 = count;
let mut __UNIQUE_ID_y__530: u64 = (63 as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__529) < (__UNIQUE_ID_y__530)) { __UNIQUE_ID_x__529 } else { __UNIQUE_ID_y__530 }) }) as u32);
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    sptr = (((&raw mut (buf))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(sptr).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (mem_type))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(sptr).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (reg_offset))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (reg_val))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = wlfw_athdiag_write_send_sync_msg(r#priv, reg_offset, mem_type, (((4u64)) as u32), (((((&raw mut (reg_val))) as *mut u32)) as *mut u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 81
unsafe extern "C" fn icnss_regwrite_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = (((*(s)).private) as *mut icnss_priv);
    seq_puts(s, ((b"Usage: echo <mem_type> <offset> <reg_val> > <debugfs>/icnss/reg_write\n\0".as_ptr()) as *const u8));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        seq_puts(s, ((b"Firmware is not ready yet!, wait for FW READY\n\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 93
unsafe extern "C" fn icnss_regwrite_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(icnss_regwrite_show), (*(inode)).i_private);
}

// source line 106
unsafe extern "C" fn icnss_regread_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = (((*(s)).private) as *mut icnss_priv);
    mutex_lock((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex));
    if (!(!((*(r#priv)).diag_reg_read_buf).is_null())) {
        seq_puts(s, ((b"Usage: echo <mem_type> <offset> <data_len> > <debugfs>/icnss/reg_read\n\0".as_ptr()) as *const u8));
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            seq_puts(s, ((b"Firmware is not ready yet!, wait for FW READY\n\0".as_ptr()) as *const u8));
        }
        mutex_unlock((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex));
        return (0 as i32);
    }
    seq_printf(s, ((b"REGREAD: Addr 0x%x Type 0x%x Length 0x%x\n\0".as_ptr()) as *const u8), (*(r#priv)).diag_reg_read_addr, (*(r#priv)).diag_reg_read_mem_type, (*(r#priv)).diag_reg_read_len);
    seq_hex_dump(s, ((b"\0".as_ptr()) as *const u8), (2 as i32), (32 as i32), (4 as i32), (((*(r#priv)).diag_reg_read_buf) as *const core::ffi::c_void), (((*(r#priv)).diag_reg_read_len) as u64), ((0 as i32)) != 0);
    (*(r#priv)).diag_reg_read_len = (0 as u32);
    kfree((((*(r#priv)).diag_reg_read_buf) as *const core::ffi::c_void));
    (*(r#priv)).diag_reg_read_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    mutex_unlock((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 136
unsafe extern "C" fn icnss_regread_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(icnss_regread_show), (*(inode)).i_private);
}

// source line 141
unsafe extern "C" fn icnss_reg_parse(mut user_buf: *const u8, mut count: u64, mut reg_info_ptr: *mut icnss_reg_info) -> i64 {
    let mut buf: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = ((b" \0".as_ptr()) as *const u8);
    let mut len: u32 = (0 as u32);
    if ((user_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    len = (({ let mut __UNIQUE_ID_x__532: u64 = count;
let mut __UNIQUE_ID_y__533: u64 = (63 as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__532) < (__UNIQUE_ID_y__533)) { __UNIQUE_ID_x__532 } else { __UNIQUE_ID_y__533 }) }) as u32);
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    sptr = (((&raw mut (buf))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(sptr).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(reg_info_ptr)).mem_type)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(sptr).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(reg_info_ptr)).reg_offset)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (*(reg_info_ptr)).data_len)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((*(reg_info_ptr)).data_len) == ((0 as u32)))) || ((((*(reg_info_ptr)).data_len) > ((((6144 as i32)) as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 193
unsafe extern "C" fn icnss_regread_write(mut fp: *mut file, mut user_buf: *const u8, mut count: u64, mut off: *mut i64) -> i64 {
    let mut r#priv: *mut icnss_priv = (((*((((*(fp)).private_data) as *mut seq_file))).private) as *mut icnss_priv);
    let mut reg_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    let mut reg_info: icnss_reg_info = core::mem::zeroed::<icnss_reg_info>();
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = ((icnss_reg_parse(user_buf, count, (((&raw mut (reg_info))) as *mut icnss_reg_info))) as i32);
    if (ret) != 0 {
        return ((ret) as i64);
    }
    mutex_lock((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex));
    kfree((((*(r#priv)).diag_reg_read_buf) as *const core::ffi::c_void));
    (*(r#priv)).diag_reg_read_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    reg_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((reg_info).data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((reg_info).data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(reg_buf).is_null())) {
        mutex_unlock((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex));
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    ret = wlfw_athdiag_read_send_sync_msg(r#priv, (reg_info).reg_offset, (reg_info).mem_type, (reg_info).data_len, reg_buf);
    if (ret) != 0 {
        kfree(((reg_buf) as *const core::ffi::c_void));
        mutex_unlock((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex));
        return ((ret) as i64);
    }
    (*(r#priv)).diag_reg_read_addr = (reg_info).reg_offset;
    (*(r#priv)).diag_reg_read_mem_type = (reg_info).mem_type;
    (*(r#priv)).diag_reg_read_len = (reg_info).data_len;
    (*(r#priv)).diag_reg_read_buf = reg_buf;
    mutex_unlock((((&raw mut (*(r#priv)).dev_lock)) as *mut mutex));
    return ((count) as i64);
}

// source line 247
unsafe extern "C" fn icnss_stats_write(mut fp: *mut file, mut buf: *const u8, mut count: u64, mut off: *mut i64) -> i64 {
    let mut r#priv: *mut icnss_priv = (((*((((*(fp)).private_data) as *mut seq_file))).private) as *mut icnss_priv);
    let mut ret: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    ret = kstrtou32_from_user(buf, count, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((ret) == ((0 as i32))) {
        memset((((((&raw mut (*(r#priv)).stats)) as *mut icnss_stats)) as *mut core::ffi::c_void), (0 as i32), (604u64));
    }
    return ((count) as i64);
}

// source line 265
unsafe extern "C" fn icnss_stats_show_rejuvenate_info(mut s: *mut seq_file, mut r#priv: *mut icnss_priv) -> i32 {
    if (((*(r#priv)).stats).rejuvenate_ind) != 0 {
        seq_puts(s, ((b"\n<---------------- Rejuvenate Info ----------------->\n\0".as_ptr()) as *const u8));
        seq_printf(s, ((b"Number of Rejuvenations: %u\n\0".as_ptr()) as *const u8), ((*(r#priv)).stats).rejuvenate_ind);
        seq_printf(s, ((b"Cause for Rejuvenation: 0x%x\n\0".as_ptr()) as *const u8), (((*(r#priv)).cause_for_rejuvenation) as i32));
        seq_printf(s, ((b"Requesting Sub-System: 0x%x\n\0".as_ptr()) as *const u8), (((*(r#priv)).requesting_sub_system) as i32));
        seq_printf(s, ((b"Line Number: %u\n\0".as_ptr()) as *const u8), (((*(r#priv)).line_number) as i32));
        seq_printf(s, ((b"Function Name: %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).function_name)) as *mut u8));
    }
    return (0 as i32);
}

// source line 285
unsafe extern "C" fn icnss_stats_show_irqs(mut s: *mut seq_file, mut r#priv: *mut icnss_priv) -> i32 {
    let mut i: i32 = 0 as i32;
    seq_puts(s, ((b"\n<------------------ IRQ stats ------------------->\n\0".as_ptr()) as *const u8));
    seq_printf(s, ((b"%4s %4s %8s %8s %8s %8s\n\0".as_ptr()) as *const u8), ((b"CE_ID\0".as_ptr()) as *mut u8), ((b"IRQ\0".as_ptr()) as *mut u8), ((b"Request\0".as_ptr()) as *mut u8), ((b"Free\0".as_ptr()) as *mut u8), ((b"Enable\0".as_ptr()) as *mut u8), ((b"Disable\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            seq_printf(s, ((b"%4d: %4u %8u %8u %8u %8u\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(r#priv)).ce_irqs)) as *mut u32)).wrapping_offset((i) as isize)), ((*((((&raw mut ((*(r#priv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((i) as isize))).request, ((*((((&raw mut ((*(r#priv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((i) as isize))).free, ((*((((&raw mut ((*(r#priv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((i) as isize))).enable, ((*((((&raw mut ((*(r#priv)).stats).ce_irqs)) as *mut __anon_rec_91b21beab416)).wrapping_offset((i) as isize))).disable);
        }
    }
    return (0 as i32);
}

// source line 302
unsafe extern "C" fn icnss_stats_show_capability(mut s: *mut seq_file, mut r#priv: *mut icnss_priv) -> i32 {
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        seq_puts(s, ((b"\n<---------------- FW Capability ----------------->\n\0".as_ptr()) as *const u8));
        seq_printf(s, ((b"Chip ID: 0x%x\n\0".as_ptr()) as *const u8), ((*(r#priv)).chip_info).chip_id);
        seq_printf(s, ((b"Chip family: 0x%x\n\0".as_ptr()) as *const u8), ((*(r#priv)).chip_info).chip_family);
        seq_printf(s, ((b"Board ID: 0x%x\n\0".as_ptr()) as *const u8), (*(r#priv)).board_id);
        seq_printf(s, ((b"SOC Info: 0x%x\n\0".as_ptr()) as *const u8), (*(r#priv)).soc_id);
        seq_printf(s, ((b"Firmware Version: 0x%x\n\0".as_ptr()) as *const u8), ((*(r#priv)).fw_version_info).fw_version);
        seq_printf(s, ((b"Firmware Build Timestamp: %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*(r#priv)).fw_version_info).fw_build_timestamp)) as *mut u8));
        seq_printf(s, ((b"Firmware Build ID: %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(r#priv)).fw_build_id)) as *mut u8));
        seq_printf(s, ((b"RD card chain cap: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).rd_card_chain_cap);
        seq_printf(s, ((b"PHY HE channel width cap: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).phy_he_channel_width_cap);
        seq_printf(s, ((b"PHY QAM cap: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).phy_qam_cap);
    }
    return (0 as i32);
}

// source line 329
unsafe extern "C" fn icnss_stats_show_events(mut s: *mut seq_file, mut r#priv: *mut icnss_priv) -> i32 {
    let mut i: i32 = 0 as i32;
    seq_puts(s, ((b"\n<----------------- Events stats ------------------->\n\0".as_ptr()) as *const u8));
    seq_printf(s, ((b"%24s %16s %16s\n\0".as_ptr()) as *const u8), ((b"Events\0".as_ptr()) as *mut u8), ((b"Posted\0".as_ptr()) as *mut u8), ((b"Processed\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((19 as i32)))) { break '__kf_loop_1; }
            seq_printf(s, ((b"%24s %16u %16u\n\0".as_ptr()) as *const u8), icnss_driver_event_to_str(((i) as u32)), ((*((((&raw mut ((*(r#priv)).stats).events)) as *mut __anon_rec_451d66722a8a)).wrapping_offset((i) as isize))).posted, ((*((((&raw mut ((*(r#priv)).stats).events)) as *mut __anon_rec_451d66722a8a)).wrapping_offset((i) as isize))).processed);
        }
    }
    return (0 as i32);
}

// source line 344
unsafe extern "C" fn icnss_get_serial_id(mut r#priv: *mut icnss_priv) -> u64 {
    let mut msb: u32 = ((*(r#priv)).serial_id).serial_id_msb;
    let mut lsb: u32 = ((*(r#priv)).serial_id).serial_id_lsb;
    { let __old = msb; let __nv = (__old & ((((65535 as i32)) as u32))); msb = __nv; __nv };
    return ((((((msb) as u64)) << (((32 as i32)) as u32))) | (((lsb) as u64)));
}

// source line 353
unsafe extern "C" fn icnss_stats_show_state(mut s: *mut seq_file, mut r#priv: *mut icnss_priv) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut skip: i32 = (0 as i32);
    let mut state: u64 = 0 as u64;
    seq_printf(s, ((b"\nSerial Number: 0x%llx\0".as_ptr()) as *const u8), icnss_get_serial_id(r#priv));
    seq_printf(s, ((b"\nState: 0x%lx(\0".as_ptr()) as *const u8), (*(r#priv)).state);
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u64 = (*(r#priv)).state; state = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = state; let __nv = (__old >> (((1 as i32)) as u32)); state = __nv; __nv }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
            if !(((state) != ((0 as u64)))) { break '__kf_loop_1; }
            if (!((((state) & ((((1 as i32)) as u64)))) != 0)) {
                continue '__kf_loop_1;
            }
            if ({ let __old = skip; let __nv = (__old).wrapping_add(1); skip = __nv; __old }) != 0 {
                seq_puts(s, ((b" | \0".as_ptr()) as *const u8));
            }
            match ((i) as i128) {
                0 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW CONN\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                1 => '__kf_sw_2: {
                    seq_puts(s, ((b"POWER ON\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                2 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW READY\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                3 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER PROBED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                4 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW TEST MODE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                5 => '__kf_sw_2: {
                    seq_puts(s, ((b"PM SUSPEND\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                6 => '__kf_sw_2: {
                    seq_puts(s, ((b"PM SUSPEND NOIRQ\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                7 => '__kf_sw_2: {
                    seq_puts(s, ((b"SSR REGISTERED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                8 => '__kf_sw_2: {
                    seq_puts(s, ((b"PDR REGISTERED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                9 => '__kf_sw_2: {
                    seq_puts(s, ((b"PD RESTART\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                10 => '__kf_sw_2: {
                    seq_puts(s, ((b"WLAN FW EXISTS\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                11 => '__kf_sw_2: {
                    seq_puts(s, ((b"SHUTDOWN DONE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                12 => '__kf_sw_2: {
                    seq_puts(s, ((b"HOST TRIGGERED PDR\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                13 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW DOWN\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                14 => '__kf_sw_2: {
                    seq_puts(s, ((b"DRIVER UNLOADING\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                15 => '__kf_sw_2: {
                    seq_puts(s, ((b"FW REJUVENATE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                16 => '__kf_sw_2: {
                    seq_puts(s, ((b"MODE ON DONE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                17 => '__kf_sw_2: {
                    seq_puts(s, ((b"BLOCK SHUTDOWN\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                18 => '__kf_sw_2: {
                    seq_puts(s, ((b"PDR TRIGGERED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                19 => '__kf_sw_2: {
                    seq_puts(s, ((b"IMS_CONNECTED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                20 => '__kf_sw_2: {
                    seq_puts(s, ((b"DEL SERVER\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                21 => '__kf_sw_2: {
                    seq_puts(s, ((b"COLD BOOT CALIBRATION\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                22 => '__kf_sw_2: {
                    seq_puts(s, ((b"DMS_CONNECTED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                23 => '__kf_sw_2: {
                    seq_puts(s, ((b"SLATE SSR REGISTERED\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                24 => '__kf_sw_2: {
                    seq_puts(s, ((b"ICNSS SLATE UP\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                25 => '__kf_sw_2: {
                    seq_puts(s, ((b"ICNSS SLATE READY\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                26 => '__kf_sw_2: {
                    seq_puts(s, ((b"ICNSS LOW POWER\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                27 => '__kf_sw_2: {
                    seq_puts(s, ((b"ICNSS_SOC_WAKE_DONE\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                },
                28 => '__kf_sw_2: {
                    seq_puts(s, ((b"ICNSS_REBOOT_REGISTERED\0".as_ptr()) as *const u8));
                },
                _ => {}
            }
            seq_printf(s, ((b"UNKNOWN-%d\0".as_ptr()) as *const u8), i);
        }
    }
    seq_puts(s, ((b")\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 468
unsafe extern "C" fn icnss_stats_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = (((*(s)).private) as *mut icnss_priv);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"ind_register_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).ind_register_req);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"ind_register_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).ind_register_resp);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"ind_register_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).ind_register_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"cap_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).cap_req);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"cap_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).cap_resp);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"cap_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).cap_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pin_connect_result\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pin_connect_result);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"cfg_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).cfg_req);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"cfg_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).cfg_resp);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"cfg_req_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).cfg_req_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"mode_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).mode_req);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"mode_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).mode_resp);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"mode_req_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).mode_req_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"ini_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).ini_req);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"ini_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).ini_resp);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"ini_req_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).ini_req_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"recovery.pdr_fw_crash\0".as_ptr()) as *mut u8), (((*(r#priv)).stats).recovery).pdr_fw_crash);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"recovery.pdr_host_error\0".as_ptr()) as *mut u8), (((*(r#priv)).stats).recovery).pdr_host_error);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"recovery.root_pd_crash\0".as_ptr()) as *mut u8), (((*(r#priv)).stats).recovery).root_pd_crash);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"recovery.root_pd_shutdown\0".as_ptr()) as *mut u8), (((*(r#priv)).stats).recovery).root_pd_shutdown);
    seq_puts(s, ((b"\n<------------------ PM stats ------------------->\n\0".as_ptr()) as *const u8));
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_suspend\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_suspend);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_suspend_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_suspend_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_resume\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_resume);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_resume_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_resume_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_suspend_noirq\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_suspend_noirq);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_suspend_noirq_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_suspend_noirq_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_resume_noirq\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_resume_noirq);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_resume_noirq_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_resume_noirq_err);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_stay_awake\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_stay_awake);
    seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"pm_relax\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).pm_relax);
    if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
        seq_puts(s, ((b"\n<------------------ MSA stats ------------------->\n\0".as_ptr()) as *const u8));
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"msa_info_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).msa_info_req);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"msa_info_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).msa_info_resp);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"msa_info_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).msa_info_err);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"msa_ready_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).msa_ready_req);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"msa_ready_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).msa_ready_resp);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"msa_ready_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).msa_ready_err);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"msa_ready_ind\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).msa_ready_ind);
        seq_puts(s, ((b"\n<------------------ Rejuvenate stats ------------------->\n\0".as_ptr()) as *const u8));
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"rejuvenate_ind\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).rejuvenate_ind);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"rejuvenate_ack_req\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).rejuvenate_ack_req);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"rejuvenate_ack_resp\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).rejuvenate_ack_resp);
        seq_printf(s, ((b"%24s: %u\n\0".as_ptr()) as *const u8), ((b"rejuvenate_ack_err\0".as_ptr()) as *mut u8), ((*(r#priv)).stats).rejuvenate_ack_err);
        icnss_stats_show_rejuvenate_info(s, r#priv);
    }
    icnss_stats_show_irqs(s, r#priv);
    icnss_stats_show_capability(s, r#priv);
    icnss_stats_show_events(s, r#priv);
    icnss_stats_show_state(s, r#priv);
    return (0 as i32);
}

// source line 536
unsafe extern "C" fn icnss_stats_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(icnss_stats_show), (*(inode)).i_private);
}

// source line 550
unsafe extern "C" fn icnss_fw_debug_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    '__lbl_out: {
        r#priv = (((*(s)).private) as *mut icnss_priv);
        seq_puts(s, ((b"\nUsage: echo <CMD> <VAL> > <DEBUGFS>/icnss/fw_debug\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"\nCMD: test_mode\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: 0 (Test mode disable)\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: 1 (WLAN FW test)\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: 2 (CCPM test)\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: 3 (Trigger Recovery)\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: 4 (allow recursive recovery)\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: 5 (Disallow recursive recovery)\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: 6 (Trigger power supply callback)\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"\nCMD: dynamic_feature_mask\n\0".as_ptr()) as *const u8));
        seq_puts(s, ((b"  VAL: (64 bit feature mask)\n\0".as_ptr()) as *const u8));
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            seq_puts(s, ((b"Firmware is not ready yet, can't run test_mode!\n\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            seq_puts(s, ((b"Machine mode is running, can't run test_mode!\n\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            seq_puts(s, ((b"test_mode is running, can't run test_mode!\n\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
    } // label: out
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 588
unsafe extern "C" fn icnss_test_mode_fw_test_off(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            {
                { {
}
_printk(((b"%sFirmware is not ready yet!, wait for FW READY: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sFirmware is not ready yet!, wait for FW READY: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            {
                { {
}
_printk(((b"%sMachine mode is running, can't run test mode: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sMachine mode is running, can't run test mode: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            {
                { {
}
_printk(((b"%sTest mode not started, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sTest mode not started, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        icnss_wlan_disable((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (((4 as i32)) as u32));
        ret = icnss_hw_power_off(r#priv);
        clear_bit((((4 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    } // label: out
    return ret;
    0 as i32
}

// source line 623
unsafe extern "C" fn icnss_test_mode_fw_test(mut r#priv: *mut icnss_priv, mut mode: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_power_off: {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                {
                    { {
}
_printk(((b"%sFirmware is not ready yet!, wait for FW READY, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sFirmware is not ready yet!, wait for FW READY, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
                }
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                {
                    { {
}
_printk(((b"%sMachine mode is running, can't run test mode, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sMachine mode is running, can't run test mode, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                {
                    { {
}
_printk(((b"%sTest mode already started, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sTest mode already started, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
                }
                ret = ((16 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            ret = icnss_hw_power_on(r#priv);
            if (ret) != 0 {
                break '__lbl_out;
            }
            set_bit((((4 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
            ret = icnss_wlan_enable((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_wlan_enable_cfg), mode, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
            if (ret) != 0 {
                break '__lbl_power_off;
            }
            return (0 as i32);
        } // label: power_off
        icnss_hw_power_off(r#priv);
        clear_bit((((4 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    } // label: out
    return ret;
    0 as i32
}

// source line 670
unsafe extern "C" fn icnss_fw_debug_write(mut fp: *mut file, mut user_buf: *const u8, mut count: u64, mut off: *mut i64) -> i64 {
    let mut r#priv: *mut icnss_priv = (((*((((*(fp)).private_data) as *mut seq_file))).private) as *mut icnss_priv);
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val: u64 = 0 as u64;
    let mut delim: *const u8 = ((b" \0".as_ptr()) as *const u8);
    let mut ret: i32 = (0 as i32);
    len = (({ let mut __UNIQUE_ID_x__535: u64 = count;
let mut __UNIQUE_ID_y__536: u64 = (63 as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__535) < (__UNIQUE_ID_y__536)) { __UNIQUE_ID_x__535 } else { __UNIQUE_ID_y__536 }) }) as u32);
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    sptr = (((&raw mut (buf))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(sptr).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cmd = token;
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou64(((token) as *const u8), (0 as u32), (((&raw mut (val))) as *mut u64))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((strcmp(((cmd) as *const u8), ((b"test_mode\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        match ((val) as i128) {
            0 => '__kf_sw_1: {
                ret = icnss_test_mode_fw_test_off(r#priv);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = icnss_test_mode_fw_test(r#priv, (((3 as i32)) as u32));
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                ret = icnss_test_mode_fw_test(r#priv, (((5 as i32)) as u32));
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                ret = icnss_trigger_recovery((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                icnss_allow_recursive_recovery((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                icnss_disallow_recursive_recovery((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                power_supply_changed((*(r#priv)).batt_psy);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return ((((22 as i32)).wrapping_neg()) as i64);
            },
        }
    } else {
        if ((strcmp(((cmd) as *const u8), ((b"dynamic_feature_mask\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            ret = wlfw_dynamic_feature_mask_send_sync_msg(r#priv, val);
        } else {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    if (ret) != 0 {
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 742
unsafe extern "C" fn icnss_fw_debug_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(icnss_fw_debug_show), (*(inode)).i_private);
}

// source line 756
unsafe extern "C" fn icnss_control_params_debug_write(mut fp: *mut file, mut user_buf: *const u8, mut count: u64, mut off: *mut i64) -> i64 {
    let mut r#priv: *mut icnss_priv = (((*((((*(fp)).private_data) as *mut seq_file))).private) as *mut icnss_priv);
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val: u32 = 0 as u32;
    let mut len: u32 = (0 as u32);
    let mut delim: *const u8 = ((b" \0".as_ptr()) as *const u8);
    if (!(!(r#priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    len = (({ let mut __UNIQUE_ID_x__538: u64 = count;
let mut __UNIQUE_ID_y__539: u64 = (63 as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__538) < (__UNIQUE_ID_y__539)) { __UNIQUE_ID_x__538 } else { __UNIQUE_ID_y__539 }) }) as u32);
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    sptr = (((&raw mut (buf))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(sptr).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cmd = token;
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), delim);
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((strcmp(((cmd) as *const u8), ((b"qmi_timeout\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        ((*(r#priv)).ctrl_params).qmi_timeout = ((msecs_to_jiffies(val)) as u32);
    } else {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((count) as i64);
}

// source line 801
unsafe extern "C" fn icnss_control_params_debug_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut icnss_priv = (((*(s)).private) as *mut icnss_priv);
    seq_puts(s, ((b"\nUsage: echo <params_name> <value> > <debugfs>/icnss/control_params\n\0".as_ptr()) as *const u8));
    seq_puts(s, ((b"<params_name> can be from below:\n\0".as_ptr()) as *const u8));
    seq_puts(s, ((b"qmi_timeout: Timeout for QMI message in milliseconds\n\0".as_ptr()) as *const u8));
    seq_puts(s, ((b"\nCurrent value:\n\0".as_ptr()) as *const u8));
    seq_printf(s, ((b"qmi_timeout: %u\n\0".as_ptr()) as *const u8), jiffies_to_msecs(((((*(r#priv)).ctrl_params).qmi_timeout) as u64)));
    return (0 as i32);
}

// source line 816
unsafe extern "C" fn icnss_control_params_debug_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(icnss_control_params_debug_show), (*(inode)).i_private);
}

// source line 833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_debugfs_create(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut root_dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_out: {
        ret = (0 as i32);
        root_dentry = debugfs_create_dir(((b"icnss\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((root_dentry) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((root_dentry) as *const core::ffi::c_void))) as i32);
            {
                { {
}
_printk(((b"%sUnable to create debugfs %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sUnable to create debugfs %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        (*(r#priv)).root_dentry = root_dentry;
        debugfs_create_file_full(((b"fw_debug\0".as_ptr()) as *const u8), (((384 as i32)) as u16), root_dentry, ((r#priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (icnss_fw_debug_fops))) as *const file_operations));
        debugfs_create_file_full(((b"stats\0".as_ptr()) as *const u8), (((384 as i32)) as u16), root_dentry, ((r#priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (icnss_stats_fops))) as *const file_operations));
        debugfs_create_file_full(((b"reg_read\0".as_ptr()) as *const u8), (((384 as i32)) as u16), root_dentry, ((r#priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (icnss_regread_fops))) as *const file_operations));
        debugfs_create_file_full(((b"reg_write\0".as_ptr()) as *const u8), (((384 as i32)) as u16), root_dentry, ((r#priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (icnss_regwrite_fops))) as *const file_operations));
        debugfs_create_file_full(((b"control_params\0".as_ptr()) as *const u8), (((384 as i32)) as u16), root_dentry, ((r#priv) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (icnss_control_params_debug_fops))) as *const file_operations));
    } // label: out
    return ret;
    0 as i32
}

// source line 883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_debugfs_destroy(mut r#priv: *mut icnss_priv) {
    debugfs_remove((*(r#priv)).root_dentry);
}

// source line 888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_debug_init() {
    icnss_ipc_log_context = ipc_log_context_create((10 as i32), ((b"icnss\0".as_ptr()) as *const u8), (0 as u32));
    if (!(!(icnss_ipc_log_context).is_null())) {
        { {
}
_printk(((b"%sUnable to create log context\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sUnable to create log context\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    icnss_ipc_log_long_context = ipc_log_context_create((4 as i32), ((b"icnss_long\0".as_ptr()) as *const u8), (0 as u32));
    if (!(!(icnss_ipc_log_long_context).is_null())) {
        { {
}
_printk(((b"%sUnable to create log long context\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sUnable to create log long context\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    icnss_ipc_log_smp2p_context = ipc_log_context_create((4 as i32), ((b"icnss_smp2p\0".as_ptr()) as *const u8), (0 as u32));
    if (!(!(icnss_ipc_log_smp2p_context).is_null())) {
        { {
}
_printk(((b"%sUnable to create log smp2p context\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sUnable to create log smp2p context\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    icnss_ipc_soc_wake_context = ipc_log_context_create((4 as i32), ((b"icnss_soc_wake\0".as_ptr()) as *const u8), (0 as u32));
    if (!(!(icnss_ipc_soc_wake_context).is_null())) {
        { {
}
_printk(((b"%sUnable to create log soc_wake context\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sUnable to create log soc_wake context\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
}

// source line 912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_debug_deinit() {
    if !(icnss_ipc_log_context).is_null() {
        ipc_log_context_destroy(icnss_ipc_log_context);
        icnss_ipc_log_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !(icnss_ipc_log_long_context).is_null() {
        ipc_log_context_destroy(icnss_ipc_log_long_context);
        icnss_ipc_log_long_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !(icnss_ipc_log_smp2p_context).is_null() {
        ipc_log_context_destroy(icnss_ipc_log_smp2p_context);
        icnss_ipc_log_smp2p_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !(icnss_ipc_soc_wake_context).is_null() {
        ipc_log_context_destroy(icnss_ipc_soc_wake_context);
        icnss_ipc_soc_wake_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

