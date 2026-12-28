// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_procfs
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_procfs.c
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
    pub static mut mipi_rw_str: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"mipi_rw_prim\0".as_ptr()) as *const u8);
__init[1] = ((b"mipi_rw_sec\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tx_cmd_set_str: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"tx_cmd_set_prim\0".as_ptr()) as *const u8);
__init[1] = ((b"tx_cmd_set_sec\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dsi_phy_rw_str: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"dsi0_phy_rw\0".as_ptr()) as *const u8);
__init[1] = ((b"dsi1_phy_rw\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dsi_porch_rw_str: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"dsi0_porch_rw\0".as_ptr()) as *const u8);
__init[1] = ((b"dsi1_porch_rw\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut pps_rw_str: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"pps0_rw\0".as_ptr()) as *const u8);
__init[1] = ((b"pps1_rw\0".as_ptr()) as *const u8);
__init } };
    pub static mut disp_procfs: disp_procfs = unsafe { core::mem::zeroed() };
    pub static tx_cmd_set_proc_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(mi_disp_procfs_tx_cmd_set_open);
__init.proc_write = Some(mi_disp_procfs_tx_cmd_set_write);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(single_release);
__init } };
    pub static mipi_rw_proc_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(mi_disp_procfs_mipi_rw_open);
__init.proc_write = Some(mi_disp_procfs_mipi_rw_write);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(single_release);
__init } };
    #[unsafe(no_mangle)]
    pub static dsi_phy_rw_proc_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(mi_disp_procfs_dsi_phy_rw_open);
__init.proc_write = Some(mi_disp_procfs_dsi_phy_rw_write);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(single_release);
__init } };
    #[unsafe(no_mangle)]
    pub static dsi_porch_rw_proc_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(mi_disp_procfs_dsi_porch_rw_open);
__init.proc_write = Some(mi_disp_procfs_dsi_porch_rw_write);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(single_release);
__init } };
    #[unsafe(no_mangle)]
    pub static pps_rw_proc_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(mi_disp_procfs_pps_rw_open);
__init.proc_write = Some(mi_disp_procfs_pps_rw_write);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(single_release);
__init } };
}
pub use __globals::mipi_rw_str;
pub use __globals::tx_cmd_set_str;
pub use __globals::dsi_phy_rw_str;
pub use __globals::dsi_porch_rw_str;
pub use __globals::pps_rw_str;
use __globals::disp_procfs;
use __globals::tx_cmd_set_proc_fops;
use __globals::mipi_rw_proc_fops;
pub use __globals::dsi_phy_rw_proc_fops;
pub use __globals::dsi_porch_rw_proc_fops;
pub use __globals::pps_rw_proc_fops;

