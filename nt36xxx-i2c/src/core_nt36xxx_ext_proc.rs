// ===========================================================================
// LAYER 1: Module Core Logic — nt36xxx_ext_proc
// Source: qcom/opensource/touch-drivers/nt36xxx/nt36xxx_ext_proc.c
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
    pub static mut xdata_tmp: [u8; 2048] = unsafe { { let mut __init: [u8; 2048] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut xdata: [i32; 2048] = unsafe { { let mut __init: [i32; 2048] = core::mem::zeroed();
__init[0] = (0 as i32);
__init } };
    pub static mut NVT_proc_fw_version_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut NVT_proc_baseline_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut NVT_proc_raw_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut NVT_proc_diff_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    #[unsafe(no_mangle)]
    pub static nvt_fw_version_seq_ops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(c_start);
__init.next = Some(c_next);
__init.stop = Some(c_stop);
__init.show = Some(c_fw_version_show);
__init } };
    #[unsafe(no_mangle)]
    pub static nvt_seq_ops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(c_start);
__init.next = Some(c_next);
__init.stop = Some(c_stop);
__init.show = Some(c_show);
__init } };
    pub static nvt_fw_version_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_fw_version_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static nvt_baseline_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_baseline_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static nvt_raw_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_raw_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static nvt_diff_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_diff_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
}
use __globals::xdata_tmp;
use __globals::xdata;
use __globals::NVT_proc_fw_version_entry;
use __globals::NVT_proc_baseline_entry;
use __globals::NVT_proc_raw_entry;
use __globals::NVT_proc_diff_entry;
pub use __globals::nvt_fw_version_seq_ops;
pub use __globals::nvt_seq_ops;
use __globals::nvt_fw_version_fops;
use __globals::nvt_baseline_fops;
use __globals::nvt_raw_fops;
use __globals::nvt_diff_fops;

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_change_mode(mut mode: u8) {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = mode;
    CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    if ((((mode) as i32)) == ((0 as i32))) {
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((187 as i32)) as u8);
        CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        msleep((((20 as i32)) as u32));
    }
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_fw_pipe() -> u8 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((81 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    return (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1 as i32)))) as u8);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_mdata(mut xdata_addr: u32, mut xdata_btn_addr: u32) {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut buf: [u8; 65] = { let mut __init: [u8; 65] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut head_addr: u32 = (0 as u32);
    let mut dummy_len: i32 = (0 as i32);
    let mut data_len: i32 = (0 as i32);
    let mut residual_len: i32 = (0 as i32);
    head_addr = ((xdata_addr).wrapping_sub({ let __a: u32 = xdata_addr; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
    dummy_len = ((((xdata_addr).wrapping_sub(head_addr))) as i32);
    data_len = (((((((*(ts)).x_num) as i32)).wrapping_mul((((*(ts)).y_num) as i32)))).wrapping_mul((2 as i32)));
    residual_len = (({ let __a: u32 = ((((head_addr).wrapping_add(((dummy_len) as u32)))).wrapping_add(((data_len) as u32))); let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = ((dummy_len).wrapping_add(data_len)); let __b: i32 = (256 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            nvt_set_page((((1 as i32)) as u16), ((head_addr).wrapping_add((((((256 as i32)).wrapping_mul(i))) as u32))));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((64 as i32)).wrapping_mul(j))) as u8);
                    CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((65 as i32)) as u16));
                    {
                        k = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < ((64 as i32)))) { break '__kf_loop_3; }
                            (*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset(((((((((256 as i32)).wrapping_mul(i))).wrapping_add((((64 as i32)).wrapping_mul(j))))).wrapping_add(k))) as isize)) = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((k).wrapping_add((1 as i32)))) as isize));
                        }
                    }
                }
            }
        }
    }
    if ((residual_len) != ((0 as i32))) {
        nvt_set_page((((1 as i32)) as u16), ((((xdata_addr).wrapping_add(((data_len) as u32)))).wrapping_sub(((residual_len) as u32))));
        {
            j = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((({ let __a: i32 = residual_len; let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))))) { break '__kf_loop_4; }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((64 as i32)).wrapping_mul(j))) as u8);
                CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((65 as i32)) as u16));
                {
                    k = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((k) < ((64 as i32)))) { break '__kf_loop_5; }
                        (*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((((((((dummy_len).wrapping_add(data_len))).wrapping_sub(residual_len))).wrapping_add((((64 as i32)).wrapping_mul(j))))).wrapping_add(k))) as isize)) = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((k).wrapping_add((1 as i32)))) as isize));
                    }
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = data_len; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_6; }
            (*((((&raw mut (xdata))) as *mut i32)).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((dummy_len).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize))) as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((((dummy_len).wrapping_add(((i).wrapping_mul((2 as i32)))))).wrapping_add((1 as i32)))) as isize))) as i32)))))) as i16)) as i32);
        }
    }
    nvt_set_page((((1 as i32)) as u16), (*((*(ts)).mmap)).EVENT_BUF_ADDR);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_mdata(mut buf: *mut i32, mut m_x_num: *mut u8, mut m_y_num: *mut u8) {
    (*(m_x_num)) = (*(ts)).x_num;
    (*(m_y_num)) = (*(ts)).y_num;
    memcpy(((buf) as *mut core::ffi::c_void), (((((&raw mut (xdata))) as *mut i32)) as *const core::ffi::c_void), (((((((((*(ts)).x_num) as i32)).wrapping_mul((((*(ts)).y_num) as i32)))) as u64)).wrapping_mul((4u64))));
}

