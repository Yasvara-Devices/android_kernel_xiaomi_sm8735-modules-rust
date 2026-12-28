// ===========================================================================
// LAYER 1: Module Core Logic — dp_catalog
// Source: qcom/opensource/display-drivers/msm/dp/dp_catalog.c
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
    pub static vm_pre_emphasis: [[u8; 4]; 4] = unsafe { { let mut __init: [[u8; 4]; 4] = core::mem::zeroed();
__init[0][0] = (0 as u8);
__init[0][1] = (((11 as i32)) as u8);
__init[0][2] = (((18 as i32)) as u8);
__init[0][3] = (((255 as i32)) as u8);
__init[1][0] = (0 as u8);
__init[1][1] = (((10 as i32)) as u8);
__init[1][2] = (((18 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (0 as u8);
__init[2][1] = (((12 as i32)) as u8);
__init[2][2] = (((255 as i32)) as u8);
__init[2][3] = (((255 as i32)) as u8);
__init[3][0] = (((255 as i32)) as u8);
__init[3][1] = (((255 as i32)) as u8);
__init[3][2] = (((255 as i32)) as u8);
__init[3][3] = (((255 as i32)) as u8);
__init } };
    pub static vm_voltage_swing: [[u8; 4]; 4] = unsafe { { let mut __init: [[u8; 4]; 4] = core::mem::zeroed();
__init[0][0] = (((7 as i32)) as u8);
__init[0][1] = (((15 as i32)) as u8);
__init[0][2] = (((20 as i32)) as u8);
__init[0][3] = (((255 as i32)) as u8);
__init[1][0] = (((17 as i32)) as u8);
__init[1][1] = (((29 as i32)) as u8);
__init[1][2] = (((31 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (((24 as i32)) as u8);
__init[2][1] = (((31 as i32)) as u8);
__init[2][2] = (((255 as i32)) as u8);
__init[2][3] = (((255 as i32)) as u8);
__init[3][0] = (((255 as i32)) as u8);
__init[3][1] = (((255 as i32)) as u8);
__init[3][2] = (((255 as i32)) as u8);
__init[3][3] = (((255 as i32)) as u8);
__init } };
    pub static vm_pre_emphasis_hbr3_hbr2: [[u8; 4]; 4] = unsafe { { let mut __init: [[u8; 4]; 4] = core::mem::zeroed();
__init[0][0] = (0 as u8);
__init[0][1] = (((12 as i32)) as u8);
__init[0][2] = (((21 as i32)) as u8);
__init[0][3] = (((26 as i32)) as u8);
__init[1][0] = (((2 as i32)) as u8);
__init[1][1] = (((14 as i32)) as u8);
__init[1][2] = (((22 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (((2 as i32)) as u8);
__init[2][1] = (((17 as i32)) as u8);
__init[2][2] = (((255 as i32)) as u8);
__init[2][3] = (((255 as i32)) as u8);
__init[3][0] = (((4 as i32)) as u8);
__init[3][1] = (((255 as i32)) as u8);
__init[3][2] = (((255 as i32)) as u8);
__init[3][3] = (((255 as i32)) as u8);
__init } };
    pub static vm_voltage_swing_hbr3_hbr2: [[u8; 4]; 4] = unsafe { { let mut __init: [[u8; 4]; 4] = core::mem::zeroed();
__init[0][0] = (((2 as i32)) as u8);
__init[0][1] = (((18 as i32)) as u8);
__init[0][2] = (((22 as i32)) as u8);
__init[0][3] = (((26 as i32)) as u8);
__init[1][0] = (((9 as i32)) as u8);
__init[1][1] = (((25 as i32)) as u8);
__init[1][2] = (((31 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (((16 as i32)) as u8);
__init[2][1] = (((31 as i32)) as u8);
__init[2][2] = (((255 as i32)) as u8);
__init[2][3] = (((255 as i32)) as u8);
__init[3][0] = (((31 as i32)) as u8);
__init[3][1] = (((255 as i32)) as u8);
__init[3][2] = (((255 as i32)) as u8);
__init[3][3] = (((255 as i32)) as u8);
__init } };
    pub static vm_pre_emphasis_hbr_rbr: [[u8; 4]; 4] = unsafe { { let mut __init: [[u8; 4]; 4] = core::mem::zeroed();
__init[0][0] = (0 as u8);
__init[0][1] = (((12 as i32)) as u8);
__init[0][2] = (((20 as i32)) as u8);
__init[0][3] = (((25 as i32)) as u8);
__init[1][0] = (0 as u8);
__init[1][1] = (((11 as i32)) as u8);
__init[1][2] = (((18 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (0 as u8);
__init[2][1] = (((11 as i32)) as u8);
__init[2][2] = (((255 as i32)) as u8);
__init[2][3] = (((255 as i32)) as u8);
__init[3][0] = (((4 as i32)) as u8);
__init[3][1] = (((255 as i32)) as u8);
__init[3][2] = (((255 as i32)) as u8);
__init[3][3] = (((255 as i32)) as u8);
__init } };
    pub static vm_voltage_swing_hbr_rbr: [[u8; 4]; 4] = unsafe { { let mut __init: [[u8; 4]; 4] = core::mem::zeroed();
__init[0][0] = (((8 as i32)) as u8);
__init[0][1] = (((15 as i32)) as u8);
__init[0][2] = (((22 as i32)) as u8);
__init[0][3] = (((31 as i32)) as u8);
__init[1][0] = (((17 as i32)) as u8);
__init[1][1] = (((30 as i32)) as u8);
__init[1][2] = (((31 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (((25 as i32)) as u8);
__init[2][1] = (((31 as i32)) as u8);
__init[2][2] = (((255 as i32)) as u8);
__init[2][3] = (((255 as i32)) as u8);
__init[3][0] = (((31 as i32)) as u8);
__init[3][1] = (((255 as i32)) as u8);
__init[3][2] = (((255 as i32)) as u8);
__init[3][3] = (((255 as i32)) as u8);
__init } };
}
use __globals::vm_pre_emphasis;
use __globals::vm_voltage_swing;
use __globals::vm_pre_emphasis_hbr3_hbr2;
use __globals::vm_voltage_swing_hbr3_hbr2;
use __globals::vm_pre_emphasis_hbr_rbr;
use __globals::vm_voltage_swing_hbr_rbr;

// source line 158
unsafe extern "C" fn dp_read_sw(mut catalog: *mut dp_catalog_private, mut io_data: *mut dp_io_data, mut offset: u32) -> u32 {
    let mut data: u32 = (0 as u32);
    if !((*(io_data)).buf).is_null() {
        memcpy((((((&raw mut (data))) as *mut u32)) as *mut core::ffi::c_void), ((((*(io_data)).buf).wrapping_offset((offset) as isize)) as *const core::ffi::c_void), (4u64));
    }
    return data;
}

// source line 169
unsafe extern "C" fn dp_write_sw(mut catalog: *mut dp_catalog_private, mut io_data: *mut dp_io_data, mut offset: u32, mut data: u32) {
    if !((*(io_data)).buf).is_null() {
        memcpy(((((*(io_data)).buf).wrapping_offset((offset) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    }
}

// source line 176
unsafe extern "C" fn dp_read_hw(mut catalog: *mut dp_catalog_private, mut io_data: *mut dp_io_data, mut offset: u32) -> u32 {
    let mut data: u32 = (0 as u32);
    data = readl_relaxed((((((((*(io_data)).io).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return data;
}

// source line 186
unsafe extern "C" fn dp_write_hw(mut catalog: *mut dp_catalog_private, mut io_data: *mut dp_io_data, mut offset: u32, mut data: u32) {
    writel_relaxed(data, (((((((*(io_data)).io).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 192
unsafe extern "C" fn dp_read_sub_sw(mut dp_catalog: *mut dp_catalog, mut io_data: *mut dp_io_data, mut offset: u32) -> u32 {
    let mut catalog: *mut dp_catalog_private = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    return dp_read_sw(catalog, io_data, offset);
}

// source line 201
unsafe extern "C" fn dp_write_sub_sw(mut dp_catalog: *mut dp_catalog, mut io_data: *mut dp_io_data, mut offset: u32, mut data: u32) {
    let mut catalog: *mut dp_catalog_private = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    dp_write_sw(catalog, io_data, offset, data);
}

// source line 210
unsafe extern "C" fn dp_read_sub_hw(mut dp_catalog: *mut dp_catalog, mut io_data: *mut dp_io_data, mut offset: u32) -> u32 {
    let mut catalog: *mut dp_catalog_private = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    return dp_read_hw(catalog, io_data, offset);
}

// source line 219
unsafe extern "C" fn dp_write_sub_hw(mut dp_catalog: *mut dp_catalog, mut io_data: *mut dp_io_data, mut offset: u32, mut data: u32) {
    let mut catalog: *mut dp_catalog_private = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    dp_write_hw(catalog, io_data, offset, data);
}

// source line 229
unsafe extern "C" fn dp_catalog_aux_read_data(mut aux: *mut dp_catalog_aux) -> u32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    '__lbl_end: {
        if (!(!(aux).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_read_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
        io_data = ((*(catalog)).io).dp_aux;
        return { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32)) };
    } // label: end
    return (0 as u32);
    0 as u32
}

// source line 247
unsafe extern "C" fn dp_catalog_aux_write_data(mut aux: *mut dp_catalog_aux) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(aux).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_write_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
        io_data = ((*(catalog)).io).dp_aux;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32), (*(aux)).data);
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 267
unsafe extern "C" fn dp_catalog_aux_write_trans(mut aux: *mut dp_catalog_aux) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(aux).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_write_trans\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
        io_data = ((*(catalog)).io).dp_aux;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), (*(aux)).data);
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 287
unsafe extern "C" fn dp_catalog_aux_clear_trans(mut aux: *mut dp_catalog_aux, mut read: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut data: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    '__lbl_end: {
        rc = (0 as i32);
        data = (0 as u32);
        if (!(!(aux).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_clear_trans\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
        io_data = ((*(catalog)).io).dp_aux;
        if read {
            data = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32)) };
            { let __old = data; let __nv = (__old & ((((!((512 as u64)))) as u32))); data = __nv; __nv };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), data);
 };
        } else {
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), (0 as u32));
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 314
unsafe extern "C" fn dp_catalog_aux_clear_hw_interrupts(mut aux: *mut dp_catalog_aux) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut data: u32 = (0 as u32);
    if (!(!(aux).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_clear_hw_interrupts\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_phy;
    data = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((188 as i32)) as u32)) };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((76 as i32)) as u32), (((31 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((76 as i32)) as u32), (((159 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((76 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 338
unsafe extern "C" fn dp_catalog_aux_reset(mut aux: *mut dp_catalog_aux) {
    let mut aux_ctrl: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(aux).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_reset\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_aux;
    aux_ctrl = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32)) };
    { let __old = aux_ctrl; let __nv = (__old | ((((2 as u64)) as u32))); aux_ctrl = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32), aux_ctrl);
 };
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    { let __old = aux_ctrl; let __nv = (__old & ((((!((2 as u64)))) as u32))); aux_ctrl = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32), aux_ctrl);
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 364
unsafe extern "C" fn dp_catalog_aux_enable(mut aux: *mut dp_catalog_aux, mut enable: bool) {
    let mut aux_ctrl: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(aux).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_aux;
    aux_ctrl = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32)) };
    if enable {
        { let __old = aux_ctrl; let __nv = (__old | ((((1 as u64)) as u32))); aux_ctrl = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32), aux_ctrl);
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((60 as i32)) as u32), (((65535 as i32)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((64 as i32)) as u32), (((65535 as i32)) as u32));
 };
    } else {
        { let __old = aux_ctrl; let __nv = (__old & ((((!((1 as u64)))) as u32))); aux_ctrl = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32), aux_ctrl);
 };
    }
}

// source line 393
unsafe extern "C" fn dp_catalog_aux_update_cfg(mut aux: *mut dp_catalog_aux, mut cfg: *mut dp_aux_cfg, mut r#type: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut new_index: u32 = (0 as u32);
    let mut current_index: u32 = (0 as u32);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (((((!(!(aux).is_null()))) || ((!(!(cfg).is_null()))))) || (((r#type) >= ((((10 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_update_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_phy;
    current_index = ((*(cfg).wrapping_offset((r#type) as isize))).current_index;
    new_index = { let __a: u32 = ((current_index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = ((*(cfg).wrapping_offset((r#type) as isize))).cfg_cnt; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Updating %s from 0x%08x to 0x%08x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_phy_aux_config_type_to_string(r#type), (*((((&raw mut ((*(cfg).wrapping_offset((r#type) as isize))).lut)) as *mut u32)).wrapping_offset((current_index) as isize)), (*((((&raw mut ((*(cfg).wrapping_offset((r#type) as isize))).lut)) as *mut u32)).wrapping_offset((new_index) as isize)));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Updating %s from 0x%08x to 0x%08x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_phy_aux_config_type_to_string(r#type), (*((((&raw mut ((*(cfg).wrapping_offset((r#type) as isize))).lut)) as *mut u32)).wrapping_offset((current_index) as isize)), (*((((&raw mut ((*(cfg).wrapping_offset((r#type) as isize))).lut)) as *mut u32)).wrapping_offset((new_index) as isize)));
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, ((*(cfg).wrapping_offset((r#type) as isize))).offset, (*((((&raw mut ((*(cfg).wrapping_offset((r#type) as isize))).lut)) as *mut u32)).wrapping_offset((new_index) as isize)));
 };
    ((*(cfg).wrapping_offset((r#type) as isize))).current_index = new_index;
}

// source line 419
unsafe extern "C" fn dp_catalog_aux_setup(mut aux: *mut dp_catalog_aux, mut cfg: *mut dp_aux_cfg) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut i: i32 = (0 as i32);
    if (((!(!(aux).is_null()))) || ((!(!(cfg).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_setup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_phy;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((24 as i32)) as u32), (((101 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    io_data = ((*(catalog)).io).dp_pll;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((68 as i32)) as u32), (((27 as i32)) as u32));
 };
    io_data = ((*(catalog)).io).dp_phy;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((24 as i32)) as u32), (((2 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((24 as i32)) as u32), (((125 as i32)) as u32));
 };
    io_data = ((*(catalog)).io).dp_pll;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((68 as i32)) as u32), (((63 as i32)) as u32));
 };
    io_data = ((*(catalog)).io).dp_phy;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, ((*(cfg).wrapping_offset((i) as isize))).offset, (*((((&raw mut ((*(cfg).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((*(cfg).wrapping_offset((i) as isize))).current_index) as isize)));
 };
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((72 as i32)) as u32), (((31 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 459
unsafe extern "C" fn dp_catalog_aux_get_irq(mut aux: *mut dp_catalog_aux, mut cmd_busy: bool) {
    let mut ack: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(aux).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_get_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_ahb;
    (*(aux)).isr = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((32 as i32)) as u32)) };
    { let __lp = ((&raw mut (*(aux)).isr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((613566752 as u64)))) as u32))); *__lp = __nv; __nv };
    ack = (((((((*(aux)).isr) as u64)) & ((153391688 as u64)))) as u32);
    { let __old = ack; let __nv = (__old << (((1 as i32)) as u32)); ack = __nv; __nv };
    { let __old = ack; let __nv = (__old | ((((613566752 as u64)) as u32))); ack = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((32 as i32)) as u32), ack);
 };
}

// source line 481
unsafe extern "C" fn dp_catalog_ctrl_wait_for_phy_ready(mut catalog: *mut dp_catalog_private) -> bool {
    let mut phy_version: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut base: *mut core::ffi::c_void = ((*(((*(catalog)).io).dp_phy)).io).base;
    let mut success: bool = ((1 as i32)) != 0;
    let mut poll_sleep_us: u32 = (((500 as i32)) as u32);
    let mut pll_timeout_us: u32 = (((10000 as i32)) as u32);
    phy_version = dp_catalog_get_dp_phy_version((((&raw mut (*(catalog)).dp_catalog)) as *mut dp_catalog));
    if ((phy_version) >= ((((1610612736 as i32)) as u32))) {
        reg = (((228 as i32)) as u32);
    } else {
        reg = (((220 as i32)) as u32);
    }
    if ({ let mut __timeout_us: u64 = ((pll_timeout_us) as u64);
let mut __left_ns: i64 = ((((__timeout_us).wrapping_mul((((1000 as i64)) as u64)))) as i64);
let mut __delay_us: u64 = ((poll_sleep_us) as u64);
let mut __delay_ns: u64 = ((__delay_us).wrapping_mul((((1000 as i64)) as u64)));
let mut ___ret: i32 = 0 as i32;
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((__left_ns) < ((0 as i64)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        state = readl((((((base) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((((((state) as u64)) & ((2 as u64)))) > ((0 as u64))) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__delay_us) != 0 {
            udelay(__delay_us);
            if (__timeout_us) != 0 {
                { let __old = __left_ns; let __nv = __old.wrapping_sub(((__delay_ns) as i64)); __left_ns = __nv; __nv };
            }
        }
        cpu_relax();
        if (__timeout_us) != 0 {
            { let __old = __left_ns; let __nv = (__old).wrapping_sub(1); __left_ns = __nv; __old };
        }
    }
}
___ret }) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]PHY status failed, status=%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, state);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]PHY status failed, status=%x\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_wait_for_phy_ready\0".as_ptr()) as *const u8), (*(get_current())).pid, state) };
        }
        success = ((0 as i32)) != 0;
    }
    return success;
}

// source line 510
unsafe extern "C" fn dp_catalog_ctrl_late_phy_init(mut ctrl: *mut dp_catalog_ctrl, mut lane_cnt: u8, mut flipped: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bias0_en: u32 = 0 as u32;
    let mut drvr0_en: u32 = 0 as u32;
    let mut bias1_en: u32 = 0 as u32;
    let mut drvr1_en: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    '__lbl_lock_err: {
        rc = (0 as i32);
        if (!(!(ctrl).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_late_phy_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
        match ((((lane_cnt) as i32)) as i128) {
            1 => '__kf_sw_1: {
                drvr0_en = (((if (((flipped) as i32)) != 0 { (19 as i32) } else { (16 as i32) })) as u32);
                bias0_en = (((if (((flipped) as i32)) != 0 { (62 as i32) } else { (21 as i32) })) as u32);
                drvr1_en = (((if (((flipped) as i32)) != 0 { (16 as i32) } else { (19 as i32) })) as u32);
                bias1_en = (((if (((flipped) as i32)) != 0 { (21 as i32) } else { (62 as i32) })) as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                drvr0_en = (((if (((flipped) as i32)) != 0 { (16 as i32) } else { (16 as i32) })) as u32);
                bias0_en = (((if (((flipped) as i32)) != 0 { (63 as i32) } else { (21 as i32) })) as u32);
                drvr1_en = (((if (((flipped) as i32)) != 0 { (16 as i32) } else { (16 as i32) })) as u32);
                bias1_en = (((if (((flipped) as i32)) != 0 { (21 as i32) } else { (63 as i32) })) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                drvr0_en = (((16 as i32)) as u32);
                bias0_en = (((63 as i32)) as u32);
                drvr1_en = (((16 as i32)) as u32);
                bias1_en = (((63 as i32)) as u32);
                break '__kf_sw_1;
            },
        }
        io_data = ((*(catalog)).io).dp_ln_tx0;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((88 as i32)) as u32), drvr0_en);
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((84 as i32)) as u32), bias0_en);
 };
        io_data = ((*(catalog)).io).dp_ln_tx1;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((88 as i32)) as u32), drvr1_en);
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((84 as i32)) as u32), bias1_en);
 };
        io_data = ((*(catalog)).io).dp_phy;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), (((24 as i32)) as u32));
 };
        udelay((((2000 as i32)) as u64));
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), (((25 as i32)) as u32));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (!(dp_catalog_ctrl_wait_for_phy_ready(catalog))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_lock_err;
        }
        io_data = ((*(catalog)).io).dp_ln_tx0;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((92 as i32)) as u32), (((10 as i32)) as u32));
 };
        io_data = ((*(catalog)).io).dp_ln_tx1;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((92 as i32)) as u32), (((10 as i32)) as u32));
 };
        io_data = ((*(catalog)).io).dp_ln_tx0;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((20 as i32)) as u32), (((39 as i32)) as u32));
 };
        io_data = ((*(catalog)).io).dp_ln_tx1;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((20 as i32)) as u32), (((39 as i32)) as u32));
 };
        io_data = ((*(catalog)).io).dp_ln_tx0;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), (((32 as i32)) as u32));
 };
        io_data = ((*(catalog)).io).dp_ln_tx1;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), (((32 as i32)) as u32));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } // label: lock_err
    return rc;
    0 as i32
}

// source line 592
unsafe extern "C" fn dp_catalog_ctrl_read_hdcp_status(mut ctrl: *mut dp_catalog_ctrl) -> u32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_read_hdcp_status\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_ahb;
    return { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((164 as i32)) as u32)) };
}

