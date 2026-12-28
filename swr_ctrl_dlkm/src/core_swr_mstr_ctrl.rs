// ===========================================================================
// LAYER 1: Module Core Logic — swr_mstr_ctrl
// Source: qcom/opensource/audio-kernel/soc/swr-mstr-ctrl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

extern "C" {
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut auto_suspend_timer: i32 = (500 as i32);
    pub static __param_str_auto_suspend_timer: [u8; 19] = [97u8, 117u8, 116u8, 111u8, 95u8, 115u8, 117u8, 115u8, 112u8, 101u8, 110u8, 100u8, 95u8, 116u8, 105u8, 109u8, 101u8, 114u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_auto_suspend_timer: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_auto_suspend_timer))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((436 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (auto_suspend_timer))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static mut enumeration_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static swrm_debug_read_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(swrm_debug_open);
__init.write = Some(swrm_debug_peek_write);
__init.read = Some(swrm_debug_read);
__init } };
    pub static swrm_debug_write_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(swrm_debug_open);
__init.write = Some(swrm_debug_write);
__init } };
    pub static swrm_debug_dump_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(swrm_debug_open);
__init.read = Some(swrm_debug_reg_dump);
__init } };
    pub static swr_mstr_ctrl_proc_ops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(swr_mstr_ctrl_proc_read);
__init } };
    pub static swrm_dev_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(swrm_suspend);
__init.resume = Some(swrm_resume);
__init.freeze = Some(swrm_suspend);
__init.thaw = Some(swrm_resume);
__init.poweroff = Some(swrm_suspend);
__init.restore = Some(swrm_resume);
__init.runtime_suspend = Some(swrm_runtime_suspend);
__init.runtime_resume = Some(swrm_runtime_resume);
__init.runtime_idle = (Option::<unsafe extern "C" fn(*mut device) -> i32>::None);
__init } };
    pub static swrm_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 119u8;
__init[0].compatible[7] = 114u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 109u8;
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 116u8;
__init[0].compatible[12] = 114u8;
__init } };
    pub static mut swr_mstr_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(swrm_probe);
