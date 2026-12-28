// ===========================================================================
// LAYER 1: Module Core Logic — goodix_ts_inspect
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_inspect.c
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
    pub static mut module_initialized: bool = false;
    pub static mut brl_a_drv_map: [u8; 21] = unsafe { { let mut __init: [u8; 21] = core::mem::zeroed();
__init[0] = (((42 as i32)) as u8);
__init[1] = (((43 as i32)) as u8);
__init[2] = (((44 as i32)) as u8);
__init[3] = (((45 as i32)) as u8);
__init[4] = (((46 as i32)) as u8);
__init[5] = (((47 as i32)) as u8);
__init[6] = (((48 as i32)) as u8);
__init[7] = (((49 as i32)) as u8);
__init[8] = (((50 as i32)) as u8);
__init[9] = (((51 as i32)) as u8);
__init[10] = (((52 as i32)) as u8);
__init[11] = (((53 as i32)) as u8);
__init[12] = (((54 as i32)) as u8);
__init[13] = (((55 as i32)) as u8);
__init[14] = (((56 as i32)) as u8);
__init[15] = (((57 as i32)) as u8);
__init[16] = (((58 as i32)) as u8);
__init[17] = (((59 as i32)) as u8);
__init[18] = (((60 as i32)) as u8);
__init[19] = (((61 as i32)) as u8);
__init[20] = (((62 as i32)) as u8);
__init } };
    pub static mut brl_a_sen_map: [u8; 42] = unsafe { { let mut __init: [u8; 42] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((11 as i32)) as u8);
__init[12] = (((12 as i32)) as u8);
__init[13] = (((13 as i32)) as u8);
__init[14] = (((14 as i32)) as u8);
__init[15] = (((15 as i32)) as u8);
__init[16] = (((16 as i32)) as u8);
__init[17] = (((17 as i32)) as u8);
__init[18] = (((18 as i32)) as u8);
__init[19] = (((19 as i32)) as u8);
__init[20] = (((20 as i32)) as u8);
__init[21] = (((21 as i32)) as u8);
__init[22] = (((22 as i32)) as u8);
__init[23] = (((23 as i32)) as u8);
__init[24] = (((24 as i32)) as u8);
__init[25] = (((25 as i32)) as u8);
__init[26] = (((26 as i32)) as u8);
__init[27] = (((27 as i32)) as u8);
__init[28] = (((28 as i32)) as u8);
__init[29] = (((29 as i32)) as u8);
__init[30] = (((30 as i32)) as u8);
__init[31] = (((31 as i32)) as u8);
__init[32] = (((32 as i32)) as u8);
__init[33] = (((33 as i32)) as u8);
__init[34] = (((34 as i32)) as u8);
__init[35] = (((35 as i32)) as u8);
__init[36] = (((36 as i32)) as u8);
__init[37] = (((37 as i32)) as u8);
__init[38] = (((38 as i32)) as u8);
__init[39] = (((39 as i32)) as u8);
__init[40] = (((40 as i32)) as u8);
__init[41] = (((41 as i32)) as u8);
__init } };
    pub static mut brl_b_drv_map: [u8; 52] = unsafe { { let mut __init: [u8; 52] = core::mem::zeroed();
__init[0] = (((75 as i32)) as u8);
__init[1] = (((76 as i32)) as u8);
__init[2] = (((77 as i32)) as u8);
__init[3] = (((78 as i32)) as u8);
__init[4] = (((79 as i32)) as u8);
__init[5] = (((80 as i32)) as u8);
__init[6] = (((81 as i32)) as u8);
__init[7] = (((82 as i32)) as u8);
__init[8] = (((83 as i32)) as u8);
__init[9] = (((84 as i32)) as u8);
__init[10] = (((85 as i32)) as u8);
__init[11] = (((86 as i32)) as u8);
__init[12] = (((87 as i32)) as u8);
__init[13] = (((88 as i32)) as u8);
__init[14] = (((89 as i32)) as u8);
__init[15] = (((90 as i32)) as u8);
__init[16] = (((91 as i32)) as u8);
__init[17] = (((92 as i32)) as u8);
__init[18] = (((93 as i32)) as u8);
__init[19] = (((94 as i32)) as u8);
__init[20] = (((95 as i32)) as u8);
__init[21] = (((96 as i32)) as u8);
__init[22] = (((97 as i32)) as u8);
__init[23] = (((98 as i32)) as u8);
__init[24] = (((99 as i32)) as u8);
__init[25] = (((100 as i32)) as u8);
__init[26] = (((101 as i32)) as u8);
__init[27] = (((102 as i32)) as u8);
__init[28] = (((103 as i32)) as u8);
__init[29] = (((104 as i32)) as u8);
__init[30] = (((105 as i32)) as u8);
__init[31] = (((106 as i32)) as u8);
__init[32] = (((107 as i32)) as u8);
__init[33] = (((108 as i32)) as u8);
__init[34] = (((109 as i32)) as u8);
__init[35] = (((110 as i32)) as u8);
__init[36] = (((111 as i32)) as u8);
__init[37] = (((112 as i32)) as u8);
__init[38] = (((113 as i32)) as u8);
__init[39] = (((114 as i32)) as u8);
__init[40] = (((115 as i32)) as u8);
__init[41] = (((116 as i32)) as u8);
__init[42] = (((117 as i32)) as u8);
__init[43] = (((118 as i32)) as u8);
__init[44] = (((119 as i32)) as u8);
__init[45] = (((120 as i32)) as u8);
__init[46] = (((121 as i32)) as u8);
__init[47] = (((122 as i32)) as u8);
__init[48] = (((123 as i32)) as u8);
__init[49] = (((124 as i32)) as u8);
__init[50] = (((125 as i32)) as u8);
__init[51] = (((126 as i32)) as u8);
__init } };
    pub static mut brl_b_sen_map: [u8; 75] = unsafe { { let mut __init: [u8; 75] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((11 as i32)) as u8);
__init[12] = (((12 as i32)) as u8);
__init[13] = (((13 as i32)) as u8);
__init[14] = (((14 as i32)) as u8);
__init[15] = (((15 as i32)) as u8);
__init[16] = (((16 as i32)) as u8);
__init[17] = (((17 as i32)) as u8);
__init[18] = (((18 as i32)) as u8);
__init[19] = (((19 as i32)) as u8);
__init[20] = (((20 as i32)) as u8);
__init[21] = (((21 as i32)) as u8);
__init[22] = (((22 as i32)) as u8);
__init[23] = (((23 as i32)) as u8);
__init[24] = (((24 as i32)) as u8);
__init[25] = (((25 as i32)) as u8);
__init[26] = (((26 as i32)) as u8);
__init[27] = (((27 as i32)) as u8);
__init[28] = (((28 as i32)) as u8);
__init[29] = (((29 as i32)) as u8);
__init[30] = (((30 as i32)) as u8);
__init[31] = (((31 as i32)) as u8);
__init[32] = (((32 as i32)) as u8);
__init[33] = (((33 as i32)) as u8);
__init[34] = (((34 as i32)) as u8);
__init[35] = (((35 as i32)) as u8);
__init[36] = (((36 as i32)) as u8);
__init[37] = (((37 as i32)) as u8);
__init[38] = (((38 as i32)) as u8);
__init[39] = (((39 as i32)) as u8);
__init[40] = (((40 as i32)) as u8);
__init[41] = (((41 as i32)) as u8);
__init[42] = (((42 as i32)) as u8);
__init[43] = (((43 as i32)) as u8);
__init[44] = (((44 as i32)) as u8);
__init[45] = (((45 as i32)) as u8);
__init[46] = (((46 as i32)) as u8);
__init[47] = (((47 as i32)) as u8);
__init[48] = (((48 as i32)) as u8);
__init[49] = (((49 as i32)) as u8);
__init[50] = (((50 as i32)) as u8);
__init[51] = (((51 as i32)) as u8);
__init[52] = (((52 as i32)) as u8);
__init[53] = (((53 as i32)) as u8);
__init[54] = (((54 as i32)) as u8);
__init[55] = (((55 as i32)) as u8);
__init[56] = (((56 as i32)) as u8);
__init[57] = (((57 as i32)) as u8);
__init[58] = (((58 as i32)) as u8);
__init[59] = (((59 as i32)) as u8);
__init[60] = (((60 as i32)) as u8);
__init[61] = (((61 as i32)) as u8);
__init[62] = (((62 as i32)) as u8);
__init[63] = (((63 as i32)) as u8);
__init[64] = (((64 as i32)) as u8);
__init[65] = (((65 as i32)) as u8);
__init[66] = (((66 as i32)) as u8);
__init[67] = (((67 as i32)) as u8);
__init[68] = (((68 as i32)) as u8);
__init[69] = (((69 as i32)) as u8);
__init[70] = (((70 as i32)) as u8);
__init[71] = (((71 as i32)) as u8);
__init[72] = (((72 as i32)) as u8);
__init[73] = (((73 as i32)) as u8);
__init[74] = (((74 as i32)) as u8);
__init } };
    pub static mut brl_d_drv_map: [u8; 20] = unsafe { { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (((40 as i32)) as u8);
__init[1] = (((41 as i32)) as u8);
__init[2] = (((42 as i32)) as u8);
__init[3] = (((43 as i32)) as u8);
__init[4] = (((44 as i32)) as u8);
__init[5] = (((45 as i32)) as u8);
__init[6] = (((46 as i32)) as u8);
__init[7] = (((47 as i32)) as u8);
__init[8] = (((48 as i32)) as u8);
__init[9] = (((49 as i32)) as u8);
__init[10] = (((50 as i32)) as u8);
__init[11] = (((51 as i32)) as u8);
__init[12] = (((52 as i32)) as u8);
__init[13] = (((53 as i32)) as u8);
__init[14] = (((54 as i32)) as u8);
__init[15] = (((55 as i32)) as u8);
__init[16] = (((56 as i32)) as u8);
__init[17] = (((57 as i32)) as u8);
__init[18] = (((58 as i32)) as u8);
__init[19] = (((59 as i32)) as u8);
__init } };
    pub static mut brl_d_sen_map: [u8; 40] = unsafe { { let mut __init: [u8; 40] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((11 as i32)) as u8);
__init[12] = (((12 as i32)) as u8);
__init[13] = (((13 as i32)) as u8);
__init[14] = (((14 as i32)) as u8);
__init[15] = (((15 as i32)) as u8);
__init[16] = (((16 as i32)) as u8);
__init[17] = (((17 as i32)) as u8);
__init[18] = (((18 as i32)) as u8);
__init[19] = (((19 as i32)) as u8);
__init[20] = (((20 as i32)) as u8);
__init[21] = (((21 as i32)) as u8);
__init[22] = (((22 as i32)) as u8);
__init[23] = (((23 as i32)) as u8);
__init[24] = (((24 as i32)) as u8);
__init[25] = (((25 as i32)) as u8);
__init[26] = (((26 as i32)) as u8);
__init[27] = (((27 as i32)) as u8);
__init[28] = (((28 as i32)) as u8);
__init[29] = (((29 as i32)) as u8);
__init[30] = (((30 as i32)) as u8);
__init[31] = (((31 as i32)) as u8);
__init[32] = (((32 as i32)) as u8);
__init[33] = (((33 as i32)) as u8);
__init[34] = (((34 as i32)) as u8);
__init[35] = (((35 as i32)) as u8);
__init[36] = (((36 as i32)) as u8);
__init[37] = (((37 as i32)) as u8);
__init[38] = (((38 as i32)) as u8);
__init[39] = (((39 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut params_bra: params_info_t = unsafe { { let mut __init: params_info_t = core::mem::zeroed();
__init.max_drv_num = (((21 as i32)) as u32);
__init.max_sen_num = (((42 as i32)) as u32);
__init.drv_map = (((&raw mut (brl_a_drv_map))) as *mut u8);
__init.sen_map = (((&raw mut (brl_a_sen_map))) as *mut u8);
__init.short_test_time_reg = (((73714 as i32)) as u32);
__init.short_test_status_reg = (((66560 as i32)) as u32);
__init.short_test_result_reg = (((66576 as i32)) as u32);
__init.drv_drv_selfcode_reg = (((66654 as i32)) as u32);
__init.sen_sen_selfcode_reg = (((67662 as i32)) as u32);
__init.drv_sen_selfcode_reg = (((71442 as i32)) as u32);
__init.diffcode_data_reg = (((73586 as i32)) as u32);
__init.short_test_dump_num = (((1396 as i32)) as u16);
__init.dft_short_threshold = (((16 as i32)) as u16);
__init.short_diffcode_threshold = (((16 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut params_brb: params_info_t = unsafe { { let mut __init: params_info_t = core::mem::zeroed();
__init.max_drv_num = (((52 as i32)) as u32);
__init.max_sen_num = (((75 as i32)) as u32);
__init.drv_map = (((&raw mut (brl_b_drv_map))) as *mut u8);
__init.sen_map = (((&raw mut (brl_b_sen_map))) as *mut u8);
__init.short_test_time_reg = (((158432 as i32)) as u32);
__init.short_test_status_reg = (((132096 as i32)) as u32);
__init.short_test_result_reg = (((132112 as i32)) as u32);
__init.drv_drv_selfcode_reg = (((132250 as i32)) as u32);
__init.sen_sen_selfcode_reg = (((137970 as i32)) as u32);
__init.drv_sen_selfcode_reg = (((149670 as i32)) as u32);
__init.diffcode_data_reg = (((158176 as i32)) as u32);
__init.short_test_dump_num = (((762 as i32)) as u16);
__init.dft_short_threshold = (((100 as i32)) as u16);
__init.short_diffcode_threshold = (((32 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut params_brd: params_info_t = unsafe { { let mut __init: params_info_t = core::mem::zeroed();
__init.max_drv_num = (((20 as i32)) as u32);
__init.max_sen_num = (((40 as i32)) as u32);
__init.drv_map = (((&raw mut (brl_d_drv_map))) as *mut u8);
__init.sen_map = (((&raw mut (brl_d_sen_map))) as *mut u8);
__init.short_test_time_reg = (((85370 as i32)) as u32);
__init.short_test_status_reg = (((78848 as i32)) as u32);
__init.short_test_result_reg = (((78856 as i32)) as u32);
__init.drv_drv_selfcode_reg = (((78926 as i32)) as u32);
__init.sen_sen_selfcode_reg = (((79846 as i32)) as u32);
__init.drv_sen_selfcode_reg = (((83286 as i32)) as u32);
__init.diffcode_data_reg = (((85248 as i32)) as u32);
__init.short_test_dump_num = (((762 as i32)) as u16);
__init.dft_short_threshold = (((100 as i32)) as u16);
__init.short_diffcode_threshold = (((32 as i32)) as u16);
__init } };
    pub static mut dev_attr_get_rawdata: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"get_rawdata\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(get_rawdata_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
}
use __globals::module_initialized;
use __globals::brl_a_drv_map;
use __globals::brl_a_sen_map;
use __globals::brl_b_drv_map;
use __globals::brl_b_sen_map;
use __globals::brl_d_drv_map;
use __globals::brl_d_sen_map;
pub use __globals::params_bra;
pub use __globals::params_brb;
pub use __globals::params_brd;
use __globals::dev_attr_get_rawdata;

// source line 322
unsafe extern "C" fn cal_cha_to_cha_res(mut ts_test: *mut goodix_ts_test, mut v1: i32, mut v2: i32) -> i32 {
    if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((4 as i32))) {
        return { let __a: i32 = ((((v1).wrapping_sub(v2))).wrapping_mul((63 as i32))); let __b: i32 = v2; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((5 as i32))) {
            return (({ let __a: i32 = ((((v1).wrapping_sub(v2))).wrapping_mul((74 as i32))); let __b: i32 = v2; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((20 as i32)));
        } else {
            return (((((({ let __a: i32 = v1; let __b: i32 = v2; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((1 as i32)))).wrapping_mul((70 as i32)))).wrapping_add((59 as i32)));
        }
    }
    0 as i32
}

// source line 332
unsafe extern "C" fn cal_cha_to_avdd_res(mut ts_test: *mut goodix_ts_test, mut v1: i32, mut v2: i32) -> i32 {
    if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((4 as i32))) {
        return (({ let __a: i32 = (((((64 as i32)).wrapping_mul((((((2 as i32)).wrapping_mul(v2))).wrapping_sub((25 as i32)))))).wrapping_mul((40 as i32))); let __b: i32 = v1; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((40 as i32)));
    } else {
        if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((5 as i32))) {
            return (({ let __a: i32 = (((((64 as i32)).wrapping_mul((((((2 as i32)).wrapping_mul(v2))).wrapping_sub((25 as i32)))))).wrapping_mul((99 as i32))); let __b: i32 = v1; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((60 as i32)));
        } else {
            return (({ let __a: i32 = (((((64 as i32)).wrapping_mul((((((2 as i32)).wrapping_mul(v2))).wrapping_sub((25 as i32)))))).wrapping_mul((93 as i32))); let __b: i32 = v1; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((20 as i32)));
        }
    }
    0 as i32
}

// source line 342
unsafe extern "C" fn cal_cha_to_gnd_res(mut ts_test: *mut goodix_ts_test, mut v: i32) -> i32 {
    if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((4 as i32))) {
        return (({ let __a: i32 = (64148 as i32); let __b: i32 = v; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((40 as i32)));
    } else {
        if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((5 as i32))) {
            return (({ let __a: i32 = (150500 as i32); let __b: i32 = v; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((60 as i32)));
        } else {
            return (({ let __a: i32 = (145000 as i32); let __b: i32 = v; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((15 as i32)));
        }
    }
    0 as i32
}

// source line 352
unsafe extern "C" fn ts_test_reset(mut ts_test: *mut goodix_ts_test, mut delay_ms: u32) -> i32 {
    return (((*((*((*(ts_test)).ts)).hw_ops)).reset).unwrap_unchecked())((*(ts_test)).ts, ((delay_ms) as i32));
}

// source line 357
unsafe extern "C" fn ts_test_read(mut ts_test: *mut goodix_ts_test, mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    return (((*((*((*(ts_test)).ts)).hw_ops)).read).unwrap_unchecked())((*(ts_test)).ts, addr, data, len);
}

// source line 363
unsafe extern "C" fn ts_test_write(mut ts_test: *mut goodix_ts_test, mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    return (((*((*((*(ts_test)).ts)).hw_ops)).write).unwrap_unchecked())((*(ts_test)).ts, addr, data, len);
}

// source line 369
unsafe extern "C" fn ts_test_send_cmd(mut ts_test: *mut goodix_ts_test, mut cmd: *mut goodix_ts_cmd) -> i32 {
    return (((*((*((*(ts_test)).ts)).hw_ops)).send_cmd).unwrap_unchecked())((*(ts_test)).ts, cmd);
}

// source line 375
unsafe extern "C" fn ts_test_irq_enable(mut ts_test: *mut goodix_ts_test, mut flag: bool) -> i32 {
    return (((*((*((*(ts_test)).ts)).hw_ops)).irq_enable).unwrap_unchecked())((*(ts_test)).ts, flag);
}

// source line 380
unsafe extern "C" fn ts_test_send_config(mut ts_test: *mut goodix_ts_test, mut r#type: i32) -> i32 {
    let mut cfg: *mut goodix_ic_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
    if ((r#type) >= ((8 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] unsupproted config type %d\n\0".as_ptr()) as *const u8), ((b"ts_test_send_config\0".as_ptr()) as *const u8), (385 as i32), r#type) };
        return ((22 as i32)).wrapping_neg();
    }
    cfg = (*((((&raw mut (*((*(ts_test)).ts)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((r#type) as isize));
    if (((!(!(cfg).is_null()))) || ((((*(cfg)).len) <= ((0 as i32))))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] no valid normal config found\n\0".as_ptr()) as *const u8), ((b"ts_test_send_config\0".as_ptr()) as *const u8), (390 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*((*(ts_test)).ts)).hw_ops)).send_config).unwrap_unchecked())((*(ts_test)).ts, (((&raw mut (*(cfg)).data)) as *mut u8), (*(cfg)).len);
}

// source line 397
unsafe extern "C" fn ts_test_read_version(mut ts_test: *mut goodix_ts_test, mut version: *mut goodix_fw_version) -> i32 {
    return (((*((*((*(ts_test)).ts)).hw_ops)).read_version).unwrap_unchecked())((*(ts_test)).ts, version);
}

// source line 403
unsafe extern "C" fn goto_next_line(mut ptr: *mut *mut u8) {
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*(ptr)) = ((*(ptr))).wrapping_offset(((1 as i32)) as isize);
        }
        if !((((((((*((*(ptr))))) as i32)) != ((10 as i32)))) && ((((((*((*(ptr))))) as i32)) != ((0 as i32)))))) { break '__kf_loop_1; }
    }
    if (((((*((*(ptr))))) as i32)) == ((0 as i32))) {
        return;
    }
    (*(ptr)) = ((*(ptr))).wrapping_offset(((1 as i32)) as isize);
}

// source line 415
unsafe extern "C" fn copy_this_line(mut dest: *mut u8, mut src: *mut u8) {
    let mut copy_from: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut copy_to: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    copy_from = src;
    copy_to = dest;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*(copy_to)) = (*(copy_from));
            { let __old = copy_from; let __nv = (__old).wrapping_offset(1); copy_from = __nv; __old };
            { let __old = copy_to; let __nv = (__old).wrapping_offset(1); copy_to = __nv; __old };
        }
        if !((((((((((*(copy_from))) as i32)) != ((10 as i32)))) && ((((((*(copy_from))) as i32)) != ((13 as i32)))))) && ((((((*(copy_from))) as i32)) != ((0 as i32)))))) { break '__kf_loop_1; }
    }
    (*(copy_to)) = (0 as u8);
}

// source line 430
unsafe extern "C" fn getrid_space(mut data: *mut i8, mut len: i32) -> i32 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut count: u32 = (0 as u32);
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((len).wrapping_add((5 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((len).wrapping_add((5 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] get space kzalloc error\n\0".as_ptr()) as *const u8), ((b"getrid_space\0".as_ptr()) as *const u8), (438 as i32)) };
        return ((3 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            if (((((((((*(data).wrapping_offset((i) as isize))) as i32)) == ((32 as i32)))) || ((((((*(data).wrapping_offset((i) as isize))) as i32)) == ((13 as i32)))))) || ((((((*(data).wrapping_offset((i) as isize))) as i32)) == ((10 as i32))))) {
                continue '__kf_loop_1;
            }
            (*(buf).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((*(data).wrapping_offset((i) as isize))) as u8);
        }
    }
    (*(buf).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (0 as u8);
    memcpy(((data) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((count) as u64));
    kfree(((buf) as *const core::ffi::c_void));
    return ((count) as i32);
}

// source line 457
unsafe extern "C" fn parse_valid_data(mut buf_start: *mut u8, mut buf_size: i64, mut ptr: *mut u8, mut data: *mut i32, mut rows: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tok_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut row_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut temp_val: i64 = 0 as i64;
    if (!(!(ptr).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] ptr is NULL\n\0".as_ptr()) as *const u8), ((b"parse_valid_data\0".as_ptr()) as *const u8), (468 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] data is NULL\n\0".as_ptr()) as *const u8), ((b"parse_valid_data\0".as_ptr()) as *const u8), (472 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    row_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((21504 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((21504 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(row_data).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] alloc bytes %d failed.\n\0".as_ptr()) as *const u8), ((b"parse_valid_data\0".as_ptr()) as *const u8), (478 as i32), (21504 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (rows))) { break '__kf_loop_1; }
            memset(((row_data) as *mut core::ffi::c_void), (0 as i32), (((21504 as i32)) as u64));
            copy_this_line(row_data, ptr);
            getrid_space(((row_data) as *mut i8), ((strlen(((row_data) as *const u8))) as i32));
            tok_ptr = row_data;
            '__kf_loop_2: while !({ let __v: *mut u8 = strsep((((&raw mut (tok_ptr))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8)); token = __v; __v }).is_null() {
                if ((strlen(((token) as *const u8))) == ((0 as u64))) {
                    continue '__kf_loop_2;
                }
                if (kstrtol(((token) as *const u8), (0 as u32), (((&raw mut (temp_val))) as *mut i64))) != 0 {
                    kfree(((row_data) as *const core::ffi::c_void));
                    return ((22 as i32)).wrapping_neg();
                }
                (*(data).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = ((temp_val) as i32);
            }
            if ((i) == (((rows).wrapping_sub((1 as i32))))) {
                break '__kf_loop_1;
            }
            goto_next_line((((&raw mut (ptr))) as *mut *mut u8));
            if (((((!(!(ptr).is_null()))) || (((strlen(((ptr) as *const u8))) == ((0 as u64)))))) || (((ptr) >= ((buf_start).wrapping_offset((buf_size) as isize))))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid ptr, return\n\0".as_ptr()) as *const u8), ((b"parse_valid_data\0".as_ptr()) as *const u8), (500 as i32)) };
                kfree(((row_data) as *const core::ffi::c_void));
                row_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                return ((1 as i32)).wrapping_neg();
            }
        }
    }
    kfree(((row_data) as *const core::ffi::c_void));
    return j;
}

// source line 510
unsafe extern "C" fn parse_csvfile(mut buf: *mut u8, mut size: u64, mut target_name: *mut u8, mut data: *mut i32, mut rows: i32, mut col: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut read_ret: i32 = ((size) as i32);
    if ((read_ret) > ((0 as i32))) {
        ptr = buf;
        ptr = strstr(((ptr) as *const u8), ((target_name) as *const u8));
        if (!(!(ptr).is_null())) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] load %s failed 1, maybe not this item\n\0".as_ptr()) as *const u8), ((b"parse_csvfile\0".as_ptr()) as *const u8), (522 as i32), target_name) };
            return ((4 as i32)).wrapping_neg();
        }
        goto_next_line((((&raw mut (ptr))) as *mut *mut u8));
        if (((!(!(ptr).is_null()))) || (((strlen(((ptr) as *const u8))) == ((0 as u64))))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] load %s failed 2!\n\0".as_ptr()) as *const u8), ((b"parse_csvfile\0".as_ptr()) as *const u8), (528 as i32), target_name) };
            return ((5 as i32)).wrapping_neg();
        }
        if !(data).is_null() {
            ret = parse_valid_data(buf, ((size) as i64), ptr, data, rows);
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] load %s failed 3!\n\0".as_ptr()) as *const u8), ((b"parse_csvfile\0".as_ptr()) as *const u8), (535 as i32), target_name) };
            return ((4 as i32)).wrapping_neg();
        }
    } else {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] ret=%d, read_ret=%d\n\0".as_ptr()) as *const u8), ((b"parse_csvfile\0".as_ptr()) as *const u8), (539 as i32), ret, read_ret) };
        ret = ((6 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 546
unsafe extern "C" fn goodix_init_params(mut ts_test: *mut goodix_ts_test) {
    let mut ts: *mut goodix_ts_core = (*(ts_test)).ts;
    let mut test_params: *mut ts_test_params = (((&raw mut (*(ts_test)).test_params)) as *mut ts_test_params);
    (*(test_params)).rawdata_addr = goodix_ic_info_misc::__fld_get_mutual_rawdata_addr((((&raw mut ((*(ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    (*(test_params)).noisedata_addr = goodix_ic_info_misc::__fld_get_mutual_diffdata_addr((((&raw mut ((*(ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    (*(test_params)).self_rawdata_addr = goodix_ic_info_misc::__fld_get_self_rawdata_addr((((&raw mut ((*(ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    (*(test_params)).self_noisedata_addr = goodix_ic_info_misc::__fld_get_self_diffdata_addr((((&raw mut ((*(ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    (*(test_params)).drv_num = (((((*(ts)).ic_info).parm).drv_num) as u32);
    (*(test_params)).sen_num = (((((*(ts)).ic_info).parm).sen_num) as u32);
    if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((4 as i32))) {
        (*(test_params)).params_info = (((&raw mut (params_bra))) as *mut params_info_t);
    } else {
        if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((5 as i32))) {
            (*(test_params)).params_info = (((&raw mut (params_brb))) as *mut params_info_t);
        } else {
            (*(test_params)).params_info = (((&raw mut (params_brd))) as *mut params_info_t);
        }
    }
}

// source line 567
unsafe extern "C" fn goodix_init_testlimits(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut data_buf: [u32; 10] = core::mem::zeroed::<[u32; 10]>();
    let mut temp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut test_params: *mut ts_test_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ts_test_params);
    let mut ts_core: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut firmware: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut limit_file: [u8; 100] = core::mem::zeroed::<[u8; 100]>();
    let mut tx: u32 = 0 as u32;
    let mut rx: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_free: {
        data_buf = { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        temp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        test_params = (((&raw mut (*(ts_test)).test_params)) as *mut ts_test_params);
        ts_core = (*(ts_test)).ts;
        firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        dev = (((&raw mut (*((*(ts_core)).pdev)).dev)) as *mut device);
        limit_file = { let mut __init: [u8; 100] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        tx = (*(test_params)).drv_num;
        rx = (*(test_params)).sen_num;
        scnprintf((((&raw mut (limit_file))) as *mut u8), (100 as u64), ((b"%s_test_limits_%d.csv\0".as_ptr()) as *const u8), ((b"goodix\0".as_ptr()) as *mut u8), ((((*(ts_core)).fw_version).sensor_id) as i32));
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] limit_file_name:%s\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (583 as i32), (((&raw mut (limit_file))) as *mut u8)) };
        ret = request_firmware((((&raw mut (firmware))) as *mut *const firmware), (((((&raw mut (limit_file))) as *mut u8)) as *const u8), dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] limits file [%s] not available\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (587 as i32), (((&raw mut (limit_file))) as *mut u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(firmware).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] request_firmware failed\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (591 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(firmware)).size) <= ((0 as u64))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] request_firmware, limits param length error,len:%zu\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (596 as i32), (*(firmware)).size) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit_free;
        }
        temp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(firmware)).size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(firmware)).size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(temp_buf).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] kzalloc bytes failed.\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (602 as i32)) };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit_free;
        }
        memcpy(((temp_buf) as *mut core::ffi::c_void), (((*(firmware)).data) as *const core::ffi::c_void), (*(firmware)).size);
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"test_config\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).cfg_buf)) as *mut i32), (1 as i32), (4096 as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Can't find %s\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (612 as i32), ((b"test_config\0".as_ptr()) as *mut u8)) };
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK, cfg_len:%d\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (614 as i32), ((b"test_config\0".as_ptr()) as *mut u8), ret) };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (ret))) { break '__kf_loop_1; }
                    (*((((&raw mut ((*(ts_test)).test_config).data)) as *mut u8)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(test_params)).cfg_buf)) as *mut i32)).wrapping_offset((i) as isize))) as u8);
                }
            }
            ((*(ts_test)).test_config).len = ret;
        }
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"special_raw_min\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).min_limits)) as *mut i32), ((rx) as i32), ((tx) as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed get min_limits\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (624 as i32)) };
            break '__lbl_exit_free;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (627 as i32), ((b"special_raw_min\0".as_ptr()) as *mut u8)) };
        }
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"special_raw_max\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).max_limits)) as *mut i32), ((rx) as i32), ((tx) as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed get max_limits\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (633 as i32)) };
            break '__lbl_exit_free;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (636 as i32), ((b"special_raw_max\0".as_ptr()) as *mut u8)) };
        }
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"special_raw_delta\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).deviation_limits)) as *mut i32), ((rx) as i32), ((tx) as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed get delta limit\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (642 as i32)) };
            break '__lbl_exit_free;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (645 as i32), ((b"special_raw_delta\0".as_ptr()) as *mut u8)) };
        }
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"special_selfraw_min\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).self_min_limits)) as *mut i32), (1 as i32), ((((tx).wrapping_add(rx))) as i32));
        { let __old = ret; let __nv = (__old | (parse_csvfile(temp_buf, (*(firmware)).size, ((b"special_selfraw_max\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).self_max_limits)) as *mut i32), (1 as i32), ((((tx).wrapping_add(rx))) as i32)))); ret = __nv; __nv };
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Can't find self_min_max_limits, ship this item\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (655 as i32)) };
            ret = (0 as i32);
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((6 as i32)) as isize)) = ((0 as i32)) != 0;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (659 as i32), ((b"special_selfraw_min\0".as_ptr()) as *mut u8)) };
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (660 as i32), ((b"special_selfraw_max\0".as_ptr()) as *mut u8)) };
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((6 as i32)) as isize)) = ((1 as i32)) != 0;
        }
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"noise_data_limit\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).noise_threshold)) as *mut i32), (1 as i32), (1 as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Can't find noise_threshold, skip this item\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (668 as i32)) };
            ret = (0 as i32);
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)) = ((0 as i32)) != 0;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (672 as i32), ((b"noise_data_limit\0".as_ptr()) as *mut u8)) };
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)) = ((1 as i32)) != 0;
        }
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"noise_selfdata_limit\0".as_ptr()) as *mut u8), (((&raw mut (*(test_params)).self_noise_threshold)) as *mut i32), (1 as i32), (1 as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Can't find self_noise_threshold, skip this item\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (680 as i32)) };
            ret = (0 as i32);
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((7 as i32)) as isize)) = ((0 as i32)) != 0;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (684 as i32), ((b"noise_selfdata_limit\0".as_ptr()) as *mut u8)) };
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((7 as i32)) as isize)) = ((1 as i32)) != 0;
        }
        ret = parse_csvfile(temp_buf, (*(firmware)).size, ((b"shortciurt_threshold\0".as_ptr()) as *mut u8), (((((&raw mut (data_buf))) as *mut u32)) as *mut i32), (1 as i32), (7 as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Can't find short shortciurt_threshold, skip this item\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (692 as i32)) };
            ret = (0 as i32);
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((5 as i32)) as isize)) = ((0 as i32)) != 0;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] parse_csvfile %s OK\n\0".as_ptr()) as *const u8), ((b"goodix_init_testlimits\0".as_ptr()) as *const u8), (696 as i32), ((b"shortciurt_threshold\0".as_ptr()) as *mut u8)) };
            (*((((&raw mut (*(test_params)).test_items)) as *mut bool)).wrapping_offset(((5 as i32)) as isize)) = ((1 as i32)) != 0;
            (*(test_params)).short_threshold = (*((((&raw mut (data_buf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*(test_params)).r_drv_drv_threshold = (*((((&raw mut (data_buf))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            (*(test_params)).r_drv_sen_threshold = (*((((&raw mut (data_buf))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            (*(test_params)).r_sen_sen_threshold = (*((((&raw mut (data_buf))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            (*(test_params)).r_drv_gnd_threshold = (*((((&raw mut (data_buf))) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
            (*(test_params)).r_sen_gnd_threshold = (*((((&raw mut (data_buf))) as *mut u32)).wrapping_offset(((5 as i32)) as isize));
            (*(test_params)).avdd_value = (*((((&raw mut (data_buf))) as *mut u32)).wrapping_offset(((6 as i32)) as isize));
        }
    } // label: exit_free
    kfree(((temp_buf) as *const core::ffi::c_void));
    release_firmware(firmware);
    return ret;
    0 as i32
}

// source line 713
unsafe extern "C" fn goodix_tptest_prepare(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cfg: *mut goodix_ic_config = (((&raw mut (*(ts_test)).test_config)) as *mut goodix_ic_config);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] TP test prepare IN\n\0".as_ptr()) as *const u8), ((b"goodix_tptest_prepare\0".as_ptr()) as *const u8), (718 as i32)) };
    goodix_init_params(ts_test);
    ret = goodix_init_testlimits(ts_test);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to init testlimits from csv.\n\0".as_ptr()) as *const u8), ((b"goodix_tptest_prepare\0".as_ptr()) as *const u8), (724 as i32)) };
        return ret;
    }
    ts_test_irq_enable(ts_test, ((0 as i32)) != 0);
    goodix_ts_blocking_notify((((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((*(cfg)).len) > ((0 as i32))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Test config exists and send it\n\0".as_ptr()) as *const u8), ((b"goodix_tptest_prepare\0".as_ptr()) as *const u8), (735 as i32)) };
        ret = (((*((*((*(ts_test)).ts)).hw_ops)).send_config).unwrap_unchecked())((*(ts_test)).ts, (((&raw mut (*(cfg)).data)) as *mut u8), (*(cfg)).len);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Send test config failed, exit\n\0".as_ptr()) as *const u8), ((b"goodix_tptest_prepare\0".as_ptr()) as *const u8), (738 as i32)) };
            goodix_ts_blocking_notify((((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            ts_test_irq_enable(ts_test, ((1 as i32)) != 0);
            return ret;
        }
    }
    return (0 as i32);
}

// source line 748
unsafe extern "C" fn goodix_tptest_finish(mut ts_test: *mut goodix_ts_test) {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] TP test finish IN\n\0".as_ptr()) as *const u8), ((b"goodix_tptest_finish\0".as_ptr()) as *const u8), (750 as i32)) };
    ts_test_reset(ts_test, (((100 as i32)) as u32));
    if ((((*(ts_test)).test_config).len) > ((0 as i32))) {
        if (ts_test_send_config(ts_test, (1 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Send normal config failed\n\0".as_ptr()) as *const u8), ((b"goodix_tptest_finish\0".as_ptr()) as *const u8), (756 as i32)) };
        }
    }
    goodix_ts_blocking_notify((((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    ts_test_irq_enable(ts_test, ((1 as i32)) != 0);
}

// source line 769
unsafe extern "C" fn goodix_short_test_prepare(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut tmp_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut fw_ver: goodix_fw_version = core::mem::zeroed::<goodix_fw_version>();
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut resend: i32 = 0 as i32;
    let mut status: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                resend = (3 as i32);
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] short test prepare IN\n\0".as_ptr()) as *const u8), ((b"goodix_short_test_prepare\0".as_ptr()) as *const u8), (778 as i32)) };
                (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((3 as i32)) as u8);
                (tmp_cmd).len = (((4 as i32)) as u8);
                (tmp_cmd).cmd = (((133 as i32)) as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: resend_cmd
            1 => {
                ret = ts_test_send_cmd(ts_test, (((&raw mut (tmp_cmd))) as *mut goodix_ts_cmd));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] send test mode failed\n\0".as_ptr()) as *const u8), ((b"goodix_short_test_prepare\0".as_ptr()) as *const u8), (786 as i32)) };
                    return ret;
                }
                retry = (3 as i32);
                '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
                    msleep((((40 as i32)) as u32));
                    if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((4 as i32))) {
                        ret = ts_test_read_version(ts_test, (((&raw mut (fw_ver))) as *mut goodix_fw_version));
                        if ((ret) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] read test version failed\n\0".as_ptr()) as *const u8), ((b"goodix_short_test_prepare\0".as_ptr()) as *const u8), (796 as i32)) };
                            return ret;
                        }
                        ret = memcmp((((((((((&raw mut (fw_ver).patch_pid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"OST\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"OST\0".as_ptr()) as *const u8)));
                        if ((ret) == ((0 as i32))) {
                            return (0 as i32);
                        }
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] patch ID dismatch %s != %s\n\0".as_ptr()) as *const u8), ((b"goodix_short_test_prepare\0".as_ptr()) as *const u8), (802 as i32), (((&raw mut (fw_ver).patch_pid)) as *mut u8), ((b"OST\0".as_ptr()) as *mut u8)) };
                    } else {
                        ret = ts_test_read(ts_test, (((66560 as i32)) as u32), (((&raw mut (status))) as *mut u8), (((1 as i32)) as u32));
                        if (((!((ret) != 0))) && (((((status) as i32)) == ((170 as i32))))) {
                            return (0 as i32);
                        }
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] short_mode_status=0x%02x ret=%d\n\0".as_ptr()) as *const u8), ((b"goodix_short_test_prepare\0".as_ptr()) as *const u8), (807 as i32), ((status) as i32), ret) };
                    }
                }
                if ({ let __old = resend; let __nv = (__old).wrapping_sub(1); resend = __nv; __old }) != 0 {
                    ts_test_reset(ts_test, (((100 as i32)) as u32));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                return ((22 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 819
unsafe extern "C" fn map_die2pin(mut test_params: *mut ts_test_params, mut chn_num: u32) -> u32 {
    let mut i: i32 = (0 as i32);
    let mut res: u32 = (((255 as i32)) as u32);
    if (((chn_num) & ((((128 as i32)) as u32)))) != 0 {
        chn_num = ((((chn_num) & ((((!((128 as i32)))) as u32)))).wrapping_add((*((*(test_params)).params_info)).max_sen_num));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(test_params)).params_info)).max_sen_num))) { break '__kf_loop_1; }
            if (((((*((*((*(test_params)).params_info)).sen_map).wrapping_offset((i) as isize))) as u32)) == (chn_num)) {
                res = ((i) as u32);
                break '__kf_loop_1;
            }
        }
    }
    if ((res) != ((((255 as i32)) as u32))) {
        return res;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(test_params)).params_info)).max_drv_num))) { break '__kf_loop_2; }
            if (((((*((*((*(test_params)).params_info)).drv_map).wrapping_offset((i) as isize))) as u32)) == (chn_num)) {
                res = ((i) as u32);
                break '__kf_loop_2;
            }
        }
    }
    if ((((i) as u32)) >= ((*((*(test_params)).params_info)).max_drv_num)) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Faild found corrresponding channel num:%d\n\0".as_ptr()) as *const u8), ((b"map_die2pin\0".as_ptr()) as *const u8), (844 as i32), chn_num) };
    } else {
        { let __old = res; let __nv = (__old | ((((128 as i32)) as u32))); res = __nv; __nv };
    }
    return res;
}

// source line 851
unsafe extern "C" fn goodix_save_short_res(mut params: *mut ts_test_params, mut chn1: u16, mut chn2: u16, mut r: i32) {
    let mut i: i32 = 0 as i32;
    let mut repeat_cnt: u8 = (0 as u8);
    let mut repeat: u8 = (0 as u8);
    let mut ts_test: *mut goodix_ts_test = { {
}
(((((((params) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ts_test) };
    let mut short_res: *mut ts_short_res = (((&raw mut (*(ts_test)).short_res)) as *mut ts_short_res);
    if ((((((chn1) as i32)) == (((chn2) as i32)))) || ((((((*(short_res)).short_num) as i32)) >= ((15 as i32))))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(short_res)).short_num) as i32)))) { break '__kf_loop_1; }
            repeat_cnt = (0 as u8);
            if (((((*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((4 as i32)).wrapping_mul(i))) as isize))) as i32)) == (((chn1) as i32))) {
                { let __old = repeat_cnt; let __nv = (__old).wrapping_add(1); repeat_cnt = __nv; __old };
            }
            if (((((*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((4 as i32)).wrapping_mul(i))) as isize))) as i32)) == (((chn2) as i32))) {
                { let __old = repeat_cnt; let __nv = (__old).wrapping_add(1); repeat_cnt = __nv; __old };
            }
            if (((((*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((((4 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize))) as i32)) == (((chn1) as i32))) {
                { let __old = repeat_cnt; let __nv = (__old).wrapping_add(1); repeat_cnt = __nv; __old };
            }
            if (((((*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((((4 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize))) as i32)) == (((chn2) as i32))) {
                { let __old = repeat_cnt; let __nv = (__old).wrapping_add(1); repeat_cnt = __nv; __old };
            }
            if ((((repeat_cnt) as i32)) >= ((2 as i32))) {
                repeat = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if ((((repeat) as i32)) == ((0 as i32))) {
        (*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((4 as i32)).wrapping_mul((((*(short_res)).short_num) as i32)))) as isize)) = ((chn1) as i16);
        (*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((((4 as i32)).wrapping_mul((((*(short_res)).short_num) as i32)))).wrapping_add((1 as i32)))) as isize)) = ((chn2) as i16);
        (*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((((4 as i32)).wrapping_mul((((*(short_res)).short_num) as i32)))).wrapping_add((2 as i32)))) as isize)) = ((((((r) >> (((8 as i32)) as u32))) & ((255 as i32)))) as i16);
        (*((((&raw mut (*(short_res)).short_msg)) as *mut i16)).wrapping_offset(((((((4 as i32)).wrapping_mul((((*(short_res)).short_num) as i32)))).wrapping_add((3 as i32)))) as isize)) = ((((r) & ((255 as i32)))) as i16);
        if (((((*(short_res)).short_num) as i32)) < ((15 as i32))) {
            { let __lp = ((&raw mut (*(short_res)).short_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
}

// source line 889
unsafe extern "C" fn gdix_check_tx_tx_shortcircut(mut ts_test: *mut goodix_ts_test, mut short_ch_num: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut err: i32 = (0 as i32);
    let mut r_threshold: u32 = (0 as u32);
    let mut short_r: u32 = (0 as u32);
    let mut size: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut adc_signal: u16 = (0 as u16);
    let mut master_pin_num: u8 = 0 as u8;
    let mut slave_pin_num: u8 = 0 as u8;
    let mut data_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_reg: u32 = 0 as u32;
    let mut test_params: *mut ts_test_params = (((&raw mut (*(ts_test)).test_params)) as *mut ts_test_params);
    let mut max_drv_num: i32 = (((*((*(test_params)).params_info)).max_drv_num) as i32);
    let mut max_sen_num: i32 = (((*((*(test_params)).params_info)).max_sen_num) as i32);
    let mut self_capdata: u16 = 0 as u16;
    let mut short_die_num: u16 = (0 as u16);
    size = (((((4 as i32)).wrapping_add(((max_drv_num).wrapping_mul((2 as i32)))))).wrapping_add((2 as i32)));
    data_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(data_buf).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to alloc memory\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (907 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    data_reg = (*((*(test_params)).params_info)).drv_drv_selfcode_reg;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((short_ch_num) as i32)))) { break '__kf_loop_1; }
            ret = ts_test_read(ts_test, data_reg, data_buf, ((size) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed read Drv-to-Drv short rawdata\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (915 as i32)) };
                err = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            if (checksum_cmp(((data_buf) as *const u8), size, (0 as i32))) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Drv-to-Drv adc data checksum error\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (921 as i32)) };
                err = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            r_threshold = (*(test_params)).r_drv_drv_threshold;
            short_die_num = __le16_to_cpup(((((((((data_buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u16)) as *const u16));
            { let __old = short_die_num; let __nv = __old.wrapping_sub(((max_sen_num) as u16)); short_die_num = __nv; __nv };
            if ((((short_die_num) as i32)) >= (max_drv_num)) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid short pad num:%d\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (931 as i32), ((((short_die_num) as i32)).wrapping_add(max_sen_num))) };
                continue '__kf_loop_1;
            }
            self_capdata = __le16_to_cpup(((((((((data_buf).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u16)) as *const u16));
            if ((((((self_capdata) as i32)) == ((65535 as i32)))) || (((((self_capdata) as i32)) == ((0 as i32))))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid self_capdata:0x%x\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (938 as i32), ((self_capdata) as i32)) };
                continue '__kf_loop_1;
            }
            {
                j = ((((short_die_num) as i32)).wrapping_add((1 as i32)));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (max_drv_num))) { break '__kf_loop_2; }
                    adc_signal = __le16_to_cpup(((((((((data_buf).wrapping_offset(((((4 as i32)).wrapping_add(((j).wrapping_mul((2 as i32)))))) as isize))) as *mut u8)) as *mut u16)) as *const u16));
                    if ((((adc_signal) as u32)) < ((*(test_params)).short_threshold)) {
                        continue '__kf_loop_2;
                    }
                    short_r = ((cal_cha_to_cha_res(ts_test, ((self_capdata) as i32), ((adc_signal) as i32))) as u32);
                    if ((short_r) < (r_threshold)) {
                        master_pin_num = ((map_die2pin(test_params, ((((((short_die_num) as i32)).wrapping_add(max_sen_num))) as u32))) as u8);
                        slave_pin_num = ((map_die2pin(test_params, ((((j).wrapping_add(max_sen_num))) as u32))) as u8);
                        if ((((((master_pin_num) as i32)) == ((255 as i32)))) || (((((slave_pin_num) as i32)) == ((255 as i32))))) {
                            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] WARNNING invalid pin\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (955 as i32)) };
                            continue '__kf_loop_2;
                        }
                        goodix_save_short_res(test_params, ((master_pin_num) as u16), ((slave_pin_num) as u16), ((short_r) as i32));
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] short circut:R=%dK,R_Threshold=%dK\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (961 as i32), short_r, r_threshold) };
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] %s%d--%s%d shortcircut\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_tx_shortcircut\0".as_ptr()) as *const u8), (966 as i32), (if (((((master_pin_num) as i32)) & ((128 as i32)))) != 0 { ((b"DRV\0".as_ptr()) as *mut u8) } else { ((b"SEN\0".as_ptr()) as *mut u8) }), ((((master_pin_num) as i32)) & ((!((128 as i32))))), (if (((((slave_pin_num) as i32)) & ((128 as i32)))) != 0 { ((b"DRV\0".as_ptr()) as *mut u8) } else { ((b"SEN\0".as_ptr()) as *mut u8) }), ((((slave_pin_num) as i32)) & ((!((128 as i32)))))) };
                        err = ((22 as i32)).wrapping_neg();
                    }
                }
            }
            { let __old = data_reg; let __nv = __old.wrapping_add(((size) as u32)); data_reg = __nv; __nv };
        }
    }
    kfree(((data_buf) as *const core::ffi::c_void));
    return err;
}

// source line 977
unsafe extern "C" fn gdix_check_rx_rx_shortcircut(mut ts_test: *mut goodix_ts_test, mut short_ch_num: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut err: i32 = (0 as i32);
    let mut r_threshold: u32 = (0 as u32);
    let mut short_r: u32 = (0 as u32);
    let mut size: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut adc_signal: u16 = (0 as u16);
    let mut master_pin_num: u8 = 0 as u8;
    let mut slave_pin_num: u8 = 0 as u8;
    let mut data_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_reg: u32 = 0 as u32;
    let mut test_params: *mut ts_test_params = (((&raw mut (*(ts_test)).test_params)) as *mut ts_test_params);
    let mut max_sen_num: i32 = (((*((*(test_params)).params_info)).max_sen_num) as i32);
    let mut self_capdata: u16 = 0 as u16;
    let mut short_die_num: u16 = (0 as u16);
    size = (((((4 as i32)).wrapping_add(((max_sen_num).wrapping_mul((2 as i32)))))).wrapping_add((2 as i32)));
    data_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(data_buf).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to alloc memory\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (994 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    data_reg = (*((*(test_params)).params_info)).sen_sen_selfcode_reg;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((short_ch_num) as i32)))) { break '__kf_loop_1; }
            ret = ts_test_read(ts_test, data_reg, data_buf, ((size) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed read Sen-to-Sen short rawdata\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (1002 as i32)) };
                err = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            if (checksum_cmp(((data_buf) as *const u8), size, (0 as i32))) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Sen-to-Sen adc data checksum error\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (1008 as i32)) };
                err = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            r_threshold = (*(test_params)).r_sen_sen_threshold;
            short_die_num = __le16_to_cpup(((((((((data_buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u16)) as *const u16));
            if ((((short_die_num) as i32)) >= (max_sen_num)) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid short pad num:%d\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (1016 as i32), ((short_die_num) as i32)) };
                continue '__kf_loop_1;
            }
            self_capdata = __le16_to_cpup(((((((((data_buf).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u16)) as *const u16));
            if ((((((self_capdata) as i32)) == ((65535 as i32)))) || (((((self_capdata) as i32)) == ((0 as i32))))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid self_capdata:0x%x\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (1023 as i32), ((self_capdata) as i32)) };
                continue '__kf_loop_1;
            }
            {
                j = ((((short_die_num) as i32)).wrapping_add((1 as i32)));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (max_sen_num))) { break '__kf_loop_2; }
                    adc_signal = __le16_to_cpup(((((((((data_buf).wrapping_offset(((((4 as i32)).wrapping_add(((j).wrapping_mul((2 as i32)))))) as isize))) as *mut u8)) as *mut u16)) as *const u16));
                    if ((((adc_signal) as u32)) < ((*(test_params)).short_threshold)) {
                        continue '__kf_loop_2;
                    }
                    short_r = ((cal_cha_to_cha_res(ts_test, ((self_capdata) as i32), ((adc_signal) as i32))) as u32);
                    if ((short_r) < (r_threshold)) {
                        master_pin_num = ((map_die2pin(test_params, ((short_die_num) as u32))) as u8);
                        slave_pin_num = ((map_die2pin(test_params, ((j) as u32))) as u8);
                        if ((((((master_pin_num) as i32)) == ((255 as i32)))) || (((((slave_pin_num) as i32)) == ((255 as i32))))) {
                            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] WARNNING invalid pin\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (1038 as i32)) };
                            continue '__kf_loop_2;
                        }
                        goodix_save_short_res(test_params, ((master_pin_num) as u16), ((slave_pin_num) as u16), ((short_r) as i32));
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] short circut:R=%dK,R_Threshold=%dK\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (1044 as i32), short_r, r_threshold) };
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] %s%d--%s%d shortcircut\n\0".as_ptr()) as *const u8), ((b"gdix_check_rx_rx_shortcircut\0".as_ptr()) as *const u8), (1049 as i32), (if (((((master_pin_num) as i32)) & ((128 as i32)))) != 0 { ((b"DRV\0".as_ptr()) as *mut u8) } else { ((b"SEN\0".as_ptr()) as *mut u8) }), ((((master_pin_num) as i32)) & ((!((128 as i32))))), (if (((((slave_pin_num) as i32)) & ((128 as i32)))) != 0 { ((b"DRV\0".as_ptr()) as *mut u8) } else { ((b"SEN\0".as_ptr()) as *mut u8) }), ((((slave_pin_num) as i32)) & ((!((128 as i32)))))) };
                        err = ((22 as i32)).wrapping_neg();
                    }
                }
            }
            { let __old = data_reg; let __nv = __old.wrapping_add(((size) as u32)); data_reg = __nv; __nv };
        }
    }
    kfree(((data_buf) as *const core::ffi::c_void));
    return err;
}

// source line 1060
unsafe extern "C" fn gdix_check_tx_rx_shortcircut(mut ts_test: *mut goodix_ts_test, mut short_ch_num: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut err: i32 = (0 as i32);
    let mut r_threshold: u32 = (0 as u32);
    let mut short_r: u32 = (0 as u32);
    let mut size: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut adc_signal: u16 = (0 as u16);
    let mut master_pin_num: u8 = 0 as u8;
    let mut slave_pin_num: u8 = 0 as u8;
    let mut data_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_reg: u32 = 0 as u32;
    let mut test_params: *mut ts_test_params = (((&raw mut (*(ts_test)).test_params)) as *mut ts_test_params);
    let mut max_drv_num: i32 = (((*((*(test_params)).params_info)).max_drv_num) as i32);
    let mut max_sen_num: i32 = (((*((*(test_params)).params_info)).max_sen_num) as i32);
    let mut self_capdata: u16 = 0 as u16;
    let mut short_die_num: u16 = (0 as u16);
    size = (((((4 as i32)).wrapping_add(((max_drv_num).wrapping_mul((2 as i32)))))).wrapping_add((2 as i32)));
    data_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(data_buf).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to alloc memory\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1078 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    data_reg = (*((*(test_params)).params_info)).drv_sen_selfcode_reg;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((short_ch_num) as i32)))) { break '__kf_loop_1; }
            ret = ts_test_read(ts_test, data_reg, data_buf, ((size) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed read Drv-to-Sen short rawdata\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1086 as i32)) };
                err = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            if (checksum_cmp(((data_buf) as *const u8), size, (0 as i32))) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Drv-to-Sen adc data checksum error\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1092 as i32)) };
                err = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            r_threshold = (*(test_params)).r_drv_sen_threshold;
            short_die_num = __le16_to_cpup(((((((((data_buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u16)) as *const u16));
            if ((((short_die_num) as i32)) >= (max_sen_num)) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid short pad num:%d\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1100 as i32), ((short_die_num) as i32)) };
                continue '__kf_loop_1;
            }
            self_capdata = __le16_to_cpup(((((((((data_buf).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u16)) as *const u16));
            if ((((((self_capdata) as i32)) == ((65535 as i32)))) || (((((self_capdata) as i32)) == ((0 as i32))))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalid self_capdata:0x%x\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1107 as i32), ((self_capdata) as i32)) };
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (max_drv_num))) { break '__kf_loop_2; }
                    adc_signal = __le16_to_cpup(((((((((data_buf).wrapping_offset(((((4 as i32)).wrapping_add(((j).wrapping_mul((2 as i32)))))) as isize))) as *mut u8)) as *mut u16)) as *const u16));
                    if ((((adc_signal) as u32)) < ((*(test_params)).short_threshold)) {
                        continue '__kf_loop_2;
                    }
                    short_r = ((cal_cha_to_cha_res(ts_test, ((self_capdata) as i32), ((adc_signal) as i32))) as u32);
                    if ((short_r) < (r_threshold)) {
                        master_pin_num = ((map_die2pin(test_params, ((short_die_num) as u32))) as u8);
                        slave_pin_num = ((map_die2pin(test_params, ((((j).wrapping_add(max_sen_num))) as u32))) as u8);
                        if ((((((master_pin_num) as i32)) == ((255 as i32)))) || (((((slave_pin_num) as i32)) == ((255 as i32))))) {
                            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] WARNNING invalid pin\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1122 as i32)) };
                            continue '__kf_loop_2;
                        }
                        goodix_save_short_res(test_params, ((master_pin_num) as u16), ((slave_pin_num) as u16), ((short_r) as i32));
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] short circut:R=%dK,R_Threshold=%dK\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1128 as i32), short_r, r_threshold) };
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] %s%d--%s%d shortcircut\n\0".as_ptr()) as *const u8), ((b"gdix_check_tx_rx_shortcircut\0".as_ptr()) as *const u8), (1133 as i32), (if (((((master_pin_num) as i32)) & ((128 as i32)))) != 0 { ((b"DRV\0".as_ptr()) as *mut u8) } else { ((b"SEN\0".as_ptr()) as *mut u8) }), ((((master_pin_num) as i32)) & ((!((128 as i32))))), (if (((((slave_pin_num) as i32)) & ((128 as i32)))) != 0 { ((b"DRV\0".as_ptr()) as *mut u8) } else { ((b"SEN\0".as_ptr()) as *mut u8) }), ((((slave_pin_num) as i32)) & ((!((128 as i32)))))) };
                        err = ((22 as i32)).wrapping_neg();
                    }
                }
            }
            { let __old = data_reg; let __nv = __old.wrapping_add(((size) as u32)); data_reg = __nv; __nv };
        }
    }
    kfree(((data_buf) as *const core::ffi::c_void));
    return err;
}