// source line 608
unsafe extern "C" fn dp_catalog_panel_sdp_update(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut sdp_cfg3_off: u32 = (0 as u32);
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_sdp_update\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        sdp_cfg3_off = (((668 as i32)) as u32);
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((588 as i32)) as u32)).wrapping_add(sdp_cfg3_off)), (((1 as i32)) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((588 as i32)) as u32)).wrapping_add(sdp_cfg3_off)), (0 as u32));
 };
}

// source line 629
unsafe extern "C" fn dp_catalog_panel_setup_vsif_infoframe_sdp(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut hdr: *mut drm_msm_ext_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ext_hdr_metadata);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut header: u32 = 0 as u32;
    let mut parity: u32 = 0 as u32;
    let mut data: u32 = 0 as u32;
    let mut mst_offset: u32 = (0 as u32);
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut off: u8 = (0 as u8);
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_setup_vsif_infoframe_sdp\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        mst_offset = (((408 as i32)) as u32);
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    hdr = (((&raw mut (*(panel)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata);
    io_data = ((*(catalog)).io).dp_link;
    header = ((core::ptr::read_unaligned(((&raw mut ((*(panel)).dhdr_vsif_sdp).HB1)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((((header) << (((16 as i32)) as u32))) | (((parity) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((720 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    header = ((core::ptr::read_unaligned(((&raw mut ((*(panel)).dhdr_vsif_sdp).HB2)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((header) | (((parity) << (((8 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((724 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    header = ((core::ptr::read_unaligned(((&raw mut ((*(panel)).dhdr_vsif_sdp).HB3)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((((header) << (((16 as i32)) as u32))) | (((parity) << (((24 as i32)) as u32))));
    { let __old = data; let __nv = (__old | ({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((724 as i32)) as u32)).wrapping_add(mst_offset))) })); data = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((724 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    print_hex_dump_debug(((b"[drm-dp] VSCEXT: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (4 as i32), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((off) as u64), ((0 as i32)) != 0);
}

// source line 680
unsafe extern "C" fn dp_catalog_panel_setup_hdr_infoframe_sdp(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut hdr: *mut drm_msm_ext_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ext_hdr_metadata);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut header: u32 = 0 as u32;
    let mut parity: u32 = 0 as u32;
    let mut data: u32 = 0 as u32;
    let mut mst_offset: u32 = (0 as u32);
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut off: u8 = (0 as u8);
    let mut version: u32 = (((1 as i32)) as u32);
    let mut length: u32 = (((26 as i32)) as u32);
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_setup_hdr_infoframe_sdp\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        mst_offset = (((312 as i32)) as u32);
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    hdr = (((&raw mut (*(panel)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata);
    io_data = ((*(catalog)).io).dp_link;
    header = ((core::ptr::read_unaligned(((&raw mut ((*(panel)).shdr_if_sdp).HB1)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((((header) << (((16 as i32)) as u32))) | (((parity) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((984 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    header = ((core::ptr::read_unaligned(((&raw mut ((*(panel)).shdr_if_sdp).HB2)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((header) | (((parity) << (((8 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((988 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    header = ((core::ptr::read_unaligned(((&raw mut ((*(panel)).shdr_if_sdp).HB3)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((((header) << (((16 as i32)) as u32))) | (((parity) << (((24 as i32)) as u32))));
    { let __old = data; let __nv = (__old | ({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((724 as i32)) as u32)).wrapping_add(mst_offset))) })); data = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((988 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = version;
    { let __old = data; let __nv = (__old | (((length) << (((8 as i32)) as u32)))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((*(hdr)).eotf) << (((16 as i32)) as u32)))); data = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((992 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (((((((((*((((&raw mut (*(hdr)).display_primaries_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) | ((((((*((((&raw mut (*(hdr)).display_primaries_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(hdr)).display_primaries_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(hdr)).display_primaries_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((996 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (((((((((*((((&raw mut (*(hdr)).display_primaries_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) | ((((((*((((&raw mut (*(hdr)).display_primaries_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(hdr)).display_primaries_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(hdr)).display_primaries_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1000 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (((((((((*((((&raw mut (*(hdr)).display_primaries_x)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((255 as i32)) as u32)))) | ((((((*((((&raw mut (*(hdr)).display_primaries_x)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(hdr)).display_primaries_y)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(hdr)).display_primaries_y)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((8 as i32)) as u32))) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1004 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (((((((((*(hdr)).white_point_x) & ((((255 as i32)) as u32)))) | ((((((*(hdr)).white_point_x) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32))))) | ((((((*(hdr)).white_point_y) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*(hdr)).white_point_y) >> (((8 as i32)) as u32))) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1008 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (((((((((*(hdr)).max_luminance) & ((((255 as i32)) as u32)))) | ((((((*(hdr)).max_luminance) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32))))) | ((((((*(hdr)).min_luminance) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*(hdr)).min_luminance) >> (((8 as i32)) as u32))) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1012 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (((((((((*(hdr)).max_content_light_level) & ((((255 as i32)) as u32)))) | ((((((*(hdr)).max_content_light_level) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32))))) | ((((((*(hdr)).max_average_light_level) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*(hdr)).max_average_light_level) >> (((8 as i32)) as u32))) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1016 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (0 as u32);
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1020 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    print_hex_dump_debug(((b"[drm-dp] HDR: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (4 as i32), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((off) as u64), ((0 as i32)) != 0);
}

// source line 795
unsafe extern "C" fn dp_catalog_panel_setup_vsc_sdp(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut header: u32 = 0 as u32;
    let mut parity: u32 = 0 as u32;
    let mut data: u32 = 0 as u32;
    let mut mst_offset: u32 = (0 as u32);
    let mut off: u8 = (0 as u8);
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_setup_vsc_sdp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_setup_vsc_sdp\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        mst_offset = (((400 as i32)) as u32);
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    header = ((core::ptr::read_unaligned(((&raw mut (((*(panel)).vsc_colorimetry).header).HB1)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((((header) << (((16 as i32)) as u32))) | (((parity) << (((24 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((768 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    header = ((core::ptr::read_unaligned(((&raw mut (((*(panel)).vsc_colorimetry).header).HB2)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((header) | (((parity) << (((8 as i32)) as u32))));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((772 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    header = ((core::ptr::read_unaligned(((&raw mut (((*(panel)).vsc_colorimetry).header).HB3)) as *const u8)) as u32);
    parity = ((dp_header_get_parity(header)) as u32);
    data = ((((header) << (((16 as i32)) as u32))) | (((parity) << (((24 as i32)) as u32))));
    { let __old = data; let __nv = (__old | ({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((772 as i32)) as u32)).wrapping_add(mst_offset))) })); data = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((772 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (0 as u32);
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((776 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((780 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((784 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((788 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (((((((((((*((((&raw mut ((*(panel)).vsc_colorimetry).data)) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32)) & ((255 as i32)))) | ((((((((*((((&raw mut ((*(panel)).vsc_colorimetry).data)) as *mut u8)).wrapping_offset(((17 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut ((*(panel)).vsc_colorimetry).data)) as *mut u8)).wrapping_offset(((18 as i32)) as isize))) as i32)) & ((7 as i32)))) << (((16 as i32)) as u32))))) as u32);
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((792 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    data = (0 as u32);
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((796 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((800 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((804 as i32)) as u32)).wrapping_add(mst_offset)), data);
 };
    memcpy(((((((&raw mut (buf))) as *mut u8)).wrapping_offset((((off) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    { let __old = off; let __nv = __old.wrapping_add((((4u64)) as u8)); off = __nv; __nv };
    print_hex_dump_debug(((b"[drm-dp] VSC: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (4 as i32), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((off) as u64), ((0 as i32)) != 0);
}

// source line 887
unsafe extern "C" fn dp_catalog_panel_config_sdp(mut panel: *mut dp_catalog_panel, mut en: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut cfg: u32 = 0 as u32;
    let mut cfg2: u32 = 0 as u32;
    let mut sdp_cfg_off: u32 = (0 as u32);
    let mut sdp_cfg2_off: u32 = (0 as u32);
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_sdp\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        sdp_cfg_off = (((696 as i32)) as u32);
        sdp_cfg2_off = (((696 as i32)) as u32);
    }
    cfg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off))) };
    cfg2 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off))) };
    if en {
        { let __old = cfg; let __nv = (__old | ((((131072 as u64)) as u32))); cfg = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off)), cfg);
 };
        { let __old = cfg2; let __nv = (__old | ((((65536 as u64)) as u32))); cfg2 = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off)), cfg2);
 };
        dp_catalog_panel_setup_vsc_sdp(panel);
    } else {
        { let __old = cfg; let __nv = (__old & ((((!((131072 as u64)))) as u32))); cfg = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off)), cfg);
 };
        { let __old = cfg2; let __nv = (__old & ((((!((65536 as u64)))) as u32))); cfg2 = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off)), cfg2);
 };
    }
    dp_catalog_panel_sdp_update(panel);
}

// source line 937
unsafe extern "C" fn dp_catalog_panel_config_misc(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut reg_offset: u32 = (0 as u32);
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_misc\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_misc\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        reg_offset = (((1024 as i32)) as u32);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]misc settings = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).misc_val);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]misc settings = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).misc_val);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((44 as i32)) as u32)).wrapping_add(reg_offset)), (*(panel)).misc_val);
 };
}

// source line 963
unsafe extern "C" fn dp_catalog_panel_set_colorspace(mut panel: *mut dp_catalog_panel, mut vsc_supported: bool) -> i32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_set_colorspace\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_set_colorspace\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if vsc_supported {
        dp_catalog_panel_setup_vsc_sdp(panel);
        dp_catalog_panel_sdp_update(panel);
    } else {
        dp_catalog_panel_config_misc(panel);
    }
    return (0 as i32);
}

// source line 991
unsafe extern "C" fn dp_catalog_panel_config_hdr(mut panel: *mut dp_catalog_panel, mut en: bool, mut dhdr_max_pkts: u32, mut flush: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut cfg: u32 = 0 as u32;
    let mut cfg2: u32 = 0 as u32;
    let mut cfg4: u32 = 0 as u32;
    let mut misc: u32 = 0 as u32;
    let mut sdp_cfg_off: u32 = (0 as u32);
    let mut sdp_cfg2_off: u32 = (0 as u32);
    let mut sdp_cfg4_off: u32 = (0 as u32);
    let mut misc1_misc0_off: u32 = (0 as u32);
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        sdp_cfg_off = (((696 as i32)) as u32);
        sdp_cfg2_off = (((696 as i32)) as u32);
        sdp_cfg4_off = (((4 as i32)) as u32);
        misc1_misc0_off = (((1024 as i32)) as u32);
    }
    cfg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off))) };
    cfg2 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off))) };
    misc = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((44 as i32)) as u32)).wrapping_add(misc1_misc0_off))) };
    if en {
        if (dhdr_max_pkts) != 0 {
            { let __old = cfg; let __nv = (__old | ((((65536 as u64)) as u32))); cfg = __nv; __nv };
            cfg4 = ((((((((dhdr_max_pkts) << (((1 as i32)) as u32))) as u64)) | ((1 as u64)))) as u32);
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1260 as i32)) as u32)).wrapping_add(sdp_cfg4_off)), cfg4);
 };
            dp_catalog_panel_setup_vsif_infoframe_sdp(panel);
        }
        { let __old = cfg; let __nv = (__old | ((((524288 as u64)) as u32))); cfg = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off)), cfg);
 };
        { let __old = cfg2; let __nv = (__old | ((((1048576 as u64)) as u32))); cfg2 = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off)), cfg2);
 };
        dp_catalog_panel_setup_hdr_infoframe_sdp(panel);
        if (((*(panel)).hdr_meta).eotf) != 0 {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        } else {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Reset\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Reset\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } else {
        { let __old = cfg; let __nv = (__old & ((((18446744073708961791 as u64)) as u32))); cfg = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off)), cfg);
 };
        { let __old = cfg2; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); cfg2 = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off)), cfg2);
 };
        cfg4 = (0 as u32);
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1260 as i32)) as u32)).wrapping_add(sdp_cfg4_off)), cfg4);
 };
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    if flush {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]flushing HDR metadata\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]flushing HDR metadata\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        dp_catalog_panel_sdp_update(panel);
    }
}

// source line 1072
unsafe extern "C" fn dp_catalog_panel_update_transfer_unit(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (((!(!(panel).is_null()))) || ((((*(panel)).stream_id) >= ((((2 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_update_transfer_unit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32), (*(panel)).valid_boundary);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((76 as i32)) as u32), (*(panel)).dp_tu);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32), (*(panel)).valid_boundary2);
 };
}

// source line 1091
unsafe extern "C" fn dp_catalog_ctrl_state_ctrl(mut ctrl: *mut dp_catalog_ctrl, mut state: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_state_ctrl\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), state);
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1109
unsafe extern "C" fn dp_catalog_ctrl_config_ctrl(mut ctrl: *mut dp_catalog_ctrl, mut ln_cnt: u8) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut cfg: u32 = 0 as u32;
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_config_ctrl\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    cfg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((8 as i32)) as u32)) };
    { let __old = cfg; let __nv = (__old & ((((!((1072 as u64)))) as u32))); cfg = __nv; __nv };
    { let __old = cfg; let __nv = (__old | (((((((((ln_cnt) as i32)).wrapping_sub((1 as i32)))) << (((4 as i32)) as u32))) as u32))); cfg = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((8 as i32)) as u32), cfg);
 };
    cfg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
    { let __old = cfg; let __nv = (__old | ((((33554432 as i32)) as u32))); cfg = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), cfg);
 };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_MAINLINK_CTRL=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, cfg);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_MAINLINK_CTRL=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, cfg);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1140
unsafe extern "C" fn dp_catalog_panel_config_ctrl(mut panel: *mut dp_catalog_panel, mut cfg: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut strm_reg_off: u32 = (0 as u32);
    let mut mainlink_ctrl: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_ctrl\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_ctrl\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        strm_reg_off = (((1016 as i32)) as u32);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP_CONFIGURATION_CTRL=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, cfg);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP_CONFIGURATION_CTRL=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, cfg);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((8 as i32)) as u32)).wrapping_add(strm_reg_off)), cfg);
 };
    mainlink_ctrl = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
    if (((*(panel)).stream_id) == ((0 as u32))) {
        io_data = ((*(catalog)).io).dp_p0;
    } else {
        if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
            io_data = ((*(catalog)).io).dp_p1;
        }
    }
    if (((((mainlink_ctrl) as u64)) & ((256 as u64)))) != 0 {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((136 as i32)) as u32), (((1 as i32)) as u32));
 };
    } else {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((136 as i32)) as u32), (0 as u32));
 };
    }
    reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32)) };
    { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), reg);
 };
}

// source line 1185
unsafe extern "C" fn dp_catalog_panel_config_dto(mut panel: *mut dp_catalog_panel, mut ack: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut dsc_dto: u32 = 0 as u32;
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_dto\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_dto\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    match (((*(panel)).stream_id) as i128) {
        0 => '__kf_sw_1: {
            io_data = ((*(catalog)).io).dp_p0;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            io_data = ((*(catalog)).io).dp_p1;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_dto\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return;
        },
    }
    dsc_dto = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((124 as i32)) as u32)) };
    if ack {
        dsc_dto = (((2 as u64)) as u32);
    } else {
        { let __old = dsc_dto; let __nv = (__old & ((((!((2 as u64)))) as u32))); dsc_dto = __nv; __nv };
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((124 as i32)) as u32), dsc_dto);
 };
}

// source line 1225
unsafe extern "C" fn dp_catalog_ctrl_lane_mapping(mut ctrl: *mut dp_catalog_ctrl, mut flipped: bool, mut lane_map: *mut u8) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_lane_mapping\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), (((228 as i32)) as u32));
 };
}

// source line 1242
unsafe extern "C" fn dp_catalog_ctrl_lane_pnswap(mut ctrl: *mut dp_catalog_ctrl, mut ln_pnswap: u8) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut cfg0: u32 = 0 as u32;
    let mut cfg1: u32 = 0 as u32;
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    cfg0 = (((10 as i32)) as u32);
    cfg1 = (((10 as i32)) as u32);
    { let __old = cfg0; let __nv = (__old | (((((((ln_pnswap) as i32)) & ((1 as i32)))) as u32))); cfg0 = __nv; __nv };
    { let __old = cfg0; let __nv = (__old | (((((((((((ln_pnswap) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) << (((2 as i32)) as u32))) as u32))); cfg0 = __nv; __nv };
    { let __old = cfg1; let __nv = (__old | (((((((((ln_pnswap) as i32)) >> (((2 as i32)) as u32))) & ((1 as i32)))) as u32))); cfg1 = __nv; __nv };
    { let __old = cfg1; let __nv = (__old | (((((((((((ln_pnswap) as i32)) >> (((3 as i32)) as u32))) & ((1 as i32)))) << (((2 as i32)) as u32))) as u32))); cfg1 = __nv; __nv };
    io_data = ((*(catalog)).io).dp_ln_tx0;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((100 as i32)) as u32), cfg0);
 };
    io_data = ((*(catalog)).io).dp_ln_tx1;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((100 as i32)) as u32), cfg1);
 };
}

// source line 1266
unsafe extern "C" fn dp_catalog_ctrl_mainlink_ctrl(mut ctrl: *mut dp_catalog_ctrl, mut enable: bool) {
    let mut mainlink_ctrl: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_mainlink_ctrl\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if enable {
        reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
        mainlink_ctrl = ((reg) & ((((!((3 as i32)))) as u32)));
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), mainlink_ctrl);
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        mainlink_ctrl = ((reg) | ((((2 as i32)) as u32)));
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), mainlink_ctrl);
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        mainlink_ctrl = ((reg) & ((((!((3 as i32)))) as u32)));
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), mainlink_ctrl);
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        mainlink_ctrl = ((reg) | ((((1 as i32)) as u32)));
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), mainlink_ctrl);
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } else {
        mainlink_ctrl = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
        { let __old = mainlink_ctrl; let __nv = (__old & ((((!((1 as u64)))) as u32))); mainlink_ctrl = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), mainlink_ctrl);
 };
    }
}

// source line 1302
unsafe extern "C" fn dp_catalog_panel_config_msa(mut panel: *mut dp_catalog_panel, mut rate: u32, mut stream_rate_khz: u32) {
    let mut pixel_m: u32 = 0 as u32;
    let mut pixel_n: u32 = 0 as u32;
    let mut mvid: u32 = 0 as u32;
    let mut nvid: u32 = 0 as u32;
    let mut nvid_fixed: u32 = (((32768 as i32)) as u32);
    let mut link_rate_hbr2: u32 = (((540000 as i32)) as u32);
    let mut link_rate_hbr3: u32 = (((810000 as i32)) as u32);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut strm_reg_off: u32 = (0 as u32);
    let mut mvid_reg_off: u32 = (0 as u32);
    let mut nvid_reg_off: u32 = (0 as u32);
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_mmss_cc;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        strm_reg_off = (((24 as i32)) as u32);
    }
    pixel_m = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((436 as i32)) as u32)).wrapping_add(strm_reg_off))) };
    pixel_n = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((440 as i32)) as u32)).wrapping_add(strm_reg_off))) };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]pixel_m=0x%x, pixel_n=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pixel_m, pixel_n);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]pixel_m=0x%x, pixel_n=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pixel_m, pixel_n);
            } else {
                (0 as i32);
            }
        }
    }
    mvid = ((((pixel_m) & ((((65535 as i32)) as u32)))).wrapping_mul((((5 as i32)) as u32)));
    nvid = (((((((65535 as i32)) as u32)) & ((!(pixel_n))))).wrapping_add(((pixel_m) & ((((65535 as i32)) as u32)))));
    if ((nvid) < (nvid_fixed)) {
        let mut temp: u32 = (({ let __a: u32 = nvid_fixed; let __b: u32 = nvid; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(nvid));
        mvid = (({ let __a: u32 = nvid_fixed; let __b: u32 = nvid; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(mvid));
        nvid = temp;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]rate = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]rate = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
            } else {
                (0 as i32);
            }
        }
    }
    mvid = ((mvid).wrapping_mul((*(panel)).pclk_factor));
    if ((link_rate_hbr2) == (rate)) {
        { let __old = nvid; let __nv = __old.wrapping_mul((((2 as i32)) as u32)); nvid = __nv; __nv };
    }
    if ((link_rate_hbr3) == (rate)) {
        { let __old = nvid; let __nv = __old.wrapping_mul((((3 as i32)) as u32)); nvid = __nv; __nv };
    }
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        mvid_reg_off = (((1028 as i32)) as u32);
        nvid_reg_off = (((1024 as i32)) as u32);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mvid=0x%x, nvid=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mvid, nvid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mvid=0x%x, nvid=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mvid, nvid);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((16 as i32)) as u32)).wrapping_add(mvid_reg_off)), mvid);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((24 as i32)) as u32)).wrapping_add(nvid_reg_off)), nvid);
 };
}

// source line 1368
unsafe extern "C" fn dp_catalog_ctrl_set_pattern(mut ctrl: *mut dp_catalog_ctrl, mut pattern: u32) {
    let mut bit: i32 = 0 as i32;
    let mut cnt: i32 = (10 as i32);
    let mut data: u32 = 0 as u32;
    let mut link_training_offset: u32 = (((3 as i32)) as u32);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_set_pattern\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    match ((pattern) as i128) {
        7 => '__kf_sw_1: {
            bit = (3 as i32);
            break '__kf_sw_1;
        },
        3 | 2 | 1 => '__kf_sw_1: {
            bit = ((((pattern).wrapping_sub((((1 as i32)) as u32)))) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid pattern\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid pattern\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_set_pattern\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return;
        },
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hw: bit=%d train=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, bit, pattern);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hw: bit=%d train=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, bit, pattern);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((((1 as u64)) << ((bit) as u32))) as u32));
 };
    { let __old = bit; let __nv = __old.wrapping_add(((link_training_offset) as i32)); bit = __nv; __nv };
    '__kf_loop_2: while ({ let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __old }) != 0 {
        data = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((64 as i32)) as u32)) };
        if (((((data) as u64)) & ((((1 as u64)) << ((bit) as u32))))) != 0 {
            break '__kf_loop_2;
        }
    }
    if ((cnt) == ((0 as i32))) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]set link_train=%d failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pattern);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]set link_train=%d failed\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_set_pattern\0".as_ptr()) as *const u8), (*(get_current())).pid, pattern) };
    }
}

