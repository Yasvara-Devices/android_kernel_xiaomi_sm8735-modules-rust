// ===========================================================================
// LAYER 1: Module Core Logic — dp_catalog_v500
// Source: qcom/opensource/display-drivers/msm/dp/dp_catalog_v500.c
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
    pub static ldo_config: [u8; 6] = unsafe { { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((129 as i32)) as u8);
__init[1] = (0 as u8);
__init[2] = (((65 as i32)) as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init } };
    pub static vm_pre_emphasis: [[[u8; 4]; 4]; 6] = unsafe { { let mut __init: [[[u8; 4]; 4]; 6] = core::mem::zeroed();
__init[0][0][0] = (((5 as i32)) as u8);
__init[0][0][1] = (((18 as i32)) as u8);
__init[0][0][2] = (((23 as i32)) as u8);
__init[0][0][3] = (((29 as i32)) as u8);
__init[0][1][0] = (((5 as i32)) as u8);
__init[0][1][1] = (((17 as i32)) as u8);
__init[0][1][2] = (((24 as i32)) as u8);
__init[0][1][3] = (((255 as i32)) as u8);
__init[0][2][0] = (((6 as i32)) as u8);
__init[0][2][1] = (((17 as i32)) as u8);
__init[0][2][2] = (((255 as i32)) as u8);
__init[0][2][3] = (((255 as i32)) as u8);
__init[0][3][0] = (0 as u8);
__init[0][3][1] = (((255 as i32)) as u8);
__init[0][3][2] = (((255 as i32)) as u8);
__init[0][3][3] = (((255 as i32)) as u8);
__init[1][0][0] = (((2 as i32)) as u8);
__init[1][0][1] = (((15 as i32)) as u8);
__init[1][0][2] = (((23 as i32)) as u8);
__init[1][0][3] = (((29 as i32)) as u8);
__init[1][1][0] = (((1 as i32)) as u8);
__init[1][1][1] = (((15 as i32)) as u8);
__init[1][1][2] = (((23 as i32)) as u8);
__init[1][1][3] = (((255 as i32)) as u8);
__init[1][2][0] = (((2 as i32)) as u8);
__init[1][2][1] = (((15 as i32)) as u8);
__init[1][2][2] = (((255 as i32)) as u8);
__init[1][2][3] = (((255 as i32)) as u8);
__init[1][3][0] = (0 as u8);
__init[1][3][1] = (((255 as i32)) as u8);
__init[1][3][2] = (((255 as i32)) as u8);
__init[1][3][3] = (((255 as i32)) as u8);
__init[2][0][0] = (((12 as i32)) as u8);
__init[2][0][1] = (((21 as i32)) as u8);
__init[2][0][2] = (((25 as i32)) as u8);
__init[2][0][3] = (((30 as i32)) as u8);
__init[2][1][0] = (((8 as i32)) as u8);
__init[2][1][1] = (((21 as i32)) as u8);
__init[2][1][2] = (((25 as i32)) as u8);
__init[2][1][3] = (((255 as i32)) as u8);
__init[2][2][0] = (((14 as i32)) as u8);
__init[2][2][1] = (((20 as i32)) as u8);
__init[2][2][2] = (((255 as i32)) as u8);
__init[2][2][3] = (((255 as i32)) as u8);
__init[2][3][0] = (((13 as i32)) as u8);
__init[2][3][1] = (((255 as i32)) as u8);
__init[2][3][2] = (((255 as i32)) as u8);
__init[2][3][3] = (((255 as i32)) as u8);
__init[3][0][0] = (((8 as i32)) as u8);
__init[3][0][1] = (((17 as i32)) as u8);
__init[3][0][2] = (((23 as i32)) as u8);
__init[3][0][3] = (((27 as i32)) as u8);
__init[3][1][0] = (0 as u8);
__init[3][1][1] = (((12 as i32)) as u8);
__init[3][1][2] = (((19 as i32)) as u8);
__init[3][1][3] = (((255 as i32)) as u8);
__init[3][2][0] = (((5 as i32)) as u8);
__init[3][2][1] = (((16 as i32)) as u8);
__init[3][2][2] = (((255 as i32)) as u8);
__init[3][2][3] = (((255 as i32)) as u8);
__init[3][3][0] = (0 as u8);
__init[3][3][1] = (((255 as i32)) as u8);
__init[3][3][2] = (((255 as i32)) as u8);
__init[3][3][3] = (((255 as i32)) as u8);
__init[4][0][0] = (((32 as i32)) as u8);
__init[4][0][1] = (((46 as i32)) as u8);
__init[4][0][2] = (((53 as i32)) as u8);
__init[4][0][3] = (((255 as i32)) as u8);
__init[4][1][0] = (((32 as i32)) as u8);
__init[4][1][1] = (((46 as i32)) as u8);
__init[4][1][2] = (((53 as i32)) as u8);
__init[4][1][3] = (((255 as i32)) as u8);
__init[4][2][0] = (((32 as i32)) as u8);
__init[4][2][1] = (((46 as i32)) as u8);
__init[4][2][2] = (((255 as i32)) as u8);
__init[4][2][3] = (((255 as i32)) as u8);
__init[4][3][0] = (((255 as i32)) as u8);
__init[4][3][1] = (((255 as i32)) as u8);
__init[4][3][2] = (((255 as i32)) as u8);
__init[4][3][3] = (((255 as i32)) as u8);
__init[5][0][0] = (0 as u8);
__init[5][0][1] = (((14 as i32)) as u8);
__init[5][0][2] = (((23 as i32)) as u8);
__init[5][0][3] = (((255 as i32)) as u8);
__init[5][1][0] = (0 as u8);
__init[5][1][1] = (((13 as i32)) as u8);
__init[5][1][2] = (((22 as i32)) as u8);
__init[5][1][3] = (((255 as i32)) as u8);
__init[5][2][0] = (0 as u8);
__init[5][2][1] = (((13 as i32)) as u8);
__init[5][2][2] = (((255 as i32)) as u8);
__init[5][2][3] = (((255 as i32)) as u8);
__init[5][3][0] = (((255 as i32)) as u8);
__init[5][3][1] = (((255 as i32)) as u8);
__init[5][3][2] = (((255 as i32)) as u8);
__init[5][3][3] = (((255 as i32)) as u8);
__init } };
    pub static vm_voltage_swing: [[[u8; 4]; 4]; 6] = unsafe { { let mut __init: [[[u8; 4]; 4]; 6] = core::mem::zeroed();
__init[0][0][0] = (((7 as i32)) as u8);
__init[0][0][1] = (((15 as i32)) as u8);
__init[0][0][2] = (((22 as i32)) as u8);
__init[0][0][3] = (((31 as i32)) as u8);
__init[0][1][0] = (((13 as i32)) as u8);
__init[0][1][1] = (((22 as i32)) as u8);
__init[0][1][2] = (((30 as i32)) as u8);
__init[0][1][3] = (((255 as i32)) as u8);
__init[0][2][0] = (((17 as i32)) as u8);
__init[0][2][1] = (((27 as i32)) as u8);
__init[0][2][2] = (((255 as i32)) as u8);
__init[0][2][3] = (((255 as i32)) as u8);
__init[0][3][0] = (((22 as i32)) as u8);
__init[0][3][1] = (((255 as i32)) as u8);
__init[0][3][2] = (((255 as i32)) as u8);
__init[0][3][3] = (((255 as i32)) as u8);
__init[1][0][0] = (((5 as i32)) as u8);
__init[1][0][1] = (((12 as i32)) as u8);
__init[1][0][2] = (((20 as i32)) as u8);
__init[1][0][3] = (((29 as i32)) as u8);
__init[1][1][0] = (((8 as i32)) as u8);
__init[1][1][1] = (((19 as i32)) as u8);
__init[1][1][2] = (((27 as i32)) as u8);
__init[1][1][3] = (((255 as i32)) as u8);
__init[1][2][0] = (((12 as i32)) as u8);
__init[1][2][1] = (((23 as i32)) as u8);
__init[1][2][2] = (((255 as i32)) as u8);
__init[1][2][3] = (((255 as i32)) as u8);
__init[1][3][0] = (((20 as i32)) as u8);
__init[1][3][1] = (((255 as i32)) as u8);
__init[1][3][2] = (((255 as i32)) as u8);
__init[1][3][3] = (((255 as i32)) as u8);
__init[2][0][0] = (((11 as i32)) as u8);
__init[2][0][1] = (((17 as i32)) as u8);
__init[2][0][2] = (((23 as i32)) as u8);
__init[2][0][3] = (((28 as i32)) as u8);
__init[2][1][0] = (((16 as i32)) as u8);
__init[2][1][1] = (((25 as i32)) as u8);
__init[2][1][2] = (((31 as i32)) as u8);
__init[2][1][3] = (((255 as i32)) as u8);
__init[2][2][0] = (((25 as i32)) as u8);
__init[2][2][1] = (((31 as i32)) as u8);
__init[2][2][2] = (((255 as i32)) as u8);
__init[2][2][3] = (((255 as i32)) as u8);
__init[2][3][0] = (((31 as i32)) as u8);
__init[2][3][1] = (((255 as i32)) as u8);
__init[2][3][2] = (((255 as i32)) as u8);
__init[2][3][3] = (((255 as i32)) as u8);
__init[3][0][0] = (((10 as i32)) as u8);
__init[3][0][1] = (((17 as i32)) as u8);
__init[3][0][2] = (((23 as i32)) as u8);
__init[3][0][3] = (((31 as i32)) as u8);
__init[3][1][0] = (((12 as i32)) as u8);
__init[3][1][1] = (((20 as i32)) as u8);
__init[3][1][2] = (((29 as i32)) as u8);
__init[3][1][3] = (((255 as i32)) as u8);
__init[3][2][0] = (((21 as i32)) as u8);
__init[3][2][1] = (((31 as i32)) as u8);
__init[3][2][2] = (((255 as i32)) as u8);
__init[3][2][3] = (((255 as i32)) as u8);
__init[3][3][0] = (((23 as i32)) as u8);
__init[3][3][1] = (((255 as i32)) as u8);
__init[3][3][2] = (((255 as i32)) as u8);
__init[3][3][3] = (((255 as i32)) as u8);
__init[4][0][0] = (((39 as i32)) as u8);
__init[4][0][1] = (((47 as i32)) as u8);
__init[4][0][2] = (((54 as i32)) as u8);
__init[4][0][3] = (((255 as i32)) as u8);
__init[4][1][0] = (((49 as i32)) as u8);
__init[4][1][1] = (((62 as i32)) as u8);
__init[4][1][2] = (((63 as i32)) as u8);
__init[4][1][3] = (((255 as i32)) as u8);
__init[4][2][0] = (((58 as i32)) as u8);
__init[4][2][1] = (((63 as i32)) as u8);
__init[4][2][2] = (((255 as i32)) as u8);
__init[4][2][3] = (((255 as i32)) as u8);
__init[4][3][0] = (((255 as i32)) as u8);
__init[4][3][1] = (((255 as i32)) as u8);
__init[4][3][2] = (((255 as i32)) as u8);
__init[4][3][3] = (((255 as i32)) as u8);
__init[5][0][0] = (((9 as i32)) as u8);
__init[5][0][1] = (((23 as i32)) as u8);
__init[5][0][2] = (((31 as i32)) as u8);
__init[5][0][3] = (((255 as i32)) as u8);
__init[5][1][0] = (((17 as i32)) as u8);
__init[5][1][1] = (((29 as i32)) as u8);
__init[5][1][2] = (((31 as i32)) as u8);
__init[5][1][3] = (((255 as i32)) as u8);
__init[5][2][0] = (((28 as i32)) as u8);
__init[5][2][1] = (((31 as i32)) as u8);
__init[5][2][2] = (((255 as i32)) as u8);
__init[5][2][3] = (((255 as i32)) as u8);
__init[5][3][0] = (((255 as i32)) as u8);
__init[5][3][1] = (((255 as i32)) as u8);
__init[5][3][2] = (((255 as i32)) as u8);
__init[5][3][3] = (((255 as i32)) as u8);
__init } };
}
use __globals::ldo_config;
use __globals::vm_pre_emphasis;
use __globals::vm_voltage_swing;

