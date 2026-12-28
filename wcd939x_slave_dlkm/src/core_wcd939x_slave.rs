// ===========================================================================
// LAYER 1: Module Core Logic — wcd939x_slave
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd939x/wcd939x-slave.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static codec_debug_write_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(codec_debug_open);
__init.write = Some(codec_debug_write);
__init } };
    pub static codec_debug_read_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(codec_debug_open);
__init.read = Some(codec_debug_read);
__init.write = Some(codec_debug_peek_write);
__init } };
    pub static codec_debug_dump_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(codec_debug_open);
__init.read = Some(codec_debug_dump);
__init } };
    pub static wcd939x_swr_id: [swr_device_id; 2] = unsafe { { let mut __init: [swr_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 119u8;
__init[0].name[1] = 99u8;
__init[0].name[2] = 100u8;
__init[0].name[3] = 57u8;
__init[0].name[4] = 51u8;
__init[0].name[5] = 57u8;
__init[0].name[6] = 120u8;
__init[0].name[7] = 45u8;
__init[0].name[8] = 115u8;
__init[0].name[9] = 108u8;
__init[0].name[10] = 97u8;
__init[0].name[11] = 118u8;
__init[0].name[12] = 101u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static wcd939x_swr_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 119u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 100u8;
__init[0].compatible[8] = 57u8;
__init[0].compatible[9] = 51u8;
__init[0].compatible[10] = 57u8;
__init[0].compatible[11] = 120u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 115u8;
__init[0].compatible[14] = 108u8;
__init[0].compatible[15] = 97u8;
__init[0].compatible[16] = 118u8;
__init[0].compatible[17] = 101u8;
__init } };
    pub static wcd939x_slave_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(wcd939x_slave_bind);
__init.unbind = Some(wcd939x_slave_unbind);
__init } };
    pub static mut wcd939x_slave_driver: swr_driver = unsafe { { let mut __init: swr_driver = core::mem::zeroed();
__init.driver.name = ((b"wcd939x-slave\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (wcd939x_swr_dt_match))) as *const of_device_id);
__init.probe = Some(wcd939x_swr_probe);
__init.remove = Some(wcd939x_swr_remove);
__init.reset_device = Some(wcd939x_swr_reset);
__init.id_table = (((&raw const (wcd939x_swr_id))) as *const swr_device_id);
__init } };
}
use __globals::codec_debug_write_ops;
use __globals::codec_debug_read_ops;
use __globals::codec_debug_dump_ops;
use __globals::wcd939x_swr_id;
use __globals::wcd939x_swr_dt_match;
use __globals::wcd939x_slave_comp_ops;
use __globals::wcd939x_slave_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, wcd939x_slave_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, wcd939x_slave_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_slave_register_notify: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_slave_register_notify ; .previous");

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_slave_register_notify(mut pdev: *mut swr_device, mut rst_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, mut handle: *mut core::ffi::c_void) -> i32 {
    let mut wcd939x_slave: *mut wcd939x_slave_priv = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wcd939x_slave_priv);
    let mut ret: i32 = (0 as i32);
    {  };
    if !(wcd939x_slave).is_null() {
        {  };
        (*(wcd939x_slave)).slv_handle = handle;
        (*(wcd939x_slave)).rst_notify = rst_notify;
        ret = (1 as i32);
    }
    return ret;
}