// source line 1414
unsafe extern "C" fn dp_catalog_ctrl_usb_reset(mut ctrl: *mut dp_catalog_ctrl, mut flip: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_usb_reset\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).usb3_dp_com;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Program PHYMODE to DP only\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Program PHYMODE to DP only\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), (((10 as i32)) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), (((2 as i32)) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((1 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (!(flip)) {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), (((2 as i32)) as u32));
 };
    } else {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), (((3 as i32)) as u32));
 };
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((8 as i32)) as u32), (((1 as i32)) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1451
unsafe extern "C" fn dp_catalog_ctrl_setup_misr(mut ctrl: *mut dp_catalog_ctrl) -> i32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut val: u32 = 0 as u32;
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_setup_misr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_phy;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((192 as i32)) as u32), (((3 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((192 as i32)) as u32), (((1 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    io_data = ((*(catalog)).io).dp_link;
    val = (((1 as i32)) as u32);
    { let __old = val; let __nv = (__old | ((((1024 as u64)) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((256 as u64)) as u32))); val = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((208 as i32)) as u32), val);
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 1483
unsafe extern "C" fn dp_catalog_ctrl_read_misr(mut ctrl: *mut dp_catalog_ctrl, mut data: *mut dp_misr40_data) -> i32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut val: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut addr: u32 = 0 as u32;
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_read_misr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_phy;
    val = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((268 as i32)) as u32)) };
    if (!((val) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]phy misr not ready!\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]phy misr not ready!\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_read_misr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((11 as i32)).wrapping_neg();
    }
    addr = (((272 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(data)).phy_misr)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                    val = (({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, addr) }) & ((((255 as i32)) as u32)));
                    { let __lp = ((((((&raw mut (*(data)).phy_misr)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((val) << ((((j).wrapping_mul((8 as i32)))) as u32)))); *__lp = __nv; __nv };
                    { let __old = addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); addr = __nv; __nv };
                }
            }
        }
    }
    io_data = ((*(catalog)).io).dp_link;
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_3; }
            (*((((&raw mut (*(data)).ctrl_misr)) as *mut u32)).wrapping_offset((i) as isize)) = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((212 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32)) };
        }
    }
    return (0 as i32);
}

