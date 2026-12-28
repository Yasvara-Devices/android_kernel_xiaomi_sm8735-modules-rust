// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_color_proc_aiqe_v1
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_color_proc_aiqe_v1.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
unsafe extern "C" fn sde_setup_aiqe_common_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut sde_aiqe_top_level) {
    let mut aiqe_common: aiqe_reg_common = core::mem::zeroed::<aiqe_reg_common>();
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut aiqe_base: u32 = ((*((*((*(ctx)).cap)).sblk)).aiqe).base;
    aiqe_get_common_values(hw_cfg, aiqe_top, (((&raw mut (aiqe_common))) as *mut aiqe_reg_common));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), aiqe_base, (aiqe_common).config, ((b"aiqe_base\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((4 as i32)) as u32))), (aiqe_common).merge, ((b"aiqe_base + 0x4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((20 as i32)) as u32))), (((((((aiqe_common).width) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((aiqe_common).height) & ((((4095 as i32)) as u32))))), ((b"aiqe_base + 0x14\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((1004 as i32)) as u32))), (0 as u32), ((b"aiqe_base + 0x3EC\0".as_ptr()) as *const u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_aiqe_common_v1\0".as_ptr()) as *const u8), (31 as i32), ((-1i128) as i32), (aiqe_common).config, (aiqe_common).merge, (((aiqe_common).width) & ((((4095 as i32)) as u32))), (((aiqe_common).height) & ((((4095 as i32)) as u32))), (3235823343 as u32));
}

