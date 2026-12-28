// ===========================================================================
// LAYER 1: Module Core Logic — sde_reg_dma
// Source: qcom/opensource/display-drivers/msm/sde/sde_reg_dma.c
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
    pub static mut reg_dma: [sde_hw_reg_dma; 2] = [unsafe { core::mem::zeroed() }; 2];
}
use __globals::reg_dma;

// source line 19
unsafe extern "C" fn default_check_support(mut feature: u32, mut blk: u32, mut is_supported: *mut bool) -> i32 {
    if (!(!(is_supported).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(is_supported)) = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 31
unsafe extern "C" fn default_setup_payload(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    __drm_err(((b"not implemented\n\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
}

// source line 37
unsafe extern "C" fn default_kick_off(mut cfg: *mut sde_reg_dma_kickoff_cfg, mut dpu_idx: u32) -> i32 {
    __drm_err(((b"not implemented\n\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
}

// source line 44
unsafe extern "C" fn default_reset(mut ctl: *mut sde_hw_ctl) -> i32 {
    __drm_err(((b"not implemented\n\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn default_alloc_reg_dma_buf(mut size: u32, mut dpu_idx: u32) -> *mut sde_reg_dma_buffer {
    __drm_err(((b"not implemented\n\0".as_ptr()) as *const u8));
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_reg_dma_buffer);
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn default_dealloc_reg_dma(mut lut_buf: *mut sde_reg_dma_buffer, mut dpu_idx: u32) -> i32 {
    __drm_err(((b"not implemented\n\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
}

// source line 62
unsafe extern "C" fn default_buf_reset_reg_dma(mut lut_buf: *mut sde_reg_dma_buffer) -> i32 {
    __drm_err(((b"not implemented\n\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
}

// source line 68
unsafe extern "C" fn default_last_command(mut ctl: *mut sde_hw_ctl, mut q: u32, mut mode: u32) -> i32 {
    return (0 as i32);
}

// source line 74
unsafe extern "C" fn default_last_command_sb(mut ctl: *mut sde_hw_ctl, mut q: u32, mut mode: u32) -> i32 {
    return (0 as i32);
}

// source line 80
unsafe extern "C" fn default_dump_reg(mut dpu_idx: u32) {
}

// source line 84
unsafe extern "C" fn set_default_dma_ops(mut __loc_reg_dma: *mut sde_hw_reg_dma) {
    static ops: sde_hw_reg_dma_ops = unsafe { { let mut __init: sde_hw_reg_dma_ops = core::mem::zeroed();
__init.check_support = Some(default_check_support);
__init.setup_payload = Some(default_setup_payload);
__init.kick_off = Some(default_kick_off);
__init.reset = Some(default_reset);
__init.alloc_reg_dma_buf = Some(default_alloc_reg_dma_buf);
__init.dealloc_reg_dma = Some(default_dealloc_reg_dma);
__init.reset_reg_dma_buf = Some(default_buf_reset_reg_dma);
__init.last_command = Some(default_last_command);
__init.last_command_sb = Some(default_last_command_sb);
__init.dump_regs = Some(default_dump_reg);
__init } };
    memcpy((((((&raw mut (*(__loc_reg_dma)).ops)) as *mut sde_hw_reg_dma_ops)) as *mut core::ffi::c_void), (((((&raw const (ops))) as *const sde_hw_reg_dma_ops)) as *const core::ffi::c_void), (80u64));
}

// source line 97
unsafe extern "C" fn sde_reg_dma_reset(mut ctl_data: *mut core::ffi::c_void, mut priv_data: *mut core::ffi::c_void) -> i32 {
    let mut sde_hw_ctl: *mut sde_hw_ctl = ((ctl_data) as *mut sde_hw_ctl);
    let mut ops: *mut sde_hw_reg_dma_ops = sde_reg_dma_get_ops((*(sde_hw_ctl)).dpu_idx);
    if ((!(ops).is_null()) && (((*(ops)).reset).is_some())) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_reg_dma_reset\0".as_ptr()) as *const u8), (103 as i32), ((-1i128) as i32), (if !(sde_hw_ctl).is_null() { (*(sde_hw_ctl)).idx } else { (255 as i32) }), (4369 as i32), (3235823343 as u32));
        return (((*(ops)).reset).unwrap_unchecked())(sde_hw_ctl);
    }
    return (0 as i32);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reg_dma_init(mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg, mut dev: *mut drm_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client_entry_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dpu_idx: u32 = (0 as u32);
    let mut sde_reg_dma_event_ops: msm_fence_error_ops = { let mut __init: msm_fence_error_ops = core::mem::zeroed();
__init.fence_error_handle_submodule = Some(sde_reg_dma_reset);
__init };
    client_entry_handle = msm_register_fence_error_event(dev, (((&raw mut (sde_reg_dma_event_ops))) as *mut msm_fence_error_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if IS_ERR_OR_NULL(((client_entry_handle) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x016[drm] register fence_error_event failed.\n\0".as_ptr()) as *const u8)) };
    }
    if (((((!(!(addr).is_null()))) || ((!(!(m).is_null()))))) || ((!(!(dev).is_null())))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid addr %pK catalog %pK dev %pK\n\0".as_ptr()) as *const u8), addr, m, dev);
        return (0 as i32);
    }
    sde_dbg_reg_register_dump_range(((b"reg_dma\0".as_ptr()) as *const u8), ((b"DUMMY_LUTDMA\0".as_ptr()) as *const u8), (((1 as i32)) as u32), (((1 as i32)) as u32), ((*(m)).dma_cfg).xin_id);
    if (!(((*(m)).reg_dma_count) != 0)) {
        return (0 as i32);
    }
    if (!(!((*(dev)).primary).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid primary dev %pK\n\0".as_ptr()) as *const u8), (*(dev)).primary);
        return (0 as i32);
    }
    if (((*((*(dev)).primary)).index) >= ((2 as i32))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid dpu idx %u\n\0".as_ptr()) as *const u8), (*((*(dev)).primary)).index);
        return (0 as i32);
    }
    dpu_idx = (((*((*(dev)).primary)).index) as u32);
    set_default_dma_ops((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma));
    ((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).reg_dma_count = (*(m)).reg_dma_count;
    ((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).drm_dev = dev;
    ((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).addr = addr;
    ((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).caps = (((((&raw mut (*(m)).dma_cfg)) as *mut sde_reg_dma_cfg)) as *const sde_reg_dma_cfg);
    match (((*(((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).caps)).version) as i128) {
        65536 => '__kf_sw_1: {
            rc = init_v1((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma), dpu_idx);
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"init v1 dma ops failed\n\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        65537 => '__kf_sw_1: {
            rc = init_v11((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma), dpu_idx);
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"init v11 dma ops failed\n\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        65538 => '__kf_sw_1: {
            rc = init_v12((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma), dpu_idx);
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"init v12 dma ops failed\n\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        131072 => '__kf_sw_1: {
            rc = init_v2((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma), dpu_idx);
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"init v2 dma ops failed\n\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        196608 => '__kf_sw_1: {
            rc = init_v3((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma), dpu_idx);
            if (rc) != 0 {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"init v3 dma ops failed\n\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reg_dma_get_ops(mut dpu_idx: u32) -> *mut sde_hw_reg_dma_ops {
    if ((dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), dpu_idx);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    }
    return (if ((((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).ops).check_support).is_some() { (((&raw mut ((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).ops)) as *mut sde_hw_reg_dma_ops) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops) });
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reg_dma_deinit(mut dpu_idx: u32) {
    if ((dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), dpu_idx);
        return;
    }
    if (((!(!(((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).drm_dev).is_null()))) || ((!(!(((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).caps).is_null())))) {
        return;
    }
    match (((*(((*((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))).caps)).version) as i128) {
        65536 | 65537 | 65538 | 131072 => '__kf_sw_1: {
            deinit_v1(dpu_idx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    memset((((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma)) as *mut core::ffi::c_void), (0 as i32), (112u64));
    set_default_dma_ops((((((((&raw mut (reg_dma))) as *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize))) as *mut sde_hw_reg_dma));
}