// source line 1522
unsafe extern "C" fn dp_catalog_panel_tpg_cfg(mut panel: *mut dp_catalog_panel, mut pattern: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut reg: u32 = 0 as u32;
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_tpg_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_tpg_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    if (((*(panel)).stream_id) == ((0 as u32))) {
        io_data = ((*(catalog)).io).dp_p0;
    } else {
        if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
            io_data = ((*(catalog)).io).dp_p1;
        }
    }
    if (!((pattern) != 0)) {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((96 as i32)) as u32), (0 as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), (0 as u32));
 };
        reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32)) };
        { let __old = reg; let __nv = (__old & ((((!((1 as i32)))) as u32))); reg = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), reg);
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        return;
    }
    if ((pattern) > ((((9 as i32)) as u32))) {
        pattern = (((8 as i32)) as u32);
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((24 as i32)) as u32), (*(panel)).hsync_ctl);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), (((*(panel)).vsync_period).wrapping_mul((*(panel)).hsync_period)));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((36 as i32)) as u32), (((*(panel)).v_sync_width).wrapping_mul((*(panel)).hsync_period)));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((32 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((40 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((76 as i32)) as u32), (*(panel)).display_hctl);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((80 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((44 as i32)) as u32), (*(panel)).display_v_start);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32), (*(panel)).display_v_end);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((48 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((60 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((68 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((64 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((72 as i32)) as u32), (0 as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((88 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((96 as i32)) as u32), (((((1 as i32)) << ((pattern) as u32))) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((100 as i32)) as u32), (((5 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), (((1 as i32)) as u32));
 };
    reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32)) };
    { let __old = reg; let __nv = (__old | ((((1 as i32)) as u32))); reg = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), reg);
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1589
unsafe extern "C" fn dp_catalog_panel_dsc_cfg(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut reg: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_dsc_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_dsc_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    if (((*(panel)).stream_id) == ((0 as u32))) {
        io_data = ((*(catalog)).io).dp_p0;
    } else {
        io_data = ((*(catalog)).io).dp_p1;
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((132 as i32)) as u32), ((*(panel)).dsc).dto_count);
 };
    reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((124 as i32)) as u32)) };
    if (((*(panel)).dsc).dto_en) != 0 {
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | ((((8 as u64)) as u32))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((((*(panel)).dsc).dto_n) << (((8 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((((*(panel)).dsc).dto_d) << (((16 as i32)) as u32)))); reg = __nv; __nv };
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((124 as i32)) as u32), reg);
 };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((0 as u32))) {
        offset = (0 as u32);
    } else {
        offset = (((992 as i32)) as u32);
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((388 as i32)) as u32)).wrapping_add(offset)), (((8327168 as i32)) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((392 as i32)) as u32)).wrapping_add(offset)), (((10625792 as i32)) as u32));
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(panel)).dsc).parity_word_len))) { break '__kf_loop_1; }
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((((396 as i32)).wrapping_add(((i) << (((2 as i32)) as u32))))) as u32)).wrapping_add(offset)), (*((((&raw mut ((*(panel)).dsc).parity_word)) as *mut u32)).wrapping_offset((i) as isize)));
 };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(panel)).dsc).pps_word_len))) { break '__kf_loop_2; }
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((((424 as i32)).wrapping_add(((i) << (((2 as i32)) as u32))))) as u32)).wrapping_add(offset)), (*((((&raw mut ((*(panel)).dsc).pps_word)) as *mut u32)).wrapping_offset((i) as isize)));
 };
        }
    }
    reg = (0 as u32);
    if ((*(panel)).dsc).dsc_en {
        reg = (((1 as u64)) as u32);
        { let __old = reg; let __nv = (__old | (((((*(panel)).dsc).eol_byte_num) << (((3 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((((*(panel)).dsc).slice_per_pkt) << (((5 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((((*(panel)).dsc).bytes_per_pkt) << (((16 as i32)) as u32)))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | (((((*(panel)).dsc).be_in_lane) << (((10 as i32)) as u32)))); reg = __nv; __nv };
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((384 as i32)) as u32)).wrapping_add(offset)), reg);
 };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]compression:0x%x for stream:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, reg, (*(panel)).stream_id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]compression:0x%x for stream:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, reg, (*(panel)).stream_id);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1656
unsafe extern "C" fn dp_catalog_panel_dp_flush(mut panel: *mut dp_catalog_panel, mut flush_bit: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut dp_flush: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut dsc: *mut dp_dsc_cfg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_dsc_cfg_data);
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_dp_flush\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_dp_flush\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    dsc = (((&raw mut (*(panel)).dsc)) as *mut dp_dsc_cfg_data);
    if (((*(panel)).stream_id) == ((0 as u32))) {
        offset = (0 as u32);
    } else {
        offset = (((4 as i32)) as u32);
    }
    dp_flush = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((760 as i32)) as u32)).wrapping_add(offset))) };
    if ((((flush_bit) == ((0 as u32)))) && (((((*(dsc)).continuous_pps) as i32)) != 0)) {
        { let __old = dp_flush; let __nv = (__old & ((((!((4 as u64)))) as u32))); dp_flush = __nv; __nv };
    }
    { let __old = dp_flush; let __nv = (__old | ((((((1 as u64)) << ((flush_bit) as u32))) as u32))); dp_flush = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((760 as i32)) as u32)).wrapping_add(offset)), dp_flush);
 };
}

// source line 1693
unsafe extern "C" fn dp_catalog_panel_pps_flush(mut panel: *mut dp_catalog_panel) {
    dp_catalog_panel_dp_flush(panel, (0 as u32));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]pps flush for stream:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]pps flush for stream:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1699
unsafe extern "C" fn dp_catalog_panel_dhdr_flush(mut panel: *mut dp_catalog_panel) {
    dp_catalog_panel_dp_flush(panel, (((1 as i32)) as u32));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dhdr flush for stream:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dhdr flush for stream:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1706
unsafe extern "C" fn dp_catalog_panel_dhdr_busy(mut panel: *mut dp_catalog_panel) -> bool {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut dp_flush: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_dhdr_busy\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return ((0 as i32)) != 0;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((0 as u32))) {
        offset = (0 as u32);
    } else {
        offset = (((4 as i32)) as u32);
    }
    dp_flush = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((760 as i32)) as u32)).wrapping_add(offset))) };
    return ((if (((((dp_flush) as u64)) & ((2 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 1730
unsafe extern "C" fn dp_catalog_panel_get_src_crc(mut panel: *mut dp_catalog_panel, mut crc: *mut u16) -> i32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut offset: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_get_src_crc\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((0 as u32))) {
        offset = (((340 as i32)) as u32);
    } else {
        offset = (((356 as i32)) as u32);
    }
    reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, offset) };
    (*(crc).wrapping_offset(((0 as i32)) as isize)) = ((((reg) & ((((65535 as i32)) as u32)))) as u16);
    (*(crc).wrapping_offset(((1 as i32)) as isize)) = ((((reg) >> (((16 as i32)) as u32))) as u16);
    (*(crc).wrapping_offset(((2 as i32)) as isize)) = (({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, ((offset).wrapping_add((((4 as i32)) as u32)))) }) as u16);
    return (0 as i32);
}

// source line 1758
unsafe extern "C" fn dp_catalog_ctrl_reset(mut ctrl: *mut dp_catalog_ctrl) {
    let mut sw_reset: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_reset\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_ahb;
    sw_reset = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32)) };
    { let __old = sw_reset; let __nv = (__old | ((((1 as u64)) as u32))); sw_reset = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), sw_reset);
 };
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    { let __old = sw_reset; let __nv = (__old & ((((!((1 as u64)))) as u32))); sw_reset = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((16 as i32)) as u32), sw_reset);
 };
}