// source line 1144
unsafe extern "C" fn gdix_check_resistance_to_gnd(mut test_params: *mut ts_test_params, mut adc_signal: u16, mut pos: u32) -> i32 {
    let mut r: i64 = (0 as i64);
    let mut r_th: u16 = (0 as u16);
    let mut avdd_value: u16 = (0 as u16);
    let mut chn_id_tmp: u16 = (0 as u16);
    let mut pin_num: u8 = (0 as u8);
    let mut short_type: u16 = 0 as u16;
    let mut ts_test: *mut goodix_ts_test = { {
}
(((((((test_params) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ts_test) };
    let mut max_drv_num: i32 = (((*((*(test_params)).params_info)).max_drv_num) as i32);
    let mut max_sen_num: i32 = (((*((*(test_params)).params_info)).max_sen_num) as i32);
    avdd_value = (((*(test_params)).avdd_value) as u16);
    short_type = ((((((adc_signal) as i32)) & ((32768 as i32)))) as u16);
    { let __old = adc_signal; let __nv = (__old & ((((!((32768 as i32)))) as u16))); adc_signal = __nv; __nv };
    if ((((adc_signal) as i32)) == ((0 as i32))) {
        adc_signal = (((1 as i32)) as u16);
    }
    if ((((short_type) as i32)) == ((0 as i32))) {
        r = ((cal_cha_to_gnd_res(ts_test, ((adc_signal) as i32))) as i64);
    } else {
        r = ((cal_cha_to_avdd_res(ts_test, ((adc_signal) as i32), ((avdd_value) as i32))) as i64);
    }
    if ((pos) < (((max_drv_num) as u32))) {
        r_th = (((*(test_params)).r_drv_gnd_threshold) as u16);
    } else {
        r_th = (((*(test_params)).r_sen_gnd_threshold) as u16);
    }
    chn_id_tmp = ((pos) as u16);
    if ((((chn_id_tmp) as i32)) < (max_drv_num)) {
        { let __old = chn_id_tmp; let __nv = __old.wrapping_add(((max_sen_num) as u16)); chn_id_tmp = __nv; __nv };
    } else {
        { let __old = chn_id_tmp; let __nv = __old.wrapping_sub(((max_drv_num) as u16)); chn_id_tmp = __nv; __nv };
    }
    if ((r) < (((r_th) as i64))) {
        pin_num = ((map_die2pin(test_params, ((chn_id_tmp) as u32))) as u8);
        goodix_save_short_res(test_params, ((pin_num) as u16), (((if (((short_type) as i32)) != 0 { (255 as i32) } else { (127 as i32) })) as u16), ((r) as i32));
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] %s%d shortcircut to %s,R=%ldK,R_Threshold=%dK\n\0".as_ptr()) as *const u8), ((b"gdix_check_resistance_to_gnd\0".as_ptr()) as *const u8), (1190 as i32), (if (((((pin_num) as i32)) & ((128 as i32)))) != 0 { ((b"DRV\0".as_ptr()) as *mut u8) } else { ((b"SEN\0".as_ptr()) as *mut u8) }), ((((pin_num) as i32)) & ((!((128 as i32))))), (if (((short_type) as i32)) != 0 { ((b"VDD\0".as_ptr()) as *mut u8) } else { ((b"GND\0".as_ptr()) as *mut u8) }), r, ((r_th) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1198
unsafe extern "C" fn gdix_check_gndvdd_shortcircut(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut adc_signal: u16 = 0 as u16;
    let mut data_reg: u32 = 0 as u32;
    let mut data_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut max_drv_num: i32 = 0 as i32;
    let mut max_sen_num: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        ret = (0 as i32);
        err = (0 as i32);
        size = (0 as i32);
        i = (0 as i32);
        adc_signal = (0 as u16);
        data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        max_drv_num = (((*(((*(ts_test)).test_params).params_info)).max_drv_num) as i32);
        max_sen_num = (((*(((*(ts_test)).test_params).params_info)).max_sen_num) as i32);
        size = ((((((max_drv_num).wrapping_add(max_sen_num))).wrapping_mul((2 as i32)))).wrapping_add((2 as i32)));
        data_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(data_buf).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to alloc memory\n\0".as_ptr()) as *const u8), ((b"gdix_check_gndvdd_shortcircut\0".as_ptr()) as *const u8), (1211 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
        data_reg = (*(((*(ts_test)).test_params).params_info)).diffcode_data_reg;
        ret = ts_test_read(ts_test, data_reg, data_buf, ((size) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed read to-gnd rawdata\n\0".as_ptr()) as *const u8), ((b"gdix_check_gndvdd_shortcircut\0".as_ptr()) as *const u8), (1219 as i32)) };
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_err_out;
        }
        if (checksum_cmp(((data_buf) as *const u8), size, (0 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] diff code checksum error\n\0".as_ptr()) as *const u8), ((b"gdix_check_gndvdd_shortcircut\0".as_ptr()) as *const u8), (1225 as i32)) };
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_err_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((max_drv_num).wrapping_add(max_sen_num))))) { break '__kf_loop_1; }
                adc_signal = __le16_to_cpup(((((((((data_buf).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as *mut u8)) as *mut u16)) as *const u16));
                ret = gdix_check_resistance_to_gnd((((&raw mut (*(ts_test)).test_params)) as *mut ts_test_params), adc_signal, ((i) as u32));
                if ((ret) != ((0 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Resistance to-gnd/vdd short\n\0".as_ptr()) as *const u8), ((b"gdix_check_gndvdd_shortcircut\0".as_ptr()) as *const u8), (1235 as i32)) };
                    err = ret;
                }
            }
        }
    } // label: err_out
    kfree(((data_buf) as *const core::ffi::c_void));
    return err;
    0 as i32
}

// source line 1245
unsafe extern "C" fn goodix_shortcircut_analysis(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut err: i32 = (0 as i32);
    let mut test_result: test_result_t = core::mem::zeroed::<test_result_t>();
    ret = ts_test_read(ts_test, (*(((*(ts_test)).test_params).params_info)).short_test_result_reg, (((((&raw mut (test_result))) as *mut test_result_t)) as *mut u8), (((8u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Read TEST_RESULT_REG failed\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_analysis\0".as_ptr()) as *const u8), (1255 as i32)) };
        return ret;
    }
    if (checksum_cmp((((((((&raw mut (test_result))) as *mut test_result_t)) as *mut u8)) as *const u8), (((8u64)) as i32), (0 as i32))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] shrot result checksum err\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_analysis\0".as_ptr()) as *const u8), (1261 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((((core::ptr::read_unaligned(((&raw mut (test_result).result)) as *const u8)) as i32)) & ((15 as i32)))) != 0)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] >>>>> No shortcircut\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_analysis\0".as_ptr()) as *const u8), (1266 as i32)) };
        return (0 as i32);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] short flag 0x%02x, drv&drv:%d, sen&sen:%d, drv&sen:%d, drv/GNDVDD:%d, sen/GNDVDD:%d\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_analysis\0".as_ptr()) as *const u8), (1271 as i32), ((core::ptr::read_unaligned(((&raw mut (test_result).result)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (test_result).drv_drv_num)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (test_result).sen_sen_num)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (test_result).drv_sen_num)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (test_result).drv_gnd_avdd_num)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (test_result).sen_gnd_avdd_num)) as *const u8)) as i32)) };
    if (core::ptr::read_unaligned(((&raw mut (test_result).drv_drv_num)) as *const u8)) != 0 {
        { let __old = err; let __nv = (__old | (gdix_check_tx_tx_shortcircut(ts_test, core::ptr::read_unaligned(((&raw mut (test_result).drv_drv_num)) as *const u8)))); err = __nv; __nv };
    }
    if (core::ptr::read_unaligned(((&raw mut (test_result).sen_sen_num)) as *const u8)) != 0 {
        { let __old = err; let __nv = (__old | (gdix_check_rx_rx_shortcircut(ts_test, core::ptr::read_unaligned(((&raw mut (test_result).sen_sen_num)) as *const u8)))); err = __nv; __nv };
    }
    if (core::ptr::read_unaligned(((&raw mut (test_result).drv_sen_num)) as *const u8)) != 0 {
        { let __old = err; let __nv = (__old | (gdix_check_tx_rx_shortcircut(ts_test, core::ptr::read_unaligned(((&raw mut (test_result).drv_sen_num)) as *const u8)))); err = __nv; __nv };
    }
    if (((((core::ptr::read_unaligned(((&raw mut (test_result).drv_gnd_avdd_num)) as *const u8)) as i32)) != 0) || ((((core::ptr::read_unaligned(((&raw mut (test_result).sen_gnd_avdd_num)) as *const u8)) as i32)) != 0)) {
        { let __old = err; let __nv = (__old | (gdix_check_gndvdd_shortcircut(ts_test))); err = __nv; __nv };
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] >>>>> short check return 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_analysis\0".as_ptr()) as *const u8), (1282 as i32), err) };
    return err;
}

// source line 1288
unsafe extern "C" fn send_test_cmd(mut ts_test: *mut goodix_ts_test, mut cmd: *mut goodix_ts_cmd) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut reg: u32 = (((66560 as i32)) as u32);
    (*(cmd)).state = (0 as u8);
    (*(cmd)).ack = (0 as u8);
    goodix_append_checksum(((((((goodix_ts_cmd::__fld_ptr_buf(((cmd) as *mut goodix_ts_cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((((*(cmd)).len) as i32)).wrapping_sub((2 as i32))), (0 as i32));
    ret = ts_test_write(ts_test, reg, ((goodix_ts_cmd::__fld_ptr_buf(((cmd) as *mut goodix_ts_cmd))) as *mut u8), (((((((*(cmd)).len) as i32)).wrapping_add((2 as i32)))) as u32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
    return ret;
}

// source line 1308
unsafe extern "C" fn goodix_shortcircut_test(mut ts_test: *mut goodix_ts_test) {
    let mut ret: i32 = (0 as i32);
    let mut retry: i32 = 0 as i32;
    let mut test_time: u16 = 0 as u16;
    let mut status: u8 = 0 as u8;
    let mut ic_type: i32 = (*((*((*(ts_test)).ts)).bus)).ic_type;
    let mut test_parm_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ---------------------- short_test begin ----------------------\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1318 as i32)) };
    ret = goodix_short_test_prepare(ts_test);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed enter short test mode\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1321 as i32)) };
        return;
    }
    ret = ts_test_read(ts_test, (*(((*(ts_test)).test_params).params_info)).short_test_time_reg, (((((&raw mut (test_time))) as *mut u16)) as *mut u8), (((2 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to get test_time, default %dms\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1330 as i32), (7000 as i32)) };
        test_time = (((7000 as i32)) as u16);
    } else {
        if ((ic_type) == ((4 as i32))) {
            { let __old = test_time; let __nv = { let __b: u16 = (((10 as i32)) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; test_time = __nv; __nv };
        }
        if ((((test_time) as i32)) > ((15000 as i32))) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] test time too long %d > %d\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1337 as i32), ((test_time) as i32), (15000 as i32)) };
            test_time = (((15000 as i32)) as u16);
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get test time %dms\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1340 as i32), ((test_time) as i32)) };
    }
    if ((ic_type) == ((4 as i32))) {
        (test_parm_cmd).len = (((10 as i32)) as u8);
        (test_parm_cmd).cmd = (((170 as i32)) as u8);
        (*((((&raw mut (test_parm_cmd).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((((*(((*(ts_test)).test_params).params_info)).dft_short_threshold) as i32)) & ((255 as i32)))) as u8);
        (*((((&raw mut (test_parm_cmd).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*(((*(ts_test)).test_params).params_info)).dft_short_threshold) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
        (*((((&raw mut (test_parm_cmd).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(((*(ts_test)).test_params).params_info)).short_diffcode_threshold) as i32)) & ((255 as i32)))) as u8);
        (*((((&raw mut (test_parm_cmd).data)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((((*(((*(ts_test)).test_params).params_info)).short_diffcode_threshold) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
        (*((((&raw mut (test_parm_cmd).data)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((((*(((*(ts_test)).test_params).params_info)).short_test_dump_num) as i32)) & ((255 as i32)))) as u8);
        (*((((&raw mut (test_parm_cmd).data)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((((*(((*(ts_test)).test_params).params_info)).short_test_dump_num) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
        ret = send_test_cmd(ts_test, (((&raw mut (test_parm_cmd))) as *mut goodix_ts_cmd));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] send INSPECT_PARAM_CMD failed\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1361 as i32)) };
            return;
        }
    } else {
        status = (0 as u8);
        ts_test_write(ts_test, (((66560 as i32)) as u32), (((&raw mut (status))) as *mut u8), (((1 as i32)) as u32));
    }
    msleep(((test_time) as u32));
    retry = (50 as i32);
    '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        ret = ts_test_read(ts_test, (*(((*(ts_test)).test_params).params_info)).short_test_status_reg, (((&raw mut (status))) as *mut u8), (((1 as i32)) as u32));
        if (((!((ret) != 0))) && (((((status) as i32)) == ((136 as i32))))) {
            break '__kf_loop_1;
        }
        msleep((((50 as i32)) as u32));
    }
    if ((retry) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] short test failed, status:0x%02x\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1393 as i32), ((status) as i32)) };
        return;
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] short_test finished, start analysis\n\0".as_ptr()) as *const u8), ((b"goodix_shortcircut_test\0".as_ptr()) as *const u8), (1398 as i32)) };
    ret = goodix_shortcircut_analysis(ts_test);
    if ((ret) < ((0 as i32))) {
        (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((2 as i32)) as u8);
    } else {
        (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((1 as i32)) as u8);
    }
}

// source line 1408
unsafe extern "C" fn goodix_cap_test_prepare(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut temp_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] cap test prepare IN\n\0".as_ptr()) as *const u8), ((b"goodix_cap_test_prepare\0".as_ptr()) as *const u8), (1413 as i32)) };
    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((3 as i32)) as u8);
    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((3 as i32)) as u8);
    if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((6 as i32)) as isize)) {
        (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (((3 as i32)) as u8);
    }
    if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)) {
        (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((3 as i32)) as u8);
    }
    if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((7 as i32)) as isize)) {
        (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = (((3 as i32)) as u8);
    }
    if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((6 as i32))) {
        (temp_cmd).cmd = (((144 as i32)) as u8);
        (*((((&raw mut (temp_cmd).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((129 as i32)) as u8);
        (temp_cmd).len = (((5 as i32)) as u8);
    } else {
        (temp_cmd).cmd = (((2 as i32)) as u8);
        (temp_cmd).len = (((4 as i32)) as u8);
    }
    ret = ts_test_send_cmd(ts_test, (((&raw mut (temp_cmd))) as *mut goodix_ts_cmd));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Enter rawdata mode failed\n\0".as_ptr()) as *const u8), ((b"goodix_cap_test_prepare\0".as_ptr()) as *const u8), (1434 as i32)) };
    }
    return ret;
}

// source line 1439
unsafe extern "C" fn goodix_cap_test_finish(mut ts_test: *mut goodix_ts_test) -> i32 {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] cap_test finished\n\0".as_ptr()) as *const u8), ((b"goodix_cap_test_finish\0".as_ptr()) as *const u8), (1441 as i32)) };
    ts_test_reset(ts_test, (((100 as i32)) as u32));
    return (0 as i32);
}

// source line 1447
unsafe extern "C" fn goodix_cache_rawdata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut val: u8 = 0 as u8;
    let mut frame_buf: [u8; 1700] = core::mem::zeroed::<[u8; 1700]>();
    let mut frame_head: *mut frame_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frame_head);
    let mut cd: *mut goodix_ts_core = (*(ts_test)).ts;
    let mut cur_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sen_num: u32 = ((*(ts_test)).test_params).sen_num;
    let mut drv_num: u32 = ((*(ts_test)).test_params).drv_num;
    let mut data_size: u32 = ((sen_num).wrapping_mul(drv_num));
    let mut data_addr: u32 = ((*(ts_test)).test_params).rawdata_addr;
    let mut flag_addr: u32 = goodix_ic_info_misc::__fld_get_touch_data_addr((((&raw mut ((*((*(ts_test)).ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    if (((*((*((*(ts_test)).ts)).bus)).ic_type) == ((6 as i32))) {
        flag_addr = goodix_ic_info_misc::__fld_get_frame_data_addr((((&raw mut ((*((*(ts_test)).ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            val = (0 as u8);
            ret = ts_test_write(ts_test, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] clean touch event failed, exit\n\0".as_ptr()) as *const u8), ((b"goodix_cache_rawdata\0".as_ptr()) as *const u8), (1470 as i32)) };
                return ((11 as i32)).wrapping_neg();
            }
            retry = (20 as i32);
            '__kf_loop_2: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
                usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
                ret = ts_test_read(ts_test, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
                if (((!((ret) != 0))) && ((((((val) as i32)) & ((128 as i32)))) != 0)) {
                    break '__kf_loop_2;
                }
            }
            if ((retry) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] rawdata is not ready val:0x%02x i:%d, exit\n\0".as_ptr()) as *const u8), ((b"goodix_cache_rawdata\0".as_ptr()) as *const u8), (1481 as i32), ((val) as i32), i) };
                return ((11 as i32)).wrapping_neg();
            }
            if (((*((*(cd)).bus)).ic_type) == ((6 as i32))) {
                ret = ts_test_read(ts_test, flag_addr, (((&raw mut (frame_buf))) as *mut u8), (((1700u64)) as u32));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32), (0 as i32))) != 0 {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame head checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_rawdata\0".as_ptr()) as *const u8), (1491 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                frame_head = (((((&raw mut (frame_buf))) as *mut u8)) as *mut frame_head);
                if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((frame_head::__fld_get_cur_frame_len(((frame_head) as *const frame_head))) as i32), (1 as i32))) != 0 {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame body checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_rawdata\0".as_ptr()) as *const u8), (1497 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                cur_ptr = (((&raw mut (frame_buf))) as *mut u8);
                { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
                { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_attr_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
                { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_log_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
                memcpy((((((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)) as *mut u8)) as *mut core::ffi::c_void), (((cur_ptr).wrapping_offset(((8 as i32)) as isize)) as *const core::ffi::c_void), ((((((goodix_ic_info_misc::__fld_get_mutual_struct_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)).wrapping_sub((8 as i32)))) as u64));
            } else {
                ret = ts_test_read(ts_test, data_addr, (((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)) as *mut u8), ((((((data_size) as u64)).wrapping_mul((2u64)))) as u32));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
            }
            ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).size = data_size;
            goodix_rotate_abcd2cbad(((drv_num) as i32), ((sen_num) as i32), (((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16));
        }
    }
    return ret;
}

// source line 1520
unsafe extern "C" fn goodix_cache_deltadata(mut ts_test: *mut goodix_ts_test) {
    let mut data_size: u32 = 0 as u32;
    let mut tx: i32 = ((((*(ts_test)).test_params).drv_num) as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut max_val: i32 = 0 as i32;
    let mut raw: i32 = 0 as i32;
    let mut temp: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            data_size = ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).size;
            if ((data_size) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (data_size))) { break '__kf_loop_2; }
                    raw = (((*((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((j) as isize))) as i32);
                    max_val = (0 as i32);
                    if ((((j).wrapping_sub(tx))) >= ((0 as i32))) {
                        temp = (((*((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((((j).wrapping_sub(tx))) as isize))) as i32);
                        temp = (if ((((temp).wrapping_sub(raw))) < ((0 as i32))) { (((temp).wrapping_sub(raw))).wrapping_neg() } else { ((temp).wrapping_sub(raw)) });
                        max_val = (if ((max_val) > (temp)) { max_val } else { temp });
                    }
                    if ((((((j).wrapping_add(tx))) as u32)) < (data_size)) {
                        temp = (((*((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((((j).wrapping_add(tx))) as isize))) as i32);
                        temp = (if ((((temp).wrapping_sub(raw))) < ((0 as i32))) { (((temp).wrapping_sub(raw))).wrapping_neg() } else { ((temp).wrapping_sub(raw)) });
                        max_val = (if ((max_val) > (temp)) { max_val } else { temp });
                    }
                    if ((((j) > ((0 as i32)))) && (({ let __a: i32 = j; let __b: i32 = tx; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                        temp = (((*((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((((j).wrapping_sub((1 as i32)))) as isize))) as i32);
                        temp = (if ((((temp).wrapping_sub(raw))) < ((0 as i32))) { (((temp).wrapping_sub(raw))).wrapping_neg() } else { ((temp).wrapping_sub(raw)) });
                        max_val = (if ((max_val) > (temp)) { max_val } else { temp });
                    }
                    if ({ let __a: i32 = ((j).wrapping_add((1 as i32))); let __b: i32 = tx; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                        temp = (((*((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))) as i32);
                        temp = (if ((((temp).wrapping_sub(raw))) < ((0 as i32))) { (((temp).wrapping_sub(raw))).wrapping_neg() } else { ((temp).wrapping_sub(raw)) });
                        max_val = (if ((max_val) > (temp)) { max_val } else { temp });
                    }
                    (*((((&raw mut ((*((((&raw mut (*(ts_test)).accord_arr)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((j) as isize)) = (({ let __a: i32 = ((max_val).wrapping_mul((1000 as i32))); let __b: i32 = raw; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i16);
                }
            }
            ((*((((&raw mut (*(ts_test)).accord_arr)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).size = data_size;
        }
    }
}

// source line 1568
unsafe extern "C" fn goodix_cache_self_rawdata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut sen_num: u32 = ((*(ts_test)).test_params).sen_num;
    let mut drv_num: u32 = ((*(ts_test)).test_params).drv_num;
    let mut data_size: u32 = ((sen_num).wrapping_add(drv_num));
    let mut data_addr: u32 = ((*(ts_test)).test_params).self_rawdata_addr;
    let mut flag_addr: u32 = goodix_ic_info_misc::__fld_get_frame_data_addr((((&raw mut ((*((*(ts_test)).ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    let mut frame_head: *mut frame_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frame_head);
    let mut cd: *mut goodix_ts_core = (*(ts_test)).ts;
    let mut frame_buf: [u8; 1700] = core::mem::zeroed::<[u8; 1700]>();
    let mut cur_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((*((*(cd)).bus)).ic_type) == ((6 as i32))) {
        ret = ts_test_read(ts_test, flag_addr, (((&raw mut (frame_buf))) as *mut u8), (((1700u64)) as u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32), (0 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame head checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_self_rawdata\0".as_ptr()) as *const u8), (1588 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        frame_head = (((((&raw mut (frame_buf))) as *mut u8)) as *mut frame_head);
        if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((frame_head::__fld_get_cur_frame_len(((frame_head) as *const frame_head))) as i32), (1 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame body checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_self_rawdata\0".as_ptr()) as *const u8), (1593 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        cur_ptr = (((&raw mut (frame_buf))) as *mut u8);
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_attr_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_log_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_mutual_struct_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        memcpy((((((((&raw mut ((*(ts_test)).self_rawdata).data)) as *mut i16)) as *mut u8)) as *mut core::ffi::c_void), (((cur_ptr).wrapping_offset(((10 as i32)) as isize)) as *const core::ffi::c_void), ((((((goodix_ic_info_misc::__fld_get_self_struct_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)).wrapping_sub((10 as i32)))) as u64));
    } else {
        ret = ts_test_read(ts_test, data_addr, (((((&raw mut ((*(ts_test)).self_rawdata).data)) as *mut i16)) as *mut u8), ((((((data_size) as u64)).wrapping_mul((2u64)))) as u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
    }
    ((*(ts_test)).self_rawdata).size = data_size;
    return ret;
}

// source line 1615
unsafe extern "C" fn goodix_cache_noisedata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut val: u8 = 0 as u8;
    let mut frame_buf: [u8; 1700] = core::mem::zeroed::<[u8; 1700]>();
    let mut cur_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frame_head: *mut frame_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frame_head);
    let mut temp_cmd: goodix_ts_cmd = core::mem::zeroed::<goodix_ts_cmd>();
    let mut cd: *mut goodix_ts_core = (*(ts_test)).ts;
    let mut sen_num: u32 = ((*(ts_test)).test_params).sen_num;
    let mut drv_num: u32 = ((*(ts_test)).test_params).drv_num;
    let mut data_size: u32 = ((sen_num).wrapping_mul(drv_num));
    let mut data_addr: u32 = ((*(ts_test)).test_params).noisedata_addr;
    let mut flag_addr: u32 = goodix_ic_info_misc::__fld_get_touch_data_addr((((&raw mut ((*((*(ts_test)).ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    if (((*((*(cd)).bus)).ic_type) == ((6 as i32))) {
        flag_addr = goodix_ic_info_misc::__fld_get_frame_data_addr((((&raw mut ((*((*(ts_test)).ts)).ic_info).misc)) as *const goodix_ic_info_misc));
        (temp_cmd).cmd = (((144 as i32)) as u8);
        (*((((&raw mut (temp_cmd).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((130 as i32)) as u8);
        (temp_cmd).len = (((5 as i32)) as u8);
        ret = ts_test_send_cmd(ts_test, (((&raw mut (temp_cmd))) as *mut goodix_ts_cmd));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] switch diffdata mode failed, exit!\n\0".as_ptr()) as *const u8), ((b"goodix_cache_noisedata\0".as_ptr()) as *const u8), (1640 as i32)) };
            return ret;
        }
    }
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((1 as i32)))) { break '__kf_loop_1; }
            val = (0 as u8);
            ret = ts_test_write(ts_test, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] clean touch event failed, exit\n\0".as_ptr()) as *const u8), ((b"goodix_cache_noisedata\0".as_ptr()) as *const u8), (1649 as i32)) };
                return ((11 as i32)).wrapping_neg();
            }
            retry = (20 as i32);
            '__kf_loop_2: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
                usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
                ret = ts_test_read(ts_test, flag_addr, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
                if (((!((ret) != 0))) && ((((((val) as i32)) & ((128 as i32)))) != 0)) {
                    break '__kf_loop_2;
                }
            }
            if ((retry) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] noisedata is not ready val:0x%02x i:%d, exit\n\0".as_ptr()) as *const u8), ((b"goodix_cache_noisedata\0".as_ptr()) as *const u8), (1660 as i32), ((val) as i32), cnt) };
                return ((11 as i32)).wrapping_neg();
            }
            if (((*((*(cd)).bus)).ic_type) == ((6 as i32))) {
                ret = ts_test_read(ts_test, flag_addr, (((&raw mut (frame_buf))) as *mut u8), (((1700u64)) as u32));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32), (0 as i32))) != 0 {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame head checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_noisedata\0".as_ptr()) as *const u8), (1671 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                frame_head = (((((&raw mut (frame_buf))) as *mut u8)) as *mut frame_head);
                if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((frame_head::__fld_get_cur_frame_len(((frame_head) as *const frame_head))) as i32), (1 as i32))) != 0 {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame body checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_noisedata\0".as_ptr()) as *const u8), (1678 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                cur_ptr = (((&raw mut (frame_buf))) as *mut u8);
                { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
                { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_attr_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
                { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_log_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
                memcpy((((((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16)) as *mut u8)) as *mut core::ffi::c_void), (((cur_ptr).wrapping_offset(((8 as i32)) as isize)) as *const core::ffi::c_void), ((((((goodix_ic_info_misc::__fld_get_mutual_struct_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)).wrapping_sub((8 as i32)))) as u64));
            } else {
                ret = ts_test_read(ts_test, data_addr, (((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16)) as *mut u8), ((((((data_size) as u64)).wrapping_mul((2u64)))) as u32));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
            }
            ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).size = data_size;
            goodix_rotate_abcd2cbad(((drv_num) as i32), ((sen_num) as i32), (((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16));
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (data_size))) { break '__kf_loop_3; }
                    (*((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16)).wrapping_offset((i) as isize)) = (((if (((((*((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16)).wrapping_offset((i) as isize))) as i32)) < ((0 as i32))) { ((((*((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16)).wrapping_offset((i) as isize))) as i32)).wrapping_neg() } else { (((*((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16)).wrapping_offset((i) as isize))) as i32) })) as i16);
                }
            }
        }
    }
    return ret;
}

// source line 1703
unsafe extern "C" fn goodix_cache_self_noisedata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sen_num: u32 = ((*(ts_test)).test_params).sen_num;
    let mut drv_num: u32 = ((*(ts_test)).test_params).drv_num;
    let mut data_size: u32 = ((sen_num).wrapping_add(drv_num));
    let mut data_addr: u32 = ((*(ts_test)).test_params).self_noisedata_addr;
    let mut flag_addr: u32 = goodix_ic_info_misc::__fld_get_frame_data_addr((((&raw mut ((*((*(ts_test)).ts)).ic_info).misc)) as *const goodix_ic_info_misc));
    let mut frame_head: *mut frame_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frame_head);
    let mut cd: *mut goodix_ts_core = (*(ts_test)).ts;
    let mut frame_buf: [u8; 1700] = core::mem::zeroed::<[u8; 1700]>();
    let mut cur_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((*((*(cd)).bus)).ic_type) == ((6 as i32))) {
        ret = ts_test_read(ts_test, flag_addr, (((&raw mut (frame_buf))) as *mut u8), (((1700u64)) as u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32), (0 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame head checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_self_noisedata\0".as_ptr()) as *const u8), (1723 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        frame_head = (((((&raw mut (frame_buf))) as *mut u8)) as *mut frame_head);
        if (checksum_cmp((((((&raw mut (frame_buf))) as *mut u8)) as *const u8), ((frame_head::__fld_get_cur_frame_len(((frame_head) as *const frame_head))) as i32), (1 as i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] frame body checksum error\n\0".as_ptr()) as *const u8), ((b"goodix_cache_self_noisedata\0".as_ptr()) as *const u8), (1728 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        cur_ptr = (((&raw mut (frame_buf))) as *mut u8);
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_frame_data_head_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_attr_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_fw_log_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        { let __old = cur_ptr; let __nv = __old.wrapping_offset((((goodix_ic_info_misc::__fld_get_mutual_struct_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)) as isize); cur_ptr = __nv; __nv };
        memcpy((((((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)) as *mut u8)) as *mut core::ffi::c_void), (((cur_ptr).wrapping_offset(((10 as i32)) as isize)) as *const core::ffi::c_void), ((((((goodix_ic_info_misc::__fld_get_self_struct_len((((&raw mut ((*(cd)).ic_info).misc)) as *const goodix_ic_info_misc))) as i32)).wrapping_sub((10 as i32)))) as u64));
    } else {
        ret = ts_test_read(ts_test, data_addr, (((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)) as *mut u8), ((((((data_size) as u64)).wrapping_mul((2u64)))) as u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
    }
    ((*(ts_test)).self_noisedata).size = data_size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (data_size))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)).wrapping_offset((i) as isize)) = (((if (((((*((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)).wrapping_offset((i) as isize))) as i32)) < ((0 as i32))) { ((((*((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)).wrapping_offset((i) as isize))) as i32)).wrapping_neg() } else { (((*((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)).wrapping_offset((i) as isize))) as i32) })) as i16);
        }
    }
    return ret;
}

// source line 1752
unsafe extern "C" fn goodix_analysis_rawdata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut fail_flag: bool = ((0 as i32)) != 0;
    let mut err_cnt: i32 = (0 as i32);
    let mut times: i32 = (1 as i32);
    let mut val: i16 = 0 as i16;
    let mut data_size: u32 = ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (times))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (data_size))) { break '__kf_loop_2; }
                    val = (*((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((j) as isize));
                    if ((((val) as i32)) < ((*((((&raw mut ((*(ts_test)).test_params).min_limits)) as *mut i32)).wrapping_offset((j) as isize)))) {
                        fail_flag = ((1 as i32)) != 0;
                        { let __lp = ((((((&raw mut ((*(ts_test)).open_res).beyond_min_limit_cnt)) as *mut u8)).wrapping_offset((j) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    if ((((val) as i32)) > ((*((((&raw mut ((*(ts_test)).test_params).max_limits)) as *mut i32)).wrapping_offset((j) as isize)))) {
                        fail_flag = ((1 as i32)) != 0;
                        { let __lp = ((((((&raw mut ((*(ts_test)).open_res).beyond_max_limit_cnt)) as *mut u8)).wrapping_offset((j) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
            if fail_flag {
                { let __old = err_cnt; let __nv = (__old).wrapping_add(1); err_cnt = __nv; __old };
            }
            fail_flag = ((0 as i32)) != 0;
        }
    }
    if ((err_cnt) > ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] rawdata have %d frames out of range\n\0".as_ptr()) as *const u8), ((b"goodix_analysis_rawdata\0".as_ptr()) as *const u8), (1780 as i32), err_cnt) };
    }
    { let __old = err_cnt; let __nv = __old.wrapping_mul((100 as i32)); err_cnt = __nv; __nv };
    if ((err_cnt) > ({ let __a: i32 = ((((times).wrapping_mul((100 as i32)))).wrapping_mul((9 as i32))); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1789
unsafe extern "C" fn goodix_analysis_deltadata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut val: i16 = 0 as i16;
    let mut data_size: u32 = ((*((((&raw mut (*(ts_test)).accord_arr)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (data_size))) { break '__kf_loop_2; }
                    val = (*((((&raw mut ((*((((&raw mut (*(ts_test)).accord_arr)) as *mut ts_test_rawdata)).wrapping_offset((i) as isize))).data)) as *mut i16)).wrapping_offset((j) as isize));
                    if ((((val) as i32)) > ((*((((&raw mut ((*(ts_test)).test_params).deviation_limits)) as *mut i32)).wrapping_offset((j) as isize)))) {
                        { let __lp = ((((((&raw mut ((*(ts_test)).open_res).beyond_accord_limit_cnt)) as *mut u8)).wrapping_offset((j) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        ret = ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    return ret;
}

// source line 1810
unsafe extern "C" fn goodix_analysis_self_rawdata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut val: i16 = 0 as i16;
    let mut data_size: u32 = ((*(ts_test)).self_rawdata).size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (data_size))) { break '__kf_loop_1; }
            val = (*((((&raw mut ((*(ts_test)).self_rawdata).data)) as *mut i16)).wrapping_offset((i) as isize));
            if ((((((val) as i32)) < ((*((((&raw mut ((*(ts_test)).test_params).self_min_limits)) as *mut i32)).wrapping_offset((i) as isize))))) || (((((val) as i32)) > ((*((((&raw mut ((*(ts_test)).test_params).self_max_limits)) as *mut i32)).wrapping_offset((i) as isize)))))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] self_rawdata isn't in range, val:%d threshold:[%d,%d]\n\0".as_ptr()) as *const u8), ((b"goodix_analysis_self_rawdata\0".as_ptr()) as *const u8), (1822 as i32), ((val) as i32), (*((((&raw mut ((*(ts_test)).test_params).self_min_limits)) as *mut i32)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(ts_test)).test_params).self_max_limits)) as *mut i32)).wrapping_offset((i) as isize))) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1830
unsafe extern "C" fn goodix_analysis_noisedata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut cnt: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fail_flag: bool = ((0 as i32)) != 0;
    let mut err_cnt: i32 = (0 as i32);
    let mut times: i32 = (1 as i32);
    let mut val: i16 = 0 as i16;
    let mut data_size: u32 = ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size;
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < (times))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (data_size))) { break '__kf_loop_2; }
                    val = (*((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset((cnt) as isize))).data)) as *mut i16)).wrapping_offset((i) as isize));
                    if ((((val) as i32)) > (((*(ts_test)).test_params).noise_threshold)) {
                        fail_flag = ((1 as i32)) != 0;
                    }
                }
            }
            if fail_flag {
                { let __old = err_cnt; let __nv = (__old).wrapping_add(1); err_cnt = __nv; __old };
            }
            fail_flag = ((0 as i32)) != 0;
        }
    }
    if ((err_cnt) > ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] noisedata have %d frames out of range\n\0".as_ptr()) as *const u8), ((b"goodix_analysis_noisedata\0".as_ptr()) as *const u8), (1852 as i32), err_cnt) };
    }
    { let __old = err_cnt; let __nv = __old.wrapping_mul((100 as i32)); err_cnt = __nv; __nv };
    if ((err_cnt) > ({ let __a: i32 = ((((times).wrapping_mul((100 as i32)))).wrapping_mul((2 as i32))); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1861
unsafe extern "C" fn goodix_analysis_self_noisedata(mut ts_test: *mut goodix_ts_test) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut val: i16 = 0 as i16;
    let mut data_size: u32 = ((*(ts_test)).self_noisedata).size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (data_size))) { break '__kf_loop_1; }
            val = (*((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)).wrapping_offset((i) as isize));
            if ((((val) as i32)) > (((*(ts_test)).test_params).self_noise_threshold)) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] self noisedata isn't in range, val:%d threshold:[0,%d]\n\0".as_ptr()) as *const u8), ((b"goodix_analysis_self_noisedata\0".as_ptr()) as *const u8), (1871 as i32), ((val) as i32), ((*(ts_test)).test_params).self_noise_threshold) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1879
unsafe extern "C" fn goodix_capacitance_test(mut ts_test: *mut goodix_ts_test) {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ---------------------- cap_test begin ----------------------\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1883 as i32)) };
        ret = goodix_cap_test_prepare(ts_test);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cap_test prepare failed, exit\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1886 as i32)) };
            break '__lbl_exit;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] cap rawdata prepare OK\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1889 as i32)) };
        ret = goodix_cache_rawdata(ts_test);
        if ((ret) < ((0 as i32))) {
            if ((ret) == (((11 as i32)).wrapping_neg())) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Capacitance exit\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1895 as i32)) };
                break '__lbl_exit;
            } else {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to read capdata\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1898 as i32)) };
            }
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get rawdata finish, start analysis\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1901 as i32)) };
            ret = goodix_analysis_rawdata(ts_test);
            if ((ret) < ((0 as i32))) {
                (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u8);
            } else {
                (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
            }
        }
        goodix_cache_deltadata(ts_test);
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get deltadata finish, start analysis\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1911 as i32)) };
        ret = goodix_analysis_deltadata(ts_test);
        if ((ret) < ((0 as i32))) {
            (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((2 as i32)) as u8);
        } else {
            (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((1 as i32)) as u8);
        }
        if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((6 as i32)) as isize)) {
            ret = goodix_cache_self_rawdata(ts_test);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to read self_capdata\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1922 as i32)) };
            } else {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get self_rawdata finish, start analysis\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1924 as i32)) };
                ret = goodix_analysis_self_rawdata(ts_test);
                if ((ret) < ((0 as i32))) {
                    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (((2 as i32)) as u8);
                } else {
                    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (((1 as i32)) as u8);
                }
            }
        }
        if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)) {
            ret = goodix_cache_noisedata(ts_test);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to read noisedata\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1937 as i32)) };
            } else {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get noisedata finish, start analysis\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1939 as i32)) };
                ret = goodix_analysis_noisedata(ts_test);
                if ((ret) < ((0 as i32))) {
                    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((2 as i32)) as u8);
                } else {
                    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((1 as i32)) as u8);
                }
            }
        }
        if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((7 as i32)) as isize)) {
            ret = goodix_cache_self_noisedata(ts_test);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to read self_noisedata\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1952 as i32)) };
            } else {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get self_noisedata finish, start analysis\n\0".as_ptr()) as *const u8), ((b"goodix_capacitance_test\0".as_ptr()) as *const u8), (1954 as i32)) };
                ret = goodix_analysis_self_noisedata(ts_test);
                if ((ret) < ((0 as i32))) {
                    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = (((2 as i32)) as u8);
                } else {
                    (*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = (((1 as i32)) as u8);
                }
            }
        }
    } // label: exit
    goodix_cap_test_finish(ts_test);
}

// source line 1967
unsafe extern "C" fn goodix_strncat(mut dest: *mut u8, mut src: *mut u8, mut dest_size: u64) -> *mut u8 {
    let mut dest_len: u64 = (0 as u64);
    dest_len = strnlen(((dest) as *const u8), dest_size);
    strlcat(((((dest).wrapping_offset((dest_len) as isize))) as *mut u8), ((src) as *const u8), ((((dest_size).wrapping_sub(dest_len))).wrapping_sub((((1 as i32)) as u64))));
    return dest;
}

// source line 1976
unsafe extern "C" fn goodix_strncatint(mut dest: *mut u8, mut src: i32, mut format: *mut u8, mut dest_size: u64) -> *mut u8 {
    let mut src_str: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    snprintf((((&raw mut (src_str))) as *mut u8), (((32 as i32)) as u64), ((format) as *const u8), src);
    return goodix_strncat(dest, (((&raw mut (src_str))) as *mut u8), dest_size);
}

// source line 1984
unsafe extern "C" fn goodix_data_cal(mut data: *mut i16, mut data_size: u64, mut stat_result: *mut i16) {
    let mut i: i32 = (0 as i32);
    let mut avg: i16 = (0 as i16);
    let mut min: i16 = (0 as i16);
    let mut max: i16 = (0 as i16);
    let mut sum: i64 = (0 as i64);
    min = (*(data).wrapping_offset(((0 as i32)) as isize));
    max = (*(data).wrapping_offset(((0 as i32)) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (data_size))) { break '__kf_loop_1; }
            { let __old = sum; let __nv = __old.wrapping_add((((*(data).wrapping_offset((i) as isize))) as i64)); sum = __nv; __nv };
            if ((((max) as i32)) < ((((*(data).wrapping_offset((i) as isize))) as i32))) {
                max = (*(data).wrapping_offset((i) as isize));
            }
            if ((((min) as i32)) > ((((*(data).wrapping_offset((i) as isize))) as i32))) {
                min = (*(data).wrapping_offset((i) as isize));
            }
        }
    }
    avg = ((div_s64(sum, ((data_size) as i32))) as i16);
    (*(stat_result).wrapping_offset(((0 as i32)) as isize)) = avg;
    (*(stat_result).wrapping_offset(((1 as i32)) as isize)) = max;
    (*(stat_result).wrapping_offset(((2 as i32)) as isize)) = min;
}

// source line 2007
unsafe extern "C" fn goodix_data_statistics(mut data: *mut i16, mut data_size: u64, mut result: *mut u8, mut res_size: u64) {
    let mut stat_value: [i16; 3] = core::mem::zeroed::<[i16; 3]>();
    if (((!(!(data).is_null()))) || ((!(!(result).is_null())))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] parameters error please check *data and *result value\n\0".as_ptr()) as *const u8), ((b"goodix_data_statistics\0".as_ptr()) as *const u8), (2013 as i32)) };
        return;
    }
    if ((((data_size) <= ((0 as u64)))) || (((res_size) <= ((0 as u64))))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] input parameter is illegva:data_size=%ld, res_size=%ld\n\0".as_ptr()) as *const u8), ((b"goodix_data_statistics\0".as_ptr()) as *const u8), (2019 as i32), data_size, res_size) };
        return;
    }
    goodix_data_cal(data, data_size, (((&raw mut (stat_value))) as *mut i16));
    memset(((result) as *mut core::ffi::c_void), (0 as i32), res_size);
    snprintf(result, res_size, ((b"[%d,%d,%d]\0".as_ptr()) as *const u8), (((*((((&raw mut (stat_value))) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (stat_value))) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (stat_value))) as *mut i16)).wrapping_offset(((2 as i32)) as isize))) as i32));
    return;
}

// source line 2738
unsafe extern "C" fn goodix_put_test_result(mut ts_test: *mut goodix_ts_test, mut info: *mut ts_rawdata_info) {
    let mut i: i32 = 0 as i32;
    let mut have_bus_error: bool = ((0 as i32)) != 0;
    let mut have_panel_error: bool = ((0 as i32)) != 0;
    let mut statistics_data: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ts: *mut goodix_ts_core = (*(ts_test)).ts;
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] put test result IN\n\0".as_ptr()) as *const u8), ((b"goodix_put_test_result\0".as_ptr()) as *const u8), (2747 as i32)) };
    (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((0 as i32)) as isize)) = ((((*(ts_test)).test_params).sen_num) as i16);
    (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((1 as i32)) as isize)) = ((((*(ts_test)).test_params).drv_num) as i16);
    (*(info)).used_size = (2 as i32);
    if (((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size))) { break '__kf_loop_1; }
                (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((((*(info)).used_size).wrapping_add(i))) as isize)) = (*((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).data)) as *mut i16)).wrapping_offset((i) as isize));
            }
        }
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) as i32)); *__lp = __nv; __nv };
    }
    if (((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size))) { break '__kf_loop_2; }
                (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((((*(info)).used_size).wrapping_add(i))) as isize)) = (*((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).data)) as *mut i16)).wrapping_offset((i) as isize));
            }
        }
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) as i32)); *__lp = __nv; __nv };
    }
    if (((*(ts_test)).self_noisedata).size) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(ts_test)).self_noisedata).size))) { break '__kf_loop_3; }
                (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((((*(info)).used_size).wrapping_add(i))) as isize)) = (*((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16)).wrapping_offset((i) as isize));
            }
        }
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(ts_test)).self_noisedata).size) as i32)); *__lp = __nv; __nv };
    }
    if (((*(ts_test)).self_rawdata).size) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(ts_test)).self_rawdata).size))) { break '__kf_loop_4; }
                (*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((((*(info)).used_size).wrapping_add(i))) as isize)) = (*((((&raw mut ((*(ts_test)).self_rawdata).data)) as *mut i16)).wrapping_offset((i) as isize));
            }
        }
        { let __lp = ((&raw mut (*(info)).used_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(ts_test)).self_rawdata).size) as i32)); *__lp = __nv; __nv };
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_5; }
            if (((((*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((3 as i32))) {
                have_bus_error = ((1 as i32)) != 0;
            } else {
                if (((((*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((2 as i32))) {
                    have_panel_error = ((1 as i32)) != 0;
                }
            }
        }
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Have bus error:%d\n\0".as_ptr()) as *const u8), ((b"goodix_put_test_result\0".as_ptr()) as *const u8), (2787 as i32), ((have_bus_error) as i32)) };
    if (((((have_bus_error) as i32)) != 0) || ((((have_panel_error) as i32)) != 0)) {
        goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"[FAIL]-\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
    } else {
        goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"[PASS]-\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
    }
    if have_bus_error {
        goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"0F-\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
    } else {
        goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"0P-\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_6; }
            if ((*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset((i) as isize))) != 0 {
                if (((((*((((&raw mut (*(ts_test)).test_result)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((1 as i32))) {
                    goodix_strncatint((((&raw mut (*(ts_test)).test_info)) as *mut u8), i, ((b"%dP-\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
                } else {
                    goodix_strncatint((((&raw mut (*(ts_test)).test_info)) as *mut u8), i, ((b"%dF-\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
                }
            }
        }
    }
    if (((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) != 0 {
        goodix_data_statistics((((&raw mut ((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).data)) as *mut i16), ((((*((((&raw mut (*(ts_test)).rawdata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) as u64), (((&raw mut (statistics_data))) as *mut u8), (((32 as i32)) as u64));
        goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), (((&raw mut (statistics_data))) as *mut u8), (((100 as i32)) as u64));
    } else {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] NO valiable rawdata\n\0".as_ptr()) as *const u8), ((b"goodix_put_test_result\0".as_ptr()) as *const u8), (2824 as i32)) };
        goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"[0,0,0]\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
    }
    if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)) {
        if (((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) != 0 {
            goodix_data_statistics((((&raw mut ((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).data)) as *mut i16), ((((*((((&raw mut (*(ts_test)).noisedata)) as *mut ts_test_rawdata)).wrapping_offset(((0 as i32)) as isize))).size) as u64), (((&raw mut (statistics_data))) as *mut u8), (((32 as i32)) as u64));
            goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), (((&raw mut (statistics_data))) as *mut u8), (((100 as i32)) as u64));
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] NO valiable noisedata\n\0".as_ptr()) as *const u8), ((b"goodix_put_test_result\0".as_ptr()) as *const u8), (2840 as i32)) };
            goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"[0,0,0]\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
        }
    }
    if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((6 as i32)) as isize)) {
        if ((((((*(ts_test)).self_rawdata).size) as u64)) <= ((127 as u64))) {
            goodix_data_statistics((((&raw mut ((*(ts_test)).self_rawdata).data)) as *mut i16), ((((*(ts_test)).self_rawdata).size) as u64), (((&raw mut (statistics_data))) as *mut u8), (((32 as i32)) as u64));
            goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), (((&raw mut (statistics_data))) as *mut u8), (((100 as i32)) as u64));
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] NO valiable self_rawdata\n\0".as_ptr()) as *const u8), ((b"goodix_put_test_result\0".as_ptr()) as *const u8), (2858 as i32)) };
            goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"[0,0,0]\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
        }
    }
    if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((7 as i32)) as isize)) {
        if ((((((*(ts_test)).self_noisedata).size) as u64)) <= ((127 as u64))) {
            goodix_data_statistics((((&raw mut ((*(ts_test)).self_noisedata).data)) as *mut i16), ((((*(ts_test)).self_noisedata).size) as u64), (((&raw mut (statistics_data))) as *mut u8), (((32 as i32)) as u64));
            goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), (((&raw mut (statistics_data))) as *mut u8), (((100 as i32)) as u64));
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] NO valiable self_noisedata\n\0".as_ptr()) as *const u8), ((b"goodix_put_test_result\0".as_ptr()) as *const u8), (2876 as i32)) };
            goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"[0,0,0]\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
        }
    }
    goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"-GT\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
    goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), (((&raw mut ((*(ts)).fw_version).patch_pid)) as *mut u8), (((100 as i32)) as u64));
    goodix_strncat((((&raw mut (*(ts_test)).test_info)) as *mut u8), ((b"\n\0".as_ptr()) as *mut u8), (((100 as i32)) as u64));
    sized_strscpy((((&raw mut (*(info)).result)) as *mut u8), (((((&raw mut (*(ts_test)).test_info)) as *mut u8)) as *const u8), (((99 as i32)) as u64));
}

// source line 2896
unsafe extern "C" fn goodix_do_inspect(mut cd: *mut goodix_ts_core, mut info: *mut ts_rawdata_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ts_test: *mut goodix_ts_test = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_test);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_finish: {
        ts_test = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_test);
        if (((!(!(cd).is_null()))) || ((!(!(info).is_null())))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] core_data or info is NULL\n\0".as_ptr()) as *const u8), ((b"goodix_do_inspect\0".as_ptr()) as *const u8), (2902 as i32)) };
            return ((19 as i32)).wrapping_neg();
        }
        ts_test = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut goodix_ts_test);
        if (!(!(ts_test).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(ts_test)).ts = cd;
        ret = goodix_tptest_prepare(ts_test);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to prepare TP test, exit\n\0".as_ptr()) as *const u8), ((b"goodix_do_inspect\0".as_ptr()) as *const u8), (2913 as i32)) };
            sized_strscpy((((&raw mut (*(info)).result)) as *mut u8), ((b"[FAIL]-0F-software reason\n\0".as_ptr()) as *const u8), (((99 as i32)) as u64));
            break '__lbl_exit_finish;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] TP test prepare OK\n\0".as_ptr()) as *const u8), ((b"goodix_do_inspect\0".as_ptr()) as *const u8), (2918 as i32)) };
        goodix_capacitance_test(ts_test);
        if (*((((&raw mut ((*(ts_test)).test_params).test_items)) as *mut bool)).wrapping_offset(((5 as i32)) as isize)) {
            goodix_shortcircut_test(ts_test);
        }
        goodix_put_test_result(ts_test, info);
        goodix_tptest_finish(ts_test);
    } // label: exit_finish
    kfree(((ts_test) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2932
unsafe extern "C" fn get_rawdata_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut info: *mut ts_rawdata_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ts_rawdata_info);
    let mut cd: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((14104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((14104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ts_rawdata_info);
    if (!(!(info).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    goodix_do_inspect(cd, info);
    ret = snprintf(buf, (4096 as u64), ((b"resultInfo: %s\0".as_ptr()) as *const u8), (((&raw mut (*(info)).result)) as *mut u8));
    kfree(((info) as *const core::ffi::c_void));
    return ((ret) as i64);
}

// source line 2953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn inspect_module_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut def_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    '__lbl_err_out: {
        def_kobj = goodix_get_default_kobj();
        ret = sysfs_create_file(def_kobj, (((((&raw mut (dev_attr_get_rawdata).attr)) as *mut attribute)) as *const attribute));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] create sysfs of get_rawdata failed\n\0".as_ptr()) as *const u8), ((b"inspect_module_init\0".as_ptr()) as *const u8), (2961 as i32)) };
            break '__lbl_err_out;
        }
        module_initialized = ((1 as i32)) != 0;
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] inspect module init success\n\0".as_ptr()) as *const u8), ((b"inspect_module_init\0".as_ptr()) as *const u8), (2966 as i32)) };
        return (0 as i32);
    } // label: err_out
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] inspect module init failed!\n\0".as_ptr()) as *const u8), ((b"inspect_module_init\0".as_ptr()) as *const u8), (2970 as i32)) };
    return ret;
    0 as i32
}

// source line 2974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn inspect_module_exit() {
    let mut def_kobj: *mut kobject = goodix_get_default_kobj();
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] inspect module exit\n\0".as_ptr()) as *const u8), ((b"inspect_module_exit\0".as_ptr()) as *const u8), (2978 as i32)) };
    if (!(module_initialized)) {
        return;
    }
    sysfs_remove_file(def_kobj, (((((&raw mut (dev_attr_get_rawdata).attr)) as *mut attribute)) as *const attribute));
    module_initialized = ((0 as i32)) != 0;
}

