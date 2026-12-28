// ===========================================================================
// LAYER 1: Module Core Logic — sde_vbif
// Source: qcom/opensource/display-drivers/msm/sde/sde_vbif.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t50_trace_sde_perf_set_ot"]
    fn trace_sde_perf_set_ot(pnum: u32, xin_id: u32, rd_lim: u32, vbif_idx: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut sde_clk_ctrl_type_s: [*const u8; 20] = unsafe { { let mut __init: [*const u8; 20] = core::mem::zeroed();
__init[0] = ((b"NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"VIG0\0".as_ptr()) as *const u8);
__init[2] = ((b"VIG1\0".as_ptr()) as *const u8);
__init[3] = ((b"VIG2\0".as_ptr()) as *const u8);
__init[4] = ((b"VIG3\0".as_ptr()) as *const u8);
__init[5] = ((b"VIG4\0".as_ptr()) as *const u8);
__init[6] = ((b"VIG5\0".as_ptr()) as *const u8);
__init[7] = ((b"VIG6\0".as_ptr()) as *const u8);
__init[8] = ((b"VIG7\0".as_ptr()) as *const u8);
__init[9] = ((b"DMA0\0".as_ptr()) as *const u8);
__init[10] = ((b"DMA1\0".as_ptr()) as *const u8);
__init[11] = ((b"DMA2\0".as_ptr()) as *const u8);
__init[12] = ((b"DMA3\0".as_ptr()) as *const u8);
__init[13] = ((b"DMA4\0".as_ptr()) as *const u8);
__init[14] = ((b"DMA5\0".as_ptr()) as *const u8);
__init[15] = ((b"WB0\0".as_ptr()) as *const u8);
__init[16] = ((b"WB1\0".as_ptr()) as *const u8);
__init[17] = ((b"WB2\0".as_ptr()) as *const u8);
__init[18] = ((b"LUTDMA\0".as_ptr()) as *const u8);
__init[19] = ((b"IPCC_MSI\0".as_ptr()) as *const u8);
__init } };
}
use __globals::sde_clk_ctrl_type_s;

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_clk_register(mut sde_kms: *mut sde_kms, mut client: *mut sde_vbif_clk_client) -> i32 {
    let mut clk_ctrl: u32 = 0 as u32;
    if (((!(!(sde_kms).is_null()))) || ((!(!(client).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    clk_ctrl = (*(client)).clk_ctrl;
    if (!(((((clk_ctrl) > ((0 as u32)))) && (((clk_ctrl) < ((((20 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).hw = (*(client)).hw;
    ((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).clk_ctrl = clk_ctrl;
    memcpy((((((&raw mut ((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).ops)) as *mut sde_vbif_clk_ops)) as *mut core::ffi::c_void), (((((&raw mut (*(client)).ops)) as *mut sde_vbif_clk_ops)) as *const core::ffi::c_void), (16u64));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"registering hw:%pK clk_ctrl:%s\n\0".as_ptr()) as *const u8), (*(client)).hw, (*((((&raw mut (sde_clk_ctrl_type_s))) as *mut *const u8)).wrapping_offset((clk_ctrl) as isize)));
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 47
unsafe extern "C" fn _sde_vbif_setup_clk_supported(mut sde_kms: *mut sde_kms, mut clk_ctrl: u32) -> bool {
    let mut supported: bool = ((0 as i32)) != 0;
    let mut has_split_vbif: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0;
    if (!(((((clk_ctrl) > ((0 as u32)))) && (((clk_ctrl) < ((((20 as i32)) as u32))))))) {
        return ((0 as i32)) != 0;
    }
    if (((((((has_split_vbif) as i32)) != 0) && (((((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).ops).setup_clk_force_ctrl).is_some()))) || ((((!(has_split_vbif))) && ((((*((*(sde_kms)).hw_mdp)).ops).setup_clk_force_ctrl).is_some())))) {
        supported = ((1 as i32)) != 0;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"split_vbif:%d type:%s supported:%d\n\0".as_ptr()) as *const u8), ((has_split_vbif) as i32), (*((((&raw mut (sde_clk_ctrl_type_s))) as *mut *const u8)).wrapping_offset((clk_ctrl) as isize)), ((supported) as i32));
        } else {
            (0 as i32);
        }
    }
    return supported;
}

// source line 71
unsafe extern "C" fn _sde_vbif_get_clk_supported(mut sde_kms: *mut sde_kms, mut clk_ctrl: u32) -> bool {
    let mut supported: bool = ((0 as i32)) != 0;
    let mut has_split_vbif: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0;
    if (((((((has_split_vbif) as i32)) != 0) && (((((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).ops).get_clk_ctrl_status).is_some()))) || ((((!(has_split_vbif))) && ((((*((*(sde_kms)).hw_mdp)).ops).get_clk_ctrl_status).is_some())))) {
        supported = ((1 as i32)) != 0;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"split_vbif:%d type:%s supported:%d\n\0".as_ptr()) as *const u8), ((has_split_vbif) as i32), (*((((&raw mut (sde_clk_ctrl_type_s))) as *mut *const u8)).wrapping_offset((clk_ctrl) as isize)), ((supported) as i32));
        } else {
            (0 as i32);
        }
    }
    return supported;
}

// source line 93
unsafe extern "C" fn _sde_vbif_setup_clk_force_ctrl(mut sde_kms: *mut sde_kms, mut clk_ctrl: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw: *mut sde_hw_blk_reg_map = ((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).hw;
    let mut has_split_vbif: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0;
    if has_split_vbif {
        rc = (((((((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).ops).setup_clk_force_ctrl).unwrap_unchecked())(hw, clk_ctrl, enable)) as i32);
    } else {
        rc = ((((((*((*(sde_kms)).hw_mdp)).ops).setup_clk_force_ctrl).unwrap_unchecked())((*(sde_kms)).hw_mdp, clk_ctrl, enable)) as i32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"split_vbif:%d type:%s en:%d rc:%d\n\0".as_ptr()) as *const u8), ((has_split_vbif) as i32), (*((((&raw mut (sde_clk_ctrl_type_s))) as *mut *const u8)).wrapping_offset((clk_ctrl) as isize)), ((enable) as i32), rc);
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 118
unsafe extern "C" fn _sde_vbif_get_clk_ctrl_status(mut sde_kms: *mut sde_kms, mut clk_ctrl: u32, mut status: *mut bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw: *mut sde_hw_blk_reg_map = ((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).hw;
    let mut has_split_vbif: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0;
    if has_split_vbif {
        rc = (((((*((((&raw mut (*(sde_kms)).vbif_clk_clients)) as *mut sde_vbif_clk_client)).wrapping_offset((clk_ctrl) as isize))).ops).get_clk_ctrl_status).unwrap_unchecked())(hw, clk_ctrl, status);
    } else {
        rc = ((((*((*(sde_kms)).hw_mdp)).ops).get_clk_ctrl_status).unwrap_unchecked())((*(sde_kms)).hw_mdp, clk_ctrl, status);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"split_vbif:%d type:%s status:%d rc:%d\n\0".as_ptr()) as *const u8), ((has_split_vbif) as i32), (*((((&raw mut (sde_clk_ctrl_type_s))) as *mut *const u8)).wrapping_offset((clk_ctrl) as isize)), (((*(status))) as i32), rc);
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 142
unsafe extern "C" fn _sde_vbif_wait_for_xin_halt(mut vbif: *mut sde_hw_vbif, mut xin_id: u32) -> i32 {
    let mut timeout: i64 = 0 as i64;
    let mut status: bool = false;
    let mut rc: i32 = 0 as i32;
    if (((((!(!(vbif).is_null()))) || ((!(!((*(vbif)).cap).is_null()))))) || ((!((((*(vbif)).ops).get_xin_halt_status).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments vbif %d\n\0".as_ptr()) as *const u8), ((b"_sde_vbif_wait_for_xin_halt\0".as_ptr()) as *const u8), (149 as i32), (((!(!(vbif).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    timeout = ktime_add_us(ktime_get(), (((*((*(vbif)).cap)).xin_halt_timeout) as u64));
    {
        '__kf_loop_1: loop {
            status = ((((*(vbif)).ops).get_xin_halt_status).unwrap_unchecked())(vbif, xin_id);
            if status {
                break '__kf_loop_1;
            }
            if ((ktime_compare(((ktime_get()).wrapping_sub(timeout)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32))) {
                status = ((((*(vbif)).ops).get_xin_halt_status).unwrap_unchecked())(vbif, xin_id);
                break '__kf_loop_1;
            }
            usleep_range((((501 as i32)) as u64), (((1000 as i32)) as u64));
        }
    }
    if (!(status)) {
        rc = ((110 as i32)).wrapping_neg();
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]VBIF %d client %d not halting. TIMEDOUT.\n\0".as_ptr()) as *const u8), ((b"_sde_vbif_wait_for_xin_halt\0".as_ptr()) as *const u8), (168 as i32), (*(vbif)).idx, xin_id) };
    } else {
        rc = (0 as i32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VBIF %d client %d is halted\n\0".as_ptr()) as *const u8), (*(vbif)).idx, xin_id);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 178
unsafe extern "C" fn _sde_vbif_wait_for_axi_halt(mut vbif: *mut sde_hw_vbif) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((((!(!(vbif).is_null()))) || ((!(!((*(vbif)).cap).is_null()))))) || ((!((((*(vbif)).ops).get_axi_halt_status).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments vbif %d\n\0".as_ptr()) as *const u8), ((b"_sde_vbif_wait_for_axi_halt\0".as_ptr()) as *const u8), (183 as i32), (((!(!(vbif).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = ((((*(vbif)).ops).get_axi_halt_status).unwrap_unchecked())(vbif);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]VBIF %d AXI port(s) not halting. TIMEDOUT.\n\0".as_ptr()) as *const u8), ((b"_sde_vbif_wait_for_axi_halt\0".as_ptr()) as *const u8), (190 as i32), (*(vbif)).idx) };
    } else {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VBIF %d AXI port(s) halted\n\0".as_ptr()) as *const u8), (*(vbif)).idx);
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 204
unsafe extern "C" fn _sde_vbif_apply_dynamic_ot_limit(mut vbif: *mut sde_hw_vbif, mut ot_lim: *mut u32, mut params: *mut sde_vbif_set_ot_params) {
    let mut pps: u64 = 0 as u64;
    let mut tbl: *const sde_vbif_dynamic_ot_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_vbif_dynamic_ot_tbl);
    let mut i: u32 = 0 as u32;
    if (((!(!(vbif).is_null()))) || ((!(((((*((*(vbif)).cap)).features) & ((2 as u64)))) != 0)))) {
        return;
    }
    if (!((*(params)).is_wfd)) {
        return;
    }
    pps = (((*(params)).frame_rate) as u64);
    { let __old = pps; let __nv = __old.wrapping_mul((((*(params)).width) as u64)); pps = __nv; __nv };
    { let __old = pps; let __nv = __old.wrapping_mul((((*(params)).height) as u64)); pps = __nv; __nv };
    tbl = (if ((((*(params)).rd) as i32)) != 0 { (((&raw const (*((*(vbif)).cap)).dynamic_ot_rd_tbl)) as *const sde_vbif_dynamic_ot_tbl) } else { (((&raw const (*((*(vbif)).cap)).dynamic_ot_wr_tbl)) as *const sde_vbif_dynamic_ot_tbl) });
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(tbl)).count))) { break '__kf_loop_1; }
            if ((pps) <= (((*((*(tbl)).cfg).wrapping_offset((i) as isize))).pps)) {
                (*(ot_lim)) = ((*((*(tbl)).cfg).wrapping_offset((i) as isize))).ot_limit;
                break '__kf_loop_1;
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif:%d xin:%d w:%d h:%d fps:%d pps:%llu ot:%u\n\0".as_ptr()) as *const u8), (*(vbif)).idx, (*(params)).xin_id, (*(params)).width, (*(params)).height, (*(params)).frame_rate, pps, (*(ot_lim)));
        } else {
            (0 as i32);
        }
    }
}

// source line 244
unsafe extern "C" fn _sde_vbif_get_ot_limit(mut vbif: *mut sde_hw_vbif, mut params: *mut sde_vbif_set_ot_params) -> u32 {
    let mut ot_lim: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    '__lbl_exit: {
        ot_lim = (0 as u32);
        if (((!(!(vbif).is_null()))) || ((!(!((*(vbif)).cap).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments vbif %d\n\0".as_ptr()) as *const u8), ((b"_sde_vbif_get_ot_limit\0".as_ptr()) as *const u8), (251 as i32), (((!(!(vbif).is_null()))) as i32)) };
            return ((((22 as i32)).wrapping_neg()) as u32);
        }
        if ((((*((*(vbif)).cap)).default_ot_wr_limit) != 0) && ((!((*(params)).rd)))) {
            ot_lim = (*((*(vbif)).cap)).default_ot_wr_limit;
        } else {
            if ((((*((*(vbif)).cap)).default_ot_rd_limit) != 0) && (((((*(params)).rd) as i32)) != 0)) {
                ot_lim = (*((*(vbif)).cap)).default_ot_rd_limit;
            }
        }
        if ((ot_lim) == ((0 as u32))) {
            break '__lbl_exit;
        }
        _sde_vbif_apply_dynamic_ot_limit(vbif, (((&raw mut (ot_lim))) as *mut u32), params);
        if ((!(vbif).is_null()) && ((((*(vbif)).ops).get_limit_conf).is_some())) {
            val = ((((*(vbif)).ops).get_limit_conf).unwrap_unchecked())(vbif, (*(params)).xin_id, (*(params)).rd);
            if ((val) == (ot_lim)) {
                ot_lim = (0 as u32);
            }
        }
    } // label: exit
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif:%d xin:%d ot_lim:%d\n\0".as_ptr()) as *const u8), (*(vbif)).idx, (*(params)).xin_id, ot_lim);
        } else {
            (0 as i32);
        }
    }
    return ot_lim;
    0 as u32
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_set_ot_limit(mut sde_kms: *mut sde_kms, mut params: *mut sde_vbif_set_ot_params) {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut forced_on: bool = false;
    let mut ot_lim: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_exit: {
        vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
        forced_on = ((0 as i32)) != 0;
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_vbif_set_ot_limit\0".as_ptr()) as *const u8), (300 as i32)) };
            return;
        }
        if (!(sde_kms_is_vbif_operation_allowed(sde_kms))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif operations not permitted\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            return;
        }
        mdp = (*(sde_kms)).hw_mdp;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
                if ((!((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize))).is_null()) && ((((*((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize)))).idx) == ((*(params)).vbif_idx)))) {
                    vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
                    break '__kf_loop_1;
                }
            }
        }
        if (((!(!(vbif).is_null()))) || ((!(!(mdp).is_null())))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid arguments vbif %d mdp %d\n\0".as_ptr()) as *const u8), ((((vbif) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif)))) as i32), ((((mdp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp)))) as i32));
                } else {
                    (0 as i32);
                }
            }
            return;
        }
        if (((((!(_sde_vbif_setup_clk_supported(sde_kms, (*(params)).clk_ctrl)))) || ((!((((*(vbif)).ops).set_limit_conf).is_some()))))) || ((!((((*(vbif)).ops).set_xin_halt).is_some())))) {
            return;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((43 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((43 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return;
        }
        mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_set_ot_limit\0".as_ptr()) as *const u8), (335 as i32), (4 as i32), (*(vbif)).idx, (*(params)).xin_id, (3235823343 as u32));
        if (((((*(vbif)).ops).set_write_gather_en).is_some()) && ((!((*(params)).rd)))) {
            ((((*(vbif)).ops).set_write_gather_en).unwrap_unchecked())(vbif, (*(params)).xin_id);
        }
        ot_lim = ((_sde_vbif_get_ot_limit(vbif, params)) & ((((255 as i32)) as u32)));
        if ((ot_lim) == ((0 as u32))) {
            break '__lbl_exit;
        }
        trace_sde_perf_set_ot((*(params)).num, (*(params)).xin_id, ot_lim, (*(params)).vbif_idx);
        forced_on = (_sde_vbif_setup_clk_force_ctrl(sde_kms, (*(params)).clk_ctrl, ((1 as i32)) != 0)) != 0;
        ((((*(vbif)).ops).set_limit_conf).unwrap_unchecked())(vbif, (*(params)).xin_id, (*(params)).rd, ot_lim);
        ((((*(vbif)).ops).set_xin_halt).unwrap_unchecked())(vbif, (*(params)).xin_id, ((1 as i32)) != 0);
        ret = _sde_vbif_wait_for_xin_halt(vbif, (*(params)).xin_id);
        if (ret) != 0 {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_set_ot_limit\0".as_ptr()) as *const u8), (357 as i32), ((-1i128) as i32), (*(vbif)).idx, (*(params)).xin_id, (3235823343 as u32));
        }
        ((((*(vbif)).ops).set_xin_halt).unwrap_unchecked())(vbif, (*(params)).xin_id, ((0 as i32)) != 0);
        if forced_on {
            _sde_vbif_setup_clk_force_ctrl(sde_kms, (*(params)).clk_ctrl, ((0 as i32)) != 0);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mdp_vbif_lock(mut parent_pdev: *mut platform_device, mut enable: bool) {
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut i: i32 = 0 as i32;
    ddev = ((platform_get_drvdata(((parent_pdev) as *const platform_device))) as *mut drm_device);
    if (((!(!(ddev).is_null()))) || ((!(!((if ((!(ddev).is_null()) && (!((*(ddev)).dev_private).is_null())) { (*((((*(ddev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid drm device\n\0".as_ptr()) as *const u8), ((b"mdp_vbif_lock\0".as_ptr()) as *const u8), (377 as i32)) };
        return;
    }
    sde_kms = { {
}
((((((((if ((!(ddev).is_null()) && (!((*(ddev)).dev_private).is_null())) { (*((((*(ddev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize))).is_null()) && ((((*((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize)))).idx) == ((0 as u32))))) {
                vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(vbif).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid vbif structure\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if enable {
        mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    } else {
        mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    }
}

// source line 403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_set_xin_halt(mut sde_kms: *mut sde_kms, mut params: *mut sde_vbif_set_xin_halt_params) -> bool {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut forced_on: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((!(!(sde_kms).is_null()))) || ((!(!(params).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_vbif_set_xin_halt\0".as_ptr()) as *const u8), (412 as i32)) };
        return ((0 as i32)) != 0;
    }
    if (!(sde_kms_is_vbif_operation_allowed(sde_kms))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif operations not permitted\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((1 as i32)) != 0;
    }
    mdp = (*(sde_kms)).hw_mdp;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize))).is_null()) && ((((*((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize)))).idx) == ((*(params)).vbif_idx)))) {
                vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
                break '__kf_loop_1;
            }
        }
    }
    if (((!(!(vbif).is_null()))) || ((!(!(mdp).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid arguments vbif %d mdp %d\n\0".as_ptr()) as *const u8), ((((vbif) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif)))) as i32), ((((mdp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp)))) as i32));
            } else {
                (0 as i32);
            }
        }
        return ((0 as i32)) != 0;
    }
    if (((!(_sde_vbif_setup_clk_supported(sde_kms, (*(params)).clk_ctrl)))) || ((!((((*(vbif)).ops).set_xin_halt).is_some())))) {
        return ((0 as i32)) != 0;
    }
    mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_set_xin_halt\0".as_ptr()) as *const u8), (443 as i32), (4 as i32), (*(vbif)).idx, (*(params)).xin_id, (3235823343 as u32));
    if (*(params)).enable {
        forced_on = (_sde_vbif_setup_clk_force_ctrl(sde_kms, (*(params)).clk_ctrl, ((1 as i32)) != 0)) != 0;
        ((((*(vbif)).ops).set_xin_halt).unwrap_unchecked())(vbif, (*(params)).xin_id, ((1 as i32)) != 0);
        ret = _sde_vbif_wait_for_xin_halt(vbif, (*(params)).xin_id);
        if (ret) != 0 {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_set_xin_halt\0".as_ptr()) as *const u8), (452 as i32), ((-1i128) as i32), (*(vbif)).idx, (*(params)).xin_id, (60333 as i32), (3235823343 as u32));
        }
    } else {
        ((((*(vbif)).ops).set_xin_halt).unwrap_unchecked())(vbif, (*(params)).xin_id, ((0 as i32)) != 0);
        if (*(params)).forced_on {
            _sde_vbif_setup_clk_force_ctrl(sde_kms, (*(params)).clk_ctrl, ((0 as i32)) != 0);
        }
    }
    mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    return forced_on;
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_get_xin_status(mut sde_kms: *mut sde_kms, mut params: *mut sde_vbif_get_xin_status_params) -> bool {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut status: bool = false;
    if (((!(!(sde_kms).is_null()))) || ((!(!(params).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_vbif_get_xin_status\0".as_ptr()) as *const u8), (474 as i32)) };
        return ((0 as i32)) != 0;
    }
    if (!(sde_kms_is_vbif_operation_allowed(sde_kms))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif operations not permitted\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((1 as i32)) != 0;
    }
    mdp = (*(sde_kms)).hw_mdp;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize))).is_null()) && ((((*((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize)))).idx) == ((*(params)).vbif_idx)))) {
                vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
                break '__kf_loop_1;
            }
        }
    }
    if (((!(!(vbif).is_null()))) || ((!(!(mdp).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid arguments vbif:%d mdp:%d vbif idx:%d\n\0".as_ptr()) as *const u8), ((((vbif) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif)))) as i32), ((((mdp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp)))) as i32), (*(params)).vbif_idx);
            } else {
                (0 as i32);
            }
        }
        return ((0 as i32)) != 0;
    }
    if (((!(_sde_vbif_get_clk_supported(sde_kms, (*(params)).clk_ctrl)))) || ((!((((*(vbif)).ops).get_xin_halt_status).is_some())))) {
        return ((0 as i32)) != 0;
    }
    mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_get_xin_status\0".as_ptr()) as *const u8), (504 as i32), (4 as i32), (*(vbif)).idx, (*(params)).xin_id, (3235823343 as u32));
    status = ((((*(vbif)).ops).get_xin_halt_status).unwrap_unchecked())(vbif, (*(params)).xin_id);
    if status {
        rc = _sde_vbif_get_clk_ctrl_status(sde_kms, (*(params)).clk_ctrl, (((&raw mut (status))) as *mut bool));
        status = ((if ((rc) < ((0 as i32))) { (0 as i32) } else { (((!(status))) as i32) })) != 0;
    }
    mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    return status;
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_set_qos_remap(mut sde_kms: *mut sde_kms, mut params: *mut sde_vbif_set_qos_params) {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut forced_on: bool = ((0 as i32)) != 0;
    let mut qos_tbl: *const sde_vbif_qos_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_vbif_qos_tbl);
    let mut i: i32 = 0 as i32;
    let mut nlvl: u32 = 0 as u32;
    if (((((!(!(sde_kms).is_null()))) || ((!(!(params).is_null()))))) || ((!(!((*(sde_kms)).hw_mdp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_vbif_set_qos_remap\0".as_ptr()) as *const u8), (528 as i32)) };
        return;
    }
    if (!(sde_kms_is_vbif_operation_allowed(sde_kms))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif operations not permitted\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    mdp = (*(sde_kms)).hw_mdp;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize))).is_null()) && ((((*((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize)))).idx) == ((*(params)).vbif_idx)))) {
                vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
                break '__kf_loop_1;
            }
        }
    }
    if (((!(!(vbif).is_null()))) || ((!(!((*(vbif)).cap).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid vbif %d\n\0".as_ptr()) as *const u8), ((b"sde_vbif_set_qos_remap\0".as_ptr()) as *const u8), (548 as i32), (*(params)).vbif_idx) };
        return;
    }
    if (((!((((*(vbif)).ops).set_qos_remap).is_some()))) || ((!(_sde_vbif_setup_clk_supported(sde_kms, (*(params)).clk_ctrl))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"qos remap not supported\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (((*(params)).client_type) > ((((7 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid client type:%d\n\0".as_ptr()) as *const u8), ((b"sde_vbif_set_qos_remap\0".as_ptr()) as *const u8), (558 as i32), (*(params)).client_type) };
        return;
    }
    qos_tbl = (((((((&raw const (*((*(vbif)).cap)).qos_tbl)) as *const sde_vbif_qos_tbl)).wrapping_offset(((*(params)).client_type) as isize))) as *const sde_vbif_qos_tbl);
    if (((!(((*(qos_tbl)).count) != 0))) || ((!(!((*(qos_tbl)).priority_lvl).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"qos tbl not defined\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    forced_on = (_sde_vbif_setup_clk_force_ctrl(sde_kms, (*(params)).clk_ctrl, ((1 as i32)) != 0)) != 0;
    nlvl = { let __a: u32 = (*(qos_tbl)).count; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (nlvl))) { break '__kf_loop_2; }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif:%d xin:%d rp_remap:%d/%d, lv_remap:%d/%d\n\0".as_ptr()) as *const u8), (*(params)).vbif_idx, (*(params)).xin_id, i, (*((*(qos_tbl)).priority_lvl).wrapping_offset((i) as isize)), ((((i) as u32)).wrapping_add(nlvl)), (*((*(qos_tbl)).priority_lvl).wrapping_offset((((((i) as u32)).wrapping_add(nlvl))) as isize)));
                } else {
                    (0 as i32);
                }
            }
            ((((*(vbif)).ops).set_qos_remap).unwrap_unchecked())(vbif, (*(params)).xin_id, ((i) as u32), (*((*(qos_tbl)).priority_lvl).wrapping_offset((i) as isize)), (*((*(qos_tbl)).priority_lvl).wrapping_offset((((((i) as u32)).wrapping_add(nlvl))) as isize)));
        }
    }
    if forced_on {
        _sde_vbif_setup_clk_force_ctrl(sde_kms, (*(params)).clk_ctrl, ((0 as i32)) != 0);
    }
    mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_clear_errors(mut sde_kms: *mut sde_kms) {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut i: u32 = 0 as u32;
    let mut pnd: u32 = 0 as u32;
    let mut src: u32 = 0 as u32;
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_vbif_clear_errors\0".as_ptr()) as *const u8), (593 as i32)) };
        return;
    }
    if (!(sde_kms_is_vbif_operation_allowed(sde_kms))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif operations not permitted\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
            if ((!(vbif).is_null()) && ((((*(vbif)).ops).clear_errors).is_some())) {
                mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
                ((((*(vbif)).ops).clear_errors).unwrap_unchecked())(vbif, (((&raw mut (pnd))) as *mut u32), (((&raw mut (src))) as *mut u32));
                if (((pnd) != 0) || ((src) != 0)) {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_clear_errors\0".as_ptr()) as *const u8), (608 as i32), ((-1i128) as i32), i, pnd, src, (3235823343 as u32));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VBIF %d: pnd 0x%X, src 0x%X\n\0".as_ptr()) as *const u8), (*(vbif)).idx, pnd, src);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
            }
        }
    }
}

// source line 617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_init_memtypes(mut sde_kms: *mut sde_kms) {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_vbif_init_memtypes\0".as_ptr()) as *const u8), (623 as i32)) };
        return;
    }
    if (!(sde_kms_is_vbif_operation_allowed(sde_kms))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif operations not permitted\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
            if ((((!(vbif).is_null()) && (!((*(vbif)).cap).is_null()))) && ((((*(vbif)).ops).set_mem_type).is_some())) {
                mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*((*(vbif)).cap)).memtype_count))) { break '__kf_loop_2; }
                        ((((*(vbif)).ops).set_mem_type).unwrap_unchecked())(vbif, ((j) as u32), (*((((&raw const (*((*(vbif)).cap)).memtype)) as *const u32)).wrapping_offset((j) as isize)));
                    }
                }
                mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
            }
        }
    }
}

// source line 644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_axi_halt_request(mut sde_kms: *mut sde_kms) {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut i: i32 = 0 as i32;
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_vbif_axi_halt_request\0".as_ptr()) as *const u8), (650 as i32)) };
        return;
    }
    if (!(sde_kms_is_vbif_operation_allowed(sde_kms))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif operations not permitted\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((43 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((43 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize));
            if ((((!(vbif).is_null()) && (!((*(vbif)).cap).is_null()))) && ((((*(vbif)).ops).set_axi_halt).is_some())) {
                mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
                ((((*(vbif)).ops).set_axi_halt).unwrap_unchecked())(vbif);
                _sde_vbif_wait_for_axi_halt(vbif);
                mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
            }
        }
    }
}

// source line 673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_halt_xin_mask(mut sde_kms: *mut sde_kms, mut xin_id_mask: u32, mut halt: bool) -> i32 {
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    let mut i: i32 = (0 as i32);
    let mut status: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_vbif_halt_xin_mask\0".as_ptr()) as *const u8), (680 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset(((0 as i32)) as isize));
    if (((!((((*(vbif)).ops).get_xin_halt_status).is_some()))) || ((!((((*(vbif)).ops).set_xin_halt).is_some())))) {
        return (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_halt_xin_mask\0".as_ptr()) as *const u8), (689 as i32), ((-1i128) as i32), xin_id_mask, ((halt) as i32), (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            if (((((xin_id_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                if (!(halt)) {
                    ((((*(vbif)).ops).set_xin_halt).unwrap_unchecked())(vbif, ((i) as u32), ((0 as i32)) != 0);
                    continue '__kf_loop_1;
                }
                status = ((((((*(vbif)).ops).get_xin_halt_status).unwrap_unchecked())(vbif, ((i) as u32))) as i32);
                if (status) != 0 {
                    continue '__kf_loop_1;
                }
                ((((*(vbif)).ops).set_xin_halt).unwrap_unchecked())(vbif, ((i) as u32), ((1 as i32)) != 0);
                rc = _sde_vbif_wait_for_xin_halt(vbif, ((i) as u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]xin_halt failed for xin:%d, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_vbif_halt_xin_mask\0".as_ptr()) as *const u8), (709 as i32), i, rc) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_vbif_halt_xin_mask\0".as_ptr()) as *const u8), (710 as i32), ((-1i128) as i32), xin_id_mask, i, rc, (60333 as i32), (3235823343 as u32));
                    return rc;
                }
            }
        }
    }
    return (0 as i32);
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vbif_setup_clk_force_ctrl(mut sde_kms: *mut sde_kms, mut clk_ctrl: u32, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut vbif: *mut sde_hw_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    vbif = (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset(((0 as i32)) as isize));
    if (!(!(vbif).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    ret = _sde_vbif_setup_clk_force_ctrl(sde_kms, clk_ctrl, enable);
    mutex_unlock((((&raw mut (*(vbif)).mutex)) as *mut mutex));
    return ret;
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_debugfs_vbif_destroy(mut sde_kms: *mut sde_kms) {
    debugfs_remove((*(sde_kms)).debugfs_vbif);
    (*(sde_kms)).debugfs_vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_debugfs_vbif_init(mut sde_kms: *mut sde_kms, mut debugfs_root: *mut dentry) -> i32 {
    let mut vbif_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut debugfs_vbif: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    (*(sde_kms)).debugfs_vbif = debugfs_create_dir(((b"vbif\0".as_ptr()) as *const u8), debugfs_root);
    if (!(!((*(sde_kms)).debugfs_vbif).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create vbif debugfs\n\0".as_ptr()) as *const u8), ((b"sde_debugfs_vbif_init\0".as_ptr()) as *const u8), (754 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(sde_kms)).catalog)).vbif_count))) { break '__kf_loop_1; }
            let mut vbif: *mut sde_vbif_cfg = (((((((&raw mut (*((*(sde_kms)).catalog)).vbif)) as *mut sde_vbif_cfg)).wrapping_offset((i) as isize))) as *mut sde_vbif_cfg);
            snprintf((((&raw mut (vbif_name))) as *mut u8), (32u64), ((b"%d\0".as_ptr()) as *const u8), (*(vbif)).id);
            debugfs_vbif = debugfs_create_dir((((((&raw mut (vbif_name))) as *mut u8)) as *const u8), (*(sde_kms)).debugfs_vbif);
            debugfs_create_u32(((b"features\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((((&raw mut (*(vbif)).features)) as *mut u64)) as *mut u32));
            debugfs_create_u32(((b"xin_halt_timeout\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((&raw mut (*(vbif)).xin_halt_timeout)) as *mut u32));
            debugfs_create_u32(((b"default_rd_ot_limit\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((&raw mut (*(vbif)).default_ot_rd_limit)) as *mut u32));
            debugfs_create_u32(((b"default_wr_ot_limit\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((&raw mut (*(vbif)).default_ot_wr_limit)) as *mut u32));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*(vbif)).dynamic_ot_rd_tbl).count))) { break '__kf_loop_2; }
                    let mut cfg: *mut sde_vbif_dynamic_ot_cfg = ((((((*(vbif)).dynamic_ot_rd_tbl).cfg).wrapping_offset((j) as isize))) as *mut sde_vbif_dynamic_ot_cfg);
                    snprintf((((&raw mut (vbif_name))) as *mut u8), (32u64), ((b"dynamic_ot_rd_%d_pps\0".as_ptr()) as *const u8), j);
                    debugfs_create_u64((((((&raw mut (vbif_name))) as *mut u8)) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((&raw mut (*(cfg)).pps)) as *mut u64));
                    snprintf((((&raw mut (vbif_name))) as *mut u8), (32u64), ((b"dynamic_ot_rd_%d_ot_limit\0".as_ptr()) as *const u8), j);
                    debugfs_create_u32((((((&raw mut (vbif_name))) as *mut u8)) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((&raw mut (*(cfg)).ot_limit)) as *mut u32));
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*(vbif)).dynamic_ot_wr_tbl).count))) { break '__kf_loop_3; }
                    let mut cfg: *mut sde_vbif_dynamic_ot_cfg = ((((((*(vbif)).dynamic_ot_wr_tbl).cfg).wrapping_offset((j) as isize))) as *mut sde_vbif_dynamic_ot_cfg);
                    snprintf((((&raw mut (vbif_name))) as *mut u8), (32u64), ((b"dynamic_ot_wr_%d_pps\0".as_ptr()) as *const u8), j);
                    debugfs_create_u64((((((&raw mut (vbif_name))) as *mut u8)) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((&raw mut (*(cfg)).pps)) as *mut u64));
                    snprintf((((&raw mut (vbif_name))) as *mut u8), (32u64), ((b"dynamic_ot_wr_%d_ot_limit\0".as_ptr()) as *const u8), j);
                    debugfs_create_u32((((((&raw mut (vbif_name))) as *mut u8)) as *const u8), (((256 as i32)) as u16), debugfs_vbif, (((&raw mut (*(cfg)).ot_limit)) as *mut u32));
                }
            }
        }
    }
    return (0 as i32);
}