// source line 1782
unsafe extern "C" fn dp_catalog_ctrl_mainlink_ready(mut ctrl: *mut dp_catalog_ctrl) -> bool {
    let mut data: u32 = 0 as u32;
    let mut cnt: i32 = 0 as i32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        cnt = (10 as i32);
        if (!(!(ctrl).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_mainlink_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
        io_data = ((*(catalog)).io).dp_link;
        '__kf_loop_1: while ({ let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __nv }) != 0 {
            data = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((64 as i32)) as u32)) };
            if (((((data) as u64)) & ((1 as u64)))) != 0 {
                return ((1 as i32)) != 0;
            }
            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
        }
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]mainlink not ready\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mainlink not ready\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_mainlink_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    } // label: end
    return ((0 as i32)) != 0;
    false
}

// source line 1810
unsafe extern "C" fn dp_catalog_ctrl_enable_irq(mut ctrl: *mut dp_catalog_ctrl, mut enable: bool) {
    let mut DP_INTR_MASK3: u32 = (((612368384 as u64)) as u32);
    let mut DP_INTERRUPT_STATUS3: u32 = (((153092096 as u64)) as u32);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_enable_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_ahb;
    if (*((*(catalog)).parser)).fifo_error_enable {
        DP_INTR_MASK3 = (((613564416 as u64)) as u32);
        DP_INTERRUPT_STATUS3 = (((153391104 as u64)) as u32);
    }
    if enable {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((32 as i32)) as u32), (((613566752 as u64)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((36 as i32)) as u32), (((1073744164 as u64)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((40 as i32)) as u32), DP_INTR_MASK3);
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32), (((36 as u64)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), (((1228 as u64)) as u32));
 };
    } else {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((32 as i32)) as u32), (0 as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((36 as i32)) as u32), (0 as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((40 as i32)) as u32), (0 as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32), (0 as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), (0 as u32));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((32 as i32)) as u32), (((306783376 as u64)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((36 as i32)) as u32), (((536872082 as u64)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((40 as i32)) as u32), ((DP_INTERRUPT_STATUS3) << (((1 as i32)) as u32)));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32), (((18 as u64)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), (((614 as u64)) as u32));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 1857
unsafe extern "C" fn dp_catalog_ctrl_get_interrupt(mut ctrl: *mut dp_catalog_ctrl) {
    let mut ack: u32 = (0 as u32);
    let mut DP_INTR_MASK3: u32 = (((612368384 as u64)) as u32);
    let mut DP_INTERRUPT_STATUS3: u32 = (((153092096 as u64)) as u32);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_get_interrupt\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_ahb;
    if (*((*(catalog)).parser)).fifo_error_enable {
        DP_INTR_MASK3 = (((613564416 as u64)) as u32);
        DP_INTERRUPT_STATUS3 = (((153391104 as u64)) as u32);
    }
    (*(ctrl)).isr = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((36 as i32)) as u32)) };
    { let __lp = ((&raw mut (*(ctrl)).isr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1073744164 as u64)))) as u32))); *__lp = __nv; __nv };
    ack = (((((((*(ctrl)).isr) as u64)) & ((268436041 as u64)))) as u32);
    { let __old = ack; let __nv = (__old << (((1 as i32)) as u32)); ack = __nv; __nv };
    { let __old = ack; let __nv = (__old | ((((1073744164 as u64)) as u32))); ack = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((36 as i32)) as u32), ack);
 };
    (*(ctrl)).isr3 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((40 as i32)) as u32)) };
    { let __lp = ((&raw mut (*(ctrl)).isr3)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(DP_INTR_MASK3)))); *__lp = __nv; __nv };
    ack = (((*(ctrl)).isr3) & (DP_INTERRUPT_STATUS3));
    { let __old = ack; let __nv = (__old << (((1 as i32)) as u32)); ack = __nv; __nv };
    { let __old = ack; let __nv = (__old | (DP_INTR_MASK3)); ack = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((40 as i32)) as u32), ack);
 };
    (*(ctrl)).isr5 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32)) };
    { let __lp = ((&raw mut (*(ctrl)).isr5)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((36 as u64)))) as u32))); *__lp = __nv; __nv };
    ack = (((((((*(ctrl)).isr5) as u64)) & ((9 as u64)))) as u32);
    { let __old = ack; let __nv = (__old << (((1 as i32)) as u32)); ack = __nv; __nv };
    { let __old = ack; let __nv = (__old | ((((36 as u64)) as u32))); ack = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((52 as i32)) as u32), ack);
 };
    (*(ctrl)).isr6 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32)) };
    { let __lp = ((&raw mut (*(ctrl)).isr6)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1228 as u64)))) as u32))); *__lp = __nv; __nv };
    ack = (((((((*(ctrl)).isr6) as u64)) & ((307 as u64)))) as u32);
    { let __old = ack; let __nv = (__old << (((1 as i32)) as u32)); ack = __nv; __nv };
    { let __old = ack; let __nv = (__old | ((((1228 as u64)) as u32))); ack = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((56 as i32)) as u32), ack);
 };
}

// source line 1907
unsafe extern "C" fn dp_catalog_ctrl_phy_reset(mut ctrl: *mut dp_catalog_ctrl) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_phy_reset\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_ahb;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((20 as i32)) as u32), (((5 as i32)) as u32));
 };
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((20 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1926
unsafe extern "C" fn dp_catalog_ctrl_phy_lane_cfg(mut ctrl: *mut dp_catalog_ctrl, mut flipped: bool, mut ln_cnt: u8) {
    let mut info: u32 = (0 as u32);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut orientation: u8 = (((((1 as u64)) << (((!((!(flipped))))) as u32))) as u8);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_phy_lane_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_phy;
    { let __old = info; let __nv = (__old | (((((((ln_cnt) as i32)) & ((15 as i32)))) as u32))); info = __nv; __nv };
    { let __old = info; let __nv = (__old | (((((((((orientation) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); info = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Shared Info = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, info);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Shared Info = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, info);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((172 as i32)) as u32), info);
 };
}

// source line 1950
unsafe extern "C" fn dp_catalog_ctrl_update_vx_px(mut ctrl: *mut dp_catalog_ctrl, mut v_level: u8, mut p_level: u8, mut high: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut value0: u8 = 0 as u8;
    let mut value1: u8 = 0 as u8;
    let mut version: u32 = 0 as u32;
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hw: v=%d p=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((p_level) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hw: v=%d p=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((p_level) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    io_data = ((*(catalog)).io).dp_ahb;
    version = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
    if ((version) == ((((268566532 as i32)) as u32))) {
        if high {
            value0 = (*((((((((&raw const (vm_voltage_swing_hbr3_hbr2))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
            value1 = (*((((((((&raw const (vm_pre_emphasis_hbr3_hbr2))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
        } else {
            value0 = (*((((((((&raw const (vm_voltage_swing_hbr_rbr))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
            value1 = (*((((((((&raw const (vm_pre_emphasis_hbr_rbr))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
        }
    } else {
        value0 = (*((((((((&raw const (vm_voltage_swing))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
        value1 = (*((((((((&raw const (vm_pre_emphasis))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
    }
    io_data = ((*(catalog)).io).dp_ln_tx0;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), (((42 as i32)) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), (((32 as i32)) as u32));
 };
    io_data = ((*(catalog)).io).dp_ln_tx1;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), (((42 as i32)) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), (((32 as i32)) as u32));
 };
    { let __old = value0; let __nv = (__old | ((((32 as u64)) as u8))); value0 = __nv; __nv };
    { let __old = value1; let __nv = (__old | ((((32 as u64)) as u8))); value1 = __nv; __nv };
    if ((((((value0) as i32)) != ((255 as i32)))) && (((((value1) as i32)) != ((255 as i32))))) {
        io_data = ((*(catalog)).io).dp_ln_tx0;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), ((value0) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), ((value1) as u32));
 };
        io_data = ((*(catalog)).io).dp_ln_tx1;
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), ((value0) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), ((value1) as u32));
 };
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hw: vx_value=0x%x px_value=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value0) as i32), ((value1) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hw: vx_value=0x%x px_value=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value0) as i32), ((value1) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    } else {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid vx (0x%x=0x%x), px (0x%x=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((value0) as i32), ((p_level) as i32), ((value1) as i32));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid vx (0x%x=0x%x), px (0x%x=0x%x\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((value0) as i32), ((p_level) as i32), ((value1) as i32)) };
        }
    }
}

// source line 2015
unsafe extern "C" fn dp_catalog_ctrl_send_phy_pattern(mut ctrl: *mut dp_catalog_ctrl, mut pattern: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut value: u32 = (0 as u32);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_send_phy_pattern\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (0 as u32));
 };
    match ((pattern) as i128) {
        1 => '__kf_sw_1: {
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((1 as i32)) as u32));
 };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __old = value; let __nv = (__old & ((((!((65536 as i32)))) as u32))); value = __nv; __nv };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((84 as i32)) as u32), value);
 };
            { let __old = value; let __nv = (__old | ((((252 as i32)) as u32))); value = __nv; __nv };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((84 as i32)) as u32), value);
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((68 as i32)) as u32), (((2 as i32)) as u32));
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((16 as i32)) as u32));
 };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((32 as i32)) as u32));
 };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((64 as i32)) as u32));
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((192 as i32)) as u32), (((1041204192 as i32)) as u32));
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((196 as i32)) as u32), (((260301048 as i32)) as u32));
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((200 as i32)) as u32), (((63550 as i32)) as u32));
 };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            value = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
            { let __old = value; let __nv = (__old & ((((!((16 as u64)))) as u32))); value = __nv; __nv };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), value);
 };
            value = (((65536 as u64)) as u32);
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((84 as i32)) as u32), value);
 };
            { let __old = value; let __nv = (__old | ((((252 as i32)) as u32))); value = __nv; __nv };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((84 as i32)) as u32), value);
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((68 as i32)) as u32), (((2 as i32)) as u32));
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((16 as i32)) as u32));
 };
            value = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
            { let __old = value; let __nv = (__old | ((((1 as u64)) as u32))); value = __nv; __nv };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), value);
 };
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), (((1 as i32)) as u32));
 };
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32), (((8 as i32)) as u32));
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]No valid test pattern requested: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pattern);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]No valid test pattern requested: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pattern);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return;
        },
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 2086
unsafe extern "C" fn dp_catalog_ctrl_read_phy_pattern(mut ctrl: *mut dp_catalog_ctrl) -> u32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_read_phy_pattern\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as u32);
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    return { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((64 as i32)) as u32)) };
}

// source line 2103
unsafe extern "C" fn dp_catalog_ctrl_fec_config(mut ctrl: *mut dp_catalog_ctrl, mut enable: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut reg: u32 = 0 as u32;
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_fec_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
    if enable {
        { let __old = reg; let __nv = (__old | ((((62918656 as u64)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((25169920 as u64)))) as u32))); reg = __nv; __nv };
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), reg);
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 2136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_catalog_get_dp_core_version(mut dp_catalog: *mut dp_catalog) -> u32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(dp_catalog).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_get_dp_core_version\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as u32);
    }
    catalog = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    if ((*(catalog)).dp_core_version) != 0 {
        return (*(catalog)).dp_core_version;
    }
    io_data = ((*(catalog)).io).dp_ahb;
    return { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
}

// source line 2155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_catalog_get_dp_phy_version(mut dp_catalog: *mut dp_catalog) -> u32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(dp_catalog).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_get_dp_phy_version\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as u32);
    }
    catalog = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    if ((*(catalog)).dp_phy_version) != 0 {
        return (*(catalog)).dp_phy_version;
    }
    io_data = ((*(catalog)).io).dp_phy;
    (*(catalog)).dp_phy_version = (((((((({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32)) }) << (((24 as i32)) as u32))) | ((({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((8 as i32)) as u32)) }) << (((16 as i32)) as u32))))) | ((({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32)) }) << (((8 as i32)) as u32))))) | ({ (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) }));
    return (*(catalog)).dp_phy_version;
}

