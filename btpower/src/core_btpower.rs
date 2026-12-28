// ===========================================================================
// LAYER 1: Module Core Logic — btpower
// Source: qcom/opensource/bt-kernel/pwr/btpower.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut bt_vregs_info_qca61x4_937x: [vreg_data; 3] = unsafe { { let mut __init: [vreg_data; 3] = core::mem::zeroed();
__init[0].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[0].name = ((b"qcom,bt-vdd-aon\0".as_ptr()) as *const u8);
__init[0].min_vol = (((928000 as i32)) as u32);
__init[0].max_vol = (((928000 as i32)) as u32);
__init[0].load_curr = (0 as u32);
__init[0].is_enabled = ((0 as i32)) != 0;
__init[0].is_retention_supp = ((0 as i32)) != 0;
__init[0].indx.init = (2 as i32);
__init[0].indx.crash = (18 as i32);
__init[1].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[1].name = ((b"qcom,bt-vdd-io\0".as_ptr()) as *const u8);
__init[1].min_vol = (((1710000 as i32)) as u32);
__init[1].max_vol = (((3460000 as i32)) as u32);
__init[1].load_curr = (0 as u32);
__init[1].is_enabled = ((0 as i32)) != 0;
__init[1].is_retention_supp = ((0 as i32)) != 0;
__init[1].indx.init = (10 as i32);
__init[1].indx.crash = (26 as i32);
__init[2].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[2].name = ((b"qcom,bt-vdd-core\0".as_ptr()) as *const u8);
__init[2].min_vol = (((3135000 as i32)) as u32);
__init[2].max_vol = (((3465000 as i32)) as u32);
__init[2].load_curr = (0 as u32);
__init[2].is_enabled = ((0 as i32)) != 0;
__init[2].is_retention_supp = ((0 as i32)) != 0;
__init[2].indx.init = (9 as i32);
__init[2].indx.crash = (25 as i32);
__init } };
    pub static mut bt_vregs_info_qca6xx0: [vreg_data; 9] = unsafe { { let mut __init: [vreg_data; 9] = core::mem::zeroed();
__init[0].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[0].name = ((b"qcom,bt-vdd-io\0".as_ptr()) as *const u8);
__init[0].min_vol = (((1800000 as i32)) as u32);
__init[0].max_vol = (((1800000 as i32)) as u32);
__init[0].load_curr = (0 as u32);
__init[0].is_enabled = ((0 as i32)) != 0;
__init[0].is_retention_supp = ((1 as i32)) != 0;
__init[0].indx.init = (10 as i32);
__init[0].indx.crash = (26 as i32);
__init[1].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[1].name = ((b"qcom,bt-vdd-aon\0".as_ptr()) as *const u8);
__init[1].min_vol = (((966000 as i32)) as u32);
__init[1].max_vol = (((966000 as i32)) as u32);
__init[1].load_curr = (0 as u32);
__init[1].is_enabled = ((0 as i32)) != 0;
__init[1].is_retention_supp = ((1 as i32)) != 0;
__init[1].indx.init = (2 as i32);
__init[1].indx.crash = (18 as i32);
__init[2].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[2].name = ((b"qcom,bt-vdd-rfacmn\0".as_ptr()) as *const u8);
__init[2].min_vol = (((950000 as i32)) as u32);
__init[2].max_vol = (((950000 as i32)) as u32);
__init[2].load_curr = (0 as u32);
__init[2].is_enabled = ((0 as i32)) != 0;
__init[2].is_retention_supp = ((1 as i32)) != 0;
__init[2].indx.init = (13 as i32);
__init[2].indx.crash = (29 as i32);
__init[3].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[3].name = ((b"qcom,bt-vdd-dig\0".as_ptr()) as *const u8);
__init[3].min_vol = (((966000 as i32)) as u32);
__init[3].max_vol = (((966000 as i32)) as u32);
__init[3].load_curr = (0 as u32);
__init[3].is_enabled = ((0 as i32)) != 0;
__init[3].is_retention_supp = ((1 as i32)) != 0;
__init[3].indx.init = (3 as i32);
__init[3].indx.crash = (19 as i32);
__init[4].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[4].name = ((b"qcom,bt-vdd-rfa-0p8\0".as_ptr()) as *const u8);
__init[4].min_vol = (((950000 as i32)) as u32);
__init[4].max_vol = (((952000 as i32)) as u32);
__init[4].load_curr = (0 as u32);
__init[4].is_enabled = ((0 as i32)) != 0;
__init[4].is_retention_supp = ((1 as i32)) != 0;
__init[4].indx.init = (12 as i32);
__init[4].indx.crash = (28 as i32);
__init[5].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[5].name = ((b"qcom,bt-vdd-rfa1\0".as_ptr()) as *const u8);
__init[5].min_vol = (((1900000 as i32)) as u32);
__init[5].max_vol = (((1900000 as i32)) as u32);
__init[5].load_curr = (0 as u32);
__init[5].is_enabled = ((0 as i32)) != 0;
__init[5].is_retention_supp = ((1 as i32)) != 0;
__init[5].indx.init = (4 as i32);
__init[5].indx.crash = (20 as i32);
__init[6].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[6].name = ((b"qcom,bt-vdd-rfa2\0".as_ptr()) as *const u8);
__init[6].min_vol = (((1900000 as i32)) as u32);
__init[6].max_vol = (((1900000 as i32)) as u32);
__init[6].load_curr = (0 as u32);
__init[6].is_enabled = ((0 as i32)) != 0;
__init[6].is_retention_supp = ((1 as i32)) != 0;
__init[6].indx.init = (5 as i32);
__init[6].indx.crash = (21 as i32);
__init[7].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[7].name = ((b"qcom,bt-vdd-asd\0".as_ptr()) as *const u8);
__init[7].min_vol = (((2800000 as i32)) as u32);
__init[7].max_vol = (((2800000 as i32)) as u32);
__init[7].load_curr = (0 as u32);
__init[7].is_enabled = ((0 as i32)) != 0;
__init[7].is_retention_supp = ((1 as i32)) != 0;
__init[7].indx.init = (6 as i32);
__init[7].indx.crash = (22 as i32);
__init[8].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[8].name = ((b"qcom,bt-vdd-ipa-2p2\0".as_ptr()) as *const u8);
__init[8].min_vol = (((2200000 as i32)) as u32);
__init[8].max_vol = (((2210000 as i32)) as u32);
__init[8].load_curr = (0 as u32);
__init[8].is_enabled = ((0 as i32)) != 0;
__init[8].is_retention_supp = ((1 as i32)) != 0;
__init[8].indx.init = (30 as i32);
__init[8].indx.crash = (31 as i32);
__init } };
    pub static mut bt_vregs_info_wcn6450: [vreg_data; 8] = unsafe { { let mut __init: [vreg_data; 8] = core::mem::zeroed();
__init[0].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[0].name = ((b"qcom,bt-vdd-io\0".as_ptr()) as *const u8);
__init[0].min_vol = (((1256000 as i32)) as u32);
__init[0].max_vol = (((1408000 as i32)) as u32);
__init[0].load_curr = (0 as u32);
__init[0].is_enabled = ((0 as i32)) != 0;
__init[0].is_retention_supp = ((1 as i32)) != 0;
__init[0].indx.init = (10 as i32);
__init[0].indx.crash = (26 as i32);
__init[1].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[1].name = ((b"qcom,bt-vdd-aon\0".as_ptr()) as *const u8);
__init[1].min_vol = (((920000 as i32)) as u32);
__init[1].max_vol = (((1040000 as i32)) as u32);
__init[1].load_curr = (0 as u32);
__init[1].is_enabled = ((0 as i32)) != 0;
__init[1].is_retention_supp = ((1 as i32)) != 0;
__init[1].indx.init = (2 as i32);
__init[1].indx.crash = (18 as i32);
__init[2].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[2].name = ((b"qcom,bt-vdd-dig\0".as_ptr()) as *const u8);
__init[2].min_vol = (((920000 as i32)) as u32);
__init[2].max_vol = (((1040000 as i32)) as u32);
__init[2].load_curr = (0 as u32);
__init[2].is_enabled = ((0 as i32)) != 0;
__init[2].is_retention_supp = ((1 as i32)) != 0;
__init[2].indx.init = (3 as i32);
__init[2].indx.crash = (19 as i32);
__init[3].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[3].name = ((b"qcom,bt-vdd-rfa-0p8\0".as_ptr()) as *const u8);
__init[3].min_vol = (((950000 as i32)) as u32);
__init[3].max_vol = (((952000 as i32)) as u32);
__init[3].load_curr = (0 as u32);
__init[3].is_enabled = ((0 as i32)) != 0;
__init[3].is_retention_supp = ((1 as i32)) != 0;
__init[3].indx.init = (12 as i32);
__init[3].indx.crash = (28 as i32);
__init[4].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[4].name = ((b"qcom,bt-vdd-rfa1\0".as_ptr()) as *const u8);
__init[4].min_vol = (((1856000 as i32)) as u32);
__init[4].max_vol = (((2040000 as i32)) as u32);
__init[4].load_curr = (0 as u32);
__init[4].is_enabled = ((0 as i32)) != 0;
__init[4].is_retention_supp = ((1 as i32)) != 0;
__init[4].indx.init = (4 as i32);
__init[4].indx.crash = (20 as i32);
__init[5].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[5].name = ((b"qcom,bt-vdd-rfa2\0".as_ptr()) as *const u8);
__init[5].min_vol = (((1256000 as i32)) as u32);
__init[5].max_vol = (((1408000 as i32)) as u32);
__init[5].load_curr = (0 as u32);
__init[5].is_enabled = ((0 as i32)) != 0;
__init[5].is_retention_supp = ((1 as i32)) != 0;
__init[5].indx.init = (5 as i32);
__init[5].indx.crash = (21 as i32);
__init[6].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[6].name = ((b"qcom,bt-vdd-pa\0".as_ptr()) as *const u8);
__init[6].min_vol = (((3300000 as i32)) as u32);
__init[6].max_vol = (((3300000 as i32)) as u32);
__init[6].load_curr = (0 as u32);
__init[6].is_enabled = ((0 as i32)) != 0;
__init[6].is_retention_supp = ((1 as i32)) != 0;
__init[6].indx.init = (8 as i32);
__init[6].indx.crash = (24 as i32);
__init[7].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[7].name = ((b"qcom,bt-vdd-pa-5g\0".as_ptr()) as *const u8);
__init[7].min_vol = (((3300000 as i32)) as u32);
__init[7].max_vol = (((3300000 as i32)) as u32);
__init[7].load_curr = (0 as u32);
__init[7].is_enabled = ((0 as i32)) != 0;
__init[7].is_retention_supp = ((1 as i32)) != 0;
__init[7].indx.init = (6 as i32);
__init[7].indx.crash = (22 as i32);
__init } };
    pub static mut bt_vregs_info_kiwi: [vreg_data; 9] = unsafe { { let mut __init: [vreg_data; 9] = core::mem::zeroed();
__init[0].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[0].name = ((b"qcom,bt-vdd18-aon\0".as_ptr()) as *const u8);
__init[0].min_vol = (((1800000 as i32)) as u32);
__init[0].max_vol = (((1800000 as i32)) as u32);
__init[0].load_curr = (0 as u32);
__init[0].is_enabled = ((0 as i32)) != 0;
__init[0].is_retention_supp = ((1 as i32)) != 0;
__init[0].indx.init = (11 as i32);
__init[0].indx.crash = (27 as i32);
__init[1].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[1].name = ((b"qcom,bt-vdd12-io\0".as_ptr()) as *const u8);
__init[1].min_vol = (((1200000 as i32)) as u32);
__init[1].max_vol = (((1200000 as i32)) as u32);
__init[1].load_curr = (0 as u32);
__init[1].is_enabled = ((0 as i32)) != 0;
__init[1].is_retention_supp = ((1 as i32)) != 0;
__init[1].indx.init = (10 as i32);
__init[1].indx.crash = (26 as i32);
__init[2].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[2].name = ((b"qcom,bt-vdd-aon\0".as_ptr()) as *const u8);
__init[2].min_vol = (((950000 as i32)) as u32);
__init[2].max_vol = (((950000 as i32)) as u32);
__init[2].load_curr = (0 as u32);
__init[2].is_enabled = ((0 as i32)) != 0;
__init[2].is_retention_supp = ((1 as i32)) != 0;
__init[2].indx.init = (2 as i32);
__init[2].indx.crash = (18 as i32);
__init[3].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[3].name = ((b"qcom,bt-vdd-rfaOp8\0".as_ptr()) as *const u8);
__init[3].min_vol = (((950000 as i32)) as u32);
__init[3].max_vol = (((950000 as i32)) as u32);
__init[3].load_curr = (0 as u32);
__init[3].is_enabled = ((0 as i32)) != 0;
__init[3].is_retention_supp = ((1 as i32)) != 0;
__init[3].indx.init = (13 as i32);
__init[3].indx.crash = (29 as i32);
__init[4].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[4].name = ((b"qcom,bt-vdd-dig\0".as_ptr()) as *const u8);
__init[4].min_vol = (((950000 as i32)) as u32);
__init[4].max_vol = (((950000 as i32)) as u32);
__init[4].load_curr = (0 as u32);
__init[4].is_enabled = ((0 as i32)) != 0;
__init[4].is_retention_supp = ((1 as i32)) != 0;
__init[4].indx.init = (3 as i32);
__init[4].indx.crash = (19 as i32);
__init[5].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[5].name = ((b"qcom,bt-vdd-rfaOp8\0".as_ptr()) as *const u8);
__init[5].min_vol = (((950000 as i32)) as u32);
__init[5].max_vol = (((952000 as i32)) as u32);
__init[5].load_curr = (0 as u32);
__init[5].is_enabled = ((0 as i32)) != 0;
__init[5].is_retention_supp = ((1 as i32)) != 0;
__init[5].indx.init = (12 as i32);
__init[5].indx.crash = (28 as i32);
__init[6].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[6].name = ((b"qcom,bt-vdd-rfa1\0".as_ptr()) as *const u8);
__init[6].min_vol = (((1350000 as i32)) as u32);
__init[6].max_vol = (((1350000 as i32)) as u32);
__init[6].load_curr = (0 as u32);
__init[6].is_enabled = ((0 as i32)) != 0;
__init[6].is_retention_supp = ((1 as i32)) != 0;
__init[6].indx.init = (4 as i32);
__init[6].indx.crash = (20 as i32);
__init[7].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[7].name = ((b"qcom,bt-vdd-rfa2\0".as_ptr()) as *const u8);
__init[7].min_vol = (((1900000 as i32)) as u32);
__init[7].max_vol = (((1900000 as i32)) as u32);
__init[7].load_curr = (0 as u32);
__init[7].is_enabled = ((0 as i32)) != 0;
__init[7].is_retention_supp = ((1 as i32)) != 0;
__init[7].indx.init = (5 as i32);
__init[7].indx.crash = (21 as i32);
__init[8].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[8].name = ((b"qcom,bt-ant-ldo\0".as_ptr()) as *const u8);
__init[8].min_vol = (((1776000 as i32)) as u32);
__init[8].max_vol = (((1776000 as i32)) as u32);
__init[8].load_curr = (0 as u32);
__init[8].is_enabled = ((0 as i32)) != 0;
__init[8].is_retention_supp = ((1 as i32)) != 0;
__init[8].indx.init = (14 as i32);
__init[8].indx.crash = (32 as i32);
__init } };
    pub static mut bt_vregs_info_cologne: [vreg_data; 9] = unsafe { { let mut __init: [vreg_data; 9] = core::mem::zeroed();
__init[0].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[0].name = ((b"qcom,bt-vdd18-aon\0".as_ptr()) as *const u8);
__init[0].min_vol = (((1800000 as i32)) as u32);
__init[0].max_vol = (((1800000 as i32)) as u32);
__init[0].load_curr = (0 as u32);
__init[0].is_enabled = ((0 as i32)) != 0;
__init[0].is_retention_supp = ((1 as i32)) != 0;
__init[0].indx.init = (11 as i32);
__init[0].indx.crash = (27 as i32);
__init[1].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[1].name = ((b"qcom,bt-vdd12-io\0".as_ptr()) as *const u8);
__init[1].min_vol = (((1200000 as i32)) as u32);
__init[1].max_vol = (((1200000 as i32)) as u32);
__init[1].load_curr = (0 as u32);
__init[1].is_enabled = ((0 as i32)) != 0;
__init[1].is_retention_supp = ((1 as i32)) != 0;
__init[1].indx.init = (10 as i32);
__init[1].indx.crash = (26 as i32);
__init[2].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[2].name = ((b"qcom,bt-vdd-aon\0".as_ptr()) as *const u8);
__init[2].min_vol = (((950000 as i32)) as u32);
__init[2].max_vol = (((950000 as i32)) as u32);
__init[2].load_curr = (0 as u32);
__init[2].is_enabled = ((0 as i32)) != 0;
__init[2].is_retention_supp = ((1 as i32)) != 0;
__init[2].indx.init = (2 as i32);
__init[2].indx.crash = (18 as i32);
__init[3].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[3].name = ((b"qcom,bt-vdd-rfaOp8\0".as_ptr()) as *const u8);
__init[3].min_vol = (((950000 as i32)) as u32);
__init[3].max_vol = (((950000 as i32)) as u32);
__init[3].load_curr = (0 as u32);
__init[3].is_enabled = ((0 as i32)) != 0;
__init[3].is_retention_supp = ((1 as i32)) != 0;
__init[3].indx.init = (13 as i32);
__init[3].indx.crash = (29 as i32);
__init[4].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[4].name = ((b"qcom,bt-vdd-dig\0".as_ptr()) as *const u8);
__init[4].min_vol = (((950000 as i32)) as u32);
__init[4].max_vol = (((950000 as i32)) as u32);
__init[4].load_curr = (0 as u32);
__init[4].is_enabled = ((0 as i32)) != 0;
__init[4].is_retention_supp = ((1 as i32)) != 0;
__init[4].indx.init = (3 as i32);
__init[4].indx.crash = (19 as i32);
__init[5].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[5].name = ((b"qcom,bt-vdd-rfaOp8\0".as_ptr()) as *const u8);
__init[5].min_vol = (((950000 as i32)) as u32);
__init[5].max_vol = (((952000 as i32)) as u32);
__init[5].load_curr = (0 as u32);
__init[5].is_enabled = ((0 as i32)) != 0;
__init[5].is_retention_supp = ((1 as i32)) != 0;
__init[5].indx.init = (12 as i32);
__init[5].indx.crash = (28 as i32);
__init[6].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[6].name = ((b"qcom,bt-vdd-rfa1\0".as_ptr()) as *const u8);
__init[6].min_vol = (((1350000 as i32)) as u32);
__init[6].max_vol = (((1350000 as i32)) as u32);
__init[6].load_curr = (0 as u32);
__init[6].is_enabled = ((0 as i32)) != 0;
__init[6].is_retention_supp = ((1 as i32)) != 0;
__init[6].indx.init = (4 as i32);
__init[6].indx.crash = (20 as i32);
__init[7].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[7].name = ((b"qcom,bt-vdd-rfa2\0".as_ptr()) as *const u8);
__init[7].min_vol = (((1900000 as i32)) as u32);
__init[7].max_vol = (((1900000 as i32)) as u32);
__init[7].load_curr = (0 as u32);
__init[7].is_enabled = ((0 as i32)) != 0;
__init[7].is_retention_supp = ((1 as i32)) != 0;
__init[7].indx.init = (5 as i32);
__init[7].indx.crash = (21 as i32);
__init[8].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[8].name = ((b"qcom,bt-ant-ldo\0".as_ptr()) as *const u8);
__init[8].min_vol = (((1776000 as i32)) as u32);
__init[8].max_vol = (((1776000 as i32)) as u32);
__init[8].load_curr = (0 as u32);
__init[8].is_enabled = ((0 as i32)) != 0;
__init[8].is_retention_supp = ((1 as i32)) != 0;
__init[8].indx.init = (14 as i32);
__init[8].indx.crash = (32 as i32);
__init } };
    pub static mut bt_vregs_info_wcn_m2: [vreg_data; 1] = unsafe { { let mut __init: [vreg_data; 1] = core::mem::zeroed();
__init } };
    pub static mut platform_vregs_info_peach: [vreg_data; 9] = unsafe { { let mut __init: [vreg_data; 9] = core::mem::zeroed();
__init[0].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[0].name = ((b"qcom,bt-vdd18-aon\0".as_ptr()) as *const u8);
__init[0].min_vol = (((1620000 as i32)) as u32);
__init[0].max_vol = (((1980000 as i32)) as u32);
__init[0].load_curr = (0 as u32);
__init[0].is_enabled = ((0 as i32)) != 0;
__init[0].is_retention_supp = ((1 as i32)) != 0;
__init[0].indx.init = (11 as i32);
__init[0].indx.crash = (27 as i32);
__init[1].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[1].name = ((b"qcom,bt-vdd12-io\0".as_ptr()) as *const u8);
__init[1].min_vol = (((1080000 as i32)) as u32);
__init[1].max_vol = (((1980000 as i32)) as u32);
__init[1].load_curr = (0 as u32);
__init[1].is_enabled = ((0 as i32)) != 0;
__init[1].is_retention_supp = ((1 as i32)) != 0;
__init[1].indx.init = (10 as i32);
__init[1].indx.crash = (26 as i32);
__init[2].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[2].name = ((b"qcom,bt-ant-ldo\0".as_ptr()) as *const u8);
__init[2].min_vol = (((1776000 as i32)) as u32);
__init[2].max_vol = (((2300000 as i32)) as u32);
__init[2].load_curr = (0 as u32);
__init[2].is_enabled = ((0 as i32)) != 0;
__init[2].is_retention_supp = ((1 as i32)) != 0;
__init[2].indx.init = (14 as i32);
__init[2].indx.crash = (32 as i32);
__init[3].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[3].name = ((b"qcom,bt-vdd-dig\0".as_ptr()) as *const u8);
__init[3].min_vol = (((700000 as i32)) as u32);
__init[3].max_vol = (((2100000 as i32)) as u32);
__init[3].load_curr = (0 as u32);
__init[3].is_enabled = ((0 as i32)) != 0;
__init[3].is_retention_supp = ((1 as i32)) != 0;
__init[3].indx.init = (3 as i32);
__init[3].indx.crash = (19 as i32);
__init[4].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[4].name = ((b"qcom,bt-vdd-aon\0".as_ptr()) as *const u8);
__init[4].min_vol = (((800000 as i32)) as u32);
__init[4].max_vol = (((2100000 as i32)) as u32);
__init[4].load_curr = (0 as u32);
__init[4].is_enabled = ((0 as i32)) != 0;
__init[4].is_retention_supp = ((1 as i32)) != 0;
__init[4].indx.init = (2 as i32);
__init[4].indx.crash = (18 as i32);
__init[5].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[5].name = ((b"qcom,bt-vdd-rfa0p75\0".as_ptr()) as *const u8);
__init[5].min_vol = (((800000 as i32)) as u32);
__init[5].max_vol = (((2100000 as i32)) as u32);
__init[5].load_curr = (0 as u32);
__init[5].is_enabled = ((0 as i32)) != 0;
__init[5].is_retention_supp = ((1 as i32)) != 0;
__init[5].indx.init = (12 as i32);
__init[5].indx.crash = (28 as i32);
__init[6].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[6].name = ((b"qcom,bt-vdd-rfa1p8\0".as_ptr()) as *const u8);
__init[6].min_vol = (((1850000 as i32)) as u32);
__init[6].max_vol = (((2100000 as i32)) as u32);
__init[6].load_curr = (0 as u32);
__init[6].is_enabled = ((0 as i32)) != 0;
__init[6].is_retention_supp = ((1 as i32)) != 0;
__init[6].indx.init = (5 as i32);
__init[6].indx.crash = (21 as i32);
__init[7].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[7].name = ((b"qcom,bt-vdd-rfa1p25\0".as_ptr()) as *const u8);
__init[7].min_vol = (((1300000 as i32)) as u32);
__init[7].max_vol = (((2100000 as i32)) as u32);
__init[7].load_curr = (0 as u32);
__init[7].is_enabled = ((0 as i32)) != 0;
__init[7].is_retention_supp = ((1 as i32)) != 0;
__init[7].indx.init = (4 as i32);
__init[7].indx.crash = (20 as i32);
__init[8].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[8].name = ((b"qcom,bt-vdd-wlan-aon\0".as_ptr()) as *const u8);
__init[8].min_vol = (((950000 as i32)) as u32);
__init[8].max_vol = (((950000 as i32)) as u32);
__init[8].load_curr = (0 as u32);
__init[8].is_enabled = ((0 as i32)) != 0;
__init[8].is_retention_supp = ((0 as i32)) != 0;
__init[8].indx.init = (15 as i32);
__init[8].indx.crash = (33 as i32);
__init } };
    pub static mut __kforge_cl_0: [vreg_data; 5] = unsafe { { let mut __init: [vreg_data; 5] = core::mem::zeroed();
__init[0].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[0].name = ((b"qcom,bt-vdd-smps\0".as_ptr()) as *const u8);
__init[0].min_vol = (((984000 as i32)) as u32);
__init[0].max_vol = (((984000 as i32)) as u32);
__init[0].load_curr = (0 as u32);
__init[0].is_enabled = ((0 as i32)) != 0;
__init[0].is_retention_supp = ((0 as i32)) != 0;
__init[0].indx.init = (34 as i32);
__init[0].indx.crash = (35 as i32);
__init[1].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[1].name = ((b"qcom,bt-vdd-io\0".as_ptr()) as *const u8);
__init[1].min_vol = (((1700000 as i32)) as u32);
__init[1].max_vol = (((1900000 as i32)) as u32);
__init[1].load_curr = (0 as u32);
__init[1].is_enabled = ((0 as i32)) != 0;
__init[1].is_retention_supp = ((0 as i32)) != 0;
__init[1].indx.init = (10 as i32);
__init[1].indx.crash = (26 as i32);
__init[2].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[2].name = ((b"qcom,bt-vdd-core\0".as_ptr()) as *const u8);
__init[2].min_vol = (((1304000 as i32)) as u32);
__init[2].max_vol = (((1304000 as i32)) as u32);
__init[2].load_curr = (0 as u32);
__init[2].is_enabled = ((0 as i32)) != 0;
__init[2].is_retention_supp = ((0 as i32)) != 0;
__init[2].indx.init = (9 as i32);
__init[2].indx.crash = (25 as i32);
__init[3].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[3].name = ((b"qcom,bt-vdd-pa\0".as_ptr()) as *const u8);
__init[3].min_vol = (((3000000 as i32)) as u32);
__init[3].max_vol = (((3312000 as i32)) as u32);
__init[3].load_curr = (0 as u32);
__init[3].is_enabled = ((0 as i32)) != 0;
__init[3].is_retention_supp = ((0 as i32)) != 0;
__init[3].indx.init = (8 as i32);
__init[3].indx.crash = (24 as i32);
__init[4].reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
__init[4].name = ((b"qcom,bt-vdd-xtal\0".as_ptr()) as *const u8);
__init[4].min_vol = (((1700000 as i32)) as u32);
__init[4].max_vol = (((1900000 as i32)) as u32);
__init[4].load_curr = (0 as u32);
__init[4].is_enabled = ((0 as i32)) != 0;
__init[4].is_retention_supp = ((0 as i32)) != 0;
__init[4].indx.init = (7 as i32);
__init[4].indx.crash = (23 as i32);
__init } };
    pub static mut vreg_info_wcn399x: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 119u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 110u8;
__init.compatible[8] = 51u8;
__init.compatible[9] = 57u8;
__init.compatible[10] = 57u8;
__init.compatible[11] = 48u8;
__init.bt_vregs = (((&raw mut (__kforge_cl_0))) as *mut vreg_data);
__init.bt_num_vregs = (5 as i32);
__init } };
    pub static mut vreg_info_qca6174: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 113u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 97u8;
__init.compatible[8] = 54u8;
__init.compatible[9] = 49u8;
__init.compatible[10] = 55u8;
__init.compatible[11] = 52u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_qca61x4_937x))) as *mut vreg_data);
__init.bt_num_vregs = (((3 as u64)) as i32);
__init } };
    pub static mut vreg_info_qca6390: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 113u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 97u8;
__init.compatible[8] = 54u8;
__init.compatible[9] = 51u8;
__init.compatible[10] = 57u8;
__init.compatible[11] = 48u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_qca6xx0))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_qca6490: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 113u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 97u8;
__init.compatible[8] = 54u8;
__init.compatible[9] = 52u8;
__init.compatible[10] = 57u8;
__init.compatible[11] = 48u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_qca6xx0))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_kiwi: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 107u8;
__init.compatible[6] = 105u8;
__init.compatible[7] = 119u8;
__init.compatible[8] = 105u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_kiwi))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_cologne: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 119u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 110u8;
__init.compatible[8] = 55u8;
__init.compatible[9] = 55u8;
__init.compatible[10] = 54u8;
__init.compatible[11] = 48u8;
__init.compatible[12] = 45u8;
__init.compatible[13] = 98u8;
__init.compatible[14] = 116u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_cologne))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_wcn_m2: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 119u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 110u8;
__init.compatible[8] = 45u8;
__init.compatible[9] = 109u8;
__init.compatible[10] = 50u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_wcn_m2))) as *mut vreg_data);
__init.bt_num_vregs = (((1 as u64)) as i32);
__init } };
    pub static mut vreg_info_kiwi_no_share_ant_power: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 107u8;
__init.compatible[6] = 105u8;
__init.compatible[7] = 119u8;
__init.compatible[8] = 105u8;
__init.compatible[9] = 45u8;
__init.compatible[10] = 110u8;
__init.compatible[11] = 111u8;
__init.compatible[12] = 45u8;
__init.compatible[13] = 115u8;
__init.compatible[14] = 104u8;
__init.compatible[15] = 97u8;
__init.compatible[16] = 114u8;
__init.compatible[17] = 101u8;
__init.compatible[18] = 45u8;
__init.compatible[19] = 97u8;
__init.compatible[20] = 110u8;
__init.compatible[21] = 116u8;
__init.compatible[22] = 45u8;
__init.compatible[23] = 112u8;
__init.compatible[24] = 111u8;
__init.compatible[25] = 119u8;
__init.compatible[26] = 101u8;
__init.compatible[27] = 114u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_kiwi))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_converged: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 98u8;
__init.compatible[6] = 116u8;
__init.compatible[7] = 45u8;
__init.compatible[8] = 113u8;
__init.compatible[9] = 99u8;
__init.compatible[10] = 97u8;
__init.compatible[11] = 45u8;
__init.compatible[12] = 99u8;
__init.compatible[13] = 111u8;
__init.compatible[14] = 110u8;
__init.compatible[15] = 118u8;
__init.compatible[16] = 101u8;
__init.compatible[17] = 114u8;
__init.compatible[18] = 103u8;
__init.compatible[19] = 101u8;
__init.compatible[20] = 100u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_kiwi))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_wcn6750: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 119u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 110u8;
__init.compatible[8] = 54u8;
__init.compatible[9] = 55u8;
__init.compatible[10] = 53u8;
__init.compatible[11] = 48u8;
__init.compatible[12] = 45u8;
__init.compatible[13] = 98u8;
__init.compatible[14] = 116u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_qca6xx0))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_wcn6450: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 119u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 110u8;
__init.compatible[8] = 54u8;
__init.compatible[9] = 52u8;
__init.compatible[10] = 53u8;
__init.compatible[11] = 48u8;
__init.compatible[12] = 45u8;
__init.compatible[13] = 98u8;
__init.compatible[14] = 116u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_wcn6450))) as *mut vreg_data);
__init.bt_num_vregs = (((8 as u64)) as i32);
__init } };
    pub static mut vreg_info_peach: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 112u8;