// source line 145
unsafe extern "C" fn dp_catalog_aux_setup_v500(mut aux: *mut dp_catalog_aux, mut cfg: *mut dp_aux_cfg) {
    let mut catalog: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut revision_id: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    if (((!(!(aux).is_null()))) || ((!(!(cfg).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_setup_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_setup_v500\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v500) } };
    io_data = (*((*(catalog)).io)).dp_phy;
    revision_id = dp_catalog_get_dp_phy_version((*(catalog)).dpc);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP phy revision_id: 0x%X\n\0".as_ptr()) as *const u8), (*(get_current())).pid, revision_id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP phy revision_id: 0x%X\n\0".as_ptr()) as *const u8), (*(get_current())).pid, revision_id);
            } else {
                (0 as i32);
            }
        }
    }
    if ((revision_id) > ((((20480 as i32)) as u32))) {
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((32 as i32)) as u32), (((252 as i32)) as u32));
 };
    } else {
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((28 as i32)) as u32), (((252 as i32)) as u32));
 };
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((28 as i32)) as u32), (((125 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    io_data = (*((*(catalog)).io)).dp_pll;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((68 as i32)) as u32), (((23 as i32)) as u32));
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
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((88 as i32)) as u32), (((31 as i32)) as u32));
 };
}

// source line 193
unsafe extern "C" fn dp_catalog_aux_clear_hw_interrupts_v500(mut aux: *mut dp_catalog_aux) {
    let mut catalog: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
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
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_clear_hw_interrupts_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_aux_clear_hw_interrupts_v500\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((aux) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v500) } };
    io_data = (*((*(catalog)).io)).dp_phy;
    data = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, (((220 as i32)) as u32)) };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((92 as i32)) as u32), (((31 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((92 as i32)) as u32), (((159 as i32)) as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((92 as i32)) as u32), (0 as u32));
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 217
unsafe extern "C" fn dp_catalog_panel_config_msa_v500(mut panel: *mut dp_catalog_panel, mut rate: u32, mut stream_rate_khz: u32) {
    let mut pixel_m: u32 = 0 as u32;
    let mut pixel_n: u32 = 0 as u32;
    let mut mvid: u32 = 0 as u32;
    let mut nvid: u32 = 0 as u32;
    let mut reg_off: u32 = (0 as u32);
    let mut mvid_off: u32 = (0 as u32);
    let mut nvid_off: u32 = (0 as u32);
    let mut nvid_fixed: u32 = (((32768 as i32)) as u32);
    let mut link_rate_hbr2: u32 = (((540000 as i32)) as u32);
    let mut link_rate_hbr3: u32 = (((810000 as i32)) as u32);
    let mut catalog: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (((!(!(panel).is_null()))) || ((!((rate) != 0)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v500\0".as_ptr()) as *const u8), (*(get_current())).pid) };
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
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_panel_config_msa_v500\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((432 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v500) } };
    io_data = (*((*(catalog)).io)).dp_mmss_cc;
    if (((*(panel)).stream_id) == ((((1 as i32)) as u32))) {
        reg_off = (*((((&raw mut (*((*((*(catalog)).dpc)).parser)).pixel_base_off)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    } else {
        reg_off = (*((((&raw mut (*((*((*(catalog)).dpc)).parser)).pixel_base_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    }
    pixel_m = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, ((reg_off).wrapping_add((((8 as i32)) as u32)))) };
    pixel_n = { ((((*(catalog)).sub).read).unwrap_unchecked())((*(catalog)).dpc, io_data, ((reg_off).wrapping_add((((12 as i32)) as u32)))) };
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
        mvid_off = (((1028 as i32)) as u32);
        nvid_off = (((1024 as i32)) as u32);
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
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((16 as i32)) as u32)).wrapping_add(mvid_off)), mvid);
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((((24 as i32)) as u32)).wrapping_add(nvid_off)), nvid);
 };
}

// source line 283
unsafe extern "C" fn dp_catalog_ctrl_phy_lane_cfg_v500(mut ctrl: *mut dp_catalog_ctrl, mut flipped: bool, mut ln_cnt: u8) {
    let mut info: u32 = (0 as u32);
    let mut catalog: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
    let mut orientation: u8 = (((((1 as u64)) << (((!((!(flipped))))) as u32))) as u8);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_phy_lane_cfg_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_phy_lane_cfg_v500\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v500) } };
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
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((204 as i32)) as u32), info);
 };
}