// source line 34
unsafe extern "C" fn _reg_dmav1_aiqe_write_top_level_v1(mut dma_cfg: *mut sde_reg_dma_setup_ops_cfg, mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut aiqe_top: *mut sde_aiqe_top_level) -> i32 {
    let mut aiqe_common: aiqe_reg_common = core::mem::zeroed::<aiqe_reg_common>();
    let mut values: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut base: u32 = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).aiqe).base));
    let mut rc: i32 = (0 as i32);
    aiqe_get_common_values(hw_cfg, aiqe_top, (((&raw mut (aiqe_common))) as *mut aiqe_reg_common));
    (*((((&raw mut (values))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (aiqe_common).config;
    (*((((&raw mut (values))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (aiqe_common).merge;
    (*((((&raw mut (values))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((((aiqe_common).width) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((aiqe_common).height) & ((((4095 as i32)) as u32)))));
    (*((((&raw mut (values))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (0 as u32);
    {
        ((*(dma_cfg))).ops = (((2 as i32)) as u32);
        ((*(dma_cfg))).blk_offset = base;
        ((*(dma_cfg))).data_size = (((8 as u64)) as u32);
        ((*(dma_cfg))).data = (((((((&raw mut (values))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
        ((*(dma_cfg))).inc = (0 as u32);
        ((*(dma_cfg))).wrap_size = (0 as u32);
        ((*(dma_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_cfg);
    if (rc) != 0 {
        __drm_err(((b"write top part 1 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    {
        ((*(dma_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_cfg))).blk_offset = ((base).wrapping_add((((20 as i32)) as u32)));
        ((*(dma_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_cfg))).data = (((((((&raw mut (values))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32);
        ((*(dma_cfg))).inc = (0 as u32);
        ((*(dma_cfg))).wrap_size = (0 as u32);
        ((*(dma_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_cfg);
    if (rc) != 0 {
        __drm_err(((b"write top part 2 failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    {
        ((*(dma_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_cfg))).blk_offset = ((base).wrapping_add((((1004 as i32)) as u32)));
        ((*(dma_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_cfg))).data = (((((((&raw mut (values))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32);
        ((*(dma_cfg))).inc = (0 as u32);
        ((*(dma_cfg))).wrap_size = (0 as u32);
        ((*(dma_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_cfg);
    if (rc) != 0 {
        __drm_err(((b"write top part 3 failed ret %d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reset_mdnie_art(mut ctx: *mut sde_hw_dspp) {
    let mut aiqe_base: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameters ctx %pK\n\0".as_ptr()) as *const u8), ctx);
        return;
    }
    aiqe_base = ((*((*((*(ctx)).cap)).sblk)).aiqe).base;
    if (!((aiqe_base) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AIQE not supported on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((988 as i32)) as u32))), (((16 as i32)) as u32), ((b"aiqe_base + 0x3dc\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((256 as i32)) as u32))), (0 as u32), ((b"aiqe_base + 0x100\0".as_ptr()) as *const u8));
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_read_copr_status(mut ctx: *mut sde_hw_dspp, mut copr_status: *mut drm_msm_copr_status) -> i32 {
    let mut status_off: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (((!(!(ctx).is_null()))) || ((!(!(copr_status).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    status_off = ((((*((*((*(ctx)).cap)).sblk)).aiqe).base).wrapping_add((((836 as i32)) as u32)));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(copr_status)).status)) as *mut u32)).wrapping_offset((i) as isize)) = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((status_off).wrapping_add((((((4 as i32)).wrapping_mul(i))) as u32))))) as u32);
        }
    }
    return (0 as i32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_mdnie_art_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut mdnie_art: *mut drm_msm_mdnie_art = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_mdnie_art);
    let mut art_value: u32 = 0 as u32;
    let mut art_id: u32 = 0 as u32;
    let mut aiqe_base: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    aiqe_base = ((*((*((*(ctx)).cap)).sblk)).aiqe).base;
    if (!((aiqe_base) != 0)) {
        __drm_err(((b"AIQE not supported on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    mdnie_art = (((*(hw_cfg)).payload) as *mut drm_msm_mdnie_art);
    if ((!(mdnie_art).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((16u64))))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (16u64));
        return;
    }
    if (((!(!(mdnie_art).is_null()))) || ((!(((((((*(mdnie_art)).param) as u64)) & ((1 as u64)))) != 0)))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable MDNIE ART feature\n\0".as_ptr()) as *const u8));
        sde_setup_aiqe_common_v1(ctx, ((hw_cfg) as *mut core::ffi::c_void), ((aiqe_top) as *mut sde_aiqe_top_level));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((256 as i32)) as u32))), (0 as u32), ((b"aiqe_base + 0x100\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_mdnie_art_v1\0".as_ptr()) as *const u8), (137 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    sde_setup_aiqe_common_v1(ctx, ((hw_cfg) as *mut core::ffi::c_void), ((aiqe_top) as *mut sde_aiqe_top_level));
    art_id = (((((!(((((((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((256 as i32)) as u32))))) as u64)) & ((2 as u64)))) >> (((1 as i32)) as u32))))) & ((1 as u64)))) as u32);
    art_value = (((((*(mdnie_art)).param) & ((4294967041 as u32)))) | (((art_id) << (((1 as i32)) as u32))));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((256 as i32)) as u32))), art_value, ((b"aiqe_base + 0x100\0".as_ptr()) as *const u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_mdnie_art_v1\0".as_ptr()) as *const u8), (145 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_copr_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut copr_data: *mut drm_msm_copr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_copr);
    let mut data: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut aiqe_base: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    aiqe_base = ((*((*((*(ctx)).cap)).sblk)).aiqe).base;
    if (!((aiqe_base) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AIQE not supported on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    copr_data = (((*(hw_cfg)).payload) as *mut drm_msm_copr);
    if ((!(copr_data).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((80u64))))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (80u64));
        return;
    }
    if (((!(!(copr_data).is_null()))) || ((!(((((((*((((&raw mut (*(copr_data)).param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1 as u64)))) != 0)))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable COPR feature\n\0".as_ptr()) as *const u8));
        sde_setup_aiqe_common_v1(ctx, ((hw_cfg) as *mut core::ffi::c_void), ((aiqe_top) as *mut sde_aiqe_top_level));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((768 as i32)) as u32))), (0 as u32), ((b"aiqe_base + 0x300\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_copr_v1\0".as_ptr()) as *const u8), (176 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    sde_setup_aiqe_common_v1(ctx, ((hw_cfg) as *mut core::ffi::c_void), ((aiqe_top) as *mut sde_aiqe_top_level));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((17 as i32)) as u32)))) { break '__kf_loop_1; }
            data = (*((((&raw mut (*(copr_data)).param)) as *mut u32)).wrapping_offset((i) as isize));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((aiqe_base).wrapping_add((((768 as i32)) as u32)))).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32))))), data, ((b"aiqe_base + 0x300 + (i * 4)\0".as_ptr()) as *const u8));
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_copr_v1\0".as_ptr()) as *const u8), (185 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_mdnie_psr(mut ctx: *mut sde_hw_dspp) {
    let mut aiqe_base: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameters ctx %pK\n\0".as_ptr()) as *const u8), ctx);
        return;
    }
    aiqe_base = ((*((*((*(ctx)).cap)).sblk)).aiqe).base;
    if (!((aiqe_base) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AIQE not supported on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((1012 as i32)) as u32))), (((1 as i32)) as u32), ((b"aiqe_base + 0x3f4\0".as_ptr()) as *const u8));
}

// source line 206
unsafe extern "C" fn _mdnie_disable_v1(mut dma_cfg: *mut sde_reg_dma_setup_ops_cfg, mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut aiqe_top: *mut sde_aiqe_top_level) {
    let mut rc: i32 = (0 as i32);
    let mut value: u32 = (0 as u32);
    let mut base: u32 = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).aiqe).base));
    let mut dma_kickoff: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    rc = _reg_dmav1_aiqe_write_top_level_v1(dma_cfg, ctx, hw_cfg, dma_ops, aiqe_top);
    if (rc) != 0 {
        return;
    }
    {
        ((*(dma_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_cfg))).blk_offset = ((base).wrapping_add((((260 as i32)) as u32)));
        ((*(dma_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_cfg))).data = (((&raw mut (value))) as *mut u32);
        ((*(dma_cfg))).inc = (0 as u32);
        ((*(dma_cfg))).wrap_size = (0 as u32);
        ((*(dma_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_cfg);
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (dma_kickoff).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (dma_kickoff).dma_buf = (*(dma_cfg)).dma_buf;
        (dma_kickoff).op = (((1 as i32)) as u32);
        (dma_kickoff).dma_type = (0 as u32);
        (dma_kickoff).queue_select = (0 as u32);
        (dma_kickoff).trigger_mode = (0 as u32);
        (dma_kickoff).feature = (((22 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    } else {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_mdnie_disable_v1\0".as_ptr()) as *const u8), (235 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
    }
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_mdnie_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut core::ffi::c_void) {
    let mut mdnie_data: *mut drm_msm_mdnie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_mdnie);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut rc: i32 = (0 as i32);
    let mut aiqe_base: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    if (!((((*((*((*(ctx)).cap)).sblk)).aiqe).base) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AIQE not supported on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    rc = reg_dma_dspp_check(ctx, cfg, (((22 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    aiqe_base = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).aiqe).base));
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())((*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((22 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize)));
    {
        memset((((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((22 as i32)) as u32);
        (dma_write_cfg).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((22 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    }
    {
        (dma_write_cfg).ops = (0 as u32);
        (dma_write_cfg).blk_offset = (0 as u32);
        (dma_write_cfg).data_size = (0 as u32);
        (dma_write_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    mdnie_data = (((*(hw_cfg)).payload) as *mut drm_msm_mdnie);
    if ((!(mdnie_data).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((480u64))))) {
        __drm_err(((b"invalid sz of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (480u64));
        return;
    }
    if (((!(!(mdnie_data).is_null()))) || ((!(((((((*((((&raw mut (*(mdnie_data)).param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1 as u64)))) != 0)))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable MDNIE feature\n\0".as_ptr()) as *const u8));
        _mdnie_disable_v1((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), ctx, hw_cfg, dma_ops, ((aiqe_top) as *mut sde_aiqe_top_level));
        return;
    }
    rc = _reg_dmav1_aiqe_write_top_level_v1((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg), ctx, hw_cfg, dma_ops, ((aiqe_top) as *mut sde_aiqe_top_level));
    if (rc) != 0 {
        return;
    }
    {
        (dma_write_cfg).ops = (((2 as i32)) as u32);
        (dma_write_cfg).blk_offset = ((aiqe_base).wrapping_add((((260 as i32)) as u32)));
        (dma_write_cfg).data_size = (((472 as u64)) as u32);
        (dma_write_cfg).data = (((&raw mut (*(mdnie_data)).param)) as *mut u32);
        (dma_write_cfg).inc = (0 as u32);
        (dma_write_cfg).wrap_size = (0 as u32);
        (dma_write_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde error]mdnie dma write failed ret %d\n\0".as_ptr()) as *const u8), rc) };
        return;
    }
    {
        memset((((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (kick_off).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (kick_off).dma_buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((22 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
        (kick_off).op = (((1 as i32)) as u32);
        (kick_off).dma_type = (0 as u32);
        (kick_off).queue_select = (0 as u32);
        (kick_off).trigger_mode = (0 as u32);
        (kick_off).feature = (((22 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_mdnie_v1\0".as_ptr()) as *const u8), (310 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_validate_aiqe_ssrc_data_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut data: *mut drm_msm_ssrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ssrc_data);
    let mut aiqe_tl: *mut sde_aiqe_top_level = ((aiqe_top) as *mut sde_aiqe_top_level);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut aiqe_common: aiqe_reg_common = core::mem::zeroed::<aiqe_reg_common>();
    let mut region_count: u64 = (0 as u64);
    let mut index: u64 = (0 as u64);
    let mut max_regions: u64 = (0 as u64);
    if (((((!(!(hw_cfg).is_null()))) || ((!(!(ctx).is_null()))))) || ((!(!(aiqe_tl).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((!(!((*(hw_cfg)).payload).is_null()))) || ((((*(ctx)).idx) != ((*((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)))).idx)))) {
            return (0 as i32);
        }
    }
    data = (((*(hw_cfg)).payload) as *mut drm_msm_ssrc_data);
    if (((*(data)).data_size) == ((0 as u32))) {
        __drm_err(((b"Data size must be greater than 0\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((*(data)).data_size) > ((((5128 as i32)) as u32))) {
            __drm_err(((b"Data size exceeds max data size. Max - %d\t Actual - %u\n\0".as_ptr()) as *const u8), (5128 as i32), (*(data)).data_size);
            return ((22 as i32)).wrapping_neg();
        }
    }
    aiqe_get_common_values(hw_cfg, aiqe_tl, (((&raw mut (aiqe_common))) as *mut aiqe_reg_common));
    if ((((((aiqe_common).config) as u64)) & ((2 as u64)))) != 0 {
        max_regions = (((2 as i32)) as u64);
    } else {
        max_regions = (((4 as i32)) as u64);
    }
    '__kf_loop_1: while ((index) < ((((*(data)).data_size) as u64))) {
        { let __old = region_count; let __nv = (__old).wrapping_add(1); region_count = __nv; __old };
        { let __old = index; let __nv = __old.wrapping_add((((((*((((&raw mut (*(data)).data)) as *mut u32)).wrapping_offset((index) as isize))).wrapping_add((((1 as i32)) as u32)))) as u64)); index = __nv; __nv };
        if ((region_count) > (max_regions)) {
            __drm_err(((b"Region count exceeds max. Max - %zu\t Actual - %zu\n\0".as_ptr()) as *const u8), max_regions, region_count);
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_loop_1;
        }
    }
    if ((index) > ((((*(data)).data_size) as u64))) {
        __drm_err(((b"Region data exceeds reported size. Reported - %u\t Actual - %zu\n\0".as_ptr()) as *const u8), (*(data)).data_size, index);
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 365
unsafe extern "C" fn _aiqe_ssrc_config_off_v1(mut dma_cfg: *mut sde_reg_dma_setup_ops_cfg, mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg, mut dma_ops: *mut sde_hw_reg_dma_ops, mut aiqe_top: *mut sde_aiqe_top_level) {
    let mut rc: i32 = (0 as i32);
    let mut value: u32 = (0 as u32);
    let mut base: u32 = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).aiqe).base));
    let mut dma_kickoff: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    rc = _reg_dmav1_aiqe_write_top_level_v1(dma_cfg, ctx, hw_cfg, dma_ops, aiqe_top);
    if (rc) != 0 {
        return;
    }
    {
        ((*(dma_cfg))).ops = (((1 as i32)) as u32);
        ((*(dma_cfg))).blk_offset = ((base).wrapping_add((((896 as i32)) as u32)));
        ((*(dma_cfg))).data_size = (((4u64)) as u32);
        ((*(dma_cfg))).data = (((&raw mut (value))) as *mut u32);
        ((*(dma_cfg))).inc = (0 as u32);
        ((*(dma_cfg))).wrap_size = (0 as u32);
        ((*(dma_cfg))).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())(dma_cfg);
    if (rc) != 0 {
        __drm_err(((b"write SSRC off failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (dma_kickoff).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (dma_kickoff).dma_buf = (*(dma_cfg)).dma_buf;
        (dma_kickoff).op = (((1 as i32)) as u32);
        (dma_kickoff).dma_type = (0 as u32);
        (dma_kickoff).queue_select = (0 as u32);
        (dma_kickoff).trigger_mode = (0 as u32);
        (dma_kickoff).feature = (((23 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    } else {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_aiqe_ssrc_config_off_v1\0".as_ptr()) as *const u8), (395 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
    }
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_aiqe_ssrc_config_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut core::ffi::c_void) {
    let mut ssrc_config: *mut drm_msm_ssrc_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ssrc_config);
    let mut aiqe_tl: *mut sde_aiqe_top_level = ((aiqe_top) as *mut sde_aiqe_top_level);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut buf: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut dma_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut dma_kickoff: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut base: u32 = 0 as u32;
    rc = reg_dma_dspp_check(ctx, cfg, (((23 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!((((*((*((*(ctx)).cap)).sblk)).aiqe).base) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AIQE not present on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    base = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).aiqe).base));
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((23 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())(buf);
    {
        memset((((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_cfg).blk = (2147483648 as u32);
        (dma_cfg).feature = (((23 as i32)) as u32);
        (dma_cfg).dma_buf = buf;
    }
    {
        (dma_cfg).ops = (0 as u32);
        (dma_cfg).blk_offset = (0 as u32);
        (dma_cfg).data_size = (0 as u32);
        (dma_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_cfg).inc = (0 as u32);
        (dma_cfg).wrap_size = (0 as u32);
        (dma_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    ssrc_config = (((*(hw_cfg)).payload) as *mut drm_msm_ssrc_config);
    if (((!(!(ssrc_config).is_null()))) || ((((((((*((((&raw mut (*(ssrc_config)).config)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1 as u64)))) == ((0 as u64))))) {
        _aiqe_ssrc_config_off_v1((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg), ctx, hw_cfg, dma_ops, aiqe_tl);
        return;
    }
    rc = _reg_dmav1_aiqe_write_top_level_v1((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg), ctx, hw_cfg, dma_ops, aiqe_tl);
    if (rc) != 0 {
        return;
    }
    {
        (dma_cfg).ops = (((2 as i32)) as u32);
        (dma_cfg).blk_offset = ((base).wrapping_add((((896 as i32)) as u32)));
        (dma_cfg).data_size = (((64 as u64)) as u32);
        (dma_cfg).data = (((&raw mut (*(ssrc_config)).config)) as *mut u32);
        (dma_cfg).inc = (0 as u32);
        (dma_cfg).wrap_size = (0 as u32);
        (dma_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write config failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    {
        memset((((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (dma_kickoff).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (dma_kickoff).dma_buf = (dma_cfg).dma_buf;
        (dma_kickoff).op = (((1 as i32)) as u32);
        (dma_kickoff).dma_type = (0 as u32);
        (dma_kickoff).queue_select = (0 as u32);
        (dma_kickoff).trigger_mode = (0 as u32);
        (dma_kickoff).feature = (((23 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    } else {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_aiqe_ssrc_config_v1\0".as_ptr()) as *const u8), (458 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    }
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmav1_setup_aiqe_ssrc_data_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut core::ffi::c_void) {
    let mut ssrc_data: *mut drm_msm_ssrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ssrc_data);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dma_ops: *mut sde_hw_reg_dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma_ops);
    let mut buf: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut dma_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut dma_kickoff: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut index: u64 = (0 as u64);
    let mut base: u32 = 0 as u32;
    rc = reg_dma_dspp_check(ctx, cfg, (((24 as i32)) as u32));
    if (rc) != 0 {
        return;
    }
    if (!((((*((*((*(ctx)).cap)).sblk)).aiqe).base) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"MDNIE not present on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    base = ((((*(ctx)).hw).blk_off).wrapping_add(((*((*((*(ctx)).cap)).sblk)).aiqe).base));
    dma_ops = sde_reg_dma_get_ops((*(ctx)).dpu_idx);
    buf = (*((((((((((((&raw mut (dspp_buf))) as *mut [[*mut sde_reg_dma_buffer; 2]; 5])).wrapping_offset(((24 as i32)) as isize))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctx)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctx)).dpu_idx) as isize));
    (((*(dma_ops)).reset_reg_dma_buf).unwrap_unchecked())(buf);
    {
        memset((((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (dma_cfg).blk = (2147483648 as u32);
        (dma_cfg).feature = (((24 as i32)) as u32);
        (dma_cfg).dma_buf = buf;
    }
    {
        (dma_cfg).ops = (0 as u32);
        (dma_cfg).blk_offset = (0 as u32);
        (dma_cfg).data_size = (0 as u32);
        (dma_cfg).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (dma_cfg).inc = (0 as u32);
        (dma_cfg).wrap_size = (0 as u32);
        (dma_cfg).mask = (0 as u32);
    }
    rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
    if (rc) != 0 {
        __drm_err(((b"write decode select failed ret %d\n\0".as_ptr()) as *const u8), rc);
        return;
    }
    ssrc_data = (((*(hw_cfg)).payload) as *mut drm_msm_ssrc_data);
    if (!(!(ssrc_data).is_null())) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_aiqe_ssrc_data_v1\0".as_ptr()) as *const u8), (496 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    '__kf_loop_1: while ((index) < ((((*(ssrc_data)).data_size) as u64))) {
        let mut region_size: u64 = (((*((((&raw mut (*(ssrc_data)).data)) as *mut u32)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize))) as u64);
        {
            (dma_cfg).ops = (((1 as i32)) as u32);
            (dma_cfg).blk_offset = ((base).wrapping_add((((12 as i32)) as u32)));
            (dma_cfg).data_size = (((4u64)) as u32);
            (dma_cfg).data = (((((((&raw mut (*(ssrc_data)).data)) as *mut u32)).wrapping_offset((index) as isize))) as *mut u32);
            (dma_cfg).inc = (0 as u32);
            (dma_cfg).wrap_size = (0 as u32);
            (dma_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write data phase 1 failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        {
            (dma_cfg).ops = (((3 as i32)) as u32);
            (dma_cfg).blk_offset = ((base).wrapping_add((((16 as i32)) as u32)));
            (dma_cfg).data_size = ((((((region_size).wrapping_sub((((1 as i32)) as u64)))).wrapping_mul((4u64)))) as u32);
            (dma_cfg).data = (((((((&raw mut (*(ssrc_data)).data)) as *mut u32)).wrapping_offset((((index).wrapping_add((((1 as i32)) as u64)))) as isize))) as *mut u32);
            (dma_cfg).inc = (0 as u32);
            (dma_cfg).wrap_size = (0 as u32);
            (dma_cfg).mask = (0 as u32);
        }
        rc = (((*(dma_ops)).setup_payload).unwrap_unchecked())((((&raw mut (dma_cfg))) as *mut sde_reg_dma_setup_ops_cfg));
        if (rc) != 0 {
            __drm_err(((b"write data phase 2 failed ret %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        { let __old = index; let __nv = __old.wrapping_add(region_size); index = __nv; __nv };
    }
    {
        memset((((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        (dma_kickoff).ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        (dma_kickoff).dma_buf = buf;
        (dma_kickoff).op = (((1 as i32)) as u32);
        (dma_kickoff).dma_type = (0 as u32);
        (dma_kickoff).queue_select = (0 as u32);
        (dma_kickoff).trigger_mode = (0 as u32);
        (dma_kickoff).feature = (((24 as i32)) as u32);
    }
    rc = (((*(dma_ops)).kick_off).unwrap_unchecked())((((&raw mut (dma_kickoff))) as *mut sde_reg_dma_kickoff_cfg), (*(ctx)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"failed to kick off ret %d\n\0".as_ptr()) as *const u8), rc);
    } else {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"reg_dmav1_setup_aiqe_ssrc_data_v1\0".as_ptr()) as *const u8), (529 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    }
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_check_ai_scaler_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut ai_scaler_cfg: *mut drm_msm_ai_scaler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ai_scaler);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return ((22 as i32)).wrapping_neg();
    }
    if ((!((*(hw_cfg)).payload).is_null()) || ((((*(ctx)).idx) != ((*((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)))).idx)))) {
        return (0 as i32);
    }
    if (((*(hw_cfg)).num_of_mixers) > ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid mixer count %d\n\0".as_ptr()) as *const u8), (*(hw_cfg)).num_of_mixers);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        return (0 as i32);
    }
    if (((((*(hw_cfg)).len) as u64)) != ((1968u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (1968u64));
        return ((22 as i32)).wrapping_neg();
    }
    ai_scaler_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_ai_scaler);
    if (((((*(ai_scaler_cfg)).src_w) != ((*(hw_cfg)).displayh))) || ((((*(ai_scaler_cfg)).src_h) != ((*(hw_cfg)).displayv)))) {
        __drm_err(((b"invalid scaler input resolution %d %d\n\0".as_ptr()) as *const u8), (*(ai_scaler_cfg)).src_w, (*(ai_scaler_cfg)).src_h);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(ai_scaler_cfg)).dst_w) != ((*(hw_cfg)).panel_width))) || ((((*(ai_scaler_cfg)).dst_h) != ((*(hw_cfg)).panel_height)))) {
        __drm_err(((b"invalid scaler output resolution %d %d\n\0".as_ptr()) as *const u8), (*(ai_scaler_cfg)).dst_w, (*(ai_scaler_cfg)).dst_h);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ai_scaler_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut ai_scaler_base: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut ai_scaler_cfg: *mut drm_msm_ai_scaler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ai_scaler);
    '__lbl_end: {
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        offset = (0 as u32);
        ai_scaler_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ai_scaler);
        if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
            __drm_err(((b"invalid parameters ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
            return ((22 as i32)).wrapping_neg();
        }
        ai_scaler_base = ((*((*((*(ctx)).cap)).sblk)).ai_scaler).base;
        if (!((ai_scaler_base) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AI Scaler not supported on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(ctx)).idx) != ((*((*((((&raw mut (*(hw_cfg)).dspp)) as *mut *mut sde_hw_dspp)).wrapping_offset(((0 as i32)) as isize)))).idx)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AI Scaler need not be programmed on %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
            return (0 as i32);
        }
        if (!(!((*(hw_cfg)).payload).is_null())) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_ai_scaler_v1\0".as_ptr()) as *const u8), (605 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable AI SCALER feature\n\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((ai_scaler_base).wrapping_add((((4 as i32)) as u32))), (0 as u32), ((b"ai_scaler_base + 0x4\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        if (((((*(hw_cfg)).len) as u64)) != ((1968u64))) {
            __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (1968u64));
            return ((22 as i32)).wrapping_neg();
        }
        ai_scaler_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_ai_scaler);
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((ai_scaler_base).wrapping_add((((4 as i32)) as u32))), (*(ai_scaler_cfg)).config, ((b"ai_scaler_base + 0x4\0".as_ptr()) as *const u8));
        if (((*(hw_cfg)).num_of_mixers) == ((((1 as i32)) as u32))) {
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((ai_scaler_base).wrapping_add((((8 as i32)) as u32))), (0 as u32), ((b"ai_scaler_base + 0x8\0".as_ptr()) as *const u8));
        } else {
            if (((*(hw_cfg)).num_of_mixers) == ((((2 as i32)) as u32))) {
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((ai_scaler_base).wrapping_add((((8 as i32)) as u32))), (((1 as i32)) as u32), ((b"ai_scaler_base + 0x8\0".as_ptr()) as *const u8));
            } else {
                __drm_err(((b"invalid number of mixers %d\n\0".as_ptr()) as *const u8), (*(hw_cfg)).num_of_mixers);
                return ((22 as i32)).wrapping_neg();
            }
        }
        width = (((*(ai_scaler_cfg)).src_w) & ((((4095 as i32)) as u32)));
        height = (((*(ai_scaler_cfg)).src_h) & ((((4095 as i32)) as u32)));
        size = ((width) | (((height) << (((16 as i32)) as u32))));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((ai_scaler_base).wrapping_add((((12 as i32)) as u32))), size, ((b"ai_scaler_base + 0xC\0".as_ptr()) as *const u8));
        width = (((*(ai_scaler_cfg)).dst_w) & ((((4095 as i32)) as u32)));
        height = (((*(ai_scaler_cfg)).dst_h) & ((((4095 as i32)) as u32)));
        size = ((width) | (((height) << (((16 as i32)) as u32))));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((ai_scaler_base).wrapping_add((((16 as i32)) as u32))), size, ((b"ai_scaler_base + 0x10\0".as_ptr()) as *const u8));
        if (!(((((((*(ai_scaler_cfg)).config) as u64)) & ((262144 as u64)))) != 0)) {
            break '__lbl_end;
        }
        offset = (((60 as i32)) as u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((485 as i32)) as u32)))) { break '__kf_loop_1; }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"param[%d] = 0x%X\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(ai_scaler_cfg)).param)) as *mut u32)).wrapping_offset((i) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((ai_scaler_base).wrapping_add(offset)), (*((((&raw mut (*(ai_scaler_cfg)).param)) as *mut u32)).wrapping_offset((i) as isize)), ((b"ai_scaler_base + offset\0".as_ptr()) as *const u8));
                { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
            }
        }
    } // label: end
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_ai_scaler_v1\0".as_ptr()) as *const u8), (656 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Enable AI Scaler: src_w:0x%X src_h:0x%X dst_w:0x%X dst_h:0x%X\n\0".as_ptr()) as *const u8), (*(ai_scaler_cfg)).src_w, (*(ai_scaler_cfg)).src_h, (*(ai_scaler_cfg)).dst_w, (*(ai_scaler_cfg)).dst_h);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_ai_scaler_v1\0".as_ptr()) as *const u8), (661 as i32), ((-1i128) as i32), (*(hw_cfg)).num_of_mixers, (*(ai_scaler_cfg)).config, (*(ai_scaler_cfg)).src_w, (*(ai_scaler_cfg)).src_h, (*(ai_scaler_cfg)).dst_w, (*(ai_scaler_cfg)).dst_h, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 665
unsafe extern "C" fn valid_abc_main_layer_cfg_v1(mut aiqe_abc: *mut drm_msm_abc, mut hw_cfg: *mut sde_hw_cp_cfg) -> bool {
    let mut h: u32 = 0 as u32;
    let mut w: u32 = 0 as u32;
    let mut div: u32 = (((1 as i32)) as u32);
    let mut tempw: u32 = 0 as u32;
    let mut temph: u32 = 0 as u32;
    if (((((((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((1 as i32)) as u32)))) == ((0 as u32)))) || ((!(((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).valid)))) {
        { {
}
_printk(((b"\x016[drm] aiqe_abc state %d valid blend plane %d\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((1 as i32)) as u32))), ((((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).valid) as i32)) };
        return ((0 as i32)) != 0;
    }
    if (((((*(hw_cfg)).panel_width) == ((((1080 as i32)) as u32)))) && ((({ let __a: u32 = (*(hw_cfg)).panel_height; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
        div = (((3 as i32)) as u32);
    } else {
        if (((({ let __a: u32 = (*(hw_cfg)).panel_width; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32)))) && ((({ let __a: u32 = (*(hw_cfg)).panel_height; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
            div = (((4 as i32)) as u32);
        } else {
            return ((0 as i32)) != 0;
        }
    }
    h = { let __a: u32 = (*(hw_cfg)).panel_height; let __b: u32 = div; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    w = { let __a: u32 = (*(hw_cfg)).panel_width; let __b: u32 = div; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    temph = (((((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)));
    tempw = (((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((4095 as i32)) as u32)));
    if ((((w) != (tempw))) || (((h) != (temph)))) {
        __drm_err(((b"invalid plane param h %d w %d exp h %d exp w %d\n\0".as_ptr()) as *const u8), tempw, temph, h, w);
        return ((0 as i32)) != 0;
    }
    w = { let __a: u32 = ((((w).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((h) != (((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_h))) || (((w) != (((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_w)))) {
        __drm_err(((b"real plane invalid plane h %d w %d exp h %d exp w %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_h, ((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((0 as i32)) as isize))).plane_w, h, w);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 707
unsafe extern "C" fn valid_abc_udc_layer_cfg_v1(mut aiqe_abc: *mut drm_msm_abc, mut hw_cfg: *mut sde_hw_cp_cfg) -> bool {
    let mut h: u32 = 0 as u32;
    let mut w: u32 = 0 as u32;
    if (!(((((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((2 as i32)) as u32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    if ((((((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((2 as i32)) as u32)))) != 0) && ((!(((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((1 as i32)) as isize))).valid)))) {
        { {
}
_printk(((b"\x016[drm] aiqe_abc state %d valid blend plane %d\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((2 as i32)) as u32))), ((((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((1 as i32)) as isize))).valid) as i32)) };
        return ((0 as i32)) != 0;
    }
    h = (((((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((24 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)));
    w = (((*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset(((24 as i32)) as isize))) & ((((4095 as i32)) as u32)));
    w = { let __a: u32 = ((w).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((h) != (((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((1 as i32)) as isize))).plane_h))) || (((w) != (((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((1 as i32)) as isize))).plane_w)))) {
        __drm_err(((b"virt plane invalid plane h %d w %d exp h %d exp w %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((1 as i32)) as isize))).plane_h, ((*((((&raw mut (*(hw_cfg)).skip_planes)) as *mut sde_cp_skip_blend_plane)).wrapping_offset(((1 as i32)) as isize))).plane_w, h, w);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 737
unsafe extern "C" fn valid_abc_v1_en_cfg(mut aiqe_abc: *mut drm_msm_abc, mut hw_cfg: *mut sde_hw_cp_cfg) -> bool {
    if (!(valid_abc_main_layer_cfg_v1(aiqe_abc, hw_cfg))) {
        return ((0 as i32)) != 0;
    }
    if (!(valid_abc_udc_layer_cfg_v1(aiqe_abc, hw_cfg))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_aiqe_abc_v1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut aiqe_top: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut aiqe_abc: *mut drm_msm_abc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_abc);
    let mut i: u32 = 0 as u32;
    let mut aiqe_base: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((!(!(cfg).is_null()))))) || ((!(!(aiqe_top).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK aiqe top %pK\n\0".as_ptr()) as *const u8), ctx, cfg, aiqe_top);
        return;
    }
    aiqe_base = ((*((*((*(ctx)).cap)).sblk)).aiqe).base;
    if (!((aiqe_base) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"AIQE not supported on DSPP idx %d\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    aiqe_abc = (((*(hw_cfg)).payload) as *mut drm_msm_abc);
    if (((!(!((*(hw_cfg)).payload).is_null()))) || ((!(valid_abc_v1_en_cfg(aiqe_abc, hw_cfg))))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable ABC feature\n\0".as_ptr()) as *const u8));
        if (!(!((*(hw_cfg)).payload).is_null())) {
            sde_setup_aiqe_common_v1(ctx, ((hw_cfg) as *mut core::ffi::c_void), ((aiqe_top) as *mut sde_aiqe_top_level));
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((aiqe_base).wrapping_add((((32 as i32)) as u32))), (0 as u32), ((b"aiqe_base + 0x020\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_aiqe_abc_v1\0".as_ptr()) as *const u8), (773 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (0 as i32), (3235823343 as u32));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((192u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (192u64));
        return;
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).aiqe_wrapper).base).wrapping_add((((4 as i32)) as u32))), (*(aiqe_abc)).src_sel, ((b"ctx->cap->sblk->aiqe_wrapper.base + 0x4\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((44 as i32)) as u32)))) { break '__kf_loop_1; }
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((((aiqe_base).wrapping_add((((32 as i32)) as u32)))) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), (*((((&raw mut (*(aiqe_abc)).param)) as *mut u32)).wrapping_offset((i) as isize)), ((b"aiqe_base + 0x020 + (i * sizeof(u32))\0".as_ptr()) as *const u8));
        }
    }
    sde_setup_aiqe_common_v1(ctx, ((hw_cfg) as *mut core::ffi::c_void), ((aiqe_top) as *mut sde_aiqe_top_level));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_setup_aiqe_abc_v1\0".as_ptr()) as *const u8), (789 as i32), ((-1i128) as i32), (*(ctx)).idx, (*(ctx)).dpu_idx, (1 as i32), (3235823343 as u32));
}

