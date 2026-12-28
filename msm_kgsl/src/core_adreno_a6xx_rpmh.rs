// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx_rpmh
// Source: qcom/opensource/graphics-kernel/adreno_a6xx_rpmh.c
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
    pub static mut adreno_ddr_bcms: [bcm; 3] = unsafe { { let mut __init: [bcm; 3] = core::mem::zeroed();
__init[0].name = ((b"SH0\0".as_ptr()) as *const u8);
__init[0].buswidth = (((16 as i32)) as u32);
__init[1].name = ((b"MC0\0".as_ptr()) as *const u8);
__init[1].buswidth = (((4 as i32)) as u32);
__init[2].name = ((b"ACV\0".as_ptr()) as *const u8);
__init[2].fixed = ((1 as i32)) != 0;
__init } };
    pub static mut adreno_cnoc_bcms: [bcm; 1] = unsafe { { let mut __init: [bcm; 1] = core::mem::zeroed();
__init[0].name = ((b"CN0\0".as_ptr()) as *const u8);
__init[0].buswidth = (((4 as i32)) as u32);
__init } };
}
use __globals::adreno_ddr_bcms;
use __globals::adreno_cnoc_bcms;

// source line 29
unsafe extern "C" fn setup_cx_arc_votes(mut adreno_dev: *mut adreno_device, mut pri_rail: *mut rpmh_arc_vals, mut sec_rail: *mut rpmh_arc_vals, mut freqs: *mut u32, mut vlvls: *mut u32) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hfi = (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
    let mut gmu_cx_vlvl: [u16; 4] = core::mem::zeroed::<[u16; 4]>();
    let mut cx_votes: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut table: *mut hfi_dcvstable_cmd = (((&raw mut (*(hfi)).dcvs_table)) as *mut hfi_dcvstable_cmd);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    (*((((&raw mut (gmu_cx_vlvl))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (0 as u16);
    (*((((&raw mut (gmu_cx_vlvl))) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((*(vlvls).wrapping_offset(((0 as i32)) as isize))) as u16);
    (*((((&raw mut (gmu_cx_vlvl))) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((*(vlvls).wrapping_offset(((1 as i32)) as isize))) as u16);
    core::ptr::write_unaligned(((&raw mut (*(table)).gmu_level_num)) as *mut u32, (((3 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset(((0 as i32)) as isize))).freq)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset(((1 as i32)) as isize))).freq)) as *mut u32, { let __a: u32 = (*(freqs).wrapping_offset(((0 as i32)) as isize)); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset(((2 as i32)) as isize))).freq)) as *mut u32, { let __a: u32 = (*(freqs).wrapping_offset(((1 as i32)) as isize)); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    ret = adreno_rpmh_setup_volt_dependency_tbl((((&raw mut (cx_votes))) as *mut u32), pri_rail, sec_rail, (((&raw mut (gmu_cx_vlvl))) as *mut u16), core::ptr::read_unaligned(((&raw mut (*(table)).gmu_level_num)) as *const u32));
    if (!((ret) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(table)).gmu_level_num)) as *const u32)))) { break '__kf_loop_1; }
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).cx_votes)) as *mut opp_desc)).wrapping_offset((i) as isize))).vote)) as *mut u32, (*((((&raw mut (cx_votes))) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
    }
    return ret;
}

// source line 70
unsafe extern "C" fn setup_gx_arc_votes(mut adreno_dev: *mut adreno_device, mut pri_rail: *mut rpmh_arc_vals, mut sec_rail: *mut rpmh_arc_vals, mut cx_rail: *mut rpmh_arc_vals) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut table: *mut hfi_dcvstable_cmd = (((&raw mut ((*(gmu)).hfi).dcvs_table)) as *mut hfi_dcvstable_cmd);
    let mut index: u32 = 0 as u32;
    let mut vlvl_tbl: [u16; 32] = core::mem::zeroed::<[u16; 32]>();
    let mut gx_votes: [u32; 32] = core::mem::zeroed::<[u32; 32]>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    core::ptr::write_unaligned(((&raw mut (*(table)).gpu_level_num)) as *mut u32, ((((*(device)).pwrctrl).num_pwrlevels).wrapping_add((((1 as i32)) as u32))));
    if ((((core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32)) > ((*(pri_rail)).num))) || (((((core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32)) as u64)) > ((32 as u64))))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Defined more GPU DCVS levels than RPMh can support\n\0".as_ptr()) as *const u8));
 };
        return ((34 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (vlvl_tbl))) as *mut u16)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset(((0 as i32)) as isize))).freq)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset(((0 as i32)) as isize))).dep_vote)) as *mut u32, (0 as u32));
    if ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((0 as i32)) as isize))).cx_level) == ((4294967295 as u32))) {
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset(((0 as i32)) as isize))).dep_vote)) as *mut u32, (4294967295 as u32));
    }
    {
        { { let __v: u32 = (((1 as i32)) as u32); index = __v; __v }; { let __v: i32 = (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32); i = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old } }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            let mut cx_vlvl: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).cx_level;
            (*((((&raw mut (vlvl_tbl))) as *mut u16)).wrapping_offset((index) as isize)) = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).voltage_level) as u16);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((index) as isize))).freq)) as *mut u32, { let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
            ret = adreno_rpmh_to_cx_hlvl(cx_rail, cx_vlvl, (((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((index) as isize))).dep_vote)) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unsupported cx corner: %u\n\0".as_ptr()) as *const u8), cx_vlvl);
 };
                return ret;
            }
        }
    }
    ret = adreno_rpmh_setup_volt_dependency_tbl((((&raw mut (gx_votes))) as *mut u32), pri_rail, sec_rail, (((&raw mut (vlvl_tbl))) as *mut u16), core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32));
    if (!((ret) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32)))) { break '__kf_loop_2; }
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(table)).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((i) as isize))).vote)) as *mut u32, (*((((&raw mut (gx_votes))) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
    }
    return ret;
}

// source line 128
unsafe extern "C" fn build_dcvs_table(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hfi = (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
    let mut gx_arc: rpmh_arc_vals = core::mem::zeroed::<rpmh_arc_vals>();
    let mut cx_arc: rpmh_arc_vals = core::mem::zeroed::<rpmh_arc_vals>();
    let mut mx_arc: rpmh_arc_vals = core::mem::zeroed::<rpmh_arc_vals>();
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut ((*(hfi)).dcvs_table).hdr)) as *mut u32), (4 as i32), (236u64));
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_rpmh_arc_cmds((((&raw mut (gx_arc))) as *mut rpmh_arc_vals), ((b"gfx.lvl\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_rpmh_arc_cmds((((&raw mut (cx_arc))) as *mut rpmh_arc_vals), ((b"cx.lvl\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_rpmh_arc_cmds((((&raw mut (mx_arc))) as *mut rpmh_arc_vals), ((b"mx.lvl\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = setup_cx_arc_votes(adreno_dev, (((&raw mut (cx_arc))) as *mut rpmh_arc_vals), (((&raw mut (mx_arc))) as *mut rpmh_arc_vals), (((&raw mut (*(gmu)).freqs)) as *mut u32), (((&raw mut (*(gmu)).vlvls)) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    return setup_gx_arc_votes(adreno_dev, (((&raw mut (gx_arc))) as *mut rpmh_arc_vals), (((&raw mut (mx_arc))) as *mut rpmh_arc_vals), (((&raw mut (cx_arc))) as *mut rpmh_arc_vals));
}

// source line 162
unsafe extern "C" fn build_bw_table(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ddr: *mut rpmh_bw_votes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmh_bw_votes);
    let mut cnoc: *mut rpmh_bw_votes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmh_bw_votes);
    let mut cnoc_table: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut count: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    ddr = adreno_rpmh_build_bw_votes((((&raw mut (adreno_ddr_bcms))) as *mut bcm), (((3 as u64)) as i32), (*(pwr)).ddr_table, (*(pwr)).ddr_table_count, (((8 as u64)) as u32), (0 as u32), (*(adreno_dev)).gmu_ab);
    if __kforge_is_err(((ddr) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((ddr) as *const core::ffi::c_void))) as i32);
    }
    cnoc_table = kgsl_bus_get_table((*(device)).pdev, ((b"qcom,bus-table-cnoc\0".as_ptr()) as *const u8), (((((&raw mut (count))) as *mut u32)) as *mut i32));
    if ((count) > ((0 as u32))) {
        cnoc = adreno_rpmh_build_bw_votes((((&raw mut (adreno_cnoc_bcms))) as *mut bcm), (((1 as u64)) as i32), cnoc_table, ((count) as i32), (0 as u32), (0 as u32), (*(adreno_dev)).gmu_ab);
    }
    kfree(((cnoc_table) as *const core::ffi::c_void));
    if __kforge_is_err(((cnoc) as *const core::ffi::c_void)) {
        adreno_rpmh_free_bw_votes(ddr);
        return ((__kforge_ptr_err(((cnoc) as *const core::ffi::c_void))) as i32);
    }
    ret = _CMD_MSG_HDR((((&raw mut (((*(gmu)).hfi).bw_table).hdr)) as *mut u32), (3 as i32), (640u64));
    if (ret) != 0 {
        return ret;
    }
    adreno_rpmh_build_bw_table_cmd((((&raw mut ((*(gmu)).hfi).bw_table)) as *mut hfi_bwtable_cmd), ddr, cnoc);
    adreno_rpmh_free_bw_votes(ddr);
    adreno_rpmh_free_bw_votes(cnoc);
    return (0 as i32);
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_build_rpmh_tables(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = build_dcvs_table(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    return build_bw_table(adreno_dev);
}

