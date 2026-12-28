// ===========================================================================
// LAYER 1: Module Core Logic — sdca_registers_api
// Source: qcom/opensource/audio-kernel/asoc/codecs/sdca-registers-api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static codec_debug_address_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(codec_debug_address_read);
__init.write = Some(codec_debug_address_write);
__init } };
    pub static codec_debug_data_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(codec_debug_data_read);
__init.write = Some(codec_debug_data_write);
__init } };
    pub static codec_debug_registers_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(codec_debug_registers_dump);
__init } };
}
use __globals::codec_debug_address_ops;
use __globals::codec_debug_data_ops;
use __globals::codec_debug_registers_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sdca_devices_debugfs_dentry_create: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sdca_devices_debugfs_dentry_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sdca_devices_debugfs_dentry_remove: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sdca_devices_debugfs_dentry_remove ; .previous");

// source line 12
unsafe extern "C" fn codec_debug_address_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut regdump_info: *mut sdca_regdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sdca_regdump_info);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    regdump_info = (((*(file)).private_data) as *mut sdca_regdump_info);
    if (!(!(regdump_info).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    component = (*(regdump_info)).component;
    if (!(!(component).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    snprintf((((&raw mut (buf))) as *mut u8), (20u64), ((b"0x%x\n\0".as_ptr()) as *const u8), (*(regdump_info)).reg_address);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
}

// source line 37
unsafe extern "C" fn codec_debug_address_write(mut file: *mut file, mut ubuf: *const u8, mut cnt: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut regdump_info: *mut sdca_regdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sdca_regdump_info);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    if (((((!(!(file).is_null()))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    regdump_info = (((*(file)).private_data) as *mut sdca_regdump_info);
    if (!(!(regdump_info).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    component = (*(regdump_info)).component;
    if (!(!(component).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((cnt) > ((19 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), cnt)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((cnt) as isize)) = (0 as u8);
    ret = kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (*(regdump_info)).reg_address)) as *mut u32));
    if (ret) != 0 {
        {  };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((cnt) as i64);
}

// source line 74
unsafe extern "C" fn codec_debug_data_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut regdump_info: *mut sdca_regdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sdca_regdump_info);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut reg_val: i32 = (0 as i32);
    if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    regdump_info = (((*(file)).private_data) as *mut sdca_regdump_info);
    if (!(!(regdump_info).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    component = (*(regdump_info)).component;
    if (!(!(component).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(ppos))) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(regdump_info)).reg_address) > ((((1073741824 as i32)) as u32))) {
        reg_val = ((snd_soc_component_read(component, (*(regdump_info)).reg_address)) as i32);
    } else {
        { {
}
_printk(((b"\x013%s: invalid reg_address\n\0".as_ptr()) as *const u8), ((b"codec_debug_data_read\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    snprintf((((&raw mut (buf))) as *mut u8), (20u64), ((b"0x%.8x: 0x%.2x\n\0".as_ptr()) as *const u8), (*(regdump_info)).reg_address, reg_val);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
}

// source line 109
unsafe extern "C" fn codec_debug_data_write(mut file: *mut file, mut ubuf: *const u8, mut cnt: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut regdump_info: *mut sdca_regdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sdca_regdump_info);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut data: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    regdump_info = (((*(file)).private_data) as *mut sdca_regdump_info);
    if (!(!(regdump_info).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    component = (*(regdump_info)).component;
    if (!(!(component).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((cnt) > ((19 as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    rc = ((copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), cnt)) as i32);
    if (rc) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((cnt) as isize)) = (0 as u8);
    ret = kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((((&raw mut (data))) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        {  };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(regdump_info)).reg_address) > ((((1073741824 as i32)) as u32))) {
        snd_soc_component_update_bits(component, (*(regdump_info)).reg_address, (((255 as i32)) as u32), ((data) as u32));
    } else {
        { {
}
_printk(((b"\x013%s: the reg isn't in the range\n\0".as_ptr()) as *const u8), ((b"codec_debug_data_write\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((cnt) as i64);
}

// source line 152
unsafe extern "C" fn codec_debug_registers_dump(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut regdump_info: *mut sdca_regdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sdca_regdump_info);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut tmp_buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut i: i32 = 0 as i32;
    let mut reg_val: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut total: i64 = 0 as i64;
    '__lbl_copy_err: {
        regdump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sdca_regdump_info);
        component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
        i = (0 as i32);
        reg_val = (0 as i32);
        len = (0 as i32);
        total = (0 as i64);
        if (((((((!((count) != 0))) || ((!(!(file).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(ubuf).is_null())))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        regdump_info = (((*(file)).private_data) as *mut sdca_regdump_info);
        if (!(!(regdump_info).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        component = (*(regdump_info)).component;
        if (!(!(component).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        {
            i = { let __a: i32 = (((*(ppos))) as i32); let __b: i32 = (20 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(regdump_info)).reg_num))) { break '__kf_loop_1; }
                reg_val = ((snd_soc_component_read(component, (*((*(regdump_info)).reg_array).wrapping_offset((i) as isize)))) as i32);
                len = scnprintf((((&raw mut (tmp_buf))) as *mut u8), (((20 as i32)) as u64), ((b"0x%.8x: 0x%.2x\n\0".as_ptr()) as *const u8), (*((*(regdump_info)).reg_array).wrapping_offset((i) as isize)), ((reg_val) & ((255 as i32))));
                if ((((((((total).wrapping_add(((len) as i64)))) as u64)) >= (((count).wrapping_sub((((1 as i32)) as u64)))))) || (((len) < ((0 as i32))))) {
                    break '__kf_loop_1;
                }
                if (copy_to_user((((ubuf).wrapping_offset((total) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    total = ((((14 as i32)).wrapping_neg()) as i64);
                    break '__lbl_copy_err;
                }
                { let __old = total; let __nv = __old.wrapping_add(((len) as i64)); total = __nv; __nv };
                { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
            }
        }
    } // label: copy_err
    (*(ppos)) = ((((i).wrapping_mul((20 as i32)))) as i64);
    return total;
    0 as i64
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdca_devices_debugfs_dentry_create(mut debugfs_info: *mut sdca_debugfs_info, mut regdump_info: *mut sdca_regdump_info) {
    let mut component: *mut snd_soc_component = (*(regdump_info)).component;
    (*(debugfs_info)).sdca_dentry = debugfs_create_dir(dev_name((((*(component)).dev) as *const device)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(__kforge_is_err((((*(debugfs_info)).sdca_dentry) as *const core::ffi::c_void)))) {
        (*(debugfs_info)).address = debugfs_create_file_full(((b"address\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(debugfs_info)).sdca_dentry, ((regdump_info) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_address_ops))) as *const file_operations));
        if __kforge_is_err((((*(debugfs_info)).sdca_dentry) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013%s: debugfs_create_file address failed\n\0".as_ptr()) as *const u8), ((b"sdca_devices_debugfs_dentry_create\0".as_ptr()) as *const u8)) };
        }
        (*(debugfs_info)).data = debugfs_create_file_full(((b"data\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(debugfs_info)).sdca_dentry, ((regdump_info) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_data_ops))) as *const file_operations));
        if __kforge_is_err((((*(debugfs_info)).data) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013%s: debugfs_create_file data failed\n\0".as_ptr()) as *const u8), ((b"sdca_devices_debugfs_dentry_create\0".as_ptr()) as *const u8)) };
        }
        (*(debugfs_info)).registers = debugfs_create_file_full(((b"registers\0".as_ptr()) as *const u8), (((33060 as i32)) as u16), (*(debugfs_info)).sdca_dentry, ((regdump_info) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (codec_debug_registers_ops))) as *const file_operations));
        if __kforge_is_err((((*(debugfs_info)).registers) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013%s: debugfs_create_file registers failed\n\0".as_ptr()) as *const u8), ((b"sdca_devices_debugfs_dentry_create\0".as_ptr()) as *const u8)) };
        }
    }
    { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s: create files success\n\0".as_ptr()) as *const u8), ((b"sdca_devices_debugfs_dentry_create\0".as_ptr()) as *const u8));
 };
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdca_devices_debugfs_dentry_remove(mut debugfs_info: *mut sdca_debugfs_info) {
    if !(debugfs_info).is_null() {
        debugfs_remove((*(debugfs_info)).sdca_dentry);
        (*(debugfs_info)).sdca_dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
}

