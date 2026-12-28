// ===========================================================================
// LAYER 1: Module Core Logic — dp_catalog_v420
// Source: qcom/opensource/display-drivers/msm/dp/dp_catalog_v420.c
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
__init[0][1] = (((14 as i32)) as u8);
__init[0][2] = (((22 as i32)) as u8);
__init[0][3] = (((255 as i32)) as u8);
__init[1][0] = (0 as u8);
__init[1][1] = (((14 as i32)) as u8);
__init[1][2] = (((22 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (0 as u8);
__init[2][1] = (((14 as i32)) as u8);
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
__init[0][2] = (((22 as i32)) as u8);
__init[0][3] = (((255 as i32)) as u8);
__init[1][0] = (((17 as i32)) as u8);
__init[1][1] = (((30 as i32)) as u8);
__init[1][2] = (((31 as i32)) as u8);
__init[1][3] = (((255 as i32)) as u8);
__init[2][0] = (((26 as i32)) as u8);
__init[2][1] = (((31 as i32)) as u8);
__init[2][2] = (((255 as i32)) as u8);
__init[2][3] = (((255 as i32)) as u8);
__init[3][0] = (((255 as i32)) as u8);
__init[3][1] = (((255 as i32)) as u8);
__init[3][2] = (((255 as i32)) as u8);
__init[3][3] = (((255 as i32)) as u8);
__init } };
}
use __globals::vm_pre_emphasis;
use __globals::vm_voltage_swing;

// source line 55
unsafe extern "C" fn dp_catalog_aux_setup_v420(mut aux: *mut dp_catalog_aux, mut cfg: *mut dp_aux_cfg) {
    let mut catalog: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut i: i32 = (0 as i32);
    let mut phy_version: u32 = 0 as u32;
    if (((!(!(aux).is_null()))) || ((!(!(cfg).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_setup_v420\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v420) } };
    io_data = (*((*(catalog)).io)).dp_phy;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((24 as i32)) as u32), (((103 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    phy_version = dp_catalog_get_dp_phy_version((*(catalog)).dpc);
    if ((phy_version) >= ((((1610612736 as i32)) as u32))) {
        io_data = (*((*(catalog)).io)).dp_pll;
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((220 as i32)) as u32), (((23 as i32)) as u32));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } else {
        io_data = (*((*(catalog)).io)).dp_pll;
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((68 as i32)) as u32), (((23 as i32)) as u32));
 };
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
    io_data = (*((*(catalog)).io)).dp_phy;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: offset=0x%08x, value=0x%08x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_phy_aux_config_type_to_string(((i) as u32)), ((*(cfg).wrapping_offset((i) as isize))).offset, (*((((&raw mut ((*(cfg).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((*(cfg).wrapping_offset((i) as isize))).current_index) as isize)));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: offset=0x%08x, value=0x%08x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_phy_aux_config_type_to_string(((i) as u32)), ((*(cfg).wrapping_offset((i) as isize))).offset, (*((((&raw mut ((*(cfg).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((*(cfg).wrapping_offset((i) as isize))).current_index) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
            }
            { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, ((*(cfg).wrapping_offset((i) as isize))).offset, (*((((&raw mut ((*(cfg).wrapping_offset((i) as isize))).lut)) as *mut u32)).wrapping_offset((((*(cfg).wrapping_offset((i) as isize))).current_index) as isize)));
 };
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((84 as i32)) as u32), (((31 as i32)) as u32));
 };
}

// source line 99
unsafe extern "C" fn dp_catalog_aux_clear_hw_int_v420(mut aux: *mut dp_catalog_aux) {
    let mut catalog: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut data: u32 = (0 as u32);
    let mut phy_version: u32 = 0 as u32;
    if (!(!(aux).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_clear_hw_int_v420\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v420) } };
    phy_version = dp_catalog_get_dp_phy_version((*(catalog)).dpc);
    io_data = (*((*(catalog)).io)).dp_phy;
    if ((phy_version) >= ((((1610612736 as i32)) as u32))) {
        data = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (((224 as i32)) as u32)) };
    } else {
        data = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (((216 as i32)) as u32)) };
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((88 as i32)) as u32), (((31 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((88 as i32)) as u32), (((159 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((88 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 128
unsafe extern "C" fn dp_catalog_panel_config_msa_v420(mut panel: *mut dp_catalog_panel, mut rate: u32, mut stream_rate_khz: u32) {
    let mut mvid: u32 = 0 as u32;
    let mut nvid: u32 = 0 as u32;
    let mut mvid_off: u32 = (0 as u32);
    let mut nvid_off: u32 = (0 as u32);
    let mut nvid_fixed: u32 = (((32768 as i32)) as u32);
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    let mut catalog: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut num: u64 = 0 as u64;
    let mut den: u64 = 0 as u64;
    let mut input_scale: u32 = (((10 as i32)) as u32);
    let mut f1: u64 = 0 as u64;
    let mut f2: u64 = 0 as u64;
    if (((!(!(panel).is_null()))) || ((!((rate) != 0)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v420\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v420\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    dp_catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
    catalog = { {
}
((((((((*(dp_catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v420) };
    rational_best_approximation(((((rate).wrapping_mul(input_scale))) as u64), ((stream_rate_khz) as u64), (65535 as u64), (65535 as u64), (((&raw mut (den))) as *mut u64), (((&raw mut (num))) as *mut u64));
    mvid = ((((num) & ((((65535 as i32)) as u64)))) as u32);
    nvid = ((((den) & ((((65535 as i32)) as u64)))) as u32);
    { let __old = mvid; let __nv = __old.wrapping_mul(input_scale); mvid = __nv; __nv };
    if ((nvid) < (nvid_fixed)) {
        f1 = ((drm_fixp_from_fraction(((nvid_fixed) as i64), ((nvid) as i64))) as u64);
        f2 = ((drm_fixp_from_fraction(((mvid) as i64), (((1 as i32)) as i64))) as u64);
        f1 = ((drm_fixp_mul(((f1) as i64), ((f2) as i64))) as u64);
        mvid = ((drm_fixp2int(((f1) as i64))) as u32);
        nvid = nvid_fixed;
    }
    io_data = (*((*(catalog)).io)).dp_link;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        mvid_off = (((1028 as i32)) as u32);
        nvid_off = (((1024 as i32)) as u32);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]pclk=%u, lclk=%u, mvid=0x%x, nvid=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, stream_rate_khz, rate, mvid, nvid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]pclk=%u, lclk=%u, mvid=0x%x, nvid=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, stream_rate_khz, rate, mvid, nvid);
            } else {
                (0 as i32);
            }
        }
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((16 as i32)) as u32)).wrapping_add(mvid_off)), mvid);
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((24 as i32)) as u32)).wrapping_add(nvid_off)), nvid);
 };
}

// source line 186
unsafe extern "C" fn dp_catalog_ctrl_phy_lane_cfg_v420(mut ctrl: *mut dp_catalog_ctrl, mut flipped: bool, mut ln_cnt: u8) {
    let mut info: u32 = (0 as u32);
    let mut catalog: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_phy_lane_cfg_v420\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v420) } };
    io_data = (*((*(catalog)).io)).dp_phy;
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
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((200 as i32)) as u32), info);
 };
}

