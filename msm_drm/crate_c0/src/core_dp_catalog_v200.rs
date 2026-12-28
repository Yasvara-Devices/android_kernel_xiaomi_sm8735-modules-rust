// ===========================================================================
// LAYER 1: Module Core Logic — dp_catalog_v200
// Source: qcom/opensource/display-drivers/msm/dp/dp_catalog_v200.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
unsafe extern "C" fn dp_catalog_aux_clear_hw_int_v200(mut aux: *mut dp_catalog_aux) {
    let mut catalog: *mut dp_catalog_private_v200 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v200);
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_clear_hw_int_v200\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v200) } };
    io_data = (*((*(catalog)).io)).dp_phy;
    data = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (((188 as i32)) as u32)) };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((76 as i32)) as u32), (((31 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((76 as i32)) as u32), (((159 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((76 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 61
unsafe extern "C" fn dp_catalog_aux_setup_v200(mut aux: *mut dp_catalog_aux, mut cfg: *mut dp_aux_cfg) {
    let mut catalog: *mut dp_catalog_private_v200 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v200);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut i: i32 = (0 as i32);
    let mut sw_reset: i32 = (0 as i32);
    if (((!(!(aux).is_null()))) || ((!(!(cfg).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_setup_v200\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v200) } };
    io_data = (*((*(catalog)).io)).dp_ahb;
    sw_reset = (({ ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (((16 as i32)) as u32)) }) as i32);
    { let __old = sw_reset; let __nv = (__old | ((((1 as u64)) as i32))); sw_reset = __nv; __nv };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((16 as i32)) as u32), ((sw_reset) as u32));
 };
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    { let __old = sw_reset; let __nv = (__old & ((((!((1 as u64)))) as i32))); sw_reset = __nv; __nv };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((16 as i32)) as u32), ((sw_reset) as u32));
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), (((4 as i32)) as u32));
 };
    udelay((((1000 as i32)) as u64));
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    io_data = (*((*(catalog)).io)).dp_tcsr;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((76 as i32)) as u32), (((1 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    io_data = (*((*(catalog)).io)).dp_phy;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((24 as i32)) as u32), (((60 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((24 as i32)) as u32), (((61 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    io_data = (*((*(catalog)).io)).dp_phy;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, ((*(cfg).wrapping_offset((i) as isize))).offset, (*((((&raw mut ((*(cfg).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((*(cfg).wrapping_offset((i) as isize))).current_index) as isize)));
 };
        }
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((72 as i32)) as u32), (((31 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 109
unsafe extern "C" fn dp_catalog_panel_config_msa_v200(mut panel: *mut dp_catalog_panel, mut rate: u32, mut stream_rate_khz: u32) {
    let mut pixel_m: u32 = 0 as u32;
    let mut pixel_n: u32 = 0 as u32;
    let mut mvid: u32 = 0 as u32;
    let mut nvid: u32 = 0 as u32;
    let mut nvid_fixed: u32 = (((32768 as i32)) as u32);
    let mut link_rate_hbr2: u32 = (((540000 as i32)) as u32);
    let mut link_rate_hbr3: u32 = (((810000 as i32)) as u32);
    let mut catalog: *mut dp_catalog_private_v200 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v200);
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v200\0".as_ptr()) as *const u8), (*(get_current())).pid) };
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v200\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v200) } };
    io_data = (*((*(catalog)).io)).dp_mmss_cc;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        strm_reg_off = (((24 as i32)) as u32);
    }
    pixel_m = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((304 as i32)) as u32)).wrapping_add(strm_reg_off))) };
    pixel_n = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((308 as i32)) as u32)).wrapping_add(strm_reg_off))) };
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
    io_data = (*((*(catalog)).io)).dp_link;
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
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((16 as i32)) as u32)).wrapping_add(mvid_reg_off)), mvid);
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((24 as i32)) as u32)).wrapping_add(nvid_reg_off)), nvid);
 };
}