// source line 57
unsafe extern "C" fn mi_disp_procfs_tx_cmd_set_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut input: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut r#type: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        dd_ptr = ((pde_data(((file_inode(((filp) as *const file))) as *const inode))) as *mut disp_display);
        input_dup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_tx_cmd_set_write\0".as_ptr()) as *const u8), (68 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        input = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(input).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((input) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] copy from user failed\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_tx_cmd_set_write\0".as_ptr()) as *const u8), (77 as i32)) };
            kfree(((input) as *const core::ffi::c_void));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        (*(input).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
        (0 as i32);
        input_dup = input;
        input = strim(input);
        ret = kstrtoint(((input) as *const u8), (((10 as i32)) as u32), (((&raw mut (r#type))) as *mut i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_tx_cmd_set_write\0".as_ptr()) as *const u8), (89 as i32)) };
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = mi_dsi_display_write_dsi_cmd_set((*(dd_ptr)).display, r#type);
    } // label: exit
    kfree(((input_dup) as *const core::ffi::c_void));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 101
unsafe extern "C" fn mi_disp_procfs_tx_cmd_set_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut dd_ptr: *mut disp_display = (((*(m)).private) as *mut disp_display);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((4096 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((4096 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = ((mi_dsi_display_show_dsi_cmd_set_type((*(dd_ptr)).display, buf, (4096 as u64))) as i32);
    if ((ret) > ((0 as i32))) {
        seq_printf(m, ((b"%s\0".as_ptr()) as *const u8), buf);
        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
        ret = (0 as i32);
    } else {
        seq_printf(m, ((b"read failed!\n\0".as_ptr()) as *const u8));
        ret = ((11 as i32)).wrapping_neg();
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ret;
}

// source line 127
unsafe extern "C" fn mi_disp_procfs_tx_cmd_set_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(mi_disp_procfs_tx_cmd_set_show), pde_data(((inode) as *const inode)));
}

// source line 142
unsafe extern "C" fn mi_disp_procfs_mipi_rw_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut input: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        dd_ptr = ((pde_data(((file_inode(((filp) as *const file))) as *const inode))) as *mut disp_display);
        input = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_write\0".as_ptr()) as *const u8), (152 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        input = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(input).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((input) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] copy from user failed\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_write\0".as_ptr()) as *const u8), (161 as i32)) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(input).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
        (0 as i32);
        ret = mi_dsi_display_set_mipi_rw((*(dd_ptr)).display, input);
    } // label: exit
    kfree(((input) as *const core::ffi::c_void));
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 175
unsafe extern "C" fn mi_disp_procfs_mipi_rw_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut dd_ptr: *mut disp_display = (((*(m)).private) as *mut disp_display);
    let mut rbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    rbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((4096 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((4096 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(rbuf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = ((mi_dsi_display_show_mipi_rw((*(dd_ptr)).display, rbuf, (4096 as u64))) as i32);
    if ((ret) > ((0 as i32))) {
        seq_printf(m, ((b"return value: \0".as_ptr()) as *const u8));
        seq_printf(m, ((b"%s\0".as_ptr()) as *const u8), rbuf);
        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
        ret = (0 as i32);
    } else {
        seq_printf(m, ((b"read failed!\n\0".as_ptr()) as *const u8));
        ret = ((11 as i32)).wrapping_neg();
    }
    kfree(((rbuf) as *const core::ffi::c_void));
    return ret;
}

// source line 201
unsafe extern "C" fn mi_disp_procfs_mipi_rw_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(mi_disp_procfs_mipi_rw_show), pde_data(((inode) as *const inode)));
}

// source line 214
unsafe extern "C" fn mi_disp_procfs_dsi_phy_rw_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut cmd_buffer: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        dd_ptr = ((pde_data(((file_inode(((filp) as *const file))) as *const inode))) as *mut disp_display);
        ret = (0 as i32);
        if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_write\0".as_ptr()) as *const u8), (224 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (cmd_buffer))) as *mut [u8; 512])) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] copy from user failed\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_write\0".as_ptr()) as *const u8), (229 as i32)) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*((((&raw mut (cmd_buffer))) as *mut u8)).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
        (0 as i32);
        mi_dsi_display_set_dsi_phy_rw(dd_ptr, (((((&raw mut (cmd_buffer))) as *mut u8)) as *const u8));
    } // label: exit
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 243
unsafe extern "C" fn mi_disp_procfs_dsi_phy_rw_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut dd_ptr: *mut disp_display = (((*(m)).private) as *mut disp_display);
    let mut rbuf: [u8; 256] = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    ret = ((mi_dsi_display_show_dsi_phy_rw((*(dd_ptr)).display, (((&raw mut (rbuf))) as *mut u8), (256u64))) as i32);
    if ((ret) > ((0 as i32))) {
        seq_printf(m, ((b"return value: \0".as_ptr()) as *const u8));
        seq_printf(m, ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (rbuf))) as *mut u8));
        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
        ret = (0 as i32);
    } else {
        seq_printf(m, ((b"read failed!\n\0".as_ptr()) as *const u8));
        ret = ((11 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 264
unsafe extern "C" fn mi_disp_procfs_dsi_phy_rw_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(mi_disp_procfs_dsi_phy_rw_show), pde_data(((inode) as *const inode)));
}

// source line 279
unsafe extern "C" fn mi_disp_procfs_dsi_porch_rw_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut cmd_buffer: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        dd_ptr = ((pde_data(((file_inode(((filp) as *const file))) as *const inode))) as *mut disp_display);
        ret = (0 as i32);
        if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_write\0".as_ptr()) as *const u8), (289 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (cmd_buffer))) as *mut [u8; 512])) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] copy from user failed\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_write\0".as_ptr()) as *const u8), (294 as i32)) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*((((&raw mut (cmd_buffer))) as *mut u8)).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
        (0 as i32);
        mi_dsi_display_set_dsi_porch_rw(dd_ptr, (((((&raw mut (cmd_buffer))) as *mut u8)) as *const u8));
    } // label: exit
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 308
unsafe extern "C" fn mi_disp_procfs_dsi_porch_rw_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut dd_ptr: *mut disp_display = (((*(m)).private) as *mut disp_display);
    let mut rbuf: [u8; 256] = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    ret = ((mi_dsi_display_show_dsi_porch_rw((*(dd_ptr)).display, (((&raw mut (rbuf))) as *mut u8), (256u64))) as i32);
    if ((ret) > ((0 as i32))) {
        seq_printf(m, ((b"return value: \0".as_ptr()) as *const u8));
        seq_printf(m, ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (rbuf))) as *mut u8));
        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
        ret = (0 as i32);
    } else {
        seq_printf(m, ((b"read failed!\n\0".as_ptr()) as *const u8));
        ret = ((11 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 329
unsafe extern "C" fn mi_disp_procfs_dsi_porch_rw_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(mi_disp_procfs_dsi_porch_rw_show), pde_data(((inode) as *const inode)));
}

// source line 344
unsafe extern "C" fn mi_disp_procfs_pps_rw_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut cmd_buffer: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        dd_ptr = ((pde_data(((file_inode(((filp) as *const file))) as *const inode))) as *mut disp_display);
        ret = (0 as i32);
        if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_write\0".as_ptr()) as *const u8), (354 as i32), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (cmd_buffer))) as *mut [u8; 512])) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] copy from user failed\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_write\0".as_ptr()) as *const u8), (359 as i32)) };
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*((((&raw mut (cmd_buffer))) as *mut u8)).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
        (0 as i32);
    } // label: exit
    return (((if (ret) != 0 { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 373
unsafe extern "C" fn mi_disp_procfs_pps_rw_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut dd_ptr: *mut disp_display = (((*(m)).private) as *mut disp_display);
    let mut rbuf: [u8; 900] = { let mut __init: [u8; 900] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    ret = ((mi_dsi_display_show_pps_rw((*(dd_ptr)).display, (((&raw mut (rbuf))) as *mut u8), (900u64))) as i32);
    if ((ret) > ((0 as i32))) {
        seq_printf(m, ((b"return value: \0".as_ptr()) as *const u8));
        seq_printf(m, ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (rbuf))) as *mut u8));
        seq_printf(m, ((b"\n\0".as_ptr()) as *const u8));
        ret = (0 as i32);
    } else {
        seq_printf(m, ((b"read failed!\n\0".as_ptr()) as *const u8));
        ret = ((11 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 393
unsafe extern "C" fn mi_disp_procfs_pps_rw_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(mi_disp_procfs_pps_rw_show), pde_data(((inode) as *const inode)));
}

// source line 406
unsafe extern "C" fn mi_disp_procfs_mipi_rw_init(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut disp_core: *mut disp_core = mi_get_disp_core();
    let mut ret: i32 = (0 as i32);
    if (((!(!(dd_ptr).is_null()))) || ((!(!(disp_core).is_null())))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display or disp_core ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_init\0".as_ptr()) as *const u8), (413 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_init\0".as_ptr()) as *const u8), (420 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        (*((((&raw mut (disp_procfs).mipi_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = proc_create_data((*((((&raw mut (mipi_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize)), (((420 as i32)) as u16), (*(disp_core)).procfs_dir, (((&raw const (mipi_rw_proc_fops))) as *const proc_ops), d_display);
        if (!(!((*((((&raw mut (disp_procfs).mipi_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] create procfs entry failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_init\0".as_ptr()) as *const u8), (430 as i32), (*((((&raw mut (mipi_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize))) };
            ret = ((19 as i32)).wrapping_neg();
        } else {
            (0 as i32);
            ret = (0 as i32);
        }
        (*((((&raw mut (disp_procfs).tx_cmd_set)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = proc_create_data((*((((&raw mut (tx_cmd_set_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize)), (((420 as i32)) as u16), (*(disp_core)).procfs_dir, (((&raw const (tx_cmd_set_proc_fops))) as *const proc_ops), d_display);
        if (!(!((*((((&raw mut (disp_procfs).tx_cmd_set)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] create procfs entry failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_init\0".as_ptr()) as *const u8), (444 as i32), (*((((&raw mut (tx_cmd_set_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize))) };
            ret = ((19 as i32)).wrapping_neg();
        } else {
            (0 as i32);
            ret = (0 as i32);
        }
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_init\0".as_ptr()) as *const u8), (452 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 459
unsafe extern "C" fn mi_disp_procfs_mipi_rw_deinit(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(dd_ptr).is_null())) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_deinit\0".as_ptr()) as *const u8), (465 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_deinit\0".as_ptr()) as *const u8), (472 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        if !((*((((&raw mut (disp_procfs).mipi_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null() {
            proc_remove((*((((&raw mut (disp_procfs).mipi_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)));
            (*((((&raw mut (disp_procfs).mipi_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        }
        if !((*((((&raw mut (disp_procfs).tx_cmd_set)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null() {
            proc_remove((*((((&raw mut (disp_procfs).tx_cmd_set)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)));
            (*((((&raw mut (disp_procfs).tx_cmd_set)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        }
        ret = (0 as i32);
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_mipi_rw_deinit\0".as_ptr()) as *const u8), (488 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 495
unsafe extern "C" fn mi_disp_procfs_dsi_phy_rw_init(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut disp_core: *mut disp_core = mi_get_disp_core();
    let mut ret: i32 = (0 as i32);
    if (((!(!(dd_ptr).is_null()))) || ((!(!(disp_core).is_null())))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display or disp_core ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_init\0".as_ptr()) as *const u8), (502 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_init\0".as_ptr()) as *const u8), (509 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        (*((((&raw mut (disp_procfs).dsi_phy_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = proc_create_data((*((((&raw mut (dsi_phy_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize)), (((420 as i32)) as u16), (*(disp_core)).procfs_dir, (((&raw const (dsi_phy_rw_proc_fops))) as *const proc_ops), d_display);
        if (!(!((*((((&raw mut (disp_procfs).dsi_phy_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] create procfs entry failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_init\0".as_ptr()) as *const u8), (520 as i32), (*((((&raw mut (dsi_phy_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize))) };
            ret = ((19 as i32)).wrapping_neg();
        } else {
            (0 as i32);
            ret = (0 as i32);
        }
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_init\0".as_ptr()) as *const u8), (528 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 535
unsafe extern "C" fn mi_disp_procfs_dsi_phy_rw_deinit(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(dd_ptr).is_null())) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_deinit\0".as_ptr()) as *const u8), (541 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_deinit\0".as_ptr()) as *const u8), (548 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        if !((*((((&raw mut (disp_procfs).dsi_phy_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null() {
            proc_remove((*((((&raw mut (disp_procfs).dsi_phy_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)));
            (*((((&raw mut (disp_procfs).dsi_phy_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        }
        ret = (0 as i32);
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_phy_rw_deinit\0".as_ptr()) as *const u8), (559 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 566
unsafe extern "C" fn mi_disp_procfs_dsi_porch_rw_init(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut disp_core: *mut disp_core = mi_get_disp_core();
    let mut ret: i32 = (0 as i32);
    if (((!(!(dd_ptr).is_null()))) || ((!(!(disp_core).is_null())))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display or disp_core ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_init\0".as_ptr()) as *const u8), (573 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_init\0".as_ptr()) as *const u8), (580 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        (*((((&raw mut (disp_procfs).dsi_porch_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = proc_create_data((*((((&raw mut (dsi_porch_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize)), (((420 as i32)) as u16), (*(disp_core)).procfs_dir, (((&raw const (dsi_porch_rw_proc_fops))) as *const proc_ops), d_display);
        if (!(!((*((((&raw mut (disp_procfs).dsi_porch_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] create procfs entry failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_init\0".as_ptr()) as *const u8), (591 as i32), (*((((&raw mut (dsi_porch_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize))) };
            ret = ((19 as i32)).wrapping_neg();
        } else {
            (0 as i32);
            ret = (0 as i32);
        }
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_init\0".as_ptr()) as *const u8), (599 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 606
unsafe extern "C" fn mi_disp_procfs_dsi_porch_rw_deinit(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(dd_ptr).is_null())) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_deinit\0".as_ptr()) as *const u8), (612 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_deinit\0".as_ptr()) as *const u8), (619 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        if !((*((((&raw mut (disp_procfs).dsi_porch_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null() {
            proc_remove((*((((&raw mut (disp_procfs).dsi_porch_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)));
            (*((((&raw mut (disp_procfs).dsi_porch_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        }
        ret = (0 as i32);
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_dsi_porch_rw_deinit\0".as_ptr()) as *const u8), (630 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 637
unsafe extern "C" fn mi_disp_procfs_pps_rw_init(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut disp_core: *mut disp_core = mi_get_disp_core();
    let mut ret: i32 = (0 as i32);
    if (((!(!(dd_ptr).is_null()))) || ((!(!(disp_core).is_null())))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display or disp_core ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_init\0".as_ptr()) as *const u8), (644 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_init\0".as_ptr()) as *const u8), (651 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        (*((((&raw mut (disp_procfs).pps_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = proc_create_data((*((((&raw mut (pps_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize)), (((420 as i32)) as u16), (*(disp_core)).procfs_dir, (((&raw const (pps_rw_proc_fops))) as *const proc_ops), d_display);
        if (!(!((*((((&raw mut (disp_procfs).pps_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] create procfs entry failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_init\0".as_ptr()) as *const u8), (661 as i32), (*((((&raw mut (pps_rw_str))) as *mut *const u8)).wrapping_offset((disp_id) as isize))) };
            ret = ((19 as i32)).wrapping_neg();
        } else {
            (0 as i32);
            ret = (0 as i32);
        }
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_init\0".as_ptr()) as *const u8), (669 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 676
unsafe extern "C" fn mi_disp_procfs_pps_rw_deinit(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut dd_ptr: *mut disp_display = ((d_display) as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(dd_ptr).is_null())) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] invalid disp_display ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_deinit\0".as_ptr()) as *const u8), (682 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dd_ptr)).intf_type) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unsupported %s display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_deinit\0".as_ptr()) as *const u8), (689 as i32), get_disp_id_name(((disp_id) as u32)), get_disp_intf_type_name((*(dd_ptr)).intf_type)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        if !((*((((&raw mut (disp_procfs).pps_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize))).is_null() {
            proc_remove((*((((&raw mut (disp_procfs).pps_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)));
            (*((((&raw mut (disp_procfs).pps_rw_proc)) as *mut *mut proc_dir_entry)).wrapping_offset((disp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        }
        ret = (0 as i32);
    } else {
        { {
}
_printk(((b"\x013mi-disp-procfs:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_disp_procfs_pps_rw_deinit\0".as_ptr()) as *const u8), (700 as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_procfs_init(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = mi_disp_procfs_mipi_rw_init(d_display, disp_id);
    { let __old = ret; let __nv = (__old | (mi_disp_procfs_dsi_phy_rw_init(d_display, disp_id))); ret = __nv; __nv };
    { let __old = ret; let __nv = (__old | (mi_disp_procfs_dsi_porch_rw_init(d_display, disp_id))); ret = __nv; __nv };
    { let __old = ret; let __nv = (__old | (mi_disp_procfs_pps_rw_init(d_display, disp_id))); ret = __nv; __nv };
    return ret;
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_procfs_deinit(mut d_display: *mut core::ffi::c_void, mut disp_id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = mi_disp_procfs_mipi_rw_deinit(d_display, disp_id);
    { let __old = ret; let __nv = (__old | (mi_disp_procfs_dsi_phy_rw_deinit(d_display, disp_id))); ret = __nv; __nv };
    { let __old = ret; let __nv = (__old | (mi_disp_procfs_dsi_porch_rw_deinit(d_display, disp_id))); ret = __nv; __nv };
    { let __old = ret; let __nv = (__old | (mi_disp_procfs_pps_rw_deinit(d_display, disp_id))); ret = __nv; __nv };
    return ret;
}