// source line 2178
unsafe extern "C" fn dp_catalog_reg_dump(mut dp_catalog: *mut dp_catalog, mut name: *mut u8, mut out_buf: *mut *mut u8, mut out_buf_len: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut parser: *mut dp_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_parser);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u32 = 0 as u32;
    let mut data: u32 = 0 as u32;
    let mut rowsize: u32 = 0 as u32;
    let mut addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ret = (0 as i32);
        if (!(!(dp_catalog).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_reg_dump\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        catalog = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
        parser = (*(catalog)).parser;
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, name);
        io_data = (((*(parser)).get_io).unwrap_unchecked())(parser, name);
        if (!(!(io_data).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]IO %s not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid, name);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]IO %s not found\n\0".as_ptr()) as *const u8), ((b"dp_catalog_reg_dump\0".as_ptr()) as *const u8), (*(get_current())).pid, name) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        buf = (*(io_data)).buf;
        len = ((*(io_data)).io).len;
        if (((!(!(buf).is_null()))) || ((!((len) != 0)))) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]no buffer available\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no buffer available\n\0".as_ptr()) as *const u8), ((b"dp_catalog_reg_dump\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((!((strcmp((((((&raw mut (*(catalog)).exe_mode)) as *mut u8)) as *const u8), ((b"hw\0".as_ptr()) as *const u8))) != 0))) || ((!((strcmp((((((&raw mut (*(catalog)).exe_mode)) as *mut u8)) as *const u8), ((b"all\0".as_ptr()) as *const u8))) != 0)))) {
            rowsize = (((4 as i32)) as u32);
            addr = ((*(io_data)).io).base;
            memset(((buf) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ({ let __a: u32 = len; let __b: u32 = rowsize; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                    data = readl_relaxed(((addr) as *const core::ffi::c_void));
                    memcpy((((buf).wrapping_offset((((rowsize).wrapping_mul(i))) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u32)) as *const core::ffi::c_void), (4u64));
                    { let __old = addr; let __nv = (((__old) as *mut u8).wrapping_offset((rowsize) as isize) as *mut core::ffi::c_void); addr = __nv; __nv };
                }
            }
        }
        (*(out_buf)) = buf;
        (*(out_buf_len)) = len;
    } // label: end
    if (ret) != 0 {
        (((*(parser)).clear_io_buf).unwrap_unchecked())(parser);
    }
    return ret;
    0 as i32
}

// source line 2239
unsafe extern "C" fn dp_catalog_ctrl_mst_config(mut ctrl: *mut dp_catalog_ctrl, mut enable: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut reg: u32 = 0 as u32;
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_mst_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (0 as u32)) };
    if enable {
        { let __old = reg; let __nv = (__old | ((((67109120 as i32)) as u32))); reg = __nv; __nv };
    } else {
        { let __old = reg; let __nv = (__old & ((((!((67109120 as i32)))) as u32))); reg = __nv; __nv };
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), reg);
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 2266
unsafe extern "C" fn dp_catalog_ctrl_trigger_act(mut ctrl: *mut dp_catalog_ctrl) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_trigger_act\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((1280 as i32)) as u32), (((1 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 2285
unsafe extern "C" fn dp_catalog_ctrl_read_act_complete_sts(mut ctrl: *mut dp_catalog_ctrl, mut sts: *mut bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut reg: u32 = 0 as u32;
    if (((!(!(ctrl).is_null()))) || ((!(!(sts).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_read_act_complete_sts\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    (*(sts)) = ((0 as i32)) != 0;
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((1280 as i32)) as u32)) };
    if (!((reg) != 0)) {
        (*(sts)) = ((1 as i32)) != 0;
    }
}

// source line 2309
unsafe extern "C" fn dp_catalog_ctrl_channel_alloc(mut ctrl: *mut dp_catalog_ctrl, mut ch: u32, mut ch_start_slot: u32, mut tot_slot_cnt: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut i: u32 = 0 as u32;
    let mut slot_reg_1: u32 = 0 as u32;
    let mut slot_reg_2: u32 = 0 as u32;
    let mut slot: u32 = 0 as u32;
    let mut reg_off: u32 = (0 as u32);
    let mut num_slots_per_reg: i32 = (32 as i32);
    if (((!(!(ctrl).is_null()))) || (((ch) >= ((((2 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input. ch %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input. ch %d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_channel_alloc\0".as_ptr()) as *const u8), (*(get_current())).pid, ch) };
        }
        return;
    }
    if ((((ch_start_slot) > ((((64 as i32)) as u32)))) || (((((ch_start_slot).wrapping_add(tot_slot_cnt))) > ((((64 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid slots start %d, tot %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch_start_slot, tot_slot_cnt);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid slots start %d, tot %d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_channel_alloc\0".as_ptr()) as *const u8), (*(get_current())).pid, ch_start_slot, tot_slot_cnt) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]ch %d, start_slot %d, tot_slot %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, ch_start_slot, tot_slot_cnt);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]ch %d, start_slot %d, tot_slot %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, ch_start_slot, tot_slot_cnt);
            } else {
                (0 as i32);
            }
        }
    }
    if ((ch) == ((((1 as i32)) as u32))) {
        reg_off = (((8 as i32)) as u32);
    }
    slot_reg_1 = (0 as u32);
    slot_reg_2 = (0 as u32);
    if (((ch_start_slot) != 0) && ((tot_slot_cnt) != 0)) {
        { let __old = ch_start_slot; let __nv = (__old).wrapping_sub(1); ch_start_slot = __nv; __old };
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (tot_slot_cnt))) { break '__kf_loop_1; }
                if ((ch_start_slot) < (((num_slots_per_reg) as u32))) {
                    { let __old = slot_reg_1; let __nv = (__old | ((((((1 as u64)) << ((ch_start_slot) as u32))) as u32))); slot_reg_1 = __nv; __nv };
                } else {
                    slot = ((ch_start_slot).wrapping_sub(((num_slots_per_reg) as u32)));
                    { let __old = slot_reg_2; let __nv = (__old | ((((((1 as u64)) << ((slot) as u32))) as u32))); slot_reg_2 = __nv; __nv };
                }
                { let __old = ch_start_slot; let __nv = (__old).wrapping_add(1); ch_start_slot = __nv; __old };
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]ch:%d slot_reg_1:%d, slot_reg_2:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, slot_reg_1, slot_reg_2);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]ch:%d slot_reg_1:%d, slot_reg_2:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, slot_reg_1, slot_reg_2);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1028 as i32)) as u32)).wrapping_add(reg_off)), slot_reg_1);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1032 as i32)) as u32)).wrapping_add(reg_off)), slot_reg_2);
 };
}

// source line 2363
unsafe extern "C" fn dp_catalog_ctrl_channel_dealloc(mut ctrl: *mut dp_catalog_ctrl, mut ch: u32, mut ch_start_slot: u32, mut tot_slot_cnt: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut i: u32 = 0 as u32;
    let mut slot_reg_1: u32 = 0 as u32;
    let mut slot_reg_2: u32 = 0 as u32;
    let mut slot: u32 = 0 as u32;
    let mut reg_off: u32 = (0 as u32);
    if (((!(!(ctrl).is_null()))) || (((ch) >= ((((2 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input. ch %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input. ch %d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_channel_dealloc\0".as_ptr()) as *const u8), (*(get_current())).pid, ch) };
        }
        return;
    }
    if ((((ch_start_slot) > ((((64 as i32)) as u32)))) || (((((ch_start_slot).wrapping_add(tot_slot_cnt))) > ((((64 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid slots start %d, tot %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch_start_slot, tot_slot_cnt);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid slots start %d, tot %d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_channel_dealloc\0".as_ptr()) as *const u8), (*(get_current())).pid, ch_start_slot, tot_slot_cnt) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dealloc ch %d, start_slot %d, tot_slot %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, ch_start_slot, tot_slot_cnt);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dealloc ch %d, start_slot %d, tot_slot %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, ch_start_slot, tot_slot_cnt);
            } else {
                (0 as i32);
            }
        }
    }
    if ((ch) == ((((1 as i32)) as u32))) {
        reg_off = (((8 as i32)) as u32);
    }
    slot_reg_1 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((1028 as i32)) as u32)).wrapping_add(reg_off))) };
    slot_reg_2 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((1032 as i32)) as u32)).wrapping_add(reg_off))) };
    ch_start_slot = ((ch_start_slot).wrapping_sub((((1 as i32)) as u32)));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (tot_slot_cnt))) { break '__kf_loop_1; }
            if ((ch_start_slot) < ((((33 as i32)) as u32))) {
                { let __old = slot_reg_1; let __nv = (__old & ((((!((((1 as u64)) << ((ch_start_slot) as u32))))) as u32))); slot_reg_1 = __nv; __nv };
            } else {
                slot = ((ch_start_slot).wrapping_sub((((33 as i32)) as u32)));
                { let __old = slot_reg_2; let __nv = (__old & ((((!((((1 as u64)) << ((slot) as u32))))) as u32))); slot_reg_2 = __nv; __nv };
            }
            { let __old = ch_start_slot; let __nv = (__old).wrapping_add(1); ch_start_slot = __nv; __old };
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dealloc ch:%d slot_reg_1:%d, slot_reg_2:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, slot_reg_1, slot_reg_2);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dealloc ch:%d slot_reg_1:%d, slot_reg_2:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, slot_reg_1, slot_reg_2);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1028 as i32)) as u32)).wrapping_add(reg_off)), slot_reg_1);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1032 as i32)) as u32)).wrapping_add(reg_off)), slot_reg_2);
 };
}

// source line 2414
unsafe extern "C" fn dp_catalog_ctrl_update_rg(mut ctrl: *mut dp_catalog_ctrl, mut ch: u32, mut x_int: u32, mut y_frac_enum: u32) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut rg: u32 = 0 as u32;
    let mut reg_off: u32 = (0 as u32);
    if (((!(!(ctrl).is_null()))) || (((ch) >= ((((2 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input. ch %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input. ch %d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_rg\0".as_ptr()) as *const u8), (*(get_current())).pid, ch) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    rg = y_frac_enum;
    { let __old = rg; let __nv = (__old | (((x_int) << (((16 as i32)) as u32)))); rg = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]ch: %d x_int:%d y_frac_enum:%d rg:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, x_int, y_frac_enum, rg);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]ch: %d x_int:%d y_frac_enum:%d rg:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ch, x_int, y_frac_enum, rg);
            } else {
                (0 as i32);
            }
        }
    }
    if ((ch) == ((((1 as i32)) as u32))) {
        reg_off = (((4 as i32)) as u32);
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((1272 as i32)) as u32)).wrapping_add(reg_off)), rg);
 };
}

// source line 2442
unsafe extern "C" fn dp_catalog_ctrl_mainlink_levels(mut ctrl: *mut dp_catalog_ctrl, mut lane_cnt: u8) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut mainlink_levels: u32 = 0 as u32;
    let mut safe_to_exit_level: u32 = (((14 as i32)) as u32);
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    match ((((lane_cnt) as i32)) as i128) {
        1 => '__kf_sw_1: {
            safe_to_exit_level = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            safe_to_exit_level = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            safe_to_exit_level = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]setting the default safe_to_exit_level = %u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, safe_to_exit_level);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]setting the default safe_to_exit_level = %u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, safe_to_exit_level);
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    mainlink_levels = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((68 as i32)) as u32)) };
    { let __old = mainlink_levels; let __nv = (__old & ((((4064 as i32)) as u32))); mainlink_levels = __nv; __nv };
    { let __old = mainlink_levels; let __nv = (__old | (safe_to_exit_level)); mainlink_levels = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mainlink_level = 0x%x, safe_to_exit_level = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mainlink_levels, safe_to_exit_level);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mainlink_level = 0x%x, safe_to_exit_level = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mainlink_levels, safe_to_exit_level);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((68 as i32)) as u32), mainlink_levels);
 };
}

// source line 2481
unsafe extern "C" fn dp_catalog_panel_timing_cfg(mut panel: *mut dp_catalog_panel) -> i32 {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut offset: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    '__lbl_end: {
        offset = (0 as u32);
        if (!(!(panel).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_timing_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_timing_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
            }
            break '__lbl_end;
        }
        catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
        io_data = ((*(catalog)).io).dp_link;
        if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
            offset = (((1024 as i32)) as u32);
        }
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((28 as i32)) as u32)).wrapping_add(offset)), (*(panel)).total);
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((32 as i32)) as u32)).wrapping_add(offset)), (*(panel)).sync_start);
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((36 as i32)) as u32)).wrapping_add(offset)), (*(panel)).width_blanking);
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((40 as i32)) as u32)).wrapping_add(offset)), (*(panel)).dp_active);
 };
        if (((*(panel)).stream_id) == ((0 as u32))) {
            io_data = ((*(catalog)).io).dp_p0;
        } else {
            io_data = ((*(catalog)).io).dp_p1;
        }
        reg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((20 as i32)) as u32)) };
        if (*(panel)).widebus_en {
            { let __old = reg; let __nv = (__old | ((((16 as u64)) as u32))); reg = __nv; __nv };
        } else {
            { let __old = reg; let __nv = (__old & ((((!((16 as u64)))) as u32))); reg = __nv; __nv };
        }
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((20 as i32)) as u32), reg);
 };
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 2525
unsafe extern "C" fn dp_catalog_hpd_set_edp_mode(mut hpd: *mut dp_catalog_hpd, mut is_edp: bool) {
    if (!(!(hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_hpd_set_edp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    (*(hpd)).is_edp = is_edp;
}

// source line 2535
unsafe extern "C" fn dp_catalog_hpd_config_hpd(mut hpd: *mut dp_catalog_hpd, mut en: bool) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_hpd_config_hpd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_aux;
    if en {
        let mut reftimer: u32 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((24 as i32)) as u32)) };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((8 as i32)) as u32), (((15 as i32)) as u32));
 };
        if (*(hpd)).is_edp {
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), (((2 as i32)) as u32));
 };
        } else {
            { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32), (((10 as i32)) as u32));
 };
        }
        { let __old = reftimer; let __nv = (__old | ((((65536 as u64)) as u32))); reftimer = __nv; __nv };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((24 as i32)) as u32), reftimer);
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((28 as i32)) as u32), (((65536250 as i32)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((32 as i32)) as u32), (((32770000 as i32)) as u32));
 };
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), (((1 as i32)) as u32));
 };
    } else {
        { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (0 as u32), (0 as u32));
 };
    }
}