__init.remove = Some(swrm_remove);
__init.driver.name = ((b"swr-mgr\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (swrm_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (swrm_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::auto_suspend_timer;
use __globals::__param_str_auto_suspend_timer;
use __globals::__param_auto_suspend_timer;
use __globals::enumeration_lock;
use __globals::swrm_debug_read_ops;
use __globals::swrm_debug_write_ops;
use __globals::swrm_debug_dump_ops;
use __globals::swr_mstr_ctrl_proc_ops;
use __globals::swrm_dev_pm_ops;
use __globals::swrm_dt_match;
use __globals::swr_mstr_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, swrm_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, swrm_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swrm_wcd_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swrm_wcd_notify ; .previous");

// source line 159
unsafe extern "C" fn swrm_get_clk_div(mut mclk_freq: i32, mut bus_clk_freq: i32) -> u8 {
    let mut clk_div: i32 = (0 as i32);
    let mut div_val: u8 = (0 as u8);
    if (((!((mclk_freq) != 0))) || ((!((bus_clk_freq) != 0)))) {
        return (0 as u8);
    }
    clk_div = { let __a: i32 = mclk_freq; let __b: i32 = bus_clk_freq; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    match ((clk_div) as i128) {
        32 => '__kf_sw_1: {
            div_val = (((5 as i32)) as u8);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            div_val = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            div_val = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            div_val = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            div_val = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            div_val = (0 as u8);
            break '__kf_sw_1;
        },
    }
    return div_val;
}

// source line 194
unsafe extern "C" fn swrm_is_msm_variant(mut val: i32) -> bool {
    return ((val) == ((17039360 as i32)));
}

// source line 199
unsafe extern "C" fn get_cmd_id(mut swrm: *mut swr_mstr_ctrl) -> u8 {
    let mut id: u8 = (*(swrm)).cmd_id;
    (*(swrm)).cmd_id = (((if (((((*(swrm)).cmd_id) as i32)) == ((14 as i32))) { (0 as i32) } else { { let __a: i32 = (((((*(swrm)).cmd_id) as i32)).wrapping_add((1 as i32))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b } })) as u8);
    return id;
}

// source line 209
unsafe extern "C" fn swrm_debug_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 215
unsafe extern "C" fn get_parameters(mut buf: *mut u8, mut param1: *mut u32, mut num_of_par: i32) -> i32 {
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut base: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    token = strsep((((&raw mut (buf))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < (num_of_par))) { break '__kf_loop_1; }
            if !(token).is_null() {
                if (((((((*(token).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((120 as i32)))) || ((((((*(token).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((88 as i32))))) {
                    base = (16 as i32);
                } else {
                    base = (10 as i32);
                }
                if ((kstrtou32(((token) as *const u8), ((base) as u32), ((((param1).wrapping_offset((cnt) as isize))) as *mut u32))) != ((0 as i32))) {
                    return ((22 as i32)).wrapping_neg();
                }
                token = strsep((((&raw mut (buf))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
            } else {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 238
unsafe extern "C" fn swrm_reg_show(mut swrm: *mut swr_mstr_ctrl, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut reg_val: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut total: i64 = 0 as i64;
    let mut tmp_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    '__lbl_copy_err: {
        total = (0 as i64);
        if (((!(!(ubuf).is_null()))) || ((!(!(ppos).is_null())))) {
            return (0 as i64);
        }
        i = (((*(ppos))) as i32);
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
                if !(((i) <= ((24744 as i32)))) { break '__kf_loop_1; }
                if ((((i) > ((11348 as i32)))) && (((i) < ((16384 as i32))))) {
                    continue '__kf_loop_1;
                }
                usleep_range((((100 as i32)) as u64), (((150 as i32)) as u64));
                reg_val = ((swr_master_read(swrm, ((i) as u32))) as i32);
                len = snprintf((((&raw mut (tmp_buf))) as *mut u8), (((25 as i32)) as u64), ((b"0x%.3x: 0x%.2x\n\0".as_ptr()) as *const u8), i, reg_val);
                if ((len) < ((0 as i32))) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_reg_show\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: fail to fill the buffer\n\0".as_ptr()) as *const u8), ((b"swrm_reg_show\0".as_ptr()) as *const u8)) };
}
 };
                    total = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                if ((((((total).wrapping_add(((len) as i64)))) as u64)) >= (((count).wrapping_sub((((1 as i32)) as u64))))) {
                    break '__kf_loop_1;
                }
                if (copy_to_user((((ubuf).wrapping_offset((total) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_reg_show\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: fail to copy reg dump\n\0".as_ptr()) as *const u8), ((b"swrm_reg_show\0".as_ptr()) as *const u8)) };
}
 };
                    total = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add((((4 as i32)) as i64)); *__lp = __nv; __nv };
                { let __old = total; let __nv = __old.wrapping_add(((len) as i64)); total = __nv; __nv };
            }
        }
    } // label: copy_err
    return total;
    0 as i64
}

// source line 277
unsafe extern "C" fn swrm_debug_reg_dump(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swrm = (((*(file)).private_data) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return swrm_reg_show(swrm, ubuf, count, ppos);
}

// source line 295
unsafe extern "C" fn swrm_debug_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swrm = (((*(file)).private_data) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    snprintf((((&raw mut (lbuf))) as *mut u8), (8u64), ((b"0x%x\n\0".as_ptr()) as *const u8), (*(swrm)).read_data);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (lbuf))) as *mut u8)) as *const core::ffi::c_void), strnlen((((((&raw mut (lbuf))) as *mut u8)) as *const u8), (((7 as i32)) as u64)));
}

// source line 317
unsafe extern "C" fn swrm_debug_peek_write(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut rc: i32 = 0 as i32;
    let mut param: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swrm = (((*(file)).private_data) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((count) > ((7 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (lbuf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), count)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (lbuf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    rc = get_parameters((((&raw mut (lbuf))) as *mut u8), (((&raw mut (param))) as *mut u32), (1 as i32));
    if (((((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) <= ((((24744 as i32)) as u32)))) && (((rc) == ((0 as i32)))))) && ((({ let __a: u32 = (*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
        (*(swrm)).read_data = swr_master_read(swrm, (*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    } else {
        rc = ((22 as i32)).wrapping_neg();
    }
    if ((rc) == ((0 as i32))) {
        rc = ((count) as i32);
    } else {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_debug_peek_write\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"swrm_debug_peek_write\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    return ((rc) as i64);
}

// source line 357
unsafe extern "C" fn swrm_debug_write(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = 0 as i32;
    let mut param: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    if (((((!(!(file).is_null()))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swrm = (((*(file)).private_data) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((count) > ((31 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (lbuf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), count)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (lbuf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    rc = get_parameters((((&raw mut (lbuf))) as *mut u8), (((&raw mut (param))) as *mut u32), (2 as i32));
    if (((((((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) <= ((((24744 as i32)) as u32)))) && ((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) <= ((4294967295 as u32)))))) && (((rc) == ((0 as i32)))))) && ((({ let __a: u32 = (*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
        swr_master_write(swrm, (((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16), (*((((&raw mut (param))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    } else {
        rc = ((22 as i32)).wrapping_neg();
    }
    if ((rc) == ((0 as i32))) {
        rc = ((count) as i32);
    } else {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_debug_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"swrm_debug_write\0".as_ptr()) as *const u8), rc) };
}
 };
    }
    return ((rc) as i64);
}

// source line 413
unsafe extern "C" fn swrm_reg_dump(mut swrm: *mut swr_mstr_ctrl, mut reg: *mut u32, mut val: *mut u32, mut len: i32, mut func: *const u8) {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            {  };
        }
    }
}

// source line 423
unsafe extern "C" fn is_swr_clk_needed(mut swrm: *mut swr_mstr_ctrl) -> bool {
    return ((if (((*(swrm)).version) <= ((17104897 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 428
unsafe extern "C" fn swrm_request_hw_vote(mut swrm: *mut swr_mstr_ctrl, mut core_type: i32, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    if ((core_type) == ((0 as i32))) {
        if !((*(swrm)).lpass_core_hw_vote).is_null() {
            if enable {
                if (!((*(swrm)).dev_up)) {
                    {  };
                    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                if (({ let __lp = ((&raw mut (*(swrm)).hw_core_clk_en)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) == ((1 as i32))) {
                    ret = digital_cdc_rsc_mgr_hw_vote_enable((*(swrm)).lpass_core_hw_vote, (*(swrm)).dev);
                    if ((ret) < ((0 as i32))) {
                        {
                            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_request_hw_vote\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s:lpass core hw enable failed\n\0".as_ptr()) as *const u8), ((b"swrm_request_hw_vote\0".as_ptr()) as *const u8));
 };
                            }
                        }
                        { let __lp = ((&raw mut (*(swrm)).hw_core_clk_en)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                    }
                }
            } else {
                { let __lp = ((&raw mut (*(swrm)).hw_core_clk_en)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                if (((*(swrm)).hw_core_clk_en) < ((0 as i32))) {
                    (*(swrm)).hw_core_clk_en = (0 as i32);
                } else {
                    if (((*(swrm)).hw_core_clk_en) == ((0 as i32))) {
                        digital_cdc_rsc_mgr_hw_vote_disable((*(swrm)).lpass_core_hw_vote, (*(swrm)).dev);
                    }
                }
            }
        }
    }
    if ((core_type) == ((1 as i32))) {
        if !((*(swrm)).lpass_core_audio).is_null() {
            if enable {
                if (!((*(swrm)).dev_up)) {
                    {  };
                    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                if (({ let __lp = ((&raw mut (*(swrm)).aud_core_clk_en)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) == ((1 as i32))) {
                    ret = digital_cdc_rsc_mgr_hw_vote_enable((*(swrm)).lpass_core_audio, (*(swrm)).dev);
                    if ((ret) < ((0 as i32))) {
                        {
                            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_request_hw_vote\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s:lpass audio hw enable failed\n\0".as_ptr()) as *const u8), ((b"swrm_request_hw_vote\0".as_ptr()) as *const u8));
 };
                            }
                        }
                        { let __lp = ((&raw mut (*(swrm)).aud_core_clk_en)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                    }
                }
            } else {
                { let __lp = ((&raw mut (*(swrm)).aud_core_clk_en)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                if (((*(swrm)).aud_core_clk_en) < ((0 as i32))) {
                    (*(swrm)).aud_core_clk_en = (0 as i32);
                } else {
                    if (((*(swrm)).aud_core_clk_en) == ((0 as i32))) {
                        digital_cdc_rsc_mgr_hw_vote_disable((*(swrm)).lpass_core_audio, (*(swrm)).dev);
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    {  };
    return ret;
}

// source line 501
unsafe extern "C" fn swrm_get_ssp_period(mut swrm: *mut swr_mstr_ctrl, mut row: i32, mut col: i32, mut frame_sync: i32) -> i32 {
    if (((((((!(!(swrm).is_null()))) || ((!((row) != 0))))) || ((!((col) != 0))))) || ((!((frame_sync) != 0)))) {
        return (1 as i32);
    }
    return { let __a: i32 = (((*(swrm)).bus_clk).wrapping_mul((2 as i32))); let __b: i32 = ((((row).wrapping_mul(col))).wrapping_mul(frame_sync)); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 511
unsafe extern "C" fn swrm_core_vote_request(mut swrm: *mut swr_mstr_ctrl, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    static mut rtl: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        ret = (0 as i32);
        if (!(!((*(swrm)).handle).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(swrm)).clklock)) as *mut mutex));
        if (!((*(swrm)).dev_up)) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if ((*(swrm)).core_vote).is_some() {
            ret = (((*(swrm)).core_vote).unwrap_unchecked())((*(swrm)).handle, enable);
            if (ret) != 0 {
                if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"swrm_core_vote_request\0".as_ptr()) as *const u8))) != 0 {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_core_vote_request\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: core vote request failed\n\0".as_ptr()) as *const u8), ((b"swrm_core_vote_request\0".as_ptr()) as *const u8));
 };
                    }
                }
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(swrm)).clklock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 537
unsafe extern "C" fn swrm_first_after_clk_enabled(mut swrm: *mut swr_mstr_ctrl) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (*(swrm)).clklock)) as *mut mutex));
    ret = ((if (((*(swrm)).clk_ref_count) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
    mutex_unlock((((&raw mut (*(swrm)).clklock)) as *mut mutex));
    return ret;
}

// source line 548
unsafe extern "C" fn swrm_clk_request(mut swrm: *mut swr_mstr_ctrl, mut enable: bool) -> i32 {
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
    '__lbl_exit: {
        ret = (0 as i32);
        if (((!(((*(swrm)).clk).is_some()))) || ((!(!((*(swrm)).handle).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(swrm)).clklock)) as *mut mutex));
        if enable {
            if (!((*(swrm)).dev_up)) {
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            if is_swr_clk_needed(swrm) {
                if ((*(swrm)).core_vote).is_some() {
                    ret = (((*(swrm)).core_vote).unwrap_unchecked())((*(swrm)).handle, ((1 as i32)) != 0);
                    if (ret) != 0 {
                        {
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_clk_request\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: core vote request failed\n\0".as_ptr()) as *const u8), ((b"swrm_clk_request\0".as_ptr()) as *const u8));
 };
                            }
                        }
                        (((*(swrm)).core_vote).unwrap_unchecked())((*(swrm)).handle, ((0 as i32)) != 0);
                        break '__lbl_exit;
                    }
                    ret = (((*(swrm)).core_vote).unwrap_unchecked())((*(swrm)).handle, ((0 as i32)) != 0);
                }
            }
            { let __lp = ((&raw mut (*(swrm)).clk_ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(swrm)).clk_ref_count) == ((1 as i32))) {
                ret = (((*(swrm)).clk).unwrap_unchecked())((*(swrm)).handle, ((1 as i32)) != 0);
                if (ret) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_clk_request\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: clock enable req failed\0".as_ptr()) as *const u8), ((b"swrm_clk_request\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    { let __lp = ((&raw mut (*(swrm)).clk_ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                }
            }
        } else {
            if (({ let __lp = ((&raw mut (*(swrm)).clk_ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
                (((*(swrm)).clk).unwrap_unchecked())((*(swrm)).handle, ((0 as i32)) != 0);
                complete((((&raw mut (*(swrm)).clk_off_complete)) as *mut completion));
            }
        }
        if (((*(swrm)).clk_ref_count) < ((0 as i32))) {
            {
                if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"swrm_clk_request\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: swrm clk count mismatch\n\0".as_ptr()) as *const u8), ((b"swrm_clk_request\0".as_ptr()) as *const u8));
 };
                }
            }
            (*(swrm)).clk_ref_count = (0 as i32);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(swrm)).clklock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 598
unsafe extern "C" fn swrm_ahb_write(mut swrm: *mut swr_mstr_ctrl, mut reg: u16, mut value: *mut u32) -> i32 {
    let mut temp: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut vote_ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        '__lbl_err_vote: {
            temp = (*(value));
            ret = (0 as i32);
            vote_ret = (0 as i32);
            mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            if (!((*(swrm)).dev_up)) {
                break '__lbl_err;
            }
            if is_swr_clk_needed(swrm) {
                ret = swrm_clk_request(swrm, ((1 as i32)) != 0);
                if (ret) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_ahb_write\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: clock request failed\n\0".as_ptr()) as *const u8), ((b"swrm_ahb_write\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_err;
                }
            } else {
                vote_ret = swrm_core_vote_request(swrm, ((1 as i32)) != 0);
                if ((vote_ret) == (((522 as i32)).wrapping_neg())) {
                    break '__lbl_err_vote;
                } else {
                    if (vote_ret) != 0 {
                        break '__lbl_err;
                    }
                }
            }
            iowrite32(temp, ((((*(swrm)).swrm_dig_base).wrapping_offset((((reg) as i32)) as isize)) as *mut core::ffi::c_void));
            if is_swr_clk_needed(swrm) {
                swrm_clk_request(swrm, ((0 as i32)) != 0);
            }
        } // label: err_vote
        if (!(is_swr_clk_needed(swrm))) {
            swrm_core_vote_request(swrm, ((0 as i32)) != 0);
        }
    } // label: err
    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 636
unsafe extern "C" fn swrm_ahb_read(mut swrm: *mut swr_mstr_ctrl, mut reg: u16, mut value: *mut u32) -> i32 {
    let mut temp: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut vote_ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        '__lbl_err_vote: {
            temp = (0 as u32);
            ret = (0 as i32);
            vote_ret = (0 as i32);
            mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            if (!((*(swrm)).dev_up)) {
                break '__lbl_err;
            }
            if is_swr_clk_needed(swrm) {
                ret = swrm_clk_request(swrm, ((1 as i32)) != 0);
                if (ret) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_ahb_read\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: clock request failed\n\0".as_ptr()) as *const u8), ((b"swrm_ahb_read\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_err;
                }
            } else {
                vote_ret = swrm_core_vote_request(swrm, ((1 as i32)) != 0);
                if ((vote_ret) == (((522 as i32)).wrapping_neg())) {
                    break '__lbl_err_vote;
                } else {
                    if (vote_ret) != 0 {
                        break '__lbl_err;
                    }
                }
            }
            temp = ioread32(((((*(swrm)).swrm_dig_base).wrapping_offset((((reg) as i32)) as isize)) as *const core::ffi::c_void));
            (*(value)) = temp;
            if is_swr_clk_needed(swrm) {
                swrm_clk_request(swrm, ((0 as i32)) != 0);
            }
        } // label: err_vote
        if (!(is_swr_clk_needed(swrm))) {
            swrm_core_vote_request(swrm, ((0 as i32)) != 0);
        }
    } // label: err
    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 674
unsafe extern "C" fn swr_master_read(mut swrm: *mut swr_mstr_ctrl, mut reg_addr: u32) -> u32 {
    let mut val: u32 = (0 as u32);
    if ((*(swrm)).read).is_some() {
        val = (((((*(swrm)).read).unwrap_unchecked())((*(swrm)).handle, ((reg_addr) as i32))) as u32);
    } else {
        swrm_ahb_read(swrm, ((reg_addr) as u16), (((&raw mut (val))) as *mut u32));
    }
    return val;
}

// source line 685
unsafe extern "C" fn swr_master_write(mut swrm: *mut swr_mstr_ctrl, mut reg_addr: u16, mut val: u32) {
    if ((*(swrm)).write).is_some() {
        (((*(swrm)).write).unwrap_unchecked())((*(swrm)).handle, ((reg_addr) as i32), ((val) as i32));
    } else {
        swrm_ahb_write(swrm, reg_addr, (((&raw mut (val))) as *mut u32));
    }
}

// source line 693
unsafe extern "C" fn swr_master_bulk_write(mut swrm: *mut swr_mstr_ctrl, mut reg_addr: *mut u32, mut val: *mut u32, mut length: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((*(swrm)).bulk_write).is_some() {
        (((*(swrm)).bulk_write).unwrap_unchecked())((*(swrm)).handle, reg_addr, val, ((length) as u64));
    } else {
        mutex_lock((((&raw mut (*(swrm)).iolock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (length))) { break '__kf_loop_1; }
                usleep_range((((50 as i32)) as u64), (((55 as i32)) as u64));
                if (((*(reg_addr).wrapping_offset((i) as isize))) == ((((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))))) {
                    swrm_wait_for_fifo_avail(swrm, (0 as i32));
                }
                swr_master_write(swrm, (((*(reg_addr).wrapping_offset((i) as isize))) as u16), (*(val).wrapping_offset((i) as isize)));
            }
        }
        usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
        mutex_unlock((((&raw mut (*(swrm)).iolock)) as *mut mutex));
    }
    return (0 as i32);
}

// source line 720
unsafe extern "C" fn swrm_check_link_status(mut swrm: *mut swr_mstr_ctrl, mut active: bool) -> bool {
    let mut retry: i32 = (100 as i32);
    let mut ret: i32 = (0 as i32);
    let mut status: i32 = (if (((active) as i32)) != 0 { (1 as i32) } else { (0 as i32) });
    let mut comp_sts: i32 = (0 as i32);
    if (((*(swrm)).version) <= ((17104897 as i32))) {
        return ((1 as i32)) != 0;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            comp_sts = ((((swr_master_read(swrm, (((((16484 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))))) & ((((1 as i32)) as u32)))) as i32);
            if (((((comp_sts) != 0) && ((status) != 0))) || ((((!((comp_sts) != 0))) && ((!((status) != 0)))))) {
                ret = (1 as i32);
                break '__kf_loop_1;
            }
            { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old };
            usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
        }
        if !((retry) != 0) { break '__kf_loop_1; }
    }
    if ((retry) == ((0 as i32))) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_check_link_status\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: link status not %s\n\0".as_ptr()) as *const u8), ((b"swrm_check_link_status\0".as_ptr()) as *const u8), (if (((active) as i32)) != 0 { ((b"connected\0".as_ptr()) as *mut u8) } else { ((b"disconnected\0".as_ptr()) as *mut u8) }));
 };
        }
    }
    return (ret) != 0;
}

// source line 752
unsafe extern "C" fn swrm_is_port_en(mut mstr: *mut swr_master) -> bool {
    return (!((!(((*(mstr)).num_port) != 0))));
}

// source line 757
unsafe extern "C" fn copy_port_tables(mut swrm: *mut swr_mstr_ctrl, mut params: *mut port_params) {
    let mut i: u8 = 0 as u8;
    let mut config: *mut port_params = params;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((13 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).port_en)) {
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).sinterval = ((*(config).wrapping_offset((i) as isize))).si;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).offset1 = ((*(config).wrapping_offset((i) as isize))).off1;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).offset2 = ((*(config).wrapping_offset((i) as isize))).off2;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).hstart = ((*(config).wrapping_offset((i) as isize))).hstart;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).hstop = ((*(config).wrapping_offset((i) as isize))).hstop;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).blk_pack_mode = ((*(config).wrapping_offset((i) as isize))).bp_mode;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).blk_grp_count = ((*(config).wrapping_offset((i) as isize))).bgp_ctrl;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).word_length = ((*(config).wrapping_offset((i) as isize))).wd_len;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).lane_ctrl = ((*(config).wrapping_offset((i) as isize))).lane_ctrl;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).dir = ((*(config).wrapping_offset((i) as isize))).dir;
            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).stream_type = ((*(config).wrapping_offset((i) as isize))).stream_type;
        }
    }
}

// source line 781
unsafe extern "C" fn swrm_get_port_config(mut swrm: *mut swr_mstr_ctrl) -> i32 {
    let mut params: *mut port_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut port_params);
    let mut usecase: u32 = (0 as u32);
    if (((((*(swrm)).master_id) == ((((3 as i32)) as u32)))) || ((((*(swrm)).master_id) == ((((5 as i32)) as u32))))) {
        return (0 as i32);
    }
    if (((((((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset(((4 as i32)) as isize))).port_en) as i32)) != 0) && ((((*(swrm)).master_id) == ((((2 as i32)) as u32))))) {
        usecase = (((1 as i32)) as u32);
    } else {
        if (((((*(swrm)).master_id) == ((((2 as i32)) as u32)))) && ((((*(swrm)).bus_clk) == ((11289600 as i32))))) {
            usecase = (((2 as i32)) as u32);
        }
    }
    if (((((((*(swrm)).master_id) == ((((1 as i32)) as u32)))) && ((((((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset(((0 as i32)) as isize))).port_en) as i32)) != 0))) && (((((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset(((0 as i32)) as isize))).ch_rate) == ((((4800000 as i32)) as u32))))) {
        usecase = (((1 as i32)) as u32);
    }
    params = (*((*(swrm)).port_param).wrapping_offset((usecase) as isize));
    copy_port_tables(swrm, params);
    return (0 as i32);
}

// source line 808
unsafe extern "C" fn swrm_is_fractional_sample_rate(mut sample_rate: u32) -> bool {
    match ((sample_rate) as i128) {
        44100 | 88200 | 176400 | 352800 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 821
unsafe extern "C" fn swrm_is_flow_ctrl_needed(mut mport: *mut swrm_mports, mut bus_clk: u32) -> bool {
    let mut port_req: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    {
        port_req = { {
}
((((((((*((((&raw mut (*(mport)).port_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_port_info = { {
}
(((((((((*(port_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) }; port_req = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(port_req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mport)).port_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((swrm_is_fractional_sample_rate((*(port_req)).req_ch_rate)) as i32)) != 0) && (({ let __a: u32 = bus_clk; let __b: u32 = (*(port_req)).req_ch_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                (0 as i32);
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 837
unsafe extern "C" fn swrm_pcm_port_config(mut swrm: *mut swr_mstr_ctrl, mut port_num: u8, mut mport: *mut swrm_mports, mut enable: bool) -> i32 {
    let mut reg_addr: u16 = (0 as u16);
    let mut reg_val: u32 = (0 as u32);
    let mut stream_type: u8 = (*(mport)).stream_type;
    let mut dir: bool = ((*(mport)).dir) != 0;
    let mut flow_mode: u32 = (((if (((dir) as i32)) != 0 { (16 as i32) } else { (8 as i32) })) as u32);
    if (((!((port_num) != 0))) || (((((port_num) as i32)) > ((13 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_pcm_port_config\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"swrm_pcm_port_config\0".as_ptr()) as *const u8), ((port_num) as i32));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((stream_type) as i32)) == ((0 as i32))) {
        return (0 as i32);
    }
    reg_addr = (((if (((dir) as i32)) != 0 { (((4180 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32))))) } else { (((4180 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32))))) })) as u16);
    reg_val = (((if (((enable) as i32)) != 0 { (3 as i32) } else { (0 as i32) })) as u32);
    swr_master_write(swrm, reg_addr, reg_val);
    {  };
    if (((((swrm_is_flow_ctrl_needed(mport, (((*(swrm)).bus_clk) as u32))) as i32)) != 0) && ((((enable) as i32)) != 0)) {
        reg_addr = (((((4128 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32)))))) as u16);
        reg_val = swr_master_read(swrm, ((reg_addr) as u32));
        { let __old = reg_val; let __nv = (__old | (flow_mode)); reg_val = __nv; __nv };
        swr_master_write(swrm, reg_addr, reg_val);
        reg_addr = (((if (((dir) as i32)) != 0 { (((4180 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32))))) } else { (((4180 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32))))) })) as u16);
        reg_val = swr_master_read(swrm, ((reg_addr) as u32));
        { let __old = reg_val; let __nv = (__old | ((((4 as i32)) as u32))); reg_val = __nv; __nv };
        swr_master_write(swrm, reg_addr, reg_val);
        reg_addr = (((((4224 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32)))))) as u16);
        swr_master_write(swrm, reg_addr, (((147 as i32)) as u32));
        reg_addr = (((((4228 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32)))))) as u16);
        swr_master_write(swrm, reg_addr, (((160 as i32)) as u32));
    }
    if (!(enable)) {
        swr_master_write(swrm, (((((4128 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32)))))) as u16), (0 as u32));
        swr_master_write(swrm, (((((4224 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32)))))) as u16), (((1 as i32)) as u32));
        swr_master_write(swrm, (((((4228 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((port_num) as i32)))))) as u16), (((1 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 894
unsafe extern "C" fn swrm_get_master_port(mut swrm: *mut swr_mstr_ctrl, mut mstr_port_id: *mut u8, mut mstr_ch_mask: *mut u8, mut mstr_prt_type: u8, mut slv_port_id: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_found: {
        (*(mstr_port_id)) = (0 as u8);
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((((*(swrm)).num_ports) as i32)))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((8 as i32)))) { break '__kf_loop_2; }
                        if ((((((*((((((((&raw mut (*(swrm)).port_mapping)) as *mut [swrm_port_type; 8])).wrapping_offset((i) as isize))) as *mut swrm_port_type)).wrapping_offset((j) as isize))).port_type) as i32)) == (((mstr_prt_type) as i32))) {
                            break '__lbl_found;
                        }
                    }
                }
            }
        }
    } // label: found
    if ((((i) > ((((*(swrm)).num_ports) as i32)))) || (((j) == ((8 as i32))))) {
        {
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_get_master_port\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: port type not supported by master\n\0".as_ptr()) as *const u8), ((b"swrm_get_master_port\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(mstr_port_id)) = ((((i).wrapping_sub((1 as i32)))) as u8);
    (*(mstr_ch_mask)) = ((*((((((((&raw mut (*(swrm)).port_mapping)) as *mut [swrm_port_type; 8])).wrapping_offset((i) as isize))) as *mut swrm_port_type)).wrapping_offset((j) as isize))).ch_mask;
    return (0 as i32);
    0 as i32
}

// source line 920
unsafe extern "C" fn swrm_get_packed_reg_val(mut cmd_id: *mut u8, mut cmd_data: u8, mut dev_addr: u8, mut reg_addr: u16) -> u32 {
    let mut val: u32 = 0 as u32;
    let mut id: u8 = (*(cmd_id));
    if ((((id) as i32)) != ((15 as i32))) {
        if ((((id) as i32)) < ((14 as i32))) {
            { let __old = id; let __nv = __old.wrapping_add((((1 as i32)) as u8)); id = __nv; __nv };
        } else {
            id = (0 as u8);
        }
        (*(cmd_id)) = id;
    }
    val = ((((((((((reg_addr) as i32)) | (((((id) as i32)) << (((16 as i32)) as u32))))) | (((((dev_addr) as i32)) << (((20 as i32)) as u32))))) | (((((cmd_data) as i32)) << (((24 as i32)) as u32))))) as u32);
    return val;
}

// source line 938
unsafe extern "C" fn swrm_wait_for_fifo_avail(mut swrm: *mut swr_mstr_ctrl, mut swrm_rd_wr: i32) {
    let mut fifo_outstanding_cmd: u32 = 0 as u32;
    let mut fifo_retry_count: u32 = (((30 as i32)) as u32);
    if (swrm_rd_wr) != 0 {
        fifo_outstanding_cmd = ((((swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))))) & ((((2031616 as i32)) as u32)))) >> (((16 as i32)) as u32));
        if ((fifo_outstanding_cmd) == ((0 as u32))) {
            '__kf_loop_1: while (fifo_retry_count) != 0 {
                usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
                fifo_outstanding_cmd = ((((swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))))) & ((((2031616 as i32)) as u32)))) >> (((16 as i32)) as u32));
                { let __old = fifo_retry_count; let __nv = (__old).wrapping_sub(1); fifo_retry_count = __nv; __old };
                if ((fifo_outstanding_cmd) > ((0 as u32))) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((fifo_outstanding_cmd) == ((0 as u32))) {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_wait_for_fifo_avail\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s err read underflow\n\0".as_ptr()) as *const u8), ((b"swrm_wait_for_fifo_avail\0".as_ptr()) as *const u8));
 };
            }
        }
    } else {
        fifo_outstanding_cmd = ((((swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))))) & ((((7936 as i32)) as u32)))) >> (((8 as i32)) as u32));
        if ((fifo_outstanding_cmd) == ((*(swrm)).wr_fifo_depth)) {
            '__kf_loop_2: while (fifo_retry_count) != 0 {
                usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
                fifo_outstanding_cmd = ((((swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))))) & ((((7936 as i32)) as u32)))) >> (((8 as i32)) as u32));
                { let __old = fifo_retry_count; let __nv = (__old).wrapping_sub(1); fifo_retry_count = __nv; __old };
                if ((fifo_outstanding_cmd) < ((*(swrm)).wr_fifo_depth)) {
                    break '__kf_loop_2;
                }
            }
        }
        if ((fifo_outstanding_cmd) == ((*(swrm)).wr_fifo_depth)) {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_wait_for_fifo_avail\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s err write overflow\n\0".as_ptr()) as *const u8), ((b"swrm_wait_for_fifo_avail\0".as_ptr()) as *const u8));
 };
            }
        }
    }
}

// source line 986
unsafe extern "C" fn swrm_cmd_fifo_rd_cmd(mut swrm: *mut swr_mstr_ctrl, mut cmd_data: *mut i32, mut dev_addr: u8, mut cmd_id: u8, mut reg_addr: u16, mut len: u32) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut retry_attempt: u32 = 0 as u32;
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
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry_attempt = (0 as u32);
                mutex_lock((((&raw mut (*(swrm)).iolock)) as *mut mutex));
                val = swrm_get_packed_reg_val((((&raw mut (*(swrm)).rcmd_id)) as *mut u8), ((len) as u8), dev_addr, reg_addr);
                if ((*(swrm)).read).is_some() {
                    swr_master_write(swrm, (((((((16420 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), val);
                } else {
                    swrm_wait_for_fifo_avail(swrm, (0 as i32));
                    usleep_range((((100 as i32)) as u64), (((105 as i32)) as u64));
                    swr_master_write(swrm, (((((((16420 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), val);
                    usleep_range((((250 as i32)) as u64), (((255 as i32)) as u64));
                }
                swrm_wait_for_fifo_avail(swrm, (1 as i32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry_read
            1 => {
                (*(cmd_data)) = ((swr_master_read(swrm, (((((16448 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))))) as i32);
                {  };
                if (((((((*(cmd_data))) & ((3840 as i32)))) >> (((8 as i32)) as u32))) != ((((*(swrm)).rcmd_id) as i32))) {
                    if ((retry_attempt) < ((((3 as i32)) as u32))) {
                        usleep_range((((500 as i32)) as u64), (((505 as i32)) as u64));
                        if ((retry_attempt) == ((((2 as i32)) as u32))) {
                            swr_master_write(swrm, (((((((16420 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), val);
                        }
                        { let __old = retry_attempt; let __nv = (__old).wrapping_add(1); retry_attempt = __nv; __old };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        {
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_cmd_fifo_rd_cmd\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: reg: 0x%x, cmd_id: 0x%x, \t\t\t\trcmd_id: 0x%x, dev_num: 0x%x, cmd_data: 0x%x\n\0".as_ptr()) as *const u8), ((b"swrm_cmd_fifo_rd_cmd\0".as_ptr()) as *const u8), ((reg_addr) as i32), ((cmd_id) as i32), (((*(swrm)).rcmd_id) as i32), ((dev_addr) as i32), (*(cmd_data)));
 };
                            }
                        }
                        {
                            if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_cmd_fifo_rd_cmd\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: failed to read fifo\n\0".as_ptr()) as *const u8), ((b"swrm_cmd_fifo_rd_cmd\0".as_ptr()) as *const u8));
 };
                            }
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(swrm)).iolock)) as *mut mutex));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1043
unsafe extern "C" fn swrm_cmd_fifo_wr_cmd(mut swrm: *mut swr_mstr_ctrl, mut cmd_data: u8, mut dev_addr: u8, mut cmd_id: u8, mut reg_addr: u16) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(swrm)).iolock)) as *mut mutex));
    if (!((cmd_id) != 0)) {
        val = swrm_get_packed_reg_val((((&raw mut (*(swrm)).wcmd_id)) as *mut u8), cmd_data, dev_addr, reg_addr);
    } else {
        val = swrm_get_packed_reg_val((((&raw mut (cmd_id))) as *mut u8), cmd_data, dev_addr, reg_addr);
    }
    {  };
    swrm_wait_for_fifo_avail(swrm, (0 as i32));
    swr_master_write(swrm, (((((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), val);
    if (!(((*(swrm)).write).is_some())) {
        usleep_range((((150 as i32)) as u64), (((155 as i32)) as u64));
    }
    if ((((cmd_id) as i32)) == ((15 as i32))) {
        if swrm_is_msm_variant((*(swrm)).version) {
            usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
        } else {
            wait_for_completion_timeout((((&raw mut (*(swrm)).broadcast)) as *mut completion), (((60 as i32)) as u64));
        }
    }
    mutex_unlock((((&raw mut (*(swrm)).iolock)) as *mut mutex));
    return ret;
}

// source line 1086
unsafe extern "C" fn swrm_read(mut master: *mut swr_master, mut dev_num: u8, mut reg_addr: u16, mut buf: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
    let mut ret: i32 = (0 as i32);
    let mut val: i32 = 0 as i32;
    let mut reg_val: *mut u8 = ((buf) as *mut u8);
    if (!(!(swrm).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: swrm is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_read\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((dev_num) != 0)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: invalid slave dev num\n\0".as_ptr()) as *const u8), ((b"swrm_read\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    if (!((*(swrm)).dev_up)) {
        mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
        return (0 as i32);
    }
    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    pm_runtime_get_sync((*(swrm)).dev);
    if (*(swrm)).req_clk_switch {
        swrm_runtime_resume((*(swrm)).dev);
    }
    ret = swrm_cmd_fifo_rd_cmd(swrm, (((&raw mut (val))) as *mut i32), dev_num, get_cmd_id(swrm), reg_addr, len);
    if (!((ret) != 0)) {
        (*(reg_val)) = ((val) as u8);
    }
    pm_runtime_put_autosuspend((*(swrm)).dev);
    pm_runtime_mark_last_busy((*(swrm)).dev);
    return ret;
}

// source line 1123
unsafe extern "C" fn swrm_write(mut master: *mut swr_master, mut dev_num: u8, mut reg_addr: u16, mut buf: *const core::ffi::c_void) -> i32 {
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
    let mut ret: i32 = (0 as i32);
    let mut reg_val: u8 = (*(((buf) as *mut u8)));
    if (!(!(swrm).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: swrm is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((dev_num) != 0)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: invalid slave dev num\n\0".as_ptr()) as *const u8), ((b"swrm_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    if (!((*(swrm)).dev_up)) {
        mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
        return (0 as i32);
    }
    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    pm_runtime_get_sync((*(swrm)).dev);
    if (*(swrm)).req_clk_switch {
        swrm_runtime_resume((*(swrm)).dev);
    }
    ret = swrm_cmd_fifo_wr_cmd(swrm, reg_val, dev_num, get_cmd_id(swrm), reg_addr);
    pm_runtime_put_autosuspend((*(swrm)).dev);
    pm_runtime_mark_last_busy((*(swrm)).dev);
    return ret;
}

// source line 1156
unsafe extern "C" fn swrm_bulk_write(mut master: *mut swr_master, mut dev_num: u8, mut reg: *mut core::ffi::c_void, mut buf: *const core::ffi::c_void, mut len: u64) -> i32 {
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut val: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut swr_fifo_reg: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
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
    '__lbl_err: {
        '__lbl_mem_fail: {
            swrm = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
            ret = (0 as i32);
            if (((!(!(swrm).is_null()))) || ((!(!((*(swrm)).handle).is_null())))) {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_bulk_write\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: swrm is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_bulk_write\0".as_ptr()) as *const u8));
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if ((len) <= ((0 as u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            if (!((*(swrm)).dev_up)) {
                mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                return (0 as i32);
            }
            mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            pm_runtime_get_sync((*(swrm)).dev);
            if (dev_num) != 0 {
                swr_fifo_reg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(len, (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(len, (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(swr_fifo_reg).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                val = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(len, (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(len, (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u32);
                if (!(!(val).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_mem_fail;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u64)) < (len))) { break '__kf_loop_1; }
                        (*(val).wrapping_offset((i) as isize)) = swrm_get_packed_reg_val((((&raw mut (*(swrm)).wcmd_id)) as *mut u8), (*(((buf) as *mut u8)).wrapping_offset((i) as isize)), dev_num, (*(((reg) as *mut u16)).wrapping_offset((i) as isize)));
                        (*(swr_fifo_reg).wrapping_offset((i) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                    }
                }
                ret = swr_master_bulk_write(swrm, swr_fifo_reg, val, ((len) as u32));
                if (ret) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"swrm_bulk_write\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: bulk write failed\n\0".as_ptr()) as *const u8), ((b"swrm_bulk_write\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                }
            } else {
                {
                    if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"swrm_bulk_write\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: No support of Bulk write for master regs\n\0".as_ptr()) as *const u8), ((b"swrm_bulk_write\0".as_ptr()) as *const u8));
 };
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            kfree(((val) as *const core::ffi::c_void));
        } // label: mem_fail
        kfree(((swr_fifo_reg) as *const core::ffi::c_void));
    } // label: err
    pm_runtime_put_autosuspend((*(swrm)).dev);
    pm_runtime_mark_last_busy((*(swrm)).dev);
    return ret;
    0 as i32
}

// source line 1220
unsafe extern "C" fn get_inactive_bank_num(mut swrm: *mut swr_mstr_ctrl) -> u8 {
    return (((if (((swr_master_read(swrm, (((4172 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0 { (0 as i32) } else { (1 as i32) })) as u8);
}

// source line 1225
unsafe extern "C" fn get_active_bank_num(mut swrm: *mut swr_mstr_ctrl) -> u8 {
    return (((if (((swr_master_read(swrm, (((4172 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
}

// source line 1229
unsafe extern "C" fn enable_bank_switch(mut swrm: *mut swr_mstr_ctrl, mut bank: u8, mut row: u8, mut col: u8) {
    swrm_cmd_fifo_wr_cmd(swrm, ((((((((row) as i32)) << (((3 as i32)) as u32))) | (((col) as i32)))) as u8), (((15 as i32)) as u8), (((15 as i32)) as u8), (((((96 as i32)).wrapping_add((((16 as i32)).wrapping_mul(((bank) as i32)))))) as u16));
}

// source line 1236
unsafe extern "C" fn swrm_switch_frame_shape(mut swrm: *mut swr_mstr_ctrl, mut mclk_freq: i32) {
    let mut bank: u8 = 0 as u8;
    let mut n_row: u32 = 0 as u32;
    let mut n_col: u32 = 0 as u32;
    let mut value: u32 = (0 as u32);
    let mut row: u32 = (0 as u32);
    let mut col: u32 = (0 as u32);
    let mut ssp_period: u8 = (0 as u8);
    let mut frame_sync: i32 = (4000 as i32);
    if ((mclk_freq) == ((11289600 as i32))) {
        n_col = (((7 as i32)) as u32);
        col = (((16 as i32)) as u32);
        n_row = (((3 as i32)) as u32);
        row = (((64 as i32)) as u32);
        frame_sync = (3675 as i32);
    } else {
        if ((mclk_freq) == ((12288000 as i32))) {
            n_col = (0 as u32);
            col = (((2 as i32)) as u32);
            n_row = (((3 as i32)) as u32);
            row = (((64 as i32)) as u32);
            frame_sync = (4000 as i32);
        } else {
            n_col = (0 as u32);
            col = (((2 as i32)) as u32);
            n_row = (((1 as i32)) as u32);
            row = (((50 as i32)) as u32);
            frame_sync = (4000 as i32);
        }
    }
    bank = get_inactive_bank_num(swrm);
    ssp_period = ((swrm_get_ssp_period(swrm, ((row) as i32), ((col) as i32), frame_sync)) as u8);
    {  };
    value = ((((((n_row) << (((3 as i32)) as u32))) | (n_col))) | (((((((((ssp_period) as i32)).wrapping_sub((1 as i32)))) << (((16 as i32)) as u32))) as u32)));
    swr_master_write(swrm, (((((4124 as i32)).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u16), value);
    enable_bank_switch(swrm, bank, ((n_row) as u8), ((n_col) as u8));
}

// source line 1275
unsafe extern "C" fn swrm_get_port_req(mut mport: *mut swrm_mports, mut slv_port: u8, mut dev_num: u8) -> *mut swr_port_info {
    let mut port_req: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    {
        port_req = { {
}
((((((((*((((&raw mut (*(mport)).port_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_port_info = { {
}
(((((((((*(port_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) }; port_req = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(port_req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mport)).port_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(port_req)).slave_port_id) as i32)) == (((slv_port) as i32)))) && ((((((*(port_req)).dev_num) as i32)) == (((dev_num) as i32))))) {
                return port_req;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
}

// source line 1289
unsafe extern "C" fn swrm_remove_from_group(mut master: *mut swr_master) -> bool {
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut is_removed: bool = false;
    '__lbl_end: {
        swrm = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
        is_removed = ((0 as i32)) != 0;
        if (!(!(swrm).is_null())) {
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
        if (((*(swrm)).num_rx_chs) > ((1 as i32))) {
            {
                swr_dev = { {
}
((((((((*((((&raw mut (*(master)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(master)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    (*(swr_dev)).group_id = (0 as u8);
                    (*(master)).gr_sid = (0 as u8);
                }
            }
            is_removed = ((1 as i32)) != 0;
        }
        mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
    } // label: end
    return is_removed;
    false
}

// source line 1313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swrm_get_clk_div_rate(mut mclk_freq: i32, mut bus_clk_freq: i32) -> i32 {
    if (!((bus_clk_freq) != 0)) {
        return mclk_freq;
    }
    if ((mclk_freq) == ((9600000 as i32))) {
        if ((bus_clk_freq) <= ((600000 as i32))) {
            bus_clk_freq = (600000 as i32);
        } else {
            if ((bus_clk_freq) <= ((1200000 as i32))) {
                bus_clk_freq = (4800000 as i32);
            } else {
                if ((bus_clk_freq) <= ((2400000 as i32))) {
                    bus_clk_freq = (4800000 as i32);
                } else {
                    if ((bus_clk_freq) <= ((4800000 as i32))) {
                        bus_clk_freq = (4800000 as i32);
                    } else {
                        if ((bus_clk_freq) <= ((9600000 as i32))) {
                            bus_clk_freq = (9600000 as i32);
                        } else {
                            bus_clk_freq = (9600000 as i32);
                        }
                    }
                }
            }
        }
    } else {
        if ((mclk_freq) == ((11289600 as i32))) {
            bus_clk_freq = (11289600 as i32);
        } else {
            if ((mclk_freq) == ((12288000 as i32))) {
                bus_clk_freq = (12288000 as i32);
            }
        }
    }
    return bus_clk_freq;
}

// source line 1339
unsafe extern "C" fn swrm_update_bus_clk(mut swrm: *mut swr_mstr_ctrl) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut agg_clk: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
            { let __old = agg_clk; let __nv = __old.wrapping_add(((((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).ch_rate) as i32)); agg_clk = __nv; __nv };
        }
    }
    if (agg_clk) != 0 {
        (*(swrm)).bus_clk = swrm_get_clk_div_rate((*(swrm)).mclk_freq, agg_clk);
    } else {
        (*(swrm)).bus_clk = (*(swrm)).mclk_freq;
    }
    {  };
    return ret;
}

// source line 1360
unsafe extern "C" fn swrm_disable_ports(mut master: *mut swr_master, mut bank: u8) {
    let mut value: u32 = 0 as u32;
    let mut port_req: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    let mut i: i32 = 0 as i32;
    let mut mport: *mut swrm_mports = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swrm_mports);
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_disable_ports\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swrm is null\n\0".as_ptr()) as *const u8), ((b"swrm_disable_ports\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    {  };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
            mport = (((((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))) as *mut swrm_mports);
            if (!((*(mport)).port_en)) {
                continue '__kf_loop_1;
            }
            {
                port_req = { {
}
((((((((*((((&raw mut (*(mport)).port_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut swr_port_info = { {
}
(((((((((*(port_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) }; port_req = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(port_req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mport)).port_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((((*(port_req)).req_ch) as i32)) == ((((*(port_req)).ch_en) as i32))) {
                        continue '__kf_loop_2;
                    }
                    swrm_cmd_fifo_wr_cmd(swrm, (*(port_req)).req_ch, (*(port_req)).dev_num, get_cmd_id(swrm), (((((((288 as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*(port_req)).slave_port_id) as i32)))))).wrapping_add((((16 as i32)).wrapping_mul(((bank) as i32)))))) as u16));
                    {  };
                }
            }
            value = (((((((*(mport)).req_ch) as i32)) << (((24 as i32)) as u32))) as u32);
            { let __old = value; let __nv = (__old | ((((((((*(mport)).offset2) as i32)) << (((16 as i32)) as u32))) as u32))); value = __nv; __nv };
            { let __old = value; let __nv = (__old | ((((((((*(mport)).offset1) as i32)) << (((8 as i32)) as u32))) as u32))); value = __nv; __nv };
            { let __old = value; let __nv = (__old | ((((((((*(mport)).sinterval) as i32)) & ((255 as i32)))) as u32))); value = __nv; __nv };
            swr_master_write(swrm, (((((((4132 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u16), value);
            {  };
            if (!(((*(mport)).req_ch) != 0)) {
                swrm_pcm_port_config(swrm, ((((i).wrapping_add((1 as i32)))) as u8), mport, ((0 as i32)) != 0);
            }
        }
    }
}

// source line 1416
unsafe extern "C" fn swrm_cleanup_disabled_port_reqs(mut master: *mut swr_master) {
    let mut port_req: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    let mut next: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    let mut i: i32 = 0 as i32;
    let mut mport: *mut swrm_mports = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swrm_mports);
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_cleanup_disabled_port_reqs\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swrm is null\n\0".as_ptr()) as *const u8), ((b"swrm_cleanup_disabled_port_reqs\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    {  };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
            mport = (((((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))) as *mut swrm_mports);
            {
                { { let __v: *mut swr_port_info = { {
}
((((((((*((((&raw mut (*(mport)).port_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) }; port_req = __v; __v }; { let __v: *mut swr_port_info = { {
}
(((((((((*(port_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) }; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut swr_port_info = next; port_req = __v; __v }; { let __v: *mut swr_port_info = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(port_req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mport)).port_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((((*(port_req)).ch_en) as i32)) == ((((*(port_req)).req_ch) as i32))) {
                        continue '__kf_loop_2;
                    }
                    (*(port_req)).ch_en = (*(port_req)).req_ch;
                    if (((((*(port_req)).ch_en) as i32)) == ((0 as i32))) {
                        list_del((((&raw mut (*(port_req)).list)) as *mut list_head));
                        kfree(((port_req) as *const core::ffi::c_void));
                    }
                }
            }
            (*(mport)).ch_en = (*(mport)).req_ch;
            if (!(((*(mport)).ch_en) != 0)) {
                (*(mport)).port_en = ((0 as i32)) != 0;
                { let __lp = ((&raw mut (*(master)).port_en_mask)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!(i))) as u16))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 1457
unsafe extern "C" fn swrm_get_controller_offset1(mut swrm: *mut swr_mstr_ctrl, mut dev_offset: *mut u8, mut off1: u8) -> u8 {
    let mut offset1: u8 = (((15 as i32)) as u8);
    let mut i: i32 = (0 as i32);
    if (((*(swrm)).master_id) == ((((3 as i32)) as u32))) {
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((11 as i32)))) { break '__kf_loop_1; }
                (0 as i32);
                if ((((offset1) as i32)) > ((((*(dev_offset).wrapping_offset((i) as isize))) as i32))) {
                    offset1 = (*(dev_offset).wrapping_offset((i) as isize));
                }
            }
        }
    } else {
        offset1 = off1;
    }
    (0 as i32);
    return offset1;
}

// source line 1479
unsafe extern "C" fn swrm_get_uc(mut bus_clk: i32) -> i32 {
    match ((bus_clk) as i128) {
        4800000 => '__kf_sw_1: {
            return (1 as i32);
        },
        1200000 => '__kf_sw_1: {
            return (2 as i32);
        },
        600000 => '__kf_sw_1: {
            return (3 as i32);
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    return (0 as i32);
}

// source line 1495
unsafe extern "C" fn swrm_adjust_sample_rate(mut sample_rate: u32) -> i32 {
    match ((sample_rate) as i128) {
        44100 => '__kf_sw_1: {
            return (48000 as i32);
        },
        88200 => '__kf_sw_1: {
            return (96000 as i32);
        },
        176400 => '__kf_sw_1: {
            return (192000 as i32);
        },
        352800 => '__kf_sw_1: {
            return (384000 as i32);
        },
        _ => '__kf_sw_1: {
            return ((sample_rate) as i32);
        },
    }
    0 as i32
}

// source line 1511
unsafe extern "C" fn swrm_get_device_frame_shape(mut swrm: *mut swr_mstr_ctrl, mut mport: *mut swrm_mports, mut port_req: *mut swr_port_info) {
    let mut uc: u32 = (0 as u32);
    let mut port_id_offset: u32 = (0 as u32);
    if (((*(swrm)).master_id) == ((((3 as i32)) as u32))) {
        uc = ((swrm_get_uc((*(swrm)).bus_clk)) as u32);
        port_id_offset = (((((((((((*(port_req)).dev_num) as i32)).wrapping_sub((1 as i32)))).wrapping_mul((14 as i32)))).wrapping_add((((*(port_req)).slave_port_id) as i32)))) as u32);
        if ((port_id_offset) >= ((((154 as i32)) as u32))) {
            return;
        }
        (*(port_req)).sinterval = (((({ let __a: u32 = (((((*(swrm)).bus_clk).wrapping_mul((2 as i32)))) as u32); let __b: u32 = (*(port_req)).ch_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as u16);
        (*(port_req)).offset1 = ((((*((((((((&raw mut (*(swrm)).pp)) as *mut [swr_port_params; 154])).wrapping_offset((uc) as isize))) as *mut swr_port_params)).wrapping_offset((port_id_offset) as isize))).offset1) as u8);
        (*(port_req)).offset2 = (0 as u8);
        (*(port_req)).hstart = (((255 as i32)) as u8);
        (*(port_req)).hstop = (((255 as i32)) as u8);
        (*(port_req)).word_length = (((255 as i32)) as u8);
        (*(port_req)).blk_pack_mode = (((255 as i32)) as u8);
        (*(port_req)).blk_grp_count = (((255 as i32)) as u8);
        (*(port_req)).lane_ctrl = ((((*((((((((&raw mut (*(swrm)).pp)) as *mut [swr_port_params; 154])).wrapping_offset((uc) as isize))) as *mut swr_port_params)).wrapping_offset((port_id_offset) as isize))).lane_ctrl) as u8);
    } else {
        if (((*(swrm)).master_id) == ((((5 as i32)) as u32))) {
            (*(port_req)).sinterval = (((({ let __a: u32 = (((((*(swrm)).bus_clk).wrapping_mul((2 as i32)))) as u32); let __b: u32 = (*(port_req)).ch_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as u16);
            (*(port_req)).offset1 = (*(mport)).offset1;
            (*(port_req)).offset2 = (0 as u8);
            (*(port_req)).hstart = (((1 as i32)) as u8);
            (*(port_req)).hstop = (((15 as i32)) as u8);
            (*(port_req)).word_length = (((15 as i32)) as u8);
            (*(port_req)).blk_pack_mode = (((255 as i32)) as u8);
            (*(port_req)).blk_grp_count = (((255 as i32)) as u8);
            (*(port_req)).lane_ctrl = (0 as u8);
        } else {
            (*(port_req)).sinterval = (*(mport)).sinterval;
            (*(port_req)).offset1 = (*(mport)).offset1;
            (*(port_req)).offset2 = (*(mport)).offset2;
            (*(port_req)).hstart = (*(mport)).hstart;
            (*(port_req)).hstop = (*(mport)).hstop;
            (*(port_req)).word_length = (*(mport)).word_length;
            (*(port_req)).blk_pack_mode = (*(mport)).blk_pack_mode;
            (*(port_req)).blk_grp_count = (*(mport)).blk_grp_count;
            (*(port_req)).lane_ctrl = (*(mport)).lane_ctrl;
        }
    }
    if (((*(swrm)).master_id) == ((((1 as i32)) as u32))) {
        uc = ((swrm_get_uc((*(swrm)).bus_clk)) as u32);
        port_id_offset = (((((((((((*(port_req)).dev_num) as i32)).wrapping_sub((1 as i32)))).wrapping_mul((14 as i32)))).wrapping_add((((*(port_req)).slave_port_id) as i32)))) as u32);
        if ((((port_id_offset) >= ((((154 as i32)) as u32)))) || ((!((((*((((((((&raw mut (*(swrm)).pp)) as *mut [swr_port_params; 154])).wrapping_offset((uc) as isize))) as *mut swr_port_params)).wrapping_offset((port_id_offset) as isize))).offset1) != 0)))) {
            return;
        }
        (*(port_req)).offset1 = ((((*((((((((&raw mut (*(swrm)).pp)) as *mut [swr_port_params; 154])).wrapping_offset((uc) as isize))) as *mut swr_port_params)).wrapping_offset((port_id_offset) as isize))).offset1) as u8);
    }
}

// source line 1571
unsafe extern "C" fn swrm_copy_data_port_config(mut master: *mut swr_master, mut bank: u8) {
    let mut value: u32 = (0 as u32);
    let mut slv_id: u32 = (0 as u32);
    let mut port_req: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut sinterval: u16 = (((65535 as i32)) as u16);
    let mut lane_ctrl: u8 = (0 as u8);
    let mut mport: *mut swrm_mports = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swrm_mports);
    let mut reg: [u32; 120] = core::mem::zeroed::<[u32; 120]>();
    let mut val: [u32; 120] = core::mem::zeroed::<[u32; 120]>();
    let mut len: i32 = (0 as i32);
    let mut hparams: u8 = (0 as u8);
    let mut controller_offset: u32 = (0 as u32);
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
    let mut dev_offset: [u8; 11] = core::mem::zeroed::<[u8; 11]>();
    if (!(!(swrm).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_copy_data_port_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swrm is null\n\0".as_ptr()) as *const u8), ((b"swrm_copy_data_port_config\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    {  };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
            mport = (((((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))) as *mut swrm_mports);
            if (!((*(mport)).port_en)) {
                continue '__kf_loop_1;
            }
            memset((((((&raw mut (dev_offset))) as *mut u8)) as *mut core::ffi::c_void), (255 as i32), (((11 as i32)) as u64));
            swrm_pcm_port_config(swrm, ((((i).wrapping_add((1 as i32)))) as u8), mport, ((1 as i32)) != 0);
            j = (0 as i32);
            lane_ctrl = (0 as u8);
            sinterval = (((65535 as i32)) as u16);
            {
                port_req = { {
}
((((((((*((((&raw mut (*(mport)).port_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut swr_port_info = { {
}
(((((((((*(port_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_port_info) }; port_req = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(port_req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mport)).port_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!(((*(port_req)).dev_num) != 0)) {
                        continue '__kf_loop_2;
                    }
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                    slv_id = (((*(port_req)).slave_port_id) as u32);
                    swrm_get_device_frame_shape(swrm, mport, port_req);
                    if ((j) == ((1 as i32))) {
                        sinterval = (*(port_req)).sinterval;
                        lane_ctrl = (*(port_req)).lane_ctrl;
                    } else {
                        if ((((((sinterval) as i32)) != ((((*(port_req)).sinterval) as i32)))) || (((((lane_ctrl) as i32)) != ((((*(port_req)).lane_ctrl) as i32))))) {
                            {
                                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_copy_data_port_config\0".as_ptr()) as *const u8))) != 0 {
                                    { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s:slaves/slave ports attaching to mport%d are not using same SI or data lane, update slave tables,bailing out without setting port config\n\0".as_ptr()) as *const u8), ((b"swrm_copy_data_port_config\0".as_ptr()) as *const u8), i);
 };
                                }
                            }
                            return;
                        }
                    }
                    if ((len) < ((120 as i32))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((288 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).req_ch) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((len) < ((120 as i32))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((290 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((((*(port_req)).sinterval) as i32)) & ((255 as i32)))) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((len) < ((120 as i32))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((291 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((((((*(port_req)).sinterval) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((len) < ((120 as i32)))) && ((((((*(port_req)).offset1) as i32)) != ((255 as i32))))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((292 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).offset1) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((len) < ((120 as i32)))) && ((((((*(port_req)).offset2) as i32)) != ((255 as i32))))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((293 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).offset2) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((((len) < ((120 as i32)))) && ((((((*(port_req)).hstart) as i32)) != ((255 as i32)))))) && ((((((*(port_req)).hstop) as i32)) != ((255 as i32))))) {
                        hparams = (((((((((*(port_req)).hstart) as i32)) << (((4 as i32)) as u32))) | ((((*(port_req)).hstop) as i32)))) as u8);
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((294 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | (((((((hparams) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((len) < ((120 as i32)))) && ((((((*(port_req)).word_length) as i32)) != ((255 as i32))))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((259 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).word_length) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((len) < ((120 as i32)))) && ((((((*(port_req)).blk_pack_mode) as i32)) != ((255 as i32))))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((295 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).blk_pack_mode) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((len) < ((120 as i32)))) && ((((((*(port_req)).blk_grp_count) as i32)) != ((255 as i32))))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((289 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).blk_grp_count) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((len) < ((120 as i32)))) && ((((((*(port_req)).lane_ctrl) as i32)) != ((255 as i32))))) {
                        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                        (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((((296 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))).wrapping_add((((((16 as i32)).wrapping_mul(((bank) as i32)))) as u32)))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).lane_ctrl) as i32)) << (((24 as i32)) as u32))) as u32)));
                    }
                    if ((((len) < ((120 as i32)))) && ((((*(port_req)).req_ch_rate) != ((*(port_req)).ch_rate)))) {
                        {  };
                        if (((((*(mport)).dir) as i32)) == ((0 as i32))) {
                            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                            (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((258 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((16777216 as i32)) as u32)));
                        } else {
                            if (((((*(mport)).dir) as i32)) == ((1 as i32))) {
                                (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                                (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((258 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)))) | ((((33554432 as i32)) as u32)));
                            }
                        }
                        if ((len) < ((120 as i32))) {
                            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                            (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((468 as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*(port_req)).slave_port_id) as i32)))))) | (((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))))) | ((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))))) | ((67108864 as i32)))) as u32);
                        }
                        if ((len) < ((120 as i32))) {
                            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                            (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((460 as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*(port_req)).slave_port_id) as i32)))))) | (((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))))) | ((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))))) | ((16777216 as i32)))) as u32);
                        }
                        if ((len) < ((120 as i32))) {
                            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                            (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((((452 as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*(port_req)).slave_port_id) as i32)))))) | (((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))))) | ((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))))) | ((16777216 as i32)))) as u32);
                        }
                    } else {
                        if ((len) < ((120 as i32))) {
                            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                            (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((258 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(slv_id))))) | (((((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))) as u32)))) | ((((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))) as u32)));
                        }
                        if ((((len) < ((120 as i32)))) && ((((*(swrm)).master_id) == ((((5 as i32)) as u32))))) {
                            (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16416 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
                            (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((468 as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*(port_req)).slave_port_id) as i32)))))) | (((((get_cmd_id(swrm)) as i32)) << (((16 as i32)) as u32))))) | ((((((*(port_req)).dev_num) as i32)) << (((20 as i32)) as u32))))) as u32);
                        }
                    }
                    (*(port_req)).ch_en = (*(port_req)).req_ch;
                    (*((((&raw mut (dev_offset))) as *mut u8)).wrapping_offset(((*(port_req)).dev_num) as isize)) = (*(port_req)).offset1;
                }
            }
            if (((*(swrm)).master_id) == ((((3 as i32)) as u32))) {
                (*(mport)).sinterval = sinterval;
                (*(mport)).lane_ctrl = lane_ctrl;
            } else {
                if (((*(swrm)).master_id) == ((((5 as i32)) as u32))) {
                    (*(mport)).sinterval = sinterval;
                    (*(mport)).lane_ctrl = lane_ctrl;
                    (*(mport)).word_length = (((15 as i32)) as u8);
                    (*(mport)).hstart = (((1 as i32)) as u8);
                    (*(mport)).hstop = (((15 as i32)) as u8);
                }
            }
            value = (((((((*(mport)).req_ch) as i32)) << (((24 as i32)) as u32))) as u32);
            if (((((*(mport)).offset2) as i32)) != ((255 as i32))) {
                { let __old = value; let __nv = (__old | ((((((((*(mport)).offset2) as i32)) << (((16 as i32)) as u32))) as u32))); value = __nv; __nv };
            }
            controller_offset = ((swrm_get_controller_offset1(swrm, (((&raw mut (dev_offset))) as *mut u8), (*(mport)).offset1)) as u32);
            { let __old = value; let __nv = (__old | (((controller_offset) << (((8 as i32)) as u32)))); value = __nv; __nv };
            (*(mport)).offset1 = ((controller_offset) as u8);
            { let __old = value; let __nv = (__old | ((((((((*(mport)).sinterval) as i32)) & ((255 as i32)))) as u32))); value = __nv; __nv };
            if ((len) < ((120 as i32))) {
                (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((((4132 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32);
                (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = value;
                {  };
            }
            if ((len) < ((120 as i32))) {
                (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((((4156 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32);
                (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((*(mport)).sinterval) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u32);
            }
            if ((((len) < ((120 as i32)))) && ((((((*(mport)).lane_ctrl) as i32)) != ((255 as i32))))) {
                (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((((4136 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32);
                (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((*(mport)).lane_ctrl) as u32);
            }
            if ((((len) < ((120 as i32)))) && ((((((*(mport)).word_length) as i32)) != ((255 as i32))))) {
                (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((4140 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))) as u32);
                (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((*(mport)).word_length) as u32);
            }
            if ((((len) < ((120 as i32)))) && ((((((*(mport)).blk_grp_count) as i32)) != ((255 as i32))))) {
                (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((((4144 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32);
                (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((*(mport)).blk_grp_count) as u32);
            }
            if ((len) < ((120 as i32))) {
                if (((((((*(mport)).hstart) as i32)) != ((255 as i32)))) && ((((((*(mport)).hstop) as i32)) != ((255 as i32))))) {
                    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((((4148 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32);
                    hparams = (((((((((*(mport)).hstop) as i32)) << (((4 as i32)) as u32))) | ((((*(mport)).hstart) as i32)))) as u8);
                    (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = ((hparams) as u32);
                } else {
                    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((((4148 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32);
                    hparams = (((240 as i32)) as u8);
                    (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = ((hparams) as u32);
                }
            }
            if ((((len) < ((120 as i32)))) && ((((((*(mport)).blk_pack_mode) as i32)) != ((255 as i32))))) {
                (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((((4152 as i32)).wrapping_add((((256 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))))).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32);
                (*((((&raw mut (val))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((*(mport)).blk_pack_mode) as u32);
            }
            (*(mport)).ch_en = (*(mport)).req_ch;
        }
    }
    swrm_reg_dump(swrm, (((&raw mut (reg))) as *mut u32), (((&raw mut (val))) as *mut u32), len, ((b"swrm_copy_data_port_config\0".as_ptr()) as *const u8));
    swr_master_bulk_write(swrm, (((&raw mut (reg))) as *mut u32), (((&raw mut (val))) as *mut u32), ((len) as u32));
}

// source line 1872
unsafe extern "C" fn swrm_apply_port_config(mut master: *mut swr_master) {
    let mut bank: u8 = 0 as u8;
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_apply_port_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid handle to swr controller\n\0".as_ptr()) as *const u8), ((b"swrm_apply_port_config\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    bank = get_inactive_bank_num(swrm);
    {  };
    if (!(((*(swrm)).disable_div2_clk_switch) != 0)) {
        swrm_cmd_fifo_wr_cmd(swrm, (((1 as i32)) as u8), (((15 as i32)) as u8), get_cmd_id(swrm), (((((224 as i32)).wrapping_add((((16 as i32)).wrapping_mul(((bank) as i32)))))) as u16));
    }
    swrm_copy_data_port_config(master, bank);
}

// source line 1897
unsafe extern "C" fn swrm_initialize_clk_base_scale(mut swrm: *mut swr_mstr_ctrl, mut dev_num: u8) {
    let mut clk_scale: i32 = (0 as i32);
    let mut n_row: i32 = (0 as i32);
    let mut n_col: i32 = (0 as i32);
    let mut cls_id: i32 = (0 as i32);
    let mut addr_id: i32 = (0 as i32);
    let mut dev_id: i64 = (0 as i64);
    let mut frame_shape: i32 = (0 as i32);
    let mut active_bank: u8 = (0 as u8);
    if ((((dev_num) as i32)) == ((0 as i32))) {
        return;
    }
    cls_id = ((swr_master_read(swrm, (((((1332 as i32)).wrapping_add((((8 as i32)).wrapping_mul(((dev_num) as i32)))))) as u32))) as i32);
    addr_id = ((swr_master_read(swrm, (((((1328 as i32)).wrapping_add((((8 as i32)).wrapping_mul(((dev_num) as i32)))))) as u32))) as i32);
    dev_id = ((((((cls_id) as i64)) << (((32 as i32)) as u32))) | (((addr_id) as i64)));
    if (((((cls_id) & ((65280 as i32)))) != 0) || (((((dev_id) == ((68737761827 as i64)))) || (((dev_id) == ((68737761828 as i64))))))) {
        active_bank = get_active_bank_num(swrm);
        if ((((active_bank) as i32)) != ((0 as i32))) {
            frame_shape = ((swr_master_read(swrm, (((((4124 as i32)).wrapping_add((((64 as i32)).wrapping_mul(((active_bank) as i32)))))) as u32))) as i32);
            n_row = ((((frame_shape) & ((248 as i32)))) >> (((3 as i32)) as u32));
            n_col = ((frame_shape) & ((7 as i32)));
            enable_bank_switch(swrm, active_bank, ((n_row) as u8), ((n_col) as u8));
        }
        swrm_cmd_fifo_wr_cmd(swrm, (((1 as i32)) as u8), dev_num, get_cmd_id(swrm), (((77 as i32)) as u16));
        clk_scale = { let __v = ({ let __a: i32 = (((*(swrm)).mclk_freq).wrapping_mul((2 as i32))); let __b: i32 = (*(swrm)).bus_clk; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } };
        swrm_cmd_fifo_wr_cmd(swrm, ((clk_scale) as u8), dev_num, get_cmd_id(swrm), (((98 as i32)) as u16));
        swrm_cmd_fifo_wr_cmd(swrm, ((clk_scale) as u8), dev_num, get_cmd_id(swrm), (((114 as i32)) as u16));
    }
}

// source line 1937
unsafe extern "C" fn swrm_update_clk_base_and_scale(mut master: *mut swr_master, mut inactive_bank: u8) -> i32 {
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
    let mut status: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut clk_scale: i32 = (1 as i32);
    val = swr_master_read(swrm, (((4240 as i32)) as u32));
    {
        swr_dev = { {
}
((((((((*((((&raw mut (*(master)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(master)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(swr_dev)).dev_num) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            if (!((*(swr_dev)).paging_support)) {
                continue '__kf_loop_1;
            }
            status = ((((val) >> (((((2 as i32)).wrapping_mul((((*(swr_dev)).dev_num) as i32)))) as u32))) & ((((3 as i32)) as u32)));
            if ((((status) == ((((1 as i32)) as u32)))) || (((status) == ((((2 as i32)) as u32))))) {
                swrm_cmd_fifo_wr_cmd(swrm, (((1 as i32)) as u8), (*(swr_dev)).dev_num, get_cmd_id(swrm), (((77 as i32)) as u16));
                clk_scale = { let __v = ({ let __a: i32 = (((*(swrm)).mclk_freq).wrapping_mul((2 as i32))); let __b: i32 = (*(swrm)).bus_clk; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } };
                swrm_cmd_fifo_wr_cmd(swrm, ((clk_scale) as u8), (*(swr_dev)).dev_num, get_cmd_id(swrm), (((((98 as i32)).wrapping_add((((16 as i32)).wrapping_mul(((inactive_bank) as i32)))))) as u16));
                {  };
            }
        }
    }
    return (0 as i32);
}

// source line 1968
unsafe extern "C" fn swrm_slvdev_datapath_control(mut master: *mut swr_master, mut enable: bool) -> i32 {
    let mut bank: u8 = 0 as u8;
    let mut value: u32 = 0 as u32;
    let mut n_row: u32 = 0 as u32;
    let mut n_col: u32 = 0 as u32;
    let mut row: u32 = 0 as u32;
    let mut col: u32 = 0 as u32;
    let mut bus_clk_div_factor: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut ssp_period: u8 = 0 as u8;
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut mask: i32 = 0 as i32;
    let mut inactive_bank: u8 = 0 as u8;
    let mut frame_sync: i32 = 0 as i32;
    '__lbl_exit: {
        value = (0 as u32);
        n_row = (0 as u32);
        n_col = (0 as u32);
        row = (0 as u32);
        col = (0 as u32);
        ssp_period = (0 as u8);
        swrm = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
        mask = (16713727 as i32);
        frame_sync = (4000 as i32);
        if (!(!(swrm).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_slvdev_datapath_control\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swrm is null\n\0".as_ptr()) as *const u8), ((b"swrm_slvdev_datapath_control\0".as_ptr()) as *const u8)) };
}
 };
            return ((14 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
        if (((((*(swrm)).state) == ((4 as i32)))) && ((!(enable)))) {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                {  };
                break '__lbl_exit;
            }
            clear_bit((((1 as i32)) as i64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *mut u64));
            swrm_cleanup_disabled_port_reqs(master);
            if (!(swrm_is_port_en(master))) {
                {  };
                pm_runtime_mark_last_busy((*(swrm)).dev);
                pm_runtime_put_autosuspend((*(swrm)).dev);
            }
            break '__lbl_exit;
        }
        bank = get_inactive_bank_num(swrm);
        if enable {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                {  };
                break '__lbl_exit;
            }
            clear_bit((0 as i64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *mut u64));
            ret = swrm_get_port_config(swrm);
            if (ret) != 0 {
                swrm_cleanup_disabled_port_reqs(master);
                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            swr_master_write(swrm, (((((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (((1965565 as i32)) as u32));
            swrm_apply_port_config(master);
        } else {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                {  };
                break '__lbl_exit;
            }
            clear_bit((((1 as i32)) as i64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *mut u64));
            swrm_disable_ports(master, bank);
        }
        {  };
        if enable {
            n_col = (((7 as i32)) as u32);
            col = (((16 as i32)) as u32);
            if (((*(swrm)).bus_clk) == ((600000 as i32))) {
                n_col = (0 as u32);
                col = (((2 as i32)) as u32);
            }
        } else {
            if (!(((*(master)).num_port) != 0)) {
                n_col = (0 as u32);
                col = (((2 as i32)) as u32);
            } else {
                n_col = (((7 as i32)) as u32);
                col = (((16 as i32)) as u32);
            }
        }
        if (((*(swrm)).mclk_freq) == ((11289600 as i32))) {
            {  };
            n_row = (((3 as i32)) as u32);
            row = (((64 as i32)) as u32);
            frame_sync = (3675 as i32);
        } else {
            if (((*(swrm)).mclk_freq) == ((12288000 as i32))) {
                {  };
                n_row = (((3 as i32)) as u32);
                row = (((64 as i32)) as u32);
                frame_sync = (4000 as i32);
            } else {
                {  };
                n_row = (((1 as i32)) as u32);
                row = (((50 as i32)) as u32);
                frame_sync = (4000 as i32);
            }
        }
        ssp_period = ((swrm_get_ssp_period(swrm, ((row) as i32), ((col) as i32), frame_sync)) as u8);
        bus_clk_div_factor = ((swrm_get_clk_div((*(swrm)).mclk_freq, (*(swrm)).bus_clk)) as i32);
        {  };
        value = swr_master_read(swrm, (((((4124 as i32)).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u32));
        { let __old = value; let __nv = (__old & ((((!(mask))) as u32))); value = __nv; __nv };
        { let __old = value; let __nv = (__old | (((((((((n_row) << (((3 as i32)) as u32))) | (n_col))) | (((((bus_clk_div_factor) << (((8 as i32)) as u32))) as u32)))) | (((((((((ssp_period) as i32)).wrapping_sub((1 as i32)))) << (((16 as i32)) as u32))) as u32))))); value = __nv; __nv };
        swr_master_write(swrm, (((((4124 as i32)).wrapping_add((((64 as i32)).wrapping_mul(((bank) as i32)))))) as u16), value);
        {  };
        swrm_update_clk_base_and_scale(master, bank);
        enable_bank_switch(swrm, bank, ((n_row) as u8), ((n_col) as u8));
        inactive_bank = (((if (((bank) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u8);
        swrm_update_clk_base_and_scale(master, inactive_bank);
        if enable {
            swrm_copy_data_port_config(master, inactive_bank);
        } else {
            swrm_disable_ports(master, inactive_bank);
            swrm_cleanup_disabled_port_reqs(master);
        }
        if (!(swrm_is_port_en(master))) {
            {  };
            pm_runtime_mark_last_busy((*(swrm)).dev);
            pm_runtime_put_autosuspend((*(swrm)).dev);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 2116
unsafe extern "C" fn swrm_connect_port(mut master: *mut swr_master, mut portinfo: *mut swr_params) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut port_req: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    let mut ret: i32 = 0 as i32;
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut mport: *mut swrm_mports = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swrm_mports);
    let mut mstr_port_id: u8 = 0 as u8;
    let mut mstr_ch_msk: u8 = 0 as u8;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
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
    '__lbl_mem_fail: {
        '__lbl_port_fail: {
            ret = (0 as i32);
            swrm = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
            {  };
            if (!(!(portinfo).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(swrm).is_null())) {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_connect_port\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: Invalid handle to swr controller\n\0".as_ptr()) as *const u8), ((b"swrm_connect_port\0".as_ptr()) as *const u8));
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
            mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            if (!((*(swrm)).dev_up)) {
                swr_port_response(master, (*(portinfo)).tid);
                mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            if (!(swrm_is_port_en(master))) {
                pm_runtime_get_sync((*(swrm)).dev);
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(portinfo)).num_port) as i32)))) { break '__kf_loop_1; }
                    ret = swrm_get_master_port(swrm, (((&raw mut (mstr_port_id))) as *mut u8), (((&raw mut (mstr_ch_msk))) as *mut u8), (*((((&raw mut (*(portinfo)).port_type)) as *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize)));
                    if (ret) != 0 {
                        {
                            if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_connect_port\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: mstr portid for slv port %d not found\n\0".as_ptr()) as *const u8), ((b"swrm_connect_port\0".as_ptr()) as *const u8), (((*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
 };
                            }
                        }
                        break '__lbl_port_fail;
                    }
                    mport = (((((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((mstr_port_id) as isize))) as *mut swrm_mports);
                    port_req = swrm_get_port_req(mport, (*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize)), (*(portinfo)).dev_num);
                    if (!(!(port_req).is_null())) {
                        port_req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut swr_port_info);
                        if (!(!(port_req).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_mem_fail;
                        }
                        {  };
                        (*(port_req)).dev_num = (*(portinfo)).dev_num;
                        (*(port_req)).slave_port_id = (*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize));
                        (*(port_req)).num_ch = (*((((&raw mut (*(portinfo)).num_ch)) as *mut u8)).wrapping_offset((i) as isize));
                        (*(port_req)).ch_rate = (*((((&raw mut (*(portinfo)).ch_rate)) as *mut u32)).wrapping_offset((i) as isize));
                        (*(port_req)).req_ch_rate = (*((((&raw mut (*(portinfo)).ch_rate)) as *mut u32)).wrapping_offset((i) as isize));
                        if swrm_is_fractional_sample_rate((*(port_req)).ch_rate) {
                            (*(port_req)).ch_rate = ((swrm_adjust_sample_rate((*(port_req)).ch_rate)) as u32);
                        }
                        (*(port_req)).ch_en = (0 as u8);
                        (*(port_req)).master_port_id = mstr_port_id;
                        list_add((((&raw mut (*(port_req)).list)) as *mut list_head), (((&raw mut (*(mport)).port_req_list)) as *mut list_head));
                    }
                    { let __lp = ((&raw mut (*(port_req)).req_ch)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(portinfo)).ch_en)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u8))); *__lp = __nv; __nv };
                    {  };
                    mport = (((((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((mstr_port_id) as isize))) as *mut swrm_mports);
                    (*(mport)).port_en = ((1 as i32)) != 0;
                    { let __lp = ((&raw mut (*(mport)).req_ch)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((mstr_ch_msk) as i32)) as u8))); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(master)).port_en_mask)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((mstr_port_id) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    if ((((*(swrm)).clk_stop_mode0_supp) != 0) && (((*(swrm)).dynamic_port_map_supported) != 0)) {
                        { let __lp = ((&raw mut (*(mport)).ch_rate)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(portinfo)).ch_rate)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        swrm_update_bus_clk(swrm);
                    } else {
                        (*(mport)).ch_rate = (*((((&raw mut (*(portinfo)).ch_rate)) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            }
            { let __lp = ((&raw mut (*(master)).num_port)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((((*(portinfo)).num_port) as i32)) as u8)); *__lp = __nv; __nv };
            set_bit((0 as i64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *mut u64));
            swr_port_response(master, (*(portinfo)).tid);
            mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
            return (0 as i32);
        } // label: port_fail
    } // label: mem_fail
    swr_port_response(master, (*(portinfo)).tid);
    swrm_cleanup_disabled_port_reqs(master);
    mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2227
unsafe extern "C" fn swrm_disconnect_port(mut master: *mut swr_master, mut portinfo: *mut swr_params) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut port_req: *mut swr_port_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_port_info);
    let mut mport: *mut swrm_mports = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swrm_mports);
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut mstr_port_id: u8 = 0 as u8;
    let mut mstr_ch_mask: u8 = 0 as u8;
    let mut num_port: u8 = 0 as u8;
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
    static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        ret = (0 as i32);
        swrm = ((swr_get_ctrl_data(((master) as *const swr_master))) as *mut swr_mstr_ctrl);
        num_port = (0 as u8);
        if (!(!(swrm).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: Invalid handle to swr controller\n\0".as_ptr()) as *const u8), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(portinfo).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: portinfo is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(portinfo)).num_port) as i32)))) { break '__kf_loop_1; }
                ret = swrm_get_master_port(swrm, (((&raw mut (mstr_port_id))) as *mut u8), (((&raw mut (mstr_ch_mask))) as *mut u8), (*((((&raw mut (*(portinfo)).port_type)) as *mut u8)).wrapping_offset((i) as isize)), (*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize)));
                if (ret) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: mstr portid for slv port %d not found\n\0".as_ptr()) as *const u8), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8), (((*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
 };
                        }
                    }
                    break '__lbl_err;
                }
                mport = (((((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((mstr_port_id) as isize))) as *mut swrm_mports);
                port_req = swrm_get_port_req(mport, (*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize)), (*(portinfo)).dev_num);
                if (!(!(port_req).is_null())) {
                    {
                        if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s:port not enabled : port %d\n\0".as_ptr()) as *const u8), ((b"swrm_disconnect_port\0".as_ptr()) as *const u8), (((*((((&raw mut (*(portinfo)).port_id)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
 };
                        }
                    }
                    continue '__kf_loop_1;
                }
                { let __lp = ((&raw mut (*(port_req)).req_ch)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((*((((&raw mut (*(portinfo)).ch_en)) as *mut u8)).wrapping_offset((i) as isize))) as i32)))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(mport)).req_ch)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!(((mstr_ch_mask) as i32)))) as u8))); *__lp = __nv; __nv };
                if ((((((*(swrm)).clk_stop_mode0_supp) != 0) && (((*(swrm)).dynamic_port_map_supported) != 0))) && ((!(((*(mport)).req_ch) != 0)))) {
                    (*(mport)).ch_rate = (0 as u32);
                    swrm_update_bus_clk(swrm);
                } else {
                    if (((((*(mport)).ch_rate) > ((0 as u32)))) && ((((((*(mport)).req_ch) as i32)) != ((0 as i32))))) {
                        { let __lp = ((&raw mut (*(mport)).ch_rate)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(port_req)).ch_rate); *__lp = __nv; __nv };
                        swrm_update_bus_clk(swrm);
                    }
                }
                { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __old };
            }
        }
        if (((((*(master)).num_port) as i32)) > (((num_port) as i32))) {
            { let __lp = ((&raw mut (*(master)).num_port)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub(((((num_port) as i32)) as u8)); *__lp = __nv; __nv };
        } else {
            (*(master)).num_port = (0 as u8);
        }
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(swrm)).port_req_pending)) as *mut u64)) as *mut u64));
        swr_port_response(master, (*(portinfo)).tid);
        mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
        return (0 as i32);
    } // label: err
    swr_port_response(master, (*(portinfo)).tid);
    mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2302
unsafe extern "C" fn swrm_find_alert_slave(mut swrm: *mut swr_mstr_ctrl, mut status: i32, mut devnum: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((((*(swrm)).num_dev).wrapping_add((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            if ((((status) & ((3 as i32)))) == ((2 as i32))) {
                (*(devnum)) = ((i) as u8);
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            { let __old = status; let __nv = (__old >> (((2 as i32)) as u32)); status = __nv; __nv };
        }
    }
    if found {
        return (0 as i32);
    } else {
        return ((22 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 2322
unsafe extern "C" fn swrm_enable_slave_irq(mut swrm: *mut swr_mstr_ctrl) {
    let mut i: i32 = 0 as i32;
    let mut status: i32 = (0 as i32);
    let mut temp: u32 = 0 as u32;
    status = ((swr_master_read(swrm, (((4240 as i32)) as u32))) as i32);
    if (!((status) != 0)) {
        {  };
        return;
    }
    {  };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((((*(swrm)).num_dev).wrapping_add((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            if (((status) & ((3 as i32)))) != 0 {
                if (!((*(swrm)).clk_stop_wakeup)) {
                    swrm_cmd_fifo_rd_cmd(swrm, (((((&raw mut (temp))) as *mut u32)) as *mut i32), ((i) as u8), get_cmd_id(swrm), (((64 as i32)) as u16), (((1 as i32)) as u32));
                    swrm_cmd_fifo_wr_cmd(swrm, (((255 as i32)) as u8), ((i) as u8), get_cmd_id(swrm), (((64 as i32)) as u16));
                }
                swrm_cmd_fifo_wr_cmd(swrm, (((4 as i32)) as u8), ((i) as u8), get_cmd_id(swrm), (((65 as i32)) as u16));
            }
            { let __old = status; let __nv = (__old >> (((2 as i32)) as u32)); status = __nv; __nv };
        }
    }
}

// source line 2350
unsafe extern "C" fn swrm_check_slave_change_status(mut swrm: *mut swr_mstr_ctrl, mut devnum: *mut [u8; 2], mut len: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut new_sts: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut dev_idx: u8 = (0 as u8);
    status = ((swr_master_read(swrm, (((4240 as i32)) as u32))) as i32);
    new_sts = status;
    if ((status) != ((*(swrm)).slave_status)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((((*(swrm)).num_dev).wrapping_add((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
                if ((((status) & ((3 as i32)))) != ((((*(swrm)).slave_status) & ((3 as i32))))) {
                    ret = ((status) & ((3 as i32)));
                    (*(((((devnum).wrapping_offset((dev_idx) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((i) as u8);
                    (*(((((devnum).wrapping_offset(({ let __old = dev_idx; let __nv = (__old).wrapping_add(1); dev_idx = __nv; __old }) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((ret) as u8);
                }
                { let __old = status; let __nv = (__old >> (((2 as i32)) as u32)); status = __nv; __nv };
                { let __lp = ((&raw mut (*(swrm)).slave_status)) as *mut i32; let __old = *__lp; let __nv = (__old >> (((2 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        (*(swrm)).slave_status = new_sts;
    }
    (*(len)) = dev_idx;
    return ret;
}

// source line 2377
unsafe extern "C" fn swrm_read_scp_registers(mut swrm: *mut swr_mstr_ctrl, mut dev_num: u8, mut func: *const u8) -> u64 {
    let mut temp: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut dev_id: u64 = (0 as u64);
    if (((*(swrm)).master_id) != ((((4 as i32)) as u32))) {
        return (0 as u64);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            swrm_cmd_fifo_rd_cmd(swrm, (((((&raw mut (temp))) as *mut u32)) as *mut i32), dev_num, get_cmd_id(swrm), (((((((80 as i32)) as u32)).wrapping_add(i))) as u16), (((1 as i32)) as u32));
            { let __old = dev_id; let __nv = (__old | (((((((temp) & ((((255 as i32)) as u32)))) as u64)) << ((((i).wrapping_mul((((8 as i32)) as u32)))) as u32)))); dev_id = __nv; __nv };
            {  };
        }
    }
    {  };
    return dev_id;
}

// source line 2397
unsafe extern "C" fn swrm_process_change_enum_slave_status(mut swrm: *mut swr_mstr_ctrl) {
    let mut status: u32 = 0 as u32;
    let mut chg_sts: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut num_enum_devs: u8 = (0 as u8);
    let mut enum_devnum: [[u8; 2]; 11] = core::mem::zeroed::<[[u8; 2]; 11]>();
    let mut devnum: u8 = (0 as u8);
    let mut reset: u8 = (0 as u8);
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut mstr: *mut swr_master = (((&raw mut (*(swrm)).master)) as *mut swr_master);
    status = swr_master_read(swrm, (((4240 as i32)) as u32));
    if ((status) == ((((*(swrm)).slave_status) as u32))) {
        {  };
        if (((*(swrm)).master_id) == ((((3 as i32)) as u32))) {
            {
                swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    reset = ((swr_reset_device(swr_dev)) as u8);
                    if ((((((reset) as i32)) != (((19 as i32)).wrapping_neg()))) && (((((reset) as i32)) != (((22 as i32)).wrapping_neg())))) {
                        {  };
                        reset = (0 as u8);
                    } else {
                        {  };
                    }
                }
            }
        }
        return;
    }
    num_enum_devs = (0 as u8);
    memset((((((&raw mut (enum_devnum))) as *mut [u8; 2])) as *mut core::ffi::c_void), (0 as i32), (22 as u64));
    chg_sts = ((swrm_check_slave_change_status(swrm, (((&raw mut (enum_devnum))) as *mut [u8; 2]), (((&raw mut (num_enum_devs))) as *mut u8))) as u32);
    if ((((num_enum_devs) as i32)) == ((0 as i32))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (((num_enum_devs) as u32)))) { break '__kf_loop_2; }
            chg_sts = (((*((((((((&raw mut (enum_devnum))) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32);
            devnum = (*((((((((&raw mut (enum_devnum))) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
            match ((chg_sts) as i128) {
                0 => '__kf_sw_3: {
                    {  };
                    if ((((devnum) as i32)) == ((0 as i32))) {
                        (*(swrm)).enable_slave_irq = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_3;
                },
                1 => '__kf_sw_3: {
                    {  };
                    swrm_initialize_clk_base_scale(swrm, devnum);
                    (*(swrm)).enable_slave_irq = ((1 as i32)) != 0;
                    break '__kf_sw_3;
                },
                2 => '__kf_sw_3: {
                    {  };
                    break '__kf_sw_3;
                },
                _ => {}
            }
        }
    }
}

// source line 2469
unsafe extern "C" fn swr_mstr_interrupt(mut irq: i32, mut dev: *mut core::ffi::c_void) -> u32 {
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut value: u32 = 0 as u32;
    let mut intr_sts: u32 = 0 as u32;
    let mut intr_sts_masked: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut devnum: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut mstr: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    let mut retry: i32 = 0 as i32;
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
    static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__8: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__9: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__10: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__11: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                swrm = ((dev) as *mut swr_mstr_ctrl);
                temp = (0 as u32);
                devnum = (0 as u8);
                ret = (1 as i32);
                mstr = (((&raw mut (*(swrm)).master)) as *mut swr_master);
                retry = (5 as i32);
                if core::hint::unlikely(((((swrm_lock_sleep(swrm)) as i32)) == ((0 as i32)))) {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s Failed to hold suspend\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    return (0 as u32);
                }
                mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                if (swrm_request_hw_vote(swrm, (0 as i32), ((1 as i32)) != 0)) != 0 {
                    ret = (0 as i32);
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (swrm_request_hw_vote(swrm, (1 as i32), ((1 as i32)) != 0)) != 0 {
                    ret = (0 as i32);
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                ret = swrm_clk_request(swrm, ((1 as i32)) != 0);
                if (ret) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: swrm clk failed\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    ret = (0 as i32);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                intr_sts = swr_master_read(swrm, (((((16384 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))));
                intr_sts_masked = ((intr_sts) & ((*(swrm)).intr_mask));
                {  };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: handle_irq
            1 => {
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((23 as i32)) as u32)))) { break '__kf_loop_1; }
                        value = ((intr_sts_masked) & ((((((1 as i32)) << ((i) as u32))) as u32)));
                        if (!((value) != 0)) {
                            continue '__kf_loop_1;
                        }
                        match ((value) as i128) {
                            1 => '__kf_sw_2: {
                                {  };
                                status = swr_master_read(swrm, (((4240 as i32)) as u32));
                                ret = swrm_find_alert_slave(swrm, ((status) as i32), (((&raw mut (devnum))) as *mut u8));
                                if (ret) != 0 {
                                    {
                                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: no slave alert found.spurious interrupt\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8));
 };
                                        }
                                    }
                                    break '__kf_sw_2;
                                }
                                swrm_cmd_fifo_rd_cmd(swrm, (((((&raw mut (temp))) as *mut u32)) as *mut i32), devnum, get_cmd_id(swrm), (((64 as i32)) as u16), (((1 as i32)) as u32));
                                swrm_cmd_fifo_wr_cmd(swrm, (((4 as i32)) as u8), devnum, get_cmd_id(swrm), (((64 as i32)) as u16));
                                swrm_cmd_fifo_wr_cmd(swrm, (0 as u8), devnum, get_cmd_id(swrm), (((64 as i32)) as u16));
                                {
                                    swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                                    let mut __kf_first_3: bool = true;
                                    '__kf_loop_3: loop {
                                        if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                                        if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                                        if (((((*(swr_dev)).dev_num) as i32)) != (((devnum) as i32))) {
                                            continue '__kf_loop_3;
                                        }
                                        if !((*(swr_dev)).slave_irq).is_null() {
                                            '__kf_loop_4: loop {
                                                '__kf_dw_4: {
                                                    (*(swr_dev)).slave_irq_pending = ((0 as i32)) != 0;
                                                    handle_nested_irq(irq_find_mapping((*(swr_dev)).slave_irq, (0 as u64)));
                                                }
                                                if !(((((((*(swr_dev)).slave_irq_pending) as i32)) != 0) && (((((*(swrm)).dev_up) as i32)) != 0))) { break '__kf_loop_4; }
                                            }
                                        }
                                    }
                                }
                                break '__kf_sw_2;
                            },
                            2 => '__kf_sw_2: {
                                {  };
                                break '__kf_sw_2;
                            },
                            4 => '__kf_sw_2: {
                                mutex_lock((((&raw mut (enumeration_lock))) as *mut mutex));
                                swrm_enable_slave_irq(swrm);
                                swrm_process_change_enum_slave_status(swrm);
                                mutex_unlock((((&raw mut (enumeration_lock))) as *mut mutex));
                                break '__kf_sw_2;
                            },
                            8 => '__kf_sw_2: {
                                {
                                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR bus clsh detected\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8));
 };
                                    }
                                }
                                { let __lp = ((&raw mut (*(swrm)).intr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
                                swr_master_write(swrm, (((((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (*(swrm)).intr_mask);
                                break '__kf_sw_2;
                            },
                            16 => '__kf_sw_2: {
                                value = swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))));
                                {
                                    if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR read FIFO overflow fifo status %x\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8), value);
 };
                                    }
                                }
                                break '__kf_sw_2;
                            },
                            32 => '__kf_sw_2: {
                                value = swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))));
                                {
                                    if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR read FIFO underflow fifo status %x\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8), value);
 };
                                    }
                                }
                                break '__kf_sw_2;
                            },
                            64 => '__kf_sw_2: {
                                value = swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))));
                                {
                                    if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR write FIFO overflow fifo status %x\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8), value);
 };
                                    }
                                }
                                break '__kf_sw_2;
                            },
                            128 => '__kf_sw_2: {
                                value = swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))));
                                {
                                    if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR CMD error, fifo status 0x%x, flushing fifo\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8), value);
 };
                                    }
                                }
                                swr_master_write(swrm, (((776 as i32)) as u16), (((1 as i32)) as u32));
                                break '__kf_sw_2;
                            },
                            256 => '__kf_sw_2: {
                                {
                                    if (___ratelimit((((&raw mut (_rs__8))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR Port collision detected\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8));
 };
                                    }
                                }
                                { let __lp = ((&raw mut (*(swrm)).intr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u32))); *__lp = __nv; __nv };
                                swr_master_write(swrm, (((((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (*(swrm)).intr_mask);
                                break '__kf_sw_2;
                            },
                            512 => '__kf_sw_2: {
                                {  };
                                { let __lp = ((&raw mut (*(swrm)).intr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((512 as i32)))) as u32))); *__lp = __nv; __nv };
                                swr_master_write(swrm, (((((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (*(swrm)).intr_mask);
                                break '__kf_sw_2;
                            },
                            1024 => '__kf_sw_2: {
                                complete((((&raw mut (*(swrm)).broadcast)) as *mut completion));
                                {  };
                                break '__kf_sw_2;
                            },
                            2048 => '__kf_sw_2: {
                                swr_master_write(swrm, (((1280 as i32)) as u16), (0 as u32));
                                '__kf_loop_5: while (swr_master_read(swrm, (((1284 as i32)) as u32))) != 0 {
                                    if (!((retry) != 0)) {
                                        {  };
                                        break '__kf_loop_5;
                                    }
                                    { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old };
                                }
                                swr_master_write(swrm, (((1280 as i32)) as u16), (((1 as i32)) as u32));
                                break '__kf_sw_2;
                            },
                            4096 => '__kf_sw_2: {
                                break '__kf_sw_2;
                            },
                            8192 => '__kf_sw_2: {
                                swrm_check_link_status(swrm, ((1 as i32)) != 0);
                                break '__kf_sw_2;
                            },
                            16384 => '__kf_sw_2: {
                                break '__kf_sw_2;
                            },
                            65536 => '__kf_sw_2: {
                                if (((*(swrm)).state) == ((2 as i32))) {
                                    {  };
                                } else {
                                    {
                                        if (___ratelimit((((&raw mut (_rs__9))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR wokeup during clock stop\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8));
 };
                                        }
                                    }
                                    (*(swrm)).clk_stop_wakeup = ((1 as i32)) != 0;
                                    swrm_enable_slave_irq(swrm);
                                    (*(swrm)).clk_stop_wakeup = ((0 as i32)) != 0;
                                }
                                break '__kf_sw_2;
                            },
                            524288 => '__kf_sw_2: {
                                value = swr_master_read(swrm, (((((16464 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))));
                                {
                                    if (___ratelimit((((&raw mut (_rs__10))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR CMD Ignored, fifo status 0x%x\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8), value);
 };
                                    }
                                }
                                usleep_range((((3500 as i32)) as u64), (((3505 as i32)) as u64));
                                break '__kf_sw_2;
                            },
                            _ => '__kf_sw_2: {
                                {
                                    if (___ratelimit((((&raw mut (_rs__11))) as *mut ratelimit_state), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: SWR unknown interrupt value: %d\n\0".as_ptr()) as *const u8), ((b"swr_mstr_interrupt\0".as_ptr()) as *const u8), value);
 };
                                    }
                                }
                                ret = (0 as i32);
                                break '__kf_sw_2;
                            },
                        }
                    }
                }
                swr_master_write(swrm, (((((((16392 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), intr_sts);
                swr_master_write(swrm, (((((((16392 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (0 as u32));
                if (*(swrm)).enable_slave_irq {
                    mutex_lock((((&raw mut (enumeration_lock))) as *mut mutex));
                    swrm_enable_slave_irq(swrm);
                    (*(swrm)).enable_slave_irq = ((0 as i32)) != 0;
                    mutex_unlock((((&raw mut (enumeration_lock))) as *mut mutex));
                }
                intr_sts = swr_master_read(swrm, (((((16384 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val)))));
                intr_sts_masked = ((intr_sts) & ((*(swrm)).intr_mask));
                if (((intr_sts_masked) != 0) && ((!(pm_runtime_suspended((*(swrm)).dev))))) {
                    {  };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                swrm_clk_request(swrm, ((0 as i32)) != 0);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: err_audio_core_vote
            2 => {
                swrm_request_hw_vote(swrm, (1 as i32), ((0 as i32)) != 0);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: err_audio_hw_vote
            3 => {
                swrm_request_hw_vote(swrm, (0 as i32), ((0 as i32)) != 0);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: exit
            4 => {
                mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                swrm_unlock_sleep(swrm);
                return ((ret) as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 2707
unsafe extern "C" fn swrm_wakeup_interrupt(mut irq: i32, mut dev: *mut core::ffi::c_void) -> u32 {
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut ret: i32 = 0 as i32;
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        swrm = ((dev) as *mut swr_mstr_ctrl);
        ret = (1 as i32);
        if (((!(!(swrm).is_null()))) || ((!(!((*(swrm)).dev).is_null())))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swrm or dev is null\n\0".as_ptr()) as *const u8), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8)) };
}
 };
            return (0 as u32);
        }
        mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
        if (((((*(swrm)).state) == ((4 as i32)))) || ((!((*(swrm)).dev_up)))) {
            if (((*(swrm)).wake_irq) > ((0 as i32))) {
                if core::hint::unlikely((!(!(irq_get_irq_data((((*(swrm)).wake_irq) as u32))).is_null()))) {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: irq data is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8)) };
}
 };
                    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                    return (0 as u32);
                }
                mutex_lock((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
                if (!(irqd_irq_disabled(irq_get_irq_data((((*(swrm)).wake_irq) as u32))))) {
                    disable_irq_nosync((((*(swrm)).wake_irq) as u32));
                }
                mutex_unlock((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
            }
            mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            return ((ret) as u32);
        }
        mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
        if core::hint::unlikely(((((swrm_lock_sleep(swrm)) as i32)) == ((0 as i32)))) {
            {
                if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s Failed to hold suspend\n\0".as_ptr()) as *const u8), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__lbl_exit;
        }
        if (((*(swrm)).wake_irq) > ((0 as i32))) {
            if core::hint::unlikely((!(!(irq_get_irq_data((((*(swrm)).wake_irq) as u32))).is_null()))) {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: irq data is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_wakeup_interrupt\0".as_ptr()) as *const u8)) };
}
 };
                return (0 as u32);
            }
            mutex_lock((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
            if (!(irqd_irq_disabled(irq_get_irq_data((((*(swrm)).wake_irq) as u32))))) {
                disable_irq_nosync((((*(swrm)).wake_irq) as u32));
            }
            mutex_unlock((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
        }
        pm_runtime_get_sync((*(swrm)).dev);
        pm_runtime_mark_last_busy((*(swrm)).dev);
        pm_runtime_put_autosuspend((*(swrm)).dev);
        swrm_unlock_sleep(swrm);
    } // label: exit
    return ((ret) as u32);
    0 as u32
}

// source line 2758
unsafe extern "C" fn swrm_wakeup_work(mut work: *mut work_struct) {
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    '__lbl_exit: {
        swrm = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((15384 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_mstr_ctrl) };
        if (((!(!(swrm).is_null()))) || ((!(!((*(swrm)).dev).is_null())))) {
            { {
}
_printk(((b"\x013%s: swrm or dev is null\n\0".as_ptr()) as *const u8), ((b"swrm_wakeup_work\0".as_ptr()) as *const u8)) };
            return;
        }
        mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
        if (!((*(swrm)).dev_up)) {
            mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
            break '__lbl_exit;
        }
        mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
        if core::hint::unlikely(((((swrm_lock_sleep(swrm)) as i32)) == ((0 as i32)))) {
            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s Failed to hold suspend\n\0".as_ptr()) as *const u8), ((b"swrm_wakeup_work\0".as_ptr()) as *const u8));
 };
            break '__lbl_exit;
        }
        pm_runtime_get_sync((*(swrm)).dev);
        pm_runtime_mark_last_busy((*(swrm)).dev);
        pm_runtime_put_autosuspend((*(swrm)).dev);
        swrm_unlock_sleep(swrm);
    } // label: exit
    pm_relax((*(swrm)).dev);
}

// source line 2787
unsafe extern "C" fn swrm_get_device_status(mut swrm: *mut swr_mstr_ctrl, mut devnum: u8) -> i32 {
    let mut val: u32 = 0 as u32;
    (*(swrm)).slave_status = ((swr_master_read(swrm, (((4240 as i32)) as u32))) as i32);
    val = (((((*(swrm)).slave_status) >> ((((((devnum) as i32)).wrapping_mul((2 as i32)))) as u32))) as u32);
    { let __old = val; let __nv = (__old & ((((3 as i32)) as u32))); val = __nv; __nv };
    return ((val) as i32);
}

// source line 2797
unsafe extern "C" fn swrm_get_logical_dev_num(mut mstr: *mut swr_master, mut dev_id: u64, mut dev_num: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut id: u64 = (0 as u64);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((mstr) as *const swr_master))) as *mut swr_mstr_ctrl);
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut sdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut num_dev: u32 = (0 as u32);
    if (!(!(swrm).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid handle to swr controller\n\0".as_ptr()) as *const u8), ((b"swrm_get_logical_dev_num\0".as_ptr()) as *const u8)) };
        return ret;
    }
    num_dev = (*(swrm)).num_dev;
    mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    if (!((*(swrm)).dev_up)) {
        mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
        return ret;
    }
    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
    pm_runtime_get_sync((*(swrm)).dev);
    mutex_lock((((&raw mut (enumeration_lock))) as *mut mutex));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((num_dev).wrapping_add((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            id = ((((swr_master_read(swrm, (((((1332 as i32)).wrapping_add((((8 as i32)).wrapping_mul(i))))) as u32))) as u64)) << (((32 as i32)) as u32));
            { let __old = id; let __nv = (__old | (((swr_master_read(swrm, (((((1328 as i32)).wrapping_add((((8 as i32)).wrapping_mul(i))))) as u32))) as u64))); id = __nv; __nv };
            {  };
            {
                swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((((*(swr_dev)).addr) == (((id) & ((((281474976710655 as i64)) as u64)))))) || (((swrm_read_scp_registers(swrm, ((i) as u8), ((b"swrm_get_logical_dev_num\0".as_ptr()) as *const u8))) == ((*(swr_dev)).addr)))) {
                        let mut status: u32 = ((swrm_get_device_status(swrm, ((i) as u8))) as u32);
                        if ((((status) == ((((1 as i32)) as u32)))) || (((status) == ((((2 as i32)) as u32))))) {
                            (*(swr_dev)).dev_num = ((i) as u8);
                            if ((((((id) & ((((281474976710655 as i64)) as u64)))) == (dev_id))) || (((swrm_read_scp_registers(swrm, ((i) as u8), ((b"swrm_get_logical_dev_num\0".as_ptr()) as *const u8))) == (dev_id)))) {
                                (*(dev_num)) = ((i) as u8);
                                sdev = swr_dev;
                                ret = (0 as i32);
                                {  };
                            }
                        }
                    }
                }
            }
        }
    }
    {  };
    if ((((ret) == ((0 as i32)))) && (((sdev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device))))) {
        if (!((*(sdev)).clk_scale_initialized)) {
            swrm_initialize_clk_base_scale(swrm, (*(dev_num)));
        }
    }
    if (ret) != 0 {
        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: device 0x%llx is not ready\n\0".as_ptr()) as *const u8), ((b"swrm_get_logical_dev_num\0".as_ptr()) as *const u8), dev_id);
 };
    }
    mutex_unlock((((&raw mut (enumeration_lock))) as *mut mutex));
    pm_runtime_mark_last_busy((*(swrm)).dev);
    pm_runtime_put_autosuspend((*(swrm)).dev);
    return ret;
}

// source line 2875
unsafe extern "C" fn swrm_init_port_params(mut mstr: *mut swr_master, mut dev_num: u32, mut num_ports: u32, mut uc_arr: *mut swr_dev_frame_config) -> i32 {
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((mstr) as *const swr_master))) as *mut swr_mstr_ctrl);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut port_id_offset: i32 = 0 as i32;
    if (!(!(swrm).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid handle to swr controller\n\0".as_ptr()) as *const u8), ((b"swrm_init_port_params\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    if ((dev_num) == ((0 as u32))) {
        { {
}
_printk(((b"\x013%s: Invalid device number 0\n\0".as_ptr()) as *const u8), ((b"swrm_init_port_params\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (num_ports))) { break '__kf_loop_2; }
                    port_id_offset = ((((((((dev_num).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((14 as i32)) as u32)))).wrapping_add(((j) as u32)))) as i32);
                    ((*((((((((&raw mut (*(swrm)).pp)) as *mut [swr_port_params; 154])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((port_id_offset) as isize))).offset1 = ((*(((*(uc_arr).wrapping_offset((i) as isize))).pp).wrapping_offset((j) as isize))).offset1;
                    ((*((((((((&raw mut (*(swrm)).pp)) as *mut [swr_port_params; 154])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((port_id_offset) as isize))).lane_ctrl = ((*(((*(uc_arr).wrapping_offset((i) as isize))).pp).wrapping_offset((j) as isize))).lane_ctrl;
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2900
unsafe extern "C" fn swrm_device_wakeup_vote(mut mstr: *mut swr_master) {
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((mstr) as *const swr_master))) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid handle to swr controller\n\0".as_ptr()) as *const u8), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if core::hint::unlikely(((((swrm_lock_sleep(swrm)) as i32)) == ((0 as i32)))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s Failed to hold suspend\n\0".as_ptr()) as *const u8), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    if (swrm_request_hw_vote(swrm, (0 as i32), ((1 as i32)) != 0)) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s:lpass core hw enable failed\n\0".as_ptr()) as *const u8), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8));
 };
        }
    }
    if (swrm_request_hw_vote(swrm, (1 as i32), ((1 as i32)) != 0)) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s:lpass audio hw enable failed\n\0".as_ptr()) as *const u8), ((b"swrm_device_wakeup_vote\0".as_ptr()) as *const u8));
 };
        }
    }
    pm_runtime_get_sync((*(swrm)).dev);
}

// source line 2923
unsafe extern "C" fn swrm_device_wakeup_unvote(mut mstr: *mut swr_master) {
    let mut swrm: *mut swr_mstr_ctrl = ((swr_get_ctrl_data(((mstr) as *const swr_master))) as *mut swr_mstr_ctrl);
    if (!(!(swrm).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_device_wakeup_unvote\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid handle to swr controller\n\0".as_ptr()) as *const u8), ((b"swrm_device_wakeup_unvote\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    pm_runtime_mark_last_busy((*(swrm)).dev);
    pm_runtime_put_autosuspend((*(swrm)).dev);
    swrm_request_hw_vote(swrm, (1 as i32), ((0 as i32)) != 0);
    swrm_request_hw_vote(swrm, (0 as i32), ((0 as i32)) != 0);
    swrm_unlock_sleep(swrm);
}

// source line 2941
unsafe extern "C" fn swrm_master_init(mut swrm: *mut swr_mstr_ctrl) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut val: u32 = 0 as u32;
    let mut row_ctrl: u8 = (((1 as i32)) as u8);
    let mut col_ctrl: u8 = (0 as u8);
    let mut num_rows: u8 = (((50 as i32)) as u8);
    let mut ssp_period: u8 = (((1 as i32)) as u8);
    let mut retry_cmd_num: u8 = (((3 as i32)) as u8);
    let mut reg: [u32; 12] = core::mem::zeroed::<[u32; 12]>();
    let mut value: [u32; 12] = core::mem::zeroed::<[u32; 12]>();
    let mut temp: u32 = (0 as u32);
    let mut len: i32 = (0 as i32);
    if (((*(swrm)).master_id) == ((((1 as i32)) as u32))) {
        retry_cmd_num = (((1 as i32)) as u8);
    }
    if (((*(swrm)).version) >= ((17170432 as i32))) {
        if !((*(swrm)).swrm_hctl_reg).is_null() {
            temp = ioread32((((*(swrm)).swrm_hctl_reg) as *const core::ffi::c_void));
            { let __old = temp; let __nv = (__old & ((4294967293 as u32))); temp = __nv; __nv };
            iowrite32(temp, (((*(swrm)).swrm_hctl_reg) as *mut core::ffi::c_void));
            usleep_range((((500 as i32)) as u64), (((505 as i32)) as u64));
            temp = ioread32((((*(swrm)).swrm_hctl_reg) as *const core::ffi::c_void));
            {  };
        }
    }
    if (((*(swrm)).master_id) == ((((5 as i32)) as u32))) {
        row_ctrl = (((3 as i32)) as u8);
        num_rows = (((64 as i32)) as u8);
    }
    ssp_period = ((swrm_get_ssp_period(swrm, ((num_rows) as i32), (2 as i32), (4000 as i32))) as u8);
    {  };
    val = ((((((((((row_ctrl) as i32)) << (((3 as i32)) as u32))) | (((col_ctrl) as i32)))) | (((((((ssp_period) as i32)).wrapping_sub((1 as i32)))) << (((16 as i32)) as u32))))) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((4124 as i32)) as u32);
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = val;
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((1280 as i32)) as u32);
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    val = swr_master_read(swrm, (((4168 as i32)) as u32));
    { let __old = val; let __nv = (__old & ((((!((4063232 as i32)))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((4063232 as i32)) as u32))); val = __nv; __nv };
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((4168 as i32)) as u32);
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = val;
    val = ((retry_cmd_num) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((788 as i32)) as u32);
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = val;
    if (((*(swrm)).version) >= ((17235968 as i32))) {
        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((24 as i32)) as u32);
        (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (*(swrm)).ee_val;
    }
    if (((*(swrm)).master_id) == ((((5 as i32)) as u32))) {
        (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((1812 as i32)) as u32);
        (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    }
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((4 as i32)) as u32);
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((2 as i32)) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16392 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (4294967295 as u32);
    (*(swrm)).intr_mask = (((1965565 as i32)) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (*(swrm)).intr_mask;
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((4 as i32)) as u32);
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((3 as i32)) as u32);
    (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((len) as isize)) = (((((16480 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))));
    (*((((&raw mut (value))) as *mut u32)).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((1 as i32)) as u32);
    swr_master_bulk_write(swrm, (((&raw mut (reg))) as *mut u32), (((&raw mut (value))) as *mut u32), ((len) as u32));
    if (!(swrm_check_link_status(swrm, ((1 as i32)) != 0))) {
        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: swr link failed to connect\n\0".as_ptr()) as *const u8), ((b"swrm_master_init\0".as_ptr()) as *const u8));
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                usleep_range((((50 as i32)) as u64), (((55 as i32)) as u64));
                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s:reg:0x%x val:0x%x\n\0".as_ptr()) as *const u8), ((b"swrm_master_init\0".as_ptr()) as *const u8), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((i) as isize)), swr_master_read(swrm, (*((((&raw mut (reg))) as *mut u32)).wrapping_offset((i) as isize))));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(swrm)).version) >= ((17104897 as i32))) {
        swr_master_write(swrm, (((788 as i32)) as u16), ((swr_master_read(swrm, (((788 as i32)) as u32))) | ((2147483648 as u32))));
    }
    return ret;
}

// source line 3061
unsafe extern "C" fn swrm_event_notify(mut __kw_self: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut swrm: *mut swr_mstr_ctrl = { {
}
(((((((__kw_self) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((15088 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_mstr_ctrl) };
    if (((!(!(swrm).is_null()))) || ((!(!((*(swrm)).dev).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_event_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swrm or dev is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_event_notify\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((action) as i128) {
        1 => '__kf_sw_1: {
            schedule_work((((&raw mut (*(swrm)).dc_presence_work)) as *mut work_struct));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((((*(swrm)).ipc_wakeup) != 0) && ((!((*(swrm)).ipc_wakeup_triggered)))) {
                (*(swrm)).ipc_wakeup_triggered = ((1 as i32)) != 0;
                pm_stay_awake((*(swrm)).dev);
                schedule_work((((&raw mut (*(swrm)).wakeup_work)) as *mut work_struct));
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_event_notify\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: invalid event type: %lu\n\0".as_ptr()) as *const u8), ((b"swrm_event_notify\0".as_ptr()) as *const u8), action);
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 3091
unsafe extern "C" fn swrm_notify_work_fn(mut work: *mut work_struct) {
    let mut swrm: *mut swr_mstr_ctrl = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((15112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_mstr_ctrl) };
    if (((!(!(swrm).is_null()))) || ((!(!((*(swrm)).pdev).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_notify_work_fn\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swrm or pdev is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_notify_work_fn\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    swrm_wcd_notify((*(swrm)).pdev, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3104
unsafe extern "C" fn swr_mstr_ctrl_proc_read(mut filep: *mut file, mut buf: *mut u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut reg_val: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut ret: i64 = 0 as i64;
    let mut tmp_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    '__lbl_copy_err: {
        ret = (0 as i64);
        swrm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
        if (((((((((!((size) != 0))) || ((!(!(filep).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(buf).is_null()))))) || ((((*(ppos))) < ((0 as i64))))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        swrm = ((pde_data(((file_inode(((filep) as *const file))) as *const inode))) as *mut swr_mstr_ctrl);
        if (!(!(swrm).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        i = (((*(ppos))) as i32);
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
                if !(((i) <= ((24744 as i32)))) { break '__kf_loop_1; }
                if ((((i) > ((11348 as i32)))) && (((i) < ((16384 as i32))))) {
                    continue '__kf_loop_1;
                }
                usleep_range((((100 as i32)) as u64), (((150 as i32)) as u64));
                reg_val = ((swr_master_read(swrm, ((i) as u32))) as i32);
                len = scnprintf((((&raw mut (tmp_buf))) as *mut u8), (((25 as i32)) as u64), ((b"0x%.3x: 0x%.2x\n\0".as_ptr()) as *const u8), i, reg_val);
                if ((len) < ((0 as i32))) {
                    ret = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                if ((((((ret).wrapping_add(((len) as i64)))) as u64)) >= (((size).wrapping_sub((((1 as i32)) as u64))))) {
                    break '__kf_loop_1;
                }
                if (copy_to_user((((buf).wrapping_offset((ret) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    ret = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add((((4 as i32)) as i64)); *__lp = __nv; __nv };
                { let __old = ret; let __nv = __old.wrapping_add(((len) as i64)); ret = __nv; __nv };
            }
        }
    } // label: copy_err
    return ret;
    0 as i64
}

// source line 3153
unsafe extern "C" fn swrm_probe(mut pdev: *mut platform_device) -> i32 {
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut pdata: *mut swr_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_ctrl_platform_data);
    let mut i: u32 = 0 as u32;
    let mut num_ports: u32 = 0 as u32;
    let mut port_num: u32 = 0 as u32;
    let mut port_type: u32 = 0 as u32;
    let mut ch_mask: u32 = 0 as u32;
    let mut swrm_hctl_reg: u32 = 0 as u32;
    let mut temp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut map_size: u32 = 0 as u32;
    let mut map_length: u32 = 0 as u32;
    let mut ch_iter: u32 = 0 as u32;
    let mut old_port_num: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut lpass_core_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut lpass_core_audio: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut swr_mstr_ctrl_regdump_file: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    let mut swrm_hw_ver: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__8: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__9: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__10: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__11: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_memory_fail: {
        '__lbl_err_pdata_fail: {
            '__lbl_err_irq_fail: {
                '__lbl_err_mstr_fail: {
                    '__lbl_err_mstr_init_fail: {
                        '__lbl_err_parse_num_dev: {
                            swrm_hctl_reg = (0 as u32);
                            ch_iter = (0 as u32);
                            old_port_num = (0 as u32);
                            ret = (0 as i32);
                            lpass_core_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                            lpass_core_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                            swr_mstr_ctrl_regdump_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
                            swrm_hw_ver = (0 as u32);
                            swrm = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (20560u64), (3264 as u32))) as *mut swr_mstr_ctrl);
                            if (!(!(swrm).is_null())) {
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_err_memory_fail;
                            }
                            (*(swrm)).pdev = pdev;
                            (*(swrm)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                            platform_set_drvdata(pdev, ((swrm) as *mut core::ffi::c_void));
                            swr_set_ctrl_data((((&raw mut (*(swrm)).master)) as *mut swr_master), ((swrm) as *mut core::ffi::c_void));
                            pdata = ((dev_get_platdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut swr_ctrl_platform_data);
                            if (!(!(pdata).is_null())) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: pdata from parent is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                ret = ((22 as i32)).wrapping_neg();
                                break '__lbl_err_pdata_fail;
                            }
                            (*(swrm)).handle = (*(pdata)).handle;
                            if (!(!((*(swrm)).handle).is_null())) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swrm->handle is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                ret = ((22 as i32)).wrapping_neg();
                                break '__lbl_err_pdata_fail;
                            }
                            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-master-ee-val\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).ee_val)) as *mut u32));
                            if (ret) != 0 {
                                {  };
                                (*(swrm)).ee_val = (((1 as i32)) as u32);
                            }
                            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-master-version\0".as_ptr()) as *const u8), (((((&raw mut (*(swrm)).version)) as *mut i32)) as *mut u32));
                            if (ret) != 0 {
                                {  };
                                (*(swrm)).version = (33554432 as i32);
                            }
                            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr_master_id\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).master_id)) as *mut u32));
                            if (ret) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: failed to get master id\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                break '__lbl_err_pdata_fail;
                            }
                            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dynamic-port-map-supported\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).dynamic_port_map_supported)) as *mut u32));
                            if (ret) != 0 {
                                {  };
                                (*(swrm)).dynamic_port_map_supported = (((1 as i32)) as u32);
                            }
                            if (!((of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"swrm-io-base\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).swrm_base_reg)) as *mut u32))) != 0)) {
                                ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"swrm-io-base\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).swrm_base_reg)) as *mut u32));
                            }
                            if (!(((*(swrm)).swrm_base_reg) != 0)) {
                                (*(swrm)).read = (*(pdata)).read;
                                if (!(((*(swrm)).read).is_some())) {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swrm->read is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                    ret = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_pdata_fail;
                                }
                                (*(swrm)).write = (*(pdata)).write;
                                if (!(((*(swrm)).write).is_some())) {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swrm->write is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                    ret = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_pdata_fail;
                                }
                                (*(swrm)).bulk_write = (*(pdata)).bulk_write;
                                if (!(((*(swrm)).bulk_write).is_some())) {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swrm->bulk_write is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                    ret = ((22 as i32)).wrapping_neg();
                                    break '__lbl_err_pdata_fail;
                                }
                            } else {
                                (*(swrm)).swrm_dig_base = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), (((*(swrm)).swrm_base_reg) as u64), (((24744 as i32)) as u64))) as *mut u8);
                            }
                            (*(swrm)).core_vote = (*(pdata)).core_vote;
                            if (!((of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swrm-hctl-reg\0".as_ptr()) as *const u8), (((&raw mut (swrm_hctl_reg))) as *mut u32))) != 0)) {
                                (*(swrm)).swrm_hctl_reg = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((swrm_hctl_reg) as u64), (((4 as i32)) as u64))) as *mut u8);
                            }
                            (*(swrm)).clk = (*(pdata)).clk;
                            if (!(((*(swrm)).clk).is_some())) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swrm->clk is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                ret = ((22 as i32)).wrapping_neg();
                                break '__lbl_err_pdata_fail;
                            }
                            if (of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-clock-stop-mode0\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).clk_stop_mode0_supp)) as *mut u32))) != 0 {
                                (*(swrm)).clk_stop_mode0_supp = (0 as u32);
                            }
                            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-num-ports\0".as_ptr()) as *const u8), (((&raw mut (num_ports))) as *mut u32));
                            if (ret) != 0 {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: Failed to get num_ports\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                break '__lbl_err_pdata_fail;
                            }
                            (*(swrm)).num_ports = ((num_ports) as u8);
                            if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-port-mapping\0".as_ptr()) as *const u8), (((((&raw mut (map_size))) as *mut u32)) as *mut i32))).is_null())) {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"missing port mapping\n\0".as_ptr()) as *const u8));
 };
                                break '__lbl_err_pdata_fail;
                            }
                            map_length = (({ let __a: u64 = ((map_size) as u64); let __b: u64 = (12 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                            if ((num_ports) > ((((13 as i32)) as u32))) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:invalid number of swr ports\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                ret = ((22 as i32)).wrapping_neg();
                                break '__lbl_err_pdata_fail;
                            }
                            temp = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((map_size) as u64), (3264 as u32))) as *mut u32);
                            if (!(!(temp).is_null())) {
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_err_pdata_fail;
                            }
                            ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-port-mapping\0".as_ptr()) as *const u8), temp, (((((((3 as i32)) as u32)).wrapping_mul(map_length))) as u64));
                            if (ret) != 0 {
                                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: Failed to read port mapping\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                break '__lbl_err_pdata_fail;
                            }
                            {
                                i = (0 as u32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (map_length))) { break '__kf_loop_1; }
                                    port_num = (*(temp).wrapping_offset(((((((3 as i32)) as u32)).wrapping_mul(i))) as isize));
                                    port_type = (*(temp).wrapping_offset(((((((((3 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize));
                                    ch_mask = (*(temp).wrapping_offset(((((((((3 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((2 as i32)) as u32)))) as isize));
                                    if ((port_num) != (old_port_num)) {
                                        ch_iter = (0 as u32);
                                    }
                                    if ((((port_num) > ((((13 as i32)) as u32)))) || (((ch_iter) >= ((((8 as i32)) as u32))))) {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:invalid port_num %d or ch_iter %d\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), port_num, ch_iter);
 };
                                        break '__lbl_err_pdata_fail;
                                    }
                                    ((*((((((((&raw mut (*(swrm)).port_mapping)) as *mut [swrm_port_type; 8])).wrapping_offset((port_num) as isize))) as *mut swrm_port_type)).wrapping_offset((ch_iter) as isize))).port_type = ((port_type) as u8);
                                    if (((*(swrm)).master_id) == ((((5 as i32)) as u32))) {
                                        ((*((((((((&raw mut (*(swrm)).port_mapping)) as *mut [swrm_port_type; 8])).wrapping_offset((port_num) as isize))) as *mut swrm_port_type)).wrapping_offset(({ let __old = ch_iter; let __nv = (__old).wrapping_add(1); ch_iter = __nv; __old }) as isize))).ch_mask = (((1 as i32)) as u8);
                                    } else {
                                        ((*((((((((&raw mut (*(swrm)).port_mapping)) as *mut [swrm_port_type; 8])).wrapping_offset((port_num) as isize))) as *mut swrm_port_type)).wrapping_offset(({ let __old = ch_iter; let __nv = (__old).wrapping_add(1); ch_iter = __nv; __old }) as isize))).ch_mask = ((ch_mask) as u8);
                                    }
                                    old_port_num = port_num;
                                }
                            }
                            devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((temp) as *const core::ffi::c_void));
                            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,is-always-on\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).is_always_on)) as *mut u32));
                            if (ret) != 0 {
                                {  };
                            }
                            (*(swrm)).reg_irq = (*(pdata)).reg_irq;
                            ((*(swrm)).master).read = Some(swrm_read);
                            ((*(swrm)).master).write = Some(swrm_write);
                            ((*(swrm)).master).bulk_write = Some(swrm_bulk_write);
                            ((*(swrm)).master).get_logical_dev_num = Some(swrm_get_logical_dev_num);
                            ((*(swrm)).master).init_port_params = Some(swrm_init_port_params);
                            ((*(swrm)).master).connect_port = Some(swrm_connect_port);
                            ((*(swrm)).master).disconnect_port = Some(swrm_disconnect_port);
                            ((*(swrm)).master).slvdev_datapath_control = Some(swrm_slvdev_datapath_control);
                            ((*(swrm)).master).remove_from_group = Some(swrm_remove_from_group);
                            ((*(swrm)).master).device_wakeup_vote = Some(swrm_device_wakeup_vote);
                            ((*(swrm)).master).device_wakeup_unvote = Some(swrm_device_wakeup_unvote);
                            (((*(swrm)).master).dev).parent = (((&raw mut (*(pdev)).dev)) as *mut device);
                            (((*(swrm)).master).dev).of_node = ((*(pdev)).dev).of_node;
                            ((*(swrm)).master).num_port = (0 as u8);
                            (*(swrm)).rcmd_id = (0 as u8);
                            (*(swrm)).wcmd_id = (0 as u8);
                            (*(swrm)).cmd_id = (0 as u8);
                            (*(swrm)).slave_status = (0 as i32);
                            (*(swrm)).num_rx_chs = (0 as i32);
                            (*(swrm)).clk_ref_count = (0 as i32);
                            (*(swrm)).swr_irq_wakeup_capable = (0 as u32);
                            (*(swrm)).mclk_freq = (9600000 as i32);
                            (*(swrm)).bus_clk = (9600000 as i32);
                            if (((*(swrm)).master_id) == ((((5 as i32)) as u32))) {
                                (*(swrm)).mclk_freq = (12288000 as i32);
                                (*(swrm)).bus_clk = (12288000 as i32);
                            }
                            (*(swrm)).dev_up = ((1 as i32)) != 0;
                            (*(swrm)).state = (2 as i32);
                            (*(swrm)).ipc_wakeup = (0 as u32);
                            (*(swrm)).enable_slave_irq = ((0 as i32)) != 0;
                            (*(swrm)).clk_stop_wakeup = ((0 as i32)) != 0;
                            (*(swrm)).ipc_wakeup_triggered = ((0 as i32)) != 0;
                            (*(swrm)).disable_div2_clk_switch = (0 as u32);
                            init_completion((((&raw mut (*(swrm)).reset)) as *mut completion));
                            init_completion((((&raw mut (*(swrm)).broadcast)) as *mut completion));
                            init_completion((((&raw mut (*(swrm)).clk_off_complete)) as *mut completion));
                            {
                                __mutex_init((((&raw mut (*(swrm)).irq_lock)) as *mut mutex), ((b"&swrm->irq_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).mlock)) as *mut mutex), ((b"&swrm->mlock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).reslock)) as *mut mutex), ((b"&swrm->reslock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).force_down_lock)) as *mut mutex), ((b"&swrm->force_down_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).iolock)) as *mut mutex), ((b"&swrm->iolock\0".as_ptr()) as *const u8), (((&raw mut (__key__4))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).clklock)) as *mut mutex), ((b"&swrm->clklock\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).devlock)) as *mut mutex), ((b"&swrm->devlock\0".as_ptr()) as *const u8), (((&raw mut (__key__6))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).pm_lock)) as *mut mutex), ((b"&swrm->pm_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__7))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex), ((b"&swrm->runtime_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__8))) as *mut lock_class_key));
                            }
                            (*(swrm)).wlock_holders = (0 as i32);
                            (*(swrm)).pm_state = (0 as u32);
                            {
                                __init_waitqueue_head((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), ((b"&swrm->pm_wq\0".as_ptr()) as *const u8), (((&raw mut (__key__9))) as *mut lock_class_key));
                            }
                            cpu_latency_qos_add_request((((&raw mut (*(swrm)).pm_qos_req)) as *mut pm_qos_request), ((1 as i32)).wrapping_neg());
                            {
                                i = (0 as u32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((((13 as i32)) as u32)))) { break '__kf_loop_2; }
                                    INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).port_req_list)) as *mut list_head));
                                    if (((((*(swrm)).master_id) == ((((3 as i32)) as u32)))) || ((((*(swrm)).master_id) == ((((5 as i32)) as u32))))) {
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).sinterval = (((65535 as i32)) as u16);
                                        if (((*(swrm)).master_id) == ((((5 as i32)) as u32))) {
                                            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).offset1 = ((((i).wrapping_mul((((20 as i32)) as u32)))) as u8);
                                        } else {
                                            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).offset1 = (0 as u8);
                                        }
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).offset2 = (0 as u8);
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).hstart = (((255 as i32)) as u8);
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).hstop = (((255 as i32)) as u8);
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).blk_pack_mode = (((255 as i32)) as u8);
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).blk_grp_count = (((255 as i32)) as u8);
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).word_length = (((255 as i32)) as u8);
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).lane_ctrl = (0 as u8);
                                        if (((((*(swrm)).master_id) == ((((5 as i32)) as u32)))) && (((i) > ((((3 as i32)) as u32))))) {
                                            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).dir = (((1 as i32)) as u8);
                                        } else {
                                            ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).dir = (0 as u8);
                                        }
                                        ((*((((&raw mut (*(swrm)).mport_cfg)) as *mut swrm_mports)).wrapping_offset((i) as isize))).stream_type = (((if (((*(swrm)).master_id) == ((((3 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u8);
                                    }
                                }
                            }
                            if (of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,disable-div2-clk-switch\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).disable_div2_clk_switch)) as *mut u32))) != 0 {
                                (*(swrm)).disable_div2_clk_switch = (0 as u32);
                            }
                            lpass_core_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_core_hw_vote\0".as_ptr()) as *const u8));
                            if __kforge_is_err(((lpass_core_hw_vote) as *const core::ffi::c_void)) {
                                ret = ((__kforge_ptr_err(((lpass_core_hw_vote) as *const core::ffi::c_void))) as i32);
                                {  };
                                lpass_core_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                ret = (0 as i32);
                            }
                            (*(swrm)).lpass_core_hw_vote = lpass_core_hw_vote;
                            lpass_core_audio = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_audio_hw_vote\0".as_ptr()) as *const u8));
                            if __kforge_is_err(((lpass_core_audio) as *const core::ffi::c_void)) {
                                ret = ((__kforge_ptr_err(((lpass_core_audio) as *const core::ffi::c_void))) as i32);
                                {  };
                                lpass_core_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                ret = (0 as i32);
                            }
                            (*(swrm)).lpass_core_audio = lpass_core_audio;
                            if ((*(swrm)).reg_irq).is_some() {
                                ret = (((*(swrm)).reg_irq).unwrap_unchecked())((*(swrm)).handle, Some(swr_mstr_interrupt), ((swrm) as *mut core::ffi::c_void), (1 as i32));
                                if (ret) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: IRQ register failed ret %d\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), ret);
 };
                                    break '__lbl_err_irq_fail;
                                }
                            } else {
                                (*(swrm)).irq = platform_get_irq_byname(pdev, ((b"swr_master_irq\0".as_ptr()) as *const u8));
                                if (((*(swrm)).irq) < ((0 as i32))) {
                                    { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s() error getting irq hdle: %d\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), (*(swrm)).irq);
 };
                                    break '__lbl_err_irq_fail;
                                }
                                ret = request_threaded_irq((((*(swrm)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(swr_mstr_interrupt), (((8193 as i32)) as u64), ((b"swr_master_irq\0".as_ptr()) as *const u8), ((swrm) as *mut core::ffi::c_void));
                                if (ret) != 0 {
                                    { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), ret);
 };
                                    break '__lbl_err_irq_fail;
                                }
                            }
                            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-mstr-irq-wakeup-capable\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).swr_irq_wakeup_capable)) as *mut u32));
                            if (ret) != 0 {
                                {  };
                            }
                            if ((*(swrm)).swr_irq_wakeup_capable) != 0 {
                                irq_set_irq_wake((((*(swrm)).irq) as u32), (((1 as i32)) as u32));
                                ret = device_init_wakeup((*(swrm)).dev, ((1 as i32)) != 0);
                                if (ret) != 0 {
                                    { {
}
_dev_info((((*(swrm)).dev) as *const device), ((b"%s: Device wakeup init failed: %d\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), ret);
 };
                                }
                            }
                            ret = swr_register_master((((&raw mut (*(swrm)).master)) as *mut swr_master));
                            if (ret) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error adding swr master\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                break '__lbl_err_mstr_fail;
                            }
                            swr_master_add_boarddevices((((&raw mut (*(swrm)).master)) as *mut swr_master));
                            if (((!(((*(swrm)).is_always_on) != 0))) && ((swrm_request_hw_vote(swrm, (1 as i32), ((1 as i32)) != 0)) != 0)) {
                                {  };
                            }
                            mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                            swrm_clk_request(swrm, ((1 as i32)) != 0);
                            (*(swrm)).rd_fifo_depth = ((((swr_master_read(swrm, (((256 as i32)) as u32))) & ((((1015808 as i32)) as u32)))) >> (((15 as i32)) as u32));
                            (*(swrm)).wr_fifo_depth = ((((swr_master_read(swrm, (((256 as i32)) as u32))) & ((((31744 as i32)) as u32)))) >> (((10 as i32)) as u32));
                            swrm_hw_ver = swr_master_read(swrm, (0 as u32));
                            if (((((*(swrm)).version) as u32)) != (swrm_hw_ver)) {
                                { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: version specified in dtsi: 0x%x not match with HW read version 0x%x\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), (*(swrm)).version, swrm_hw_ver);
 };
                            }
                            (*(swrm)).num_auto_enum = ((((swr_master_read(swrm, (((256 as i32)) as u32))) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32));
                            ret = of_property_read_u32((((*((*(swrm)).dev)).of_node) as *const device_node), ((b"qcom,swr-num-dev\0".as_ptr()) as *const u8), (((&raw mut (*(swrm)).num_dev)) as *mut u32));
                            if (ret) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Looking up %s property failed\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), ((b"qcom,swr-num-dev\0".as_ptr()) as *mut u8));
 };
                                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                                break '__lbl_err_parse_num_dev;
                            } else {
                                if (((*(swrm)).num_dev) > ((*(swrm)).num_auto_enum)) {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: num_dev %d > max limit %d\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), (*(swrm)).num_dev, (*(swrm)).num_auto_enum);
 };
                                    ret = ((22 as i32)).wrapping_neg();
                                    mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                                    break '__lbl_err_parse_num_dev;
                                } else {
                                    {  };
                                }
                            }
                            ret = swrm_master_init(swrm);
                            if ((ret) < ((0 as i32))) {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Error in master Initialization , err %d\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8), ret);
 };
                                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                                ret = ((517 as i32)).wrapping_neg();
                                break '__lbl_err_mstr_init_fail;
                            }
                            mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                            {
                                {
                                    __init_work((((&raw mut (*(swrm)).wakeup_work)) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (*(swrm)).wakeup_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(swrm)).wakeup_work)) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (*(swrm)).wakeup_work)) as *mut work_struct))).func = Some(swrm_wakeup_work);
                                }
                            }
                            if !(((*(pdev)).dev).of_node).is_null() {
                                of_register_swr_devices((((&raw mut (*(swrm)).master)) as *mut swr_master));
                            }
                            (*(swrm)).debugfs_swrm_dent = debugfs_create_dir(dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
                            if (!(__kforge_is_err((((*(swrm)).debugfs_swrm_dent) as *const core::ffi::c_void)))) {
                                (*(swrm)).debugfs_peek = debugfs_create_file_full(((b"swrm_peek\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(swrm)).debugfs_swrm_dent, ((swrm) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (swrm_debug_read_ops))) as *const file_operations));
                                (*(swrm)).debugfs_poke = debugfs_create_file_full(((b"swrm_poke\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(swrm)).debugfs_swrm_dent, ((swrm) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (swrm_debug_write_ops))) as *const file_operations));
                                (*(swrm)).debugfs_reg_dump = debugfs_create_file_full(((b"swrm_reg_dump\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(swrm)).debugfs_swrm_dent, ((swrm) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (swrm_debug_dump_ops))) as *const file_operations));
                            }
                            (*(swrm)).swr_mstr_ctrl_proc_entry = proc_mkdir(dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
                            if !((*(swrm)).swr_mstr_ctrl_proc_entry).is_null() {
                                swr_mstr_ctrl_regdump_file = proc_create_data(((b"swr_mstr_ctrl_regdump\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(swrm)).swr_mstr_ctrl_proc_entry, (((&raw const (swr_mstr_ctrl_proc_ops))) as *const proc_ops), ((swrm) as *mut core::ffi::c_void));
                                if (!(!(swr_mstr_ctrl_regdump_file).is_null())) {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error creating proc read interface\n\0".as_ptr()) as *const u8), ((b"swrm_probe\0".as_ptr()) as *const u8));
 };
                                    proc_remove((*(swrm)).swr_mstr_ctrl_proc_entry);
                                    (*(swrm)).swr_mstr_ctrl_proc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
                                }
                            }
                            pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), auto_suspend_timer);
                            pm_runtime_use_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
                            pm_runtime_set_active((((&raw mut (*(pdev)).dev)) as *mut device));
                            pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
                            pm_runtime_mark_last_busy((((&raw mut (*(pdev)).dev)) as *mut device));
                            {
                                {
                                    __init_work((((&raw mut (*(swrm)).dc_presence_work)) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (*(swrm)).dc_presence_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(swrm)).dc_presence_work)) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (*(swrm)).dc_presence_work)) as *mut work_struct))).func = Some(swrm_notify_work_fn);
                                }
                            }
                            ((*(swrm)).event_notifier).notifier_call = Some(swrm_event_notify);
                            return (0 as i32);
                        } // label: err_parse_num_dev
                    } // label: err_mstr_init_fail
                    swr_unregister_master((((&raw mut (*(swrm)).master)) as *mut swr_master));
                    device_init_wakeup((*(swrm)).dev, ((0 as i32)) != 0);
                } // label: err_mstr_fail
                if ((*(swrm)).reg_irq).is_some() {
                    (((*(swrm)).reg_irq).unwrap_unchecked())((*(swrm)).handle, Some(swr_mstr_interrupt), ((swrm) as *mut core::ffi::c_void), (0 as i32));
                } else {
                    if ((*(swrm)).irq) != 0 {
                        if ((irq_get_irq_data((((*(swrm)).irq) as u32))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data))) {
                            irqd_set_trigger_type(irq_get_irq_data((((*(swrm)).irq) as u32)), (0 as u32));
                        }
                        if ((*(swrm)).swr_irq_wakeup_capable) != 0 {
                            irq_set_irq_wake((((*(swrm)).irq) as u32), (0 as u32));
                        }
                        free_irq((((*(swrm)).irq) as u32), ((swrm) as *mut core::ffi::c_void));
                    }
                }
            } // label: err_irq_fail
            mutex_destroy((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(swrm)).mlock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(swrm)).reslock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(swrm)).force_down_lock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(swrm)).iolock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(swrm)).clklock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
            cpu_latency_qos_remove_request((((&raw mut (*(swrm)).pm_qos_req)) as *mut pm_qos_request));
        } // label: err_pdata_fail
    } // label: err_memory_fail
    return ret;
    0 as i32
}

// source line 3628
unsafe extern "C" fn swrm_remove(mut pdev: *mut platform_device) {
    let mut swrm: *mut swr_mstr_ctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
    if !((*(swrm)).swr_mstr_ctrl_proc_entry).is_null() {
        proc_remove((*(swrm)).swr_mstr_ctrl_proc_entry);
    }
    if ((*(swrm)).reg_irq).is_some() {
        (((*(swrm)).reg_irq).unwrap_unchecked())((*(swrm)).handle, Some(swr_mstr_interrupt), ((swrm) as *mut core::ffi::c_void), (0 as i32));
    } else {
        if ((*(swrm)).irq) != 0 {
            if ((irq_get_irq_data((((*(swrm)).irq) as u32))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data))) {
                irqd_set_trigger_type(irq_get_irq_data((((*(swrm)).irq) as u32)), (0 as u32));
            }
            if ((*(swrm)).swr_irq_wakeup_capable) != 0 {
                irq_set_irq_wake((((*(swrm)).irq) as u32), (0 as u32));
                device_init_wakeup((*(swrm)).dev, ((0 as i32)) != 0);
            }
            free_irq((((*(swrm)).irq) as u32), ((swrm) as *mut core::ffi::c_void));
        } else {
            if (((*(swrm)).wake_irq) > ((0 as i32))) {
                free_irq((((*(swrm)).wake_irq) as u32), ((swrm) as *mut core::ffi::c_void));
            }
        }
    }
    cancel_work_sync((((&raw mut (*(swrm)).wakeup_work)) as *mut work_struct));
    pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    swr_unregister_master((((&raw mut (*(swrm)).master)) as *mut swr_master));
    mutex_destroy((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(swrm)).mlock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(swrm)).reslock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(swrm)).iolock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(swrm)).clklock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(swrm)).force_down_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
    cpu_latency_qos_remove_request((((&raw mut (*(swrm)).pm_qos_req)) as *mut pm_qos_request));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((swrm) as *const core::ffi::c_void));
}

// source line 3668
unsafe extern "C" fn swrm_clk_pause(mut swrm: *mut swr_mstr_ctrl) -> i32 {
    let mut val: u32 = 0 as u32;
    {  };
    swr_master_write(swrm, (((((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (((1965565 as i32)) as u32));
    val = swr_master_read(swrm, (((4168 as i32)) as u32));
    { let __old = val; let __nv = (__old | ((((2 as i32)) as u32))); val = __nv; __nv };
    swr_master_write(swrm, (((4168 as i32)) as u16), val);
    return (0 as i32);
}

// source line 3683
unsafe extern "C" fn swrm_runtime_resume(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut ret: i32 = 0 as i32;
    let mut swrm_clk_req_err: bool = false;
    let mut hw_core_err: bool = false;
    let mut aud_core_err: bool = false;
    let mut mstr: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut temp: u32 = 0 as u32;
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
    '__lbl_exit: {
        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
        swrm = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
        ret = (0 as i32);
        swrm_clk_req_err = ((0 as i32)) != 0;
        hw_core_err = ((0 as i32)) != 0;
        aud_core_err = ((0 as i32)) != 0;
        mstr = (((&raw mut (*(swrm)).master)) as *mut swr_master);
        temp = (0 as u32);
        {  };
        mutex_lock((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
        if (swrm_request_hw_vote(swrm, (0 as i32), ((1 as i32)) != 0)) != 0 {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass core hw enable failed\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8));
 };
                }
            }
            hw_core_err = ((1 as i32)) != 0;
            pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (1 as i32));
            if (*(swrm)).req_clk_switch {
                (*(swrm)).req_clk_switch = ((0 as i32)) != 0;
            }
            mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
            mutex_unlock((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
            return (0 as i32);
        }
        if (swrm_request_hw_vote(swrm, (1 as i32), ((1 as i32)) != 0)) != 0 {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass audio hw enable failed\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8));
 };
                }
            }
            aud_core_err = ((1 as i32)) != 0;
        }
        if (((((*(swrm)).state) == ((3 as i32)))) || ((((((*(swrm)).state) == ((4 as i32)))) && (((((*(swrm)).dev_up) as i32)) != 0)))) {
            if ((*(swrm)).clk_stop_mode0_supp) != 0 {
                if (((*(swrm)).wake_irq) > ((0 as i32))) {
                    if core::hint::unlikely((!(!(irq_get_irq_data((((*(swrm)).wake_irq) as u32))).is_null()))) {
                        { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: irq data is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8)) };
}
 };
                        mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                        mutex_unlock((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
                        return (0 as i32);
                    }
                    mutex_lock((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
                    if (!(irqd_irq_disabled(irq_get_irq_data((((*(swrm)).wake_irq) as u32))))) {
                        disable_irq_nosync((((*(swrm)).wake_irq) as u32));
                    }
                    mutex_unlock((((&raw mut (*(swrm)).irq_lock)) as *mut mutex));
                }
                if ((*(swrm)).ipc_wakeup) != 0 {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s:notifications disabled\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8));
 };
                    }
                }
            }
            if (swrm_clk_request(swrm, ((1 as i32)) != 0)) != 0 {
                swrm_clk_req_err = ((1 as i32)) != 0;
                break '__lbl_exit;
            }
            if (((!(((*(swrm)).clk_stop_mode0_supp) != 0))) || ((((*(swrm)).state) == ((4 as i32))))) {
                {
                    swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        ret = swr_device_up(swr_dev);
                        if ((ret) == (((19 as i32)).wrapping_neg())) {
                            {  };
                            ret = (0 as i32);
                        } else {
                            if (ret) != 0 {
                                {
                                    if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to wakeup swr dev %d\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_resume\0".as_ptr()) as *const u8), (((*(swr_dev)).dev_num) as i32));
 };
                                    }
                                }
                                swrm_clk_request(swrm, ((0 as i32)) != 0);
                                break '__lbl_exit;
                            }
                        }
                    }
                }
                if swrm_first_after_clk_enabled(swrm) {
                    swr_master_write(swrm, (((8 as i32)) as u16), (((1 as i32)) as u32));
                    swr_master_write(swrm, (((8 as i32)) as u16), (((1 as i32)) as u32));
                    swr_master_write(swrm, (((4164 as i32)) as u16), (((1 as i32)) as u32));
                    swrm_master_init(swrm);
                    usleep_range((((100 as i32)) as u64), (((105 as i32)) as u64));
                    if (!(swrm_check_link_status(swrm, ((1 as i32)) != 0))) {
                        {  };
                    }
                    swrm_cmd_fifo_wr_cmd(swrm, (((4 as i32)) as u8), (((15 as i32)) as u8), get_cmd_id(swrm), (((65 as i32)) as u16));
                }
                if (((*(swrm)).state) == ((4 as i32))) {
                    mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                    enable_bank_switch(swrm, (0 as u8), (((1 as i32)) as u8), (0 as u8));
                    mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                }
            } else {
                if !((*(swrm)).swrm_hctl_reg).is_null() {
                    temp = ioread32((((*(swrm)).swrm_hctl_reg) as *const core::ffi::c_void));
                    { let __old = temp; let __nv = (__old & ((4294967293 as u32))); temp = __nv; __nv };
                    iowrite32(temp, (((*(swrm)).swrm_hctl_reg) as *mut core::ffi::c_void));
                }
                swr_master_write(swrm, (((((((16480 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (((1 as i32)) as u32));
                swr_master_write(swrm, (((((((16392 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (((8 as i32)) as u32));
                { let __lp = ((&raw mut (*(swrm)).intr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                swr_master_write(swrm, (((((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (*(swrm)).intr_mask);
                usleep_range((((100 as i32)) as u64), (((105 as i32)) as u64));
                if (!(swrm_check_link_status(swrm, ((1 as i32)) != 0))) {
                    {  };
                }
            }
            (*(swrm)).state = (2 as i32);
        }
    } // label: exit
    if ((((*(swrm)).is_always_on) != 0) && ((!(aud_core_err)))) {
        swrm_request_hw_vote(swrm, (1 as i32), ((0 as i32)) != 0);
    }
    if (!(hw_core_err)) {
        swrm_request_hw_vote(swrm, (0 as i32), ((0 as i32)) != 0);
    }
    if (((((((swrm_clk_req_err) as i32)) != 0) || ((((aud_core_err) as i32)) != 0))) || ((((hw_core_err) as i32)) != 0)) {
        pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (1 as i32));
    } else {
        pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), auto_suspend_timer);
    }
    if (*(swrm)).req_clk_switch {
        (*(swrm)).req_clk_switch = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3834
unsafe extern "C" fn swrm_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut ret: i32 = 0 as i32;
    let mut hw_core_err: bool = false;
    let mut aud_core_err: bool = false;
    let mut mstr: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut current_state: i32 = 0 as i32;
    let mut irq_data: *mut irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data);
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
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                swrm = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
                ret = (0 as i32);
                hw_core_err = ((0 as i32)) != 0;
                aud_core_err = ((0 as i32)) != 0;
                mstr = (((&raw mut (*(swrm)).master)) as *mut swr_master);
                current_state = (0 as i32);
                irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data);
                {  };
                if (((*(swrm)).state) == ((5 as i32))) {
                    (*(swrm)).state = (4 as i32);
                    return (0 as i32);
                }
                mutex_lock((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
                mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                mutex_lock((((&raw mut (*(swrm)).force_down_lock)) as *mut mutex));
                current_state = (*(swrm)).state;
                mutex_unlock((((&raw mut (*(swrm)).force_down_lock)) as *mut mutex));
                if (swrm_request_hw_vote(swrm, (0 as i32), ((1 as i32)) != 0)) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass core hw enable failed\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    hw_core_err = ((1 as i32)) != 0;
                }
                if ((((*(swrm)).is_always_on) != 0) && ((swrm_request_hw_vote(swrm, (1 as i32), ((1 as i32)) != 0)) != 0)) {
                    aud_core_err = ((1 as i32)) != 0;
                }
                if (!(((((current_state) == ((2 as i32)))) || (((current_state) == ((4 as i32))))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((current_state) != ((4 as i32)))) && ((((swrm_is_port_en((((&raw mut (*(swrm)).master)) as *mut swr_master))) as i32)) != 0)) {
                    {  };
                    ret = ((16 as i32)).wrapping_neg();
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((!(((*(swrm)).clk_stop_mode0_supp) != 0))) || ((((*(swrm)).state) == ((4 as i32))))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: clk stop mode not supported or SSR entry\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    if (((*(swrm)).state) == ((4 as i32))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                    if (((*(swrm)).master_id) != ((((5 as i32)) as u32))) {
                        enable_bank_switch(swrm, (0 as u8), (((1 as i32)) as u8), (0 as u8));
                    }
                    mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                    swrm_clk_pause(swrm);
                    swr_master_write(swrm, (((4 as i32)) as u16), (0 as u32));
                    {
                        swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                            ret = swr_device_down(swr_dev);
                            if ((ret) == (((19 as i32)).wrapping_neg())) {
                                {  };
                                ret = (0 as i32);
                            } else {
                                if (ret) != 0 {
                                    {
                                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8))) != 0 {
                                            { {
}
_dev_err(((dev) as *const device), ((b"%s: failed to shutdown swr dev %d\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8), (((*(swr_dev)).dev_num) as i32));
 };
                                        }
                                    }
                                    __kforge_lbl = 3; continue '__kforge_sm;
                                }
                            }
                        }
                    }
                } else {
                    { let __lp = ((&raw mut (*(swrm)).intr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((((8 as i32)) as u32))))); *__lp = __nv; __nv };
                    swr_master_write(swrm, (((((((16388 as i32)) as u32)).wrapping_add((((((4096 as i32)) as u32)).wrapping_mul((*(swrm)).ee_val))))) as u16), (*(swrm)).intr_mask);
                    mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                    swrm_cmd_fifo_wr_cmd(swrm, (((2 as i32)) as u8), (((15 as i32)) as u8), (((15 as i32)) as u8), (((68 as i32)) as u16));
                    mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                    usleep_range((((100 as i32)) as u64), (((105 as i32)) as u64));
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: chk_lnk_status
            1 => {
                if (!(swrm_check_link_status(swrm, ((0 as i32)) != 0))) {
                    {  };
                }
                ret = swrm_clk_request(swrm, ((0 as i32)) != 0);
                if (ret) != 0 {
                    {
                        if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: swrmn clk failed\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    ret = (0 as i32);
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((*(swrm)).clk_stop_mode0_supp) != 0 {
                    if (((*(swrm)).wake_irq) > ((0 as i32))) {
                        irq_data = irq_get_irq_data((((*(swrm)).wake_irq) as u32));
                        if ((!(irq_data).is_null()) && ((((irqd_irq_disabled(irq_data)) as i32)) != 0)) {
                            enable_irq((((*(swrm)).wake_irq) as u32));
                        }
                    } else {
                        if ((*(swrm)).ipc_wakeup) != 0 {
                            {
                                if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8))) != 0 {
                                    { {
}
_dev_err(((dev) as *const device), ((b"%s:notifications disabled\n\0".as_ptr()) as *const u8), ((b"swrm_runtime_suspend\0".as_ptr()) as *const u8));
 };
                                }
                            }
                            (*(swrm)).ipc_wakeup_triggered = ((0 as i32)) != 0;
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                if ((current_state) != ((4 as i32))) {
                    (*(swrm)).state = (3 as i32);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: exit
            3 => {
                if (((!(((*(swrm)).is_always_on) != 0))) && ((((*(swrm)).state) != ((2 as i32))))) {
                    if (swrm_request_hw_vote(swrm, (1 as i32), ((0 as i32)) != 0)) != 0 {
                        {  };
                    }
                } else {
                    if ((((*(swrm)).is_always_on) != 0) && ((!(aud_core_err)))) {
                        swrm_request_hw_vote(swrm, (1 as i32), ((0 as i32)) != 0);
                    }
                }
                if (!(hw_core_err)) {
                    swrm_request_hw_vote(swrm, (0 as i32), ((0 as i32)) != 0);
                }
                mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                mutex_unlock((((&raw mut (*(swrm)).runtime_lock)) as *mut mutex));
                {  };
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3960
unsafe extern "C" fn swrm_device_suspend(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut swrm: *mut swr_mstr_ctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
    let mut ret: i32 = (0 as i32);
    {  };
    if (((!(pm_runtime_enabled(dev)))) || ((!(pm_runtime_suspended(dev))))) {
        ret = swrm_runtime_suspend(dev);
        if (!((ret) != 0)) {
            pm_runtime_disable(dev);
            pm_runtime_set_suspended(dev);
            pm_runtime_enable(dev);
        }
    }
    return (0 as i32);
}

// source line 3979
unsafe extern "C" fn swrm_device_down(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut swrm: *mut swr_mstr_ctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
    {  };
    mutex_lock((((&raw mut (*(swrm)).force_down_lock)) as *mut mutex));
    (*(swrm)).state = (4 as i32);
    mutex_unlock((((&raw mut (*(swrm)).force_down_lock)) as *mut mutex));
    swrm_device_suspend(dev);
    return (0 as i32);
}

// source line 3994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swrm_register_wake_irq(mut swrm: *mut swr_mstr_ctrl) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut irq: i32 = 0 as i32;
    let mut dir_apps_irq: i32 = 0 as i32;
    if (!(((*(swrm)).ipc_wakeup) != 0)) {
        irq = of_get_named_gpio((((*((*(swrm)).dev)).of_node) as *const device_node), ((b"qcom,swr-wakeup-irq\0".as_ptr()) as *const u8), (0 as i32));
        if gpio_is_valid(irq) {
            (*(swrm)).wake_irq = gpio_to_irq(((irq) as u32));
            if (((*(swrm)).wake_irq) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_register_wake_irq\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"Unable to configure irq\n\0".as_ptr()) as *const u8));
 };
                    }
                }
                return (*(swrm)).wake_irq;
            }
        } else {
            dir_apps_irq = platform_get_irq_byname((*(swrm)).pdev, ((b"swr_wake_irq\0".as_ptr()) as *const u8));
            if ((dir_apps_irq) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_register_wake_irq\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"TLMM connect gpio not found\n\0".as_ptr()) as *const u8));
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            (*(swrm)).wake_irq = dir_apps_irq;
        }
        ret = request_threaded_irq((((*(swrm)).wake_irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(swrm_wakeup_interrupt), (((8196 as i32)) as u64), ((b"swr_wake_irq\0".as_ptr()) as *const u8), ((swrm) as *mut core::ffi::c_void));
        if (ret) != 0 {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_register_wake_irq\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: Failed to request irq %d\n\0".as_ptr()) as *const u8), ((b"swrm_register_wake_irq\0".as_ptr()) as *const u8), ret);
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        irq_set_irq_wake((((*(swrm)).wake_irq) as u32), (((1 as i32)) as u32));
    }
    return ret;
}

// source line 4033
unsafe extern "C" fn swrm_alloc_port_mem(mut dev: *mut device, mut swrm: *mut swr_mstr_ctrl, mut uc: u32, mut size: u32) -> i32 {
    if (!(!((*(swrm)).port_param).is_null())) {
        (*(swrm)).port_param = ((devm_kzalloc(dev, (32 as u64), (3264 as u32))) as *mut *mut port_params);
        if (!(!((*(swrm)).port_param).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    }
    if (!(!((*((*(swrm)).port_param).wrapping_offset((uc) as isize))).is_null())) {
        (*((*(swrm)).port_param).wrapping_offset((uc) as isize)) = ((devm_kcalloc(dev, ((size) as u64), (12u64), (3264 as u32))) as *mut port_params);
        if (!(!((*((*(swrm)).port_param).wrapping_offset((uc) as isize))).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    } else {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_alloc_port_mem\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: called more than once\n\0".as_ptr()) as *const u8), ((b"swrm_alloc_port_mem\0".as_ptr()) as *const u8));
 };
            }
        }
    }
    return (0 as i32);
}

// source line 4057
unsafe extern "C" fn swrm_copy_port_config(mut swrm: *mut swr_mstr_ctrl, mut port_cfg: *mut swrm_port_config, mut size: u32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut params: *mut port_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut port_params);
    let mut uc: i32 = (((*(port_cfg)).uc) as i32);
    let mut ret: i32 = (0 as i32);
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < (size))) { break '__kf_loop_1; }
            params = (((((((*(port_cfg)).params) as *mut port_params)).wrapping_offset((idx) as isize))) as *mut port_params);
            if (!(!(params).is_null())) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_copy_port_config\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"swrm_copy_port_config\0".as_ptr()) as *const u8));
 };
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            memcpy((((((((*((*(swrm)).port_param).wrapping_offset((uc) as isize))).wrapping_offset((idx) as isize))) as *mut port_params)) as *mut core::ffi::c_void), ((params) as *const core::ffi::c_void), (12u64));
        }
    }
    return ret;
}

// source line 4087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swrm_wcd_notify(mut pdev: *mut platform_device, mut id: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut ret: i32 = 0 as i32;
    let mut mstr: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut port_cfg: *mut swrm_port_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swrm_port_config);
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
    static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__8: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__9: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__10: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__11: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__12: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                if (!(!(pdev).is_null())) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: pdev is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8)) };
}
 };
                    return ((22 as i32)).wrapping_neg();
                }
                swrm = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
                if (!(!(swrm).is_null())) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swrm is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                mstr = (((&raw mut (*(swrm)).master)) as *mut swr_master);
                match ((id) as i128) {
                    10 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    5 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    6 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    7 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                    2 => '__kf_sw_1: {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    },
                    4 => '__kf_sw_1: {
                        __kforge_lbl = 7; continue '__kforge_sm;
                    },
                    8 => '__kf_sw_1: {
                        __kforge_lbl = 8; continue '__kforge_sm;
                    },
                    11 => '__kf_sw_1: {
                        __kforge_lbl = 9; continue '__kforge_sm;
                    },
                    12 => '__kf_sw_1: {
                        __kforge_lbl = 10; continue '__kforge_sm;
                    },
                    9 => '__kf_sw_1: {
                        __kforge_lbl = 11; continue '__kforge_sm;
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
                if (!(!(data).is_null())) {
                    {
                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: data is NULL for id:%d\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8), id);
 };
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 16; continue '__kforge_sm;
                }
                mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                if (((*(swrm)).clk_src) != ((*(((data) as *mut i32))))) {
                    if (((*(swrm)).state) == ((2 as i32))) {
                        (*(swrm)).req_clk_switch = ((1 as i32)) != 0;
                        swrm_device_suspend((((&raw mut (*(pdev)).dev)) as *mut device));
                        if (((*(swrm)).state) == ((2 as i32))) {
                            (*(swrm)).req_clk_switch = ((0 as i32)) != 0;
                        }
                    }
                    (*(swrm)).clk_src = (*(((data) as *mut i32)));
                }
                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                if (!(!(data).is_null())) {
                    {
                        if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: data is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                } else {
                    mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                    if (((*(swrm)).mclk_freq) != ((*(((data) as *mut i32))))) {
                        {  };
                        if (((*(swrm)).state) == ((3 as i32))) {
                            {  };
                        } else {
                            (*(swrm)).mclk_freq = (*(((data) as *mut i32)));
                            (*(swrm)).bus_clk = (*(swrm)).mclk_freq;
                            swrm_switch_frame_shape(swrm, (*(swrm)).bus_clk);
                            swrm_device_suspend((((&raw mut (*(pdev)).dev)) as *mut device));
                        }
                        usleep_range((((10000 as i32)) as u64), (((10500 as i32)) as u64));
                    }
                    (*(swrm)).mclk_freq = (*(((data) as *mut i32)));
                    (*(swrm)).bus_clk = (*(swrm)).mclk_freq;
                    mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            3 => {
                mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                (*(swrm)).dev_up = ((0 as i32)) != 0;
                mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                if (((*(swrm)).state) == ((3 as i32))) {
                    {  };
                } else {
                    swrm_device_down((((&raw mut (*(pdev)).dev)) as *mut device));
                }
                mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                if ((*(swrm)).hw_core_clk_en) != 0 {
                    digital_cdc_rsc_mgr_hw_vote_disable((*(swrm)).lpass_core_hw_vote, (*(swrm)).dev);
                }
                (*(swrm)).hw_core_clk_en = (0 as i32);
                if ((*(swrm)).aud_core_clk_en) != 0 {
                    digital_cdc_rsc_mgr_hw_vote_disable((*(swrm)).lpass_core_audio, (*(swrm)).dev);
                }
                (*(swrm)).aud_core_clk_en = (0 as i32);
                mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                (*(swrm)).state = (4 as i32);
                mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            4 => {
                reinit_completion((((&raw mut (*(swrm)).clk_off_complete)) as *mut completion));
                if ((((*(swrm)).clk_ref_count) != 0) && ((!((wait_for_completion_timeout((((&raw mut (*(swrm)).clk_off_complete)) as *mut completion), msecs_to_jiffies((((500 as i32)) as u32)))) != 0)))) {
                    if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: clock voting not zero\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                    }
                }
                if (((((*(swrm)).state) == ((2 as i32)))) || ((pm_runtime_autosuspend_expiration((*(swrm)).dev)) != 0)) {
                    (*(swrm)).state = (5 as i32);
                    {  };
                    pm_runtime_set_autosuspend_delay((*(swrm)).dev, (1 as i32));
                    usleep_range((((50000 as i32)) as u64), (((50100 as i32)) as u64));
                    (*(swrm)).state = (4 as i32);
                }
                mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                (*(swrm)).dev_up = ((1 as i32)) != 0;
                mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_4
            5 => {
                {  };
                mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                if (((*(swrm)).state) == ((3 as i32))) {
                    {  };
                } else {
                    swrm_device_down((((&raw mut (*(pdev)).dev)) as *mut device));
                }
                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_5
            6 => {
                {  };
                mutex_lock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                if (!((*(swrm)).dev_up)) {
                    {  };
                    mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                    return ((16 as i32)).wrapping_neg();
                }
                mutex_unlock((((&raw mut (*(swrm)).devlock)) as *mut mutex));
                mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                pm_runtime_mark_last_busy((((&raw mut (*(pdev)).dev)) as *mut device));
                pm_runtime_get_sync((((&raw mut (*(pdev)).dev)) as *mut device));
                mutex_lock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                {
                    swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        ret = swr_reset_device(swr_dev);
                        if ((ret) == (((19 as i32)).wrapping_neg())) {
                            {  };
                            ret = (0 as i32);
                        } else {
                            if (ret) != 0 {
                                {
                                    if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: failed to reset swr device %d\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8), (((*(swr_dev)).dev_num) as i32));
 };
                                    }
                                }
                                swrm_clk_request(swrm, ((0 as i32)) != 0);
                            }
                        }
                    }
                }
                pm_runtime_mark_last_busy((((&raw mut (*(pdev)).dev)) as *mut device));
                pm_runtime_put_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
                mutex_unlock((((&raw mut (*(swrm)).reslock)) as *mut mutex));
                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_6
            7 => {
                if (!(!(data).is_null())) {
                    {
                        if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: data is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                } else {
                    mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                    (*(swrm)).num_rx_chs = (*(((data) as *mut i32)));
                    if (((((*(swrm)).num_rx_chs) > ((1 as i32)))) && ((!(((*(swrm)).num_cfg_devs) != 0)))) {
                        {
                            swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                                ret = swr_set_device_group(swr_dev, (((15 as i32)) as u8));
                                if (ret) != 0 {
                                    if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: set num ch failed\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                                    }
                                }
                            }
                        }
                    } else {
                        {
                            swr_dev = { {
}
((((((((*((((&raw mut (*(mstr)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstr)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                                ret = swr_set_device_group(swr_dev, (0 as u8));
                                if (ret) != 0 {
                                    if (___ratelimit((((&raw mut (_rs__8))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: set num ch failed\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                                    }
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_7
            8 => {
                if (!(!(data).is_null())) {
                    {
                        if (___ratelimit((((&raw mut (_rs__9))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: reg wake irq data is NULL\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                } else {
                    mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                    (*(swrm)).ipc_wakeup = (*(((data) as *mut u32)));
                    ret = swrm_register_wake_irq(swrm);
                    if (ret) != 0 {
                        if (___ratelimit((((&raw mut (_rs__10))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: register wake_irq failed\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_8
            9 => {
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 10;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_9
            10 => {
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 11;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_10
            11 => {
                if (!((!(!(data).is_null())))) {
                    __kforge_lbl = 12; continue '__kforge_sm;
                }
                {
                    {
                        if (___ratelimit((((&raw mut (_rs__11))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: data is NULL for id=%d\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8), id);
 };
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                }
                __kforge_lbl = 14; continue '__kforge_sm;
                __kforge_lbl = 12;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_1
            12 => {
                mutex_lock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                port_cfg = ((data) as *mut swrm_port_config);
                if (!(((*(port_cfg)).size) != 0)) {
                    ret = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 13; continue '__kforge_sm;
                }
                ret = swrm_alloc_port_mem((((&raw mut (*(pdev)).dev)) as *mut device), swrm, (*(port_cfg)).uc, (*(port_cfg)).size);
                if (!((ret) != 0)) {
                    swrm_copy_port_config(swrm, port_cfg, (*(port_cfg)).size);
                }
                __kforge_lbl = 13;
                continue '__kforge_sm;
            }
            // label: done
            13 => {
                mutex_unlock((((&raw mut (*(swrm)).mlock)) as *mut mutex));
                __kforge_lbl = 14;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            14 => {
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 15;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_11
            15 => {
                {
                    if (___ratelimit((((&raw mut (_rs__12))) as *mut ratelimit_state), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: swr master unknown id %d\n\0".as_ptr()) as *const u8), ((b"swrm_wcd_notify\0".as_ptr()) as *const u8), id);
 };
                    }
                }
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 16;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            16 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4348
unsafe extern "C" fn swrm_pm_cmpxchg(mut swrm: *mut swr_mstr_ctrl, mut o: u32, mut n: u32) -> u32 {
    let mut old: u32 = 0 as u32;
    if (!(!(swrm).is_null())) {
        return o;
    }
    mutex_lock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
    old = (*(swrm)).pm_state;
    if ((old) == (o)) {
        (*(swrm)).pm_state = n;
    }
    mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
    return old;
}

// source line 4367
unsafe extern "C" fn swrm_lock_sleep(mut swrm: *mut swr_mstr_ctrl) -> bool {
    let mut os: u32 = 0 as u32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                mutex_lock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                if (({ let __lp = ((&raw mut (*(swrm)).wlock_holders)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) == ((0 as i32))) {
                    {  };
                    cpu_latency_qos_update_request((((&raw mut (*(swrm)).pm_qos_req)) as *mut pm_qos_request), (10 as i32));
                    pm_stay_awake((*(swrm)).dev);
                }
                mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                if (!(({ let mut __ret: i64 = ((msecs_to_jiffies((((700 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((({ let __v: u32 = swrm_pm_cmpxchg(swrm, (0 as u32), (((1 as i32)) as u32)); os = __v; __v }) == ((0 as u32)))) || (((os) == ((((1 as i32)) as u32)))));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((700 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (((({ let __v: u32 = swrm_pm_cmpxchg(swrm, (0 as u32), (((1 as i32)) as u32)); os = __v; __v }) == ((0 as u32)))) || (((os) == ((((1 as i32)) as u32)))));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((({ let __v: u32 = swrm_pm_cmpxchg(swrm, (0 as u32), (((1 as i32)) as u32)); os = __v; __v }) == ((0 as u32)))) || (((os) == ((((1 as i32)) as u32)))));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) != 0)) {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swrm_lock_sleep\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swrm)).dev) as *const device), ((b"%s: system didn't resume within %dms, s %d, w %d\n\0".as_ptr()) as *const u8), ((b"swrm_lock_sleep\0".as_ptr()) as *const u8), (700 as i32), (*(swrm)).pm_state, (*(swrm)).wlock_holders);
 };
                        }
                    }
                    swrm_unlock_sleep(swrm);
                    return ((0 as i32)) != 0;
                }
                __wake_up((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                return ((1 as i32)) != 0;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 4405
unsafe extern "C" fn swrm_unlock_sleep(mut swrm: *mut swr_mstr_ctrl) {
    mutex_lock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
    if (({ let __lp = ((&raw mut (*(swrm)).wlock_holders)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
        {  };
        if core::hint::likely((((*(swrm)).pm_state) == ((((1 as i32)) as u32)))) {
            (*(swrm)).pm_state = (0 as u32);
        }
        cpu_latency_qos_update_request((((&raw mut (*(swrm)).pm_qos_req)) as *mut pm_qos_request), ((1 as i32)).wrapping_neg());
        pm_relax((*(swrm)).dev);
    }
    mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
    __wake_up((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 4426
unsafe extern "C" fn swrm_suspend(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut swrm: *mut swr_mstr_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_mstr_ctrl);
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = ((16 as i32)).wrapping_neg();
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                swrm = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
                {  };
                mutex_lock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                if (((*(swrm)).pm_state) == ((0 as u32))) {
                    {  };
                    mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                    swrm_device_suspend((*(swrm)).dev);
                    mutex_lock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                    if (((*(swrm)).pm_state) == ((0 as u32))) {
                        (*(swrm)).pm_state = (((2 as i32)) as u32);
                    } else {
                        if (((*(swrm)).pm_state) == ((((1 as i32)) as u32))) {
                            ret = ((16 as i32)).wrapping_neg();
                            mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                } else {
                    if (((*(swrm)).pm_state) == ((((1 as i32)) as u32))) {
                        {  };
                        mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                        if (!(({ let mut __ret: i64 = ((msecs_to_jiffies((((1 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((swrm_pm_cmpxchg(swrm, (0 as u32), (((2 as i32)) as u32))) == ((0 as u32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((1 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = ((swrm_pm_cmpxchg(swrm, (0 as u32), (((2 as i32)) as u32))) == ((0 as u32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = ((swrm_pm_cmpxchg(swrm, (0 as u32), (((2 as i32)) as u32))) == ((0 as u32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) != 0)) {
                            {  };
                            return ((16 as i32)).wrapping_neg();
                        } else {
                            {  };
                        }
                        mutex_lock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                    } else {
                        if (((*(swrm)).pm_state) == ((((2 as i32)) as u32))) {
                            {  };
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
                if (((!(pm_runtime_enabled(dev)))) || ((!(pm_runtime_suspended(dev))))) {
                    ret = swrm_runtime_suspend(dev);
                    if (!((ret) != 0)) {
                        pm_runtime_disable(dev);
                        pm_runtime_set_suspended(dev);
                        pm_runtime_enable(dev);
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: check_ebusy
            1 => {
                if ((ret) == (((16 as i32)).wrapping_neg())) {
                    ret = (0 as i32);
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4522
unsafe extern "C" fn swrm_resume(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut swrm: *mut swr_mstr_ctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut swr_mstr_ctrl);
    {  };
    if (((!(pm_runtime_enabled(dev)))) || ((!((pm_runtime_suspend(dev)) != 0)))) {
        ret = swrm_runtime_resume(dev);
        if (!((ret) != 0)) {
            pm_runtime_mark_last_busy(dev);
            pm_request_autosuspend(dev);
        }
    }
    mutex_lock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
    if (((*(swrm)).pm_state) == ((((2 as i32)) as u32))) {
        {  };
        (*(swrm)).pm_state = (0 as u32);
    } else {
        {  };
    }
    mutex_unlock((((&raw mut (*(swrm)).pm_lock)) as *mut mutex));
    __wake_up((((&raw mut (*(swrm)).pm_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ret;
}

// source line 4586
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn swrm_init() -> i32 {
    return __platform_driver_register((((&raw mut (swr_mstr_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"swr_ctrl_dlkm\0".as_ptr()) as *const u8));
}

// source line 4592
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn swrm_exit() {
    platform_driver_unregister((((&raw mut (swr_mstr_driver))) as *mut platform_driver));
}