__init.compatible[6] = 101u8;
__init.compatible[7] = 97u8;
__init.compatible[8] = 99u8;
__init.compatible[9] = 104u8;
__init.compatible[10] = 45u8;
__init.compatible[11] = 98u8;
__init.compatible[12] = 116u8;
__init.platform_vregs = (((&raw mut (platform_vregs_info_peach))) as *mut vreg_data);
__init.platform_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut vreg_info_wcn786x: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 119u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 110u8;
__init.compatible[8] = 55u8;
__init.compatible[9] = 56u8;
__init.compatible[10] = 54u8;
__init.compatible[11] = 120u8;
__init.platform_vregs = (((&raw mut (platform_vregs_info_peach))) as *mut vreg_data);
__init.platform_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static mut bt_vreg_info_wcn7750: pwr_data = unsafe { { let mut __init: pwr_data = core::mem::zeroed();
__init.compatible[0] = 113u8;
__init.compatible[1] = 99u8;
__init.compatible[2] = 111u8;
__init.compatible[3] = 109u8;
__init.compatible[4] = 44u8;
__init.compatible[5] = 119u8;
__init.compatible[6] = 99u8;
__init.compatible[7] = 110u8;
__init.compatible[8] = 55u8;
__init.compatible[9] = 55u8;
__init.compatible[10] = 53u8;
__init.compatible[11] = 48u8;
__init.compatible[12] = 45u8;
__init.compatible[13] = 98u8;
__init.compatible[14] = 116u8;
__init.bt_vregs = (((&raw mut (bt_vregs_info_qca6xx0))) as *mut vreg_data);
__init.bt_num_vregs = (((9 as u64)) as i32);
__init } };
    pub static bt_power_match_table: [of_device_id; 15] = unsafe { { let mut __init: [of_device_id; 15] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 113u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 97u8;
__init[0].compatible[8] = 54u8;
__init[0].compatible[9] = 49u8;
__init[0].compatible[10] = 55u8;
__init[0].compatible[11] = 52u8;
__init[0].data = (((((&raw mut (vreg_info_qca6174))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 119u8;
__init[1].compatible[6] = 99u8;
__init[1].compatible[7] = 110u8;
__init[1].compatible[8] = 51u8;
__init[1].compatible[9] = 57u8;
__init[1].compatible[10] = 57u8;
__init[1].compatible[11] = 48u8;
__init[1].data = (((((&raw mut (vreg_info_wcn399x))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 113u8;
__init[2].compatible[6] = 99u8;
__init[2].compatible[7] = 97u8;
__init[2].compatible[8] = 54u8;
__init[2].compatible[9] = 51u8;
__init[2].compatible[10] = 57u8;
__init[2].compatible[11] = 48u8;
__init[2].data = (((((&raw mut (vreg_info_qca6390))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 113u8;
__init[3].compatible[6] = 99u8;
__init[3].compatible[7] = 97u8;
__init[3].compatible[8] = 54u8;
__init[3].compatible[9] = 52u8;
__init[3].compatible[10] = 57u8;
__init[3].compatible[11] = 48u8;
__init[3].data = (((((&raw mut (vreg_info_qca6490))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 107u8;
__init[4].compatible[6] = 105u8;
__init[4].compatible[7] = 119u8;
__init[4].compatible[8] = 105u8;
__init[4].data = (((((&raw mut (vreg_info_kiwi))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 107u8;
__init[5].compatible[6] = 105u8;
__init[5].compatible[7] = 119u8;
__init[5].compatible[8] = 105u8;
__init[5].compatible[9] = 45u8;
__init[5].compatible[10] = 110u8;
__init[5].compatible[11] = 111u8;
__init[5].compatible[12] = 45u8;
__init[5].compatible[13] = 115u8;
__init[5].compatible[14] = 104u8;
__init[5].compatible[15] = 97u8;
__init[5].compatible[16] = 114u8;
__init[5].compatible[17] = 101u8;
__init[5].compatible[18] = 45u8;
__init[5].compatible[19] = 97u8;
__init[5].compatible[20] = 110u8;
__init[5].compatible[21] = 116u8;
__init[5].compatible[22] = 45u8;
__init[5].compatible[23] = 112u8;
__init[5].compatible[24] = 111u8;
__init[5].compatible[25] = 119u8;
__init[5].compatible[26] = 101u8;
__init[5].compatible[27] = 114u8;
__init[5].data = (((((&raw mut (vreg_info_kiwi_no_share_ant_power))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[6].compatible[0] = 113u8;
__init[6].compatible[1] = 99u8;
__init[6].compatible[2] = 111u8;
__init[6].compatible[3] = 109u8;
__init[6].compatible[4] = 44u8;
__init[6].compatible[5] = 119u8;
__init[6].compatible[6] = 99u8;
__init[6].compatible[7] = 110u8;
__init[6].compatible[8] = 54u8;
__init[6].compatible[9] = 55u8;
__init[6].compatible[10] = 53u8;
__init[6].compatible[11] = 48u8;
__init[6].compatible[12] = 45u8;
__init[6].compatible[13] = 98u8;
__init[6].compatible[14] = 116u8;
__init[6].data = (((((&raw mut (vreg_info_wcn6750))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[7].compatible[0] = 113u8;
__init[7].compatible[1] = 99u8;
__init[7].compatible[2] = 111u8;
__init[7].compatible[3] = 109u8;
__init[7].compatible[4] = 44u8;
__init[7].compatible[5] = 119u8;
__init[7].compatible[6] = 99u8;
__init[7].compatible[7] = 110u8;
__init[7].compatible[8] = 54u8;
__init[7].compatible[9] = 52u8;
__init[7].compatible[10] = 53u8;
__init[7].compatible[11] = 48u8;
__init[7].compatible[12] = 45u8;
__init[7].compatible[13] = 98u8;
__init[7].compatible[14] = 116u8;
__init[7].data = (((((&raw mut (vreg_info_wcn6450))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[8].compatible[0] = 113u8;
__init[8].compatible[1] = 99u8;
__init[8].compatible[2] = 111u8;
__init[8].compatible[3] = 109u8;
__init[8].compatible[4] = 44u8;
__init[8].compatible[5] = 98u8;
__init[8].compatible[6] = 116u8;
__init[8].compatible[7] = 45u8;
__init[8].compatible[8] = 113u8;
__init[8].compatible[9] = 99u8;
__init[8].compatible[10] = 97u8;
__init[8].compatible[11] = 45u8;
__init[8].compatible[12] = 99u8;
__init[8].compatible[13] = 111u8;
__init[8].compatible[14] = 110u8;
__init[8].compatible[15] = 118u8;
__init[8].compatible[16] = 101u8;
__init[8].compatible[17] = 114u8;
__init[8].compatible[18] = 103u8;
__init[8].compatible[19] = 101u8;
__init[8].compatible[20] = 100u8;
__init[8].data = (((((&raw mut (vreg_info_converged))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[9].compatible[0] = 113u8;
__init[9].compatible[1] = 99u8;
__init[9].compatible[2] = 111u8;
__init[9].compatible[3] = 109u8;
__init[9].compatible[4] = 44u8;
__init[9].compatible[5] = 112u8;
__init[9].compatible[6] = 101u8;
__init[9].compatible[7] = 97u8;
__init[9].compatible[8] = 99u8;
__init[9].compatible[9] = 104u8;
__init[9].compatible[10] = 45u8;
__init[9].compatible[11] = 98u8;
__init[9].compatible[12] = 116u8;
__init[9].data = (((((&raw mut (vreg_info_peach))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[10].compatible[0] = 113u8;
__init[10].compatible[1] = 99u8;
__init[10].compatible[2] = 111u8;
__init[10].compatible[3] = 109u8;
__init[10].compatible[4] = 44u8;
__init[10].compatible[5] = 119u8;
__init[10].compatible[6] = 99u8;
__init[10].compatible[7] = 110u8;
__init[10].compatible[8] = 55u8;
__init[10].compatible[9] = 56u8;
__init[10].compatible[10] = 54u8;
__init[10].compatible[11] = 120u8;
__init[10].data = (((((&raw mut (vreg_info_wcn786x))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[11].compatible[0] = 113u8;
__init[11].compatible[1] = 99u8;
__init[11].compatible[2] = 111u8;
__init[11].compatible[3] = 109u8;
__init[11].compatible[4] = 44u8;
__init[11].compatible[5] = 119u8;
__init[11].compatible[6] = 99u8;
__init[11].compatible[7] = 110u8;
__init[11].compatible[8] = 55u8;
__init[11].compatible[9] = 55u8;
__init[11].compatible[10] = 53u8;
__init[11].compatible[11] = 48u8;
__init[11].compatible[12] = 45u8;
__init[11].compatible[13] = 98u8;
__init[11].compatible[14] = 116u8;
__init[11].data = (((((&raw mut (bt_vreg_info_wcn7750))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[12].compatible[0] = 113u8;
__init[12].compatible[1] = 99u8;
__init[12].compatible[2] = 111u8;
__init[12].compatible[3] = 109u8;
__init[12].compatible[4] = 44u8;
__init[12].compatible[5] = 119u8;
__init[12].compatible[6] = 99u8;
__init[12].compatible[7] = 110u8;
__init[12].compatible[8] = 55u8;
__init[12].compatible[9] = 55u8;
__init[12].compatible[10] = 54u8;
__init[12].compatible[11] = 48u8;
__init[12].compatible[12] = 45u8;
__init[12].compatible[13] = 98u8;
__init[12].compatible[14] = 116u8;
__init[12].data = (((((&raw mut (vreg_info_cologne))) as *mut pwr_data)) as *const core::ffi::c_void);
__init[13].compatible[0] = 113u8;
__init[13].compatible[1] = 99u8;
__init[13].compatible[2] = 111u8;
__init[13].compatible[3] = 109u8;
__init[13].compatible[4] = 44u8;
__init[13].compatible[5] = 119u8;
__init[13].compatible[6] = 99u8;
__init[13].compatible[7] = 110u8;
__init[13].compatible[8] = 45u8;
__init[13].compatible[9] = 109u8;
__init[13].compatible[10] = 50u8;
__init[13].data = (((((&raw mut (vreg_info_wcn_m2))) as *mut pwr_data)) as *const core::ffi::c_void);
__init } };
    pub static mut pwr_data: *mut platform_pwr_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_pwr_data);
    pub static mut previous: bool = false;
    pub static mut bt_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut bt_major: i32 = 0 as i32;
    pub static mut soc_id: i32 = 0 as i32;
    pub static mut probe_finished: bool = false;
    pub static mut fmdStruct: fmdOperationStruct = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut default_crash_reason: *mut u8 = ((b"Crash reason not found\0".as_ptr()) as *mut u8);
    pub static mut power_src: __anon_rec_0914d32bcbf8 = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut CrashInfo: Crash_struct = unsafe { core::mem::zeroed() };
    pub static btpower_rfkill_ops: rfkill_ops = unsafe { { let mut __init: rfkill_ops = core::mem::zeroed();
__init.set_block = Some(btpower_toggle_radio);
__init } };
    pub static mut dev_attr_extldo: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"extldo\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(extldo_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut uwbSecReasonMap: [UwbSecondaryReasonMap; 116] = unsafe { { let mut __init: [UwbSecondaryReasonMap; 116] = core::mem::zeroed();
__init[0].reason = (0 as u32);
__init[0].reasonstr[0] = 68u8;
__init[0].reasonstr[1] = 101u8;
__init[0].reasonstr[2] = 102u8;
__init[0].reasonstr[3] = 97u8;
__init[0].reasonstr[4] = 117u8;
__init[0].reasonstr[5] = 108u8;
__init[0].reasonstr[6] = 116u8;
__init[1].reason = (((64 as i32)) as u32);
__init[1].reasonstr[0] = 84u8;
__init[1].reasonstr[1] = 120u8;
__init[1].reasonstr[2] = 47u8;
__init[1].reasonstr[3] = 82u8;
__init[1].reasonstr[4] = 120u8;
__init[1].reasonstr[5] = 32u8;
__init[1].reasonstr[6] = 73u8;
__init[1].reasonstr[7] = 110u8;
__init[1].reasonstr[8] = 97u8;
__init[1].reasonstr[9] = 118u8;
__init[1].reasonstr[10] = 108u8;
__init[1].reasonstr[11] = 105u8;
__init[1].reasonstr[12] = 100u8;
__init[1].reasonstr[13] = 32u8;
__init[1].reasonstr[14] = 80u8;
__init[1].reasonstr[15] = 97u8;
__init[1].reasonstr[16] = 99u8;
__init[1].reasonstr[17] = 107u8;
__init[1].reasonstr[18] = 101u8;
__init[1].reasonstr[19] = 116u8;
__init[2].reason = (((65 as i32)) as u32);
__init[2].reasonstr[0] = 84u8;
__init[2].reasonstr[1] = 120u8;
__init[2].reasonstr[2] = 47u8;
__init[2].reasonstr[3] = 82u8;
__init[2].reasonstr[4] = 120u8;
__init[2].reasonstr[5] = 32u8;
__init[2].reasonstr[6] = 73u8;
__init[2].reasonstr[7] = 110u8;
__init[2].reasonstr[8] = 118u8;
__init[2].reasonstr[9] = 97u8;
__init[2].reasonstr[10] = 108u8;
__init[2].reasonstr[11] = 105u8;
__init[2].reasonstr[12] = 100u8;
__init[2].reasonstr[13] = 32u8;
__init[2].reasonstr[14] = 80u8;
__init[2].reasonstr[15] = 107u8;
__init[2].reasonstr[16] = 116u8;
__init[2].reasonstr[17] = 32u8;
__init[2].reasonstr[18] = 76u8;
__init[2].reasonstr[19] = 101u8;
__init[2].reasonstr[20] = 110u8;
__init[3].reason = (((66 as i32)) as u32);
__init[3].reasonstr[0] = 84u8;
__init[3].reasonstr[1] = 120u8;
__init[3].reasonstr[2] = 47u8;
__init[3].reasonstr[3] = 82u8;
__init[3].reasonstr[4] = 120u8;
__init[3].reasonstr[5] = 32u8;
__init[3].reasonstr[6] = 79u8;
__init[3].reasonstr[7] = 118u8;
__init[3].reasonstr[8] = 101u8;
__init[3].reasonstr[9] = 114u8;
__init[3].reasonstr[10] = 102u8;
__init[3].reasonstr[11] = 108u8;
__init[3].reasonstr[12] = 111u8;
__init[3].reasonstr[13] = 119u8;
__init[3].reasonstr[14] = 32u8;
__init[3].reasonstr[15] = 66u8;
__init[3].reasonstr[16] = 117u8;
__init[3].reasonstr[17] = 102u8;
__init[3].reasonstr[18] = 102u8;
__init[3].reasonstr[19] = 101u8;
__init[3].reasonstr[20] = 114u8;
__init[4].reason = (((129 as i32)) as u32);
__init[4].reasonstr[0] = 85u8;
__init[4].reasonstr[1] = 110u8;
__init[4].reasonstr[2] = 107u8;
__init[4].reasonstr[3] = 110u8;
__init[4].reasonstr[4] = 111u8;
__init[4].reasonstr[5] = 119u8;
__init[4].reasonstr[6] = 110u8;
__init[5].reason = (((192 as i32)) as u32);
__init[5].reasonstr[0] = 84u8;
__init[5].reasonstr[1] = 120u8;
__init[5].reasonstr[2] = 47u8;
__init[5].reasonstr[3] = 82u8;
__init[5].reasonstr[4] = 120u8;
__init[5].reasonstr[5] = 32u8;
__init[5].reasonstr[6] = 105u8;
__init[5].reasonstr[7] = 110u8;
__init[5].reasonstr[8] = 118u8;
__init[5].reasonstr[9] = 97u8;
__init[5].reasonstr[10] = 108u8;
__init[5].reasonstr[11] = 105u8;
__init[5].reasonstr[12] = 100u8;
__init[5].reasonstr[13] = 32u8;
__init[5].reasonstr[14] = 112u8;
__init[5].reasonstr[15] = 97u8;
__init[5].reasonstr[16] = 99u8;
__init[5].reasonstr[17] = 107u8;
__init[5].reasonstr[18] = 101u8;
__init[5].reasonstr[19] = 116u8;
__init[5].reasonstr[20] = 32u8;
__init[5].reasonstr[21] = 102u8;
__init[5].reasonstr[22] = 97u8;
__init[5].reasonstr[23] = 116u8;
__init[5].reasonstr[24] = 97u8;
__init[5].reasonstr[25] = 108u8;
__init[5].reasonstr[26] = 32u8;
__init[5].reasonstr[27] = 101u8;
__init[5].reasonstr[28] = 114u8;
__init[5].reasonstr[29] = 114u8;
__init[5].reasonstr[30] = 111u8;
__init[5].reasonstr[31] = 114u8;
__init[6].reason = (((193 as i32)) as u32);
__init[6].reasonstr[0] = 84u8;
__init[6].reasonstr[1] = 120u8;
__init[6].reasonstr[2] = 47u8;
__init[6].reasonstr[3] = 82u8;
__init[6].reasonstr[4] = 120u8;
__init[6].reasonstr[5] = 32u8;
__init[6].reasonstr[6] = 105u8;
__init[6].reasonstr[7] = 110u8;
__init[6].reasonstr[8] = 118u8;
__init[6].reasonstr[9] = 97u8;
__init[6].reasonstr[10] = 108u8;
__init[6].reasonstr[11] = 105u8;
__init[6].reasonstr[12] = 100u8;
__init[6].reasonstr[13] = 32u8;
__init[6].reasonstr[14] = 108u8;
__init[6].reasonstr[15] = 101u8;
__init[6].reasonstr[16] = 110u8;
__init[6].reasonstr[17] = 103u8;
__init[6].reasonstr[18] = 116u8;
__init[6].reasonstr[19] = 104u8;
__init[6].reasonstr[20] = 32u8;
__init[6].reasonstr[21] = 102u8;
__init[6].reasonstr[22] = 97u8;
__init[6].reasonstr[23] = 116u8;
__init[6].reasonstr[24] = 97u8;
__init[6].reasonstr[25] = 108u8;
__init[6].reasonstr[26] = 32u8;
__init[6].reasonstr[27] = 101u8;
__init[6].reasonstr[28] = 114u8;
__init[6].reasonstr[29] = 114u8;
__init[6].reasonstr[30] = 111u8;
__init[6].reasonstr[31] = 114u8;
__init[7].reason = (((66 as i32)) as u32);
__init[7].reasonstr[0] = 84u8;
__init[7].reasonstr[1] = 120u8;
__init[7].reasonstr[2] = 47u8;
__init[7].reasonstr[3] = 82u8;
__init[7].reasonstr[4] = 120u8;
__init[7].reasonstr[5] = 32u8;
__init[7].reasonstr[6] = 79u8;
__init[7].reasonstr[7] = 118u8;
__init[7].reasonstr[8] = 101u8;
__init[7].reasonstr[9] = 114u8;
__init[7].reasonstr[10] = 102u8;
__init[7].reasonstr[11] = 108u8;
__init[7].reasonstr[12] = 111u8;
__init[7].reasonstr[13] = 119u8;
__init[7].reasonstr[14] = 32u8;
__init[7].reasonstr[15] = 66u8;
__init[7].reasonstr[16] = 117u8;
__init[7].reasonstr[17] = 102u8;
__init[7].reasonstr[18] = 102u8;
__init[7].reasonstr[19] = 101u8;
__init[7].reasonstr[20] = 114u8;
__init[8].reason = (((130 as i32)) as u32);
__init[8].reasonstr[0] = 83u8;
__init[8].reasonstr[1] = 87u8;
__init[8].reasonstr[2] = 32u8;
__init[8].reasonstr[3] = 82u8;
__init[8].reasonstr[4] = 101u8;
__init[8].reasonstr[5] = 113u8;
__init[8].reasonstr[6] = 117u8;
__init[8].reasonstr[7] = 101u8;
__init[8].reasonstr[8] = 115u8;
__init[8].reasonstr[9] = 116u8;
__init[8].reasonstr[10] = 101u8;
__init[8].reasonstr[11] = 100u8;
__init[9].reason = (((131 as i32)) as u32);
__init[9].reasonstr[0] = 83u8;
__init[9].reasonstr[1] = 116u8;
__init[9].reasonstr[2] = 97u8;
__init[9].reasonstr[3] = 99u8;
__init[9].reasonstr[4] = 107u8;
__init[9].reasonstr[5] = 32u8;
__init[9].reasonstr[6] = 79u8;
__init[9].reasonstr[7] = 118u8;
__init[9].reasonstr[8] = 101u8;
__init[9].reasonstr[9] = 114u8;
__init[9].reasonstr[10] = 102u8;
__init[9].reasonstr[11] = 108u8;
__init[9].reasonstr[12] = 111u8;
__init[9].reasonstr[13] = 119u8;
__init[10].reason = (((132 as i32)) as u32);
__init[10].reasonstr[0] = 69u8;
__init[10].reasonstr[1] = 120u8;
__init[10].reasonstr[2] = 99u8;
__init[10].reasonstr[3] = 101u8;
__init[10].reasonstr[4] = 112u8;
__init[10].reasonstr[5] = 116u8;
__init[10].reasonstr[6] = 105u8;
__init[10].reasonstr[7] = 111u8;
__init[10].reasonstr[8] = 110u8;
__init[11].reason = (((133 as i32)) as u32);
__init[11].reasonstr[0] = 65u8;
__init[11].reasonstr[1] = 115u8;
__init[11].reasonstr[2] = 115u8;
__init[11].reasonstr[3] = 101u8;
__init[11].reasonstr[4] = 114u8;
__init[11].reasonstr[5] = 116u8;
__init[12].reason = (((134 as i32)) as u32);
__init[12].reasonstr[0] = 84u8;
__init[12].reasonstr[1] = 114u8;
__init[12].reasonstr[2] = 97u8;
__init[12].reasonstr[3] = 112u8;
__init[13].reason = (((135 as i32)) as u32);
__init[13].reasonstr[0] = 79u8;
__init[13].reasonstr[1] = 83u8;
__init[13].reasonstr[2] = 32u8;
__init[13].reasonstr[3] = 70u8;
__init[13].reasonstr[4] = 97u8;
__init[13].reasonstr[5] = 116u8;
__init[13].reasonstr[6] = 97u8;
__init[13].reasonstr[7] = 108u8;
__init[14].reason = (((136 as i32)) as u32);
__init[14].reasonstr[0] = 72u8;
__init[14].reasonstr[1] = 67u8;
__init[14].reasonstr[2] = 73u8;
__init[14].reasonstr[3] = 32u8;
__init[14].reasonstr[4] = 82u8;
__init[14].reasonstr[5] = 101u8;
__init[14].reasonstr[6] = 115u8;
__init[14].reasonstr[7] = 101u8;
__init[14].reasonstr[8] = 116u8;
__init[15].reason = (((137 as i32)) as u32);
__init[15].reasonstr[0] = 80u8;
__init[15].reasonstr[1] = 97u8;
__init[15].reasonstr[2] = 116u8;
__init[15].reasonstr[3] = 99u8;
__init[15].reasonstr[4] = 104u8;
__init[15].reasonstr[5] = 32u8;
__init[15].reasonstr[6] = 82u8;
__init[15].reasonstr[7] = 101u8;
__init[15].reasonstr[8] = 115u8;
__init[15].reasonstr[9] = 101u8;
__init[15].reasonstr[10] = 116u8;
__init[16].reason = (((138 as i32)) as u32);
__init[16].reasonstr[0] = 83u8;
__init[16].reasonstr[1] = 111u8;
__init[16].reasonstr[2] = 67u8;
__init[16].reasonstr[3] = 32u8;
__init[16].reasonstr[4] = 65u8;
__init[16].reasonstr[5] = 98u8;
__init[16].reasonstr[6] = 111u8;
__init[16].reasonstr[7] = 114u8;
__init[16].reasonstr[8] = 116u8;
__init[17].reason = (((139 as i32)) as u32);
__init[17].reasonstr[0] = 82u8;
__init[17].reasonstr[1] = 65u8;
__init[17].reasonstr[2] = 77u8;
__init[17].reasonstr[3] = 32u8;
__init[17].reasonstr[4] = 77u8;
__init[17].reasonstr[5] = 65u8;
__init[17].reasonstr[6] = 83u8;
__init[17].reasonstr[7] = 75u8;
__init[18].reason = (((140 as i32)) as u32);
__init[18].reasonstr[0] = 80u8;
__init[18].reasonstr[1] = 82u8;
__init[18].reasonstr[2] = 69u8;
__init[18].reasonstr[3] = 66u8;
__init[18].reasonstr[4] = 65u8;
__init[18].reasonstr[5] = 82u8;
__init[18].reasonstr[6] = 75u8;
__init[19].reason = (((141 as i32)) as u32);
__init[19].reasonstr[0] = 66u8;
__init[19].reasonstr[1] = 117u8;
__init[19].reasonstr[2] = 115u8;
__init[19].reasonstr[3] = 32u8;
__init[19].reasonstr[4] = 101u8;
__init[19].reasonstr[5] = 114u8;
__init[19].reasonstr[6] = 114u8;
__init[19].reasonstr[7] = 111u8;
__init[19].reasonstr[8] = 114u8;
__init[20].reason = (((142 as i32)) as u32);
__init[20].reasonstr[0] = 73u8;
__init[20].reasonstr[1] = 79u8;
__init[20].reasonstr[2] = 32u8;
__init[20].reasonstr[3] = 102u8;
__init[20].reasonstr[4] = 97u8;
__init[20].reasonstr[5] = 116u8;
__init[20].reasonstr[6] = 97u8;
__init[20].reasonstr[7] = 108u8;
__init[20].reasonstr[8] = 32u8;
__init[20].reasonstr[9] = 101u8;
__init[20].reasonstr[10] = 114u8;
__init[20].reasonstr[11] = 111u8;
__init[20].reasonstr[12] = 114u8;
__init[21].reason = (((143 as i32)) as u32);
__init[21].reasonstr[0] = 83u8;
__init[21].reasonstr[1] = 83u8;
__init[21].reasonstr[2] = 82u8;
__init[21].reasonstr[3] = 32u8;
__init[21].reasonstr[4] = 67u8;
__init[21].reasonstr[5] = 77u8;
__init[21].reasonstr[6] = 68u8;
__init[22].reason = (((144 as i32)) as u32);
__init[22].reasonstr[0] = 80u8;
__init[22].reasonstr[1] = 111u8;
__init[22].reasonstr[2] = 119u8;
__init[22].reasonstr[3] = 101u8;
__init[22].reasonstr[4] = 114u8;
__init[22].reasonstr[5] = 32u8;
__init[22].reasonstr[6] = 79u8;
__init[22].reasonstr[7] = 78u8;
__init[23].reason = (((145 as i32)) as u32);
__init[23].reasonstr[0] = 87u8;
__init[23].reasonstr[1] = 97u8;
__init[23].reasonstr[2] = 116u8;
__init[23].reasonstr[3] = 99u8;
__init[23].reasonstr[4] = 104u8;
__init[23].reasonstr[5] = 100u8;
__init[23].reasonstr[6] = 111u8;
__init[23].reasonstr[7] = 103u8;
__init[24].reason = (((146 as i32)) as u32);
__init[24].reasonstr[0] = 82u8;
__init[24].reasonstr[1] = 65u8;
__init[24].reasonstr[2] = 77u8;
__init[24].reasonstr[3] = 77u8;
__init[24].reasonstr[4] = 65u8;
__init[24].reasonstr[5] = 83u8;
__init[24].reasonstr[6] = 75u8;
__init[24].reasonstr[7] = 32u8;
__init[24].reasonstr[8] = 82u8;
__init[24].reasonstr[9] = 71u8;
__init[24].reasonstr[10] = 78u8;
__init[24].reasonstr[11] = 49u8;
__init[25].reason = (((147 as i32)) as u32);
__init[25].reasonstr[0] = 82u8;
__init[25].reasonstr[1] = 65u8;
__init[25].reasonstr[2] = 77u8;
__init[25].reasonstr[3] = 77u8;
__init[25].reasonstr[4] = 65u8;
__init[25].reasonstr[5] = 83u8;
__init[25].reasonstr[6] = 75u8;
__init[25].reasonstr[7] = 32u8;
__init[25].reasonstr[8] = 82u8;
__init[25].reasonstr[9] = 71u8;
__init[25].reasonstr[10] = 78u8;
__init[25].reasonstr[11] = 48u8;
__init[26].reason = (((148 as i32)) as u32);
__init[26].reasonstr[0] = 81u8;
__init[26].reasonstr[1] = 54u8;
__init[26].reasonstr[2] = 32u8;
__init[26].reasonstr[3] = 87u8;
__init[26].reasonstr[4] = 97u8;
__init[26].reasonstr[5] = 116u8;
__init[26].reasonstr[6] = 99u8;
__init[26].reasonstr[7] = 104u8;
__init[26].reasonstr[8] = 100u8;
__init[26].reasonstr[9] = 111u8;
__init[26].reasonstr[10] = 103u8;
__init[27].reason = (((149 as i32)) as u32);
__init[27].reasonstr[0] = 90u8;
__init[27].reasonstr[1] = 69u8;
__init[27].reasonstr[2] = 65u8;
__init[27].reasonstr[3] = 76u8;
__init[27].reasonstr[4] = 73u8;
__init[27].reasonstr[5] = 83u8;
__init[27].reasonstr[6] = 32u8;
__init[27].reasonstr[7] = 82u8;
__init[27].reasonstr[8] = 65u8;
__init[27].reasonstr[9] = 77u8;
__init[27].reasonstr[10] = 32u8;
__init[27].reasonstr[11] = 77u8;
__init[27].reasonstr[12] = 65u8;
__init[27].reasonstr[13] = 83u8;
__init[27].reasonstr[14] = 75u8;
__init[27].reasonstr[15] = 32u8;
__init[27].reasonstr[16] = 82u8;
__init[27].reasonstr[17] = 71u8;
__init[27].reasonstr[18] = 78u8;
__init[27].reasonstr[19] = 48u8;
__init[28].reason = (((150 as i32)) as u32);
__init[28].reasonstr[0] = 90u8;
__init[28].reasonstr[1] = 69u8;
__init[28].reasonstr[2] = 65u8;
__init[28].reasonstr[3] = 76u8;
__init[28].reasonstr[4] = 73u8;
__init[28].reasonstr[5] = 83u8;
__init[28].reasonstr[6] = 32u8;
__init[28].reasonstr[7] = 82u8;
__init[28].reasonstr[8] = 65u8;
__init[28].reasonstr[9] = 77u8;
__init[28].reasonstr[10] = 32u8;
__init[28].reasonstr[11] = 77u8;
__init[28].reasonstr[12] = 65u8;
__init[28].reasonstr[13] = 83u8;
__init[28].reasonstr[14] = 75u8;
__init[28].reasonstr[15] = 32u8;
__init[28].reasonstr[16] = 82u8;
__init[28].reasonstr[17] = 71u8;
__init[28].reasonstr[18] = 78u8;
__init[28].reasonstr[19] = 49u8;
__init[29].reason = (((151 as i32)) as u32);
__init[29].reasonstr[0] = 65u8;
__init[29].reasonstr[1] = 80u8;
__init[29].reasonstr[2] = 83u8;
__init[29].reasonstr[3] = 83u8;
__init[29].reasonstr[4] = 32u8;
__init[29].reasonstr[5] = 114u8;
__init[29].reasonstr[6] = 101u8;
__init[29].reasonstr[7] = 115u8;
__init[29].reasonstr[8] = 101u8;
__init[29].reasonstr[9] = 116u8;
__init[30].reason = (((152 as i32)) as u32);
__init[30].reasonstr[0] = 84u8;
__init[30].reasonstr[1] = 105u8;
__init[30].reasonstr[2] = 109u8;
__init[30].reasonstr[3] = 101u8;
__init[30].reasonstr[4] = 32u8;
__init[30].reasonstr[5] = 114u8;
__init[30].reasonstr[6] = 101u8;
__init[30].reasonstr[7] = 115u8;
__init[30].reasonstr[8] = 101u8;
__init[30].reasonstr[9] = 116u8;
__init[31].reason = (((153 as i32)) as u32);
__init[31].reasonstr[0] = 65u8;
__init[31].reasonstr[1] = 117u8;
__init[31].reasonstr[2] = 100u8;
__init[31].reasonstr[3] = 105u8;
__init[31].reasonstr[4] = 111u8;
__init[31].reasonstr[5] = 115u8;
__init[31].reasonstr[6] = 115u8;
__init[31].reasonstr[7] = 32u8;
__init[31].reasonstr[8] = 114u8;
__init[31].reasonstr[9] = 101u8;
__init[31].reasonstr[10] = 115u8;
__init[31].reasonstr[11] = 101u8;
__init[31].reasonstr[12] = 116u8;
__init[32].reason = (((154 as i32)) as u32);
__init[32].reasonstr[0] = 72u8;
__init[32].reasonstr[1] = 111u8;
__init[32].reasonstr[2] = 115u8;
__init[32].reasonstr[3] = 116u8;
__init[32].reasonstr[4] = 32u8;
__init[32].reasonstr[5] = 119u8;
__init[32].reasonstr[6] = 97u8;
__init[32].reasonstr[7] = 114u8;
__init[32].reasonstr[8] = 109u8;
__init[32].reasonstr[9] = 32u8;
__init[32].reasonstr[10] = 114u8;
__init[32].reasonstr[11] = 101u8;
__init[32].reasonstr[12] = 115u8;
__init[32].reasonstr[13] = 101u8;
__init[32].reasonstr[14] = 116u8;
__init[33].reason = (((155 as i32)) as u32);
__init[33].reasonstr[0] = 72u8;
__init[33].reasonstr[1] = 111u8;
__init[33].reasonstr[2] = 115u8;
__init[33].reasonstr[3] = 116u8;
__init[33].reasonstr[4] = 32u8;
__init[33].reasonstr[5] = 78u8;
__init[33].reasonstr[6] = 77u8;
__init[33].reasonstr[7] = 73u8;
__init[33].reasonstr[8] = 32u8;
__init[33].reasonstr[9] = 105u8;
__init[33].reasonstr[10] = 110u8;
__init[33].reasonstr[11] = 105u8;
__init[33].reasonstr[12] = 116u8;
__init[34].reason = (((156 as i32)) as u32);
__init[34].reasonstr[0] = 80u8;
__init[34].reasonstr[1] = 97u8;
__init[34].reasonstr[2] = 110u8;
__init[34].reasonstr[3] = 105u8;
__init[34].reasonstr[4] = 99u8;
__init[34].reasonstr[5] = 32u8;
__init[34].reasonstr[6] = 70u8;
__init[34].reasonstr[7] = 97u8;
__init[34].reasonstr[8] = 117u8;
__init[34].reasonstr[9] = 108u8;
__init[34].reasonstr[10] = 116u8;
__init[35].reason = (((157 as i32)) as u32);
__init[35].reasonstr[0] = 69u8;
__init[35].reasonstr[1] = 97u8;
__init[35].reasonstr[2] = 114u8;
__init[35].reasonstr[3] = 108u8;
__init[35].reasonstr[4] = 121u8;
__init[35].reasonstr[5] = 32u8;
__init[35].reasonstr[6] = 84u8;
__init[35].reasonstr[7] = 114u8;
__init[35].reasonstr[8] = 97u8;
__init[35].reasonstr[9] = 112u8;
__init[36].reason = (((158 as i32)) as u32);
__init[36].reasonstr[0] = 73u8;
__init[36].reasonstr[1] = 110u8;
__init[36].reasonstr[2] = 115u8;
__init[36].reasonstr[3] = 116u8;
__init[36].reasonstr[4] = 114u8;
__init[36].reasonstr[5] = 117u8;
__init[36].reasonstr[6] = 99u8;
__init[36].reasonstr[7] = 116u8;
__init[36].reasonstr[8] = 105u8;
__init[36].reasonstr[9] = 111u8;
__init[36].reasonstr[10] = 110u8;
__init[36].reasonstr[11] = 32u8;
__init[36].reasonstr[12] = 65u8;
__init[36].reasonstr[13] = 100u8;
__init[36].reasonstr[14] = 100u8;
__init[36].reasonstr[15] = 114u8;
__init[36].reasonstr[16] = 101u8;
__init[36].reasonstr[17] = 115u8;
__init[36].reasonstr[18] = 115u8;
__init[36].reasonstr[19] = 32u8;
__init[36].reasonstr[20] = 77u8;
__init[36].reasonstr[21] = 105u8;
__init[36].reasonstr[22] = 115u8;
__init[36].reasonstr[23] = 97u8;
__init[36].reasonstr[24] = 108u8;
__init[36].reasonstr[25] = 105u8;
__init[36].reasonstr[26] = 103u8;
__init[36].reasonstr[27] = 110u8;
__init[37].reason = (((159 as i32)) as u32);
__init[37].reasonstr[0] = 73u8;
__init[37].reasonstr[1] = 110u8;
__init[37].reasonstr[2] = 115u8;
__init[37].reasonstr[3] = 116u8;
__init[37].reasonstr[4] = 114u8;
__init[37].reasonstr[5] = 117u8;
__init[37].reasonstr[6] = 99u8;
__init[37].reasonstr[7] = 116u8;
__init[37].reasonstr[8] = 105u8;
__init[37].reasonstr[9] = 111u8;
__init[37].reasonstr[10] = 110u8;
__init[37].reasonstr[11] = 32u8;
__init[37].reasonstr[12] = 65u8;
__init[37].reasonstr[13] = 99u8;
__init[37].reasonstr[14] = 99u8;
__init[37].reasonstr[15] = 101u8;
__init[37].reasonstr[16] = 115u8;
__init[37].reasonstr[17] = 115u8;
__init[37].reasonstr[18] = 32u8;
__init[37].reasonstr[19] = 70u8;
__init[37].reasonstr[20] = 97u8;
__init[37].reasonstr[21] = 117u8;
__init[37].reasonstr[22] = 108u8;
__init[37].reasonstr[23] = 116u8;
__init[38].reason = (((160 as i32)) as u32);
__init[38].reasonstr[0] = 73u8;
__init[38].reasonstr[1] = 108u8;
__init[38].reasonstr[2] = 108u8;
__init[38].reasonstr[3] = 101u8;
__init[38].reasonstr[4] = 103u8;
__init[38].reasonstr[5] = 97u8;
__init[38].reasonstr[6] = 108u8;
__init[38].reasonstr[7] = 32u8;
__init[38].reasonstr[8] = 73u8;
__init[38].reasonstr[9] = 110u8;
__init[38].reasonstr[10] = 115u8;
__init[38].reasonstr[11] = 116u8;
__init[38].reasonstr[12] = 114u8;
__init[38].reasonstr[13] = 117u8;
__init[38].reasonstr[14] = 99u8;
__init[38].reasonstr[15] = 116u8;
__init[38].reasonstr[16] = 105u8;
__init[38].reasonstr[17] = 111u8;
__init[38].reasonstr[18] = 110u8;
__init[39].reason = (((161 as i32)) as u32);
__init[39].reasonstr[0] = 66u8;
__init[39].reasonstr[1] = 114u8;
__init[39].reasonstr[2] = 101u8;
__init[39].reasonstr[3] = 97u8;
__init[39].reasonstr[4] = 107u8;
__init[39].reasonstr[5] = 112u8;
__init[39].reasonstr[6] = 111u8;
__init[39].reasonstr[7] = 105u8;
__init[39].reasonstr[8] = 110u8;
__init[39].reasonstr[9] = 116u8;
__init[39].reasonstr[10] = 32u8;
__init[39].reasonstr[11] = 69u8;
__init[39].reasonstr[12] = 120u8;
__init[39].reasonstr[13] = 99u8;
__init[39].reasonstr[14] = 101u8;
__init[39].reasonstr[15] = 112u8;
__init[39].reasonstr[16] = 116u8;
__init[39].reasonstr[17] = 105u8;
__init[39].reasonstr[18] = 111u8;
__init[39].reasonstr[19] = 110u8;
__init[40].reason = (((162 as i32)) as u32);
__init[40].reasonstr[0] = 76u8;
__init[40].reasonstr[1] = 111u8;
__init[40].reasonstr[2] = 97u8;
__init[40].reasonstr[3] = 100u8;
__init[40].reasonstr[4] = 32u8;
__init[40].reasonstr[5] = 65u8;
__init[40].reasonstr[6] = 100u8;
__init[40].reasonstr[7] = 100u8;
__init[40].reasonstr[8] = 114u8;
__init[40].reasonstr[9] = 101u8;
__init[40].reasonstr[10] = 115u8;
__init[40].reasonstr[11] = 115u8;
__init[40].reasonstr[12] = 32u8;
__init[40].reasonstr[13] = 77u8;
__init[40].reasonstr[14] = 105u8;
__init[40].reasonstr[15] = 115u8;
__init[40].reasonstr[16] = 97u8;
__init[40].reasonstr[17] = 108u8;
__init[40].reasonstr[18] = 105u8;
__init[40].reasonstr[19] = 103u8;
__init[40].reasonstr[20] = 110u8;
__init[41].reason = (((163 as i32)) as u32);
__init[41].reasonstr[0] = 76u8;
__init[41].reasonstr[1] = 111u8;
__init[41].reasonstr[2] = 97u8;
__init[41].reasonstr[3] = 100u8;
__init[41].reasonstr[4] = 32u8;
__init[41].reasonstr[5] = 65u8;
__init[41].reasonstr[6] = 99u8;
__init[41].reasonstr[7] = 99u8;
__init[41].reasonstr[8] = 101u8;
__init[41].reasonstr[9] = 115u8;
__init[41].reasonstr[10] = 115u8;
__init[41].reasonstr[11] = 32u8;
__init[41].reasonstr[12] = 70u8;
__init[41].reasonstr[13] = 97u8;
__init[41].reasonstr[14] = 117u8;
__init[41].reasonstr[15] = 108u8;
__init[41].reasonstr[16] = 116u8;
__init[42].reason = (((164 as i32)) as u32);
__init[42].reasonstr[0] = 83u8;
__init[42].reasonstr[1] = 116u8;
__init[42].reasonstr[2] = 111u8;
__init[42].reasonstr[3] = 114u8;
__init[42].reasonstr[4] = 101u8;
__init[42].reasonstr[5] = 32u8;
__init[42].reasonstr[6] = 65u8;
__init[42].reasonstr[7] = 100u8;
__init[42].reasonstr[8] = 100u8;
__init[42].reasonstr[9] = 114u8;
__init[42].reasonstr[10] = 101u8;
__init[42].reasonstr[11] = 115u8;
__init[42].reasonstr[12] = 115u8;
__init[42].reasonstr[13] = 32u8;
__init[42].reasonstr[14] = 77u8;
__init[42].reasonstr[15] = 105u8;
__init[42].reasonstr[16] = 115u8;
__init[42].reasonstr[17] = 97u8;
__init[42].reasonstr[18] = 108u8;
__init[42].reasonstr[19] = 105u8;
__init[42].reasonstr[20] = 103u8;
__init[42].reasonstr[21] = 110u8;
__init[43].reason = (((165 as i32)) as u32);
__init[43].reasonstr[0] = 83u8;
__init[43].reasonstr[1] = 116u8;
__init[43].reasonstr[2] = 111u8;
__init[43].reasonstr[3] = 114u8;
__init[43].reasonstr[4] = 101u8;
__init[43].reasonstr[5] = 32u8;
__init[43].reasonstr[6] = 65u8;
__init[43].reasonstr[7] = 99u8;
__init[43].reasonstr[8] = 99u8;
__init[43].reasonstr[9] = 101u8;
__init[43].reasonstr[10] = 115u8;
__init[43].reasonstr[11] = 115u8;
__init[43].reasonstr[12] = 32u8;
__init[43].reasonstr[13] = 70u8;
__init[43].reasonstr[14] = 97u8;
__init[43].reasonstr[15] = 117u8;
__init[43].reasonstr[16] = 108u8;
__init[43].reasonstr[17] = 116u8;
__init[44].reason = (((166 as i32)) as u32);
__init[44].reasonstr[0] = 69u8;
__init[44].reasonstr[1] = 99u8;
__init[44].reasonstr[2] = 97u8;
__init[44].reasonstr[3] = 108u8;
__init[44].reasonstr[4] = 108u8;
__init[44].reasonstr[5] = 32u8;
__init[44].reasonstr[6] = 85u8;
__init[44].reasonstr[7] = 109u8;
__init[44].reasonstr[8] = 111u8;
__init[44].reasonstr[9] = 100u8;
__init[44].reasonstr[10] = 101u8;
__init[45].reason = (((167 as i32)) as u32);
__init[45].reasonstr[0] = 69u8;
__init[45].reasonstr[1] = 99u8;
__init[45].reasonstr[2] = 97u8;
__init[45].reasonstr[3] = 108u8;
__init[45].reasonstr[4] = 108u8;
__init[45].reasonstr[5] = 32u8;
__init[45].reasonstr[6] = 77u8;
__init[45].reasonstr[7] = 109u8;
__init[45].reasonstr[8] = 111u8;
__init[45].reasonstr[9] = 100u8;
__init[45].reasonstr[10] = 101u8;
__init[46].reason = (((168 as i32)) as u32);
__init[46].reasonstr[0] = 83u8;
__init[46].reasonstr[1] = 116u8;
__init[46].reasonstr[2] = 97u8;
__init[46].reasonstr[3] = 99u8;
__init[46].reasonstr[4] = 107u8;
__init[46].reasonstr[5] = 32u8;
__init[46].reasonstr[6] = 85u8;
__init[46].reasonstr[7] = 110u8;
__init[46].reasonstr[8] = 100u8;
__init[46].reasonstr[9] = 101u8;
__init[46].reasonstr[10] = 114u8;
__init[46].reasonstr[11] = 102u8;
__init[46].reasonstr[12] = 108u8;
__init[46].reasonstr[13] = 111u8;
__init[46].reasonstr[14] = 119u8;
__init[47].reason = (((169 as i32)) as u32);
__init[47].reasonstr[0] = 77u8;
__init[47].reasonstr[1] = 97u8;
__init[47].reasonstr[2] = 99u8;
__init[47].reasonstr[3] = 104u8;
__init[47].reasonstr[4] = 105u8;
__init[47].reasonstr[5] = 110u8;
__init[47].reasonstr[6] = 101u8;
__init[47].reasonstr[7] = 32u8;
__init[47].reasonstr[8] = 69u8;
__init[47].reasonstr[9] = 120u8;
__init[47].reasonstr[10] = 105u8;
__init[47].reasonstr[11] = 116u8;
__init[47].reasonstr[12] = 32u8;
__init[47].reasonstr[13] = 73u8;
__init[47].reasonstr[14] = 110u8;
__init[47].reasonstr[15] = 116u8;
__init[48].reason = (((170 as i32)) as u32);
__init[48].reasonstr[0] = 80u8;
__init[48].reasonstr[1] = 101u8;
__init[48].reasonstr[2] = 114u8;
__init[48].reasonstr[3] = 102u8;
__init[48].reasonstr[4] = 32u8;
__init[48].reasonstr[5] = 77u8;
__init[48].reasonstr[6] = 111u8;
__init[48].reasonstr[7] = 110u8;
__init[48].reasonstr[8] = 105u8;
__init[48].reasonstr[9] = 116u8;
__init[48].reasonstr[10] = 111u8;
__init[48].reasonstr[11] = 114u8;
__init[48].reasonstr[12] = 32u8;
__init[48].reasonstr[13] = 79u8;
__init[48].reasonstr[14] = 118u8;
__init[48].reasonstr[15] = 101u8;
__init[48].reasonstr[16] = 114u8;
__init[48].reasonstr[17] = 102u8;
__init[48].reasonstr[18] = 108u8;
__init[48].reasonstr[19] = 111u8;
__init[48].reasonstr[20] = 119u8;
__init[49].reason = (((171 as i32)) as u32);
__init[49].reasonstr[0] = 69u8;
__init[49].reasonstr[1] = 120u8;
__init[49].reasonstr[2] = 116u8;
__init[49].reasonstr[3] = 32u8;
__init[49].reasonstr[4] = 83u8;
__init[49].reasonstr[5] = 117u8;
__init[49].reasonstr[6] = 98u8;
__init[49].reasonstr[7] = 115u8;
__init[49].reasonstr[8] = 121u8;
__init[49].reasonstr[9] = 115u8;
__init[49].reasonstr[10] = 116u8;
__init[49].reasonstr[11] = 101u8;
__init[49].reasonstr[12] = 109u8;
__init[49].reasonstr[13] = 32u8;
__init[49].reasonstr[14] = 82u8;
__init[49].reasonstr[15] = 101u8;
__init[49].reasonstr[16] = 115u8;
__init[49].reasonstr[17] = 101u8;
__init[49].reasonstr[18] = 116u8;
__init[50].reason = (((172 as i32)) as u32);
__init[50].reasonstr[0] = 73u8;
__init[50].reasonstr[1] = 80u8;
__init[50].reasonstr[2] = 67u8;
__init[50].reasonstr[3] = 32u8;
__init[50].reasonstr[4] = 83u8;
__init[50].reasonstr[5] = 116u8;
__init[50].reasonstr[6] = 97u8;
__init[50].reasonstr[7] = 108u8;
__init[50].reasonstr[8] = 108u8;
__init[51].reason = (((173 as i32)) as u32);
__init[51].reasonstr[0] = 67u8;
__init[51].reasonstr[1] = 114u8;
__init[51].reasonstr[2] = 97u8;
__init[51].reasonstr[3] = 115u8;
__init[51].reasonstr[4] = 104u8;
__init[51].reasonstr[5] = 32u8;
__init[51].reasonstr[6] = 105u8;
__init[51].reasonstr[7] = 110u8;
__init[51].reasonstr[8] = 32u8;
__init[51].reasonstr[9] = 80u8;
__init[51].reasonstr[10] = 101u8;
__init[51].reasonstr[11] = 114u8;
__init[51].reasonstr[12] = 105u8;
__init[51].reasonstr[13] = 32u8;
__init[51].reasonstr[14] = 67u8;
__init[51].reasonstr[15] = 80u8;
__init[51].reasonstr[16] = 85u8;
__init[52].reason = (((174 as i32)) as u32);
__init[52].reasonstr[0] = 67u8;
__init[52].reasonstr[1] = 114u8;
__init[52].reasonstr[2] = 97u8;
__init[52].reasonstr[3] = 115u8;
__init[52].reasonstr[4] = 104u8;
__init[52].reasonstr[5] = 32u8;
__init[52].reasonstr[6] = 105u8;
__init[52].reasonstr[7] = 110u8;
__init[52].reasonstr[8] = 32u8;
__init[52].reasonstr[9] = 66u8;
__init[52].reasonstr[10] = 84u8;
__init[52].reasonstr[11] = 32u8;
__init[52].reasonstr[12] = 67u8;
__init[52].reasonstr[13] = 80u8;
__init[52].reasonstr[14] = 85u8;
__init[53].reason = (((175 as i32)) as u32);
__init[53].reasonstr[0] = 67u8;
__init[53].reasonstr[1] = 114u8;
__init[53].reasonstr[2] = 97u8;
__init[53].reasonstr[3] = 115u8;
__init[53].reasonstr[4] = 104u8;
__init[53].reasonstr[5] = 32u8;
__init[53].reasonstr[6] = 105u8;
__init[53].reasonstr[7] = 110u8;
__init[53].reasonstr[8] = 32u8;
__init[53].reasonstr[9] = 85u8;
__init[53].reasonstr[10] = 87u8;
__init[53].reasonstr[11] = 66u8;
__init[53].reasonstr[12] = 32u8;
__init[53].reasonstr[13] = 67u8;
__init[53].reasonstr[14] = 80u8;
__init[53].reasonstr[15] = 85u8;
__init[54].reason = (((240 as i32)) as u32);
__init[54].reasonstr[0] = 73u8;
__init[54].reasonstr[1] = 110u8;
__init[54].reasonstr[2] = 118u8;
__init[54].reasonstr[3] = 97u8;
__init[54].reasonstr[4] = 108u8;
__init[54].reasonstr[5] = 105u8;
__init[54].reasonstr[6] = 100u8;
__init[54].reasonstr[7] = 32u8;
__init[54].reasonstr[8] = 83u8;
__init[54].reasonstr[9] = 116u8;
__init[54].reasonstr[10] = 97u8;
__init[54].reasonstr[11] = 99u8;
__init[54].reasonstr[12] = 107u8;
__init[55].reason = (((241 as i32)) as u32);
__init[55].reasonstr[0] = 73u8;
__init[55].reasonstr[1] = 110u8;
__init[55].reasonstr[2] = 118u8;
__init[55].reasonstr[3] = 97u8;
__init[55].reasonstr[4] = 108u8;
__init[55].reasonstr[5] = 105u8;
__init[55].reasonstr[6] = 100u8;
__init[55].reasonstr[7] = 32u8;
__init[55].reasonstr[8] = 77u8;
__init[55].reasonstr[9] = 67u8;
__init[55].reasonstr[10] = 73u8;
__init[55].reasonstr[11] = 32u8;
__init[55].reasonstr[12] = 109u8;
__init[55].reasonstr[13] = 101u8;
__init[55].reasonstr[14] = 115u8;
__init[55].reasonstr[15] = 115u8;
__init[55].reasonstr[16] = 97u8;
__init[55].reasonstr[17] = 103u8;
__init[55].reasonstr[18] = 101u8;
__init[55].reasonstr[19] = 32u8;
__init[55].reasonstr[20] = 114u8;
__init[55].reasonstr[21] = 101u8;
__init[55].reasonstr[22] = 99u8;
__init[55].reasonstr[23] = 101u8;
__init[55].reasonstr[24] = 105u8;
__init[55].reasonstr[25] = 118u8;
__init[55].reasonstr[26] = 101u8;
__init[55].reasonstr[27] = 100u8;
__init[56].reason = (((24 as i32)) as u32);
__init[56].reasonstr[0] = 80u8;
__init[56].reasonstr[1] = 101u8;
__init[56].reasonstr[2] = 114u8;
__init[56].reasonstr[3] = 105u8;
__init[56].reasonstr[4] = 71u8;
__init[56].reasonstr[5] = 101u8;
__init[56].reasonstr[6] = 116u8;
__init[56].reasonstr[7] = 86u8;
__init[56].reasonstr[8] = 101u8;
__init[56].reasonstr[9] = 114u8;
__init[56].reasonstr[10] = 83u8;
__init[56].reasonstr[11] = 101u8;
__init[56].reasonstr[12] = 110u8;
__init[56].reasonstr[13] = 100u8;
__init[56].reasonstr[14] = 83u8;
__init[56].reasonstr[15] = 116u8;
__init[56].reasonstr[16] = 117u8;
__init[56].reasonstr[17] = 99u8;
__init[56].reasonstr[18] = 107u8;
__init[57].reason = (((57 as i32)) as u32);
__init[57].reasonstr[0] = 85u8;
__init[57].reasonstr[1] = 119u8;
__init[57].reasonstr[2] = 98u8;
__init[57].reasonstr[3] = 71u8;
__init[57].reasonstr[4] = 101u8;
__init[57].reasonstr[5] = 116u8;
__init[57].reasonstr[6] = 86u8;
__init[57].reasonstr[7] = 101u8;
__init[57].reasonstr[8] = 114u8;
__init[57].reasonstr[9] = 83u8;
__init[57].reasonstr[10] = 101u8;
__init[57].reasonstr[11] = 110u8;
__init[57].reasonstr[12] = 100u8;
__init[57].reasonstr[13] = 83u8;
__init[57].reasonstr[14] = 116u8;
__init[57].reasonstr[15] = 117u8;
__init[57].reasonstr[16] = 99u8;
__init[57].reasonstr[17] = 107u8;
__init[58].reason = (((98 as i32)) as u32);
__init[58].reasonstr[0] = 84u8;
__init[58].reasonstr[1] = 109u8;
__init[58].reasonstr[2] = 101u8;
__init[58].reasonstr[3] = 71u8;
__init[58].reasonstr[4] = 101u8;
__init[58].reasonstr[5] = 116u8;
__init[58].reasonstr[6] = 86u8;
__init[58].reasonstr[7] = 101u8;
__init[58].reasonstr[8] = 114u8;
__init[58].reasonstr[9] = 83u8;
__init[58].reasonstr[10] = 101u8;
__init[58].reasonstr[11] = 110u8;
__init[58].reasonstr[12] = 100u8;
__init[58].reasonstr[13] = 83u8;
__init[58].reasonstr[14] = 116u8;
__init[58].reasonstr[15] = 117u8;
__init[58].reasonstr[16] = 99u8;
__init[58].reasonstr[17] = 107u8;
__init[59].reason = (((25 as i32)) as u32);
__init[59].reasonstr[0] = 80u8;
__init[59].reasonstr[1] = 101u8;
__init[59].reasonstr[2] = 114u8;
__init[59].reasonstr[3] = 105u8;
__init[59].reasonstr[4] = 71u8;
__init[59].reasonstr[5] = 101u8;
__init[59].reasonstr[6] = 116u8;
__init[59].reasonstr[7] = 86u8;
__init[59].reasonstr[8] = 101u8;
__init[59].reasonstr[9] = 114u8;
__init[59].reasonstr[10] = 78u8;
__init[59].reasonstr[11] = 111u8;
__init[59].reasonstr[12] = 82u8;
__init[59].reasonstr[13] = 115u8;
__init[59].reasonstr[14] = 112u8;
__init[59].reasonstr[15] = 82u8;
__init[59].reasonstr[16] = 99u8;
__init[59].reasonstr[17] = 118u8;
__init[59].reasonstr[18] = 100u8;
__init[60].reason = (((58 as i32)) as u32);
__init[60].reasonstr[0] = 85u8;
__init[60].reasonstr[1] = 119u8;
__init[60].reasonstr[2] = 98u8;
__init[60].reasonstr[3] = 71u8;
__init[60].reasonstr[4] = 101u8;
__init[60].reasonstr[5] = 116u8;
__init[60].reasonstr[6] = 86u8;
__init[60].reasonstr[7] = 101u8;
__init[60].reasonstr[8] = 114u8;
__init[60].reasonstr[9] = 78u8;
__init[60].reasonstr[10] = 111u8;
__init[60].reasonstr[11] = 82u8;
__init[60].reasonstr[12] = 115u8;
__init[60].reasonstr[13] = 112u8;
__init[60].reasonstr[14] = 82u8;
__init[60].reasonstr[15] = 99u8;
__init[60].reasonstr[16] = 118u8;
__init[60].reasonstr[17] = 100u8;
__init[61].reason = (((99 as i32)) as u32);
__init[61].reasonstr[0] = 84u8;
__init[61].reasonstr[1] = 109u8;
__init[61].reasonstr[2] = 101u8;
__init[61].reasonstr[3] = 71u8;
__init[61].reasonstr[4] = 101u8;
__init[61].reasonstr[5] = 116u8;
__init[61].reasonstr[6] = 86u8;
__init[61].reasonstr[7] = 101u8;
__init[61].reasonstr[8] = 114u8;
__init[61].reasonstr[9] = 78u8;
__init[61].reasonstr[10] = 111u8;
__init[61].reasonstr[11] = 82u8;
__init[61].reasonstr[12] = 115u8;
__init[61].reasonstr[13] = 112u8;
__init[61].reasonstr[14] = 82u8;
__init[61].reasonstr[15] = 99u8;
__init[61].reasonstr[16] = 118u8;
__init[61].reasonstr[17] = 100u8;
__init[62].reason = (((27 as i32)) as u32);
__init[62].reasonstr[0] = 80u8;
__init[62].reasonstr[1] = 101u8;
__init[62].reasonstr[2] = 114u8;
__init[62].reasonstr[3] = 105u8;
__init[62].reasonstr[4] = 80u8;
__init[62].reasonstr[5] = 97u8;
__init[62].reasonstr[6] = 116u8;
__init[62].reasonstr[7] = 99u8;
__init[62].reasonstr[8] = 104u8;
__init[62].reasonstr[9] = 68u8;
__init[62].reasonstr[10] = 110u8;
__init[62].reasonstr[11] = 108u8;
__init[62].reasonstr[12] = 100u8;
__init[62].reasonstr[13] = 83u8;
__init[62].reasonstr[14] = 116u8;
__init[62].reasonstr[15] = 117u8;
__init[62].reasonstr[16] = 99u8;
__init[62].reasonstr[17] = 107u8;
__init[63].reason = (((76 as i32)) as u32);
__init[63].reasonstr[0] = 85u8;
__init[63].reasonstr[1] = 119u8;
__init[63].reasonstr[2] = 98u8;
__init[63].reasonstr[3] = 80u8;
__init[63].reasonstr[4] = 97u8;
__init[63].reasonstr[5] = 116u8;
__init[63].reasonstr[6] = 99u8;
__init[63].reasonstr[7] = 104u8;
__init[63].reasonstr[8] = 68u8;
__init[63].reasonstr[9] = 110u8;
__init[63].reasonstr[10] = 108u8;
__init[63].reasonstr[11] = 100u8;
__init[63].reasonstr[12] = 83u8;
__init[63].reasonstr[13] = 116u8;
__init[63].reasonstr[14] = 117u8;
__init[63].reasonstr[15] = 99u8;
__init[63].reasonstr[16] = 107u8;
__init[64].reason = (((101 as i32)) as u32);
__init[64].reasonstr[0] = 84u8;
__init[64].reasonstr[1] = 109u8;
__init[64].reasonstr[2] = 101u8;
__init[64].reasonstr[3] = 80u8;
__init[64].reasonstr[4] = 97u8;
__init[64].reasonstr[5] = 116u8;
__init[64].reasonstr[6] = 99u8;
__init[64].reasonstr[7] = 104u8;
__init[64].reasonstr[8] = 68u8;
__init[64].reasonstr[9] = 110u8;
__init[64].reasonstr[10] = 108u8;
__init[64].reasonstr[11] = 100u8;
__init[64].reasonstr[12] = 83u8;
__init[64].reasonstr[13] = 116u8;
__init[64].reasonstr[14] = 117u8;
__init[64].reasonstr[15] = 99u8;
__init[64].reasonstr[16] = 107u8;
__init[65].reason = (((28 as i32)) as u32);
__init[65].reasonstr[0] = 80u8;
__init[65].reasonstr[1] = 101u8;
__init[65].reasonstr[2] = 114u8;
__init[65].reasonstr[3] = 105u8;
__init[65].reasonstr[4] = 71u8;
__init[65].reasonstr[5] = 101u8;
__init[65].reasonstr[6] = 116u8;
__init[65].reasonstr[7] = 66u8;
__init[65].reasonstr[8] = 111u8;
__init[65].reasonstr[9] = 97u8;
__init[65].reasonstr[10] = 114u8;
__init[65].reasonstr[11] = 100u8;
__init[65].reasonstr[12] = 73u8;
__init[65].reasonstr[13] = 100u8;
__init[65].reasonstr[14] = 83u8;
__init[65].reasonstr[15] = 116u8;
__init[65].reasonstr[16] = 117u8;
__init[65].reasonstr[17] = 99u8;
__init[65].reasonstr[18] = 107u8;
__init[66].reason = (((29 as i32)) as u32);
__init[66].reasonstr[0] = 80u8;
__init[66].reasonstr[1] = 101u8;
__init[66].reasonstr[2] = 114u8;
__init[66].reasonstr[3] = 105u8;
__init[66].reasonstr[4] = 78u8;
__init[66].reasonstr[5] = 118u8;
__init[66].reasonstr[6] = 109u8;
__init[66].reasonstr[7] = 68u8;
__init[66].reasonstr[8] = 110u8;
__init[66].reasonstr[9] = 108u8;
__init[66].reasonstr[10] = 100u8;
__init[66].reasonstr[11] = 83u8;
__init[66].reasonstr[12] = 116u8;
__init[66].reasonstr[13] = 117u8;
__init[66].reasonstr[14] = 99u8;
__init[66].reasonstr[15] = 107u8;
__init[67].reason = (((77 as i32)) as u32);
__init[67].reasonstr[0] = 85u8;
__init[67].reasonstr[1] = 119u8;
__init[67].reasonstr[2] = 98u8;
__init[67].reasonstr[3] = 78u8;
__init[67].reasonstr[4] = 118u8;
__init[67].reasonstr[5] = 109u8;
__init[67].reasonstr[6] = 68u8;
__init[67].reasonstr[7] = 110u8;
__init[67].reasonstr[8] = 108u8;
__init[67].reasonstr[9] = 100u8;
__init[67].reasonstr[10] = 83u8;
__init[67].reasonstr[11] = 116u8;
__init[67].reasonstr[12] = 117u8;
__init[67].reasonstr[13] = 99u8;
__init[67].reasonstr[14] = 107u8;
__init[68].reason = (((30 as i32)) as u32);
__init[68].reasonstr[0] = 80u8;
__init[68].reasonstr[1] = 101u8;
__init[68].reasonstr[2] = 114u8;
__init[68].reasonstr[3] = 105u8;
__init[68].reasonstr[4] = 82u8;
__init[68].reasonstr[5] = 101u8;
__init[68].reasonstr[6] = 115u8;
__init[68].reasonstr[7] = 101u8;
__init[68].reasonstr[8] = 116u8;
__init[68].reasonstr[9] = 83u8;
__init[68].reasonstr[10] = 116u8;
__init[68].reasonstr[11] = 117u8;
__init[68].reasonstr[12] = 99u8;
__init[68].reasonstr[13] = 107u8;
__init[69].reason = (((93 as i32)) as u32);
__init[69].reasonstr[0] = 85u8;
__init[69].reasonstr[1] = 119u8;
__init[69].reasonstr[2] = 98u8;
__init[69].reasonstr[3] = 82u8;
__init[69].reasonstr[4] = 101u8;
__init[69].reasonstr[5] = 115u8;
__init[69].reasonstr[6] = 101u8;
__init[69].reasonstr[7] = 116u8;
__init[69].reasonstr[8] = 83u8;
__init[69].reasonstr[9] = 116u8;
__init[69].reasonstr[10] = 117u8;
__init[69].reasonstr[11] = 99u8;
__init[69].reasonstr[12] = 107u8;
__init[70].reason = (((102 as i32)) as u32);
__init[70].reasonstr[0] = 84u8;
__init[70].reasonstr[1] = 109u8;
__init[70].reasonstr[2] = 101u8;
__init[70].reasonstr[3] = 82u8;
__init[70].reasonstr[4] = 101u8;
__init[70].reasonstr[5] = 115u8;
__init[70].reasonstr[6] = 101u8;
__init[70].reasonstr[7] = 116u8;
__init[70].reasonstr[8] = 83u8;
__init[70].reasonstr[9] = 116u8;
__init[70].reasonstr[10] = 117u8;
__init[70].reasonstr[11] = 99u8;
__init[70].reasonstr[12] = 107u8;
__init[71].reason = (((31 as i32)) as u32);
__init[71].reasonstr[0] = 80u8;
__init[71].reasonstr[1] = 101u8;
__init[71].reasonstr[2] = 114u8;
__init[71].reasonstr[3] = 105u8;
__init[71].reasonstr[4] = 71u8;
__init[71].reasonstr[5] = 101u8;
__init[71].reasonstr[6] = 116u8;
__init[71].reasonstr[7] = 66u8;
__init[71].reasonstr[8] = 108u8;
__init[71].reasonstr[9] = 100u8;
__init[71].reasonstr[10] = 73u8;
__init[71].reasonstr[11] = 110u8;
__init[71].reasonstr[12] = 102u8;
__init[71].reasonstr[13] = 111u8;
__init[71].reasonstr[14] = 67u8;
__init[71].reasonstr[15] = 109u8;
__init[71].reasonstr[16] = 100u8;
__init[71].reasonstr[17] = 83u8;
__init[71].reasonstr[18] = 116u8;
__init[71].reasonstr[19] = 117u8;
__init[71].reasonstr[20] = 99u8;
__init[71].reasonstr[21] = 107u8;
__init[72].reason = (((78 as i32)) as u32);
__init[72].reasonstr[0] = 85u8;
__init[72].reasonstr[1] = 119u8;
__init[72].reasonstr[2] = 98u8;
__init[72].reasonstr[3] = 71u8;
__init[72].reasonstr[4] = 101u8;
__init[72].reasonstr[5] = 116u8;
__init[72].reasonstr[6] = 66u8;
__init[72].reasonstr[7] = 108u8;
__init[72].reasonstr[8] = 100u8;
__init[72].reasonstr[9] = 73u8;
__init[72].reasonstr[10] = 110u8;
__init[72].reasonstr[11] = 102u8;
__init[72].reasonstr[12] = 111u8;
__init[72].reasonstr[13] = 67u8;
__init[72].reasonstr[14] = 109u8;
__init[72].reasonstr[15] = 100u8;
__init[72].reasonstr[16] = 83u8;
__init[72].reasonstr[17] = 116u8;
__init[72].reasonstr[18] = 117u8;
__init[72].reasonstr[19] = 99u8;
__init[72].reasonstr[20] = 107u8;
__init[73].reason = (((103 as i32)) as u32);
__init[73].reasonstr[0] = 84u8;
__init[73].reasonstr[1] = 109u8;
__init[73].reasonstr[2] = 101u8;
__init[73].reasonstr[3] = 71u8;
__init[73].reasonstr[4] = 101u8;
__init[73].reasonstr[5] = 116u8;
__init[73].reasonstr[6] = 66u8;
__init[73].reasonstr[7] = 108u8;
__init[73].reasonstr[8] = 100u8;
__init[73].reasonstr[9] = 73u8;
__init[73].reasonstr[10] = 110u8;
__init[73].reasonstr[11] = 102u8;
__init[73].reasonstr[12] = 111u8;
__init[73].reasonstr[13] = 67u8;
__init[73].reasonstr[14] = 109u8;
__init[73].reasonstr[15] = 100u8;
__init[73].reasonstr[16] = 83u8;
__init[73].reasonstr[17] = 116u8;
__init[73].reasonstr[18] = 117u8;
__init[73].reasonstr[19] = 99u8;
__init[73].reasonstr[20] = 107u8;
__init[74].reason = (((33 as i32)) as u32);
__init[74].reasonstr[0] = 80u8;
__init[74].reasonstr[1] = 101u8;
__init[74].reasonstr[2] = 114u8;
__init[74].reasonstr[3] = 105u8;
__init[74].reasonstr[4] = 32u8;
__init[74].reasonstr[5] = 69u8;
__init[74].reasonstr[6] = 110u8;
__init[74].reasonstr[7] = 104u8;
__init[74].reasonstr[8] = 76u8;
__init[74].reasonstr[9] = 111u8;
__init[74].reasonstr[10] = 103u8;
__init[74].reasonstr[11] = 67u8;
__init[74].reasonstr[12] = 109u8;
__init[74].reasonstr[13] = 100u8;
__init[74].reasonstr[14] = 83u8;
__init[74].reasonstr[15] = 116u8;
__init[74].reasonstr[16] = 117u8;
__init[74].reasonstr[17] = 99u8;
__init[74].reasonstr[18] = 107u8;
__init[75].reason = (((89 as i32)) as u32);
__init[75].reasonstr[0] = 85u8;
__init[75].reasonstr[1] = 119u8;
__init[75].reasonstr[2] = 98u8;
__init[75].reasonstr[3] = 32u8;
__init[75].reasonstr[4] = 69u8;
__init[75].reasonstr[5] = 110u8;
__init[75].reasonstr[6] = 104u8;
__init[75].reasonstr[7] = 76u8;
__init[75].reasonstr[8] = 111u8;
__init[75].reasonstr[9] = 103u8;
__init[75].reasonstr[10] = 67u8;
__init[75].reasonstr[11] = 109u8;
__init[75].reasonstr[12] = 100u8;
__init[75].reasonstr[13] = 83u8;
__init[75].reasonstr[14] = 116u8;
__init[75].reasonstr[15] = 117u8;
__init[75].reasonstr[16] = 99u8;
__init[75].reasonstr[17] = 107u8;
__init[76].reason = (((34 as i32)) as u32);
__init[76].reasonstr[0] = 68u8;
__init[76].reasonstr[1] = 105u8;
__init[76].reasonstr[2] = 97u8;
__init[76].reasonstr[3] = 103u8;
__init[76].reasonstr[4] = 73u8;
__init[76].reasonstr[5] = 110u8;
__init[76].reasonstr[6] = 105u8;
__init[76].reasonstr[7] = 116u8;
__init[76].reasonstr[8] = 83u8;
__init[76].reasonstr[9] = 116u8;
__init[76].reasonstr[10] = 117u8;
__init[76].reasonstr[11] = 99u8;
__init[76].reasonstr[12] = 107u8;
__init[77].reason = (((35 as i32)) as u32);
__init[77].reasonstr[0] = 68u8;
__init[77].reasonstr[1] = 105u8;
__init[77].reasonstr[2] = 97u8;
__init[77].reasonstr[3] = 103u8;
__init[77].reasonstr[4] = 68u8;
__init[77].reasonstr[5] = 101u8;
__init[77].reasonstr[6] = 105u8;
__init[77].reasonstr[7] = 110u8;
__init[77].reasonstr[8] = 105u8;
__init[77].reasonstr[9] = 116u8;
__init[77].reasonstr[10] = 83u8;
__init[77].reasonstr[11] = 116u8;
__init[77].reasonstr[12] = 117u8;
__init[77].reasonstr[13] = 99u8;
__init[77].reasonstr[14] = 107u8;
__init[78].reason = (((39 as i32)) as u32);
__init[78].reasonstr[0] = 70u8;
__init[78].reasonstr[1] = 97u8;
__init[78].reasonstr[2] = 105u8;
__init[78].reasonstr[3] = 108u8;
__init[78].reasonstr[4] = 101u8;
__init[78].reasonstr[5] = 100u8;
__init[78].reasonstr[6] = 32u8;
__init[78].reasonstr[7] = 116u8;
__init[78].reasonstr[8] = 111u8;
__init[78].reasonstr[9] = 32u8;
__init[78].reasonstr[10] = 115u8;
__init[78].reasonstr[11] = 101u8;
__init[78].reasonstr[12] = 110u8;
__init[78].reasonstr[13] = 100u8;
__init[78].reasonstr[14] = 32u8;
__init[78].reasonstr[15] = 105u8;
__init[78].reasonstr[16] = 110u8;
__init[78].reasonstr[17] = 116u8;
__init[78].reasonstr[18] = 101u8;
__init[78].reasonstr[19] = 114u8;
__init[78].reasonstr[20] = 110u8;
__init[78].reasonstr[21] = 97u8;
__init[78].reasonstr[22] = 108u8;
__init[78].reasonstr[23] = 32u8;
__init[78].reasonstr[24] = 99u8;
__init[78].reasonstr[25] = 109u8;
__init[78].reasonstr[26] = 100u8;
__init[79].reason = (((40 as i32)) as u32);
__init[79].reasonstr[0] = 80u8;
__init[79].reasonstr[1] = 101u8;
__init[79].reasonstr[2] = 114u8;
__init[79].reasonstr[3] = 105u8;
__init[79].reasonstr[4] = 32u8;
__init[79].reasonstr[5] = 82u8;
__init[79].reasonstr[6] = 101u8;
__init[79].reasonstr[7] = 115u8;
__init[79].reasonstr[8] = 101u8;
__init[79].reasonstr[9] = 116u8;
__init[79].reasonstr[10] = 32u8;
__init[79].reasonstr[11] = 67u8;
__init[79].reasonstr[12] = 109u8;
__init[79].reasonstr[13] = 100u8;
__init[79].reasonstr[14] = 32u8;
__init[79].reasonstr[15] = 67u8;
__init[79].reasonstr[16] = 67u8;
__init[79].reasonstr[17] = 32u8;
__init[79].reasonstr[18] = 78u8;
__init[79].reasonstr[19] = 111u8;
__init[79].reasonstr[20] = 116u8;
__init[79].reasonstr[21] = 32u8;
__init[79].reasonstr[22] = 82u8;
__init[79].reasonstr[23] = 99u8;
__init[79].reasonstr[24] = 118u8;
__init[79].reasonstr[25] = 100u8;
__init[80].reason = (((83 as i32)) as u32);
__init[80].reasonstr[0] = 85u8;
__init[80].reasonstr[1] = 87u8;
__init[80].reasonstr[2] = 66u8;
__init[80].reasonstr[3] = 32u8;
__init[80].reasonstr[4] = 82u8;
__init[80].reasonstr[5] = 101u8;
__init[80].reasonstr[6] = 115u8;
__init[80].reasonstr[7] = 101u8;
__init[80].reasonstr[8] = 116u8;
__init[80].reasonstr[9] = 32u8;
__init[80].reasonstr[10] = 67u8;
__init[80].reasonstr[11] = 109u8;
__init[80].reasonstr[12] = 100u8;
__init[80].reasonstr[13] = 32u8;
__init[80].reasonstr[14] = 67u8;
__init[80].reasonstr[15] = 67u8;
__init[80].reasonstr[16] = 32u8;
__init[80].reasonstr[17] = 78u8;
__init[80].reasonstr[18] = 111u8;
__init[80].reasonstr[19] = 116u8;
__init[80].reasonstr[20] = 32u8;
__init[80].reasonstr[21] = 82u8;
__init[80].reasonstr[22] = 99u8;
__init[80].reasonstr[23] = 118u8;
__init[80].reasonstr[24] = 100u8;
__init[81].reason = (((84 as i32)) as u32);
__init[81].reasonstr[0] = 85u8;
__init[81].reasonstr[1] = 87u8;
__init[81].reasonstr[2] = 66u8;
__init[81].reasonstr[3] = 32u8;
__init[81].reasonstr[4] = 65u8;
__init[81].reasonstr[5] = 99u8;
__init[81].reasonstr[6] = 116u8;
__init[81].reasonstr[7] = 105u8;
__init[81].reasonstr[8] = 118u8;
__init[81].reasonstr[9] = 97u8;
__init[81].reasonstr[10] = 116u8;
__init[81].reasonstr[11] = 101u8;
__init[81].reasonstr[12] = 32u8;
__init[81].reasonstr[13] = 67u8;
__init[81].reasonstr[14] = 109u8;
__init[81].reasonstr[15] = 100u8;
__init[81].reasonstr[16] = 32u8;
__init[81].reasonstr[17] = 67u8;
__init[81].reasonstr[18] = 67u8;
__init[81].reasonstr[19] = 32u8;
__init[81].reasonstr[20] = 78u8;
__init[81].reasonstr[21] = 111u8;
__init[81].reasonstr[22] = 116u8;
__init[81].reasonstr[23] = 32u8;
__init[81].reasonstr[24] = 82u8;
__init[81].reasonstr[25] = 99u8;
__init[81].reasonstr[26] = 118u8;
__init[81].reasonstr[27] = 100u8;
__init[82].reason = (((85 as i32)) as u32);
__init[82].reasonstr[0] = 84u8;
__init[82].reasonstr[1] = 77u8;
__init[82].reasonstr[2] = 69u8;
__init[82].reasonstr[3] = 32u8;
__init[82].reasonstr[4] = 68u8;
__init[82].reasonstr[5] = 101u8;
__init[82].reasonstr[6] = 65u8;
__init[82].reasonstr[7] = 99u8;
__init[82].reasonstr[8] = 116u8;
__init[82].reasonstr[9] = 105u8;
__init[82].reasonstr[10] = 118u8;
__init[82].reasonstr[11] = 97u8;
__init[82].reasonstr[12] = 116u8;
__init[82].reasonstr[13] = 101u8;
__init[82].reasonstr[14] = 32u8;
__init[82].reasonstr[15] = 67u8;
__init[82].reasonstr[16] = 109u8;
__init[82].reasonstr[17] = 100u8;
__init[82].reasonstr[18] = 32u8;
__init[82].reasonstr[19] = 67u8;
__init[82].reasonstr[20] = 67u8;
__init[82].reasonstr[21] = 32u8;
__init[82].reasonstr[22] = 78u8;
__init[82].reasonstr[23] = 111u8;
__init[82].reasonstr[24] = 116u8;
__init[82].reasonstr[25] = 32u8;
__init[82].reasonstr[26] = 82u8;
__init[82].reasonstr[27] = 99u8;
__init[82].reasonstr[28] = 118u8;
__init[82].reasonstr[29] = 100u8;
__init[83].reason = (((44 as i32)) as u32);
__init[83].reasonstr[0] = 83u8;
__init[83].reasonstr[1] = 111u8;
__init[83].reasonstr[2] = 67u8;
__init[83].reasonstr[3] = 32u8;
__init[83].reasonstr[4] = 80u8;
__init[83].reasonstr[5] = 111u8;
__init[83].reasonstr[6] = 119u8;
__init[83].reasonstr[7] = 101u8;
__init[83].reasonstr[8] = 114u8;
__init[83].reasonstr[9] = 32u8;
__init[83].reasonstr[10] = 79u8;
__init[83].reasonstr[11] = 78u8;
__init[83].reasonstr[12] = 32u8;
__init[83].reasonstr[13] = 83u8;
__init[83].reasonstr[14] = 101u8;
__init[83].reasonstr[15] = 113u8;
__init[83].reasonstr[16] = 117u8;
__init[83].reasonstr[17] = 101u8;
__init[83].reasonstr[18] = 110u8;
__init[83].reasonstr[19] = 99u8;
__init[83].reasonstr[20] = 101u8;
__init[83].reasonstr[21] = 32u8;
__init[83].reasonstr[22] = 115u8;
__init[83].reasonstr[23] = 116u8;
__init[83].reasonstr[24] = 117u8;
__init[83].reasonstr[25] = 99u8;
__init[83].reasonstr[26] = 107u8;
__init[84].reason = (((54 as i32)) as u32);
__init[84].reasonstr[0] = 80u8;
__init[84].reasonstr[1] = 111u8;
__init[84].reasonstr[2] = 119u8;
__init[84].reasonstr[3] = 101u8;
__init[84].reasonstr[4] = 114u8;
__init[84].reasonstr[5] = 32u8;
__init[84].reasonstr[6] = 100u8;
__init[84].reasonstr[7] = 114u8;
__init[84].reasonstr[8] = 105u8;
__init[84].reasonstr[9] = 118u8;
__init[84].reasonstr[10] = 101u8;
__init[84].reasonstr[11] = 114u8;
__init[84].reasonstr[12] = 32u8;
__init[84].reasonstr[13] = 73u8;
__init[84].reasonstr[14] = 79u8;
__init[84].reasonstr[15] = 67u8;
__init[84].reasonstr[16] = 84u8;
__init[84].reasonstr[17] = 76u8;
__init[84].reasonstr[18] = 32u8;
__init[84].reasonstr[19] = 115u8;
__init[84].reasonstr[20] = 116u8;
__init[84].reasonstr[21] = 117u8;
__init[84].reasonstr[22] = 99u8;
__init[84].reasonstr[23] = 107u8;
__init[85].reason = (((45 as i32)) as u32);
__init[85].reasonstr[0] = 82u8;
__init[85].reasonstr[1] = 88u8;
__init[85].reasonstr[2] = 32u8;
__init[85].reasonstr[3] = 116u8;
__init[85].reasonstr[4] = 104u8;
__init[85].reasonstr[5] = 114u8;
__init[85].reasonstr[6] = 101u8;
__init[85].reasonstr[7] = 97u8;
__init[85].reasonstr[8] = 100u8;
__init[85].reasonstr[9] = 32u8;
__init[85].reasonstr[10] = 115u8;
__init[85].reasonstr[11] = 116u8;
__init[85].reasonstr[12] = 97u8;
__init[85].reasonstr[13] = 114u8;
__init[85].reasonstr[14] = 116u8;
__init[85].reasonstr[15] = 32u8;
__init[85].reasonstr[16] = 115u8;
__init[85].reasonstr[17] = 116u8;
__init[85].reasonstr[18] = 117u8;
__init[85].reasonstr[19] = 99u8;
__init[85].reasonstr[20] = 107u8;
__init[86].reason = (((47 as i32)) as u32);
__init[86].reasonstr[0] = 71u8;
__init[86].reasonstr[1] = 101u8;
__init[86].reasonstr[2] = 116u8;
__init[86].reasonstr[3] = 32u8;
__init[86].reasonstr[4] = 79u8;
__init[86].reasonstr[5] = 84u8;
__init[86].reasonstr[6] = 80u8;
__init[86].reasonstr[7] = 32u8;
__init[86].reasonstr[8] = 105u8;
__init[86].reasonstr[9] = 110u8;
__init[86].reasonstr[10] = 102u8;
__init[86].reasonstr[11] = 111u8;
__init[86].reasonstr[12] = 46u8;
__init[86].reasonstr[13] = 32u8;
__init[86].reasonstr[14] = 99u8;
__init[86].reasonstr[15] = 109u8;
__init[86].reasonstr[16] = 100u8;
__init[86].reasonstr[17] = 32u8;
__init[86].reasonstr[18] = 115u8;
__init[86].reasonstr[19] = 116u8;
__init[86].reasonstr[20] = 117u8;
__init[86].reasonstr[21] = 99u8;
__init[86].reasonstr[22] = 107u8;
__init[87].reason = (((48 as i32)) as u32);
__init[87].reasonstr[0] = 70u8;
__init[87].reasonstr[1] = 73u8;
__init[87].reasonstr[2] = 76u8;
__init[87].reasonstr[3] = 69u8;
__init[87].reasonstr[4] = 32u8;
__init[87].reasonstr[5] = 115u8;
__init[87].reasonstr[6] = 121u8;
__init[87].reasonstr[7] = 115u8;
__init[87].reasonstr[8] = 116u8;
__init[87].reasonstr[9] = 101u8;
__init[87].reasonstr[10] = 109u8;
__init[87].reasonstr[11] = 32u8;
__init[87].reasonstr[12] = 99u8;
__init[87].reasonstr[13] = 97u8;
__init[87].reasonstr[14] = 108u8;
__init[87].reasonstr[15] = 108u8;
__init[87].reasonstr[16] = 32u8;
__init[87].reasonstr[17] = 115u8;
__init[87].reasonstr[18] = 116u8;
__init[87].reasonstr[19] = 117u8;
__init[87].reasonstr[20] = 99u8;
__init[87].reasonstr[21] = 107u8;
__init[88].reason = (((49 as i32)) as u32);
__init[88].reasonstr[0] = 80u8;
__init[88].reasonstr[1] = 114u8;
__init[88].reasonstr[2] = 111u8;
__init[88].reasonstr[3] = 112u8;
__init[88].reasonstr[4] = 101u8;
__init[88].reasonstr[5] = 114u8;
__init[88].reasonstr[6] = 116u8;
__init[88].reasonstr[7] = 121u8;
__init[88].reasonstr[8] = 32u8;
__init[88].reasonstr[9] = 103u8;
__init[88].reasonstr[10] = 101u8;
__init[88].reasonstr[11] = 116u8;
__init[88].reasonstr[12] = 32u8;
__init[88].reasonstr[13] = 99u8;
__init[88].reasonstr[14] = 97u8;
__init[88].reasonstr[15] = 108u8;
__init[88].reasonstr[16] = 108u8;
__init[88].reasonstr[17] = 32u8;
__init[88].reasonstr[18] = 115u8;
__init[88].reasonstr[19] = 116u8;
__init[88].reasonstr[20] = 117u8;
__init[88].reasonstr[21] = 99u8;
__init[88].reasonstr[22] = 107u8;
__init[89].reason = (((50 as i32)) as u32);
__init[89].reasonstr[0] = 80u8;
__init[89].reasonstr[1] = 114u8;
__init[89].reasonstr[2] = 111u8;
__init[89].reasonstr[3] = 112u8;
__init[89].reasonstr[4] = 101u8;
__init[89].reasonstr[5] = 114u8;
__init[89].reasonstr[6] = 116u8;
__init[89].reasonstr[7] = 121u8;
__init[89].reasonstr[8] = 32u8;
__init[89].reasonstr[9] = 115u8;
__init[89].reasonstr[10] = 101u8;
__init[89].reasonstr[11] = 116u8;
__init[89].reasonstr[12] = 32u8;
__init[89].reasonstr[13] = 99u8;
__init[89].reasonstr[14] = 97u8;
__init[89].reasonstr[15] = 108u8;
__init[89].reasonstr[16] = 108u8;
__init[89].reasonstr[17] = 32u8;
__init[89].reasonstr[18] = 115u8;
__init[89].reasonstr[19] = 116u8;
__init[89].reasonstr[20] = 117u8;
__init[89].reasonstr[21] = 99u8;
__init[89].reasonstr[22] = 107u8;
__init[90].reason = (((51 as i32)) as u32);
__init[90].reasonstr[0] = 80u8;
__init[90].reasonstr[1] = 101u8;
__init[90].reasonstr[2] = 114u8;
__init[90].reasonstr[3] = 105u8;
__init[90].reasonstr[4] = 32u8;
__init[90].reasonstr[5] = 82u8;
__init[90].reasonstr[6] = 65u8;
__init[90].reasonstr[7] = 77u8;
__init[90].reasonstr[8] = 32u8;
__init[90].reasonstr[9] = 112u8;
__init[90].reasonstr[10] = 97u8;
__init[90].reasonstr[11] = 116u8;
__init[90].reasonstr[12] = 99u8;
__init[90].reasonstr[13] = 104u8;
__init[90].reasonstr[14] = 32u8;
__init[90].reasonstr[15] = 111u8;
__init[90].reasonstr[16] = 112u8;
__init[90].reasonstr[17] = 101u8;
__init[90].reasonstr[18] = 110u8;
__init[90].reasonstr[19] = 47u8;
__init[90].reasonstr[20] = 114u8;
__init[90].reasonstr[21] = 101u8;
__init[90].reasonstr[22] = 97u8;
__init[90].reasonstr[23] = 100u8;
__init[90].reasonstr[24] = 32u8;
__init[90].reasonstr[25] = 115u8;
__init[90].reasonstr[26] = 116u8;
__init[90].reasonstr[27] = 117u8;
__init[90].reasonstr[28] = 99u8;
__init[90].reasonstr[29] = 107u8;
__init[91].reason = (((72 as i32)) as u32);
__init[91].reasonstr[0] = 85u8;
__init[91].reasonstr[1] = 87u8;
__init[91].reasonstr[2] = 66u8;
__init[91].reasonstr[3] = 32u8;
__init[91].reasonstr[4] = 82u8;
__init[91].reasonstr[5] = 65u8;
__init[91].reasonstr[6] = 77u8;
__init[91].reasonstr[7] = 32u8;
__init[91].reasonstr[8] = 112u8;
__init[91].reasonstr[9] = 97u8;
__init[91].reasonstr[10] = 116u8;
__init[91].reasonstr[11] = 99u8;
__init[91].reasonstr[12] = 104u8;
__init[91].reasonstr[13] = 32u8;
__init[91].reasonstr[14] = 111u8;
__init[91].reasonstr[15] = 112u8;
__init[91].reasonstr[16] = 101u8;
__init[91].reasonstr[17] = 110u8;
__init[91].reasonstr[18] = 47u8;
__init[91].reasonstr[19] = 114u8;
__init[91].reasonstr[20] = 101u8;
__init[91].reasonstr[21] = 97u8;
__init[91].reasonstr[22] = 100u8;
__init[91].reasonstr[23] = 32u8;
__init[91].reasonstr[24] = 115u8;
__init[91].reasonstr[25] = 116u8;
__init[91].reasonstr[26] = 117u8;
__init[91].reasonstr[27] = 99u8;
__init[91].reasonstr[28] = 107u8;
__init[92].reason = (((52 as i32)) as u32);
__init[92].reasonstr[0] = 80u8;
__init[92].reasonstr[1] = 101u8;
__init[92].reasonstr[2] = 114u8;
__init[92].reasonstr[3] = 105u8;
__init[92].reasonstr[4] = 32u8;
__init[92].reasonstr[5] = 78u8;
__init[92].reasonstr[6] = 86u8;
__init[92].reasonstr[7] = 77u8;
__init[92].reasonstr[8] = 32u8;
__init[92].reasonstr[9] = 102u8;
__init[92].reasonstr[10] = 105u8;
__init[92].reasonstr[11] = 108u8;
__init[92].reasonstr[12] = 101u8;
__init[92].reasonstr[13] = 32u8;
__init[92].reasonstr[14] = 111u8;
__init[92].reasonstr[15] = 112u8;
__init[92].reasonstr[16] = 101u8;
__init[92].reasonstr[17] = 110u8;
__init[92].reasonstr[18] = 47u8;
__init[92].reasonstr[19] = 114u8;
__init[92].reasonstr[20] = 101u8;
__init[92].reasonstr[21] = 97u8;
__init[92].reasonstr[22] = 100u8;
__init[92].reasonstr[23] = 32u8;
__init[92].reasonstr[24] = 115u8;
__init[92].reasonstr[25] = 116u8;
__init[92].reasonstr[26] = 117u8;
__init[92].reasonstr[27] = 99u8;
__init[92].reasonstr[28] = 107u8;
__init[93].reason = (((73 as i32)) as u32);
__init[93].reasonstr[0] = 85u8;
__init[93].reasonstr[1] = 87u8;
__init[93].reasonstr[2] = 66u8;
__init[93].reasonstr[3] = 32u8;
__init[93].reasonstr[4] = 78u8;
__init[93].reasonstr[5] = 86u8;
__init[93].reasonstr[6] = 77u8;
__init[93].reasonstr[7] = 32u8;
__init[93].reasonstr[8] = 102u8;
__init[93].reasonstr[9] = 105u8;
__init[93].reasonstr[10] = 108u8;
__init[93].reasonstr[11] = 101u8;
__init[93].reasonstr[12] = 32u8;
__init[93].reasonstr[13] = 111u8;
__init[93].reasonstr[14] = 112u8;
__init[93].reasonstr[15] = 101u8;
__init[93].reasonstr[16] = 110u8;
__init[93].reasonstr[17] = 47u8;
__init[93].reasonstr[18] = 114u8;
__init[93].reasonstr[19] = 101u8;
__init[93].reasonstr[20] = 97u8;
__init[93].reasonstr[21] = 100u8;
__init[93].reasonstr[22] = 32u8;
__init[93].reasonstr[23] = 115u8;
__init[93].reasonstr[24] = 116u8;
__init[93].reasonstr[25] = 117u8;
__init[93].reasonstr[26] = 99u8;
__init[93].reasonstr[27] = 107u8;
__init[94].reason = (((55 as i32)) as u32);
__init[94].reasonstr[0] = 80u8;
__init[94].reasonstr[1] = 101u8;
__init[94].reasonstr[2] = 114u8;
__init[94].reasonstr[3] = 105u8;
__init[94].reasonstr[4] = 32u8;
__init[94].reasonstr[5] = 80u8;
__init[94].reasonstr[6] = 97u8;
__init[94].reasonstr[7] = 116u8;
__init[94].reasonstr[8] = 99u8;
__init[94].reasonstr[9] = 104u8;
__init[94].reasonstr[10] = 32u8;
__init[94].reasonstr[11] = 99u8;
__init[94].reasonstr[12] = 111u8;
__init[94].reasonstr[13] = 110u8;
__init[94].reasonstr[14] = 102u8;
__init[94].reasonstr[15] = 105u8;
__init[94].reasonstr[16] = 103u8;
__init[94].reasonstr[17] = 32u8;
__init[94].reasonstr[18] = 99u8;
__init[94].reasonstr[19] = 109u8;
__init[94].reasonstr[20] = 100u8;
__init[94].reasonstr[21] = 32u8;
__init[94].reasonstr[22] = 115u8;
__init[94].reasonstr[23] = 116u8;
__init[94].reasonstr[24] = 117u8;
__init[94].reasonstr[25] = 99u8;
__init[94].reasonstr[26] = 107u8;
__init[95].reason = (((56 as i32)) as u32);
__init[95].reasonstr[0] = 80u8;
__init[95].reasonstr[1] = 101u8;
__init[95].reasonstr[2] = 114u8;
__init[95].reasonstr[3] = 105u8;
__init[95].reasonstr[4] = 32u8;
__init[95].reasonstr[5] = 80u8;
__init[95].reasonstr[6] = 97u8;
__init[95].reasonstr[7] = 116u8;
__init[95].reasonstr[8] = 99u8;
__init[95].reasonstr[9] = 104u8;
__init[95].reasonstr[10] = 32u8;
__init[95].reasonstr[11] = 99u8;
__init[95].reasonstr[12] = 111u8;
__init[95].reasonstr[13] = 110u8;
__init[95].reasonstr[14] = 102u8;
__init[95].reasonstr[15] = 105u8;
__init[95].reasonstr[16] = 103u8;
__init[95].reasonstr[17] = 32u8;
__init[95].reasonstr[18] = 99u8;
__init[95].reasonstr[19] = 109u8;
__init[95].reasonstr[20] = 100u8;
__init[95].reasonstr[21] = 32u8;
__init[95].reasonstr[22] = 102u8;
__init[95].reasonstr[23] = 97u8;
__init[95].reasonstr[24] = 105u8;
__init[95].reasonstr[25] = 108u8;
__init[95].reasonstr[26] = 101u8;
__init[95].reasonstr[27] = 100u8;
__init[96].reason = (((91 as i32)) as u32);
__init[96].reasonstr[0] = 85u8;
__init[96].reasonstr[1] = 119u8;
__init[96].reasonstr[2] = 98u8;
__init[96].reasonstr[3] = 32u8;
__init[96].reasonstr[4] = 80u8;
__init[96].reasonstr[5] = 97u8;
__init[96].reasonstr[6] = 116u8;
__init[96].reasonstr[7] = 99u8;
__init[96].reasonstr[8] = 104u8;
__init[96].reasonstr[9] = 32u8;
__init[96].reasonstr[10] = 99u8;
__init[96].reasonstr[11] = 111u8;
__init[96].reasonstr[12] = 110u8;
__init[96].reasonstr[13] = 102u8;
__init[96].reasonstr[14] = 105u8;
__init[96].reasonstr[15] = 103u8;
__init[96].reasonstr[16] = 32u8;
__init[96].reasonstr[17] = 99u8;
__init[96].reasonstr[18] = 109u8;
__init[96].reasonstr[19] = 100u8;
__init[96].reasonstr[20] = 32u8;
__init[96].reasonstr[21] = 115u8;
__init[96].reasonstr[22] = 116u8;
__init[96].reasonstr[23] = 117u8;
__init[96].reasonstr[24] = 99u8;
__init[96].reasonstr[25] = 107u8;
__init[97].reason = (((92 as i32)) as u32);
__init[97].reasonstr[0] = 85u8;
__init[97].reasonstr[1] = 119u8;
__init[97].reasonstr[2] = 98u8;
__init[97].reasonstr[3] = 32u8;
__init[97].reasonstr[4] = 80u8;
__init[97].reasonstr[5] = 97u8;
__init[97].reasonstr[6] = 116u8;
__init[97].reasonstr[7] = 99u8;
__init[97].reasonstr[8] = 104u8;
__init[97].reasonstr[9] = 32u8;
__init[97].reasonstr[10] = 99u8;
__init[97].reasonstr[11] = 111u8;
__init[97].reasonstr[12] = 110u8;
__init[97].reasonstr[13] = 102u8;
__init[97].reasonstr[14] = 105u8;
__init[97].reasonstr[15] = 103u8;
__init[97].reasonstr[16] = 32u8;
__init[97].reasonstr[17] = 99u8;
__init[97].reasonstr[18] = 109u8;
__init[97].reasonstr[19] = 100u8;
__init[97].reasonstr[20] = 32u8;
__init[97].reasonstr[21] = 115u8;
__init[97].reasonstr[22] = 116u8;
__init[97].reasonstr[23] = 117u8;
__init[97].reasonstr[24] = 99u8;
__init[97].reasonstr[25] = 107u8;
__init[98].reason = (((59 as i32)) as u32);
__init[98].reasonstr[0] = 83u8;
__init[98].reasonstr[1] = 111u8;
__init[98].reasonstr[2] = 67u8;
__init[98].reasonstr[3] = 32u8;
__init[98].reasonstr[4] = 110u8;
__init[98].reasonstr[5] = 97u8;
__init[98].reasonstr[6] = 109u8;
__init[98].reasonstr[7] = 101u8;
__init[98].reasonstr[8] = 32u8;
__init[98].reasonstr[9] = 117u8;
__init[98].reasonstr[10] = 110u8;
__init[98].reasonstr[11] = 107u8;
__init[98].reasonstr[12] = 111u8;
__init[98].reasonstr[13] = 119u8;
__init[98].reasonstr[14] = 110u8;
__init[99].reason = (((62 as i32)) as u32);
__init[99].reasonstr[0] = 80u8;
__init[99].reasonstr[1] = 101u8;
__init[99].reasonstr[2] = 114u8;
__init[99].reasonstr[3] = 105u8;
__init[99].reasonstr[4] = 32u8;
__init[99].reasonstr[5] = 84u8;
__init[99].reasonstr[6] = 76u8;
__init[99].reasonstr[7] = 86u8;
__init[99].reasonstr[8] = 47u8;
__init[99].reasonstr[9] = 78u8;
__init[99].reasonstr[10] = 86u8;
__init[99].reasonstr[11] = 77u8;
__init[99].reasonstr[12] = 32u8;
__init[99].reasonstr[13] = 100u8;
__init[99].reasonstr[14] = 111u8;
__init[99].reasonstr[15] = 119u8;
__init[99].reasonstr[16] = 110u8;
__init[99].reasonstr[17] = 108u8;
__init[99].reasonstr[18] = 111u8;
__init[99].reasonstr[19] = 97u8;
__init[99].reasonstr[20] = 100u8;
__init[99].reasonstr[21] = 32u8;
__init[99].reasonstr[22] = 102u8;
__init[99].reasonstr[23] = 97u8;
__init[99].reasonstr[24] = 105u8;
__init[99].reasonstr[25] = 108u8;
__init[99].reasonstr[26] = 101u8;
__init[99].reasonstr[27] = 100u8;
__init[100].reason = (((63 as i32)) as u32);
__init[100].reasonstr[0] = 80u8;
__init[100].reasonstr[1] = 101u8;
__init[100].reasonstr[2] = 114u8;
__init[100].reasonstr[3] = 105u8;
__init[100].reasonstr[4] = 32u8;
__init[100].reasonstr[5] = 70u8;
__init[100].reasonstr[6] = 87u8;
__init[100].reasonstr[7] = 32u8;
__init[100].reasonstr[8] = 98u8;
__init[100].reasonstr[9] = 117u8;
__init[100].reasonstr[10] = 105u8;
__init[100].reasonstr[11] = 108u8;
__init[100].reasonstr[12] = 100u8;
__init[100].reasonstr[13] = 32u8;
__init[100].reasonstr[14] = 105u8;
__init[100].reasonstr[15] = 110u8;
__init[100].reasonstr[16] = 102u8;
__init[100].reasonstr[17] = 111u8;
__init[100].reasonstr[18] = 46u8;
__init[100].reasonstr[19] = 32u8;
__init[100].reasonstr[20] = 99u8;
__init[100].reasonstr[21] = 109u8;
__init[100].reasonstr[22] = 100u8;
__init[100].reasonstr[23] = 32u8;
__init[100].reasonstr[24] = 102u8;
__init[100].reasonstr[25] = 97u8;
__init[100].reasonstr[26] = 105u8;
__init[100].reasonstr[27] = 108u8;
__init[100].reasonstr[28] = 101u8;
__init[100].reasonstr[29] = 100u8;
__init[101].reason = (((75 as i32)) as u32);
__init[101].reasonstr[0] = 85u8;
__init[101].reasonstr[1] = 87u8;
__init[101].reasonstr[2] = 66u8;
__init[101].reasonstr[3] = 32u8;
__init[101].reasonstr[4] = 98u8;
__init[101].reasonstr[5] = 117u8;
__init[101].reasonstr[6] = 105u8;
__init[101].reasonstr[7] = 108u8;
__init[101].reasonstr[8] = 100u8;
__init[101].reasonstr[9] = 32u8;
__init[101].reasonstr[10] = 105u8;
__init[101].reasonstr[11] = 110u8;
__init[101].reasonstr[12] = 102u8;
__init[101].reasonstr[13] = 111u8;
__init[101].reasonstr[14] = 46u8;
__init[101].reasonstr[15] = 32u8;
__init[101].reasonstr[16] = 99u8;
__init[101].reasonstr[17] = 109u8;
__init[101].reasonstr[18] = 100u8;
__init[101].reasonstr[19] = 32u8;
__init[101].reasonstr[20] = 102u8;
__init[101].reasonstr[21] = 97u8;
__init[101].reasonstr[22] = 105u8;
__init[101].reasonstr[23] = 108u8;
__init[101].reasonstr[24] = 101u8;
__init[101].reasonstr[25] = 100u8;
__init[102].reason = (((64 as i32)) as u32);
__init[102].reasonstr[0] = 72u8;
__init[102].reasonstr[1] = 67u8;
__init[102].reasonstr[2] = 73u8;
__init[102].reasonstr[3] = 32u8;
__init[102].reasonstr[4] = 80u8;
__init[102].reasonstr[5] = 101u8;
__init[102].reasonstr[6] = 114u8;
__init[102].reasonstr[7] = 105u8;
__init[102].reasonstr[8] = 32u8;
__init[102].reasonstr[9] = 82u8;
__init[102].reasonstr[10] = 69u8;
__init[102].reasonstr[11] = 83u8;
__init[102].reasonstr[12] = 69u8;
__init[102].reasonstr[13] = 84u8;
__init[102].reasonstr[14] = 32u8;
__init[102].reasonstr[15] = 99u8;
__init[102].reasonstr[16] = 109u8;
__init[102].reasonstr[17] = 100u8;
__init[102].reasonstr[18] = 32u8;
__init[102].reasonstr[19] = 102u8;
__init[102].reasonstr[20] = 97u8;
__init[102].reasonstr[21] = 105u8;
__init[102].reasonstr[22] = 108u8;
__init[102].reasonstr[23] = 101u8;
__init[102].reasonstr[24] = 100u8;
__init[103].reason = (((95 as i32)) as u32);
__init[103].reasonstr[0] = 85u8;
__init[103].reasonstr[1] = 87u8;
__init[103].reasonstr[2] = 66u8;
__init[103].reasonstr[3] = 32u8;
__init[103].reasonstr[4] = 67u8;
__init[103].reasonstr[5] = 111u8;
__init[103].reasonstr[6] = 114u8;
__init[103].reasonstr[7] = 101u8;
__init[103].reasonstr[8] = 32u8;
__init[103].reasonstr[9] = 82u8;
__init[103].reasonstr[10] = 69u8;
__init[103].reasonstr[11] = 83u8;
__init[103].reasonstr[12] = 69u8;
__init[103].reasonstr[13] = 84u8;
__init[103].reasonstr[14] = 32u8;
__init[103].reasonstr[15] = 99u8;
__init[103].reasonstr[16] = 109u8;
__init[103].reasonstr[17] = 100u8;
__init[103].reasonstr[18] = 32u8;
__init[103].reasonstr[19] = 102u8;
__init[103].reasonstr[20] = 97u8;
__init[103].reasonstr[21] = 105u8;
__init[103].reasonstr[22] = 108u8;
__init[103].reasonstr[23] = 101u8;
__init[103].reasonstr[24] = 100u8;
__init[104].reason = (((66 as i32)) as u32);
__init[104].reasonstr[0] = 77u8;
__init[104].reasonstr[1] = 101u8;
__init[104].reasonstr[2] = 109u8;
__init[104].reasonstr[3] = 111u8;
__init[104].reasonstr[4] = 114u8;
__init[104].reasonstr[5] = 121u8;
__init[104].reasonstr[6] = 32u8;
__init[104].reasonstr[7] = 97u8;
__init[104].reasonstr[8] = 108u8;
__init[104].reasonstr[9] = 108u8;
__init[104].reasonstr[10] = 111u8;
__init[104].reasonstr[11] = 99u8;
__init[104].reasonstr[12] = 97u8;
__init[104].reasonstr[13] = 116u8;
__init[104].reasonstr[14] = 105u8;
__init[104].reasonstr[15] = 111u8;
__init[104].reasonstr[16] = 110u8;
__init[104].reasonstr[17] = 32u8;
__init[104].reasonstr[18] = 102u8;
__init[104].reasonstr[19] = 97u8;
__init[104].reasonstr[20] = 105u8;
__init[104].reasonstr[21] = 108u8;
__init[104].reasonstr[22] = 101u8;
__init[104].reasonstr[23] = 100u8;
__init[105].reason = (((67 as i32)) as u32);
__init[105].reasonstr[0] = 82u8;
__init[105].reasonstr[1] = 101u8;
__init[105].reasonstr[2] = 97u8;
__init[105].reasonstr[3] = 100u8;
__init[105].reasonstr[4] = 32u8;
__init[105].reasonstr[5] = 116u8;
__init[105].reasonstr[6] = 104u8;
__init[105].reasonstr[7] = 114u8;
__init[105].reasonstr[8] = 101u8;
__init[105].reasonstr[9] = 97u8;
__init[105].reasonstr[10] = 100u8;
__init[105].reasonstr[11] = 32u8;
__init[105].reasonstr[12] = 115u8;
__init[105].reasonstr[13] = 116u8;
__init[105].reasonstr[14] = 97u8;
__init[105].reasonstr[15] = 114u8;
__init[105].reasonstr[16] = 116u8;
__init[105].reasonstr[17] = 32u8;
__init[105].reasonstr[18] = 102u8;
__init[105].reasonstr[19] = 97u8;
__init[105].reasonstr[20] = 105u8;
__init[105].reasonstr[21] = 108u8;
__init[105].reasonstr[22] = 101u8;
__init[105].reasonstr[23] = 100u8;
__init[106].reason = (((68 as i32)) as u32);
__init[106].reasonstr[0] = 72u8;
__init[106].reasonstr[1] = 87u8;
__init[106].reasonstr[2] = 32u8;
__init[106].reasonstr[3] = 70u8;
__init[106].reasonstr[4] = 108u8;
__init[106].reasonstr[5] = 111u8;
__init[106].reasonstr[6] = 119u8;
__init[106].reasonstr[7] = 32u8;
__init[106].reasonstr[8] = 79u8;
__init[106].reasonstr[9] = 78u8;
__init[106].reasonstr[10] = 32u8;
__init[106].reasonstr[11] = 102u8;
__init[106].reasonstr[12] = 97u8;
__init[106].reasonstr[13] = 105u8;
__init[106].reasonstr[14] = 108u8;
__init[106].reasonstr[15] = 101u8;
__init[106].reasonstr[16] = 100u8;
__init[107].reason = (((79 as i32)) as u32);
__init[107].reasonstr[0] = 80u8;
__init[107].reasonstr[1] = 101u8;
__init[107].reasonstr[2] = 114u8;
__init[107].reasonstr[3] = 105u8;
__init[107].reasonstr[4] = 32u8;
__init[107].reasonstr[5] = 97u8;
__init[107].reasonstr[6] = 99u8;
__init[107].reasonstr[7] = 116u8;
__init[107].reasonstr[8] = 118u8;
__init[107].reasonstr[9] = 97u8;
__init[107].reasonstr[10] = 116u8;
__init[107].reasonstr[11] = 101u8;
__init[107].reasonstr[12] = 32u8;
__init[107].reasonstr[13] = 99u8;
__init[107].reasonstr[14] = 109u8;
__init[107].reasonstr[15] = 100u8;
__init[107].reasonstr[16] = 32u8;
__init[107].reasonstr[17] = 115u8;
__init[107].reasonstr[18] = 116u8;
__init[107].reasonstr[19] = 117u8;
__init[107].reasonstr[20] = 99u8;
__init[107].reasonstr[21] = 107u8;
__init[108].reason = (((94 as i32)) as u32);
__init[108].reasonstr[0] = 80u8;
__init[108].reasonstr[1] = 101u8;
__init[108].reasonstr[2] = 114u8;
__init[108].reasonstr[3] = 105u8;
__init[108].reasonstr[4] = 32u8;
__init[108].reasonstr[5] = 97u8;
__init[108].reasonstr[6] = 99u8;
__init[108].reasonstr[7] = 116u8;
__init[108].reasonstr[8] = 105u8;
__init[108].reasonstr[9] = 118u8;
__init[108].reasonstr[10] = 97u8;
__init[108].reasonstr[11] = 116u8;
__init[108].reasonstr[12] = 101u8;
__init[108].reasonstr[13] = 32u8;
__init[108].reasonstr[14] = 110u8;
__init[108].reasonstr[15] = 116u8;
__init[108].reasonstr[16] = 102u8;
__init[108].reasonstr[17] = 32u8;
__init[108].reasonstr[18] = 115u8;
__init[108].reasonstr[19] = 116u8;
__init[108].reasonstr[20] = 117u8;
__init[108].reasonstr[21] = 99u8;
__init[108].reasonstr[22] = 107u8;
__init[109].reason = (((80 as i32)) as u32);
__init[109].reasonstr[0] = 80u8;
__init[109].reasonstr[1] = 101u8;
__init[109].reasonstr[2] = 114u8;
__init[109].reasonstr[3] = 105u8;
__init[109].reasonstr[4] = 32u8;
__init[109].reasonstr[5] = 97u8;
__init[109].reasonstr[6] = 114u8;
__init[109].reasonstr[7] = 98u8;
__init[109].reasonstr[8] = 105u8;
__init[109].reasonstr[9] = 116u8;
__init[109].reasonstr[10] = 114u8;
__init[109].reasonstr[11] = 97u8;
__init[109].reasonstr[12] = 116u8;
__init[109].reasonstr[13] = 105u8;
__init[109].reasonstr[14] = 111u8;
__init[109].reasonstr[15] = 110u8;
__init[109].reasonstr[16] = 32u8;
__init[109].reasonstr[17] = 99u8;
__init[109].reasonstr[18] = 109u8;
__init[109].reasonstr[19] = 100u8;
__init[109].reasonstr[20] = 32u8;
__init[109].reasonstr[21] = 115u8;
__init[109].reasonstr[22] = 116u8;
__init[109].reasonstr[23] = 117u8;
__init[109].reasonstr[24] = 99u8;
__init[109].reasonstr[25] = 107u8;
__init[110].reason = (((81 as i32)) as u32);
__init[110].reasonstr[0] = 80u8;
__init[110].reasonstr[1] = 101u8;
__init[110].reasonstr[2] = 114u8;
__init[110].reasonstr[3] = 105u8;
__init[110].reasonstr[4] = 32u8;
__init[110].reasonstr[5] = 97u8;
__init[110].reasonstr[6] = 114u8;
__init[110].reasonstr[7] = 98u8;
__init[110].reasonstr[8] = 105u8;
__init[110].reasonstr[9] = 116u8;
__init[110].reasonstr[10] = 114u8;
__init[110].reasonstr[11] = 97u8;
__init[110].reasonstr[12] = 116u8;
__init[110].reasonstr[13] = 105u8;
__init[110].reasonstr[14] = 111u8;
__init[110].reasonstr[15] = 110u8;
__init[110].reasonstr[16] = 32u8;
__init[110].reasonstr[17] = 110u8;
__init[110].reasonstr[18] = 116u8;
__init[110].reasonstr[19] = 102u8;
__init[110].reasonstr[20] = 32u8;
__init[110].reasonstr[21] = 115u8;
__init[110].reasonstr[22] = 116u8;
__init[110].reasonstr[23] = 117u8;
__init[110].reasonstr[24] = 99u8;
__init[110].reasonstr[25] = 107u8;
__init[111].reason = (((82 as i32)) as u32);
__init[111].reasonstr[0] = 73u8;
__init[111].reasonstr[1] = 110u8;
__init[111].reasonstr[2] = 105u8;
__init[111].reasonstr[3] = 116u8;
__init[111].reasonstr[4] = 105u8;
__init[111].reasonstr[5] = 97u8;
__init[111].reasonstr[6] = 108u8;
__init[111].reasonstr[7] = 105u8;
__init[111].reasonstr[8] = 122u8;
__init[111].reasonstr[9] = 97u8;
__init[111].reasonstr[10] = 116u8;
__init[111].reasonstr[11] = 105u8;
__init[111].reasonstr[12] = 111u8;
__init[111].reasonstr[13] = 110u8;
__init[111].reasonstr[14] = 32u8;
__init[111].reasonstr[15] = 70u8;
__init[111].reasonstr[16] = 97u8;
__init[111].reasonstr[17] = 105u8;
__init[111].reasonstr[18] = 108u8;
__init[111].reasonstr[19] = 101u8;
__init[111].reasonstr[20] = 100u8;
__init[112].reason = (((86 as i32)) as u32);
__init[112].reasonstr[0] = 81u8;
__init[112].reasonstr[1] = 50u8;
__init[112].reasonstr[2] = 83u8;
__init[112].reasonstr[3] = 80u8;
__init[112].reasonstr[4] = 73u8;
__init[112].reasonstr[5] = 32u8;
__init[112].reasonstr[6] = 73u8;
__init[112].reasonstr[7] = 110u8;
__init[112].reasonstr[8] = 105u8;
__init[112].reasonstr[9] = 116u8;
__init[112].reasonstr[10] = 32u8;
__init[112].reasonstr[11] = 115u8;
__init[112].reasonstr[12] = 116u8;
__init[112].reasonstr[13] = 117u8;
__init[112].reasonstr[14] = 99u8;
__init[112].reasonstr[15] = 107u8;
__init[113].reason = (((87 as i32)) as u32);
__init[113].reasonstr[0] = 81u8;
__init[113].reasonstr[1] = 50u8;
__init[113].reasonstr[2] = 83u8;
__init[113].reasonstr[3] = 80u8;
__init[113].reasonstr[4] = 73u8;
__init[113].reasonstr[5] = 32u8;
__init[113].reasonstr[6] = 73u8;
__init[113].reasonstr[7] = 110u8;
__init[113].reasonstr[8] = 105u8;
__init[113].reasonstr[9] = 116u8;
__init[113].reasonstr[10] = 32u8;
__init[113].reasonstr[11] = 70u8;
__init[113].reasonstr[12] = 97u8;
__init[113].reasonstr[13] = 105u8;
__init[113].reasonstr[14] = 108u8;
__init[113].reasonstr[15] = 101u8;
__init[113].reasonstr[16] = 100u8;
__init[114].reason = (((88 as i32)) as u32);
__init[114].reasonstr[0] = 85u8;
__init[114].reasonstr[1] = 119u8;
__init[114].reasonstr[2] = 98u8;
__init[114].reasonstr[3] = 32u8;
__init[114].reasonstr[4] = 84u8;
__init[114].reasonstr[5] = 76u8;
__init[114].reasonstr[6] = 86u8;
__init[114].reasonstr[7] = 47u8;
__init[114].reasonstr[8] = 78u8;
__init[114].reasonstr[9] = 86u8;
__init[114].reasonstr[10] = 77u8;
__init[114].reasonstr[11] = 32u8;
__init[114].reasonstr[12] = 100u8;
__init[114].reasonstr[13] = 111u8;
__init[114].reasonstr[14] = 119u8;
__init[114].reasonstr[15] = 110u8;
__init[114].reasonstr[16] = 108u8;
__init[114].reasonstr[17] = 111u8;
__init[114].reasonstr[18] = 97u8;
__init[114].reasonstr[19] = 100u8;
__init[114].reasonstr[20] = 32u8;
__init[114].reasonstr[21] = 102u8;
__init[114].reasonstr[22] = 97u8;
__init[114].reasonstr[23] = 105u8;
__init[114].reasonstr[24] = 108u8;
__init[114].reasonstr[25] = 101u8;
__init[114].reasonstr[26] = 100u8;
__init[115].reason = (((255 as i32)) as u32);
__init[115].reasonstr[0] = 81u8;
__init[115].reasonstr[1] = 50u8;
__init[115].reasonstr[2] = 83u8;
__init[115].reasonstr[3] = 80u8;
__init[115].reasonstr[4] = 73u8;
__init[115].reasonstr[5] = 32u8;
__init[115].reasonstr[6] = 114u8;
__init[115].reasonstr[7] = 101u8;
__init[115].reasonstr[8] = 97u8;
__init[115].reasonstr[9] = 115u8;
__init[115].reasonstr[10] = 111u8;
__init[115].reasonstr[11] = 110u8;
__init[115].reasonstr[12] = 32u8;
__init[115].reasonstr[13] = 68u8;
__init[115].reasonstr[14] = 101u8;
__init[115].reasonstr[15] = 102u8;
__init[115].reasonstr[16] = 97u8;
__init[115].reasonstr[17] = 117u8;
__init[115].reasonstr[18] = 108u8;
__init[115].reasonstr[19] = 116u8;
__init } };
    pub static mut uwbPriReasonMap: [UwbPrimaryReasonMap; 24] = unsafe { { let mut __init: [UwbPrimaryReasonMap; 24] = core::mem::zeroed();
__init[0].reason = (0 as u32);
__init[0].reasonstr[0] = 73u8;
__init[0].reasonstr[1] = 110u8;
__init[0].reasonstr[2] = 118u8;
__init[0].reasonstr[3] = 97u8;
__init[0].reasonstr[4] = 108u8;
__init[0].reasonstr[5] = 105u8;
__init[0].reasonstr[6] = 100u8;
__init[0].reasonstr[7] = 32u8;
__init[0].reasonstr[8] = 114u8;
__init[0].reasonstr[9] = 101u8;
__init[0].reasonstr[10] = 97u8;
__init[0].reasonstr[11] = 115u8;
__init[0].reasonstr[12] = 111u8;
__init[0].reasonstr[13] = 110u8;
__init[1].reason = (((1 as i32)) as u32);
__init[1].reasonstr[0] = 80u8;
__init[1].reasonstr[1] = 101u8;
__init[1].reasonstr[2] = 114u8;
__init[1].reasonstr[3] = 105u8;
__init[1].reasonstr[4] = 32u8;
__init[1].reasonstr[5] = 83u8;
__init[1].reasonstr[6] = 79u8;
__init[1].reasonstr[7] = 67u8;
__init[1].reasonstr[8] = 32u8;
__init[1].reasonstr[9] = 99u8;
__init[1].reasonstr[10] = 114u8;
__init[1].reasonstr[11] = 97u8;
__init[1].reasonstr[12] = 115u8;
__init[1].reasonstr[13] = 104u8;
__init[1].reasonstr[14] = 101u8;
__init[1].reasonstr[15] = 100u8;
__init[2].reason = (((193 as i32)) as u32);
__init[2].reasonstr[0] = 85u8;
__init[2].reasonstr[1] = 87u8;
__init[2].reasonstr[2] = 66u8;
__init[2].reasonstr[3] = 32u8;
__init[2].reasonstr[4] = 83u8;
__init[2].reasonstr[5] = 79u8;
__init[2].reasonstr[6] = 67u8;
__init[2].reasonstr[7] = 32u8;
__init[2].reasonstr[8] = 99u8;
__init[2].reasonstr[9] = 114u8;
__init[2].reasonstr[10] = 97u8;
__init[2].reasonstr[11] = 115u8;
__init[2].reasonstr[12] = 104u8;
__init[2].reasonstr[13] = 101u8;
__init[2].reasonstr[14] = 100u8;
__init[3].reason = (((2 as i32)) as u32);
__init[3].reasonstr[0] = 80u8;
__init[3].reasonstr[1] = 101u8;
__init[3].reasonstr[2] = 114u8;
__init[3].reasonstr[3] = 105u8;
__init[3].reasonstr[4] = 32u8;
__init[3].reasonstr[5] = 83u8;
__init[3].reasonstr[6] = 79u8;
__init[3].reasonstr[7] = 67u8;
__init[3].reasonstr[8] = 32u8;
__init[3].reasonstr[9] = 99u8;
__init[3].reasonstr[10] = 114u8;
__init[3].reasonstr[11] = 97u8;
__init[3].reasonstr[12] = 115u8;
__init[3].reasonstr[13] = 104u8;
__init[3].reasonstr[14] = 101u8;
__init[3].reasonstr[15] = 100u8;
__init[3].reasonstr[16] = 32u8;
__init[3].reasonstr[17] = 119u8;
__init[3].reasonstr[18] = 105u8;
__init[3].reasonstr[19] = 116u8;
__init[3].reasonstr[20] = 104u8;
__init[3].reasonstr[21] = 32u8;
__init[3].reasonstr[22] = 100u8;
__init[3].reasonstr[23] = 105u8;
__init[3].reasonstr[24] = 97u8;
__init[3].reasonstr[25] = 103u8;
__init[3].reasonstr[26] = 32u8;
__init[3].reasonstr[27] = 105u8;
__init[3].reasonstr[28] = 110u8;
__init[3].reasonstr[29] = 105u8;
__init[3].reasonstr[30] = 116u8;
__init[3].reasonstr[31] = 105u8;
__init[3].reasonstr[32] = 97u8;
__init[3].reasonstr[33] = 116u8;
__init[3].reasonstr[34] = 101u8;
__init[3].reasonstr[35] = 100u8;
__init[3].reasonstr[36] = 32u8;
__init[3].reasonstr[37] = 83u8;
__init[3].reasonstr[38] = 83u8;
__init[3].reasonstr[39] = 82u8;
__init[4].reason = (((194 as i32)) as u32);
__init[4].reasonstr[0] = 85u8;
__init[4].reasonstr[1] = 87u8;
__init[4].reasonstr[2] = 66u8;
__init[4].reasonstr[3] = 32u8;
__init[4].reasonstr[4] = 83u8;
__init[4].reasonstr[5] = 79u8;
__init[4].reasonstr[6] = 67u8;
__init[4].reasonstr[7] = 32u8;
__init[4].reasonstr[8] = 99u8;
__init[4].reasonstr[9] = 114u8;
__init[4].reasonstr[10] = 97u8;
__init[4].reasonstr[11] = 115u8;
__init[4].reasonstr[12] = 104u8;
__init[4].reasonstr[13] = 101u8;
__init[4].reasonstr[14] = 100u8;
__init[4].reasonstr[15] = 32u8;
__init[4].reasonstr[16] = 119u8;
__init[4].reasonstr[17] = 105u8;
__init[4].reasonstr[18] = 116u8;
__init[4].reasonstr[19] = 104u8;
__init[4].reasonstr[20] = 32u8;
__init[4].reasonstr[21] = 100u8;
__init[4].reasonstr[22] = 105u8;
__init[4].reasonstr[23] = 97u8;
__init[4].reasonstr[24] = 103u8;
__init[4].reasonstr[25] = 32u8;
__init[4].reasonstr[26] = 105u8;
__init[4].reasonstr[27] = 110u8;
__init[4].reasonstr[28] = 105u8;
__init[4].reasonstr[29] = 116u8;
__init[4].reasonstr[30] = 105u8;
__init[4].reasonstr[31] = 97u8;
__init[4].reasonstr[32] = 116u8;
__init[4].reasonstr[33] = 101u8;
__init[4].reasonstr[34] = 100u8;
__init[4].reasonstr[35] = 32u8;
__init[4].reasonstr[36] = 83u8;
__init[4].reasonstr[37] = 83u8;
__init[4].reasonstr[38] = 82u8;
__init[5].reason = (((3 as i32)) as u32);
__init[5].reasonstr[0] = 73u8;
__init[5].reasonstr[1] = 110u8;
__init[5].reasonstr[2] = 105u8;
__init[5].reasonstr[3] = 116u8;
__init[5].reasonstr[4] = 32u8;
__init[5].reasonstr[5] = 102u8;
__init[5].reasonstr[6] = 97u8;
__init[5].reasonstr[7] = 105u8;
__init[5].reasonstr[8] = 108u8;
__init[5].reasonstr[9] = 101u8;
__init[5].reasonstr[10] = 100u8;
__init[6].reason = (((4 as i32)) as u32);
__init[6].reasonstr[0] = 67u8;
__init[6].reasonstr[1] = 108u8;
__init[6].reasonstr[2] = 111u8;
__init[6].reasonstr[3] = 115u8;
__init[6].reasonstr[4] = 101u8;
__init[6].reasonstr[5] = 32u8;
__init[6].reasonstr[6] = 114u8;
__init[6].reasonstr[7] = 101u8;
__init[6].reasonstr[8] = 99u8;
__init[6].reasonstr[9] = 101u8;
__init[6].reasonstr[10] = 105u8;
__init[6].reasonstr[11] = 118u8;
__init[6].reasonstr[12] = 101u8;
__init[6].reasonstr[13] = 100u8;
__init[6].reasonstr[14] = 32u8;
__init[6].reasonstr[15] = 102u8;
__init[6].reasonstr[16] = 114u8;
__init[6].reasonstr[17] = 111u8;
__init[6].reasonstr[18] = 109u8;
__init[6].reasonstr[19] = 32u8;
__init[6].reasonstr[20] = 115u8;
__init[6].reasonstr[21] = 116u8;
__init[6].reasonstr[22] = 97u8;
__init[6].reasonstr[23] = 99u8;
__init[6].reasonstr[24] = 107u8;
__init[6].reasonstr[25] = 32u8;
__init[6].reasonstr[26] = 100u8;
__init[6].reasonstr[27] = 117u8;
__init[6].reasonstr[28] = 114u8;
__init[6].reasonstr[29] = 105u8;
__init[6].reasonstr[30] = 110u8;
__init[6].reasonstr[31] = 103u8;
__init[6].reasonstr[32] = 32u8;
__init[6].reasonstr[33] = 83u8;
__init[6].reasonstr[34] = 79u8;
__init[6].reasonstr[35] = 67u8;
__init[6].reasonstr[36] = 32u8;
__init[6].reasonstr[37] = 105u8;
__init[6].reasonstr[38] = 110u8;
__init[6].reasonstr[39] = 105u8;
__init[6].reasonstr[40] = 116u8;
__init[7].reason = (((5 as i32)) as u32);
__init[7].reasonstr[0] = 69u8;
__init[7].reasonstr[1] = 114u8;
__init[7].reasonstr[2] = 114u8;
__init[7].reasonstr[3] = 111u8;
__init[7].reasonstr[4] = 114u8;
__init[7].reasonstr[5] = 32u8;
__init[7].reasonstr[6] = 114u8;
__init[7].reasonstr[7] = 101u8;
__init[7].reasonstr[8] = 97u8;
__init[7].reasonstr[9] = 100u8;
__init[7].reasonstr[10] = 105u8;
__init[7].reasonstr[11] = 110u8;
__init[7].reasonstr[12] = 103u8;
__init[7].reasonstr[13] = 32u8;
__init[7].reasonstr[14] = 100u8;
__init[7].reasonstr[15] = 97u8;
__init[7].reasonstr[16] = 116u8;
__init[7].reasonstr[17] = 97u8;
__init[7].reasonstr[18] = 32u8;
__init[7].reasonstr[19] = 102u8;
__init[7].reasonstr[20] = 114u8;
__init[7].reasonstr[21] = 111u8;
__init[7].reasonstr[22] = 109u8;
__init[7].reasonstr[23] = 32u8;
__init[7].reasonstr[24] = 81u8;
__init[7].reasonstr[25] = 50u8;
__init[7].reasonstr[26] = 83u8;
__init[7].reasonstr[27] = 80u8;
__init[7].reasonstr[28] = 73u8;
__init[8].reason = (((6 as i32)) as u32);
__init[8].reasonstr[0] = 70u8;
__init[8].reasonstr[1] = 97u8;
__init[8].reasonstr[2] = 105u8;
__init[8].reasonstr[3] = 108u8;
__init[8].reasonstr[4] = 101u8;
__init[8].reasonstr[5] = 100u8;
__init[8].reasonstr[6] = 32u8;
__init[8].reasonstr[7] = 116u8;
__init[8].reasonstr[8] = 111u8;
__init[8].reasonstr[9] = 32u8;
__init[8].reasonstr[10] = 119u8;
__init[8].reasonstr[11] = 114u8;
__init[8].reasonstr[12] = 105u8;
__init[8].reasonstr[13] = 116u8;
__init[8].reasonstr[14] = 101u8;
__init[8].reasonstr[15] = 32u8;
__init[8].reasonstr[16] = 115u8;
__init[8].reasonstr[17] = 112u8;
__init[8].reasonstr[18] = 101u8;
__init[8].reasonstr[19] = 99u8;
__init[8].reasonstr[20] = 105u8;
__init[8].reasonstr[21] = 97u8;
__init[8].reasonstr[22] = 108u8;
__init[8].reasonstr[23] = 32u8;
__init[8].reasonstr[24] = 98u8;
__init[8].reasonstr[25] = 121u8;
__init[8].reasonstr[26] = 116u8;
__init[8].reasonstr[27] = 101u8;
__init[8].reasonstr[28] = 115u8;
__init[8].reasonstr[29] = 32u8;
__init[8].reasonstr[30] = 116u8;
__init[8].reasonstr[31] = 111u8;
__init[8].reasonstr[32] = 32u8;
__init[8].reasonstr[33] = 99u8;
__init[8].reasonstr[34] = 114u8;
__init[8].reasonstr[35] = 97u8;
__init[8].reasonstr[36] = 115u8;
__init[8].reasonstr[37] = 104u8;
__init[8].reasonstr[38] = 32u8;
__init[8].reasonstr[39] = 83u8;
__init[8].reasonstr[40] = 79u8;
__init[8].reasonstr[41] = 67u8;
__init[9].reason = (((7 as i32)) as u32);
__init[9].reasonstr[0] = 82u8;
__init[9].reasonstr[1] = 120u8;
__init[9].reasonstr[2] = 32u8;
__init[9].reasonstr[3] = 84u8;
__init[9].reasonstr[4] = 104u8;
__init[9].reasonstr[5] = 114u8;
__init[9].reasonstr[6] = 101u8;
__init[9].reasonstr[7] = 97u8;
__init[9].reasonstr[8] = 100u8;
__init[9].reasonstr[9] = 32u8;
__init[9].reasonstr[10] = 83u8;
__init[9].reasonstr[11] = 116u8;
__init[9].reasonstr[12] = 117u8;
__init[9].reasonstr[13] = 99u8;
__init[9].reasonstr[14] = 107u8;
__init[10].reason = (((8 as i32)) as u32);
__init[10].reasonstr[0] = 83u8;
__init[10].reasonstr[1] = 83u8;
__init[10].reasonstr[2] = 82u8;
__init[10].reasonstr[3] = 32u8;
__init[10].reasonstr[4] = 100u8;
__init[10].reasonstr[5] = 117u8;
__init[10].reasonstr[6] = 101u8;
__init[10].reasonstr[7] = 32u8;
__init[10].reasonstr[8] = 116u8;
__init[10].reasonstr[9] = 111u8;
__init[10].reasonstr[10] = 32u8;
__init[10].reasonstr[11] = 99u8;
__init[10].reasonstr[12] = 111u8;
__init[10].reasonstr[13] = 109u8;
__init[10].reasonstr[14] = 109u8;
__init[10].reasonstr[15] = 97u8;
__init[10].reasonstr[16] = 110u8;
__init[10].reasonstr[17] = 100u8;
__init[10].reasonstr[18] = 32u8;
__init[10].reasonstr[19] = 116u8;
__init[10].reasonstr[20] = 105u8;
__init[10].reasonstr[21] = 109u8;
__init[10].reasonstr[22] = 101u8;
__init[10].reasonstr[23] = 100u8;
__init[10].reasonstr[24] = 32u8;
__init[10].reasonstr[25] = 111u8;
__init[10].reasonstr[26] = 117u8;
__init[10].reasonstr[27] = 116u8;
__init[11].reason = (((11 as i32)) as u32);
__init[11].reasonstr[0] = 76u8;
__init[11].reasonstr[1] = 97u8;
__init[11].reasonstr[2] = 114u8;
__init[11].reasonstr[3] = 103u8;
__init[11].reasonstr[4] = 101u8;
__init[11].reasonstr[5] = 32u8;
__init[11].reasonstr[6] = 112u8;
__init[11].reasonstr[7] = 97u8;
__init[11].reasonstr[8] = 99u8;
__init[11].reasonstr[9] = 107u8;
__init[11].reasonstr[10] = 101u8;
__init[11].reasonstr[11] = 116u8;
__init[11].reasonstr[12] = 32u8;
__init[11].reasonstr[13] = 114u8;
__init[11].reasonstr[14] = 101u8;
__init[11].reasonstr[15] = 99u8;
__init[11].reasonstr[16] = 101u8;
__init[11].reasonstr[17] = 105u8;
__init[11].reasonstr[18] = 118u8;
__init[11].reasonstr[19] = 101u8;
__init[11].reasonstr[20] = 100u8;
__init[11].reasonstr[21] = 32u8;
__init[11].reasonstr[22] = 102u8;
__init[11].reasonstr[23] = 114u8;
__init[11].reasonstr[24] = 111u8;
__init[11].reasonstr[25] = 109u8;
__init[11].reasonstr[26] = 32u8;
__init[11].reasonstr[27] = 83u8;
__init[11].reasonstr[28] = 79u8;
__init[11].reasonstr[29] = 67u8;
__init[12].reason = (((12 as i32)) as u32);
__init[12].reasonstr[0] = 85u8;
__init[12].reasonstr[1] = 110u8;
__init[12].reasonstr[2] = 97u8;
__init[12].reasonstr[3] = 98u8;
__init[12].reasonstr[4] = 108u8;
__init[12].reasonstr[5] = 101u8;
__init[12].reasonstr[6] = 32u8;
__init[12].reasonstr[7] = 116u8;
__init[12].reasonstr[8] = 111u8;
__init[12].reasonstr[9] = 32u8;
__init[12].reasonstr[10] = 119u8;
__init[12].reasonstr[11] = 97u8;
__init[12].reasonstr[12] = 107u8;
__init[12].reasonstr[13] = 101u8;
__init[12].reasonstr[14] = 32u8;
__init[12].reasonstr[15] = 83u8;
__init[12].reasonstr[16] = 79u8;
__init[12].reasonstr[17] = 67u8;
__init[13].reason = (((13 as i32)) as u32);
__init[13].reasonstr[0] = 67u8;
__init[13].reasonstr[1] = 111u8;
__init[13].reasonstr[2] = 109u8;
__init[13].reasonstr[3] = 109u8;
__init[13].reasonstr[4] = 97u8;
__init[13].reasonstr[5] = 110u8;
__init[13].reasonstr[6] = 100u8;
__init[13].reasonstr[7] = 32u8;
__init[13].reasonstr[8] = 116u8;
__init[13].reasonstr[9] = 105u8;
__init[13].reasonstr[10] = 109u8;
__init[13].reasonstr[11] = 101u8;
__init[13].reasonstr[12] = 100u8;
__init[13].reasonstr[13] = 111u8;
__init[13].reasonstr[14] = 117u8;
__init[13].reasonstr[15] = 116u8;
__init[13].reasonstr[16] = 32u8;
__init[13].reasonstr[17] = 97u8;
__init[13].reasonstr[18] = 110u8;
__init[13].reasonstr[19] = 100u8;
__init[13].reasonstr[20] = 32u8;
__init[13].reasonstr[21] = 83u8;
__init[13].reasonstr[22] = 79u8;
__init[13].reasonstr[23] = 67u8;
__init[13].reasonstr[24] = 32u8;
__init[13].reasonstr[25] = 99u8;
__init[13].reasonstr[26] = 114u8;
__init[13].reasonstr[27] = 97u8;
__init[13].reasonstr[28] = 115u8;
__init[13].reasonstr[29] = 104u8;
__init[13].reasonstr[30] = 32u8;
__init[13].reasonstr[31] = 119u8;
__init[13].reasonstr[32] = 97u8;
__init[13].reasonstr[33] = 105u8;
__init[13].reasonstr[34] = 116u8;
__init[13].reasonstr[35] = 32u8;
__init[13].reasonstr[36] = 116u8;
__init[13].reasonstr[37] = 105u8;
__init[13].reasonstr[38] = 109u8;
__init[13].reasonstr[39] = 101u8;
__init[13].reasonstr[40] = 111u8;
__init[13].reasonstr[41] = 117u8;
__init[13].reasonstr[42] = 116u8;
__init[14].reason = (((15 as i32)) as u32);
__init[14].reasonstr[0] = 73u8;
__init[14].reasonstr[1] = 110u8;
__init[14].reasonstr[2] = 118u8;
__init[14].reasonstr[3] = 97u8;
__init[14].reasonstr[4] = 108u8;
__init[14].reasonstr[5] = 105u8;
__init[14].reasonstr[6] = 100u8;
__init[14].reasonstr[7] = 32u8;
__init[14].reasonstr[8] = 98u8;
__init[14].reasonstr[9] = 121u8;
__init[14].reasonstr[10] = 116u8;
__init[14].reasonstr[11] = 101u8;
__init[14].reasonstr[12] = 115u8;
__init[14].reasonstr[13] = 32u8;
__init[14].reasonstr[14] = 114u8;
__init[14].reasonstr[15] = 101u8;
__init[14].reasonstr[16] = 99u8;
__init[14].reasonstr[17] = 101u8;
__init[14].reasonstr[18] = 105u8;
__init[14].reasonstr[19] = 118u8;
__init[14].reasonstr[20] = 101u8;
__init[14].reasonstr[21] = 100u8;
__init[14].reasonstr[22] = 32u8;
__init[14].reasonstr[23] = 97u8;
__init[14].reasonstr[24] = 110u8;
__init[14].reasonstr[25] = 100u8;
__init[14].reasonstr[26] = 32u8;
__init[14].reasonstr[27] = 83u8;
__init[14].reasonstr[28] = 79u8;
__init[14].reasonstr[29] = 67u8;
__init[14].reasonstr[30] = 32u8;
__init[14].reasonstr[31] = 99u8;
__init[14].reasonstr[32] = 114u8;
__init[14].reasonstr[33] = 97u8;
__init[14].reasonstr[34] = 115u8;
__init[14].reasonstr[35] = 104u8;
__init[14].reasonstr[36] = 32u8;
__init[14].reasonstr[37] = 119u8;
__init[14].reasonstr[38] = 97u8;
__init[14].reasonstr[39] = 105u8;
__init[14].reasonstr[40] = 116u8;
__init[14].reasonstr[41] = 32u8;
__init[14].reasonstr[42] = 116u8;
__init[14].reasonstr[43] = 105u8;
__init[14].reasonstr[44] = 109u8;
__init[14].reasonstr[45] = 101u8;
__init[14].reasonstr[46] = 111u8;
__init[14].reasonstr[47] = 117u8;
__init[14].reasonstr[48] = 116u8;
__init[15].reason = (((16 as i32)) as u32);
__init[15].reasonstr[0] = 83u8;
__init[15].reasonstr[1] = 79u8;
__init[15].reasonstr[2] = 67u8;
__init[15].reasonstr[3] = 32u8;
__init[15].reasonstr[4] = 87u8;
__init[15].reasonstr[5] = 97u8;
__init[15].reasonstr[6] = 107u8;
__init[15].reasonstr[7] = 101u8;
__init[15].reasonstr[8] = 117u8;
__init[15].reasonstr[9] = 112u8;
__init[15].reasonstr[10] = 32u8;
__init[15].reasonstr[11] = 102u8;
__init[15].reasonstr[12] = 97u8;
__init[15].reasonstr[13] = 105u8;
__init[15].reasonstr[14] = 108u8;
__init[15].reasonstr[15] = 101u8;
__init[15].reasonstr[16] = 100u8;
__init[15].reasonstr[17] = 32u8;
__init[15].reasonstr[18] = 97u8;
__init[15].reasonstr[19] = 110u8;
__init[15].reasonstr[20] = 100u8;
__init[15].reasonstr[21] = 32u8;
__init[15].reasonstr[22] = 83u8;
__init[15].reasonstr[23] = 79u8;
__init[15].reasonstr[24] = 67u8;
__init[15].reasonstr[25] = 32u8;
__init[15].reasonstr[26] = 99u8;
__init[15].reasonstr[27] = 114u8;
__init[15].reasonstr[28] = 97u8;
__init[15].reasonstr[29] = 115u8;
__init[15].reasonstr[30] = 104u8;
__init[15].reasonstr[31] = 32u8;
__init[15].reasonstr[32] = 119u8;
__init[15].reasonstr[33] = 97u8;
__init[15].reasonstr[34] = 105u8;
__init[15].reasonstr[35] = 116u8;
__init[15].reasonstr[36] = 32u8;
__init[15].reasonstr[37] = 116u8;
__init[15].reasonstr[38] = 105u8;
__init[15].reasonstr[39] = 109u8;
__init[15].reasonstr[40] = 101u8;
__init[15].reasonstr[41] = 111u8;
__init[15].reasonstr[42] = 117u8;
__init[15].reasonstr[43] = 116u8;
__init[16].reason = (((17 as i32)) as u32);
__init[16].reasonstr[0] = 83u8;
__init[16].reasonstr[1] = 79u8;
__init[16].reasonstr[2] = 67u8;
__init[16].reasonstr[3] = 32u8;
__init[16].reasonstr[4] = 99u8;
__init[16].reasonstr[5] = 114u8;
__init[16].reasonstr[6] = 97u8;
__init[16].reasonstr[7] = 115u8;
__init[16].reasonstr[8] = 104u8;
__init[16].reasonstr[9] = 101u8;
__init[16].reasonstr[10] = 100u8;
__init[16].reasonstr[11] = 32u8;
__init[16].reasonstr[12] = 119u8;
__init[16].reasonstr[13] = 105u8;
__init[16].reasonstr[14] = 116u8;
__init[16].reasonstr[15] = 104u8;
__init[16].reasonstr[16] = 32u8;
__init[16].reasonstr[17] = 100u8;
__init[16].reasonstr[18] = 105u8;
__init[16].reasonstr[19] = 97u8;
__init[16].reasonstr[20] = 103u8;
__init[16].reasonstr[21] = 32u8;
__init[16].reasonstr[22] = 105u8;
__init[16].reasonstr[23] = 110u8;
__init[16].reasonstr[24] = 105u8;
__init[16].reasonstr[25] = 116u8;
__init[16].reasonstr[26] = 105u8;
__init[16].reasonstr[27] = 97u8;
__init[16].reasonstr[28] = 116u8;
__init[16].reasonstr[29] = 101u8;
__init[16].reasonstr[30] = 100u8;
__init[16].reasonstr[31] = 32u8;
__init[16].reasonstr[32] = 83u8;
__init[16].reasonstr[33] = 83u8;
__init[16].reasonstr[34] = 82u8;
__init[16].reasonstr[35] = 32u8;
__init[16].reasonstr[36] = 97u8;
__init[16].reasonstr[37] = 110u8;
__init[16].reasonstr[38] = 100u8;
__init[16].reasonstr[39] = 32u8;
__init[16].reasonstr[40] = 83u8;
__init[16].reasonstr[41] = 79u8;
__init[16].reasonstr[42] = 67u8;
__init[16].reasonstr[43] = 32u8;
__init[16].reasonstr[44] = 119u8;
__init[16].reasonstr[45] = 97u8;
__init[16].reasonstr[46] = 105u8;
__init[16].reasonstr[47] = 116u8;
__init[16].reasonstr[48] = 32u8;
__init[16].reasonstr[49] = 116u8;
__init[16].reasonstr[50] = 105u8;
__init[16].reasonstr[51] = 109u8;
__init[16].reasonstr[52] = 101u8;
__init[16].reasonstr[53] = 111u8;
__init[16].reasonstr[54] = 117u8;
__init[16].reasonstr[55] = 116u8;
__init[17].reason = (((18 as i32)) as u32);
__init[17].reasonstr[0] = 73u8;
__init[17].reasonstr[1] = 110u8;
__init[17].reasonstr[2] = 118u8;
__init[17].reasonstr[3] = 97u8;
__init[17].reasonstr[4] = 108u8;
__init[17].reasonstr[5] = 105u8;
__init[17].reasonstr[6] = 100u8;
__init[17].reasonstr[7] = 32u8;
__init[17].reasonstr[8] = 82u8;
__init[17].reasonstr[9] = 101u8;
__init[17].reasonstr[10] = 97u8;
__init[17].reasonstr[11] = 115u8;
__init[17].reasonstr[12] = 111u8;
__init[17].reasonstr[13] = 110u8;
__init[17].reasonstr[14] = 32u8;
__init[17].reasonstr[15] = 97u8;
__init[17].reasonstr[16] = 110u8;
__init[17].reasonstr[17] = 100u8;
__init[17].reasonstr[18] = 32u8;
__init[17].reasonstr[19] = 83u8;
__init[17].reasonstr[20] = 79u8;
__init[17].reasonstr[21] = 67u8;
__init[17].reasonstr[22] = 32u8;
__init[17].reasonstr[23] = 99u8;
__init[17].reasonstr[24] = 114u8;
__init[17].reasonstr[25] = 97u8;
__init[17].reasonstr[26] = 115u8;
__init[17].reasonstr[27] = 104u8;
__init[17].reasonstr[28] = 32u8;
__init[17].reasonstr[29] = 119u8;
__init[17].reasonstr[30] = 97u8;
__init[17].reasonstr[31] = 105u8;
__init[17].reasonstr[32] = 116u8;
__init[17].reasonstr[33] = 32u8;
__init[17].reasonstr[34] = 116u8;
__init[17].reasonstr[35] = 105u8;
__init[17].reasonstr[36] = 109u8;
__init[17].reasonstr[37] = 101u8;
__init[17].reasonstr[38] = 111u8;
__init[17].reasonstr[39] = 117u8;
__init[17].reasonstr[40] = 116u8;
__init[18].reason = (((19 as i32)) as u32);
__init[18].reasonstr[0] = 83u8;
__init[18].reasonstr[1] = 79u8;
__init[18].reasonstr[2] = 67u8;
__init[18].reasonstr[3] = 32u8;
__init[18].reasonstr[4] = 68u8;
__init[18].reasonstr[5] = 101u8;
__init[18].reasonstr[6] = 105u8;
__init[18].reasonstr[7] = 110u8;
__init[18].reasonstr[8] = 105u8;
__init[18].reasonstr[9] = 116u8;
__init[18].reasonstr[10] = 32u8;
__init[18].reasonstr[11] = 83u8;
__init[18].reasonstr[12] = 116u8;
__init[18].reasonstr[13] = 117u8;
__init[18].reasonstr[14] = 99u8;
__init[18].reasonstr[15] = 107u8;
__init[19].reason = (((20 as i32)) as u32);
__init[19].reasonstr[0] = 83u8;
__init[19].reasonstr[1] = 83u8;
__init[19].reasonstr[2] = 82u8;
__init[19].reasonstr[3] = 32u8;
__init[19].reasonstr[4] = 100u8;
__init[19].reasonstr[5] = 117u8;
__init[19].reasonstr[6] = 101u8;
__init[19].reasonstr[7] = 32u8;
__init[19].reasonstr[8] = 116u8;
__init[19].reasonstr[9] = 111u8;
__init[19].reasonstr[10] = 32u8;
__init[19].reasonstr[11] = 105u8;
__init[19].reasonstr[12] = 110u8;
__init[19].reasonstr[13] = 116u8;
__init[19].reasonstr[14] = 101u8;
__init[19].reasonstr[15] = 114u8;
__init[19].reasonstr[16] = 110u8;
__init[19].reasonstr[17] = 97u8;
__init[19].reasonstr[18] = 108u8;
__init[19].reasonstr[19] = 32u8;
__init[19].reasonstr[20] = 67u8;
__init[19].reasonstr[21] = 111u8;
__init[19].reasonstr[22] = 109u8;
__init[19].reasonstr[23] = 109u8;
__init[19].reasonstr[24] = 97u8;
__init[19].reasonstr[25] = 110u8;
__init[19].reasonstr[26] = 100u8;
__init[19].reasonstr[27] = 32u8;
__init[19].reasonstr[28] = 116u8;
__init[19].reasonstr[29] = 105u8;
__init[19].reasonstr[30] = 109u8;
__init[19].reasonstr[31] = 101u8;
__init[19].reasonstr[32] = 111u8;
__init[19].reasonstr[33] = 117u8;
__init[19].reasonstr[34] = 116u8;
__init[20].reason = (((21 as i32)) as u32);
__init[20].reasonstr[0] = 70u8;
__init[20].reasonstr[1] = 97u8;
__init[20].reasonstr[2] = 105u8;
__init[20].reasonstr[3] = 108u8;
__init[20].reasonstr[4] = 101u8;
__init[20].reasonstr[5] = 100u8;
__init[20].reasonstr[6] = 32u8;
__init[20].reasonstr[7] = 116u8;
__init[20].reasonstr[8] = 111u8;
__init[20].reasonstr[9] = 32u8;
__init[20].reasonstr[10] = 115u8;
__init[20].reasonstr[11] = 101u8;
__init[20].reasonstr[12] = 110u8;
__init[20].reasonstr[13] = 100u8;
__init[20].reasonstr[14] = 32u8;
__init[20].reasonstr[15] = 105u8;
__init[20].reasonstr[16] = 110u8;
__init[20].reasonstr[17] = 116u8;
__init[20].reasonstr[18] = 101u8;
__init[20].reasonstr[19] = 114u8;
__init[20].reasonstr[20] = 110u8;
__init[20].reasonstr[21] = 97u8;
__init[20].reasonstr[22] = 108u8;
__init[20].reasonstr[23] = 32u8;
__init[20].reasonstr[24] = 99u8;
__init[20].reasonstr[25] = 111u8;
__init[20].reasonstr[26] = 109u8;
__init[20].reasonstr[27] = 109u8;
__init[20].reasonstr[28] = 97u8;
__init[20].reasonstr[29] = 110u8;
__init[20].reasonstr[30] = 100u8;
__init[21].reason = (((22 as i32)) as u32);
__init[21].reasonstr[0] = 70u8;
__init[21].reasonstr[1] = 97u8;
__init[21].reasonstr[2] = 105u8;
__init[21].reasonstr[3] = 108u8;
__init[21].reasonstr[4] = 101u8;
__init[21].reasonstr[5] = 100u8;
__init[21].reasonstr[6] = 32u8;
__init[21].reasonstr[7] = 116u8;
__init[21].reasonstr[8] = 111u8;
__init[21].reasonstr[9] = 32u8;
__init[21].reasonstr[10] = 114u8;
__init[21].reasonstr[11] = 101u8;
__init[21].reasonstr[12] = 99u8;
__init[21].reasonstr[13] = 101u8;
__init[21].reasonstr[14] = 105u8;
__init[21].reasonstr[15] = 118u8;
__init[21].reasonstr[16] = 101u8;
__init[21].reasonstr[17] = 32u8;
__init[21].reasonstr[18] = 83u8;
__init[21].reasonstr[19] = 76u8;
__init[21].reasonstr[20] = 69u8;
__init[21].reasonstr[21] = 69u8;
__init[21].reasonstr[22] = 80u8;
__init[21].reasonstr[23] = 32u8;
__init[21].reasonstr[24] = 73u8;
__init[21].reasonstr[25] = 78u8;
__init[21].reasonstr[26] = 68u8;
__init[21].reasonstr[27] = 32u8;
__init[21].reasonstr[28] = 100u8;
__init[21].reasonstr[29] = 117u8;
__init[21].reasonstr[30] = 114u8;
__init[21].reasonstr[31] = 105u8;
__init[21].reasonstr[32] = 110u8;
__init[21].reasonstr[33] = 103u8;
__init[21].reasonstr[34] = 32u8;
__init[21].reasonstr[35] = 99u8;
__init[21].reasonstr[36] = 108u8;
__init[21].reasonstr[37] = 111u8;
__init[21].reasonstr[38] = 115u8;
__init[21].reasonstr[39] = 101u8;
__init[22].reason = (((58 as i32)) as u32);
__init[22].reasonstr[0] = 80u8;
__init[22].reasonstr[1] = 101u8;
__init[22].reasonstr[2] = 114u8;
__init[22].reasonstr[3] = 105u8;
__init[22].reasonstr[4] = 32u8;
__init[22].reasonstr[5] = 83u8;
__init[22].reasonstr[6] = 79u8;
__init[22].reasonstr[7] = 67u8;
__init[22].reasonstr[8] = 32u8;
__init[22].reasonstr[9] = 99u8;
__init[22].reasonstr[10] = 114u8;
__init[22].reasonstr[11] = 97u8;
__init[22].reasonstr[12] = 115u8;
__init[22].reasonstr[13] = 104u8;
__init[22].reasonstr[14] = 101u8;
__init[22].reasonstr[15] = 100u8;
__init[22].reasonstr[16] = 32u8;
__init[22].reasonstr[17] = 100u8;
__init[22].reasonstr[18] = 101u8;
__init[22].reasonstr[19] = 116u8;
__init[22].reasonstr[20] = 101u8;
__init[22].reasonstr[21] = 99u8;
__init[22].reasonstr[22] = 116u8;
__init[22].reasonstr[23] = 101u8;
__init[22].reasonstr[24] = 100u8;
__init[22].reasonstr[25] = 32u8;
__init[22].reasonstr[26] = 111u8;
__init[22].reasonstr[27] = 110u8;
__init[22].reasonstr[28] = 32u8;
__init[22].reasonstr[29] = 66u8;
__init[22].reasonstr[30] = 84u8;
__init[22].reasonstr[31] = 32u8;
__init[22].reasonstr[32] = 83u8;
__init[22].reasonstr[33] = 83u8;
__init[23].reason = (((57 as i32)) as u32);
__init[23].reasonstr[0] = 68u8;
__init[23].reasonstr[1] = 73u8;
__init[23].reasonstr[2] = 65u8;
__init[23].reasonstr[3] = 71u8;
__init[23].reasonstr[4] = 32u8;
__init[23].reasonstr[5] = 108u8;
__init[23].reasonstr[6] = 111u8;
__init[23].reasonstr[7] = 103u8;
__init[23].reasonstr[8] = 32u8;
__init[23].reasonstr[9] = 65u8;
__init[23].reasonstr[10] = 80u8;
__init[23].reasonstr[11] = 73u8;
__init[23].reasonstr[12] = 32u8;
__init[23].reasonstr[13] = 115u8;
__init[23].reasonstr[14] = 116u8;
__init[23].reasonstr[15] = 117u8;
__init[23].reasonstr[16] = 99u8;
__init[23].reasonstr[17] = 107u8;
__init } };
    pub static mut bt_power_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(bt_power_probe);
__init.remove = Some(bt_power_remove);
__init.driver.name = ((b"bt_power\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (bt_power_match_table))) as *const of_device_id);
__init } };
    pub static bt_dev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.unlocked_ioctl = Some(bt_ioctl);
__init.compat_ioctl = Some(bt_ioctl);
__init } };
}
use __globals::bt_vregs_info_qca61x4_937x;
use __globals::bt_vregs_info_qca6xx0;
use __globals::bt_vregs_info_wcn6450;
use __globals::bt_vregs_info_kiwi;
use __globals::bt_vregs_info_cologne;
use __globals::bt_vregs_info_wcn_m2;
use __globals::platform_vregs_info_peach;
use __globals::__kforge_cl_0;
use __globals::vreg_info_wcn399x;
use __globals::vreg_info_qca6174;
use __globals::vreg_info_qca6390;
use __globals::vreg_info_qca6490;
use __globals::vreg_info_kiwi;
use __globals::vreg_info_cologne;
use __globals::vreg_info_wcn_m2;
use __globals::vreg_info_kiwi_no_share_ant_power;
use __globals::vreg_info_converged;
use __globals::vreg_info_wcn6750;
use __globals::vreg_info_wcn6450;
use __globals::vreg_info_peach;
use __globals::vreg_info_wcn786x;
use __globals::bt_vreg_info_wcn7750;
use __globals::bt_power_match_table;
use __globals::pwr_data;
use __globals::previous;
use __globals::bt_class;
use __globals::bt_major;
use __globals::soc_id;
use __globals::probe_finished;
use __globals::fmdStruct;
pub use __globals::default_crash_reason;
use __globals::power_src;
pub use __globals::CrashInfo;
use __globals::btpower_rfkill_ops;
use __globals::dev_attr_extldo;
use __globals::uwbSecReasonMap;
use __globals::uwbPriReasonMap;
use __globals::bt_power_driver;
use __globals::bt_dev_fops;

core::arch::global_asm!(".globl init_module\n.set init_module, btpower_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, btpower_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_btpower_register_slimdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad btpower_register_slimdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_btpower_get_chipset_version: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad btpower_get_chipset_version ; .previous");

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn perisec_cnss_bt_hw_disable_check(mut plat_priv: *mut platform_pwr_data) -> i32 {
    return (0 as i32);
}

// source line 553
unsafe extern "C" fn vreg_configure(mut vreg: *mut vreg_data, mut retention: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((*(vreg)).min_vol) != ((0 as u32)))) && ((((*(vreg)).max_vol) != ((0 as u32))))) {
        rc = regulator_set_voltage((*(vreg)).reg, (((if ((((retention) as i32)) == ((0 as i32))) { (*(vreg)).min_vol } else { (0 as u32) })) as i32), (((*(vreg)).max_vol) as i32));
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: regulator_set_voltage(%s) failed rc=%d\n\0".as_ptr()) as *const u8), ((b"vreg_configure\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
    }
    if (((*(vreg)).load_curr) >= ((0 as u32))) {
        rc = regulator_set_load((*(vreg)).reg, (((if ((((retention) as i32)) == ((0 as i32))) { (*(vreg)).load_curr } else { (0 as u32) })) as i32));
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: regulator_set_load(%s) failed rc=%d\n\0".as_ptr()) as *const u8), ((b"vreg_configure\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
    }
    return rc;
}

// source line 581
unsafe extern "C" fn vreg_enable(mut vreg: *mut vreg_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    (0 as i32);
    if (!((*(vreg)).is_enabled)) {
        if ((vreg_configure(vreg, ((0 as i32)) != 0)) < ((0 as i32))) {
            return rc;
        }
        rc = regulator_enable((*(vreg)).reg);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: regulator_enable(%s) failed. rc=%d\n\0".as_ptr()) as *const u8), ((b"vreg_enable\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
            return rc;
        }
        (*(vreg)).is_enabled = ((1 as i32)) != 0;
    }
    return rc;
}

// source line 603
unsafe extern "C" fn vreg_disable_retention(mut vreg: *mut vreg_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(vreg).is_null())) {
        return rc;
    }
    (0 as i32);
    if ((((((*(vreg)).is_enabled) as i32)) != 0) && (((((*(vreg)).is_retention_supp) as i32)) != 0)) {
        rc = vreg_configure(vreg, ((0 as i32)) != 0);
    }
    return rc;
}

// source line 618
unsafe extern "C" fn vreg_enable_retention(mut vreg: *mut vreg_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(vreg).is_null())) {
        return rc;
    }
    (0 as i32);
    if ((((((*(vreg)).is_enabled) as i32)) != 0) && (((((*(vreg)).is_retention_supp) as i32)) != 0)) {
        if (((((*(vreg)).min_vol) != ((0 as u32)))) && ((((*(vreg)).max_vol) != ((0 as u32))))) {
            rc = vreg_configure(vreg, ((1 as i32)) != 0);
        }
    }
    return rc;
}

// source line 634
unsafe extern "C" fn vreg_disable(mut vreg: *mut vreg_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_out: {
        rc = (0 as i32);
        if (!(!(vreg).is_null())) {
            return rc;
        }
        (0 as i32);
        if (*(vreg)).is_enabled {
            rc = regulator_disable((*(vreg)).reg);
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s, regulator_disable(%s) failed. rc=%d\n\0".as_ptr()) as *const u8), ((b"vreg_disable\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
                break '__lbl_out;
            }
            (*(vreg)).is_enabled = ((0 as i32)) != 0;
            if (((((*(vreg)).min_vol) != ((0 as u32)))) && ((((*(vreg)).max_vol) != ((0 as u32))))) {
                rc = regulator_set_voltage((*(vreg)).reg, (0 as i32), (((*(vreg)).max_vol) as i32));
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: regulator_set_voltage(%s) failed rc=%d\n\0".as_ptr()) as *const u8), ((b"vreg_disable\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
                    break '__lbl_out;
                }
            }
            if (((*(vreg)).load_curr) >= ((0 as u32))) {
                rc = regulator_set_load((*(vreg)).reg, (0 as i32));
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: regulator_set_load(%s) failed rc=%d\n\0".as_ptr()) as *const u8), ((b"vreg_disable\0".as_ptr()) as *const u8), (*(vreg)).name, rc) };
                }
            }
        }
    } // label: out
    return rc;
    0 as i32
}

// source line 674
unsafe extern "C" fn bt_clk_enable(mut clk: *mut bt_power_clk_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    { {
}
_printk(((b"\x016%s: %s\n\0".as_ptr()) as *const u8), ((b"bt_clk_enable\0".as_ptr()) as *const u8), (*(clk)).name) };
    if (((!(!((*(clk)).clk).is_null()))) || (((((*(clk)).is_enabled) as i32)) != 0)) {
        { {
}
_printk(((b"\x013%s: error - node: %p, clk->is_enabled:%d\n\0".as_ptr()) as *const u8), ((b"bt_clk_enable\0".as_ptr()) as *const u8), (*(clk)).clk, (((*(clk)).is_enabled) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = clk_prepare_enable((*(clk)).clk);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: failed to enable %s, rc(%d)\n\0".as_ptr()) as *const u8), ((b"bt_clk_enable\0".as_ptr()) as *const u8), (*(clk)).name, rc) };
        return rc;
    }
    (*(clk)).is_enabled = ((1 as i32)) != 0;
    return rc;
}

// source line 698
unsafe extern "C" fn bt_clk_disable(mut clk: *mut bt_power_clk_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    (0 as i32);
    if (((!(!((*(clk)).clk).is_null()))) || ((!((*(clk)).is_enabled)))) {
        { {
}
_printk(((b"\x013%s: error - node: %p, clk->is_enabled:%d\n\0".as_ptr()) as *const u8), ((b"bt_clk_disable\0".as_ptr()) as *const u8), (*(clk)).clk, (((*(clk)).is_enabled) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    clk_disable_unprepare((*(clk)).clk);
    (*(clk)).is_enabled = ((0 as i32)) != 0;
    return rc;
}

// source line 716
unsafe extern "C" fn btpower_set_xo_clk_gpio_state(mut enable: bool) {
    let mut xo_clk_gpio: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                xo_clk_gpio = (*(pwr_data)).xo_gpio_clk;
                retry = (0 as i32);
                rc = (0 as i32);
                if ((xo_clk_gpio) < ((0 as i32))) {
                    return;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry_gpio_req
            1 => {
                rc = gpio_request(((xo_clk_gpio) as u32), ((b"bt_xo_clk_gpio\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((5 as i32))) {
                        usleep_range((((10000 as i32)) as u64), (((20000 as i32)) as u64));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: unable to request XO clk gpio %d (%d)\n\0".as_ptr()) as *const u8), ((b"btpower_set_xo_clk_gpio_state\0".as_ptr()) as *const u8), xo_clk_gpio, rc) };
                    return;
                }
                if enable {
                    gpio_direction_output(((xo_clk_gpio) as u32), (1 as i32));
                    usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
                } else {
                    usleep_range((((4000 as i32)) as u64), (((6000 as i32)) as u64));
                    gpio_direction_output(((xo_clk_gpio) as u32), (0 as i32));
                }
                { {
}
_printk(((b"\x016%s:gpio(%d) success\n\0".as_ptr()) as *const u8), ((b"btpower_set_xo_clk_gpio_state\0".as_ptr()) as *const u8), xo_clk_gpio) };
                gpio_free(((xo_clk_gpio) as u32));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 797
unsafe extern "C" fn get_fmd_mode() -> i32 {
    return (((*(pwr_data)).is_fmd_mode_enable) as i32);
}

// source line 802
unsafe extern "C" fn bt_pull_resetb(mut resetb_gpio: i32, mut value: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = gpio_direction_output(((resetb_gpio) as u32), value);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: Unable to set direction\n\0".as_ptr()) as *const u8), ((b"bt_pull_resetb\0".as_ptr()) as *const u8)) };
        return rc;
    }
    return rc;
}

// source line 814
unsafe extern "C" fn bt_resetb_operation(mut resetb: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    { {
}
_printk(((b"\x016BTON: Turn bt_resetb_gpio to low\n\0".as_ptr()) as *const u8)) };
    rc = bt_pull_resetb(resetb, (0 as i32));
    if (rc) != 0 {
        return rc;
    }
    msleep((((10 as i32)) as u32));
    { {
}
_printk(((b"\x016BTON: Turn bt_resetb_gpio to High\n\0".as_ptr()) as *const u8)) };
    rc = bt_pull_resetb(resetb, (1 as i32));
    return rc;
}

// source line 830
unsafe extern "C" fn bt_configure_gpios(mut on: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bt_reset_gpio: i32 = (*(pwr_data)).bt_gpio_sys_rst;
    let mut wl_reset_gpio: i32 = (*(pwr_data)).wl_gpio_sys_rst;
    let mut bt_sw_ctrl_gpio: i32 = (*(pwr_data)).bt_gpio_sw_ctrl;
    let mut bt_debug_gpio: i32 = (*(pwr_data)).bt_gpio_debug;
    let mut bt_resetb_gpio: i32 = (*(pwr_data)).bt_gpio_resetb;
    let mut assert_dbg_gpio: i32 = (0 as i32);
    if (on) != 0 {
        rc = gpio_request(((bt_reset_gpio) as u32), ((b"bt_sys_rst_n\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: unable to request gpio %d (%d)\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8), bt_reset_gpio, rc) };
            return rc;
        }
        if ((bt_resetb_gpio) >= ((0 as i32))) {
            rc = gpio_request(((bt_resetb_gpio) as u32), ((b"bt_resetb_gpio_n\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: unable to request gpio %d (%d)\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8), bt_resetb_gpio, rc) };
                return rc;
            }
        }
        { {
}
_printk(((b"\x016BTON:Turn Bt OFF asserting BT_EN to low\n\0".as_ptr()) as *const u8)) };
        { {
}
_printk(((b"\x016bt-reset-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), bt_reset_gpio, gpio_get_value(((bt_reset_gpio) as u32))) };
        rc = gpio_direction_output(((bt_reset_gpio) as u32), (0 as i32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: Unable to set direction\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8)) };
            return rc;
        }
        (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = gpio_get_value(((bt_reset_gpio) as u32));
        msleep((((25 as i32)) as u32));
        { {
}
_printk(((b"\x016BTON:Turn Bt OFF post asserting BT_EN to low\n\0".as_ptr()) as *const u8)) };
        { {
}
_printk(((b"\x016bt-reset-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), bt_reset_gpio, gpio_get_value(((bt_reset_gpio) as u32))) };
        if ((bt_sw_ctrl_gpio) >= ((0 as i32))) {
            (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = gpio_get_value(((bt_sw_ctrl_gpio) as u32));
            if (((*(pwr_data)).sw_cntrl_gpio) > ((0 as i32))) {
                rc = msm_gpio_mpm_wake_set((((*(pwr_data)).sw_cntrl_gpio) as u32), ((1 as i32)) != 0);
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013Failed to set msm_gpio_mpm_wake_set for sw_cntrl gpio, ret: %d\n\0".as_ptr()) as *const u8), rc) };
                    return rc;
                }
                { {
}
_printk(((b"\x016Set msm_gpio_mpm_wake_set for sw_cntrl gpio successful\n\0".as_ptr()) as *const u8)) };
            }
            { {
}
_printk(((b"\x016BTON:Turn Bt OFF bt-sw-ctrl-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), bt_sw_ctrl_gpio, (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) };
        }
        if ((wl_reset_gpio) >= ((0 as i32))) {
            { {
}
_printk(((b"\x016BTON:Turn Bt ON wl-reset-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), wl_reset_gpio, gpio_get_value(((wl_reset_gpio) as u32))) };
        }
        if ((((wl_reset_gpio) < ((0 as i32)))) || (((((wl_reset_gpio) >= ((0 as i32)))) && ((gpio_get_value(((wl_reset_gpio) as u32))) != 0)))) {
            btpower_set_xo_clk_gpio_state(((1 as i32)) != 0);
            { {
}
_printk(((b"\x016BTON: WLAN ON Asserting BT_EN to high\n\0".as_ptr()) as *const u8)) };
            rc = gpio_direction_output(((bt_reset_gpio) as u32), (1 as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: Unable to set direction\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8)) };
                return rc;
            }
            (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = gpio_get_value(((bt_reset_gpio) as u32));
            btpower_set_xo_clk_gpio_state(((0 as i32)) != 0);
        }
        if ((((wl_reset_gpio) >= ((0 as i32)))) && (((gpio_get_value(((wl_reset_gpio) as u32))) == ((0 as i32))))) {
            if (gpio_get_value(((bt_reset_gpio) as u32))) != 0 {
                { {
}
_printk(((b"\x016BTON: WLAN OFF and BT ON are too close\n\0".as_ptr()) as *const u8)) };
                { {
}
_printk(((b"\x016reset BT_EN, enable it after delay\n\0".as_ptr()) as *const u8)) };
                rc = gpio_direction_output(((bt_reset_gpio) as u32), (0 as i32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: Unable to set direction\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8)) };
                    return rc;
                }
                (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = gpio_get_value(((bt_reset_gpio) as u32));
                if ((bt_resetb_gpio) >= ((0 as i32))) {
                    { {
}
_printk(((b"\x013BTON:Turn resetb High\n\0".as_ptr()) as *const u8)) };
                    bt_pull_resetb(bt_resetb_gpio, (1 as i32));
                }
            }
            { {
}
_printk(((b"\x016BTON: WLAN OFF waiting for 100ms delay\n\0".as_ptr()) as *const u8)) };
            { {
}
_printk(((b"\x016for AON output to fully discharge\n\0".as_ptr()) as *const u8)) };
            msleep((((50 as i32)) as u32));
            { {
}
_printk(((b"\x016BTON: WLAN OFF Asserting BT_EN to high\n\0".as_ptr()) as *const u8)) };
            btpower_set_xo_clk_gpio_state(((1 as i32)) != 0);
            if ((bt_resetb_gpio) >= ((0 as i32))) {
                bt_resetb_operation(bt_resetb_gpio);
            }
            rc = gpio_direction_output(((bt_reset_gpio) as u32), (1 as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: Unable to set direction\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8)) };
                return rc;
            }
            (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = gpio_get_value(((bt_reset_gpio) as u32));
            btpower_set_xo_clk_gpio_state(((0 as i32)) != 0);
        }
        if (!((gpio_get_value(((bt_reset_gpio) as u32))) != 0)) {
            btpower_set_xo_clk_gpio_state(((1 as i32)) != 0);
            { {
}
_printk(((b"\x016BTON: WLAN ON and BT ON are too close\n\0".as_ptr()) as *const u8)) };
            { {
}
_printk(((b"\x016Asserting BT_EN to high\n\0".as_ptr()) as *const u8)) };
            rc = gpio_direction_output(((bt_reset_gpio) as u32), (1 as i32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: Unable to set direction\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8)) };
                return rc;
            }
            (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = gpio_get_value(((bt_reset_gpio) as u32));
            btpower_set_xo_clk_gpio_state(((0 as i32)) != 0);
        }
        msleep((((25 as i32)) as u32));
        if ((bt_sw_ctrl_gpio) >= ((0 as i32))) {
            rc = gpio_direction_input(((bt_sw_ctrl_gpio) as u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s:SWCTRL Dir Set Problem:%d\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8), rc) };
            } else {
                if (!((gpio_get_value(((bt_sw_ctrl_gpio) as u32))) != 0)) {
                    if ((bt_debug_gpio) >= ((0 as i32))) {
                        assert_dbg_gpio = (1 as i32);
                    }
                }
            }
        }
        if (assert_dbg_gpio) != 0 {
            rc = gpio_request(((bt_debug_gpio) as u32), ((b"bt_debug_n\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013unable to request Debug Gpio\n\0".as_ptr()) as *const u8)) };
            } else {
                rc = gpio_direction_output(((bt_debug_gpio) as u32), (1 as i32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s:Prob Set Debug-Gpio\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8)) };
                }
            }
        }
        { {
}
_printk(((b"\x016BTON: Turn BT ON bt-reset-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), bt_reset_gpio, gpio_get_value(((bt_reset_gpio) as u32))) };
        if ((bt_sw_ctrl_gpio) >= ((0 as i32))) {
            (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = gpio_get_value(((bt_sw_ctrl_gpio) as u32));
            { {
}
_printk(((b"\x016BTON: Turn BT ON bt-sw-ctrl-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), bt_sw_ctrl_gpio, (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) };
        }
    } else {
        gpio_set_value(((bt_reset_gpio) as u32), (0 as i32));
        msleep((((100 as i32)) as u32));
        { {
}
_printk(((b"\x016BT-OFF:bt-reset-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), bt_reset_gpio, gpio_get_value(((bt_reset_gpio) as u32))) };
        if ((bt_sw_ctrl_gpio) >= ((0 as i32))) {
            { {
}
_printk(((b"\x016BT-OFF:bt-sw-ctrl-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), bt_sw_ctrl_gpio, gpio_get_value(((bt_sw_ctrl_gpio) as u32))) };
        }
    }
    { {
}
_printk(((b"\x016%s: bt_gpio= %d on: %d\n\0".as_ptr()) as *const u8), ((b"bt_configure_gpios\0".as_ptr()) as *const u8), bt_reset_gpio, on) };
    return rc;
}

// source line 1011
unsafe extern "C" fn handle_pwr_disable_req(mut core: i32, mut reg_num: i32, mut retenion_state: i32, mut fmd_state: i32) -> i32 {
    let mut vregs: *mut vreg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
    let mut rc: i32 = 0 as i32;
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (reg_num))) { break '__kf_loop_1; }
            if ((core) == ((0 as i32))) {
                vregs = (((((*(pwr_data)).bt_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
            } else {
                if ((core) == ((1 as i32))) {
                    vregs = (((((*(pwr_data)).uwb_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                } else {
                    if ((core) == ((2 as i32))) {
                        vregs = (((((*(pwr_data)).platform_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                    }
                }
            }
            if (((fmd_state) != 0) && (((((*(vregs)).fmd_mode_set) as i32)) != 0)) {
                if ((retenion_state) != ((0 as i32))) {
                    vreg_disable_retention(vregs);
                    { {
}
_printk(((b"\x013%s: Brought %s reg out-of retention for FMD\n\0".as_ptr()) as *const u8), ((b"handle_pwr_disable_req\0".as_ptr()) as *const u8), (*(vregs)).name) };
                }
                { {
}
_printk(((b"\x013%s: Keeping %s reg on power-on state for FMD\n\0".as_ptr()) as *const u8), ((b"handle_pwr_disable_req\0".as_ptr()) as *const u8), (*(vregs)).name) };
            } else {
                rc = vreg_disable(vregs);
            }
        }
    }
    return rc;
}

// source line 1039
unsafe extern "C" fn bt_regulators_pwr(mut pwr_state: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut log_indx: i32 = 0 as i32;
    let mut bt_num_vregs: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bt_vregs: *mut vreg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                bt_vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
                rc = perisec_cnss_bt_hw_disable_check(pwr_data);
                bt_num_vregs = (*(pwr_data)).bt_num_vregs;
                if (!((bt_num_vregs) != 0)) {
                    { {
}
_printk(((b"\x014%s: not avilable to %s\n\0".as_ptr()) as *const u8), ((b"bt_regulators_pwr\0".as_ptr()) as *const u8), ConvertRegisterModeToString(pwr_state)) };
                    return (0 as i32);
                }
                { {
}
_printk(((b"\x016%s: %s\n\0".as_ptr()) as *const u8), ((b"bt_regulators_pwr\0".as_ptr()) as *const u8), ConvertRegisterModeToString(pwr_state)) };
                if (!(((pwr_state) == ((1 as i32))))) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                {
                    if ((*(pwr_data)).bt_sec_hw_disable) != 0 {
                        { {
}
_printk(((b"\x013%s:secure hw mode on,BT ON not allowed\0".as_ptr()) as *const u8), ((b"bt_regulators_pwr\0".as_ptr()) as *const u8)) };
                        return ((22 as i32)).wrapping_neg();
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (bt_num_vregs))) { break '__kf_loop_1; }
                            bt_vregs = (((((*(pwr_data)).bt_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                            log_indx = ((*(bt_vregs)).indx).init;
                            if !((*(bt_vregs)).reg).is_null() {
                                (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = ((1 as i32)).wrapping_neg();
                                rc = vreg_enable(bt_vregs);
                                if ((rc) < ((0 as i32))) {
                                    { {
}
_printk(((b"\x013%s: bt_power regulators config failed\n\0".as_ptr()) as *const u8), ((b"bt_regulators_pwr\0".as_ptr()) as *const u8)) };
                                    __kforge_lbl = 3; continue '__kforge_sm;
                                }
                                if (*(bt_vregs)).is_enabled {
                                    (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = regulator_get_voltage((*(bt_vregs)).reg);
                                }
                            }
                        }
                    }
                    if (((*(pwr_data)).bt_gpio_sys_rst) > ((0 as i32))) {
                        (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
                        (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
                        rc = bt_configure_gpios((1 as i32));
                        if ((rc) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s: bt_power gpio config failed\n\0".as_ptr()) as *const u8), ((b"bt_regulators_pwr\0".as_ptr()) as *const u8)) };
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                    }
                }
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            1 => {
                if (!(((pwr_state) == ((0 as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((*(pwr_data)).bt_gpio_sys_rst) > ((0 as i32))) {
                    if ((*(pwr_data)).bt_sec_hw_disable) != 0 {
                        { {
}
_printk(((b"\x013%s: secure hw mode on, not allowed to access gpio\0".as_ptr()) as *const u8), ((b"bt_regulators_pwr\0".as_ptr()) as *const u8)) };
                    } else {
                        if (!((get_fmd_mode()) != 0)) {
                            bt_configure_gpios((0 as i32));
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: gpio_fail
            2 => {
                if (!((get_fmd_mode()) != 0)) {
                    if (((*(pwr_data)).bt_gpio_sys_rst) > ((0 as i32))) {
                        gpio_free((((*(pwr_data)).bt_gpio_sys_rst) as u32));
                    }
                    if (((*(pwr_data)).bt_gpio_debug) > ((0 as i32))) {
                        gpio_free((((*(pwr_data)).bt_gpio_debug) as u32));
                    }
                    if !((*(pwr_data)).bt_chip_clk).is_null() {
                        bt_clk_disable((*(pwr_data)).bt_chip_clk);
                    }
                    if (((*(pwr_data)).bt_gpio_resetb) > ((0 as i32))) {
                        gpio_free((((*(pwr_data)).bt_gpio_resetb) as u32));
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: regulator_fail
            3 => {
                rc = handle_pwr_disable_req((0 as i32), bt_num_vregs, btpower_get_retenion_mode_state(), get_fmd_mode());
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_1
            4 => {
                if ((pwr_state) == ((2 as i32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (bt_num_vregs))) { break '__kf_loop_2; }
                            bt_vregs = (((((*(pwr_data)).bt_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                            rc = vreg_enable_retention(bt_vregs);
                        }
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: Invalid power mode: %d\n\0".as_ptr()) as *const u8), ((b"bt_regulators_pwr\0".as_ptr()) as *const u8), pwr_state) };
                    rc = ((1 as i32)).wrapping_neg();
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            6 => {
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1131
unsafe extern "C" fn uwb_regulators_pwr(mut pwr_state: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut log_indx: i32 = 0 as i32;
    let mut uwb_num_vregs: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut uwb_vregs: *mut vreg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                uwb_vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
                rc = perisec_cnss_bt_hw_disable_check(pwr_data);
                uwb_num_vregs = (*(pwr_data)).uwb_num_vregs;
                if (!((uwb_num_vregs) != 0)) {
                    { {
}
_printk(((b"\x014%s: not avilable to %s\n\0".as_ptr()) as *const u8), ((b"uwb_regulators_pwr\0".as_ptr()) as *const u8), ConvertRegisterModeToString(pwr_state)) };
                    return (0 as i32);
                }
                { {
}
_printk(((b"\x016%s: %s\n\0".as_ptr()) as *const u8), ((b"uwb_regulators_pwr\0".as_ptr()) as *const u8), ConvertRegisterModeToString(pwr_state)) };
                match ((pwr_state) as i128) {
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    0 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    2 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (uwb_num_vregs))) { break '__kf_loop_2; }
                        uwb_vregs = (((((*(pwr_data)).uwb_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                        log_indx = ((*(uwb_vregs)).indx).init;
                        if !((*(uwb_vregs)).reg).is_null() {
                            (*((((&raw mut (power_src).uwb_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = ((1 as i32)).wrapping_neg();
                            rc = vreg_enable(uwb_vregs);
                            if ((rc) < ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s: UWB regulators config failed\n\0".as_ptr()) as *const u8), ((b"uwb_regulators_pwr\0".as_ptr()) as *const u8)) };
                                __kforge_lbl = 3; continue '__kforge_sm;
                            }
                            if (*(uwb_vregs)).is_enabled {
                                (*((((&raw mut (power_src).uwb_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = regulator_get_voltage((*(uwb_vregs)).reg);
                            }
                        }
                    }
                }
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: regulator_failed
            3 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (uwb_num_vregs))) { break '__kf_loop_3; }
                        uwb_vregs = (((((*(pwr_data)).uwb_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                        rc = vreg_disable(uwb_vregs);
                    }
                }
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            4 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (uwb_num_vregs))) { break '__kf_loop_4; }
                        uwb_vregs = (((((*(pwr_data)).uwb_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                        rc = vreg_enable_retention(uwb_vregs);
                    }
                }
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            5 => {
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1185
unsafe extern "C" fn is_wlan_mx_buck(mut reg: *mut vreg_data) -> bool {
    if (strcmp((*(reg)).name, ((b"qcom,bt-vdd-wlan-aon\0".as_ptr()) as *const u8))) != 0 {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 1194
unsafe extern "C" fn vote_wlan_reg_for_fmd() -> i32 {
    let mut log_indx: i32 = 0 as i32;
    let mut vregs: *mut vreg_data = (*(pwr_data)).wlan_vregs;
    if ((((vregs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data)))) || ((!(is_wlan_mx_buck(vregs))))) {
        { {
}
_printk(((b"\x013%s: Regulator qcom,bt-vdd-wlan-aon is not avilable\n\0".as_ptr()) as *const u8), ((b"vote_wlan_reg_for_fmd\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(vregs)).reg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator))) {
        return ((1 as i32)).wrapping_neg();
    }
    log_indx = ((*(vregs)).indx).init;
    (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = ((1 as i32)).wrapping_neg();
    if ((vreg_enable(vregs)) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: Platform regulators config failed\n\0".as_ptr()) as *const u8), ((b"vote_wlan_reg_for_fmd\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    if (*(vregs)).is_enabled {
        (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = regulator_get_voltage((*(vregs)).reg);
        { {
}
_printk(((b"\x013%s: Regulator %s voted-on Successfully\n\0".as_ptr()) as *const u8), ((b"vote_wlan_reg_for_fmd\0".as_ptr()) as *const u8), (*(vregs)).name) };
    } else {
        { {
}
_printk(((b"\x013%s: Regulator qcom,bt-vdd-wlan-aon is not enabled\n\0".as_ptr()) as *const u8), ((b"vote_wlan_reg_for_fmd\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1225
unsafe extern "C" fn platform_regulators_pwr(mut pwr_state: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut log_indx: i32 = 0 as i32;
    let mut platform_num_vregs: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut platform_vregs: *mut vreg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                platform_vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
                rc = perisec_cnss_bt_hw_disable_check(pwr_data);
                platform_num_vregs = (*(pwr_data)).platform_num_vregs;
                if (!((platform_num_vregs) != 0)) {
                    { {
}
_printk(((b"\x014%s: not avilable to %s\n\0".as_ptr()) as *const u8), ((b"platform_regulators_pwr\0".as_ptr()) as *const u8), ConvertRegisterModeToString(pwr_state)) };
                    return (0 as i32);
                }
                { {
}
_printk(((b"\x016%s: %s\n\0".as_ptr()) as *const u8), ((b"platform_regulators_pwr\0".as_ptr()) as *const u8), ConvertRegisterModeToString(pwr_state)) };
                match ((pwr_state) as i128) {
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    0 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    2 => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                    3 => '__kf_sw_1: {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 7; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (platform_num_vregs))) { break '__kf_loop_2; }
                        platform_vregs = (((((*(pwr_data)).platform_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                        log_indx = ((*(platform_vregs)).indx).init;
                        if !((*(platform_vregs)).reg).is_null() {
                            (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = ((1 as i32)).wrapping_neg();
                            rc = vreg_enable(platform_vregs);
                            if ((rc) < ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s: Platform regulators config failed\n\0".as_ptr()) as *const u8), ((b"platform_regulators_pwr\0".as_ptr()) as *const u8)) };
                                __kforge_lbl = 4; continue '__kforge_sm;
                            }
                            if (*(platform_vregs)).is_enabled {
                                (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset((log_indx) as isize)) = regulator_get_voltage((*(platform_vregs)).reg);
                            }
                        }
                    }
                }
                rc = bt_configure_gpios((1 as i32));
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: bt_power gpio config failed\n\0".as_ptr()) as *const u8), ((b"platform_regulators_pwr\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 7; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                if (!((get_fmd_mode()) != 0)) {
                    rc = bt_configure_gpios((0 as i32));
                    if ((rc) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: bt_power gpio config failed\n\0".as_ptr()) as *const u8), ((b"platform_regulators_pwr\0".as_ptr()) as *const u8)) };
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: gpio_failed
            3 => {
                if (!((get_fmd_mode()) != 0)) {
                    if (((*(pwr_data)).bt_gpio_sys_rst) > ((0 as i32))) {
                        gpio_free((((*(pwr_data)).bt_gpio_sys_rst) as u32));
                    }
                    if (((*(pwr_data)).bt_gpio_debug) > ((0 as i32))) {
                        gpio_free((((*(pwr_data)).bt_gpio_debug) as u32));
                    }
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: regulator_failed
            4 => {
                rc = handle_pwr_disable_req((2 as i32), platform_num_vregs, btpower_get_retenion_mode_state(), get_fmd_mode());
                __kforge_lbl = 7; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            5 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (platform_num_vregs))) { break '__kf_loop_3; }
                        platform_vregs = (((((*(pwr_data)).platform_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                        rc = vreg_enable_retention(platform_vregs);
                    }
                }
                __kforge_lbl = 7; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            6 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (platform_num_vregs))) { break '__kf_loop_4; }
                        platform_vregs = (((((*(pwr_data)).platform_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                        rc = vreg_disable_retention(platform_vregs);
                    }
                }
                __kforge_lbl = 7; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            7 => {
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1304
unsafe extern "C" fn power_regulators(mut core_type: i32, mut mode: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((((mode) != ((0 as i32)))) && (((mode) != ((1 as i32)))))) && (((mode) != ((2 as i32))))) {
        { {
}
_printk(((b"\x013%s: Received wrong Mode to do regulator operation\n\0".as_ptr()) as *const u8), ((b"power_regulators\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    match ((core_type) as i128) {
        0 => '__kf_sw_1: {
            ret = bt_regulators_pwr(mode);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to configure BT regulators to mode(%d)\n\0".as_ptr()) as *const u8), ((b"power_regulators\0".as_ptr()) as *const u8), mode) };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = uwb_regulators_pwr(mode);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to configure UWB regulators to mode(%d)\n\0".as_ptr()) as *const u8), ((b"power_regulators\0".as_ptr()) as *const u8), mode) };
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = platform_regulators_pwr(mode);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to configure platform regulators to mode(%d)\n\0".as_ptr()) as *const u8), ((b"power_regulators\0".as_ptr()) as *const u8), mode) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: Received wrong Core Type to do regulator operation\n\0".as_ptr()) as *const u8), ((b"power_regulators\0".as_ptr()) as *const u8)) };
            return ((1 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 1342
unsafe extern "C" fn btpower_toggle_radio(mut data: *mut core::ffi::c_void, mut blocked: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut power_control: Option<unsafe extern "C" fn(i32, i32) -> i32> = (*(((data) as *mut platform_pwr_data))).power_setup;
    if ((((previous) as i32)) != (((blocked) as i32))) {
        ret = ((power_control).unwrap_unchecked())((0 as i32), (((!(blocked))) as i32));
    }
    if (!((ret) != 0)) {
        previous = blocked;
    }
    return ret;
}

// source line 1361
unsafe extern "C" fn extldo_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (((6 as i32)) as u64), ((b"false\n\0".as_ptr()) as *const u8))) as i64);
}

// source line 1369
unsafe extern "C" fn btpower_rfkill_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rfkill: *mut rfkill = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rfkill);
    let mut ret: i32 = 0 as i32;
    rfkill = rfkill_alloc(((b"bt_power\0".as_ptr()) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device), (((2 as i32)) as u32), (((&raw const (btpower_rfkill_ops))) as *const rfkill_ops), ((*(pdev)).dev).platform_data);
    if (!(!(rfkill).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"rfkill allocate failed\n\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    ret = device_create_file((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut (dev_attr_extldo))) as *mut device_attribute)) as *const device_attribute));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: device create file error\n\0".as_ptr()) as *const u8), ((b"btpower_rfkill_probe\0".as_ptr()) as *const u8)) };
    }
    rfkill_init_sw_state(rfkill, ((1 as i32)) != 0);
    previous = ((1 as i32)) != 0;
    ret = rfkill_register(rfkill);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"rfkill register failed=%d\n\0".as_ptr()) as *const u8), ret);
 };
        rfkill_destroy(rfkill);
        return ret;
    }
    platform_set_drvdata(pdev, ((rfkill) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1404
unsafe extern "C" fn btpower_rfkill_remove(mut pdev: *mut platform_device) {
    let mut rfkill: *mut rfkill = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rfkill);
    (0 as i32);
    rfkill = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut rfkill);
    if !(rfkill).is_null() {
        rfkill_unregister(rfkill);
    }
    rfkill_destroy(rfkill);
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1417
unsafe extern "C" fn dt_parse_vreg_info(mut dev: *mut device, mut child: *mut device_node, mut vreg_data: *mut vreg_data) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut prop: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut prop_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut vreg: *mut vreg_data = vreg_data;
    let mut np: *mut device_node = child;
    let mut vreg_name: *const u8 = (*(vreg_data)).name;
    if (!(!(child).is_null())) {
        np = (*(dev)).of_node;
    }
    snprintf((((&raw mut (prop_name))) as *mut u8), (32u64), ((b"%s-supply\0".as_ptr()) as *const u8), vreg_name);
    if !(of_parse_phandle(((np) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (0 as i32))).is_null() {
        (*(vreg)).reg = regulator_get(dev, vreg_name);
        if __kforge_is_err((((*(vreg)).reg) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(vreg)).reg) as *const core::ffi::c_void))) as i32);
            (*(vreg)).reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            { {
}
_printk(((b"\x013%s: failed to get: %s error:%d\n\0".as_ptr()) as *const u8), ((b"dt_parse_vreg_info\0".as_ptr()) as *const u8), vreg_name, ret) };
            return ret;
        }
        snprintf((((&raw mut (prop_name))) as *mut u8), (32u64), ((b"%s-config\0".as_ptr()) as *const u8), (*(vreg)).name);
        prop = ((of_get_property(((np) as *const device_node), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
        if (!(!(prop).is_null())) {
            { {
}
_printk(((b"\x013%s: Property %s %s, use default\n\0".as_ptr()) as *const u8), ((b"dt_parse_vreg_info\0".as_ptr()) as *const u8), (((&raw mut (prop_name))) as *mut u8), (if !(prop).is_null() { ((b"invalid format\0".as_ptr()) as *mut u8) } else { ((b"doesn't exist\0".as_ptr()) as *mut u8) })) };
        } else {
            if ((((len) as u64)) == ((20 as u64))) {
                (*(vreg)).min_vol = __be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32));
                (*(vreg)).max_vol = __be32_to_cpup(((((prop).wrapping_offset(((1 as i32)) as isize))) as *const u32));
                (*(vreg)).load_curr = __be32_to_cpup(((((prop).wrapping_offset(((2 as i32)) as isize))) as *const u32));
                (*(vreg)).is_retention_supp = (__be32_to_cpup(((((prop).wrapping_offset(((3 as i32)) as isize))) as *const u32))) != 0;
                (*(vreg)).fmd_mode_set = (__be32_to_cpup(((((prop).wrapping_offset(((4 as i32)) as isize))) as *const u32))) != 0;
                { {
}
_printk(((b"\x013%s: FMD mode %d for regulator %s\n\0".as_ptr()) as *const u8), ((b"dt_parse_vreg_info\0".as_ptr()) as *const u8), (((*(vreg)).fmd_mode_set) as i32), (*(vreg)).name) };
            } else {
                if ((((len) as u64)) != ((16 as u64))) {
                    { {
}
_printk(((b"\x013%s: Property %s %s, use default\n\0".as_ptr()) as *const u8), ((b"dt_parse_vreg_info\0".as_ptr()) as *const u8), (((&raw mut (prop_name))) as *mut u8), (if !(prop).is_null() { ((b"invalid format\0".as_ptr()) as *mut u8) } else { ((b"doesn't exist\0".as_ptr()) as *mut u8) })) };
                } else {
                    (*(vreg)).min_vol = __be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32));
                    (*(vreg)).max_vol = __be32_to_cpup(((((prop).wrapping_offset(((1 as i32)) as isize))) as *const u32));
                    (*(vreg)).load_curr = __be32_to_cpup(((((prop).wrapping_offset(((2 as i32)) as isize))) as *const u32));
                    (*(vreg)).is_retention_supp = (__be32_to_cpup(((((prop).wrapping_offset(((3 as i32)) as isize))) as *const u32))) != 0;
                }
            }
        }
        { {
}
_printk(((b"\x013%s: Got regulator: %s, min_vol: %u, max_vol: %u, load_curr: %u,is_retention_supp: %u\n\0".as_ptr()) as *const u8), ((b"dt_parse_vreg_info\0".as_ptr()) as *const u8), (*(vreg)).name, (*(vreg)).min_vol, (*(vreg)).max_vol, (*(vreg)).load_curr, (((*(vreg)).is_retention_supp) as i32)) };
    } else {
        { {
}
_printk(((b"\x013%s: %s is not provided in device tree\n\0".as_ptr()) as *const u8), ((b"dt_parse_vreg_info\0".as_ptr()) as *const u8), vreg_name) };
    }
    return ret;
}

// source line 1476
unsafe extern "C" fn bt_dt_parse_clk_info(mut dev: *mut device, mut clk_data: *mut *mut bt_power_clk_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut clk: *mut bt_power_clk_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bt_power_clk_data);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_err: {
        ret = ((22 as i32)).wrapping_neg();
        clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bt_power_clk_data);
        np = (*(dev)).of_node;
        (0 as i32);
        (*(clk_data)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bt_power_clk_data);
        if !(of_parse_phandle(((np) as *const device_node), ((b"clocks\0".as_ptr()) as *const u8), (0 as i32))).is_null() {
            clk = ((devm_kzalloc(dev, (24u64), (3264 as u32))) as *mut bt_power_clk_data);
            if (!(!(clk).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            (*(clk)).name = ((devm_kzalloc(dev, (((20 as i32)) as u64), (3264 as u32))) as *const u8);
            ret = of_property_read_string_index(((np) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (*(clk)).name)) as *mut *const u8));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: reading \"clock-names\" failed\n\0".as_ptr()) as *const u8), ((b"bt_dt_parse_clk_info\0".as_ptr()) as *const u8)) };
                return ret;
            }
            (*(clk)).clk = devm_clk_get(dev, (*(clk)).name);
            if __kforge_is_err((((*(clk)).clk) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(clk)).clk) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013%s: failed to get %s, ret (%d)\n\0".as_ptr()) as *const u8), ((b"bt_dt_parse_clk_info\0".as_ptr()) as *const u8), (*(clk)).name, ret) };
                (*(clk)).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                return ret;
            }
            (*(clk_data)) = clk;
        } else {
            { {
}
_printk(((b"\x013%s: clocks is not provided in device tree\n\0".as_ptr()) as *const u8), ((b"bt_dt_parse_clk_info\0".as_ptr()) as *const u8)) };
        }
    } // label: err
    return ret;
    0 as i32
}

// source line 1523
unsafe extern "C" fn bt_power_vreg_put() {
    let mut i: i32 = (0 as i32);
    let mut bt_vregs: *mut vreg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vreg_data);
    let mut bt_num_vregs: i32 = (*(pwr_data)).bt_num_vregs;
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bt_num_vregs))) { break '__kf_loop_1; }
            bt_vregs = (((((*(pwr_data)).bt_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
            if !((*(bt_vregs)).reg).is_null() {
                regulator_put((*(bt_vregs)).reg);
            }
        }
    }
}

// source line 1536
unsafe extern "C" fn get_gpio_dt_pinfo(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut pinctrl1: *mut pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
    let mut sw_ctrl: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    let mut bt_en: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    child = ((*(pdev)).dev).of_node;
    pinctrl1 = devm_pinctrl_get((((&raw mut (*(pdev)).dev)) as *mut device));
    (*(pwr_data)).bt_gpio_sys_rst = of_get_named_gpio(((child) as *const device_node), ((b"qcom,bt-reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(pwr_data)).bt_gpio_sys_rst) < ((0 as i32))) {
        { {
}
_printk(((b"\x014bt-reset-gpio not provided in devicetree\n\0".as_ptr()) as *const u8)) };
    }
    (*(pwr_data)).wl_gpio_sys_rst = of_get_named_gpio(((child) as *const device_node), ((b"qcom,wl-reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(pwr_data)).wl_gpio_sys_rst) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: wl-reset-gpio not provided in device tree\n\0".as_ptr()) as *const u8), ((b"get_gpio_dt_pinfo\0".as_ptr()) as *const u8)) };
    }
    (*(pwr_data)).bt_gpio_resetb = of_get_named_gpio(((child) as *const device_node), ((b"qcom,wl-resetb-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(pwr_data)).bt_gpio_resetb) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: bt_gpio_resetb not provided in device tree\n\0".as_ptr()) as *const u8), ((b"get_gpio_dt_pinfo\0".as_ptr()) as *const u8)) };
    }
    (*(pwr_data)).bt_gpio_sw_ctrl = of_get_named_gpio(((child) as *const device_node), ((b"qcom,bt-sw-ctrl-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(pwr_data)).bt_gpio_sw_ctrl) < ((0 as i32))) {
        { {
}
_printk(((b"\x014bt-sw-ctrl-gpio not provided in devicetree\n\0".as_ptr()) as *const u8)) };
    }
    (*(pwr_data)).bt_gpio_fmd_clk_ctrl = of_get_named_gpio(((child) as *const device_node), ((b"qcom,bt-fmd-clk-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(pwr_data)).bt_gpio_fmd_clk_ctrl) < ((0 as i32))) {
        { {
}
_printk(((b"\x014bt-fmd-clk-gpio not provided in devicetree\n\0".as_ptr()) as *const u8)) };
    }
    ret = of_property_read_u32(((child) as *const device_node), ((b"mpm_wake_set_gpios\0".as_ptr()) as *const u8), (((((&raw mut (*(pwr_data)).sw_cntrl_gpio)) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x014sw_cntrl-gpio not provided in devicetree\n\0".as_ptr()) as *const u8)) };
    }
    if (!(__kforge_is_err(((pinctrl1) as *const core::ffi::c_void)))) {
        sw_ctrl = pinctrl_lookup_state(pinctrl1, ((b"sw_ctrl\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((sw_ctrl) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((sw_ctrl) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013Failed to get sw_ctrl state, err = %d\n\0".as_ptr()) as *const u8), ret) };
        } else {
            ret = pinctrl_select_state(pinctrl1, sw_ctrl);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013Failed to select sw_ctrl state, err = %d\n\0".as_ptr()) as *const u8), ret) };
            }
        }
        bt_en = pinctrl_lookup_state(pinctrl1, ((b"bt_en\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((bt_en) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((bt_en) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013Failed to get bt_en state, err = %d\n\0".as_ptr()) as *const u8), ret) };
        } else {
            ret = pinctrl_select_state(pinctrl1, bt_en);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013Failed to select bt_en state, err = %d\n\0".as_ptr()) as *const u8), ret) };
            }
        }
    } else {
        { {
}
_printk(((b"\x013%s: pinctrl is null\n\0".as_ptr()) as *const u8), ((b"get_gpio_dt_pinfo\0".as_ptr()) as *const u8)) };
    }
    (*(pwr_data)).bt_gpio_debug = of_get_named_gpio(((child) as *const device_node), ((b"qcom,bt-debug-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(pwr_data)).bt_gpio_debug) < ((0 as i32))) {
        { {
}
_printk(((b"\x014bt-debug-gpio not provided in devicetree\n\0".as_ptr()) as *const u8)) };
    }
    (*(pwr_data)).xo_gpio_clk = of_get_named_gpio(((child) as *const device_node), ((b"qcom,xo-clk-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(pwr_data)).xo_gpio_clk) < ((0 as i32))) {
        { {
}
_printk(((b"\x014xo-clk-gpio not provided in devicetree\n\0".as_ptr()) as *const u8)) };
    }
    return (1 as i32);
}

// source line 1638
unsafe extern "C" fn get_power_dt_pinfo(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut data: *const pwr_data = ((of_device_get_match_data((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *const pwr_data);
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x013%s: failed to get dev node\n\0".as_ptr()) as *const u8), ((b"get_power_dt_pinfo\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(pwr_data)).compatible)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw const (*(data)).compatible)) as *const [u8; 32])) as *const core::ffi::c_void), (((32 as i32)) as u64));
    (*(pwr_data)).bt_vregs = (*(data)).bt_vregs;
    (*(pwr_data)).bt_num_vregs = (*(data)).bt_num_vregs;
    if (*(pwr_data)).is_ganges_dt {
        (*(pwr_data)).uwb_vregs = (*(data)).uwb_vregs;
        (*(pwr_data)).platform_vregs = (*(data)).platform_vregs;
        (*(pwr_data)).uwb_num_vregs = (*(data)).uwb_num_vregs;
        (*(pwr_data)).platform_num_vregs = (*(data)).platform_num_vregs;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pwr_data)).bt_num_vregs))) { break '__kf_loop_1; }
            rc = dt_parse_vreg_info((((&raw mut (*(pdev)).dev)) as *mut device), (*(pwr_data)).bt_of_node, (((((*(pwr_data)).bt_vregs).wrapping_offset((i) as isize))) as *mut vreg_data));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    if (*(pwr_data)).is_ganges_dt {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(pwr_data)).platform_num_vregs))) { break '__kf_loop_2; }
                if is_wlan_mx_buck((((((*(pwr_data)).platform_vregs).wrapping_offset((i) as isize))) as *mut vreg_data)) {
                    (*(pwr_data)).wlan_vregs = (((((*(pwr_data)).platform_vregs).wrapping_offset((i) as isize))) as *mut vreg_data);
                    { let __lp = ((&raw mut (*(pwr_data)).platform_num_vregs)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    { {
}
_printk(((b"\x013%s: Found wlan regulator for FMD Operations '%s'\n\0".as_ptr()) as *const u8), ((b"get_power_dt_pinfo\0".as_ptr()) as *const u8), (*((*(pwr_data)).wlan_vregs)).name) };
                }
                rc = dt_parse_vreg_info((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((((*(pwr_data)).platform_vregs).wrapping_offset((i) as isize))) as *mut vreg_data));
                if (rc) != 0 {
                    return rc;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(pwr_data)).uwb_num_vregs))) { break '__kf_loop_3; }
                rc = dt_parse_vreg_info((((&raw mut (*(pdev)).dev)) as *mut device), (*(pwr_data)).uwb_of_node, (((((*(pwr_data)).uwb_vregs).wrapping_offset((i) as isize))) as *mut vreg_data));
                if (rc) != 0 {
                    return rc;
                }
            }
        }
        { {
}
_printk(((b"\x016%s: platform_name = %s: bt_num_vregs =%d uwb_num_vregs =%d platform_num_vregs=%d\n\0".as_ptr()) as *const u8), ((b"get_power_dt_pinfo\0".as_ptr()) as *const u8), (((&raw mut (*(pwr_data)).compatible)) as *mut u8), (*(pwr_data)).bt_num_vregs, (*(pwr_data)).uwb_num_vregs, (*(pwr_data)).platform_num_vregs) };
    } else {
        { {
}
_printk(((b"\x016%s: platform_name = %s: bt_num_vregs =%d\n\0".as_ptr()) as *const u8), ((b"get_power_dt_pinfo\0".as_ptr()) as *const u8), (((&raw mut (*(pwr_data)).compatible)) as *mut u8), (*(pwr_data)).bt_num_vregs) };
    }
    return rc;
}

// source line 1704
unsafe extern "C" fn bt_power_populate_dt_pinfo(mut pdev: *mut platform_device) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    if (!(!(pwr_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (*(pwr_data)).is_ganges_dt {
        {
            of_node = of_get_next_available_child(((((*(pdev)).dev).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((((*(pdev)).dev).of_node) as *const device_node), of_node); of_node = __v; __v }; }
                if !(((of_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                if (!((strcmp((*(of_node)).name, ((b"bt_ganges\0".as_ptr()) as *const u8))) != 0)) {
                    (*(pwr_data)).bt_of_node = of_node;
                    { {
}
_printk(((b"\x016%s: %s device node found\n\0".as_ptr()) as *const u8), ((b"bt_power_populate_dt_pinfo\0".as_ptr()) as *const u8), (*((*(pwr_data)).bt_of_node)).name) };
                } else {
                    if (!((strcmp((*(of_node)).name, ((b"uwb_ganges\0".as_ptr()) as *const u8))) != 0)) {
                        (*(pwr_data)).uwb_of_node = of_node;
                        { {
}
_printk(((b"\x016%s: %s device node found\n\0".as_ptr()) as *const u8), ((b"bt_power_populate_dt_pinfo\0".as_ptr()) as *const u8), (*((*(pwr_data)).uwb_of_node)).name) };
                    }
                }
            }
        }
    }
    rc = get_power_dt_pinfo(pdev);
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    get_gpio_dt_pinfo(pdev);
    bt_dt_parse_clk_info((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*(pwr_data)).bt_chip_clk)) as *mut *mut bt_power_clk_data));
    (*(pwr_data)).power_setup = Some(power_regulators);
    return (0 as i32);
}

// source line 1737
unsafe extern "C" fn bt_power_pdc_init_params(mut pdata: *mut platform_pwr_data) {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (((&raw mut (*((*(pdata)).pdev)).dev)) as *mut device);
    (*(pdata)).pdc_init_table_len = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"qcom,pdc_init_table\0".as_ptr()) as *const u8));
    if (((*(pdata)).pdc_init_table_len) > ((0 as i32))) {
        (*(pdata)).pdc_init_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(pdata)).pdc_init_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(pdata)).pdc_init_table_len) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        ret = of_property_read_string_array((((*(dev)).of_node) as *const device_node), ((b"qcom,pdc_init_table\0".as_ptr()) as *const u8), (*(pdata)).pdc_init_table, (((*(pdata)).pdc_init_table_len) as u64));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013Failed to get PDC Init Table\n\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x016PDC Init table configured\n\0".as_ptr()) as *const u8)) };
        }
    } else {
        (0 as i32);
    }
}

// source line 1757
unsafe extern "C" fn bt_signal_handler(mut w_arg: *mut work_struct) {
    let mut siginfo: kernel_siginfo = core::mem::zeroed::<kernel_siginfo>();
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (siginfo))) as *mut kernel_siginfo)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    (siginfo).si_signo = (29 as i32);
    (siginfo).si_code = ((1 as i32)).wrapping_neg();
    ((((siginfo)._sifields)._rt)._sigval).sival_int = (((*(pwr_data)).wrkq_signal_state) as i32);
    rc = send_sig_info((siginfo).si_signo, (((&raw mut (siginfo))) as *mut kernel_siginfo), (*(pwr_data)).reftask_bt);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: failed (%d) to send SIG to HAL(%d)\n\0".as_ptr()) as *const u8), ((b"bt_signal_handler\0".as_ptr()) as *const u8), rc, (*((*(pwr_data)).reftask_bt)).pid) };
    } else {
        { {
}
_printk(((b"\x013%s: Signal to BT HAL (PID-%d) succesfull\n\0".as_ptr()) as *const u8), ((b"bt_signal_handler\0".as_ptr()) as *const u8), (*((*(pwr_data)).reftask_bt)).pid) };
    }
}

// source line 1775
unsafe extern "C" fn uwb_signal_handler(mut w_arg: *mut work_struct) {
    let mut siginfo: kernel_siginfo = core::mem::zeroed::<kernel_siginfo>();
    let mut rc: i32 = (0 as i32);
    memset((((((&raw mut (siginfo))) as *mut kernel_siginfo)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    (siginfo).si_signo = (29 as i32);
    (siginfo).si_code = ((1 as i32)).wrapping_neg();
    ((((siginfo)._sifields)._rt)._sigval).sival_int = (((*(pwr_data)).wrkq_signal_state) as i32);
    rc = send_sig_info((siginfo).si_signo, (((&raw mut (siginfo))) as *mut kernel_siginfo), (*(pwr_data)).reftask_uwb);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: failed (%d) to send SIG to HAL(%d)\n\0".as_ptr()) as *const u8), ((b"uwb_signal_handler\0".as_ptr()) as *const u8), rc, (*((*(pwr_data)).reftask_uwb)).pid) };
    } else {
        { {
}
_printk(((b"\x013%s: Signal to UWB HAL (PID-%d) succesfull\n\0".as_ptr()) as *const u8), ((b"uwb_signal_handler\0".as_ptr()) as *const u8), (*((*(pwr_data)).reftask_uwb)).pid) };
    }
}

// source line 1793
unsafe extern "C" fn bt_power_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut itr: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut devi: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rc: i32 = 0 as i32;
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free_pdata: {
        ret = (0 as i32);
        {
            itr = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __nv }; }
                if !(((itr) < ((36 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset((itr) as isize)) = ((2 as i32)).wrapping_neg();
                (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset((itr) as isize)) = ((2 as i32)).wrapping_neg();
                (*((((&raw mut (power_src).uwb_state)) as *mut i32)).wrapping_offset((itr) as isize)) = ((2 as i32)).wrapping_neg();
            }
        }
        pwr_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((760u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((760u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut platform_pwr_data);
        if (!(!(pwr_data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(pwr_data)).pdev = pdev;
        (*(pwr_data)).reftask_bt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        (*(pwr_data)).reftask_uwb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        devi = (((&raw mut (*((*(pwr_data)).pdev)).dev)) as *mut device);
        rc = (0 as i32);
        { {
}
_printk(((b"\x016%s: Get FMD nvmem-cells\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
        (*(pwr_data)).nvmem_cell_fmd_set = devm_nvmem_cell_get(devi, ((b"fmd_set\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(pwr_data)).nvmem_cell_fmd_set) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(pwr_data)).nvmem_cell_fmd_set) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013%s:Failed to get fmd_set nvmem-cells %d\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8), rc) };
            { {
}
_printk(((b"\x013%s:Skip, Reading of other 2 Cells have no use\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
            (*(pwr_data)).nvmem_cell_fmd_chg_pon = (*(pwr_data)).nvmem_cell_fmd_set;
            (*(pwr_data)).nvmem_cell_fmd_cnt2_stop = (*(pwr_data)).nvmem_cell_fmd_set;
        } else {
            { {
}
_printk(((b"\x016%s: Got fmd_set nvmem-cells\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
            (*(pwr_data)).nvmem_cell_fmd_chg_pon = devm_nvmem_cell_get(devi, ((b"fmd_chg_pon\0".as_ptr()) as *const u8));
            if __kforge_is_err((((*(pwr_data)).nvmem_cell_fmd_chg_pon) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*(pwr_data)).nvmem_cell_fmd_chg_pon) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013%s:Failed to get fmd_chg_pon nvmem-cells %d\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8), rc) };
            } else {
                { {
}
_printk(((b"\x016%s: Got fmd_chg_pon nvmem-cells\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
            }
            (*(pwr_data)).nvmem_cell_fmd_cnt2_stop = devm_nvmem_cell_get(devi, ((b"fmd_cnt2_stop\0".as_ptr()) as *const u8));
            if __kforge_is_err((((*(pwr_data)).nvmem_cell_fmd_cnt2_stop) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*(pwr_data)).nvmem_cell_fmd_cnt2_stop) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013%s:Failed to get fmd_cnt2_stop nvmem-cells %d\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8), rc) };
            } else {
                { {
}
_printk(((b"\x016%s: Got fmd_cnt2_stop nvmem-cells\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
            }
        }
        { {
}
_printk(((b"\x016%s: FMD nvmem-cells read completed\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
        (*(pwr_data)).is_ganges_dt = (((((of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,peach-bt\0".as_ptr()) as *const u8))) as i32)) != 0) || ((((of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wcn786x\0".as_ptr()) as *const u8))) as i32)) != 0));
        { {
}
_printk(((b"\x016%s: is_ganges_dt = %d\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8), (((*(pwr_data)).is_ganges_dt) as i32)) };
        (*(pwr_data)).workq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"workq\0".as_ptr()) as *const u8), (((272 as i32)) as u32), (1024 as i32));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"workq\0".as_ptr()) as *const u8), (((272 as i32)) as u32), (1024 as i32));
}
_res__1 } };
        if (!(!((*(pwr_data)).workq).is_null())) {
            { {
}
_printk(((b"\x013%s: Failed to creat the Work Queue (workq)\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        }
        {
            {
                __init_work((((&raw mut (*(pwr_data)).uwb_wq)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(pwr_data)).uwb_wq)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pwr_data)).uwb_wq)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(pwr_data)).uwb_wq)) as *mut work_struct))).func = Some(uwb_signal_handler);
            }
        }
        {
            {
                __init_work((((&raw mut (*(pwr_data)).bt_wq)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(pwr_data)).bt_wq)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pwr_data)).bt_wq)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(pwr_data)).bt_wq)) as *mut work_struct))).func = Some(bt_signal_handler);
            }
        }
        {
            {
                __init_work((((&raw mut (*(pwr_data)).wq_pwr_voting)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(pwr_data)).wq_pwr_voting)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pwr_data)).wq_pwr_voting)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(pwr_data)).wq_pwr_voting)) as *mut work_struct))).func = Some(bt_power_vote);
            }
        }
        {
            itr = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __old }; }
                if !(((itr) < ((10 as i32)))) { break '__kf_loop_2; }
                {
                    __init_waitqueue_head((((((((&raw mut (*(pwr_data)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((itr) as isize))) as *mut wait_queue_head), ((b"&pwr_data->rsp_wait_q[itr]\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                }
            }
        }
        skb_queue_head_init((((&raw mut (*(pwr_data)).rxq)) as *mut sk_buff_head));
        {
            __mutex_init((((&raw mut (*(pwr_data)).pwr_mtx)) as *mut mutex), ((b"&pwr_data->pwr_mtx\0".as_ptr()) as *const u8), (((&raw mut (__key__6))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex), ((b"&pwr_data->btpower_state.state_machine_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__7))) as *mut lock_class_key));
        }
        ((*(pwr_data)).btpower_state).power_state = (0 as u32);
        ((*(pwr_data)).btpower_state).retention_mode = (0 as u32);
        ((*(pwr_data)).btpower_state).grant_state = (0 as u32);
        ((*(pwr_data)).btpower_state).grant_pending = (((1 as i32)) as u32);
        perisec_cnss_bt_hw_disable_check(pwr_data);
        if !(((*(pdev)).dev).of_node).is_null() {
            ret = bt_power_populate_dt_pinfo(pdev);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s, Failed to populate device tree info\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
                break '__lbl_free_pdata;
            }
            if ((*(pwr_data)).bt_sec_hw_disable) != 0 {
                { {
}
_printk(((b"\x016%s: bt is in secure mode\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016 %s:send platform data of btpower\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
                ((*(pdev)).dev).platform_data = ((pwr_data) as *mut core::ffi::c_void);
            }
        } else {
            if !(((*(pdev)).dev).platform_data).is_null() {
                if (!(((*(((((*(pdev)).dev).platform_data) as *mut platform_pwr_data))).power_setup).is_some())) {
                    (*(((((*(pdev)).dev).platform_data) as *mut platform_pwr_data))).power_setup = Some(power_regulators);
                }
                memcpy(((pwr_data) as *mut core::ffi::c_void), ((((*(pdev)).dev).platform_data) as *const core::ffi::c_void), (760u64));
            } else {
                { {
}
_printk(((b"\x013%s: Failed to get platform data\n\0".as_ptr()) as *const u8), ((b"bt_power_probe\0".as_ptr()) as *const u8)) };
                break '__lbl_free_pdata;
            }
        }
        if ((btpower_rfkill_probe(pdev)) < ((0 as i32))) {
            break '__lbl_free_pdata;
        }
        bt_power_pdc_init_params(pwr_data);
        btpower_aop_mbox_init(pwr_data);
        probe_finished = ((1 as i32)) != 0;
        return (0 as i32);
    } // label: free_pdata
    kfree(((pwr_data) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1930
unsafe extern "C" fn bt_power_remove(mut pdev: *mut platform_device) {
    {  };
    probe_finished = ((0 as i32)) != 0;
    btpower_rfkill_remove(pdev);
    bt_power_vreg_put();
    if (*(pwr_data)).is_ganges_dt {
        destroy_workqueue((*(pwr_data)).workq);
    }
    kfree(((pwr_data) as *const core::ffi::c_void));
}

// source line 1941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_register_slimdev(mut dev: *mut device) -> i32 {
    (0 as i32);
    if (((!(!(pwr_data).is_null()))) || (((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))))) {
        { {
}
_printk(((b"\x013%s: Failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"btpower_register_slimdev\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(pwr_data)).slim_dev = dev;
    return (0 as i32);
}

// source line 1953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_get_chipset_version() -> i32 {
    (0 as i32);
    return soc_id;
}

// source line 1960
unsafe extern "C" fn set_pwr_srcs_status(mut handle: *mut vreg_data, mut core_type: i32) {
    let mut power_src_state: i32 = 0 as i32;
    if (!(!(handle).is_null())) {
        { {
}
_printk(((b"\x013%s: invalid handler received\n\0".as_ptr()) as *const u8), ((b"set_pwr_srcs_status\0".as_ptr()) as *const u8)) };
        return;
    }
    if (*(handle)).is_enabled {
        power_src_state = regulator_get_voltage((*(handle)).reg);
    } else {
        power_src_state = ((1 as i32)).wrapping_neg();
    }
    match ((core_type) as i128) {
        0 => '__kf_sw_1: {
            (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset((((*(handle)).indx).crash) as isize)) = power_src_state;
            if ((power_src_state) != (((1 as i32)).wrapping_neg())) {
                { {
}
_printk(((b"\x013%s(%p) value(%d)\n\0".as_ptr()) as *const u8), (*(handle)).name, handle, (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset((((*(handle)).indx).crash) as isize))) };
            } else {
                { {
}
_printk(((b"\x013%s:%s is_enabled: %d\n\0".as_ptr()) as *const u8), ((b"set_pwr_srcs_status\0".as_ptr()) as *const u8), (*(handle)).name, (((*(handle)).is_enabled) as i32)) };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*((((&raw mut (power_src).uwb_state)) as *mut i32)).wrapping_offset((((*(handle)).indx).crash) as isize)) = power_src_state;
            if ((power_src_state) != (((1 as i32)).wrapping_neg())) {
                { {
}
_printk(((b"\x013%s(%p) value(%d)\n\0".as_ptr()) as *const u8), (*(handle)).name, handle, (*((((&raw mut (power_src).uwb_state)) as *mut i32)).wrapping_offset((((*(handle)).indx).crash) as isize))) };
            } else {
                { {
}
_printk(((b"\x013%s:%s is_enabled: %d\n\0".as_ptr()) as *const u8), ((b"set_pwr_srcs_status\0".as_ptr()) as *const u8), (*(handle)).name, (((*(handle)).is_enabled) as i32)) };
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset((((*(handle)).indx).crash) as isize)) = power_src_state;
            if ((power_src_state) != (((1 as i32)).wrapping_neg())) {
                { {
}
_printk(((b"\x013%s(%p) value(%d)\n\0".as_ptr()) as *const u8), (*(handle)).name, handle, (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset((((*(handle)).indx).crash) as isize))) };
            } else {
                { {
}
_printk(((b"\x013%s:%s is_enabled: %d\n\0".as_ptr()) as *const u8), ((b"set_pwr_srcs_status\0".as_ptr()) as *const u8), (*(handle)).name, (((*(handle)).is_enabled) as i32)) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: invalid core type received = %d\n\0".as_ptr()) as *const u8), ((b"set_pwr_srcs_status\0".as_ptr()) as *const u8), core_type) };
            break '__kf_sw_1;
        },
    }
}

// source line 2012
#[inline(always)]
unsafe extern "C" fn update_pwr_state(mut state: i32) {
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    ((*(pwr_data)).btpower_state).power_state = ((state) as u32);
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
}

// source line 2019
#[inline(always)]
unsafe extern "C" fn get_pwr_state() -> i32 {
    let mut state: i32 = 0 as i32;
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    state = ((((*(pwr_data)).btpower_state).power_state) as i32);
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    return state;
}

// source line 2028
#[inline(always)]
unsafe extern "C" fn btpower_set_retenion_mode_state(mut state: i32) {
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    ((*(pwr_data)).btpower_state).retention_mode = ((state) as u32);
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
}

// source line 2035
#[inline(always)]
unsafe extern "C" fn btpower_get_retenion_mode_state() -> i32 {
    let mut state: i32 = 0 as i32;
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    state = ((((*(pwr_data)).btpower_state).retention_mode) as i32);
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    return state;
}

// source line 2044
#[inline(always)]
unsafe extern "C" fn btpower_set_grant_pending_state(mut state: u32) {
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    ((*(pwr_data)).btpower_state).grant_pending = state;
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
}

// source line 2051
#[inline(always)]
unsafe extern "C" fn btpower_get_grant_pending_state() -> u32 {
    let mut state: u32 = 0 as u32;
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    state = ((*(pwr_data)).btpower_state).grant_pending;
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    return state;
}

// source line 2060
#[inline(always)]
unsafe extern "C" fn btpower_set_grant_state(mut state: u32) {
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    ((*(pwr_data)).btpower_state).grant_state = state;
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
}

// source line 2067
#[inline(always)]
unsafe extern "C" fn btpower_get_grant_state() -> u32 {
    let mut state: u32 = 0 as u32;
    mutex_lock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    state = ((*(pwr_data)).btpower_state).grant_state;
    mutex_unlock((((&raw mut ((*(pwr_data)).btpower_state).state_machine_lock)) as *mut mutex));
    return state;
}

// source line 2076
unsafe extern "C" fn get_sub_state() -> i32 {
    return (((*(pwr_data)).sub_state) as i32);
}

// source line 2081
unsafe extern "C" fn update_sub_state(mut state: i32) {
    (*(pwr_data)).sub_state = ((state) as u32);
}

// source line 2086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn power_enable(mut SubSystemType: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    match ((get_pwr_state()) as i128) {
        0 => '__kf_sw_1: {
            ret = power_regulators((2 as i32), (1 as i32));
            if ((SubSystemType) == ((((1 as i32)) as u32))) {
                ret = power_regulators((0 as i32), (1 as i32));
                update_pwr_state((1 as i32));
            } else {
                ret = power_regulators((1 as i32), (1 as i32));
                update_pwr_state((2 as i32));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((SubSystemType) == ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: BT Regulators already Voted-On\n\0".as_ptr()) as *const u8), ((b"power_enable\0".as_ptr()) as *const u8)) };
                return (0 as i32);
            }
            ret = power_regulators((1 as i32), (1 as i32));
            update_pwr_state((3 as i32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((SubSystemType) == ((((2 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: UWB Regulators already Voted-On\n\0".as_ptr()) as *const u8), ((b"power_enable\0".as_ptr()) as *const u8)) };
                return (0 as i32);
            }
            ret = power_regulators((0 as i32), (1 as i32));
            update_pwr_state((3 as i32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: Both BT and UWB Regulators already Voted-On\n\0".as_ptr()) as *const u8), ((b"power_enable\0".as_ptr()) as *const u8)) };
            return (0 as i32);
        },
        _ => {}
    }
    return ret;
}

// source line 2127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn send_signal_to_subsystem(mut SubSystemType: i32, mut state: i32) {
    (*(pwr_data)).wrkq_signal_state = ((state) as u32);
    if ((SubSystemType) == ((1 as i32))) {
        if (!(!((*(pwr_data)).reftask_bt).is_null())) {
            { {
}
_printk(((b"\x013%s: BT client is not register to send signal\n\0".as_ptr()) as *const u8), ((b"send_signal_to_subsystem\0".as_ptr()) as *const u8)) };
            return;
        }
        queue_work((*(pwr_data)).workq, (((&raw mut (*(pwr_data)).bt_wq)) as *mut work_struct));
    } else {
        if (!(!((*(pwr_data)).reftask_uwb).is_null())) {
            { {
}
_printk(((b"\x013%s: UWB client is not register to send signal\n\0".as_ptr()) as *const u8), ((b"send_signal_to_subsystem\0".as_ptr()) as *const u8)) };
            return;
        }
        queue_work((*(pwr_data)).workq, (((&raw mut (*(pwr_data)).uwb_wq)) as *mut work_struct));
    }
}

// source line 2147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn power_disable(mut SubSystemType: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ret_mode_state: i32 = btpower_get_retenion_mode_state();
    let mut grant_state: u32 = btpower_get_grant_state();
    let mut grant_pending: u32 = btpower_get_grant_pending_state();
    match ((get_pwr_state()) as i128) {
        0 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: both BT and UWB regulators already voted-Off\n\0".as_ptr()) as *const u8), ((b"power_disable\0".as_ptr()) as *const u8)) };
            return (0 as i32);
        },
        3 => '__kf_sw_1: {
            if ((SubSystemType) == ((((1 as i32)) as u32))) {
                ret = power_regulators((0 as i32), (0 as i32));
                update_pwr_state((2 as i32));
                if ((ret_mode_state) == ((5 as i32))) {
                    btpower_set_retenion_mode_state((3 as i32));
                } else {
                    if ((ret_mode_state) == ((1 as i32))) {
                        btpower_set_retenion_mode_state((0 as i32));
                    }
                }
                if ((get_sub_state()) == ((1 as i32))) {
                    send_signal_to_subsystem((2 as i32), (2 as i32));
                }
                if ((grant_state) == ((((2 as i32)) as u32))) {
                    if ((grant_pending) == ((((5 as i32)) as u32))) {
                        send_signal_to_subsystem((2 as i32), (262145 as i32));
                        btpower_set_grant_state((((3 as i32)) as u32));
                    } else {
                        btpower_set_grant_state((0 as u32));
                    }
                }
                if ((grant_pending) == ((((4 as i32)) as u32))) {
                    btpower_set_grant_pending_state((((1 as i32)) as u32));
                }
            } else {
                ret = power_regulators((1 as i32), (0 as i32));
                update_pwr_state((1 as i32));
                if ((ret_mode_state) == ((5 as i32))) {
                    btpower_set_retenion_mode_state((1 as i32));
                } else {
                    if ((ret_mode_state) == ((3 as i32))) {
                        btpower_set_retenion_mode_state((0 as i32));
                    }
                }
                if ((get_sub_state()) == ((3 as i32))) {
                    send_signal_to_subsystem((1 as i32), (131074 as i32));
                }
                if ((grant_state) == ((((3 as i32)) as u32))) {
                    if ((grant_pending) == ((((4 as i32)) as u32))) {
                        send_signal_to_subsystem((1 as i32), (262145 as i32));
                        btpower_set_grant_state((((2 as i32)) as u32));
                    } else {
                        btpower_set_grant_state((0 as u32));
                    }
                }
                if ((grant_pending) == ((((5 as i32)) as u32))) {
                    btpower_set_grant_pending_state((((1 as i32)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((SubSystemType) == ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: BT Regulator already Voted-Off\n\0".as_ptr()) as *const u8), ((b"power_disable\0".as_ptr()) as *const u8)) };
                return (0 as i32);
            }
            ret = power_regulators((1 as i32), (0 as i32));
            ret = power_regulators((2 as i32), (0 as i32));
            update_pwr_state((0 as i32));
            update_sub_state((0 as i32));
            btpower_set_retenion_mode_state((0 as i32));
            btpower_set_grant_state((0 as u32));
            btpower_set_grant_pending_state((((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((SubSystemType) == ((((2 as i32)) as u32))) {
                { {
}
_printk(((b"\x013%s: UWB Regulator already Voted-Off\n\0".as_ptr()) as *const u8), ((b"power_disable\0".as_ptr()) as *const u8)) };
                return (0 as i32);
            }
            ret = power_regulators((0 as i32), (0 as i32));
            ret = power_regulators((2 as i32), (0 as i32));
            update_pwr_state((0 as i32));
            update_sub_state((0 as i32));
            btpower_set_retenion_mode_state((0 as i32));
            btpower_set_grant_state((0 as u32));
            btpower_set_grant_pending_state((((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 2232
unsafe extern "C" fn client_state_notified(mut SubSystemType: i32) -> i32 {
    if ((get_sub_state()) != ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: SSR is already running on other Sub-system\n\0".as_ptr()) as *const u8), ((b"client_state_notified\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    if ((SubSystemType) == ((1 as i32))) {
        update_sub_state((1 as i32));
        if ((get_pwr_state()) == ((3 as i32))) {
            send_signal_to_subsystem((2 as i32), (1 as i32));
        }
    } else {
        update_sub_state((3 as i32));
        if ((get_pwr_state()) == ((3 as i32))) {
            send_signal_to_subsystem((1 as i32), (131073 as i32));
        }
    }
    return (0 as i32);
}

// source line 2252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_register_client(mut client: i32, mut cmd: i32) {
    if ((cmd) == ((5 as i32))) {
        (*(pwr_data)).reftask_bt = get_current();
        { {
}
_printk(((b"\x016%s: Registering BT Service(PID-%d) with Power driver\n\0".as_ptr()) as *const u8), ((b"btpower_register_client\0".as_ptr()) as *const u8), (*((*(pwr_data)).reftask_bt)).tgid) };
        return;
    } else {
        if ((cmd) == ((6 as i32))) {
            (*(pwr_data)).reftask_uwb = get_current();
            { {
}
_printk(((b"\x016%s: Registering UWB Service(PID-%d) with Power driver\n\0".as_ptr()) as *const u8), ((b"btpower_register_client\0".as_ptr()) as *const u8), (*((*(pwr_data)).reftask_uwb)).tgid) };
            return;
        }
    }
    if ((client) == ((1 as i32))) {
        client_state_notified((1 as i32));
    } else {
        client_state_notified((2 as i32));
    }
}

// source line 2272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_power_src_val() {
    let mut itr: i32 = (0 as i32);
    (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((17 as i32)) as isize)) = gpio_get_value((((*(pwr_data)).bt_gpio_sw_ctrl) as u32));
    (*((((&raw mut (power_src).platform_state)) as *mut i32)).wrapping_offset(((16 as i32)) as isize)) = gpio_get_value((((*(pwr_data)).bt_gpio_sys_rst) as u32));
    {
        itr = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __old }; }
            if !(((itr) < ((*(pwr_data)).bt_num_vregs))) { break '__kf_loop_1; }
            set_pwr_srcs_status((((((*(pwr_data)).bt_vregs).wrapping_offset((itr) as isize))) as *mut vreg_data), (0 as i32));
        }
    }
    {
        itr = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __old }; }
            if !(((itr) < ((*(pwr_data)).platform_num_vregs))) { break '__kf_loop_2; }
            set_pwr_srcs_status((((((*(pwr_data)).platform_vregs).wrapping_offset((itr) as isize))) as *mut vreg_data), (2 as i32));
        }
    }
    {
        itr = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __old }; }
            if !(((itr) < ((*(pwr_data)).uwb_num_vregs))) { break '__kf_loop_3; }
            set_pwr_srcs_status((((((*(pwr_data)).uwb_vregs).wrapping_offset((itr) as isize))) as *mut vreg_data), (1 as i32));
        }
    }
}

// source line 2292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_retenion(mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut current_pwr_state: i32 = get_pwr_state();
    let mut retention_mode_state: i32 = btpower_get_retenion_mode_state();
    if ((current_pwr_state) == ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: invalid retention_mode request\0".as_ptr()) as *const u8), ((b"btpower_retenion\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    ret = power_regulators((if ((client) == ((((4 as i32)) as u32))) { (0 as i32) } else { (1 as i32) }), (2 as i32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    if ((((((current_pwr_state) == ((1 as i32)))) || (((current_pwr_state) == ((2 as i32)))))) && (((retention_mode_state) == ((0 as i32))))) {
        ret = power_regulators((2 as i32), (2 as i32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        btpower_set_retenion_mode_state((if ((client) == ((((4 as i32)) as u32))) { (1 as i32) } else { (3 as i32) }));
    } else {
        if ((((current_pwr_state) == ((3 as i32)))) && (((retention_mode_state) == ((0 as i32))))) {
            btpower_set_retenion_mode_state((if ((client) == ((((4 as i32)) as u32))) { (1 as i32) } else { (3 as i32) }));
        } else {
            if ((((current_pwr_state) == ((3 as i32)))) && (((((retention_mode_state) == ((1 as i32)))) || (((retention_mode_state) == ((3 as i32))))))) {
                ret = power_regulators((2 as i32), (2 as i32));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                btpower_set_retenion_mode_state((5 as i32));
            } else {
                if ((((retention_mode_state) == ((4 as i32)))) || (((retention_mode_state) == ((2 as i32))))) {
                    ret = power_regulators((2 as i32), (2 as i32));
                    if ((ret) < ((0 as i32))) {
                        return ret;
                    }
                    btpower_set_retenion_mode_state((5 as i32));
                }
            }
        }
    }
    return ret;
}

// source line 2334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_off(mut client: u32) -> i32 {
    return power_disable((((if ((client) == ((((1 as i32)) as u32))) { (1 as i32) } else { (2 as i32) })) as u32));
}

// source line 2339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_on(mut client: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut current_ssr_state: i32 = get_sub_state();
    let mut retention_mode_state: i32 = btpower_get_retenion_mode_state();
    if ((((retention_mode_state) == ((3 as i32)))) || (((retention_mode_state) == ((1 as i32))))) {
        ret = platform_regulators_pwr((3 as i32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        if ((retention_mode_state) == ((1 as i32))) {
            btpower_set_retenion_mode_state((2 as i32));
        } else {
            btpower_set_retenion_mode_state((4 as i32));
        }
    }
    if ((current_ssr_state) != ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: %s not allowing to power on\n\0".as_ptr()) as *const u8), ((b"btpower_on\0".as_ptr()) as *const u8), ConvertSsrStatusToString(current_ssr_state)) };
        return ((1 as i32)).wrapping_neg();
    }
    ret = power_enable((((if ((client) == ((0 as u32))) { (1 as i32) } else { (2 as i32) })) as u32));
    if (!((ret) != 0)) {
        ret = get_pwr_state();
    }
    return ret;
}

// source line 2372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn STREAM_TO_UINT32(mut skb: *mut sk_buff) -> i32 {
    return (((((((((*((*(skb)).data).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*((*(skb)).data).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((*(skb)).data).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((*(skb)).data).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))));
}

// source line 2378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_access_ctrl(mut request: u32) -> i32 {
    let mut grant_state: u32 = btpower_get_grant_state();
    let mut grant_pending: u32 = btpower_get_grant_pending_state();
    let mut current_ssr_state: i32 = get_sub_state();
    if ((((current_ssr_state) != ((0 as i32)))) && (((((request) == ((((6 as i32)) as u32)))) || (((request) == ((((7 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013%s: not allowing this request as %s\n\0".as_ptr()) as *const u8), ((b"btpower_access_ctrl\0".as_ptr()) as *const u8), ConvertSsrStatusToString(current_ssr_state)) };
        return ((-1i128) as i32);
    }
    if ((((grant_state) == ((0 as u32)))) && (((grant_pending) != ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013%s: access ctrl gone for toss, reseting it back\0".as_ptr()) as *const u8), ((b"btpower_access_ctrl\0".as_ptr()) as *const u8)) };
        grant_pending = (((1 as i32)) as u32);
        btpower_set_grant_pending_state((((1 as i32)) as u32));
    }
    if ((((request) == ((((6 as i32)) as u32)))) && (((grant_state) == ((0 as u32))))) {
        btpower_set_grant_state((((2 as i32)) as u32));
        return (0 as i32);
    } else {
        if ((((request) == ((((7 as i32)) as u32)))) && (((grant_state) == ((0 as u32))))) {
            btpower_set_grant_state((((3 as i32)) as u32));
            return (0 as i32);
        } else {
            if ((((request) == ((((6 as i32)) as u32)))) && (((grant_state) == ((((3 as i32)) as u32))))) {
                btpower_set_grant_pending_state((((4 as i32)) as u32));
                return (1 as i32);
            } else {
                if ((((request) == ((((7 as i32)) as u32)))) && (((grant_state) == ((((2 as i32)) as u32))))) {
                    btpower_set_grant_pending_state((((5 as i32)) as u32));
                    return (1 as i32);
                } else {
                    if ((((request) == ((((8 as i32)) as u32)))) && (((grant_state) == ((((2 as i32)) as u32))))) {
                        if ((grant_pending) == ((((5 as i32)) as u32))) {
                            if (!(!((*(pwr_data)).reftask_uwb).is_null())) {
                                { {
}
_printk(((b"\x013%s: UWB service got killed\n\0".as_ptr()) as *const u8), ((b"btpower_access_ctrl\0".as_ptr()) as *const u8)) };
                            } else {
                                send_signal_to_subsystem((2 as i32), (262145 as i32));
                                btpower_set_grant_state((((3 as i32)) as u32));
                            }
                            btpower_set_grant_pending_state((((1 as i32)) as u32));
                            return (2 as i32);
                        } else {
                            btpower_set_grant_state((0 as u32));
                            btpower_set_grant_pending_state((((1 as i32)) as u32));
                            return (2 as i32);
                        }
                    } else {
                        if ((((request) == ((((9 as i32)) as u32)))) && (((grant_state) == ((((3 as i32)) as u32))))) {
                            if ((grant_pending) == ((((4 as i32)) as u32))) {
                                if (!(!((*(pwr_data)).reftask_uwb).is_null())) {
                                    { {
}
_printk(((b"\x013%s: BT service got killed\n\0".as_ptr()) as *const u8), ((b"btpower_access_ctrl\0".as_ptr()) as *const u8)) };
                                } else {
                                    send_signal_to_subsystem((1 as i32), (262145 as i32));
                                    btpower_set_grant_state((((2 as i32)) as u32));
                                }
                            } else {
                                btpower_set_grant_state((0 as u32));
                            }
                            btpower_set_grant_pending_state((((1 as i32)) as u32));
                            return (2 as i32);
                        } else {
                            { {
}
_printk(((b"\x013%s: unhandled event\0".as_ptr()) as *const u8), ((b"btpower_access_ctrl\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
        }
    }
    return ((-1i128) as i32);
}

// source line 2445
unsafe extern "C" fn bt_power_vote(mut work: *mut work_struct) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut request: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__kf_loop_1: while ((1 as i32)) != 0 {
        mutex_lock((((&raw mut (*(pwr_data)).pwr_mtx)) as *mut mutex));
        if (!(!({ let __v: *mut sk_buff = skb_dequeue((((&raw mut (*(pwr_data)).rxq)) as *mut sk_buff_head)); skb = __v; __v }).is_null())) {
            mutex_unlock((((&raw mut (*(pwr_data)).pwr_mtx)) as *mut mutex));
            break '__kf_loop_1;
        }
        request = STREAM_TO_UINT32(skb);
        skb_pull(skb, (((4u64)) as u32));
        mutex_unlock((((&raw mut (*(pwr_data)).pwr_mtx)) as *mut mutex));
        { {
}
_printk(((b"\x016%s: Start %s %s, %s state access %s pending %s\n\0".as_ptr()) as *const u8), ((b"bt_power_vote\0".as_ptr()) as *const u8), ConvertPowerStatusToString(get_pwr_state()), ConvertSsrStatusToString(get_sub_state()), ConvertRetentionModeToString(btpower_get_retenion_mode_state()), ConvertGrantToString(btpower_get_grant_state()), ConvertGrantToString(btpower_get_grant_pending_state())) };
        if ((((request) == ((0 as i32)))) || (((request) == ((2 as i32))))) {
            ret = btpower_on(((request) as u32));
        } else {
            if ((((request) == ((3 as i32)))) || (((request) == ((1 as i32))))) {
                ret = btpower_off(((request) as u32));
            } else {
                if ((((request) == ((4 as i32)))) || (((request) == ((5 as i32))))) {
                    ret = btpower_retenion(((request) as u32));
                } else {
                    if ((((request) >= ((6 as i32)))) && (((request) <= ((9 as i32))))) {
                        ret = btpower_access_ctrl(((request) as u32));
                        { {
}
_printk(((b"\x016%s: grant status %s\0".as_ptr()) as *const u8), ((b"bt_power_vote\0".as_ptr()) as *const u8), ConvertGrantRetToString(ret)) };
                    }
                }
            }
        }
        { {
}
_printk(((b"\x016%s: Completed %s %s, %s state access %s pending %s\n\0".as_ptr()) as *const u8), ((b"bt_power_vote\0".as_ptr()) as *const u8), ConvertPowerStatusToString(get_pwr_state()), ConvertSsrStatusToString(get_sub_state()), ConvertRetentionModeToString(btpower_get_retenion_mode_state()), ConvertGrantToString(btpower_get_grant_state()), ConvertGrantToString(btpower_get_grant_pending_state())) };
        (*((((&raw mut (*(pwr_data)).wait_status)) as *mut i32)).wrapping_offset((request) as isize)) = ret;
        kfree_skb(skb);
        __wake_up((((((((&raw mut (*(pwr_data)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((request) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 2491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn schedule_client_voting(mut request: u32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut status: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut ret: i32 = 0 as i32;
    let mut req: u32 = 0 as u32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                req = request;
                mutex_lock((((&raw mut (*(pwr_data)).pwr_mtx)) as *mut mutex));
                skb = alloc_skb((((4u64)) as u32), (3264 as u32));
                if (!(!(skb).is_null())) {
                    { {
}
_printk(((b"\x013%s: Unable to create skbuff\n\0".as_ptr()) as *const u8), ((b"schedule_client_voting\0".as_ptr()) as *const u8)) };
                    mutex_unlock((((&raw mut (*(pwr_data)).pwr_mtx)) as *mut mutex));
                    return ((1 as i32)).wrapping_neg();
                }
                rsp_wait_q = (((((((&raw mut (*(pwr_data)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((((request) as u8)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(pwr_data)).wait_status)) as *mut i32)).wrapping_offset((((request) as u8)) as isize))) as *mut i32);
                (*(status)) = ((-2i128) as i32);
                skb_put_data(skb, (((((&raw mut (req))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32));
                skb_queue_tail((((&raw mut (*(pwr_data)).rxq)) as *mut sk_buff_head), skb);
                queue_work(system_highpri_wq, (((&raw mut (*(pwr_data)).wq_pwr_voting)) as *mut work_struct));
                mutex_unlock((((&raw mut (*(pwr_data)).pwr_mtx)) as *mut mutex));
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((600 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((*(status))) != (((-2i128) as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((600 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((*(status))) != (((-2i128) as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((*(status))) != (((-2i128) as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                { {
}
_printk(((b"\x013%s: %d\0".as_ptr()) as *const u8), ((b"schedule_client_voting\0".as_ptr()) as *const u8), (*(status))) };
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to vote %d due to timeout\0".as_ptr()) as *const u8), ((b"schedule_client_voting\0".as_ptr()) as *const u8), request) };
                    ret = ((110 as i32)).wrapping_neg();
                } else {
                    ret = (*(status));
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_handle_client_request(mut cmd: u32, mut arg: i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    { {
}
_printk(((b"\x016%s: Start of %s cmd request to %s.\n\0".as_ptr()) as *const u8), ((b"btpower_handle_client_request\0".as_ptr()) as *const u8), (if ((cmd) == ((((49069 as i32)) as u32))) { ((b"BT_CMD_PWR_CTRL\0".as_ptr()) as *mut u8) } else { ((b"UWB_CMD_PWR_CTRL\0".as_ptr()) as *mut u8) }), ConvertClientReqToString(arg)) };
    if ((cmd) == ((((49069 as i32)) as u32))) {
        match ((arg) as i128) {
            0 => '__kf_sw_1: {
                ret = schedule_client_voting((((1 as i32)) as u32));
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = schedule_client_voting((0 as u32));
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                ret = schedule_client_voting((((4 as i32)) as u32));
                break '__kf_sw_1;
            },
            _ => {}
        }
    } else {
        if ((cmd) == ((((49121 as i32)) as u32))) {
            match ((arg) as i128) {
                0 => '__kf_sw_2: {
                    ret = schedule_client_voting((((3 as i32)) as u32));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    ret = schedule_client_voting((((2 as i32)) as u32));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    ret = schedule_client_voting((((5 as i32)) as u32));
                    break '__kf_sw_2;
                },
                _ => {}
            }
        }
    }
    return ret;
}

// source line 2567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_process_access_req(mut cmd: u32, mut req: i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    { {
}
_printk(((b"\x016%s: by %s: request type %s\n\0".as_ptr()) as *const u8), ((b"btpower_process_access_req\0".as_ptr()) as *const u8), (if ((cmd) == ((((49124 as i32)) as u32))) { ((b"BT_CMD_ACCESS_CTRL\0".as_ptr()) as *mut u8) } else { ((b"UWB_CMD_ACCESS_CTRL\0".as_ptr()) as *mut u8) }), (if ((req) == ((1 as i32))) { ((b"Request\0".as_ptr()) as *mut u8) } else { ((b"Release\0".as_ptr()) as *mut u8) })) };
    if ((((cmd) == ((((49124 as i32)) as u32)))) && (((req) == ((1 as i32))))) {
        ret = schedule_client_voting((((6 as i32)) as u32));
    } else {
        if ((((cmd) == ((((49124 as i32)) as u32)))) && (((req) == ((2 as i32))))) {
            ret = schedule_client_voting((((8 as i32)) as u32));
        } else {
            if ((((cmd) == ((((49125 as i32)) as u32)))) && (((req) == ((1 as i32))))) {
                ret = schedule_client_voting((((7 as i32)) as u32));
            } else {
                if ((((cmd) == ((((49125 as i32)) as u32)))) && (((req) == ((2 as i32))))) {
                    ret = schedule_client_voting((((9 as i32)) as u32));
                } else {
                    { {
}
_printk(((b"\x013%s: unhandled command %04x req %02x\0".as_ptr()) as *const u8), ((b"btpower_process_access_req\0".as_ptr()) as *const u8), cmd, req) };
                }
            }
        }
    }
    return ret;
}

// source line 2588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn GetUwbSecondaryCrashReason(mut reason: u32) -> *mut u8 {
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((116 as u64)) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (uwbSecReasonMap))) as *mut UwbSecondaryReasonMap)).wrapping_offset((i) as isize))).reason) == (reason)) {
                return (((&raw mut ((*((((&raw mut (uwbSecReasonMap))) as *mut UwbSecondaryReasonMap)).wrapping_offset((i) as isize))).reasonstr)) as *mut u8);
            }
        }
    }
    return ((b"Crash reason not found\0".as_ptr()) as *mut u8);
}

// source line 2597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn GetUwbPrimaryCrashReason(mut reason: u32) -> *mut u8 {
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((24 as u64)) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (uwbPriReasonMap))) as *mut UwbPrimaryReasonMap)).wrapping_offset((i) as isize))).reason) == (reason)) {
                return (((&raw mut ((*((((&raw mut (uwbPriReasonMap))) as *mut UwbPrimaryReasonMap)).wrapping_offset((i) as isize))).reasonstr)) as *mut u8);
            }
        }
    }
    return ((b"Crash reason not found\0".as_ptr()) as *mut u8);
}

// source line 2606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn GetSourceSubsystemString(mut source_subsystem: u32) -> *const u8 {
    match ((source_subsystem) as i128) {
        0 => '__kf_sw_1: {
            return ((b"Peri SS\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"BT SS\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"UWB SS\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown Subsystem\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fmd_set_sdam_bit(mut arg: u8) {
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u64 = 0 as u64;
    let mut devi: *mut device = (((&raw mut (*((*(pwr_data)).pdev)).dev)) as *mut device);
    if __kforge_is_err((((*(pwr_data)).nvmem_cell_fmd_set) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: 'fmd_set' cell is not avilable to configure\n\0".as_ptr()) as *const u8), ((b"fmd_set_sdam_bit\0".as_ptr()) as *const u8)) };
        return;
    }
    rc = nvmem_cell_write((*(pwr_data)).nvmem_cell_fmd_set, (((((&raw mut (arg))) as *mut u8)) as *mut core::ffi::c_void), (1u64));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: Write SDAM BIT for FMD operation Failed %d\n\0".as_ptr()) as *const u8), ((b"fmd_set_sdam_bit\0".as_ptr()) as *const u8), rc) };
        return;
    }
    buf = ((nvmem_cell_read((*(pwr_data)).nvmem_cell_fmd_set, (((&raw mut (len))) as *mut u64))) as *mut u8);
    if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
        { {
}
_dev_err(((devi) as *const device), ((b"Failed to read fmd_set: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((buf) as *const core::ffi::c_void)));
 };
        { {
}
_printk(((b"\x013%s: Failed to read SDAM BIT (fmd_set = %d)\n\0".as_ptr()) as *const u8), ((b"fmd_set_sdam_bit\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        kfree(((buf) as *const core::ffi::c_void));
        return;
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == (((arg) as i32))) {
        { {
}
_dev_info(((devi) as *const device), ((b"Successfully configured the fmd_set\n\0".as_ptr()) as *const u8));
 };
        { {
}
_printk(((b"\x016%s: Successfully configured SDAM BIT (fmd_set: %u)\n\0".as_ptr()) as *const u8), ((b"fmd_set_sdam_bit\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
    } else {
        { {
}
_dev_err(((devi) as *const device), ((b"Failed to configure fmd_set: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((buf) as *const core::ffi::c_void)));
 };
        { {
}
_printk(((b"\x013%s: Failed to configure SDAM BIT (fmd_set = %u)\n\0".as_ptr()) as *const u8), ((b"fmd_set_sdam_bit\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
    }
    kfree(((buf) as *const core::ffi::c_void));
}

// source line 2665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fmd_reboot_on_usb_detection(mut arg: u8) {
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u64 = 0 as u64;
    let mut devi: *mut device = (((&raw mut (*((*(pwr_data)).pdev)).dev)) as *mut device);
    if __kforge_is_err((((*(pwr_data)).nvmem_cell_fmd_chg_pon) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: 'fmd_chg_pon' cell is not avilable to configure\n\0".as_ptr()) as *const u8), ((b"fmd_reboot_on_usb_detection\0".as_ptr()) as *const u8)) };
        return;
    }
    rc = nvmem_cell_write((*(pwr_data)).nvmem_cell_fmd_chg_pon, (((((&raw mut (arg))) as *mut u8)) as *mut core::ffi::c_void), (1u64));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: Write fmd_chg_pon for FMD operation Failed %d\n\0".as_ptr()) as *const u8), ((b"fmd_reboot_on_usb_detection\0".as_ptr()) as *const u8), rc) };
        return;
    }
    buf = ((nvmem_cell_read((*(pwr_data)).nvmem_cell_fmd_chg_pon, (((&raw mut (len))) as *mut u64))) as *mut u8);
    if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
        { {
}
_dev_err(((devi) as *const device), ((b"Failed to read fmd_chg_pon: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((buf) as *const core::ffi::c_void)));
 };
        { {
}
_printk(((b"\x013%s: Failed to read fmd_chg_pon = %d\n\0".as_ptr()) as *const u8), ((b"fmd_reboot_on_usb_detection\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        kfree(((buf) as *const core::ffi::c_void));
        return;
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == (((arg) as i32))) {
        { {
}
_dev_info(((devi) as *const device), ((b"Successfully configured the fmd_chg_pon\n\0".as_ptr()) as *const u8));
 };
        { {
}
_printk(((b"\x016%s: Successfully configured (fmd_chg_pon: %u)\n\0".as_ptr()) as *const u8), ((b"fmd_reboot_on_usb_detection\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
    } else {
        { {
}
_dev_err(((devi) as *const device), ((b"Failed to configure fmd_chg_pon: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((buf) as *const core::ffi::c_void)));
 };
        { {
}
_printk(((b"\x013%s: Failed to configure fmd_chg_pon = %u\n\0".as_ptr()) as *const u8), ((b"fmd_reboot_on_usb_detection\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
    }
    kfree(((buf) as *const core::ffi::c_void));
}

// source line 2710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fmd_write_stop_counter(mut arg: u8) {
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u64 = 0 as u64;
    let mut devi: *mut device = (((&raw mut (*((*(pwr_data)).pdev)).dev)) as *mut device);
    if __kforge_is_err((((*(pwr_data)).nvmem_cell_fmd_cnt2_stop) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: 'fmd_cnt2_stop' cell is not avilable to configure\n\0".as_ptr()) as *const u8), ((b"fmd_write_stop_counter\0".as_ptr()) as *const u8)) };
        return;
    }
    rc = nvmem_cell_write((*(pwr_data)).nvmem_cell_fmd_cnt2_stop, (((((&raw mut (arg))) as *mut u8)) as *mut core::ffi::c_void), (1u64));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: Write cnt2_stop for FMD operation Failed %d\n\0".as_ptr()) as *const u8), ((b"fmd_write_stop_counter\0".as_ptr()) as *const u8), rc) };
        return;
    }
    buf = ((nvmem_cell_read((*(pwr_data)).nvmem_cell_fmd_cnt2_stop, (((&raw mut (len))) as *mut u64))) as *mut u8);
    if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
        { {
}
_dev_err(((devi) as *const device), ((b"Failed to read fmd_cnt2_stop: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((buf) as *const core::ffi::c_void)));
 };
        { {
}
_printk(((b"\x013%s: Failed to read fmd_cnt2_stop = %d\n\0".as_ptr()) as *const u8), ((b"fmd_write_stop_counter\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        kfree(((buf) as *const core::ffi::c_void));
        return;
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == (((arg) as i32))) {
        { {
}
_dev_info(((devi) as *const device), ((b"Successfully configured the fmd_cnt2_stop\n\0".as_ptr()) as *const u8));
 };
        { {
}
_printk(((b"\x016%s: Successfully configured (fmd_cnt2_stop: %u)\n\0".as_ptr()) as *const u8), ((b"fmd_write_stop_counter\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
    } else {
        { {
}
_dev_err(((devi) as *const device), ((b"Failed to configure fmd_cnt2_stop: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((buf) as *const core::ffi::c_void)));
 };
        { {
}
_printk(((b"\x013%s: Failed to configure fmd_cnt2_stop = %u\n\0".as_ptr()) as *const u8), ((b"fmd_write_stop_counter\0".as_ptr()) as *const u8), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
    }
    kfree(((buf) as *const core::ffi::c_void));
}

// source line 2755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn perform_fmd_operation() -> i32 {
    let mut ret: i32 = (0 as i32);
    match (((((fmdStruct).fmdOperation) as u32)) as i128) {
        2 => '__kf_sw_1: {
            {
                if (((((((fmdStruct).socFwVer) as i32)) == ((0 as i32)))) || ((((((fmdStruct).socFwVer) as i32)) > ((3 as i32))))) {
                    { {
}
_printk(((b"\x013%s: Invalid SOC VERSION sent = %d\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8), (((fmdStruct).socFwVer) as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(pwr_data)).is_fmd_mode_enable = ((1 as i32)) != 0;
                if (((((fmdStruct).socFwVer) as i32)) == ((1 as i32))) {
                    { {
}
_printk(((b"\x016%s: UPDATE_SOC_VER :: PEACH_SOC_VER_1_0\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                } else {
                    if (((((fmdStruct).socFwVer) as i32)) == ((2 as i32))) {
                        { {
}
_printk(((b"\x016%s: UPDATE_SOC_VER :: PEACH_SOC_VERSION_2_0\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                        cnss_utils_fmd_status((1 as i32));
                        if ((vote_wlan_reg_for_fmd()) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s: failed to vote wlan_reg\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                            return ((22 as i32)).wrapping_neg();
                        }
                    } else {
                        { {
}
_printk(((b"\x016%s: UPDATE_SOC_VER :: OTHER_FMD_SUPPORT_BT_SOC\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                    }
                }
                if !((*(pwr_data)).bt_chip_clk).is_null() {
                    ret = bt_clk_enable((*(pwr_data)).bt_chip_clk);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: failed to bt_chip_clk\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                break '__kf_sw_1;
            }
        },
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016%s: ENABLE_FMD\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                fmd_set_sdam_bit((((1 as i32)) as u8));
                if (((((fmdStruct).rebootStatus) as i32)) != (((1 as i32)).wrapping_neg())) {
                    fmd_reboot_on_usb_detection((((fmdStruct).rebootStatus) as u8));
                } else {
                    { {
}
_printk(((b"\x013%s: Reboot status upon usb detection is not configured\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                }
                if (((((fmdStruct).fmdCycles) as i32)) != (((1 as i32)).wrapping_neg())) {
                    fmd_write_stop_counter((((fmdStruct).fmdCycles) as u8));
                } else {
                    { {
}
_printk(((b"\x013%s: Fmd stop_counter is not configured\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                }
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016%s: DISABLE_FMD\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8)) };
                (*(pwr_data)).is_fmd_mode_enable = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013%s: invalid fmd operation received = %d\n\0".as_ptr()) as *const u8), ((b"perform_fmd_operation\0".as_ptr()) as *const u8), (((fmdStruct).fmdOperation) as i32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
        },
    }
    return ret;
}

// source line 2827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_kernel_panic(mut arg: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016%s\n\0".as_ptr()) as *const u8), ((b"bt_kernel_panic\0".as_ptr()) as *const u8)) };
    if (copy_from_user((((((&raw mut (CrashInfo))) as *mut Crash_struct)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (150u64))) != 0 {
        { {
}
_printk(((b"\x013%s: failed copy to panic reason from BT-Transport\n\0".as_ptr()) as *const u8), ((b"bt_kernel_panic\0".as_ptr()) as *const u8)) };
        memset((((((&raw mut (CrashInfo))) as *mut Crash_struct)) as *mut core::ffi::c_void), (0 as i32), (150u64));
        sized_strscpy((((&raw mut (CrashInfo).PrimaryReason)) as *mut u8), ((default_crash_reason) as *const u8), strlen(((default_crash_reason) as *const u8)));
        sized_strscpy((((&raw mut (CrashInfo).SecondaryReason)) as *mut u8), ((default_crash_reason) as *const u8), strlen(((default_crash_reason) as *const u8)));
        ret = ((14 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x013%s: BT kernel panic Primary reason = %s, Secondary reason = %s\n\0".as_ptr()) as *const u8), ((b"bt_kernel_panic\0".as_ptr()) as *const u8), (((&raw mut (CrashInfo).PrimaryReason)) as *mut u8), (((&raw mut (CrashInfo).SecondaryReason)) as *mut u8)) };
    panic(((b"%s: BT kernel panic Primary reason = %s, Secondary reason = %s\n\0".as_ptr()) as *const u8), ((b"bt_kernel_panic\0".as_ptr()) as *const u8), (((&raw mut (CrashInfo).PrimaryReason)) as *mut u8), (((&raw mut (CrashInfo).SecondaryReason)) as *mut u8));
    return ret;
}

// source line 2887
unsafe extern "C" fn bt_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut chipset_version: i32 = (0 as i32);
    let mut panic_reason: u64 = (0 as u64);
    let mut primary_reason: u16 = (0 as u16);
    let mut sec_reason: u16 = (0 as u16);
    let mut source_subsystem: u16 = (0 as u16);
    let mut current_ssr_state: i32 = (0 as i32);
    if (((!(!(pwr_data).is_null()))) || ((!(probe_finished)))) {
        { {
}
_printk(((b"\x013%s: BTPower Probing Pending.Try Again\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    match ((cmd) as i128) {
        49068 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        49069 | 49121 => '__kf_sw_1: {
            {
                ret = btpower_handle_client_request(cmd, ((arg) as i32));
                break '__kf_sw_1;
            }
        },
        49074 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013%s: BT_CMD_FMD_OPERATION\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
                if (copy_from_user((((((&raw mut (fmdStruct))) as *mut fmdOperationStruct)) as *mut core::ffi::c_void), ((((arg) as *mut u8)) as *const core::ffi::c_void), (6u64))) != 0 {
                    { {
}
_printk(((b"\x013%s: copy to user failed\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
                    ret = ((14 as i32)).wrapping_neg();
                }
                ret = perform_fmd_operation();
                break '__kf_sw_1;
            }
        },
        49122 => '__kf_sw_1: {
            btpower_register_client((1 as i32), ((arg) as i32));
            break '__kf_sw_1;
        },
        49123 => '__kf_sw_1: {
            btpower_register_client((2 as i32), ((arg) as i32));
            break '__kf_sw_1;
        },
        49124 | 49125 => '__kf_sw_1: {
            {
                ret = btpower_process_access_req(cmd, ((arg) as i32));
                break '__kf_sw_1;
            }
        },
        49070 => '__kf_sw_1: {
            chipset_version = ((arg) as i32);
            { {
}
_printk(((b"\x014%s: unified Current SOC Version : %x\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8), chipset_version) };
            if (chipset_version) != 0 {
                soc_id = chipset_version;
            } else {
                { {
}
_printk(((b"\x013%s: got invalid soc version\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
                soc_id = (0 as i32);
            }
            break '__kf_sw_1;
        },
        49071 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: BT_CMD_GET_CHIPSET_ID = %s\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8), (((&raw mut (*(pwr_data)).compatible)) as *mut u8)) };
            if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (*(pwr_data)).compatible)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64))) != 0 {
                { {
}
_printk(((b"\x013%s: copy to user failed\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
                ret = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        49072 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016BT_CMD_CHECK_SW_CTRL\n\0".as_ptr()) as *const u8)) };
            if (((*(pwr_data)).bt_gpio_sw_ctrl) > ((0 as i32))) {
                (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
                ret = gpio_direction_input((((*(pwr_data)).bt_gpio_sw_ctrl) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s:gpio_direction_input api\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
                    { {
}
_printk(((b"\x013%s:failed for SW_CTRL:%d\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8), ret) };
                } else {
                    (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = gpio_get_value((((*(pwr_data)).bt_gpio_sw_ctrl) as u32));
                    { {
}
_printk(((b"\x016bt-sw-ctrl-gpio(%d) value(%d)\n\0".as_ptr()) as *const u8), (*(pwr_data)).bt_gpio_sw_ctrl, (*((((&raw mut (power_src).bt_state)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) };
                }
            } else {
                { {
}
_printk(((b"\x013bt_gpio_sw_ctrl not configured\n\0".as_ptr()) as *const u8)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            break '__kf_sw_1;
        },
        49073 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016BT_CMD_GETVAL_POWER_SRCS\n\0".as_ptr()) as *const u8)) };
            log_power_src_val();
            if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (power_src))) as *mut __anon_rec_0914d32bcbf8)) as *const core::ffi::c_void), (432u64))) != 0 {
                { {
}
_printk(((b"\x013%s: copy to user failed\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
                ret = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        49088 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016%s: BT_CMD_SET_IPA_TCS_INFO\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
            btpower_enable_ipa_vreg(pwr_data);
            break '__kf_sw_1;
        },
        49089 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: BT_CMD_KERNEL_PANIC\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
            ret = bt_kernel_panic(((arg) as *mut u8));
            break '__kf_sw_1;
        },
        49090 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: UWB_CMD_KERNEL_PANIC\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
            panic_reason = arg;
            primary_reason = ((((panic_reason) & ((((65535 as i32)) as u64)))) as u16);
            sec_reason = ((((((panic_reason) & ((((4294901760 as u32)) as u64)))) >> (((16 as i32)) as u32))) as u16);
            source_subsystem = ((((((panic_reason) & ((((281470681743360 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u16);
            { {
}
_printk(((b"\x013%s: UWB kernel panic PrimaryReason = (0x%02x)[%s] | SecondaryReason = (0x%02x)[%s] | SourceSubsystem = (0x%02x)[%s]\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8), ((primary_reason) as i32), GetUwbPrimaryCrashReason(((primary_reason) as u32)), ((sec_reason) as i32), GetUwbSecondaryCrashReason(((sec_reason) as u32)), ((source_subsystem) as i32), GetSourceSubsystemString(((source_subsystem) as u32))) };
            panic(((b"%s: UWB kernel panic PrimaryReason = (0x%02x)[%s] | SecondaryReason = (0x%02x)[%s] | SourceSubsystem = (0x%02x)[%s]\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8), ((primary_reason) as i32), GetUwbPrimaryCrashReason(((primary_reason) as u32)), ((sec_reason) as i32), GetUwbSecondaryCrashReason(((sec_reason) as u32)), ((source_subsystem) as i32), GetSourceSubsystemString(((source_subsystem) as u32)));
            break '__kf_sw_1;
        },
        49126 => '__kf_sw_1: {
            current_ssr_state = get_sub_state();
            { {
}
_printk(((b"\x013%s: UWB_GET_SSR_STATE current_ssr_state:%d\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8), current_ssr_state) };
            if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (current_ssr_state))) as *mut i32)) as *const core::ffi::c_void), (4u64))) != 0 {
                { {
}
_printk(((b"\x013%s: copy to user failed\n\0".as_ptr()) as *const u8), ((b"bt_ioctl\0".as_ptr()) as *const u8)) };
                ret = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((((515 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((ret) as i64);
}

// source line 3052
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn btpower_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_driver_err: {
        '__lbl_chrdev_err: {
            '__lbl_class_err: {
                '__lbl_device_err: {
                    ret = (0 as i32);
                    probe_finished = ((0 as i32)) != 0;
                    ret = __platform_driver_register((((&raw mut (bt_power_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"btpower\0".as_ptr()) as *const u8));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013%s: platform_driver_register error: %d\n\0".as_ptr()) as *const u8), ((b"btpower_init\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_driver_err;
                    }
                    bt_major = register_chrdev((0 as u32), ((b"bt\0".as_ptr()) as *const u8), (((&raw const (bt_dev_fops))) as *const file_operations));
                    if ((bt_major) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: failed to allocate char dev\n\0".as_ptr()) as *const u8), ((b"btpower_init\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_chrdev_err;
                    }
                    bt_class = class_create(((b"bt-dev\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((bt_class) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013%s: coudn't create class\n\0".as_ptr()) as *const u8), ((b"btpower_init\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_class_err;
                    }
                    if ((device_create(((bt_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), ((((bt_major) as u32)) << (((20 as i32)) as u32)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"btpower\0".as_ptr()) as *const u8))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
                        { {
}
_printk(((b"\x013%s: failed to allocate char dev\n\0".as_ptr()) as *const u8), ((b"btpower_init\0".as_ptr()) as *const u8)) };
                        break '__lbl_device_err;
                    }
                    return (0 as i32);
                } // label: device_err
                class_destroy(((bt_class) as *const class));
            } // label: class_err
            unregister_chrdev(((bt_major) as u32), ((b"bt\0".as_ptr()) as *const u8));
        } // label: chrdev_err
        platform_driver_unregister((((&raw mut (bt_power_driver))) as *mut platform_driver));
    } // label: driver_err
    return ret;
    0 as i32
}

// source line 3109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_aop_send_msg(mut plat_priv: *mut platform_pwr_data, mut mbox_msg: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = qmp_send((*(plat_priv)).qmp, ((mbox_msg) as *const u8), (64 as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013Failed to send AOP qmp  xmsg: %s\n\0".as_ptr()) as *const u8), mbox_msg) };
    } else {
        ret = (0 as i32);
    }
    return ret;
}

// source line 3121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_aop_pdc_reconfig(mut pdata: *mut platform_pwr_data) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((*(pdata)).pdc_init_table_len) <= ((0 as i32)))) || ((!(!((*(pdata)).pdc_init_table).is_null())))) {
        return (0 as i32);
    }
    (0 as i32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pdata)).pdc_init_table_len) as u32)))) { break '__kf_loop_1; }
            ret = bt_aop_send_msg(pdata, (((*((*(pdata)).pdc_init_table).wrapping_offset((i) as isize))) as *mut u8));
            if ((ret) < ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    return ret;
}

// source line 3136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btpower_aop_mbox_init(mut pdata: *mut platform_pwr_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    (*(pdata)).qmp = qmp_get((((&raw mut (*((*(pdata)).pdev)).dev)) as *mut device));
    if __kforge_is_err((((*(pdata)).qmp) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: failed to get qmp\n\0".as_ptr()) as *const u8), ((b"btpower_aop_mbox_init\0".as_ptr()) as *const u8)) };
        return ((__kforge_ptr_err((((*(pdata)).qmp) as *const core::ffi::c_void))) as i32);
    }
    ret = of_property_read_string(((((*((*(pdata)).pdev)).dev).of_node) as *const device_node), ((b"qcom,vreg_ipa\0".as_ptr()) as *const u8), (((&raw mut (*(pdata)).vreg_ipa)) as *mut *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x016%s: vreg for iPA not configured\n\0".as_ptr()) as *const u8), ((b"btpower_aop_mbox_init\0".as_ptr()) as *const u8)) };
    } else {
        { {
}
_printk(((b"\x016%s: qmp initialized\n\0".as_ptr()) as *const u8), ((b"btpower_aop_mbox_init\0".as_ptr()) as *const u8)) };
    }
    ret = bt_aop_pdc_reconfig(pdata);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013Failed to reconfig BT WLAN PDC, err = %d\n\0".as_ptr()) as *const u8), ret) };
    }
    return (0 as i32);
}

// source line 3160
unsafe extern "C" fn btpower_aop_set_vreg_param(mut pdata: *mut platform_pwr_data, mut vreg_name: *const u8, mut param: u32, mut seq: u32, mut val: i32) -> i32 {
    let mut mbox_msg: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    static mut vreg_param_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"v\0".as_ptr()) as *const u8);
__init[1] = ((b"m\0".as_ptr()) as *const u8);
__init[2] = ((b"e\0".as_ptr()) as *const u8);
__init } };
    static mut tcs_seq_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"upval\0".as_ptr()) as *const u8);
__init[1] = ((b"dwnval\0".as_ptr()) as *const u8);
__init[2] = ((b"enable\0".as_ptr()) as *const u8);
__init } };
    let mut ret: i32 = (0 as i32);
    if ((((((param) > ((((2 as i32)) as u32)))) || (((seq) > ((((2 as i32)) as u32)))))) || ((!(!(vreg_name).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (mbox_msg))) as *mut u8), (((64 as i32)) as u64), ((b"{class: wlan_pdc, res: %s.%s, %s: %d}\0".as_ptr()) as *const u8), vreg_name, (*((((&raw mut (vreg_param_str))) as *const *const u8)).wrapping_offset((param) as isize)), (*((((&raw mut (tcs_seq_str))) as *const *const u8)).wrapping_offset((seq) as isize)), val);
    { {
}
_printk(((b"\x016%s: sending AOP Mbox msg: %s\n\0".as_ptr()) as *const u8), ((b"btpower_aop_set_vreg_param\0".as_ptr()) as *const u8), (((&raw mut (mbox_msg))) as *mut u8)) };
    ret = qmp_send((*(pdata)).qmp, (((((&raw mut (mbox_msg))) as *mut u8)) as *const u8), (64 as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s:Failed to send AOP mbox msg(%s), err(%d)\n\0".as_ptr()) as *const u8), ((b"btpower_aop_set_vreg_param\0".as_ptr()) as *const u8), (((&raw mut (mbox_msg))) as *mut u8), ret) };
    }
    return ret;
}

// source line 3186
unsafe extern "C" fn btpower_enable_ipa_vreg(mut pdata: *mut platform_pwr_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    static mut config_done: bool = false;
    if config_done {
        { {
}
_printk(((b"\x016%s: IPA Vreg already configured\n\0".as_ptr()) as *const u8), ((b"btpower_enable_ipa_vreg\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    if (!(!((*(pdata)).vreg_ipa).is_null())) {
        { {
}
_printk(((b"\x016%s: mbox/iPA vreg not configured\n\0".as_ptr()) as *const u8), ((b"btpower_enable_ipa_vreg\0".as_ptr()) as *const u8)) };
    } else {
        ret = btpower_aop_set_vreg_param(pdata, (*(pdata)).vreg_ipa, (((2 as i32)) as u32), (0 as u32), (1 as i32));
        if ((ret) >= ((0 as i32))) {
            { {
}
_printk(((b"\x016%s:Enabled iPA\n\0".as_ptr()) as *const u8), ((b"btpower_enable_ipa_vreg\0".as_ptr()) as *const u8)) };
            config_done = ((1 as i32)) != 0;
        }
    }
    return ret;
}

// source line 3212
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn btpower_exit() {
    qmp_put((*(pwr_data)).qmp);
    platform_driver_unregister((((&raw mut (bt_power_driver))) as *mut platform_driver));
}

