// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_phy_snps
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_phy_snps.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[inline(always)]
unsafe extern "C" fn hdmi_phy_snps_operation(mut read: u32, mut write: u32, mut operation: i32) -> u32 {
    match ((operation) as i128) {
        2 => '__kf_sw_1: {
            return ((read) | (write));
        },
        3 => '__kf_sw_1: {
            return ((read) & ((!(write))));
        },
        _ => '__kf_sw_1: {
            return write;
        },
    }
    0 as u32
}

// source line 45
#[inline(always)]
unsafe extern "C" fn HDMI_PHY_CONF_REG(mut phy: *mut hdmi_phy, mut off: u32, mut val: u32, mut op: i32) {
    let mut reg_val: u32 = readl_relaxed((((((((*((*(phy)).io_data)).io).base) as *mut u8).wrapping_offset((off) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    reg_val = hdmi_phy_snps_operation(reg_val, val, op);
    writel_relaxed(reg_val, (((((((*((*(phy)).io_data)).io).base) as *mut u8).wrapping_offset((off) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    usleep_range((((200 as i32)) as u64), (((50000 as i32)) as u64));
}

// source line 55
#[inline(always)]
unsafe extern "C" fn HDMI_PHY_CONF_REG_GRP(mut phy: *mut hdmi_phy, mut reg: u32, mut val: u32, mut op: i32) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            HDMI_PHY_CONF_REG(phy, ((reg).wrapping_add(((i).wrapping_mul((((52 as i32)) as u32))))), val, op);
        }
    }
}

// source line 63
unsafe extern "C" fn hdmi_phy_snps_pa_iso_config(mut phy: *mut hdmi_phy, mut en: bool) {
    let mut operation: i32 = (3 as i32);
    if en {
        operation = (2 as i32);
    }
    HDMI_PHY_CONF_REG(phy, (((36 as i32)) as u32), (((14 as u64)) as u32), operation);
}

// source line 76
unsafe extern "C" fn hdmi_phy_snps_phy_init_config(mut phy: *mut hdmi_phy) {
    let mut operation: i32 = (3 as i32);
    let mut offset: u32 = (((100 as i32)) as u32);
    HDMI_PHY_CONF_REG_GRP(phy, (((360 as i32)) as u32), (((4 as u64)) as u32), (2 as i32));
    HDMI_PHY_CONF_REG(phy, (((320 as i32)) as u32), (((1 as u64)) as u32), (2 as i32));
    usleep_range((((5 as i32)) as u64), (((5000 as i32)) as u64));
    HDMI_PHY_CONF_REG(phy, (((108 as i32)) as u32), (((1 as u64)) as u32), (2 as i32));
    if (*((*(phy)).parser)).alternate_pll {
        operation = (2 as i32);
        offset = (0 as u32);
    }
    HDMI_PHY_CONF_REG(phy, (((36 as i32)) as u32), (((1 as u64)) as u32), operation);
    HDMI_PHY_CONF_REG(phy, (((((164 as i32)) as u32)).wrapping_add(offset)), (((24 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((((168 as i32)) as u32)).wrapping_add(offset)), (((18 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((((172 as i32)) as u32)).wrapping_add(offset)), (((24 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((((184 as i32)) as u32)).wrapping_add(offset)), (((2 as u64)) as u32), (2 as i32));
    writel_relaxed((((77 as i32)) as u32), (((((((*((*(phy)).io_data)).io).base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 112
unsafe extern "C" fn hdmi_phy_snps_tx_lane_reset(mut phy: *mut hdmi_phy, mut com: i32) {
    let mut op: i32 = (3 as i32);
    if ((com) == ((4 as i32))) {
        op = (2 as i32);
    }
    HDMI_PHY_CONF_REG_GRP(phy, (((364 as i32)) as u32), (((32 as u64)) as u32), op);
}

// source line 122
unsafe extern "C" fn hdmi_phy_snps_tx_lane_config(mut phy: *mut hdmi_phy, mut tmds_clk: u32) {
    let mut invert: u8 = (0 as u8);
    let mut op: i32 = 0 as i32;
    let mut max_bit_rate: u32 = (((2500000.0 as f64)) as u32);
    let mut bpp: u32 = (((24 as i32)) as u32);
    if (*((*(phy)).parser)).alternate_pll {
        op = (3 as i32);
    } else {
        op = (2 as i32);
    }
    HDMI_PHY_CONF_REG_GRP(phy, (((360 as i32)) as u32), (((8 as u64)) as u32), op);
    if (invert) != 0 {
        op = (2 as i32);
    } else {
        op = (3 as i32);
    }
    HDMI_PHY_CONF_REG_GRP(phy, (((360 as i32)) as u32), (((1 as u64)) as u32), op);
    HDMI_PHY_CONF_REG_GRP(phy, (((364 as i32)) as u32), (((7 as u64)) as u32), (3 as i32));
    HDMI_PHY_CONF_REG_GRP(phy, (((368 as i32)) as u32), (((48 as u64)) as u32), (2 as i32));
    HDMI_PHY_CONF_REG_GRP(phy, (((356 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG_GRP(phy, (((352 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG_GRP(phy, (((348 as i32)) as u32), (((62 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG_GRP(phy, (((368 as i32)) as u32), (((8 as u64)) as u32), (3 as i32));
    if ((((bpp).wrapping_mul(tmds_clk))) >= (max_bit_rate)) {
        op = (3 as i32);
    } else {
        op = (2 as i32);
    }
    HDMI_PHY_CONF_REG(phy, (((320 as i32)) as u32), (((4 as u64)) as u32), (2 as i32));
    HDMI_PHY_CONF_REG_GRP(phy, (((364 as i32)) as u32), (((24 as u64)) as u32), (2 as i32));
}

// source line 172
unsafe extern "C" fn hdmi_phy_snps_qcsram_init(mut phy: *mut hdmi_phy) {
    writel_relaxed((((1 as u64)) as u32), (((((((*((*(phy)).io_data)).io).base) as *mut u8).wrapping_offset(((548 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 177
unsafe extern "C" fn hdmi_phy_snps_qcsram_deinit(mut phy: *mut hdmi_phy) {
    writel_relaxed((0 as u32), (((((((*((*(phy)).io_data)).io).base) as *mut u8).wrapping_offset(((548 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 182
unsafe extern "C" fn hdmi_phy_snps_disable_hstx_reset(mut phy: *mut hdmi_phy) {
    HDMI_PHY_CONF_REG_GRP(phy, (((364 as i32)) as u32), (((24 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG_GRP(phy, (((328 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((624 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((692 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((96 as i32)) as u32), (0 as u32), (1 as i32));
}

// source line 196
unsafe extern "C" fn hdmi_phy_snps_sw_reset(mut phy: *mut hdmi_phy, mut reset: bool) {
    let mut val: u8 = (0 as u8);
    if reset {
        val = (((1 as i32)) as u8);
    }
    HDMI_PHY_CONF_REG(phy, (((20 as i32)) as u32), ((val) as u32), (1 as i32));
}

// source line 206
unsafe extern "C" fn hdmi_phy_snps_sram_init_wait(mut phy: *mut hdmi_phy, mut no_rom_copy: bool) {
    let mut op: i32 = (1 as i32);
    if no_rom_copy {
        op = (0 as i32);
    }
    hdmi_phy_read_poll_timeout(phy, (((44 as i32)) as u32), (((1 as u64)) as u32));
    HDMI_PHY_CONF_REG(phy, (((64 as i32)) as u32), (((3 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((68 as i32)) as u32), (((224 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((72 as i32)) as u32), (((24 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((76 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((56 as i32)) as u32), (((3 as i32)) as u32), (1 as i32));
    ndelay((((400 as i32)) as u64));
    HDMI_PHY_CONF_REG(phy, (((56 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((64 as i32)) as u32), (((5 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((68 as i32)) as u32), (((144 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((72 as i32)) as u32), (((12 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((76 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((56 as i32)) as u32), (((3 as i32)) as u32), (1 as i32));
    ndelay((((400 as i32)) as u64));
    HDMI_PHY_CONF_REG(phy, (((56 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((24 as i32)) as u32), (((7 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((64 as i32)) as u32), (((26 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((68 as i32)) as u32), (((224 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((72 as i32)) as u32), (((160 as i32)) as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((76 as i32)) as u32), (0 as u32), (1 as i32));
    HDMI_PHY_CONF_REG(phy, (((56 as i32)) as u32), (((3 as i32)) as u32), (1 as i32));
    ndelay((((400 as i32)) as u64));
    HDMI_PHY_CONF_REG(phy, (((56 as i32)) as u32), (0 as u32), (1 as i32));
    if ((op) == ((0 as i32))) {
        HDMI_PHY_CONF_REG(phy, (((40 as i32)) as u32), (((2 as u64)) as u32), op);
    } else {
        HDMI_PHY_CONF_REG(phy, (((40 as i32)) as u32), (((2 as u64)) as u32), op);
    }
}

// source line 250
unsafe extern "C" fn hdmi_phy_snps_tx_ack_wait(mut phy: *mut hdmi_phy) -> bool {
    let mut rv: bool = ((1 as i32)) != 0;
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            { let __old = rv; let __nv = (__old & ((((hdmi_phy_read_poll_timeout(phy, (((((336 as i32)).wrapping_add(((i).wrapping_mul((52 as i32)))))) as u32), (((1 as u64)) as u32))) as i32)) != 0)); rv = __nv; __nv };
            if (!(rv)) {
                break '__kf_loop_1;
            }
        }
    }
    return rv;
}

// source line 264
unsafe extern "C" fn hdmi_phy_snps_tx_data_en(mut phy: *mut hdmi_phy, mut en: bool) {
    let mut op: i32 = (3 as i32);
    if en {
        op = (2 as i32);
    }
    HDMI_PHY_CONF_REG(phy, (((320 as i32)) as u32), (((2 as u64)) as u32), op);
}

// source line 274
unsafe extern "C" fn hdmi_phy_snps_init(mut phy: *mut hdmi_phy) -> i32 {
    hdmi_phy_snps_pa_iso_config(phy, ((0 as i32)) != 0);
    hdmi_phy_snps_sw_reset(phy, ((0 as i32)) != 0);
    hdmi_phy_snps_tx_lane_reset(phy, (4 as i32));
    hdmi_phy_snps_phy_init_config(phy);
    return (0 as i32);
}

// source line 284
unsafe extern "C" fn hdmi_phy_snps_config(mut phy: *mut hdmi_phy, mut rate: u32) -> i32 {
    hdmi_phy_snps_init(phy);
    (*(phy)).tmds_clk = rate;
    hdmi_phy_snps_tx_lane_config(phy, rate);
    hdmi_phy_snps_qcsram_init(phy);
    usleep_range((((5 as i32)) as u64), (((5000 as i32)) as u64));
    hdmi_phy_snps_qcsram_deinit(phy);
    hdmi_phy_snps_tx_lane_reset(phy, (5 as i32));
    return (0 as i32);
}

// source line 302
unsafe extern "C" fn hdmi_phy_snps_pre_enable(mut phy: *mut hdmi_phy) -> i32 {
    hdmi_phy_snps_disable_hstx_reset(phy);
    hdmi_phy_snps_sw_reset(phy, ((0 as i32)) != 0);
    hdmi_phy_snps_sram_init_wait(phy, ((0 as i32)) != 0);
    hdmi_phy_snps_tx_ack_wait(phy);
    return (0 as i32);
}

// source line 317
unsafe extern "C" fn hdmi_phy_snps_enable(mut phy: *mut hdmi_phy) -> i32 {
    hdmi_phy_snps_tx_data_en(phy, ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 324
unsafe extern "C" fn hdmi_phy_snps_pre_disable(mut phy: *mut hdmi_phy) -> i32 {
    hdmi_phy_snps_tx_data_en(phy, ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 337
unsafe extern "C" fn hdmi_phy_snps_disable(mut phy: *mut hdmi_phy) -> i32 {
    hdmi_phy_snps_sw_reset(phy, ((1 as i32)) != 0);
    hdmi_phy_snps_tx_lane_reset(phy, (4 as i32));
    hdmi_phy_snps_pa_iso_config(phy, ((1 as i32)) != 0);
    (*(phy)).tmds_clk = (0 as u32);
    return (0 as i32);
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_phy_snps_register(mut phy: *mut hdmi_phy) {
    if (!(!(phy).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_phy_snps_register\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    (*(phy)).init = Some(hdmi_phy_snps_init);
    (*(phy)).config = Some(hdmi_phy_snps_config);
    (*(phy)).pre_enable = Some(hdmi_phy_snps_pre_enable);
    (*(phy)).enable = Some(hdmi_phy_snps_enable);
    (*(phy)).pre_disable = Some(hdmi_phy_snps_pre_disable);
    (*(phy)).disable = Some(hdmi_phy_snps_disable);
}

// source line 366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_phy_snps_unregister(mut phy: *mut hdmi_phy) {
    if (!(!(phy).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_phy_snps_unregister\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi_phy_snps_pre_disable(phy);
    hdmi_phy_snps_disable(phy);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]complete\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