// source line 176
unsafe extern "C" fn dp_catalog_ctrl_lane_mapping_v200(mut ctrl: *mut dp_catalog_ctrl, mut flipped: bool, mut lane_map: *mut u8) {
    let mut catalog: *mut dp_catalog_private_v200 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v200);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut l_map: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut lane_map_reg: u32 = (0 as u32);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_lane_mapping_v200\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v200) } };
    io_data = (*((*(catalog)).io)).dp_link;
    if flipped {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((*(lane_map).wrapping_offset((i) as isize))) as i32)) == ((0 as i32))) {
                    {
                        j = (0 as u8);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                            if (((((*(lane_map).wrapping_offset((j) as isize))) as i32)) == ((3 as i32))) {
                                (*((((&raw mut (l_map))) as *mut u8)).wrapping_offset((i) as isize)) = (((3 as i32)) as u8);
                                (*((((&raw mut (l_map))) as *mut u8)).wrapping_offset((j) as isize)) = (0 as u8);
                                break '__kf_loop_2;
                            }
                        }
                    }
                } else {
                    if (((((*(lane_map).wrapping_offset((i) as isize))) as i32)) == ((1 as i32))) {
                        {
                            j = (0 as u8);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_3; }
                                if (((((*(lane_map).wrapping_offset((j) as isize))) as i32)) == ((2 as i32))) {
                                    (*((((&raw mut (l_map))) as *mut u8)).wrapping_offset((i) as isize)) = (((2 as i32)) as u8);
                                    (*((((&raw mut (l_map))) as *mut u8)).wrapping_offset((j) as isize)) = (((1 as i32)) as u8);
                                    break '__kf_loop_3;
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_4; }
                (*((((&raw mut (l_map))) as *mut u8)).wrapping_offset((i) as isize)) = (*(lane_map).wrapping_offset((i) as isize));
            }
        }
    }
    lane_map_reg = (((((((((((((((*((((&raw mut (l_map))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((3 as i32)))) << (((6 as i32)) as u32))) | ((((((((*((((&raw mut (l_map))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((3 as i32)))) << (((4 as i32)) as u32))))) | ((((((((*((((&raw mut (l_map))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) << (((2 as i32)) as u32))))) | ((((((*((((&raw mut (l_map))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((3 as i32)))))) as u32);
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((56 as i32)) as u32), lane_map_reg);
 };
}

// source line 225
unsafe extern "C" fn dp_catalog_ctrl_usb_reset_v200(mut ctrl: *mut dp_catalog_ctrl, mut flip: bool) {
}

// source line 230
unsafe extern "C" fn dp_catalog_put_v200(mut catalog: *mut dp_catalog) {
    let mut catalog_priv: *mut dp_catalog_private_v200 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v200);
    if (!(!(catalog).is_null())) {
        return;
    }
    catalog_priv = { {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v200) };
    devm_kfree((*(catalog_priv)).dev, ((catalog_priv) as *const core::ffi::c_void));
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_catalog_get_v200(mut dev: *mut device, mut catalog: *mut dp_catalog, mut io: *mut dp_catalog_io) -> *mut dp_catalog_sub {
    let mut catalog_priv: *mut dp_catalog_private_v200 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v200);
    if (((!(!(dev).is_null()))) || ((!(!(catalog).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_get_v200\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_catalog_sub);
    }
    catalog_priv = ((devm_kzalloc(dev, (48u64), (3264 as u32))) as *mut dp_catalog_private_v200);
    if (!(!(catalog_priv).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_catalog_sub);
    }
    (*(catalog_priv)).dev = dev;
    (*(catalog_priv)).io = io;
    (*(catalog_priv)).dpc = catalog;
    ((*(catalog_priv)).sub).put = Some(dp_catalog_put_v200);
    ((*(catalog)).aux).clear_hw_interrupts = Some(dp_catalog_aux_clear_hw_int_v200);
    ((*(catalog)).aux).setup = Some(dp_catalog_aux_setup_v200);
    ((*(catalog)).panel).config_msa = Some(dp_catalog_panel_config_msa_v200);
    ((*(catalog)).ctrl).lane_mapping = Some(dp_catalog_ctrl_lane_mapping_v200);
    ((*(catalog)).ctrl).usb_reset = Some(dp_catalog_ctrl_usb_reset_v200);
    return (((&raw mut (*(catalog_priv)).sub)) as *mut dp_catalog_sub);
}