// source line 209
unsafe extern "C" fn dp_catalog_ctrl_update_vx_px_v420(mut ctrl: *mut dp_catalog_ctrl, mut v_level: u8, mut p_level: u8, mut high: bool) {
    let mut catalog: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut value0: u8 = 0 as u8;
    let mut value1: u8 = 0 as u8;
    let mut version: u32 = 0 as u32;
    let mut phy_version: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    if (((!(!(ctrl).is_null()))) || ((!(((((((v_level) as i32)) < ((4 as i32)))) && (((((p_level) as i32)) < ((4 as i32))))))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px_v420\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hw: v=%d p=%d, high=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((p_level) as i32), ((high) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hw: v=%d p=%d, high=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((p_level) as i32), ((high) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v420) } };
    phy_version = dp_catalog_get_dp_phy_version((*(catalog)).dpc);
    io_data = (*((*(catalog)).io)).dp_ahb;
    version = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (0 as u32)) };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]version: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, version);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]version: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, version);
            } else {
                (0 as i32);
            }
        }
    }
    if ((((version) >= ((((268566531 as i32)) as u32)))) && (((((*(ctrl)).valid_lt_params) as i32)) != 0)) {
        idx = ((((((v_level) as i32)).wrapping_mul((4 as i32)))).wrapping_add(((p_level) as i32)));
        if high {
            value0 = (*((*(ctrl)).swing_hbr2_3).wrapping_offset((idx) as isize));
            value1 = (*((*(ctrl)).pre_emp_hbr2_3).wrapping_offset((idx) as isize));
        } else {
            value0 = (*((*(ctrl)).swing_hbr_rbr).wrapping_offset((idx) as isize));
            value1 = (*((*(ctrl)).pre_emp_hbr_rbr).wrapping_offset((idx) as isize));
        }
    } else {
        value0 = (*((((((((&raw const (vm_voltage_swing))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
        value1 = (*((((((((&raw const (vm_pre_emphasis))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
    }
    io_data = (*((*(catalog)).io)).dp_ln_tx0;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), (((42 as i32)) as u32));
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((12 as i32)) as u32), (((32 as i32)) as u32));
 };
    io_data = (*((*(catalog)).io)).dp_ln_tx1;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), (((42 as i32)) as u32));
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((12 as i32)) as u32), (((32 as i32)) as u32));
 };
    { let __old = value0; let __nv = (__old | ((((32 as u64)) as u8))); value0 = __nv; __nv };
    { let __old = value1; let __nv = (__old | ((((32 as u64)) as u8))); value1 = __nv; __nv };
    if ((((((value0) as i32)) != ((255 as i32)))) && (((((value1) as i32)) != ((255 as i32))))) {
        io_data = (*((*(catalog)).io)).dp_ln_tx0;
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), ((value0) as u32));
 };
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((12 as i32)) as u32), ((value1) as u32));
 };
        io_data = (*((*(catalog)).io)).dp_ln_tx1;
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), ((value0) as u32));
 };
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((12 as i32)) as u32), ((value1) as u32));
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid vx (0x%x=0x%x), px (0x%x=0x%x\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px_v420\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((value0) as i32), ((p_level) as i32), ((value1) as i32)) };
        }
    }
}