// source line 2578
unsafe extern "C" fn dp_catalog_hpd_get_interrupt(mut hpd: *mut dp_catalog_hpd) -> u32 {
    let mut isr: u32 = (0 as u32);
    let mut isr_mask: u32 = (0 as u32);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_hpd_get_interrupt\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return isr;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_aux;
    isr = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((4 as i32)) as u32)) };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((8 as i32)) as u32), ((isr) & ((((15 as i32)) as u32))));
 };
    isr_mask = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((12 as i32)) as u32)) };
    return ((isr) & (isr_mask));
}

// source line 2600
unsafe extern "C" fn dp_catalog_hpd_wait_for_edp_panel_ready(mut hpd: *mut dp_catalog_hpd) -> bool {
    let mut reg: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut success: bool = ((1 as i32)) != 0;
    let mut poll_sleep_us: u32 = (((2000 as i32)) as u32);
    let mut pll_timeout_us: u32 = (((1000000 as i32)) as u32);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    base = ((*(((*(catalog)).io).dp_aux)).io).base;
    reg = (((4 as i32)) as u32);
    if ({ let mut __timeout_us: u64 = ((pll_timeout_us) as u64);
let mut __left_ns: i64 = ((((__timeout_us).wrapping_mul((((1000 as i64)) as u64)))) as i64);
let mut __delay_us: u64 = ((poll_sleep_us) as u64);
let mut __delay_ns: u64 = ((__delay_us).wrapping_mul((((1000 as i64)) as u64)));
let mut ___ret: i32 = 0 as i32;
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((__left_ns) < ((0 as i64)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        state = readl((((((base) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((((((state) as u64)) & ((1073741824 as u64)))) > ((0 as u64))) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__delay_us) != 0 {
            udelay(__delay_us);
            if (__timeout_us) != 0 {
                { let __old = __left_ns; let __nv = __old.wrapping_sub(((__delay_ns) as i64)); __left_ns = __nv; __nv };
            }
        }
        cpu_relax();
        if (__timeout_us) != 0 {
            { let __old = __left_ns; let __nv = (__old).wrapping_sub(1); __left_ns = __nv; __old };
        }
    }
}
___ret }) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]DP_HPD_STATE_STATUS CONNECTED bit is still low, status=%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, state);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DP_HPD_STATE_STATUS CONNECTED bit is still low, status=%x\n\0".as_ptr()) as *const u8), ((b"dp_catalog_hpd_wait_for_edp_panel_ready\0".as_ptr()) as *const u8), (*(get_current())).pid, state) };
        }
        success = ((0 as i32)) != 0;
    }
    return success;
}

// source line 2626
unsafe extern "C" fn dp_catalog_audio_init(mut audio: *mut dp_catalog_audio) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    static mut sdp_map: [[u32; 3]; 5] = unsafe { { let mut __init: [[u32; 3]; 5] = core::mem::zeroed();
__init[0][0] = (((576 as i32)) as u32);
__init[0][1] = (((580 as i32)) as u32);
__init[0][2] = (((580 as i32)) as u32);
__init[1][0] = (((560 as i32)) as u32);
__init[1][1] = (((564 as i32)) as u32);
__init[1][2] = (((564 as i32)) as u32);
__init[2][0] = (((680 as i32)) as u32);
__init[2][1] = (((684 as i32)) as u32);
__init[2][2] = (((684 as i32)) as u32);
__init[3][0] = (((632 as i32)) as u32);
__init[3][1] = (((636 as i32)) as u32);
__init[3][2] = (((636 as i32)) as u32);
__init[4][0] = (((656 as i32)) as u32);
__init[4][1] = (((660 as i32)) as u32);
__init[4][2] = (((660 as i32)) as u32);
__init } };
    if (!(!(audio).is_null())) {
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((368 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    (*(catalog)).audio_map = (((&raw mut (sdp_map))) as *mut [u32; 3]);
}

// source line 2665
unsafe extern "C" fn dp_catalog_audio_config_sdp(mut audio: *mut dp_catalog_audio) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut sdp_cfg: u32 = (0 as u32);
    let mut sdp_cfg_off: u32 = (0 as u32);
    let mut sdp_cfg2: u32 = (0 as u32);
    let mut sdp_cfg2_off: u32 = (0 as u32);
    if (!(!(audio).is_null())) {
        return;
    }
    if (((*(audio)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(audio)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_audio_config_sdp\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(audio)).stream_id) };
        }
        return;
    }
    if (((*(audio)).stream_id) == ((((1 as i32)) as u32))) {
        sdp_cfg_off = (((696 as i32)) as u32);
        sdp_cfg2_off = (((696 as i32)) as u32);
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((368 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    sdp_cfg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off))) };
    { let __old = sdp_cfg; let __nv = (__old | ((((2 as u64)) as u32))); sdp_cfg = __nv; __nv };
    { let __old = sdp_cfg; let __nv = (__old | ((((4 as u64)) as u32))); sdp_cfg = __nv; __nv };
    { let __old = sdp_cfg; let __nv = (__old | ((((32 as u64)) as u32))); sdp_cfg = __nv; __nv };
    { let __old = sdp_cfg; let __nv = (__old | ((((64 as u64)) as u32))); sdp_cfg = __nv; __nv };
    { let __old = sdp_cfg; let __nv = (__old | ((((1048576 as u64)) as u32))); sdp_cfg = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]sdp_cfg = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sdp_cfg);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sdp_cfg = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sdp_cfg);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off)), sdp_cfg);
 };
    sdp_cfg2 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg_off))) };
    { let __old = sdp_cfg2; let __nv = (__old & ((((!((1 as u64)))) as u32))); sdp_cfg2 = __nv; __nv };
    { let __old = sdp_cfg2; let __nv = (__old & ((((!((2 as u64)))) as u32))); sdp_cfg2 = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]sdp_cfg2 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sdp_cfg2);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sdp_cfg2 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sdp_cfg2);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg_off)), sdp_cfg2);
 };
}

// source line 2714
unsafe extern "C" fn dp_catalog_audio_get_header(mut audio: *mut dp_catalog_audio) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut sdp_map: *mut [u32; 3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [u32; 3]);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut sdp: u32 = 0 as u32;
    let mut header: u32 = 0 as u32;
    if (!(!(audio).is_null())) {
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((368 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    sdp_map = (*(catalog)).audio_map;
    sdp = (*(audio)).sdp_type;
    header = (*(audio)).sdp_header;
    (*(audio)).data = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (*(((((sdp_map).wrapping_offset((sdp) as isize))) as *mut u32)).wrapping_offset((header) as isize))) };
}

// source line 2735
unsafe extern "C" fn dp_catalog_audio_set_header(mut audio: *mut dp_catalog_audio) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut sdp_map: *mut [u32; 3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [u32; 3]);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut sdp: u32 = 0 as u32;
    let mut header: u32 = 0 as u32;
    let mut data: u32 = 0 as u32;
    if (!(!(audio).is_null())) {
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((368 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    sdp_map = (*(catalog)).audio_map;
    sdp = (*(audio)).sdp_type;
    header = (*(audio)).sdp_header;
    data = (*(audio)).data;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (*(((((sdp_map).wrapping_offset((sdp) as isize))) as *mut u32)).wrapping_offset((header) as isize)), data);
 };
}

// source line 2758
unsafe extern "C" fn dp_catalog_audio_config_acr(mut audio: *mut dp_catalog_audio) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut acr_ctrl: u32 = 0 as u32;
    let mut select: u32 = 0 as u32;
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((368 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    select = (*(audio)).data;
    io_data = ((*(catalog)).io).dp_link;
    acr_ctrl = ((((((((((((select) << (((4 as i32)) as u32))) as u64)) | ((2147483648 as u64)))) | ((256 as u64)))) | ((16384 as u64)))) as u32);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]select = 0x%x, acr_ctrl = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, select, acr_ctrl);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]select = 0x%x, acr_ctrl = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, select, acr_ctrl);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((528 as i32)) as u32), acr_ctrl);
 };
}

// source line 2776
unsafe extern "C" fn dp_catalog_audio_enable(mut audio: *mut dp_catalog_audio) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut enable: bool = false;
    let mut audio_ctrl: u32 = 0 as u32;
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((368 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    enable = (!((!(((*(audio)).data) != 0))));
    audio_ctrl = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((512 as i32)) as u32)) };
    if enable {
        { let __old = audio_ctrl; let __nv = (__old | ((((1 as u64)) as u32))); audio_ctrl = __nv; __nv };
    } else {
        { let __old = audio_ctrl; let __nv = (__old & ((((!((1 as u64)))) as u32))); audio_ctrl = __nv; __nv };
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp_audio_cfg = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, audio_ctrl);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp_audio_cfg = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, audio_ctrl);
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((512 as i32)) as u32), audio_ctrl);
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 2802
unsafe extern "C" fn dp_catalog_config_spd_header(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut value: u32 = 0 as u32;
    let mut new_value: u32 = 0 as u32;
    let mut offset: u32 = (0 as u32);
    let mut parity_byte: u8 = 0 as u8;
    if (((!(!(panel).is_null()))) || ((((*(panel)).stream_id) >= ((((2 as i32)) as u32))))) {
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        offset = (((400 as i32)) as u32);
    }
    value = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((808 as i32)) as u32)).wrapping_add(offset))) };
    new_value = (((131 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((808 as i32)) as u32)).wrapping_add(offset)), value);
 };
    value = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((812 as i32)) as u32)).wrapping_add(offset))) };
    new_value = (((27 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((new_value) | (((((((parity_byte) as i32)) << (((8 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((812 as i32)) as u32)).wrapping_add(offset)), value);
 };
    value = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((812 as i32)) as u32)).wrapping_add(offset))) };
    new_value = (((72 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, new_value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, new_value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((812 as i32)) as u32)).wrapping_add(offset)), value);
 };
}

