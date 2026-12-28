// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_top
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_top.c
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
    pub static mut ppb_offset_map: [i32; 14] = unsafe { { let mut __init: [i32; 14] = core::mem::zeroed();
__init[0] = (1 as i32);
__init[1] = (0 as i32);
__init[2] = (3 as i32);
__init[3] = (2 as i32);
__init[4] = (5 as i32);
__init[5] = (4 as i32);
__init[6] = (7 as i32);
__init[7] = (7 as i32);
__init[8] = (6 as i32);
__init[9] = (6 as i32);
__init[10] = ((1 as i32)).wrapping_neg();
__init[11] = ((1 as i32)).wrapping_neg();
__init } };
}
use __globals::ppb_offset_map;

// source line 128
unsafe extern "C" fn sde_hw_setup_split_pipe(mut mdp: *mut sde_hw_mdp, mut cfg: *mut split_pipe_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut upper_pipe: u32 = (0 as u32);
    let mut lower_pipe: u32 = (0 as u32);
    if (((!(!(mdp).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(mdp)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw const (*((*(mdp)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw const (*((*(mdp)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) && (((((*(cfg)).en) as i32)) != 0)) {
        if (((*(cfg)).mode) == ((((1 as i32)) as u32))) {
            { let __old = lower_pipe; let __nv = (__old | ((((((1 as u64)) << (((*((*(mdp)).caps)).smart_panel_align_mode) as u32))) as u32))); lower_pipe = __nv; __nv };
            upper_pipe = lower_pipe;
            if (((*(cfg)).pp_split_slave) != ((((13 as i32)) as u32))) {
                lower_pipe = (((4 as u64)) as u32);
            }
        }
    } else {
        if (*(cfg)).en {
            if (((*(cfg)).mode) == ((((1 as i32)) as u32))) {
                lower_pipe = (((2 as u64)) as u32);
                if (((*(cfg)).intf) == ((((3 as i32)) as u32))) {
                    { let __old = lower_pipe; let __nv = (__old | ((((16 as u64)) as u32))); lower_pipe = __nv; __nv };
                } else {
                    { let __old = lower_pipe; let __nv = (__old | ((((256 as u64)) as u32))); lower_pipe = __nv; __nv };
                }
                if (((*(cfg)).pp_split_slave) != ((((13 as i32)) as u32))) {
                    lower_pipe = (((4 as u64)) as u32);
                }
                upper_pipe = lower_pipe;
                { let __old = lower_pipe; let __nv = (__old | ((((((1 as u64)) << (((*((*(mdp)).caps)).smart_panel_align_mode) as u32))) as u32))); lower_pipe = __nv; __nv };
            } else {
                if (((*(cfg)).intf) == ((((3 as i32)) as u32))) {
                    lower_pipe = (((16 as u64)) as u32);
                    upper_pipe = (((256 as u64)) as u32);
                } else {
                    lower_pipe = (((256 as u64)) as u32);
                    upper_pipe = (((16 as u64)) as u32);
                }
            }
        }
    }
    sde_reg_write(c, (((40 as i32)) as u32), (((if ((((*(cfg)).split_flush_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32), ((b"SSPP_SPARE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((1008 as i32)) as u32), lower_pipe, ((b"SPLIT_DISPLAY_LOWER_PIPE_CTRL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((760 as i32)) as u32), upper_pipe, ((b"SPLIT_DISPLAY_UPPER_PIPE_CTRL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((756 as i32)) as u32), (((((((*(cfg)).en) as i32)) & ((1 as i32)))) as u32), ((b"SPLIT_DISPLAY_EN\0".as_ptr()) as *const u8));
}

// source line 184
unsafe extern "C" fn sde_hw_setup_pp_split(mut mdp: *mut sde_hw_mdp, mut cfg: *mut split_pipe_cfg) {
    let mut ppb_config: u32 = (0 as u32);
    let mut ppb_control: u32 = (0 as u32);
    if (((!(!(mdp).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    if ((((((*(cfg)).en) as i32)) != 0) && ((((*(cfg)).pp_split_slave) != ((((13 as i32)) as u32))))) {
        { let __old = ppb_config; let __nv = (__old | ((((((((*(cfg)).pp_split_slave).wrapping_sub((((1 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) << (((20 as i32)) as u32)))); ppb_config = __nv; __nv };
        { let __old = ppb_config; let __nv = (__old | ((((65536 as u64)) as u32))); ppb_config = __nv; __nv };
        ppb_control = (((32 as u64)) as u32);
    }
    if ((*(cfg)).pp_split_index) != 0 {
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((820 as i32)) as u32), (0 as u32), ((b"PPB0_CONFIG\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((816 as i32)) as u32), (0 as u32), ((b"PPB0_CNTL\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((828 as i32)) as u32), ppb_config, ((b"PPB1_CONFIG\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((824 as i32)) as u32), ppb_control, ((b"PPB1_CNTL\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((820 as i32)) as u32), ppb_config, ((b"PPB0_CONFIG\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((816 as i32)) as u32), ppb_control, ((b"PPB0_CNTL\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((828 as i32)) as u32), (0 as u32), ((b"PPB1_CONFIG\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((824 as i32)) as u32), (0 as u32), ((b"PPB1_CNTL\0".as_ptr()) as *const u8));
    }
}

// source line 212
unsafe extern "C" fn sde_hw_setup_dpu_sync_intf_mux(mut mdp: *mut sde_hw_mdp, mut intf_idx: i32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(mdp).is_null())) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((1064 as i32)) as u32), ((intf_idx) as u32), ((b"MDP_DPU_SYNC_INTF_MUX\0".as_ptr()) as *const u8));
}

// source line 223
unsafe extern "C" fn sde_hw_setup_cdm_output(mut mdp: *mut sde_hw_mdp, mut cfg: *mut cdm_output_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut out_ctl: u32 = (0 as u32);
    if (((!(!(mdp).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    if (*(cfg)).wb_en {
        { let __old = out_ctl; let __nv = (__old | ((((16777216 as u64)) as u32))); out_ctl = __nv; __nv };
    } else {
        if (*(cfg)).intf_en {
            { let __old = out_ctl; let __nv = (__old | ((((524288 as u64)) as u32))); out_ctl = __nv; __nv };
        }
    }
    sde_reg_write(c, (((1040 as i32)) as u32), out_ctl, ((b"MDP_OUT_CTL_0\0".as_ptr()) as *const u8));
}

// source line 242
unsafe extern "C" fn sde_hw_setup_clk_force_ctrl(mut mdp: *mut sde_hw_mdp, mut clk_ctrl: u32, mut enable: bool) -> bool {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_off: u32 = 0 as u32;
    let mut bit_off: u32 = 0 as u32;
    let mut reg_val: u32 = 0 as u32;
    let mut new_val: u32 = 0 as u32;
    let mut clk_forced_on: bool = false;
    if (!(!(mdp).is_null())) {
        return ((0 as i32)) != 0;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    if ((((clk_ctrl) <= ((0 as u32)))) || (((clk_ctrl) >= ((((20 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    reg_off = ((*((((&raw const (*((*(mdp)).caps)).clk_ctrls)) as *const sde_clk_ctrl_reg)).wrapping_offset((clk_ctrl) as isize))).reg_off;
    bit_off = ((*((((&raw const (*((*(mdp)).caps)).clk_ctrls)) as *const sde_clk_ctrl_reg)).wrapping_offset((clk_ctrl) as isize))).bit_off;
    reg_val = ((sde_reg_read(c, reg_off)) as u32);
    if enable {
        new_val = ((((((reg_val) as u64)) | ((((1 as u64)) << ((bit_off) as u32))))) as u32);
    } else {
        new_val = ((((((reg_val) as u64)) & ((!((((1 as u64)) << ((bit_off) as u32))))))) as u32);
    }
    sde_reg_write(c, reg_off, new_val, ((b"reg_off\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    clk_forced_on = (!((((((reg_val) as u64)) & ((((1 as u64)) << ((bit_off) as u32))))) != 0));
    return clk_forced_on;
}

// source line 276
unsafe extern "C" fn sde_hw_get_clk_ctrl_status(mut mdp: *mut sde_hw_mdp, mut clk_ctrl: u32, mut status: *mut bool) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_off: u32 = 0 as u32;
    let mut bit_off: u32 = 0 as u32;
    if (!(!(mdp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    if ((((((clk_ctrl) <= ((0 as u32)))) || (((clk_ctrl) >= ((((20 as i32)) as u32)))))) || ((!((((*((((&raw const (*((*(mdp)).caps)).clk_status)) as *const sde_clk_ctrl_reg)).wrapping_offset((clk_ctrl) as isize))).reg_off) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    reg_off = ((*((((&raw const (*((*(mdp)).caps)).clk_status)) as *const sde_clk_ctrl_reg)).wrapping_offset((clk_ctrl) as isize))).reg_off;
    bit_off = ((*((((&raw const (*((*(mdp)).caps)).clk_status)) as *const sde_clk_ctrl_reg)).wrapping_offset((clk_ctrl) as isize))).bit_off;
    (*(status)) = (((((sde_reg_read(c, reg_off)) as u64)) & ((((1 as u64)) << ((bit_off) as u32))))) != 0;
    return (0 as i32);
}

// source line 298
unsafe extern "C" fn _update_vsync_source(mut mdp: *mut sde_hw_mdp, mut cfg: *mut sde_vsync_source_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg: u32 = 0 as u32;
    let mut wd_load_value: u32 = 0 as u32;
    let mut wd_ctl: u32 = 0 as u32;
    let mut wd_ctl2: u32 = 0 as u32;
    if (((!(!(mdp).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    if (((((*(cfg)).vsync_source) >= ((((11 as i32)) as u32)))) && ((((*(cfg)).vsync_source) <= ((((15 as i32)) as u32))))) {
        match (((*(cfg)).vsync_source) as i128) {
            11 => '__kf_sw_1: {
                wd_load_value = (((1096 as i32)) as u32);
                wd_ctl = (((1088 as i32)) as u32);
                wd_ctl2 = (((1092 as i32)) as u32);
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                wd_load_value = (((1080 as i32)) as u32);
                wd_ctl = (((1072 as i32)) as u32);
                wd_ctl2 = (((1076 as i32)) as u32);
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                wd_load_value = (((1064 as i32)) as u32);
                wd_ctl = (((1056 as i32)) as u32);
                wd_ctl2 = (((1060 as i32)) as u32);
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                wd_load_value = (((920 as i32)) as u32);
                wd_ctl = (((912 as i32)) as u32);
                wd_ctl2 = (((916 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                wd_load_value = (((904 as i32)) as u32);
                wd_ctl = (((896 as i32)) as u32);
                wd_ctl2 = (((900 as i32)) as u32);
                break '__kf_sw_1;
            },
        }
        sde_reg_write(c, wd_load_value, { let __a: u32 = (((19200000 as i32)) as u32); let __b: u32 = (((((16 as i32)) as u32)).wrapping_mul((*(cfg)).frame_rate)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((b"wd_load_value\0".as_ptr()) as *const u8));
        sde_reg_write(c, wd_ctl, (((1 as u64)) as u32), ((b"wd_ctl\0".as_ptr()) as *const u8));
        reg = ((sde_reg_read(c, wd_ctl2)) as u32);
        { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
        { let __old = reg; let __nv = (__old | ((((1 as u64)) as u32))); reg = __nv; __nv };
        sde_reg_write(c, wd_ctl2, reg, ((b"wd_ctl2\0".as_ptr()) as *const u8));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 353
unsafe extern "C" fn sde_hw_setup_flush_sync_intf_mux(mut mdp: *mut sde_hw_mdp, mut intf_idx: i32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(mdp).is_null())) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((1068 as i32)) as u32), ((intf_idx) as u32), ((b"MDP_FLUSH_SYNC_INTF_MUX\0".as_ptr()) as *const u8));
}

// source line 365
unsafe extern "C" fn sde_hw_setup_vsync_source(mut mdp: *mut sde_hw_mdp, mut cfg: *mut sde_vsync_source_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    static pp_offset: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((12 as i32)) as u32);
__init[1] = (((8 as i32)) as u32);
__init[2] = (((4 as i32)) as u32);
__init[3] = (((19 as i32)) as u32);
__init[4] = (((24 as i32)) as u32);
__init } };
    if (((((!(!(mdp).is_null()))) || ((!(!(cfg).is_null()))))) || ((((((*(cfg)).pp_count) as u64)) > ((14 as u64))))) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    reg = ((sde_reg_read(c, (((1044 as i32)) as u32))) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cfg)).pp_count))) { break '__kf_loop_1; }
            let mut pp_idx: i32 = (((((*((((&raw mut (*(cfg)).ppnumber)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_sub((((1 as i32)) as u32)))) as i32);
            if ((((pp_idx) as u64)) >= ((14 as u64))) {
                continue '__kf_loop_1;
            }
            { let __old = reg; let __nv = (__old & ((((!((((15 as i32)) << (((*((((&raw const (pp_offset))) as *const u32)).wrapping_offset((pp_idx) as isize))) as u32))))) as u32))); reg = __nv; __nv };
            { let __old = reg; let __nv = (__old | ((((((*(cfg)).vsync_source) & ((((15 as i32)) as u32)))) << (((*((((&raw const (pp_offset))) as *const u32)).wrapping_offset((pp_idx) as isize))) as u32)))); reg = __nv; __nv };
        }
    }
    sde_reg_write(c, (((1044 as i32)) as u32), reg, ((b"MDP_VSYNC_SEL\0".as_ptr()) as *const u8));
    _update_vsync_source(mdp, cfg);
}

// source line 391
unsafe extern "C" fn sde_hw_setup_vsync_source_v1(mut mdp: *mut sde_hw_mdp, mut cfg: *mut sde_vsync_source_cfg) {
    _update_vsync_source(mdp, cfg);
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_reset_ubwc(mut mdp: *mut sde_hw_mdp, mut m: *mut sde_mdss_cfg) {
    let mut c: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut ubwc_dec_version: u32 = 0 as u32;
    let mut ubwc_enc_version: u32 = 0 as u32;
    let mut reg: u32 = 0 as u32;
    if (((!(!(mdp).is_null()))) || ((!(!(m).is_null())))) {
        return;
    }
    c = (*(mdp)).hw;
    (c).blk_off = (0 as u32);
    ubwc_dec_version = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((88 as i32)) as u32))) as u32);
    ubwc_enc_version = (*(m)).ubwc_rev;
    if ((((ubwc_dec_version) >> (((28 as i32)) as u32))) >= ((((4 as i32)) as u32))) {
        let mut ver: u32 = (0 as u32);
        let mut mode: u32 = (0 as u32);
        let mut reg: u32 = ((((((((((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_swizzle) & ((((7 as i32)) as u32)))) | (((((((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_static) & ((((1 as i32)) as u32)))) << (((3 as i32)) as u32))))) | (((((((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).highest_bank_bit) & ((((7 as i32)) as u32)))) << (((4 as i32)) as u32))))) | ((((((*(m)).macrotile_mode) & ((((1 as i32)) as u32)))) << (((12 as i32)) as u32))));
        if ((((ubwc_enc_version) >> (((28 as i32)) as u32))) == ((((5 as i32)) as u32))) {
            ver = (((4 as i32)) as u32);
            mode = (((1 as i32)) as u32);
        } else {
            if ((((ubwc_enc_version) >> (((16 as i32)) as u32))) == ((((16387 as i32)) as u32))) {
                ver = (((3 as i32)) as u32);
                mode = (((1 as i32)) as u32);
            } else {
                ver = (((2 as i32)) as u32);
                mode = (((1 as i32)) as u32);
            }
        }
        sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((324 as i32)) as u32), reg, ((b"UBWC_STATIC\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((336 as i32)) as u32), ver, ((b"UBWC_CTRL_2\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((340 as i32)) as u32), mode, ((b"UBWC_PREDICTION_MODE\0".as_ptr()) as *const u8));
    } else {
        if ((((ubwc_dec_version) >> (((16 as i32)) as u32))) == ((((8192 as i32)) as u32))) {
            sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((324 as i32)) as u32), ((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_static, ((b"UBWC_STATIC\0".as_ptr()) as *const u8));
        } else {
            if ((((ubwc_dec_version) >> (((16 as i32)) as u32))) == ((((12288 as i32)) as u32))) {
                reg = ((((((((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_static) | (((((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_swizzle) & ((((1 as i32)) as u32)))))) | (((((((*((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).highest_bank_bit) & ((((3 as i32)) as u32)))) << (((4 as i32)) as u32))))) | ((((((*(m)).macrotile_mode) & ((((1 as i32)) as u32)))) << (((12 as i32)) as u32))));
                if ((((ubwc_enc_version) >> (((16 as i32)) as u32))) == ((((12288 as i32)) as u32))) {
                    { let __old = reg; let __nv = (__old | ((((1024 as u64)) as u32))); reg = __nv; __nv };
                }
                if ((((ubwc_enc_version) >> (((16 as i32)) as u32))) == ((((4096 as i32)) as u32))) {
                    { let __old = reg; let __nv = (__old | ((((256 as u64)) as u32))); reg = __nv; __nv };
                }
                sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((324 as i32)) as u32), reg, ((b"UBWC_STATIC\0".as_ptr()) as *const u8));
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported ubwc decoder version 0x%08x\n\0".as_ptr()) as *const u8), ((b"sde_hw_reset_ubwc\0".as_ptr()) as *const u8), (451 as i32), ubwc_dec_version) };
            }
        }
    }
}

// source line 455
unsafe extern "C" fn sde_hw_intf_audio_select(mut mdp: *mut sde_hw_mdp, mut audio_core: i32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(mdp).is_null())) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((1032 as i32)) as u32), ((audio_core) as u32), ((b"HDMI_DP_CORE_SELECT\0".as_ptr()) as *const u8));
}

// source line 467
unsafe extern "C" fn sde_hw_mdp_events(mut mdp: *mut sde_hw_mdp, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(mdp).is_null())) {
        return;
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((892 as i32)) as u32), ((enable) as u32), ((b"HW_EVENTS_CTL\0".as_ptr()) as *const u8));
}

// source line 479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_set_vm_sid_v2(mut sid: *mut sde_hw_sid, mut vm: u32, mut m: *mut sde_mdss_cfg) {
    let mut offset: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    if (((!(!(sid).is_null()))) || ((!(!(m).is_null())))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).ctl_count))) { break '__kf_loop_1; }
            offset = (((((256 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
            sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), offset, ((vm) << (((2 as i32)) as u32)), ((b"offset\0".as_ptr()) as *const u8));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).ltm_count))) { break '__kf_loop_2; }
            offset = (((((1024 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
            sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), offset, ((vm) << (((2 as i32)) as u32)), ((b"offset\0".as_ptr()) as *const u8));
        }
    }
    if ((((((*(sid)).hw).hw_rev) >> (((28 as i32)) as u32))) >= ((10 as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(m)).ctl_count))) { break '__kf_loop_3; }
                offset = (((((784 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
                sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), offset, ((vm) << (((2 as i32)) as u32)), ((b"offset\0".as_ptr()) as *const u8));
            }
        }
    }
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((512 as i32)) as u32), ((vm) << (((2 as i32)) as u32)), ((b"MDP_SID_V2_IPC_READ\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((768 as i32)) as u32), ((vm) << (((2 as i32)) as u32)), ((b"MDP_SID_V2_LUTDMA_RD\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((772 as i32)) as u32), ((vm) << (((2 as i32)) as u32)), ((b"MDP_SID_V2_LUTDMA_WR\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((776 as i32)) as u32), ((vm) << (((2 as i32)) as u32)), ((b"MDP_SID_V2_LUTDMA_SB_RD\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((1280 as i32)) as u32), ((vm) << (((2 as i32)) as u32)), ((b"MDP_SID_V2_DSI0\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((1284 as i32)) as u32), ((vm) << (((2 as i32)) as u32)), ((b"MDP_SID_V2_DSI1\0".as_ptr()) as *const u8));
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_set_vm_sid(mut sid: *mut sde_hw_sid, mut vm: u32, mut m: *mut sde_mdss_cfg) {
    if (((!(!(sid).is_null()))) || ((!(!(m).is_null())))) {
        return;
    }
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((44 as i32)) as u32), ((vm) << (((2 as i32)) as u32)), ((b"MDP_SID_XIN7\0".as_ptr()) as *const u8));
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_sid_init(mut addr: *mut core::ffi::c_void, mut sid_len: u32, mut m: *const sde_mdss_cfg) -> *mut sde_hw_sid {
    let mut c: *mut sde_hw_sid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_sid);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_sid);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_sid);
    }
    ((*(c)).hw).base_off = addr;
    ((*(c)).hw).blk_off = (0 as u32);
    ((*(c)).hw).length = sid_len;
    ((*(c)).hw).hw_rev = (*(m)).hw_rev;
    ((*(c)).hw).log_mask = (((32768 as i32)) as u32);
    if (((*(m)).sid_rev) == ((((512 as i32)) as u32))) {
        ((*(c)).ops).set_vm_sid = Some(sde_hw_set_vm_sid_v2);
    } else {
        ((*(c)).ops).set_vm_sid = Some(sde_hw_set_vm_sid);
    }
    return c;
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_set_rotator_sid(mut sid: *mut sde_hw_sid) {
    if (!(!(sid).is_null())) {
        return;
    }
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((32 as i32)) as u32), (((28 as i32)) as u32), ((b"MDP_SID_ROT_RD\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), (((36 as i32)) as u32), (((28 as i32)) as u32), ((b"MDP_SID_ROT_WR\0".as_ptr()) as *const u8));
}

// source line 552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_set_sspp_sid(mut sid: *mut sde_hw_sid, mut pipe: u32, mut vm: u32, mut m: *mut sde_mdss_cfg) {
    let mut offset: u32 = (0 as u32);
    let mut vig_sid_offset: u32 = (0 as u32);
    let mut dma_sid_offset: u32 = (((16 as i32)) as u32);
    if (!(!(sid).is_null())) {
        return;
    }
    if (((*(m)).sid_rev) == ((((512 as i32)) as u32))) {
        vig_sid_offset = (0 as u32);
        dma_sid_offset = (((64 as i32)) as u32);
    }
    if ((((pipe) >= ((((1 as i32)) as u32)))) && (((pipe) <= ((((8 as i32)) as u32))))) {
        offset = ((vig_sid_offset).wrapping_add(((((pipe).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))));
    } else {
        if ((((pipe) >= ((((9 as i32)) as u32)))) && (((pipe) <= ((((14 as i32)) as u32))))) {
            offset = ((dma_sid_offset).wrapping_add(((((pipe).wrapping_sub((((9 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))));
        } else {
            return;
        }
    }
    sde_reg_write((((&raw mut (*(sid)).hw)) as *mut sde_hw_blk_reg_map), offset, ((vm) << (((2 as i32)) as u32)), ((b"offset\0".as_ptr()) as *const u8));
}

// source line 577
unsafe extern "C" fn sde_hw_program_cwb_ppb_ctrl(mut mdp: *mut sde_hw_mdp, mut dual: bool, mut dspp_out: bool) {
    let mut value: u32 = (((if (((dspp_out) as i32)) != 0 { (4 as i32) } else { (0 as i32) })) as u32);
    sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((880 as i32)) as u32), value, ((b"PPB2_CNTL\0".as_ptr()) as *const u8));
    if dual {
        { let __old = value; let __nv = (__old | ((((1 as i32)) as u32))); value = __nv; __nv };
        sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((884 as i32)) as u32), value, ((b"PPB3_CNTL\0".as_ptr()) as *const u8));
    }
}

// source line 589
unsafe extern "C" fn sde_hw_set_hdr_plus_metadata(mut mdp: *mut sde_hw_mdp, mut payload: *mut u8, mut len: u32, mut stream_id: u32) {
    let mut i: u32 = 0 as u32;
    let mut b: u32 = 0 as u32;
    let mut length: u32 = ((len).wrapping_sub((((1 as i32)) as u32)));
    let mut d_offset: u32 = 0 as u32;
    let mut nb_offset: u32 = 0 as u32;
    let mut data: u32 = (0 as u32);
    let mut dword_size: u32 = (((4u64)) as u32);
    let mut is_4k_aligned: bool = ((((*((*(mdp)).caps)).features) & ((512 as u64)))) != 0;
    if (((!(!(payload).is_null()))) || ((!((len) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid payload with length: %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_set_hdr_plus_metadata\0".as_ptr()) as *const u8), (600 as i32), len) };
        return;
    }
    if (stream_id) != 0 {
        if is_4k_aligned {
            d_offset = (((8196 as i32)) as u32);
            nb_offset = (((8204 as i32)) as u32);
        } else {
            d_offset = (((1136 as i32)) as u32);
            nb_offset = (((1152 as i32)) as u32);
        }
    } else {
        if is_4k_aligned {
            d_offset = (((4100 as i32)) as u32);
            nb_offset = (((4108 as i32)) as u32);
        } else {
            d_offset = (((1132 as i32)) as u32);
            nb_offset = (((1148 as i32)) as u32);
        }
    }
    sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), nb_offset, length, ((b"nb_offset\0".as_ptr()) as *const u8));
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add(dword_size); i = __nv; __nv }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            {
                b = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = b; let __nv = (__old).wrapping_add(1); b = __nv; __old }; }
                    if !(((((((i).wrapping_add(b))) < (len))) && (((b) < (dword_size))))) { break '__kf_loop_2; }
                    { let __old = data; let __nv = (__old | ((((((((*(payload).wrapping_offset((((i).wrapping_add(b))) as isize))) as i32)) << (((((((8 as i32)) as u32)).wrapping_mul(b))) as u32))) as u32))); data = __nv; __nv };
                }
            }
            sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), d_offset, data, ((b"d_offset\0".as_ptr()) as *const u8));
            data = (0 as u32);
        }
    }
}

// source line 633
unsafe extern "C" fn sde_hw_get_autorefresh_status(mut mdp: *mut sde_hw_mdp, mut intf_idx: u32) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut autorefresh_status: u32 = 0 as u32;
    let mut blk_id: u32 = (((if ((intf_idx) == ((((3 as i32)) as u32))) { (65 as i32) } else { (64 as i32) })) as u32);
    if (!(!(mdp).is_null())) {
        return (0 as u32);
    }
    c = (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((1048 as i32)) as u32), ((((((((((blk_id) << (((4 as i32)) as u32))) | ((((4 as i32)) as u32)))) as u64)) | ((1 as u64)))) as u32), ((b"MDP_PERIPH_DBGBUS_CTRL\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((840 as i32)) as u32), (((28673 as i32)) as u32), ((b"MDP_DSPP_DBGBUS_CTRL\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    autorefresh_status = ((sde_reg_read((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((844 as i32)) as u32))) as u32);
    sde_reg_write((((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map), (((1048 as i32)) as u32), (0 as u32), ((b"MDP_PERIPH_DBGBUS_CTRL\0".as_ptr()) as *const u8));
    return autorefresh_status;
}

// source line 655
unsafe extern "C" fn sde_hw_hw_fence_timestamp_ctrl(mut mdp: *mut sde_hw_mdp, mut enable: bool, mut clear: bool) {
    let mut c: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut val: u32 = 0 as u32;
    if (!(!(mdp).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid mdp, won't enable hw-fence timestamping\n\0".as_ptr()) as *const u8), ((b"sde_hw_hw_fence_timestamp_ctrl\0".as_ptr()) as *const u8), (661 as i32)) };
        return;
    }
    c = (*(mdp)).hw;
    (c).blk_off = (0 as u32);
    val = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((*((*(mdp)).caps)).hw_fence_mdp_offset).wrapping_add((((12 as i32)) as u32))))) as u32);
    if enable {
        { let __old = val; let __nv = (__old | ((((1 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((1 as u64)))) as u32))); val = __nv; __nv };
    }
    if clear {
        { let __old = val; let __nv = (__old | ((((2 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((2 as u64)))) as u32))); val = __nv; __nv };
    }
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), (((*((*(mdp)).caps)).hw_fence_mdp_offset).wrapping_add((((12 as i32)) as u32))), val, ((b"mdp->caps->hw_fence_mdp_offset + MDP_CTL_HW_FENCE_ID_TIMESTAMP_CTRL\0".as_ptr()) as *const u8));
}

// source line 682
unsafe extern "C" fn sde_hw_input_hw_fence_status(mut mdp: *mut sde_hw_mdp, mut s_val: *mut u64, mut e_val: *mut u64) {
    let mut start_h: u32 = 0 as u32;
    let mut start_l: u32 = 0 as u32;
    let mut end_h: u32 = 0 as u32;
    let mut end_l: u32 = 0 as u32;
    let mut c: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut hw_fence_mdp_offset: u64 = 0 as u64;
    if (((((!(!(mdp).is_null()))) || ((((IS_ERR_OR_NULL(((s_val) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((e_val) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid mdp\n\0".as_ptr()) as *const u8), ((b"sde_hw_input_hw_fence_status\0".as_ptr()) as *const u8), (689 as i32)) };
        return;
    }
    c = (*(mdp)).hw;
    (c).blk_off = (0 as u32);
    hw_fence_mdp_offset = (((*((*(mdp)).caps)).hw_fence_mdp_offset) as u64);
    start_l = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), ((((hw_fence_mdp_offset).wrapping_add((((16 as i32)) as u64)))) as u32))) as u32);
    start_h = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), ((((hw_fence_mdp_offset).wrapping_add((((20 as i32)) as u64)))) as u32))) as u32);
    (*(s_val)) = ((((((start_h) as u64)) << (((32 as i32)) as u32))) | (((start_l) as u64)));
    end_l = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), ((((hw_fence_mdp_offset).wrapping_add((((24 as i32)) as u64)))) as u32))) as u32);
    end_h = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), ((((hw_fence_mdp_offset).wrapping_add((((28 as i32)) as u64)))) as u32))) as u32);
    (*(e_val)) = ((((((end_h) as u64)) << (((32 as i32)) as u32))) | (((end_l) as u64)));
    sde_hw_hw_fence_timestamp_ctrl(mdp, ((0 as i32)) != 0, ((1 as i32)) != 0);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 713
unsafe extern "C" fn _sde_hw_setup_hw_input_fences_config(mut protocol_id: u32, mut client_phys_id: u32, mut ipcc_base_addr: u64, mut hw_fence_mdp_offset: u64, mut c: *mut sde_hw_blk_reg_map, mut has_soccp: bool) {
    let mut val: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut mask: u32 = 0 as u32;
    val = (if ((protocol_id) == ((((4 as i32)) as u32))) { (((3 as i32)) as u32) } else { protocol_id });
    mask = (if (((has_soccp) as i32)) != 0 { (((65535 as i32)) as u32) } else { (4294967295 as u32) });
    sde_reg_write(c, ((hw_fence_mdp_offset) as u32), val, ((b"hw_fence_mdp_offset\0".as_ptr()) as *const u8));
    val = (((7 as i32)) as u32);
    sde_reg_write(c, ((((hw_fence_mdp_offset).wrapping_add((((32 as i32)) as u64)))) as u32), val, ((b"hw_fence_mdp_offset + MDP_CTL_HW_FENCE_QOS\0".as_ptr()) as *const u8));
    val = (((262144 as i32)) as u32);
    sde_reg_write(c, ((((hw_fence_mdp_offset).wrapping_add((((4 as i32)) as u64)))) as u32), val, ((b"hw_fence_mdp_offset + MDP_CTL_HW_FENCE_ID_START_ADDR\0".as_ptr()) as *const u8));
    offset = ((((hw_fence_mdp_offset).wrapping_add((((84 as i32)) as u64)))) as u32);
    val = ((((((((ipcc_base_addr).wrapping_add((((16 as i32)) as u64)))).wrapping_add((((((((262144 as i32)) as u32)).wrapping_mul(protocol_id))) as u64)))).wrapping_add((((((((4096 as i32)) as u32)).wrapping_mul(client_phys_id))) as u64)))) as u32);
    sde_reg_write(c, offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((hw_fence_mdp_offset).wrapping_add((((96 as i32)) as u64)))) as u32);
    val = (((65569 as i32)) as u32);
    sde_reg_write(c, offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((hw_fence_mdp_offset).wrapping_add((((92 as i32)) as u64)))) as u32);
    sde_reg_write(c, offset, mask, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((88 as i32)) as u64)))).wrapping_add((((20 as i32)) as u64)))) as u32);
    sde_reg_write(c, offset, (((1 as i32)) as u32), ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))) as u32);
    val = (0 as u32);
    sde_reg_write(c, offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((20 as i32)) as u64)))) as u32);
    val = (((65543 as i32)) as u32);
    sde_reg_write(c, offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((40 as i32)) as u64)))) as u32);
    val = (((15 as i32)) as u32);
    sde_reg_write(c, offset, val, ((b"offset\0".as_ptr()) as *const u8));
}

// source line 773
unsafe extern "C" fn sde_hw_setup_hw_fences_config(mut mdp: *mut sde_hw_mdp, mut protocol_id: u32, mut client_phys_id: u32, mut ipcc_base_addr: u64) {
    let mut val: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut c: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut hw_fence_mdp_offset: u64 = 0 as u64;
    if (!(!(mdp).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid mdp, won't configure hw-fences\n\0".as_ptr()) as *const u8), ((b"sde_hw_setup_hw_fences_config\0".as_ptr()) as *const u8), (781 as i32)) };
        return;
    }
    c = (*(mdp)).hw;
    (c).blk_off = (0 as u32);
    hw_fence_mdp_offset = (((*((*(mdp)).caps)).hw_fence_mdp_offset) as u64);
    _sde_hw_setup_hw_input_fences_config(protocol_id, client_phys_id, ipcc_base_addr, hw_fence_mdp_offset, (((&raw mut (c))) as *mut sde_hw_blk_reg_map), (*((*(mdp)).caps)).has_soccp);
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((84 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    val = ((((((((ipcc_base_addr).wrapping_add((((12 as i32)) as u64)))).wrapping_add((((((((262144 as i32)) as u32)).wrapping_mul(protocol_id))) as u64)))).wrapping_add((((((((4096 as i32)) as u32)).wrapping_mul(client_phys_id))) as u64)))) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((96 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    val = (((33 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((92 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, (4294967295 as u32), ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    val = (((262150 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((100 as i32)) as u64)))) as u32);
    val = (((1026 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((120 as i32)) as u64)))) as u32);
    val = (((15 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
}

// source line 829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_top_set_ppb_fifo_size(mut mdp: *mut sde_hw_mdp, mut pp: u32, mut sz: u32) {
    let mut c: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut pp_index: u32 = 0 as u32;
    if (!(!(mdp).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid mdp instance\n\0".as_ptr()) as *const u8), ((b"sde_hw_top_set_ppb_fifo_size\0".as_ptr()) as *const u8), (835 as i32)) };
        return;
    }
    if ((((pp) >= ((((14 as i32)) as u32)))) || ((((*((((&raw mut (ppb_offset_map))) as *mut i32)).wrapping_offset((((pp).wrapping_sub((((1 as i32)) as u32)))) as isize))) < ((0 as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pingpong index:%d max:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_top_set_ppb_fifo_size\0".as_ptr()) as *const u8), (840 as i32), pp, (14 as i32)) };
        return;
    }
    pp_index = ((pp).wrapping_sub((((1 as i32)) as u32)));
    c = (*(mdp)).hw;
    offset = (((((848 as i32)).wrapping_add((({ let __a: i32 = (*((((&raw mut (ppb_offset_map))) as *mut i32)).wrapping_offset((pp_index) as isize)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((4 as i32)))))) as u32);
    spin_lock((((&raw mut (*(mdp)).slock)) as *mut spinlock));
    val = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset)) as u32);
    sz = (({ let __a: u32 = sz; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((65535 as i32)) as u32)));
    sz = (if ({ let __a: i32 = (*((((&raw mut (ppb_offset_map))) as *mut i32)).wrapping_offset((pp_index) as isize)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 { ((sz) << (((16 as i32)) as u32)) } else { sz });
    val = (if ({ let __a: i32 = (*((((&raw mut (ppb_offset_map))) as *mut i32)).wrapping_offset((pp_index) as isize)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 { ((val) & ((((65535 as i32)) as u32))) } else { ((val) & ((4294901760 as u32))) });
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, ((val) | (sz)), ((b"offset\0".as_ptr()) as *const u8));
    spin_unlock((((&raw mut (*(mdp)).slock)) as *mut spinlock));
}

// source line 861
unsafe extern "C" fn sde_hw_setup_hw_fences_config_with_dir_write(mut mdp: *mut sde_hw_mdp, mut protocol_id: u32, mut client_phys_id: u32, mut ipcc_base_addr: u64) {
    let mut val: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut c: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut hw_fence_mdp_offset: u64 = 0 as u64;
    if (!(!(mdp).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid mdp, won't configure hw-fences\n\0".as_ptr()) as *const u8), ((b"sde_hw_setup_hw_fences_config_with_dir_write\0".as_ptr()) as *const u8), (869 as i32)) };
        return;
    }
    c = (*(mdp)).hw;
    (c).blk_off = (0 as u32);
    hw_fence_mdp_offset = (((*((*(mdp)).caps)).hw_fence_mdp_offset) as u64);
    _sde_hw_setup_hw_input_fences_config(protocol_id, client_phys_id, ipcc_base_addr, hw_fence_mdp_offset, (((&raw mut (c))) as *mut sde_hw_blk_reg_map), (*((*(mdp)).caps)).has_soccp);
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((84 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    val = ((((((((ipcc_base_addr).wrapping_add((((12 as i32)) as u64)))).wrapping_add((((((((262144 as i32)) as u32)).wrapping_mul(protocol_id))) as u64)))).wrapping_add((((((((4096 as i32)) as u32)).wrapping_mul(client_phys_id))) as u64)))) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((96 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    val = (((33 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((92 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, (4294967295 as u32), ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((80 as i32)) as u64)))) as u32);
    val = (((262150 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((100 as i32)) as u64)))) as u32);
    val = (((3 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((120 as i32)) as u64)))) as u32);
    val = (((260 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((140 as i32)) as u64)))) as u32);
    val = (((1026 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
    offset = ((((((hw_fence_mdp_offset).wrapping_add((((80 as i32)) as u64)))).wrapping_add((((160 as i32)) as u64)))) as u32);
    val = (((15 as i32)) as u32);
    sde_reg_write((((&raw mut (c))) as *mut sde_hw_blk_reg_map), offset, val, ((b"offset\0".as_ptr()) as *const u8));
}

// source line 929
unsafe extern "C" fn _setup_mdp_ops(mut ops: *mut sde_hw_mdp_ops, mut cap: u64, mut hw_fence_rev: u32) {
    (*(ops)).setup_split_pipe = Some(sde_hw_setup_split_pipe);
    (*(ops)).setup_pp_split = Some(sde_hw_setup_pp_split);
    (*(ops)).setup_cdm_output = Some(sde_hw_setup_cdm_output);
    (*(ops)).setup_clk_force_ctrl = Some(sde_hw_setup_clk_force_ctrl);
    (*(ops)).get_clk_ctrl_status = Some(sde_hw_get_clk_ctrl_status);
    (*(ops)).set_cwb_ppb_cntl = Some(sde_hw_program_cwb_ppb_ctrl);
    (*(ops)).reset_ubwc = Some(sde_hw_reset_ubwc);
    (*(ops)).intf_audio_select = Some(sde_hw_intf_audio_select);
    (*(ops)).set_mdp_hw_events = Some(sde_hw_mdp_events);
    if (((cap) & ((64 as u64)))) != 0 {
        (*(ops)).setup_vsync_source = Some(sde_hw_setup_vsync_source);
    } else {
        if (((cap) & ((128 as u64)))) != 0 {
            (*(ops)).setup_vsync_source = Some(sde_hw_setup_vsync_source_v1);
        }
    }
    if (((((cap) & ((512 as u64)))) != 0) || ((((cap) & ((256 as u64)))) != 0)) {
        (*(ops)).set_hdr_plus_metadata = Some(sde_hw_set_hdr_plus_metadata);
    }
    (*(ops)).get_autorefresh_status = Some(sde_hw_get_autorefresh_status);
    if (hw_fence_rev) != 0 {
        if (((cap) & ((4096 as u64)))) != 0 {
            (*(ops)).setup_hw_fences = Some(sde_hw_setup_hw_fences_config_with_dir_write);
        } else {
            (*(ops)).setup_hw_fences = Some(sde_hw_setup_hw_fences_config);
        }
        (*(ops)).hw_fence_input_timestamp_ctrl = Some(sde_hw_hw_fence_timestamp_ctrl);
        (*(ops)).hw_fence_input_status = Some(sde_hw_input_hw_fence_status);
    }
    if (((cap) & ((2048 as u64)))) != 0 {
        (*(ops)).set_ppb_fifo_size = Some(sde_hw_top_set_ppb_fifo_size);
    }
    if (((cap) & ((8192 as u64)))) != 0 {
        (*(ops)).dpu_sync_intf_mux = Some(sde_hw_setup_dpu_sync_intf_mux);
    }
    if (((cap) & ((16384 as u64)))) != 0 {
        (*(ops)).flush_sync_intf_mux = Some(sde_hw_setup_flush_sync_intf_mux);
    }
}

// source line 970
unsafe extern "C" fn _top_offset(mut mdp: u32, mut m: *const sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *const sde_mdp_cfg {
    let mut i: i32 = 0 as i32;
    if (((((!(!(m).is_null()))) || ((!(!(addr).is_null()))))) || ((!(!(b).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *const sde_mdp_cfg);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).mdp_count))) { break '__kf_loop_1; }
            if ((mdp) == (((*((((&raw const (*(m)).mdp)) as *const sde_mdp_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw const (*(m)).mdp)) as *const sde_mdp_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw const (*(m)).mdp)) as *const sde_mdp_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((512 as i32)) as u32);
                return (((((((&raw const (*(m)).mdp)) as *const sde_mdp_cfg)).wrapping_offset((i) as isize))) as *const sde_mdp_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *const sde_mdp_cfg);
}

// source line 994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_mdptop_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *const sde_mdss_cfg) -> *mut sde_hw_mdp {
    let mut mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut cfg: *const sde_mdp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_mdp_cfg);
    if (((!(!(addr).is_null()))) || ((!(!(m).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_mdp);
    }
    mdp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_mdp);
    if (!(!(mdp).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_mdp);
    }
    cfg = _top_offset(idx, m, addr, (((&raw mut (*(mdp)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((mdp) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_mdp);
    }
    {
        spinlock_check((((&raw mut (*(mdp)).slock)) as *mut spinlock));
        (*((((&raw mut (*(mdp)).slock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(mdp)).idx = idx;
    (*(mdp)).caps = cfg;
    _setup_mdp_ops((((&raw mut (*(mdp)).ops)) as *mut sde_hw_mdp_ops), (*((*(mdp)).caps)).features, (*(m)).hw_fence_rev);
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"mdss_hw\0".as_ptr()) as *const u8), (0 as u32), (*(m)).mdss_hw_block_size, (0 as u32));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const ((*((((&raw const (*(m)).mdp)) as *const sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw const ((*((((&raw const (*(m)).mdp)) as *const sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw const ((*((((&raw const (*(m)).mdp)) as *const sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        let mut name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
        snprintf((((&raw mut (name))) as *mut u8), (16u64), ((b"%s_1\0".as_ptr()) as *const u8), (((&raw const (*(cfg)).name)) as *const u8));
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((&raw const (*(cfg)).name)) as *const u8), ((*(mdp)).hw).blk_off, ((((*(mdp)).hw).blk_off).wrapping_add((((896 as i32)) as u32))), ((*(mdp)).hw).xin_id);
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (name))) as *mut u8)) as *const u8), ((((*(mdp)).hw).blk_off).wrapping_add((((936 as i32)) as u32))), ((((*(mdp)).hw).blk_off).wrapping_add(((*(mdp)).hw).length)), ((*(mdp)).hw).xin_id);
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"hw_fence\0".as_ptr()) as *const u8), (*(cfg)).hw_fence_mdp_offset, (((((*(cfg)).hw_fence_mdp_offset).wrapping_add((((96 as i32)) as u32)))).wrapping_add((((100 as i32)) as u32))), ((*(mdp)).hw).xin_id);
    } else {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((&raw const (*(cfg)).name)) as *const u8), ((*(mdp)).hw).blk_off, ((((*(mdp)).hw).blk_off).wrapping_add(((*(mdp)).hw).length)), ((*(mdp)).hw).xin_id);
    }
    sde_dbg_set_sde_top_offset(((*(mdp)).hw).blk_off);
    return mdp;
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_mdp_destroy(mut mdp: *mut sde_hw_mdp) {
    kfree(((mdp) as *const core::ffi::c_void));
}

// source line 1056
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_sw_fuse_init(mut addr: *mut core::ffi::c_void, mut sw_fuse_len: u32, mut m: *const sde_mdss_cfg) -> *mut sde_hw_sw_fuse {
    let mut c: *mut sde_hw_sw_fuse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_sw_fuse);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_sw_fuse);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_sw_fuse);
    }
    ((*(c)).hw).base_off = addr;
    ((*(c)).hw).blk_off = (0 as u32);
    ((*(c)).hw).length = sw_fuse_len;
    ((*(c)).hw).hw_rev = (*(m)).hw_rev;
    if ((((((((*(c)).hw).hw_rev) >> (((16 as i32)) as u32))) == ((49155 as u32)))) || (((((((*(c)).hw).hw_rev) >> (((16 as i32)) as u32))) == ((49156 as u32))))) {
        (*(c)).demura_sw_fuse_offset = (((136 as i32)) as u32);
    } else {
        if ((((((*(c)).hw).hw_rev) >> (((16 as i32)) as u32))) == ((49152 as u32))) {
            (*(c)).demura_sw_fuse_offset = (((124 as i32)) as u32);
        } else {
            if ((((((*(c)).hw).hw_rev) >> (((16 as i32)) as u32))) == ((53248 as u32))) {
                (*(c)).demura_sw_fuse_offset = (((132 as i32)) as u32);
            } else {
                (*(c)).demura_sw_fuse_offset = (0 as u32);
            }
        }
    }
    return c;
}

// source line 1082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_sw_fuse_destroy(mut sw_fuse: *mut sde_hw_sw_fuse) {
    kfree(((sw_fuse) as *const core::ffi::c_void));
}

// source line 1087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_get_demura_sw_fuse_value(mut sw_fuse: *mut sde_hw_sw_fuse) -> u32 {
    let mut demura_sw_fuse: u32 = (0 as u32);
    if ((!(sw_fuse).is_null()) && (((*(sw_fuse)).demura_sw_fuse_offset) != 0)) {
        demura_sw_fuse = ((sde_reg_read((((&raw mut (*(sw_fuse)).hw)) as *mut sde_hw_blk_reg_map), (*(sw_fuse)).demura_sw_fuse_offset)) as u32);
    }
    return demura_sw_fuse;
}