// source line 306
unsafe extern "C" fn dp_catalog_ctrl_update_vx_px_v500(mut ctrl: *mut dp_catalog_ctrl, mut v_level: u8, mut p_level: u8, mut high: bool) {
    let mut dp_catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
    let mut catalog: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut value0: u8 = 0 as u8;
    let mut value1: u8 = 0 as u8;
    let mut ldo_cfg: u8 = 0 as u8;
    let mut index: i32 = 0 as i32;
    if (((!(!(ctrl).is_null()))) || ((!(((((((v_level) as i32)) < ((4 as i32)))) && (((((p_level) as i32)) < ((4 as i32))))))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px_v500\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp_catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v500) } };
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
    io_data = (*((*(catalog)).io)).dp_phy;
    match ((((*((*(dp_catalog)).parser)).hw_cfg).phy_mode) as i128) {
        1 | 0 => '__kf_sw_1: {
            index = (4 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            index = (5 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (!(high)) {
                index = (1 as i32);
            } else {
                index = (3 as i32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if (!(high)) {
                index = (0 as i32);
            } else {
                index = (2 as i32);
            }
            break '__kf_sw_1;
        },
    }
    value0 = (*((((((((((((&raw const (vm_voltage_swing))) as *mut [[u8; 4]; 4])).wrapping_offset((index) as isize))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
    value1 = (*((((((((((((&raw const (vm_pre_emphasis))) as *mut [[u8; 4]; 4])).wrapping_offset((index) as isize))) as *mut [u8; 4])).wrapping_offset((v_level) as isize))) as *const u8)).wrapping_offset((p_level) as isize));
    ldo_cfg = (*((((&raw const (ldo_config))) as *const u8)).wrapping_offset((index) as isize));
    io_data = (*((*(catalog)).io)).dp_ln_tx0;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((132 as i32)) as u32), (((1 as i32)) as u32));
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), (((23 as i32)) as u32));
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((4 as i32)) as u32), (0 as u32));
 };
    io_data = (*((*(catalog)).io)).dp_ln_tx1;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((132 as i32)) as u32), (((1 as i32)) as u32));
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), (((42 as i32)) as u32));
 };
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((4 as i32)) as u32), (((32 as i32)) as u32));
 };
    if ((((((value0) as i32)) != ((255 as i32)))) && (((((value1) as i32)) != ((255 as i32))))) {
        io_data = (*((*(catalog)).io)).dp_ln_tx0;
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((132 as i32)) as u32), ((ldo_cfg) as u32));
 };
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), ((value0) as u32));
 };
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((4 as i32)) as u32), ((value1) as u32));
 };
        io_data = (*((*(catalog)).io)).dp_ln_tx1;
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((132 as i32)) as u32), ((ldo_cfg) as u32));
 };
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((20 as i32)) as u32), ((value0) as u32));
 };
        { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((4 as i32)) as u32), ((value1) as u32));
 };
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hw: vx_value=0x%x px_value=0x%x ldo_value=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value0) as i32), ((value1) as i32), ((ldo_cfg) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hw: vx_value=0x%x px_value=0x%x ldo_value=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value0) as i32), ((value1) as i32), ((ldo_cfg) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    } else {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid vx (0x%x=0x%x), px (0x%x=0x%x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((value0) as i32), ((p_level) as i32), ((value1) as i32));
            }
            { {
}
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid vx (0x%x=0x%x), px (0x%x=0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_ctrl_update_vx_px_v500\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32), ((value0) as i32), ((p_level) as i32), ((value1) as i32)) };
        }
    }
}