// source line 62
unsafe extern "C" fn codec_debug_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 68
unsafe extern "C" fn get_parameters(mut buf: *mut u8, mut param1: *mut u32, mut num_of_par: i32) -> i32 {
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut base: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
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

// source line 92
unsafe extern "C" fn is_swr_slv_reg_readable(mut reg: i32) -> bool {
    let mut ret: i32 = (1 as i32);
    if ((((((((((((((((((((((((((((((((((((((reg) > ((70 as i32)))) && (((reg) < ((74 as i32)))))) || (((((reg) > ((74 as i32)))) && (((reg) < ((80 as i32)))))))) || (((((reg) > ((85 as i32)))) && (((reg) < ((208 as i32)))))))) || (((((reg) > ((208 as i32)))) && (((reg) < ((224 as i32)))))))) || (((((reg) > ((224 as i32)))) && (((reg) < ((240 as i32)))))))) || (((((reg) > ((240 as i32)))) && (((reg) < ((256 as i32)))))))) || (((((reg) > ((261 as i32)))) && (((reg) < ((288 as i32)))))))) || (((((reg) > ((517 as i32)))) && (((reg) < ((544 as i32)))))))) || (((((reg) > ((773 as i32)))) && (((reg) < ((800 as i32)))))))) || (((((reg) > ((1029 as i32)))) && (((reg) < ((1056 as i32)))))))) || (((((reg) > ((296 as i32)))) && (((reg) < ((304 as i32)))))))) || (((((reg) > ((552 as i32)))) && (((reg) < ((560 as i32)))))))) || (((((reg) > ((808 as i32)))) && (((reg) < ((816 as i32)))))))) || (((((reg) > ((1064 as i32)))) && (((reg) < ((1072 as i32)))))))) || (((((reg) > ((312 as i32)))) && (((reg) < ((517 as i32)))))))) || (((((reg) > ((568 as i32)))) && (((reg) < ((773 as i32)))))))) || (((((reg) > ((824 as i32)))) && (((reg) < ((1029 as i32)))))))) || (((((reg) > ((1080 as i32)))) && (((reg) < ((8192 as i32))))))) {
        ret = (0 as i32);
    }
    return (ret) != 0;
}

// source line 119
unsafe extern "C" fn wcd939x_swrslave_reg_show(mut pdev: *mut swr_device, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut reg_val: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut total: i64 = 0 as i64;
    let mut tmp_buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    '__lbl_copy_err: {
        total = (0 as i64);
        if (((!(!(ubuf).is_null()))) || ((!(!(ppos).is_null())))) {
            return (0 as i64);
        }
        {
            i = (({ let __a: i32 = (((*(ppos))) as i32); let __b: i32 = (12 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((64 as i32)));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((8201 as i32)))) { break '__kf_loop_1; }
                if (!(is_swr_slv_reg_readable(i))) {
                    continue '__kf_loop_1;
                }
                swr_read(pdev, (*(pdev)).dev_num, ((i) as u16), (((((&raw mut (reg_val))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
                len = snprintf((((&raw mut (tmp_buf))) as *mut u8), (20u64), ((b"0x%.3x: 0x%.2x\n\0".as_ptr()) as *const u8), i, ((reg_val) & ((255 as i32))));
                if ((((((((total).wrapping_add(((len) as i64)))) as u64)) >= (((count).wrapping_sub((((1 as i32)) as u64)))))) || (((len) < ((0 as i32))))) {
                    break '__kf_loop_1;
                }
                if (copy_to_user((((ubuf).wrapping_offset((total) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_swrslave_reg_show\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: fail to copy reg dump\n\0".as_ptr()) as *const u8), ((b"wcd939x_swrslave_reg_show\0".as_ptr()) as *const u8)) };
}
 };
                    total = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                { let __old = total; let __nv = __old.wrapping_add(((len) as i64)); total = __nv; __nv };
                { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
            }
        }
    } // label: copy_err
    (*(ppos)) = (((98412 as i32)) as i64);
    return total;
    0 as i64
}

// source line 153
unsafe extern "C" fn codec_debug_dump(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return wcd939x_swrslave_reg_show(pdev, ubuf, count, ppos);
}

// source line 171
unsafe extern "C" fn codec_debug_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut wcd939x_slave: *mut wcd939x_slave_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_slave_priv);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wcd939x_slave = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wcd939x_slave_priv);
    if (!(!(wcd939x_slave).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    snprintf((((&raw mut (lbuf))) as *mut u8), (8u64), ((b"0x%x\n\0".as_ptr()) as *const u8), (((*(wcd939x_slave)).read_data) & ((((255 as i32)) as u32))));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (lbuf))) as *mut u8)) as *const core::ffi::c_void), strnlen((((((&raw mut (lbuf))) as *mut u8)) as *const u8), (((7 as i32)) as u64)));
}

// source line 199
unsafe extern "C" fn codec_debug_peek_write(mut file: *mut file, mut ubuf: *const u8, mut cnt: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = (0 as i32);
    let mut param: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut wcd939x_slave: *mut wcd939x_slave_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_slave_priv);
    if (((((((!((cnt) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wcd939x_slave = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wcd939x_slave_priv);
    if (!(!(wcd939x_slave).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((cnt) > ((31 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (lbuf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), cnt)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (lbuf))) as *mut u8)).wrapping_offset((cnt) as isize)) = (0 as u8);
    rc = get_parameters((((&raw mut (lbuf))) as *mut u8), (((&raw mut (param))) as *mut u32), (1 as i32));
    if (!((((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) <= ((((8201 as i32)) as u32)))) && (((rc) == ((0 as i32))))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swr_read(pdev, (*(pdev)).dev_num, (((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16), (((((&raw mut (*(wcd939x_slave)).read_data)) as *mut u32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    if ((rc) == ((0 as i32))) {
        rc = ((cnt) as i32);
    } else {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"codec_debug_peek_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"codec_debug_peek_write\0".as_ptr()) as *const u8), rc) };
}
 };
    }
    return ((rc) as i64);
}

// source line 242
unsafe extern "C" fn codec_debug_write(mut file: *mut file, mut ubuf: *const u8, mut cnt: u64, mut ppos: *mut i64) -> i64 {
    let mut lbuf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = (0 as i32);
    let mut param: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut pdev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    if (((((!(!(file).is_null()))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pdev = (((*(file)).private_data) as *mut swr_device);
    if (!(!(pdev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((cnt) > ((31 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (lbuf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), cnt)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (lbuf))) as *mut u8)).wrapping_offset((cnt) as isize)) = (0 as u8);
    rc = get_parameters((((&raw mut (lbuf))) as *mut u8), (((&raw mut (param))) as *mut u32), (2 as i32));
    if (!((((((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) <= ((((8201 as i32)) as u32)))) && ((((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) <= ((((255 as i32)) as u32)))))) && (((rc) == ((0 as i32))))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    swr_write(pdev, (*(pdev)).dev_num, (((*((((&raw mut (param))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16), (((((((((&raw mut (param))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void));
    if ((rc) == ((0 as i32))) {
        rc = ((cnt) as i32);
    } else {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"codec_debug_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: rc = %d\n\0".as_ptr()) as *const u8), ((b"codec_debug_write\0".as_ptr()) as *const u8), rc) };
}
 };
    }
    return ((rc) as i64);
}

// source line 295
unsafe extern "C" fn wcd939x_slave_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut devnum: u8 = (0 as u8);
    let mut pdev: *mut swr_device = to_swr_device(dev);
    let mut retry: i32 = (5 as i32);
    if (!(!(pdev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_slave_bind\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid swr device handle\n\0".as_ptr()) as *const u8), ((b"wcd939x_slave_bind\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
            ret = swr_get_logical_dev_num(pdev, (*(pdev)).addr, (((&raw mut (devnum))) as *mut u8));
        }
        if !((((ret) != 0) && (({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __nv }) != 0))) { break '__kf_loop_1; }
    }
    if (ret) != 0 {
        {  };
        ret = ((517 as i32)).wrapping_neg();
        return ret;
    }
    (*(pdev)).dev_num = devnum;
    return ret;
}

// source line 326
unsafe extern "C" fn wcd939x_slave_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut wcd939x_slave: *mut wcd939x_slave_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_slave_priv);
    let mut pdev: *mut swr_device = to_swr_device(dev);
    wcd939x_slave = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wcd939x_slave_priv);
    if (!(!(wcd939x_slave).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_slave_unbind\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: wcd939x_slave is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_slave_unbind\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
}

// source line 356
unsafe extern "C" fn wcd939x_swr_probe(mut pdev: *mut swr_device) -> i32 {
    let mut wcd939x_slave: *mut wcd939x_slave_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_slave_priv);
    wcd939x_slave = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (64u64), (3264 as u32))) as *mut wcd939x_slave_priv);
    if (!(!(wcd939x_slave).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    swr_set_dev_data(pdev, ((wcd939x_slave) as *mut core::ffi::c_void));
    (*(wcd939x_slave)).swr_slave = pdev;
    if (!(!((*(wcd939x_slave)).debugfs_wcd939x_dent).is_null())) {
        (*(wcd939x_slave)).debugfs_wcd939x_dent = debugfs_create_dir(dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if (!(__kforge_is_err((((*(wcd939x_slave)).debugfs_wcd939x_dent) as *const core::ffi::c_void)))) {
            (*(wcd939x_slave)).debugfs_peek = debugfs_create_file_full(((b"swrslave_peek\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wcd939x_slave)).debugfs_wcd939x_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_read_ops))) as *const file_operations));
            (*(wcd939x_slave)).debugfs_poke = debugfs_create_file_full(((b"swrslave_poke\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wcd939x_slave)).debugfs_wcd939x_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_write_ops))) as *const file_operations));
            (*(wcd939x_slave)).debugfs_reg_dump = debugfs_create_file_full(((b"swrslave_reg_dump\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(wcd939x_slave)).debugfs_wcd939x_dent, ((pdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_dump_ops))) as *const file_operations));
        }
    }
    return component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (wcd939x_slave_comp_ops))) as *const component_ops));
}

// source line 403
unsafe extern "C" fn wcd939x_swr_reset(mut pdev: *mut swr_device) -> i32 {
    let mut wcd939x_slave: *mut wcd939x_slave_priv = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wcd939x_slave_priv);
    {  };
    if !(wcd939x_slave).is_null() {
        if ((*(wcd939x_slave)).rst_notify).is_some() {
            (((*(wcd939x_slave)).rst_notify).unwrap_unchecked())((*(wcd939x_slave)).slv_handle);
        }
    }
    return (0 as i32);
}

// source line 416
unsafe extern "C" fn wcd939x_swr_remove(mut pdev: *mut swr_device) -> i32 {
    let mut wcd939x_slave: *mut wcd939x_slave_priv = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut wcd939x_slave_priv);
    if !(wcd939x_slave).is_null() {
        debugfs_remove((*(wcd939x_slave)).debugfs_wcd939x_dent);
        (*(wcd939x_slave)).debugfs_wcd939x_dent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (wcd939x_slave_comp_ops))) as *const component_ops));
    swr_set_dev_data(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    swr_remove_device(pdev);
    return (0 as i32);
}

// source line 445
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn wcd939x_slave_init() -> i32 {
    return swr_driver_register((((&raw mut (wcd939x_slave_driver))) as *mut swr_driver));
}

// source line 450
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn wcd939x_slave_exit() {
    swr_driver_unregister((((&raw mut (wcd939x_slave_driver))) as *mut swr_driver));
}