// source line 2852
unsafe extern "C" fn dp_catalog_panel_config_spd(mut panel: *mut dp_catalog_panel) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut spd_cfg: u32 = (0 as u32);
    let mut spd_cfg2: u32 = (0 as u32);
    let mut vendor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut product: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut offset: u32 = (0 as u32);
    let mut sdp_cfg_off: u32 = (0 as u32);
    let mut sdp_cfg2_off: u32 = (0 as u32);
    let mut device_type: u32 = (0 as u32);
    if (((!(!(panel).is_null()))) || ((((*(panel)).stream_id) >= ((((2 as i32)) as u32))))) {
        return;
    }
    catalog = { let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) } };
    io_data = ((*(catalog)).io).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        offset = (((400 as i32)) as u32);
    }
    dp_catalog_config_spd_header(panel);
    vendor = (*(panel)).spd_vendor_name;
    product = (*(panel)).spd_product_description;
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((816 as i32)) as u32)).wrapping_add(offset)), (((((((((((((*(vendor).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) | ((((((((*(vendor).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(vendor).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*(vendor).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((24 as i32)) as u32))))) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((820 as i32)) as u32)).wrapping_add(offset)), (((((((((((((*(vendor).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((127 as i32)))) | ((((((((*(vendor).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(vendor).wrapping_offset(((6 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*(vendor).wrapping_offset(((7 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((24 as i32)) as u32))))) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((824 as i32)) as u32)).wrapping_add(offset)), (((((((((((((*(product).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) | ((((((((*(product).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((24 as i32)) as u32))))) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((828 as i32)) as u32)).wrapping_add(offset)), (((((((((((((*(product).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((127 as i32)))) | ((((((((*(product).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((6 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((7 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((24 as i32)) as u32))))) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((832 as i32)) as u32)).wrapping_add(offset)), (((((((((((((*(product).wrapping_offset(((8 as i32)) as isize))) as i32)) & ((127 as i32)))) | ((((((((*(product).wrapping_offset(((9 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((10 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((24 as i32)) as u32))))) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((836 as i32)) as u32)).wrapping_add(offset)), (((((((((((((*(product).wrapping_offset(((12 as i32)) as isize))) as i32)) & ((127 as i32)))) | ((((((((*(product).wrapping_offset(((13 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((14 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((16 as i32)) as u32))))) | ((((((((*(product).wrapping_offset(((15 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((24 as i32)) as u32))))) as u32));
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((840 as i32)) as u32)).wrapping_add(offset)), device_type);
 };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((844 as i32)) as u32)).wrapping_add(offset)), (0 as u32));
 };
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        sdp_cfg_off = (((696 as i32)) as u32);
        sdp_cfg2_off = (((696 as i32)) as u32);
    }
    spd_cfg = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off))) };
    { let __old = spd_cfg; let __nv = (__old | ((((262144 as u64)) as u32))); spd_cfg = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((552 as i32)) as u32)).wrapping_add(sdp_cfg_off)), spd_cfg);
 };
    spd_cfg2 = { (((*(catalog)).read).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off))) };
    { let __old = spd_cfg2; let __nv = (__old | ((((131072 as u64)) as u32))); spd_cfg2 = __nv; __nv };
    { (((*(catalog)).write).unwrap_unchecked())(catalog, io_data, (((((556 as i32)) as u32)).wrapping_add(sdp_cfg2_off)), spd_cfg2);
 };
    dp_catalog_panel_sdp_update(panel);
}

// source line 2947
unsafe extern "C" fn dp_catalog_get_io_buf(mut catalog: *mut dp_catalog_private) {
    let mut parser: *mut dp_parser = (*(catalog)).parser;
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_ahb\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_aux\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_link\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_p0\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_phy\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_ln_tx0\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_ln_tx1\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_pll\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"usb3_dp_com\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_mmss_cc\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"hdcp_physical\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_p1\0".as_ptr()) as *mut u8));
    }
    {
        (((*(parser)).get_io_buf).unwrap_unchecked())(parser, ((b"dp_tcsr\0".as_ptr()) as *mut u8));
    }
}

// source line 2966
unsafe extern "C" fn dp_catalog_get_io(mut catalog: *mut dp_catalog_private) {
    let mut parser: *mut dp_parser = (*(catalog)).parser;
    {
        ((*(catalog)).io).dp_ahb = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_ahb\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_aux = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_aux\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_link = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_link\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_p0 = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_p0\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_phy = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_phy\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_ln_tx0 = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_ln_tx0\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_ln_tx1 = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_ln_tx1\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_pll = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_pll\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).usb3_dp_com = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"usb3_dp_com\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_mmss_cc = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_mmss_cc\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).hdcp_physical = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"hdcp_physical\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_p1 = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_p1\0".as_ptr()) as *mut u8));
    }
    {
        ((*(catalog)).io).dp_tcsr = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_tcsr\0".as_ptr()) as *mut u8));
    }
}

// source line 2985
unsafe extern "C" fn dp_catalog_set_exe_mode(mut dp_catalog: *mut dp_catalog, mut mode: *mut u8) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    if (!(!(dp_catalog).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_set_exe_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    sized_strscpy((((&raw mut (*(catalog)).exe_mode)) as *mut u8), ((mode) as *const u8), (4 as u64));
    if (!((strcmp((((((&raw mut (*(catalog)).exe_mode)) as *mut u8)) as *const u8), ((b"hw\0".as_ptr()) as *const u8))) != 0)) {
        (((*((*(catalog)).parser)).clear_io_buf).unwrap_unchecked())((*(catalog)).parser);
    } else {
        dp_catalog_get_io_buf(catalog);
    }
    if (((!((strcmp((((((&raw mut (*(catalog)).exe_mode)) as *mut u8)) as *const u8), ((b"hw\0".as_ptr()) as *const u8))) != 0))) || ((!((strcmp((((((&raw mut (*(catalog)).exe_mode)) as *mut u8)) as *const u8), ((b"all\0".as_ptr()) as *const u8))) != 0)))) {
        (*(catalog)).read = Some(dp_read_hw);
        (*(catalog)).write = Some(dp_write_hw);
        (*((*(dp_catalog)).sub)).read = Some(dp_read_sub_hw);
        (*((*(dp_catalog)).sub)).write = Some(dp_write_sub_hw);
    } else {
        (*(catalog)).read = Some(dp_read_sw);
        (*(catalog)).write = Some(dp_write_sw);
        (*((*(dp_catalog)).sub)).read = Some(dp_read_sub_sw);
        (*((*(dp_catalog)).sub)).write = Some(dp_write_sub_sw);
    }
}

// source line 3020
unsafe extern "C" fn dp_catalog_init(mut dev: *mut device, mut dp_catalog: *mut dp_catalog, mut parser: *mut dp_parser) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    '__lbl_end: {
        rc = (0 as i32);
        catalog = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
        match ((((*(parser)).hw_cfg).phy_version) as i128) {
            1056 | 1536 | 2048 => '__kf_sw_1: {
                (*(dp_catalog)).sub = dp_catalog_get_v420(dev, dp_catalog, (((&raw mut (*(catalog)).io)) as *mut dp_catalog_io));
                break '__kf_sw_1;
            },
            512 => '__kf_sw_1: {
                (*(dp_catalog)).sub = dp_catalog_get_v200(dev, dp_catalog, (((&raw mut (*(catalog)).io)) as *mut dp_catalog_io));
                break '__kf_sw_1;
            },
            1280 => '__kf_sw_1: {
                (*(dp_catalog)).sub = dp_catalog_get_v500(dev, dp_catalog, (((&raw mut (*(catalog)).io)) as *mut dp_catalog_io));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_end;
            },
        }
        if __kforge_is_err((((*(dp_catalog)).sub) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(dp_catalog)).sub) as *const core::ffi::c_void))) as i32);
            (*(dp_catalog)).sub = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_sub);
        } else {
            (*((*(dp_catalog)).sub)).read = Some(dp_read_sub_hw);
            (*((*(dp_catalog)).sub)).write = Some(dp_write_sub_hw);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_catalog_put(mut dp_catalog: *mut dp_catalog) {
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    if (!(!(dp_catalog).is_null())) {
        return;
    }
    catalog = { {
}
(((((((dp_catalog) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private) };
    if ((!((*(dp_catalog)).sub).is_null()) && (((*((*(dp_catalog)).sub)).put).is_some())) {
        (((*((*(dp_catalog)).sub)).put).unwrap_unchecked())(dp_catalog);
    }
    (((*((*(catalog)).parser)).clear_io_buf).unwrap_unchecked())((*(catalog)).parser);
    devm_kfree((*(catalog)).dev, ((catalog) as *const core::ffi::c_void));
}

// source line 3074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_catalog_get(mut dev: *mut device, mut parser: *mut dp_parser) -> *mut dp_catalog {
    let mut rc: i32 = 0 as i32;
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    let mut catalog: *mut dp_catalog_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private);
    let mut aux: dp_catalog_aux = core::mem::zeroed::<dp_catalog_aux>();
    let mut ctrl: dp_catalog_ctrl = core::mem::zeroed::<dp_catalog_ctrl>();
    let mut hpd: dp_catalog_hpd = core::mem::zeroed::<dp_catalog_hpd>();
    let mut audio: dp_catalog_audio = core::mem::zeroed::<dp_catalog_audio>();
    let mut panel: dp_catalog_panel = core::mem::zeroed::<dp_catalog_panel>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        aux = { let mut __init: dp_catalog_aux = core::mem::zeroed();
__init.read_data = Some(dp_catalog_aux_read_data);
__init.write_data = Some(dp_catalog_aux_write_data);
__init.write_trans = Some(dp_catalog_aux_write_trans);
__init.clear_trans = Some(dp_catalog_aux_clear_trans);
__init.reset = Some(dp_catalog_aux_reset);
__init.update_aux_cfg = Some(dp_catalog_aux_update_cfg);
__init.enable = Some(dp_catalog_aux_enable);
__init.setup = Some(dp_catalog_aux_setup);
__init.get_irq = Some(dp_catalog_aux_get_irq);
__init.clear_hw_interrupts = Some(dp_catalog_aux_clear_hw_interrupts);
__init };
        ctrl = { let mut __init: dp_catalog_ctrl = core::mem::zeroed();
__init.state_ctrl = Some(dp_catalog_ctrl_state_ctrl);
__init.config_ctrl = Some(dp_catalog_ctrl_config_ctrl);
__init.lane_mapping = Some(dp_catalog_ctrl_lane_mapping);
__init.lane_pnswap = Some(dp_catalog_ctrl_lane_pnswap);
__init.mainlink_ctrl = Some(dp_catalog_ctrl_mainlink_ctrl);
__init.set_pattern = Some(dp_catalog_ctrl_set_pattern);
__init.reset = Some(dp_catalog_ctrl_reset);
__init.usb_reset = Some(dp_catalog_ctrl_usb_reset);
__init.mainlink_ready = Some(dp_catalog_ctrl_mainlink_ready);
__init.enable_irq = Some(dp_catalog_ctrl_enable_irq);
__init.phy_reset = Some(dp_catalog_ctrl_phy_reset);
__init.phy_lane_cfg = Some(dp_catalog_ctrl_phy_lane_cfg);
__init.update_vx_px = Some(dp_catalog_ctrl_update_vx_px);
__init.get_interrupt = Some(dp_catalog_ctrl_get_interrupt);
__init.read_hdcp_status = Some(dp_catalog_ctrl_read_hdcp_status);
__init.send_phy_pattern = Some(dp_catalog_ctrl_send_phy_pattern);
__init.read_phy_pattern = Some(dp_catalog_ctrl_read_phy_pattern);
__init.mst_config = Some(dp_catalog_ctrl_mst_config);
__init.trigger_act = Some(dp_catalog_ctrl_trigger_act);
__init.read_act_complete_sts = Some(dp_catalog_ctrl_read_act_complete_sts);
__init.channel_alloc = Some(dp_catalog_ctrl_channel_alloc);
__init.update_rg = Some(dp_catalog_ctrl_update_rg);
__init.channel_dealloc = Some(dp_catalog_ctrl_channel_dealloc);
__init.fec_config = Some(dp_catalog_ctrl_fec_config);
__init.mainlink_levels = Some(dp_catalog_ctrl_mainlink_levels);
__init.late_phy_init = Some(dp_catalog_ctrl_late_phy_init);
__init.setup_misr = Some(dp_catalog_ctrl_setup_misr);
__init.read_misr = Some(dp_catalog_ctrl_read_misr);
__init };
        hpd = { let mut __init: dp_catalog_hpd = core::mem::zeroed();
__init.config_hpd = Some(dp_catalog_hpd_config_hpd);
__init.get_interrupt = Some(dp_catalog_hpd_get_interrupt);
__init.wait_for_edp_panel_ready = Some(dp_catalog_hpd_wait_for_edp_panel_ready);
__init.set_edp_mode = Some(dp_catalog_hpd_set_edp_mode);
__init };
        audio = { let mut __init: dp_catalog_audio = core::mem::zeroed();
__init.init = Some(dp_catalog_audio_init);
__init.config_acr = Some(dp_catalog_audio_config_acr);
__init.enable = Some(dp_catalog_audio_enable);
__init.config_sdp = Some(dp_catalog_audio_config_sdp);
__init.set_header = Some(dp_catalog_audio_set_header);
__init.get_header = Some(dp_catalog_audio_get_header);
__init };
        panel = { let mut __init: dp_catalog_panel = core::mem::zeroed();
__init.timing_cfg = Some(dp_catalog_panel_timing_cfg);
__init.config_hdr = Some(dp_catalog_panel_config_hdr);
__init.config_sdp = Some(dp_catalog_panel_config_sdp);
__init.tpg_config = Some(dp_catalog_panel_tpg_cfg);
__init.config_spd = Some(dp_catalog_panel_config_spd);
__init.config_misc = Some(dp_catalog_panel_config_misc);
__init.set_colorspace = Some(dp_catalog_panel_set_colorspace);
__init.config_msa = Some(dp_catalog_panel_config_msa);
__init.update_transfer_unit = Some(dp_catalog_panel_update_transfer_unit);
__init.config_ctrl = Some(dp_catalog_panel_config_ctrl);
__init.config_dto = Some(dp_catalog_panel_config_dto);
__init.dsc_cfg = Some(dp_catalog_panel_dsc_cfg);
__init.pps_flush = Some(dp_catalog_panel_pps_flush);
__init.dhdr_flush = Some(dp_catalog_panel_dhdr_flush);
__init.dhdr_busy = Some(dp_catalog_panel_dhdr_busy);
__init.get_src_crc = Some(dp_catalog_panel_get_src_crc);
__init };
        if (((!(!(dev).is_null()))) || ((!(!(parser).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        catalog = ((devm_kzalloc(dev, (1384u64), (3264 as u32))) as *mut dp_catalog_private);
        if (!(!(catalog).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(catalog)).dev = dev;
        (*(catalog)).parser = parser;
        (*(catalog)).read = Some(dp_read_hw);
        (*(catalog)).write = Some(dp_write_hw);
        dp_catalog_get_io(catalog);
        sized_strscpy((((&raw mut (*(catalog)).exe_mode)) as *mut u8), ((b"hw\0".as_ptr()) as *const u8), (4 as u64));
        if (*(parser)).valid_lt_params {
            (ctrl).swing_hbr2_3 = (*(parser)).swing_hbr2_3;
            (ctrl).pre_emp_hbr2_3 = (*(parser)).pre_emp_hbr2_3;
            (ctrl).swing_hbr_rbr = (*(parser)).swing_hbr_rbr;
            (ctrl).pre_emp_hbr_rbr = (*(parser)).pre_emp_hbr_rbr;
            (ctrl).valid_lt_params = ((1 as i32)) != 0;
        } else {
            (ctrl).swing_hbr2_3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (ctrl).pre_emp_hbr2_3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (ctrl).swing_hbr_rbr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (ctrl).pre_emp_hbr_rbr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (ctrl).valid_lt_params = ((0 as i32)) != 0;
        }
        dp_catalog = (((&raw mut (*(catalog)).dp_catalog)) as *mut dp_catalog);
        (*(dp_catalog)).parser = parser;
        (*(dp_catalog)).aux = aux;
        (*(dp_catalog)).ctrl = ctrl;
        (*(dp_catalog)).hpd = hpd;
        (*(dp_catalog)).audio = audio;
        (*(dp_catalog)).panel = panel;
        rc = dp_catalog_init(dev, dp_catalog, parser);
        if (rc) != 0 {
            dp_catalog_put(dp_catalog);
            break '__lbl_error;
        }
        (*(dp_catalog)).set_exe_mode = Some(dp_catalog_set_exe_mode);
        (*(dp_catalog)).get_reg_dump = Some(dp_catalog_reg_dump);
        return dp_catalog;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_catalog);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog)
}