// source line 212
unsafe extern "C" fn c_fw_version_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    seq_printf(m, ((b"fw_ver=%d, x_num=%d, y_num=%d, button_num=%d\n\0".as_ptr()) as *const u8), (((*(ts)).fw_ver) as i32), (((*(ts)).x_num) as i32), (((*(ts)).y_num) as i32), (((*(ts)).max_button_num) as i32));
    return (0 as i32);
}

// source line 226
unsafe extern "C" fn c_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(ts)).y_num) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((*(ts)).x_num) as i32)))) { break '__kf_loop_2; }
                    seq_printf(m, ((b"%5d, \0".as_ptr()) as *const u8), (*((((&raw mut (xdata))) as *mut i32)).wrapping_offset((((((i).wrapping_mul((((*(ts)).x_num) as i32)))).wrapping_add(j))) as isize)));
                }
            }
            seq_puts(m, ((b"\n\0".as_ptr()) as *const u8));
        }
    }
    seq_printf(m, ((b"\n\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 259
unsafe extern "C" fn c_start(mut m: *mut seq_file, mut pos: *mut i64) -> *mut core::ffi::c_void {
    return (if (((*(pos))) < ((((1 as i32)) as i64))) { (((1 as i32)) as *mut core::ffi::c_void) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) });
}

// source line 273
unsafe extern "C" fn c_next(mut m: *mut seq_file, mut v: *mut core::ffi::c_void, mut pos: *mut i64) -> *mut core::ffi::c_void {
    { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 287
unsafe extern "C" fn c_stop(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) {
    return;
}

// source line 314
unsafe extern "C" fn nvt_fw_version_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((512 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_fw_version_open\0".as_ptr()) as *const u8), (320 as i32)) };
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_fw_version_open\0".as_ptr()) as *const u8), (333 as i32)) };
    return seq_open(file, (((&raw const (nvt_fw_version_seq_ops))) as *const seq_operations));
}

// source line 352
unsafe extern "C" fn nvt_baseline_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((512 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_baseline_open\0".as_ptr()) as *const u8), (358 as i32)) };
    if (nvt_clear_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    nvt_change_mode((((34 as i32)) as u8));
    if (nvt_check_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    nvt_read_mdata((*((*(ts)).mmap)).BASELINE_ADDR, (*((*(ts)).mmap)).BASELINE_BTN_ADDR);
    nvt_change_mode((0 as u8));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_baseline_open\0".as_ptr()) as *const u8), (387 as i32)) };
    return seq_open(file, (((&raw const (nvt_seq_ops))) as *const seq_operations));
}

// source line 406
unsafe extern "C" fn nvt_raw_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((512 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_raw_open\0".as_ptr()) as *const u8), (412 as i32)) };
    if (nvt_clear_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    nvt_change_mode((((34 as i32)) as u8));
    if (nvt_check_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        nvt_read_mdata((*((*(ts)).mmap)).RAW_PIPE0_ADDR, (*((*(ts)).mmap)).RAW_BTN_PIPE0_ADDR);
    } else {
        nvt_read_mdata((*((*(ts)).mmap)).RAW_PIPE1_ADDR, (*((*(ts)).mmap)).RAW_BTN_PIPE1_ADDR);
    }
    nvt_change_mode((0 as u8));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_raw_open\0".as_ptr()) as *const u8), (444 as i32)) };
    return seq_open(file, (((&raw const (nvt_seq_ops))) as *const seq_operations));
}

// source line 463
unsafe extern "C" fn nvt_diff_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((512 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x013[%s] %s %d: ++\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_diff_open\0".as_ptr()) as *const u8), (469 as i32)) };
    if (nvt_clear_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    nvt_change_mode((((34 as i32)) as u8));
    if (nvt_check_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE0_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE0_ADDR);
    } else {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE1_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE1_ADDR);
    }
    nvt_change_mode((0 as u8));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013[%s] %s %d: --\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_diff_open\0".as_ptr()) as *const u8), (501 as i32)) };
    return seq_open(file, (((&raw const (nvt_seq_ops))) as *const seq_operations));
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_extra_proc_init() -> i32 {
    NVT_proc_fw_version_entry = proc_create(((b"nvt_fw_version\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_fw_version_fops))) as *const proc_ops));
    if ((NVT_proc_fw_version_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (525 as i32), ((b"nvt_fw_version\0".as_ptr()) as *mut u8)) };
        return ((12 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Succeeded!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (528 as i32), ((b"nvt_fw_version\0".as_ptr()) as *mut u8)) };
    }
    NVT_proc_baseline_entry = proc_create(((b"nvt_baseline\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_baseline_fops))) as *const proc_ops));
    if ((NVT_proc_baseline_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (533 as i32), ((b"nvt_baseline\0".as_ptr()) as *mut u8)) };
        return ((12 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Succeeded!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (536 as i32), ((b"nvt_baseline\0".as_ptr()) as *mut u8)) };
    }
    NVT_proc_raw_entry = proc_create(((b"nvt_raw\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_raw_fops))) as *const proc_ops));
    if ((NVT_proc_raw_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (541 as i32), ((b"nvt_raw\0".as_ptr()) as *mut u8)) };
        return ((12 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Succeeded!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (544 as i32), ((b"nvt_raw\0".as_ptr()) as *mut u8)) };
    }
    NVT_proc_diff_entry = proc_create(((b"nvt_diff\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_diff_fops))) as *const proc_ops));
    if ((NVT_proc_diff_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (549 as i32), ((b"nvt_diff\0".as_ptr()) as *mut u8)) };
        return ((12 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: create proc/%s Succeeded!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (552 as i32), ((b"nvt_diff\0".as_ptr()) as *mut u8)) };
    }
    return (0 as i32);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_extra_proc_deinit() {
    if ((NVT_proc_fw_version_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_fw_version\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_fw_version_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        { {
}
_printk(((b"\x013[%s] %s %d: Removed /proc/%s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_deinit\0".as_ptr()) as *const u8), (571 as i32), ((b"nvt_fw_version\0".as_ptr()) as *mut u8)) };
    }
    if ((NVT_proc_baseline_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_baseline\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_baseline_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        { {
}
_printk(((b"\x013[%s] %s %d: Removed /proc/%s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_deinit\0".as_ptr()) as *const u8), (577 as i32), ((b"nvt_baseline\0".as_ptr()) as *mut u8)) };
    }
    if ((NVT_proc_raw_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_raw\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_raw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        { {
}
_printk(((b"\x013[%s] %s %d: Removed /proc/%s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_deinit\0".as_ptr()) as *const u8), (583 as i32), ((b"nvt_raw\0".as_ptr()) as *mut u8)) };
    }
    if ((NVT_proc_diff_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_diff\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_diff_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        { {
}
_printk(((b"\x013[%s] %s %d: Removed /proc/%s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_deinit\0".as_ptr()) as *const u8), (589 as i32), ((b"nvt_diff\0".as_ptr()) as *mut u8)) };
    }
}