// source line 393
unsafe extern "C" fn dp_catalog_ctrl_lane_pnswap_v500(mut ctrl: *mut dp_catalog_ctrl, mut ln_pnswap: u8) {
    let mut catalog: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
    let mut io_data: *mut dp_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_io_data);
    let mut cfg0: u32 = 0 as u32;
    let mut cfg1: u32 = 0 as u32;
    catalog = { let mut catalog: *mut dp_catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
catalog = { {
}
(((((((ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog) };
{ {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v500) } };
    cfg0 = (0 as u32);
    cfg1 = (0 as u32);
    { let __old = cfg0; let __nv = (__old | (((((((ln_pnswap) as i32)) & ((1 as i32)))) as u32))); cfg0 = __nv; __nv };
    { let __old = cfg0; let __nv = (__old | (((((((((((ln_pnswap) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) << (((1 as i32)) as u32))) as u32))); cfg0 = __nv; __nv };
    { let __old = cfg1; let __nv = (__old | (((((((((ln_pnswap) as i32)) >> (((2 as i32)) as u32))) & ((1 as i32)))) as u32))); cfg1 = __nv; __nv };
    { let __old = cfg1; let __nv = (__old | (((((((((((ln_pnswap) as i32)) >> (((3 as i32)) as u32))) & ((1 as i32)))) << (((1 as i32)) as u32))) as u32))); cfg1 = __nv; __nv };
    io_data = (*((*(catalog)).io)).dp_ln_tx0;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((92 as i32)) as u32), cfg0);
 };
    io_data = (*((*(catalog)).io)).dp_ln_tx1;
    { ((((*(catalog)).sub).write).unwrap_unchecked())((*(catalog)).dpc, io_data, (((92 as i32)) as u32), cfg1);
 };
}

// source line 417
unsafe extern "C" fn dp_catalog_ctrl_usb_reset_v500(mut ctrl: *mut dp_catalog_ctrl, mut flip: bool) {
}

// source line 423
unsafe extern "C" fn dp_catalog_ctrl_late_phy_init_v500(mut ctrl: *mut dp_catalog_ctrl, mut lane_cnt: u8, mut flipped: bool) -> i32 {
    return (0 as i32);
}

// source line 430
unsafe extern "C" fn dp_catalog_put_v500(mut catalog: *mut dp_catalog) {
    let mut catalog_priv: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
    if (!(!(catalog).is_null())) {
        return;
    }
    catalog_priv = { {
}
((((((((*(catalog)).sub) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_catalog_private_v500) };
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_catalog_get_v500(mut dev: *mut device, mut catalog: *mut dp_catalog, mut io: *mut dp_catalog_io) -> *mut dp_catalog_sub {
    let mut catalog_priv: *mut dp_catalog_private_v500 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_private_v500);
    if (((!(!(dev).is_null()))) || ((!(!(catalog).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm-dp] %s: [drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_catalog_get_v500\0".as_ptr()) as *const u8), ((b"dp_catalog_get_v500\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_catalog_sub);
    }
    catalog_priv = ((devm_kzalloc(dev, (392u64), (3264 as u32))) as *mut dp_catalog_private_v500);
    if (!(!(catalog_priv).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_catalog_sub);
    }
    (*(catalog_priv)).dev = dev;
    (*(catalog_priv)).io = io;
    (*(catalog_priv)).dpc = catalog;
    (*(catalog_priv)).dp_ctrl = (*(catalog)).ctrl;
    (*(catalog_priv)).dp_audio = (*(catalog)).audio;
    ((*(catalog_priv)).sub).put = Some(dp_catalog_put_v500);
    ((*(catalog)).aux).setup = Some(dp_catalog_aux_setup_v500);
    ((*(catalog)).aux).clear_hw_interrupts = Some(dp_catalog_aux_clear_hw_interrupts_v500);
    ((*(catalog)).panel).config_msa = Some(dp_catalog_panel_config_msa_v500);
    ((*(catalog)).ctrl).phy_lane_cfg = Some(dp_catalog_ctrl_phy_lane_cfg_v500);
    ((*(catalog)).ctrl).update_vx_px = Some(dp_catalog_ctrl_update_vx_px_v500);
    ((*(catalog)).ctrl).lane_pnswap = Some(dp_catalog_ctrl_lane_pnswap_v500);
    ((*(catalog)).ctrl).usb_reset = Some(dp_catalog_ctrl_usb_reset_v500);
    ((*(catalog)).ctrl).late_phy_init = Some(dp_catalog_ctrl_late_phy_init_v500);
    return (((&raw mut (*(catalog_priv)).sub)) as *mut dp_catalog_sub);
}