// source line 282
unsafe extern "C" fn dp_catalog_ctrl_lane_pnswap_v420(mut ctrl: *mut dp_catalog_ctrl, mut ln_pnswap: u8) {
    let mut catalog: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut cfg0: u32 = 0 as u32;
    let mut cfg1: u32 = 0 as u32;
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v420) } };
    cfg0 = (((10 as i32)) as u32);
    cfg1 = (((10 as i32)) as u32);
    { let __old = cfg0; let __nv = (__old | (((((((ln_pnswap) as i32)) & ((1 as i32)))) as u32))); cfg0 = __nv; __nv };
    { let __old = cfg0; let __nv = (__old | (((((((((((ln_pnswap) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) << (((2 as i32)) as u32))) as u32))); cfg0 = __nv; __nv };
    { let __old = cfg1; let __nv = (__old | (((((((((ln_pnswap) as i32)) >> (((2 as i32)) as u32))) & ((1 as i32)))) as u32))); cfg1 = __nv; __nv };
    { let __old = cfg1; let __nv = (__old | (((((((((((ln_pnswap) as i32)) >> (((3 as i32)) as u32))) & ((1 as i32)))) << (((2 as i32)) as u32))) as u32))); cfg1 = __nv; __nv };
    io_data = (*((*(catalog)).io)).dp_ln_tx0;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((92 as i32)) as u32), cfg0);
 };
    io_data = (*((*(catalog)).io)).dp_ln_tx1;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((92 as i32)) as u32), cfg1);
 };
}

// source line 306
unsafe extern "C" fn dp_catalog_put_v420(mut catalog: *mut dp_catalog) {
    let mut catalog_priv: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
    if (!(!(catalog).is_null())) {
        return;
    }
    catalog_priv = { {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v420) };
    devm_kfree((*(catalog_priv)).dev, ((catalog_priv) as *const core::ffi::c_void));
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_catalog_get_v420(mut dev: *mut device, mut catalog: *mut dp_catalog, mut io: *mut dp_catalog_io) -> *mut dp_catalog_sub {
    let mut catalog_priv: *mut dp_catalog_private_v420 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v420);
    if (((!(!(dev).is_null()))) || ((!(!(catalog).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_get_v420\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_catalog_sub);
    }
    catalog_priv = ((devm_kzalloc(dev, (48u64), (3264 as u32))) as *mut dp_catalog_private_v420);
    if (!(!(catalog_priv).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_catalog_sub);
    }
    (*(catalog_priv)).dev = dev;
    (*(catalog_priv)).io = io;
    (*(catalog_priv)).dpc = catalog;
    ((*(catalog_priv)).sub).put = Some(dp_catalog_put_v420);
    ((*(catalog)).aux).setup = Some(dp_catalog_aux_setup_v420);
    ((*(catalog)).aux).clear_hw_interrupts = Some(dp_catalog_aux_clear_hw_int_v420);
    ((*(catalog)).panel).config_msa = Some(dp_catalog_panel_config_msa_v420);
    ((*(catalog)).ctrl).phy_lane_cfg = Some(dp_catalog_ctrl_phy_lane_cfg_v420);
    ((*(catalog)).ctrl).update_vx_px = Some(dp_catalog_ctrl_update_vx_px_v420);
    ((*(catalog)).ctrl).lane_pnswap = Some(dp_catalog_ctrl_lane_pnswap_v420);
    return (((&raw mut (*(catalog_priv)).sub)) as *mut dp_catalog_sub);
}

