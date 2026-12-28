// ===========================================================================
// LAYER 1: Module Core Logic — reg_opclass
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_opclass.c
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
    pub static mut reg_dmn_curr_supp_opp_classes: reg_dmn_supp_op_classes = unsafe { { let mut __init: reg_dmn_supp_op_classes = core::mem::zeroed();
__init.num_classes = (0 as u8);
__init } };
    pub static opcls_131_cfis_arr: [u8; 0] = unsafe { [0 as u8; 0] };
    pub static opcls_132_cfis_arr: [u8; 0] = unsafe { [0 as u8; 0] };
    pub static opcls_133_cfis_arr: [u8; 0] = unsafe { [0 as u8; 0] };
    pub static opcls_134_cfis_arr: [u8; 0] = unsafe { [0 as u8; 0] };
    pub static opcls_135_cfis_arr: [u8; 0] = unsafe { [0 as u8; 0] };
    pub static opcls_136_cfis_arr: [u8; 0] = unsafe { [0 as u8; 0] };
    pub static opcls_137_cfis_arr: [u8; 0] = unsafe { [0 as u8; 0] };
    pub static opcls_131_cfis_lst: c_freq_lst = unsafe { { let mut __init: c_freq_lst = core::mem::zeroed();
__init.num_cfis = (0 as u8);
__init.p_cfis_arr = (((&raw const (opcls_131_cfis_arr))) as *const u8);
__init } };
    pub static opcls_132_cfis_lst: c_freq_lst = unsafe { { let mut __init: c_freq_lst = core::mem::zeroed();
__init.num_cfis = (0 as u8);
__init.p_cfis_arr = (((&raw const (opcls_132_cfis_arr))) as *const u8);
__init } };
    pub static opcls_133_cfis_lst: c_freq_lst = unsafe { { let mut __init: c_freq_lst = core::mem::zeroed();
__init.num_cfis = (0 as u8);
__init.p_cfis_arr = (((&raw const (opcls_133_cfis_arr))) as *const u8);
__init } };
    pub static opcls_134_cfis_lst: c_freq_lst = unsafe { { let mut __init: c_freq_lst = core::mem::zeroed();
__init.num_cfis = (0 as u8);
__init.p_cfis_arr = (((&raw const (opcls_134_cfis_arr))) as *const u8);
__init } };
    pub static opcls_135_cfis_lst: c_freq_lst = unsafe { { let mut __init: c_freq_lst = core::mem::zeroed();
__init.num_cfis = (0 as u8);
__init.p_cfis_arr = (((&raw const (opcls_135_cfis_arr))) as *const u8);
__init } };
    pub static opcls_136_cfis_lst: c_freq_lst = unsafe { { let mut __init: c_freq_lst = core::mem::zeroed();
__init.num_cfis = (0 as u8);
__init.p_cfis_arr = (((&raw const (opcls_136_cfis_arr))) as *const u8);
__init } };
    pub static opcls_137_cfis_lst: c_freq_lst = unsafe { { let mut __init: c_freq_lst = core::mem::zeroed();
__init.num_cfis = (0 as u8);
__init.p_cfis_arr = (((&raw const (opcls_137_cfis_arr))) as *const u8);
__init } };
    pub static global_op_class: [reg_dmn_op_class_map_t; 27] = unsafe { { let mut __init: [reg_dmn_op_class_map_t; 27] = core::mem::zeroed();
__init[0].op_class = (((81 as i32)) as u8);
__init[0].chan_spacing = (((25 as i32)) as u16);
__init[0].offset = (0 as u32);
__init[0].behav_limit = (((1 as u64)) as u16);
__init[0].start_freq = (((2407 as i32)) as u32);
__init[0].channels[0] = (((1 as i32)) as u8);
__init[0].channels[1] = (((2 as i32)) as u8);
__init[0].channels[2] = (((3 as i32)) as u8);
__init[0].channels[3] = (((4 as i32)) as u8);
__init[0].channels[4] = (((5 as i32)) as u8);
__init[0].channels[5] = (((6 as i32)) as u8);
__init[0].channels[6] = (((7 as i32)) as u8);
__init[0].channels[7] = (((8 as i32)) as u8);
__init[0].channels[8] = (((9 as i32)) as u8);
__init[0].channels[9] = (((10 as i32)) as u8);
__init[0].channels[10] = (((11 as i32)) as u8);
__init[0].channels[11] = (((12 as i32)) as u8);
__init[0].channels[12] = (((13 as i32)) as u8);
__init[0].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[1].op_class = (((82 as i32)) as u8);
__init[1].chan_spacing = (((25 as i32)) as u16);
__init[1].offset = (0 as u32);
__init[1].behav_limit = (((1 as u64)) as u16);
__init[1].start_freq = (((2414 as i32)) as u32);
__init[1].channels[0] = (((14 as i32)) as u8);
__init[1].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[2].op_class = (((83 as i32)) as u8);
__init[2].chan_spacing = (((40 as i32)) as u16);
__init[2].offset = (((1 as i32)) as u32);
__init[2].behav_limit = (((2 as u64)) as u16);
__init[2].start_freq = (((2407 as i32)) as u32);
__init[2].channels[0] = (((1 as i32)) as u8);
__init[2].channels[1] = (((2 as i32)) as u8);
__init[2].channels[2] = (((3 as i32)) as u8);
__init[2].channels[3] = (((4 as i32)) as u8);
__init[2].channels[4] = (((5 as i32)) as u8);
__init[2].channels[5] = (((6 as i32)) as u8);
__init[2].channels[6] = (((7 as i32)) as u8);
__init[2].channels[7] = (((8 as i32)) as u8);
__init[2].channels[8] = (((9 as i32)) as u8);
__init[2].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[3].op_class = (((84 as i32)) as u8);
__init[3].chan_spacing = (((40 as i32)) as u16);
__init[3].offset = (((3 as i32)) as u32);
__init[3].behav_limit = (((4 as u64)) as u16);
__init[3].start_freq = (((2407 as i32)) as u32);
__init[3].channels[0] = (((5 as i32)) as u8);
__init[3].channels[1] = (((6 as i32)) as u8);
__init[3].channels[2] = (((7 as i32)) as u8);
__init[3].channels[3] = (((8 as i32)) as u8);
__init[3].channels[4] = (((9 as i32)) as u8);
__init[3].channels[5] = (((10 as i32)) as u8);
__init[3].channels[6] = (((11 as i32)) as u8);
__init[3].channels[7] = (((12 as i32)) as u8);
__init[3].channels[8] = (((13 as i32)) as u8);
__init[3].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[4].op_class = (((115 as i32)) as u8);
__init[4].chan_spacing = (((20 as i32)) as u16);
__init[4].offset = (0 as u32);
__init[4].behav_limit = (((1 as u64)) as u16);
__init[4].start_freq = (((5000 as i32)) as u32);
__init[4].channels[0] = (((36 as i32)) as u8);
__init[4].channels[1] = (((40 as i32)) as u8);
__init[4].channels[2] = (((44 as i32)) as u8);
__init[4].channels[3] = (((48 as i32)) as u8);
__init[4].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[5].op_class = (((116 as i32)) as u8);
__init[5].chan_spacing = (((40 as i32)) as u16);
__init[5].offset = (((1 as i32)) as u32);
__init[5].behav_limit = (((2 as u64)) as u16);
__init[5].start_freq = (((5000 as i32)) as u32);
__init[5].channels[0] = (((36 as i32)) as u8);
__init[5].channels[1] = (((44 as i32)) as u8);
__init[5].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[6].op_class = (((117 as i32)) as u8);
__init[6].chan_spacing = (((40 as i32)) as u16);
__init[6].offset = (((3 as i32)) as u32);
__init[6].behav_limit = (((4 as u64)) as u16);
__init[6].start_freq = (((5000 as i32)) as u32);
__init[6].channels[0] = (((40 as i32)) as u8);
__init[6].channels[1] = (((48 as i32)) as u8);
__init[6].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[7].op_class = (((118 as i32)) as u8);
__init[7].chan_spacing = (((20 as i32)) as u16);
__init[7].offset = (0 as u32);
__init[7].behav_limit = (((1 as u64)) as u16);
__init[7].start_freq = (((5000 as i32)) as u32);
__init[7].channels[0] = (((52 as i32)) as u8);
__init[7].channels[1] = (((56 as i32)) as u8);
__init[7].channels[2] = (((60 as i32)) as u8);
__init[7].channels[3] = (((64 as i32)) as u8);
__init[7].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[8].op_class = (((119 as i32)) as u8);
__init[8].chan_spacing = (((40 as i32)) as u16);
__init[8].offset = (((1 as i32)) as u32);
__init[8].behav_limit = (((2 as u64)) as u16);
__init[8].start_freq = (((5000 as i32)) as u32);
__init[8].channels[0] = (((52 as i32)) as u8);
__init[8].channels[1] = (((60 as i32)) as u8);
__init[8].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[9].op_class = (((120 as i32)) as u8);
__init[9].chan_spacing = (((40 as i32)) as u16);
__init[9].offset = (((3 as i32)) as u32);
__init[9].behav_limit = (((4 as u64)) as u16);
__init[9].start_freq = (((5000 as i32)) as u32);
__init[9].channels[0] = (((56 as i32)) as u8);
__init[9].channels[1] = (((64 as i32)) as u8);
__init[9].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[10].op_class = (((121 as i32)) as u8);
__init[10].chan_spacing = (((20 as i32)) as u16);
__init[10].offset = (0 as u32);
__init[10].behav_limit = (((1 as u64)) as u16);
__init[10].start_freq = (((5000 as i32)) as u32);
__init[10].channels[0] = (((100 as i32)) as u8);
__init[10].channels[1] = (((104 as i32)) as u8);
__init[10].channels[2] = (((108 as i32)) as u8);
__init[10].channels[3] = (((112 as i32)) as u8);
__init[10].channels[4] = (((116 as i32)) as u8);
__init[10].channels[5] = (((120 as i32)) as u8);
__init[10].channels[6] = (((124 as i32)) as u8);
__init[10].channels[7] = (((128 as i32)) as u8);
__init[10].channels[8] = (((132 as i32)) as u8);
__init[10].channels[9] = (((136 as i32)) as u8);
__init[10].channels[10] = (((140 as i32)) as u8);
__init[10].channels[11] = (((144 as i32)) as u8);
__init[10].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[11].op_class = (((122 as i32)) as u8);
__init[11].chan_spacing = (((40 as i32)) as u16);
__init[11].offset = (((1 as i32)) as u32);
__init[11].behav_limit = (((2 as u64)) as u16);
__init[11].start_freq = (((5000 as i32)) as u32);
__init[11].channels[0] = (((100 as i32)) as u8);
__init[11].channels[1] = (((108 as i32)) as u8);
__init[11].channels[2] = (((116 as i32)) as u8);
__init[11].channels[3] = (((124 as i32)) as u8);
__init[11].channels[4] = (((132 as i32)) as u8);
__init[11].channels[5] = (((140 as i32)) as u8);
__init[11].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[12].op_class = (((123 as i32)) as u8);
__init[12].chan_spacing = (((40 as i32)) as u16);
__init[12].offset = (((3 as i32)) as u32);
__init[12].behav_limit = (((4 as u64)) as u16);
__init[12].start_freq = (((5000 as i32)) as u32);
__init[12].channels[0] = (((104 as i32)) as u8);
__init[12].channels[1] = (((112 as i32)) as u8);
__init[12].channels[2] = (((120 as i32)) as u8);
__init[12].channels[3] = (((128 as i32)) as u8);
__init[12].channels[4] = (((136 as i32)) as u8);
__init[12].channels[5] = (((144 as i32)) as u8);
__init[12].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[13].op_class = (((125 as i32)) as u8);
__init[13].chan_spacing = (((20 as i32)) as u16);
__init[13].offset = (0 as u32);
__init[13].behav_limit = (((1 as u64)) as u16);
__init[13].start_freq = (((5000 as i32)) as u32);
__init[13].channels[0] = (((149 as i32)) as u8);
__init[13].channels[1] = (((153 as i32)) as u8);
__init[13].channels[2] = (((157 as i32)) as u8);
__init[13].channels[3] = (((161 as i32)) as u8);
__init[13].channels[4] = (((165 as i32)) as u8);
__init[13].channels[5] = (((169 as i32)) as u8);
__init[13].channels[6] = (((173 as i32)) as u8);
__init[13].channels[7] = (((177 as i32)) as u8);
__init[13].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[14].op_class = (((126 as i32)) as u8);
__init[14].chan_spacing = (((40 as i32)) as u16);
__init[14].offset = (((1 as i32)) as u32);
__init[14].behav_limit = (((2 as u64)) as u16);
__init[14].start_freq = (((5000 as i32)) as u32);
__init[14].channels[0] = (((149 as i32)) as u8);
__init[14].channels[1] = (((157 as i32)) as u8);
__init[14].channels[2] = (((165 as i32)) as u8);
__init[14].channels[3] = (((173 as i32)) as u8);
__init[14].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[15].op_class = (((127 as i32)) as u8);
__init[15].chan_spacing = (((40 as i32)) as u16);
__init[15].offset = (((3 as i32)) as u32);
__init[15].behav_limit = (((4 as u64)) as u16);
__init[15].start_freq = (((5000 as i32)) as u32);
__init[15].channels[0] = (((153 as i32)) as u8);
__init[15].channels[1] = (((161 as i32)) as u8);
__init[15].channels[2] = (((169 as i32)) as u8);
__init[15].channels[3] = (((177 as i32)) as u8);
__init[15].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[16].op_class = (((128 as i32)) as u8);
__init[16].chan_spacing = (((80 as i32)) as u16);
__init[16].offset = (((4 as i32)) as u32);
__init[16].behav_limit = (((1 as u64)) as u16);
__init[16].start_freq = (((5000 as i32)) as u32);
__init[16].channels[0] = (((36 as i32)) as u8);
__init[16].channels[1] = (((40 as i32)) as u8);
__init[16].channels[2] = (((44 as i32)) as u8);
__init[16].channels[3] = (((48 as i32)) as u8);
__init[16].channels[4] = (((52 as i32)) as u8);
__init[16].channels[5] = (((56 as i32)) as u8);
__init[16].channels[6] = (((60 as i32)) as u8);
__init[16].channels[7] = (((64 as i32)) as u8);
__init[16].channels[8] = (((100 as i32)) as u8);
__init[16].channels[9] = (((104 as i32)) as u8);
__init[16].channels[10] = (((108 as i32)) as u8);
__init[16].channels[11] = (((112 as i32)) as u8);
__init[16].channels[12] = (((116 as i32)) as u8);
__init[16].channels[13] = (((120 as i32)) as u8);
__init[16].channels[14] = (((124 as i32)) as u8);
__init[16].channels[15] = (((128 as i32)) as u8);
__init[16].channels[16] = (((132 as i32)) as u8);
__init[16].channels[17] = (((136 as i32)) as u8);
__init[16].channels[18] = (((140 as i32)) as u8);
__init[16].channels[19] = (((144 as i32)) as u8);
__init[16].channels[20] = (((149 as i32)) as u8);
__init[16].channels[21] = (((153 as i32)) as u8);
__init[16].channels[22] = (((157 as i32)) as u8);
__init[16].channels[23] = (((161 as i32)) as u8);
__init[16].channels[24] = (((165 as i32)) as u8);
__init[16].channels[25] = (((169 as i32)) as u8);
__init[16].channels[26] = (((173 as i32)) as u8);
__init[16].channels[27] = (((177 as i32)) as u8);
__init[16].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[17].op_class = (((129 as i32)) as u8);
__init[17].chan_spacing = (((160 as i32)) as u16);
__init[17].offset = (((4 as i32)) as u32);
__init[17].behav_limit = (((1 as u64)) as u16);
__init[17].start_freq = (((5000 as i32)) as u32);
__init[17].channels[0] = (((36 as i32)) as u8);
__init[17].channels[1] = (((40 as i32)) as u8);
__init[17].channels[2] = (((44 as i32)) as u8);
__init[17].channels[3] = (((48 as i32)) as u8);
__init[17].channels[4] = (((52 as i32)) as u8);
__init[17].channels[5] = (((56 as i32)) as u8);
__init[17].channels[6] = (((60 as i32)) as u8);
__init[17].channels[7] = (((64 as i32)) as u8);
__init[17].channels[8] = (((100 as i32)) as u8);
__init[17].channels[9] = (((104 as i32)) as u8);
__init[17].channels[10] = (((108 as i32)) as u8);
__init[17].channels[11] = (((112 as i32)) as u8);
__init[17].channels[12] = (((116 as i32)) as u8);
__init[17].channels[13] = (((120 as i32)) as u8);
__init[17].channels[14] = (((124 as i32)) as u8);
__init[17].channels[15] = (((128 as i32)) as u8);
__init[17].channels[16] = (((149 as i32)) as u8);
__init[17].channels[17] = (((153 as i32)) as u8);
__init[17].channels[18] = (((157 as i32)) as u8);
__init[17].channels[19] = (((161 as i32)) as u8);
__init[17].channels[20] = (((165 as i32)) as u8);
__init[17].channels[21] = (((169 as i32)) as u8);
__init[17].channels[22] = (((173 as i32)) as u8);
__init[17].channels[23] = (((177 as i32)) as u8);
__init[17].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[18].op_class = (((130 as i32)) as u8);
__init[18].chan_spacing = (((80 as i32)) as u16);
__init[18].offset = (((4 as i32)) as u32);
__init[18].behav_limit = (((8 as u64)) as u16);
__init[18].start_freq = (((5000 as i32)) as u32);
__init[18].channels[0] = (((36 as i32)) as u8);
__init[18].channels[1] = (((40 as i32)) as u8);
__init[18].channels[2] = (((44 as i32)) as u8);
__init[18].channels[3] = (((48 as i32)) as u8);
__init[18].channels[4] = (((52 as i32)) as u8);
__init[18].channels[5] = (((56 as i32)) as u8);
__init[18].channels[6] = (((60 as i32)) as u8);
__init[18].channels[7] = (((64 as i32)) as u8);
__init[18].channels[8] = (((100 as i32)) as u8);
__init[18].channels[9] = (((104 as i32)) as u8);
__init[18].channels[10] = (((108 as i32)) as u8);
__init[18].channels[11] = (((112 as i32)) as u8);
__init[18].channels[12] = (((116 as i32)) as u8);
__init[18].channels[13] = (((120 as i32)) as u8);
__init[18].channels[14] = (((124 as i32)) as u8);
__init[18].channels[15] = (((128 as i32)) as u8);
__init[18].channels[16] = (((132 as i32)) as u8);
__init[18].channels[17] = (((136 as i32)) as u8);
__init[18].channels[18] = (((140 as i32)) as u8);
__init[18].channels[19] = (((144 as i32)) as u8);
__init[18].channels[20] = (((149 as i32)) as u8);
__init[18].channels[21] = (((153 as i32)) as u8);
__init[18].channels[22] = (((157 as i32)) as u8);
__init[18].channels[23] = (((161 as i32)) as u8);
__init[18].channels[24] = (((165 as i32)) as u8);
__init[18].channels[25] = (((169 as i32)) as u8);
__init[18].channels[26] = (((173 as i32)) as u8);
__init[18].channels[27] = (((177 as i32)) as u8);
__init[18].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[19].op_class = (((131 as i32)) as u8);
__init[19].chan_spacing = (((20 as i32)) as u16);
__init[19].offset = (0 as u32);
__init[19].behav_limit = (((1 as u64)) as u16);
__init[19].start_freq = (((5950 as i32)) as u32);
__init[19].channels[0] = (((1 as i32)) as u8);
__init[19].channels[1] = (((5 as i32)) as u8);
__init[19].channels[2] = (((9 as i32)) as u8);
__init[19].channels[3] = (((13 as i32)) as u8);
__init[19].channels[4] = (((17 as i32)) as u8);
__init[19].channels[5] = (((21 as i32)) as u8);
__init[19].channels[6] = (((25 as i32)) as u8);
__init[19].channels[7] = (((29 as i32)) as u8);
__init[19].channels[8] = (((33 as i32)) as u8);
__init[19].channels[9] = (((37 as i32)) as u8);
__init[19].channels[10] = (((41 as i32)) as u8);
__init[19].channels[11] = (((45 as i32)) as u8);
__init[19].channels[12] = (((49 as i32)) as u8);
__init[19].channels[13] = (((53 as i32)) as u8);
__init[19].channels[14] = (((57 as i32)) as u8);
__init[19].channels[15] = (((61 as i32)) as u8);
__init[19].channels[16] = (((65 as i32)) as u8);
__init[19].channels[17] = (((69 as i32)) as u8);
__init[19].channels[18] = (((73 as i32)) as u8);
__init[19].channels[19] = (((77 as i32)) as u8);
__init[19].channels[20] = (((81 as i32)) as u8);
__init[19].channels[21] = (((85 as i32)) as u8);
__init[19].channels[22] = (((89 as i32)) as u8);
__init[19].channels[23] = (((93 as i32)) as u8);
__init[19].channels[24] = (((97 as i32)) as u8);
__init[19].channels[25] = (((101 as i32)) as u8);
__init[19].channels[26] = (((105 as i32)) as u8);
__init[19].channels[27] = (((109 as i32)) as u8);
__init[19].channels[28] = (((113 as i32)) as u8);
__init[19].channels[29] = (((117 as i32)) as u8);
__init[19].channels[30] = (((121 as i32)) as u8);
__init[19].channels[31] = (((125 as i32)) as u8);
__init[19].channels[32] = (((129 as i32)) as u8);
__init[19].channels[33] = (((133 as i32)) as u8);
__init[19].channels[34] = (((137 as i32)) as u8);
__init[19].channels[35] = (((141 as i32)) as u8);
__init[19].channels[36] = (((145 as i32)) as u8);
__init[19].channels[37] = (((149 as i32)) as u8);
__init[19].channels[38] = (((153 as i32)) as u8);
__init[19].channels[39] = (((157 as i32)) as u8);
__init[19].channels[40] = (((161 as i32)) as u8);
__init[19].channels[41] = (((165 as i32)) as u8);
__init[19].channels[42] = (((169 as i32)) as u8);
__init[19].channels[43] = (((173 as i32)) as u8);
__init[19].channels[44] = (((177 as i32)) as u8);
__init[19].channels[45] = (((181 as i32)) as u8);
__init[19].channels[46] = (((185 as i32)) as u8);
__init[19].channels[47] = (((189 as i32)) as u8);
__init[19].channels[48] = (((193 as i32)) as u8);
__init[19].channels[49] = (((197 as i32)) as u8);
__init[19].channels[50] = (((201 as i32)) as u8);
__init[19].channels[51] = (((205 as i32)) as u8);
__init[19].channels[52] = (((209 as i32)) as u8);
__init[19].channels[53] = (((213 as i32)) as u8);
__init[19].channels[54] = (((217 as i32)) as u8);
__init[19].channels[55] = (((221 as i32)) as u8);
__init[19].channels[56] = (((225 as i32)) as u8);
__init[19].channels[57] = (((229 as i32)) as u8);
__init[19].channels[58] = (((233 as i32)) as u8);
__init[19].p_cfi_lst_obj = (((&raw const (opcls_131_cfis_lst))) as *const c_freq_lst);
__init[20].op_class = (((132 as i32)) as u8);
__init[20].chan_spacing = (((40 as i32)) as u16);
__init[20].offset = (((1 as i32)) as u32);
__init[20].behav_limit = (((1 as u64)) as u16);
__init[20].start_freq = (((5950 as i32)) as u32);
__init[20].channels[0] = (((1 as i32)) as u8);
__init[20].channels[1] = (((5 as i32)) as u8);
__init[20].channels[2] = (((9 as i32)) as u8);
__init[20].channels[3] = (((13 as i32)) as u8);
__init[20].channels[4] = (((17 as i32)) as u8);
__init[20].channels[5] = (((21 as i32)) as u8);
__init[20].channels[6] = (((25 as i32)) as u8);
__init[20].channels[7] = (((29 as i32)) as u8);
__init[20].channels[8] = (((33 as i32)) as u8);
__init[20].channels[9] = (((37 as i32)) as u8);
__init[20].channels[10] = (((41 as i32)) as u8);
__init[20].channels[11] = (((45 as i32)) as u8);
__init[20].channels[12] = (((49 as i32)) as u8);
__init[20].channels[13] = (((53 as i32)) as u8);
__init[20].channels[14] = (((57 as i32)) as u8);
__init[20].channels[15] = (((61 as i32)) as u8);
__init[20].channels[16] = (((65 as i32)) as u8);
__init[20].channels[17] = (((69 as i32)) as u8);
__init[20].channels[18] = (((73 as i32)) as u8);
__init[20].channels[19] = (((77 as i32)) as u8);
__init[20].channels[20] = (((81 as i32)) as u8);
__init[20].channels[21] = (((85 as i32)) as u8);
__init[20].channels[22] = (((89 as i32)) as u8);
__init[20].channels[23] = (((93 as i32)) as u8);
__init[20].channels[24] = (((97 as i32)) as u8);
__init[20].channels[25] = (((101 as i32)) as u8);
__init[20].channels[26] = (((105 as i32)) as u8);
__init[20].channels[27] = (((109 as i32)) as u8);
__init[20].channels[28] = (((113 as i32)) as u8);
__init[20].channels[29] = (((117 as i32)) as u8);
__init[20].channels[30] = (((121 as i32)) as u8);
__init[20].channels[31] = (((125 as i32)) as u8);
__init[20].channels[32] = (((129 as i32)) as u8);
__init[20].channels[33] = (((133 as i32)) as u8);
__init[20].channels[34] = (((137 as i32)) as u8);
__init[20].channels[35] = (((141 as i32)) as u8);
__init[20].channels[36] = (((145 as i32)) as u8);
__init[20].channels[37] = (((149 as i32)) as u8);
__init[20].channels[38] = (((153 as i32)) as u8);
__init[20].channels[39] = (((157 as i32)) as u8);
__init[20].channels[40] = (((161 as i32)) as u8);
__init[20].channels[41] = (((165 as i32)) as u8);
__init[20].channels[42] = (((169 as i32)) as u8);
__init[20].channels[43] = (((173 as i32)) as u8);
__init[20].channels[44] = (((177 as i32)) as u8);
__init[20].channels[45] = (((181 as i32)) as u8);
__init[20].channels[46] = (((185 as i32)) as u8);
__init[20].channels[47] = (((189 as i32)) as u8);
__init[20].channels[48] = (((193 as i32)) as u8);
__init[20].channels[49] = (((197 as i32)) as u8);
__init[20].channels[50] = (((201 as i32)) as u8);
__init[20].channels[51] = (((205 as i32)) as u8);
__init[20].channels[52] = (((209 as i32)) as u8);
__init[20].channels[53] = (((213 as i32)) as u8);
__init[20].channels[54] = (((217 as i32)) as u8);
__init[20].channels[55] = (((221 as i32)) as u8);
__init[20].channels[56] = (((225 as i32)) as u8);
__init[20].channels[57] = (((229 as i32)) as u8);
__init[20].channels[58] = (((233 as i32)) as u8);
__init[20].p_cfi_lst_obj = (((&raw const (opcls_132_cfis_lst))) as *const c_freq_lst);
__init[21].op_class = (((133 as i32)) as u8);
__init[21].chan_spacing = (((80 as i32)) as u16);
__init[21].offset = (((4 as i32)) as u32);
__init[21].behav_limit = (((1 as u64)) as u16);
__init[21].start_freq = (((5950 as i32)) as u32);
__init[21].channels[0] = (((1 as i32)) as u8);
__init[21].channels[1] = (((5 as i32)) as u8);
__init[21].channels[2] = (((9 as i32)) as u8);
__init[21].channels[3] = (((13 as i32)) as u8);
__init[21].channels[4] = (((17 as i32)) as u8);
__init[21].channels[5] = (((21 as i32)) as u8);
__init[21].channels[6] = (((25 as i32)) as u8);
__init[21].channels[7] = (((29 as i32)) as u8);
__init[21].channels[8] = (((33 as i32)) as u8);
__init[21].channels[9] = (((37 as i32)) as u8);
__init[21].channels[10] = (((41 as i32)) as u8);
__init[21].channels[11] = (((45 as i32)) as u8);
__init[21].channels[12] = (((49 as i32)) as u8);
__init[21].channels[13] = (((53 as i32)) as u8);
__init[21].channels[14] = (((57 as i32)) as u8);
__init[21].channels[15] = (((61 as i32)) as u8);
__init[21].channels[16] = (((65 as i32)) as u8);
__init[21].channels[17] = (((69 as i32)) as u8);
__init[21].channels[18] = (((73 as i32)) as u8);
__init[21].channels[19] = (((77 as i32)) as u8);
__init[21].channels[20] = (((81 as i32)) as u8);
__init[21].channels[21] = (((85 as i32)) as u8);
__init[21].channels[22] = (((89 as i32)) as u8);
__init[21].channels[23] = (((93 as i32)) as u8);
__init[21].channels[24] = (((97 as i32)) as u8);
__init[21].channels[25] = (((101 as i32)) as u8);
__init[21].channels[26] = (((105 as i32)) as u8);
__init[21].channels[27] = (((109 as i32)) as u8);
__init[21].channels[28] = (((113 as i32)) as u8);
__init[21].channels[29] = (((117 as i32)) as u8);
__init[21].channels[30] = (((121 as i32)) as u8);
__init[21].channels[31] = (((125 as i32)) as u8);
__init[21].channels[32] = (((129 as i32)) as u8);
__init[21].channels[33] = (((133 as i32)) as u8);
__init[21].channels[34] = (((137 as i32)) as u8);
__init[21].channels[35] = (((141 as i32)) as u8);
__init[21].channels[36] = (((145 as i32)) as u8);
__init[21].channels[37] = (((149 as i32)) as u8);
__init[21].channels[38] = (((153 as i32)) as u8);
__init[21].channels[39] = (((157 as i32)) as u8);
__init[21].channels[40] = (((161 as i32)) as u8);
__init[21].channels[41] = (((165 as i32)) as u8);
__init[21].channels[42] = (((169 as i32)) as u8);
__init[21].channels[43] = (((173 as i32)) as u8);
__init[21].channels[44] = (((177 as i32)) as u8);
__init[21].channels[45] = (((181 as i32)) as u8);
__init[21].channels[46] = (((185 as i32)) as u8);
__init[21].channels[47] = (((189 as i32)) as u8);
__init[21].channels[48] = (((193 as i32)) as u8);
__init[21].channels[49] = (((197 as i32)) as u8);
__init[21].channels[50] = (((201 as i32)) as u8);
__init[21].channels[51] = (((205 as i32)) as u8);
__init[21].channels[52] = (((209 as i32)) as u8);
__init[21].channels[53] = (((213 as i32)) as u8);
__init[21].channels[54] = (((217 as i32)) as u8);
__init[21].channels[55] = (((221 as i32)) as u8);
__init[21].channels[56] = (((225 as i32)) as u8);
__init[21].channels[57] = (((229 as i32)) as u8);
__init[21].channels[58] = (((233 as i32)) as u8);
__init[21].p_cfi_lst_obj = (((&raw const (opcls_133_cfis_lst))) as *const c_freq_lst);
__init[22].op_class = (((134 as i32)) as u8);
__init[22].chan_spacing = (((160 as i32)) as u16);
__init[22].offset = (((4 as i32)) as u32);
__init[22].behav_limit = (((1 as u64)) as u16);
__init[22].start_freq = (((5950 as i32)) as u32);
__init[22].channels[0] = (((1 as i32)) as u8);
__init[22].channels[1] = (((5 as i32)) as u8);
__init[22].channels[2] = (((9 as i32)) as u8);
__init[22].channels[3] = (((13 as i32)) as u8);
__init[22].channels[4] = (((17 as i32)) as u8);
__init[22].channels[5] = (((21 as i32)) as u8);
__init[22].channels[6] = (((25 as i32)) as u8);
__init[22].channels[7] = (((29 as i32)) as u8);
__init[22].channels[8] = (((33 as i32)) as u8);
__init[22].channels[9] = (((37 as i32)) as u8);
__init[22].channels[10] = (((41 as i32)) as u8);
__init[22].channels[11] = (((45 as i32)) as u8);
__init[22].channels[12] = (((49 as i32)) as u8);
__init[22].channels[13] = (((53 as i32)) as u8);
__init[22].channels[14] = (((57 as i32)) as u8);
__init[22].channels[15] = (((61 as i32)) as u8);
__init[22].channels[16] = (((65 as i32)) as u8);
__init[22].channels[17] = (((69 as i32)) as u8);
__init[22].channels[18] = (((73 as i32)) as u8);
__init[22].channels[19] = (((77 as i32)) as u8);
__init[22].channels[20] = (((81 as i32)) as u8);
__init[22].channels[21] = (((85 as i32)) as u8);
__init[22].channels[22] = (((89 as i32)) as u8);
__init[22].channels[23] = (((93 as i32)) as u8);
__init[22].channels[24] = (((97 as i32)) as u8);
__init[22].channels[25] = (((101 as i32)) as u8);
__init[22].channels[26] = (((105 as i32)) as u8);
__init[22].channels[27] = (((109 as i32)) as u8);
__init[22].channels[28] = (((113 as i32)) as u8);
__init[22].channels[29] = (((117 as i32)) as u8);
__init[22].channels[30] = (((121 as i32)) as u8);
__init[22].channels[31] = (((125 as i32)) as u8);
__init[22].channels[32] = (((129 as i32)) as u8);
__init[22].channels[33] = (((133 as i32)) as u8);
__init[22].channels[34] = (((137 as i32)) as u8);
__init[22].channels[35] = (((141 as i32)) as u8);
__init[22].channels[36] = (((145 as i32)) as u8);
__init[22].channels[37] = (((149 as i32)) as u8);
__init[22].channels[38] = (((153 as i32)) as u8);
__init[22].channels[39] = (((157 as i32)) as u8);
__init[22].channels[40] = (((161 as i32)) as u8);
__init[22].channels[41] = (((165 as i32)) as u8);
__init[22].channels[42] = (((169 as i32)) as u8);
__init[22].channels[43] = (((173 as i32)) as u8);
__init[22].channels[44] = (((177 as i32)) as u8);
__init[22].channels[45] = (((181 as i32)) as u8);
__init[22].channels[46] = (((185 as i32)) as u8);
__init[22].channels[47] = (((189 as i32)) as u8);
__init[22].channels[48] = (((193 as i32)) as u8);
__init[22].channels[49] = (((197 as i32)) as u8);
__init[22].channels[50] = (((201 as i32)) as u8);
__init[22].channels[51] = (((205 as i32)) as u8);
__init[22].channels[52] = (((209 as i32)) as u8);
__init[22].channels[53] = (((213 as i32)) as u8);
__init[22].channels[54] = (((217 as i32)) as u8);
__init[22].channels[55] = (((221 as i32)) as u8);
__init[22].channels[56] = (((225 as i32)) as u8);
__init[22].channels[57] = (((229 as i32)) as u8);
__init[22].channels[58] = (((233 as i32)) as u8);
__init[22].p_cfi_lst_obj = (((&raw const (opcls_134_cfis_lst))) as *const c_freq_lst);
__init[23].op_class = (((135 as i32)) as u8);
__init[23].chan_spacing = (((80 as i32)) as u16);
__init[23].offset = (((4 as i32)) as u32);
__init[23].behav_limit = (((8 as u64)) as u16);
__init[23].start_freq = (((5950 as i32)) as u32);
__init[23].channels[0] = (((1 as i32)) as u8);
__init[23].channels[1] = (((5 as i32)) as u8);
__init[23].channels[2] = (((9 as i32)) as u8);
__init[23].channels[3] = (((13 as i32)) as u8);
__init[23].channels[4] = (((17 as i32)) as u8);
__init[23].channels[5] = (((21 as i32)) as u8);
__init[23].channels[6] = (((25 as i32)) as u8);
__init[23].channels[7] = (((29 as i32)) as u8);
__init[23].channels[8] = (((33 as i32)) as u8);
__init[23].channels[9] = (((37 as i32)) as u8);
__init[23].channels[10] = (((41 as i32)) as u8);
__init[23].channels[11] = (((45 as i32)) as u8);
__init[23].channels[12] = (((49 as i32)) as u8);
__init[23].channels[13] = (((53 as i32)) as u8);
__init[23].channels[14] = (((57 as i32)) as u8);
__init[23].channels[15] = (((61 as i32)) as u8);
__init[23].channels[16] = (((65 as i32)) as u8);
__init[23].channels[17] = (((69 as i32)) as u8);
__init[23].channels[18] = (((73 as i32)) as u8);
__init[23].channels[19] = (((77 as i32)) as u8);
__init[23].channels[20] = (((81 as i32)) as u8);
__init[23].channels[21] = (((85 as i32)) as u8);
__init[23].channels[22] = (((89 as i32)) as u8);
__init[23].channels[23] = (((93 as i32)) as u8);
__init[23].channels[24] = (((97 as i32)) as u8);
__init[23].channels[25] = (((101 as i32)) as u8);
__init[23].channels[26] = (((105 as i32)) as u8);
__init[23].channels[27] = (((109 as i32)) as u8);
__init[23].channels[28] = (((113 as i32)) as u8);
__init[23].channels[29] = (((117 as i32)) as u8);
__init[23].channels[30] = (((121 as i32)) as u8);
__init[23].channels[31] = (((125 as i32)) as u8);
__init[23].channels[32] = (((129 as i32)) as u8);
__init[23].channels[33] = (((133 as i32)) as u8);
__init[23].channels[34] = (((137 as i32)) as u8);
__init[23].channels[35] = (((141 as i32)) as u8);
__init[23].channels[36] = (((145 as i32)) as u8);
__init[23].channels[37] = (((149 as i32)) as u8);
__init[23].channels[38] = (((153 as i32)) as u8);
__init[23].channels[39] = (((157 as i32)) as u8);
__init[23].channels[40] = (((161 as i32)) as u8);
__init[23].channels[41] = (((165 as i32)) as u8);
__init[23].channels[42] = (((169 as i32)) as u8);
__init[23].channels[43] = (((173 as i32)) as u8);
__init[23].channels[44] = (((177 as i32)) as u8);
__init[23].channels[45] = (((181 as i32)) as u8);
__init[23].channels[46] = (((185 as i32)) as u8);
__init[23].channels[47] = (((189 as i32)) as u8);
__init[23].channels[48] = (((193 as i32)) as u8);
__init[23].channels[49] = (((197 as i32)) as u8);
__init[23].channels[50] = (((201 as i32)) as u8);
__init[23].channels[51] = (((205 as i32)) as u8);
__init[23].channels[52] = (((209 as i32)) as u8);
__init[23].channels[53] = (((213 as i32)) as u8);
__init[23].channels[54] = (((217 as i32)) as u8);
__init[23].channels[55] = (((221 as i32)) as u8);
__init[23].channels[56] = (((225 as i32)) as u8);
__init[23].channels[57] = (((229 as i32)) as u8);
__init[23].channels[58] = (((233 as i32)) as u8);
__init[23].p_cfi_lst_obj = (((&raw const (opcls_135_cfis_lst))) as *const c_freq_lst);
__init[24].op_class = (((136 as i32)) as u8);
__init[24].chan_spacing = (((20 as i32)) as u16);
__init[24].offset = (0 as u32);
__init[24].behav_limit = (((1 as u64)) as u16);
__init[24].start_freq = (((5925 as i32)) as u32);
__init[24].channels[0] = (((2 as i32)) as u8);
__init[24].p_cfi_lst_obj = (((&raw const (opcls_136_cfis_lst))) as *const c_freq_lst);
__init[25].op_class = (((137 as i32)) as u8);
__init[25].chan_spacing = (((320 as i32)) as u16);
__init[25].offset = (0 as u32);
__init[25].behav_limit = (((1 as u64)) as u16);
__init[25].start_freq = (((5950 as i32)) as u32);
__init[25].channels[0] = (((1 as i32)) as u8);
__init[25].channels[1] = (((5 as i32)) as u8);
__init[25].channels[2] = (((9 as i32)) as u8);
__init[25].channels[3] = (((13 as i32)) as u8);
__init[25].channels[4] = (((17 as i32)) as u8);
__init[25].channels[5] = (((21 as i32)) as u8);
__init[25].channels[6] = (((25 as i32)) as u8);
__init[25].channels[7] = (((29 as i32)) as u8);
__init[25].channels[8] = (((33 as i32)) as u8);
__init[25].channels[9] = (((37 as i32)) as u8);
__init[25].channels[10] = (((41 as i32)) as u8);
__init[25].channels[11] = (((45 as i32)) as u8);
__init[25].channels[12] = (((49 as i32)) as u8);
__init[25].channels[13] = (((53 as i32)) as u8);
__init[25].channels[14] = (((57 as i32)) as u8);
__init[25].channels[15] = (((61 as i32)) as u8);
__init[25].channels[16] = (((65 as i32)) as u8);
__init[25].channels[17] = (((69 as i32)) as u8);
__init[25].channels[18] = (((73 as i32)) as u8);
__init[25].channels[19] = (((77 as i32)) as u8);
__init[25].channels[20] = (((81 as i32)) as u8);
__init[25].channels[21] = (((85 as i32)) as u8);
__init[25].channels[22] = (((89 as i32)) as u8);
__init[25].channels[23] = (((93 as i32)) as u8);
__init[25].channels[24] = (((97 as i32)) as u8);
__init[25].channels[25] = (((101 as i32)) as u8);
__init[25].channels[26] = (((105 as i32)) as u8);
__init[25].channels[27] = (((109 as i32)) as u8);
__init[25].channels[28] = (((113 as i32)) as u8);
__init[25].channels[29] = (((117 as i32)) as u8);
__init[25].channels[30] = (((121 as i32)) as u8);
__init[25].channels[31] = (((125 as i32)) as u8);
__init[25].channels[32] = (((129 as i32)) as u8);
__init[25].channels[33] = (((133 as i32)) as u8);
__init[25].channels[34] = (((137 as i32)) as u8);
__init[25].channels[35] = (((141 as i32)) as u8);
__init[25].channels[36] = (((145 as i32)) as u8);
__init[25].channels[37] = (((149 as i32)) as u8);
__init[25].channels[38] = (((153 as i32)) as u8);
__init[25].channels[39] = (((157 as i32)) as u8);
__init[25].channels[40] = (((161 as i32)) as u8);
__init[25].channels[41] = (((165 as i32)) as u8);
__init[25].channels[42] = (((169 as i32)) as u8);
__init[25].channels[43] = (((173 as i32)) as u8);
__init[25].channels[44] = (((177 as i32)) as u8);
__init[25].channels[45] = (((181 as i32)) as u8);
__init[25].channels[46] = (((185 as i32)) as u8);
__init[25].channels[47] = (((189 as i32)) as u8);
__init[25].channels[48] = (((193 as i32)) as u8);
__init[25].channels[49] = (((197 as i32)) as u8);
__init[25].channels[50] = (((201 as i32)) as u8);
__init[25].channels[51] = (((205 as i32)) as u8);
__init[25].channels[52] = (((209 as i32)) as u8);
__init[25].channels[53] = (((213 as i32)) as u8);
__init[25].channels[54] = (((217 as i32)) as u8);
__init[25].channels[55] = (((221 as i32)) as u8);
__init[25].channels[56] = (((225 as i32)) as u8);
__init[25].channels[57] = (((229 as i32)) as u8);
__init[25].channels[58] = (((233 as i32)) as u8);
__init[25].p_cfi_lst_obj = (((&raw const (opcls_137_cfis_lst))) as *const c_freq_lst);
__init[26].op_class = (0 as u8);
__init[26].chan_spacing = (0 as u16);
__init[26].offset = (0 as u32);
__init[26].behav_limit = (0 as u16);
__init[26].start_freq = (0 as u32);
__init[26].channels[0] = (0 as u8);
__init[26].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init } };
    pub static us_op_class: [reg_dmn_op_class_map_t; 20] = unsafe { { let mut __init: [reg_dmn_op_class_map_t; 20] = core::mem::zeroed();
__init[0].op_class = (((1 as i32)) as u8);
__init[0].chan_spacing = (((20 as i32)) as u16);
__init[0].offset = (0 as u32);
__init[0].behav_limit = (((1 as u64)) as u16);
__init[0].start_freq = (((5000 as i32)) as u32);
__init[0].channels[0] = (((36 as i32)) as u8);
__init[0].channels[1] = (((40 as i32)) as u8);
__init[0].channels[2] = (((44 as i32)) as u8);
__init[0].channels[3] = (((48 as i32)) as u8);
__init[0].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[1].op_class = (((2 as i32)) as u8);
__init[1].chan_spacing = (((20 as i32)) as u16);
__init[1].offset = (0 as u32);
__init[1].behav_limit = (((1 as u64)) as u16);
__init[1].start_freq = (((5000 as i32)) as u32);
__init[1].channels[0] = (((52 as i32)) as u8);
__init[1].channels[1] = (((56 as i32)) as u8);
__init[1].channels[2] = (((60 as i32)) as u8);
__init[1].channels[3] = (((64 as i32)) as u8);
__init[1].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[2].op_class = (((4 as i32)) as u8);
__init[2].chan_spacing = (((20 as i32)) as u16);
__init[2].offset = (0 as u32);
__init[2].behav_limit = (((1 as u64)) as u16);
__init[2].start_freq = (((5000 as i32)) as u32);
__init[2].channels[0] = (((100 as i32)) as u8);
__init[2].channels[1] = (((104 as i32)) as u8);
__init[2].channels[2] = (((108 as i32)) as u8);
__init[2].channels[3] = (((112 as i32)) as u8);
__init[2].channels[4] = (((116 as i32)) as u8);
__init[2].channels[5] = (((120 as i32)) as u8);
__init[2].channels[6] = (((124 as i32)) as u8);
__init[2].channels[7] = (((128 as i32)) as u8);
__init[2].channels[8] = (((132 as i32)) as u8);
__init[2].channels[9] = (((136 as i32)) as u8);
__init[2].channels[10] = (((140 as i32)) as u8);
__init[2].channels[11] = (((144 as i32)) as u8);
__init[2].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[3].op_class = (((5 as i32)) as u8);
__init[3].chan_spacing = (((20 as i32)) as u16);
__init[3].offset = (0 as u32);
__init[3].behav_limit = (((1 as u64)) as u16);
__init[3].start_freq = (((5000 as i32)) as u32);
__init[3].channels[0] = (((149 as i32)) as u8);
__init[3].channels[1] = (((153 as i32)) as u8);
__init[3].channels[2] = (((157 as i32)) as u8);
__init[3].channels[3] = (((161 as i32)) as u8);
__init[3].channels[4] = (((165 as i32)) as u8);
__init[3].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[4].op_class = (((12 as i32)) as u8);
__init[4].chan_spacing = (((25 as i32)) as u16);
__init[4].offset = (0 as u32);
__init[4].behav_limit = (((1 as u64)) as u16);
__init[4].start_freq = (((2407 as i32)) as u32);
__init[4].channels[0] = (((1 as i32)) as u8);
__init[4].channels[1] = (((2 as i32)) as u8);
__init[4].channels[2] = (((3 as i32)) as u8);
__init[4].channels[3] = (((4 as i32)) as u8);
__init[4].channels[4] = (((5 as i32)) as u8);
__init[4].channels[5] = (((6 as i32)) as u8);
__init[4].channels[6] = (((7 as i32)) as u8);
__init[4].channels[7] = (((8 as i32)) as u8);
__init[4].channels[8] = (((9 as i32)) as u8);
__init[4].channels[9] = (((10 as i32)) as u8);
__init[4].channels[10] = (((11 as i32)) as u8);
__init[4].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[5].op_class = (((22 as i32)) as u8);
__init[5].chan_spacing = (((40 as i32)) as u16);
__init[5].offset = (((1 as i32)) as u32);
__init[5].behav_limit = (((2 as u64)) as u16);
__init[5].start_freq = (((5000 as i32)) as u32);
__init[5].channels[0] = (((36 as i32)) as u8);
__init[5].channels[1] = (((44 as i32)) as u8);
__init[5].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[6].op_class = (((23 as i32)) as u8);
__init[6].chan_spacing = (((40 as i32)) as u16);
__init[6].offset = (((1 as i32)) as u32);
__init[6].behav_limit = (((2 as u64)) as u16);
__init[6].start_freq = (((5000 as i32)) as u32);
__init[6].channels[0] = (((52 as i32)) as u8);
__init[6].channels[1] = (((60 as i32)) as u8);
__init[6].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[7].op_class = (((24 as i32)) as u8);
__init[7].chan_spacing = (((40 as i32)) as u16);
__init[7].offset = (((1 as i32)) as u32);
__init[7].behav_limit = (((2 as u64)) as u16);
__init[7].start_freq = (((5000 as i32)) as u32);
__init[7].channels[0] = (((100 as i32)) as u8);
__init[7].channels[1] = (((108 as i32)) as u8);
__init[7].channels[2] = (((116 as i32)) as u8);
__init[7].channels[3] = (((124 as i32)) as u8);
__init[7].channels[4] = (((132 as i32)) as u8);
__init[7].channels[5] = (((140 as i32)) as u8);
__init[7].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[8].op_class = (((26 as i32)) as u8);
__init[8].chan_spacing = (((40 as i32)) as u16);
__init[8].offset = (((1 as i32)) as u32);
__init[8].behav_limit = (((2 as u64)) as u16);
__init[8].start_freq = (((5000 as i32)) as u32);
__init[8].channels[0] = (((149 as i32)) as u8);
__init[8].channels[1] = (((157 as i32)) as u8);
__init[8].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[9].op_class = (((27 as i32)) as u8);
__init[9].chan_spacing = (((40 as i32)) as u16);
__init[9].offset = (((3 as i32)) as u32);
__init[9].behav_limit = (((4 as u64)) as u16);
__init[9].start_freq = (((5000 as i32)) as u32);
__init[9].channels[0] = (((40 as i32)) as u8);
__init[9].channels[1] = (((48 as i32)) as u8);
__init[9].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[10].op_class = (((28 as i32)) as u8);
__init[10].chan_spacing = (((40 as i32)) as u16);
__init[10].offset = (((3 as i32)) as u32);
__init[10].behav_limit = (((4 as u64)) as u16);
__init[10].start_freq = (((5000 as i32)) as u32);
__init[10].channels[0] = (((56 as i32)) as u8);
__init[10].channels[1] = (((64 as i32)) as u8);
__init[10].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[11].op_class = (((29 as i32)) as u8);
__init[11].chan_spacing = (((40 as i32)) as u16);
__init[11].offset = (((3 as i32)) as u32);
__init[11].behav_limit = (((4 as u64)) as u16);
__init[11].start_freq = (((5000 as i32)) as u32);
__init[11].channels[0] = (((104 as i32)) as u8);
__init[11].channels[1] = (((112 as i32)) as u8);
__init[11].channels[2] = (((120 as i32)) as u8);
__init[11].channels[3] = (((128 as i32)) as u8);
__init[11].channels[4] = (((136 as i32)) as u8);
__init[11].channels[5] = (((144 as i32)) as u8);
__init[11].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[12].op_class = (((30 as i32)) as u8);
__init[12].chan_spacing = (((40 as i32)) as u16);
__init[12].offset = (((3 as i32)) as u32);
__init[12].behav_limit = (((4 as u64)) as u16);
__init[12].start_freq = (((5000 as i32)) as u32);
__init[12].channels[0] = (((153 as i32)) as u8);
__init[12].channels[1] = (((161 as i32)) as u8);
__init[12].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[13].op_class = (((31 as i32)) as u8);
__init[13].chan_spacing = (((40 as i32)) as u16);
__init[13].offset = (((3 as i32)) as u32);
__init[13].behav_limit = (((4 as u64)) as u16);
__init[13].start_freq = (((5000 as i32)) as u32);
__init[13].channels[0] = (((153 as i32)) as u8);
__init[13].channels[1] = (((161 as i32)) as u8);
__init[13].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[14].op_class = (((32 as i32)) as u8);
__init[14].chan_spacing = (((40 as i32)) as u16);
__init[14].offset = (((1 as i32)) as u32);
__init[14].behav_limit = (((2 as u64)) as u16);
__init[14].start_freq = (((2407 as i32)) as u32);
__init[14].channels[0] = (((1 as i32)) as u8);
__init[14].channels[1] = (((2 as i32)) as u8);
__init[14].channels[2] = (((3 as i32)) as u8);
__init[14].channels[3] = (((4 as i32)) as u8);
__init[14].channels[4] = (((5 as i32)) as u8);
__init[14].channels[5] = (((6 as i32)) as u8);
__init[14].channels[6] = (((7 as i32)) as u8);
__init[14].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[15].op_class = (((33 as i32)) as u8);
__init[15].chan_spacing = (((40 as i32)) as u16);
__init[15].offset = (((3 as i32)) as u32);
__init[15].behav_limit = (((4 as u64)) as u16);
__init[15].start_freq = (((2407 as i32)) as u32);
__init[15].channels[0] = (((5 as i32)) as u8);
__init[15].channels[1] = (((6 as i32)) as u8);
__init[15].channels[2] = (((7 as i32)) as u8);
__init[15].channels[3] = (((8 as i32)) as u8);
__init[15].channels[4] = (((9 as i32)) as u8);
__init[15].channels[5] = (((10 as i32)) as u8);
__init[15].channels[6] = (((11 as i32)) as u8);
__init[15].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[16].op_class = (((128 as i32)) as u8);
__init[16].chan_spacing = (((80 as i32)) as u16);
__init[16].offset = (((4 as i32)) as u32);
__init[16].behav_limit = (((1 as u64)) as u16);
__init[16].start_freq = (((5000 as i32)) as u32);
__init[16].channels[0] = (((36 as i32)) as u8);
__init[16].channels[1] = (((40 as i32)) as u8);
__init[16].channels[2] = (((44 as i32)) as u8);
__init[16].channels[3] = (((48 as i32)) as u8);
__init[16].channels[4] = (((52 as i32)) as u8);
__init[16].channels[5] = (((56 as i32)) as u8);
__init[16].channels[6] = (((60 as i32)) as u8);
__init[16].channels[7] = (((64 as i32)) as u8);
__init[16].channels[8] = (((100 as i32)) as u8);
__init[16].channels[9] = (((104 as i32)) as u8);
__init[16].channels[10] = (((108 as i32)) as u8);
__init[16].channels[11] = (((112 as i32)) as u8);
__init[16].channels[12] = (((116 as i32)) as u8);
__init[16].channels[13] = (((120 as i32)) as u8);
__init[16].channels[14] = (((124 as i32)) as u8);
__init[16].channels[15] = (((128 as i32)) as u8);
__init[16].channels[16] = (((132 as i32)) as u8);
__init[16].channels[17] = (((136 as i32)) as u8);
__init[16].channels[18] = (((140 as i32)) as u8);
__init[16].channels[19] = (((144 as i32)) as u8);
__init[16].channels[20] = (((149 as i32)) as u8);
__init[16].channels[21] = (((153 as i32)) as u8);
__init[16].channels[22] = (((157 as i32)) as u8);
__init[16].channels[23] = (((161 as i32)) as u8);
__init[16].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[17].op_class = (((129 as i32)) as u8);
__init[17].chan_spacing = (((160 as i32)) as u16);
__init[17].offset = (((4 as i32)) as u32);
__init[17].behav_limit = (((1 as u64)) as u16);
__init[17].start_freq = (((5000 as i32)) as u32);
__init[17].channels[0] = (((36 as i32)) as u8);
__init[17].channels[1] = (((40 as i32)) as u8);
__init[17].channels[2] = (((44 as i32)) as u8);
__init[17].channels[3] = (((48 as i32)) as u8);
__init[17].channels[4] = (((52 as i32)) as u8);
__init[17].channels[5] = (((56 as i32)) as u8);
__init[17].channels[6] = (((60 as i32)) as u8);
__init[17].channels[7] = (((64 as i32)) as u8);
__init[17].channels[8] = (((100 as i32)) as u8);
__init[17].channels[9] = (((104 as i32)) as u8);
__init[17].channels[10] = (((108 as i32)) as u8);
__init[17].channels[11] = (((112 as i32)) as u8);
__init[17].channels[12] = (((116 as i32)) as u8);
__init[17].channels[13] = (((120 as i32)) as u8);
__init[17].channels[14] = (((124 as i32)) as u8);
__init[17].channels[15] = (((128 as i32)) as u8);
__init[17].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[18].op_class = (((130 as i32)) as u8);
__init[18].chan_spacing = (((80 as i32)) as u16);
__init[18].offset = (((4 as i32)) as u32);
__init[18].behav_limit = (((8 as u64)) as u16);
__init[18].start_freq = (((5000 as i32)) as u32);
__init[18].channels[0] = (((36 as i32)) as u8);
__init[18].channels[1] = (((40 as i32)) as u8);
__init[18].channels[2] = (((44 as i32)) as u8);
__init[18].channels[3] = (((48 as i32)) as u8);
__init[18].channels[4] = (((52 as i32)) as u8);
__init[18].channels[5] = (((56 as i32)) as u8);
__init[18].channels[6] = (((60 as i32)) as u8);
__init[18].channels[7] = (((64 as i32)) as u8);
__init[18].channels[8] = (((100 as i32)) as u8);
__init[18].channels[9] = (((104 as i32)) as u8);
__init[18].channels[10] = (((108 as i32)) as u8);
__init[18].channels[11] = (((112 as i32)) as u8);
__init[18].channels[12] = (((116 as i32)) as u8);
__init[18].channels[13] = (((120 as i32)) as u8);
__init[18].channels[14] = (((124 as i32)) as u8);
__init[18].channels[15] = (((128 as i32)) as u8);
__init[18].channels[16] = (((132 as i32)) as u8);
__init[18].channels[17] = (((136 as i32)) as u8);
__init[18].channels[18] = (((140 as i32)) as u8);
__init[18].channels[19] = (((144 as i32)) as u8);
__init[18].channels[20] = (((149 as i32)) as u8);
__init[18].channels[21] = (((153 as i32)) as u8);
__init[18].channels[22] = (((157 as i32)) as u8);
__init[18].channels[23] = (((161 as i32)) as u8);
__init[18].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[19].op_class = (0 as u8);
__init[19].chan_spacing = (0 as u16);
__init[19].offset = (0 as u32);
__init[19].behav_limit = (0 as u16);
__init[19].start_freq = (0 as u32);
__init[19].channels[0] = (0 as u8);
__init[19].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init } };
    pub static euro_op_class: [reg_dmn_op_class_map_t; 17] = unsafe { { let mut __init: [reg_dmn_op_class_map_t; 17] = core::mem::zeroed();
__init[0].op_class = (((1 as i32)) as u8);
__init[0].chan_spacing = (((20 as i32)) as u16);
__init[0].offset = (0 as u32);
__init[0].behav_limit = (((1 as u64)) as u16);
__init[0].start_freq = (((5000 as i32)) as u32);
__init[0].channels[0] = (((36 as i32)) as u8);
__init[0].channels[1] = (((40 as i32)) as u8);
__init[0].channels[2] = (((44 as i32)) as u8);
__init[0].channels[3] = (((48 as i32)) as u8);
__init[0].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[1].op_class = (((2 as i32)) as u8);
__init[1].chan_spacing = (((20 as i32)) as u16);
__init[1].offset = (0 as u32);
__init[1].behav_limit = (((1 as u64)) as u16);
__init[1].start_freq = (((5000 as i32)) as u32);
__init[1].channels[0] = (((52 as i32)) as u8);
__init[1].channels[1] = (((56 as i32)) as u8);
__init[1].channels[2] = (((60 as i32)) as u8);
__init[1].channels[3] = (((64 as i32)) as u8);
__init[1].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[2].op_class = (((3 as i32)) as u8);
__init[2].chan_spacing = (((20 as i32)) as u16);
__init[2].offset = (0 as u32);
__init[2].behav_limit = (((1 as u64)) as u16);
__init[2].start_freq = (((5000 as i32)) as u32);
__init[2].channels[0] = (((100 as i32)) as u8);
__init[2].channels[1] = (((104 as i32)) as u8);
__init[2].channels[2] = (((108 as i32)) as u8);
__init[2].channels[3] = (((112 as i32)) as u8);
__init[2].channels[4] = (((116 as i32)) as u8);
__init[2].channels[5] = (((120 as i32)) as u8);
__init[2].channels[6] = (((124 as i32)) as u8);
__init[2].channels[7] = (((128 as i32)) as u8);
__init[2].channels[8] = (((132 as i32)) as u8);
__init[2].channels[9] = (((136 as i32)) as u8);
__init[2].channels[10] = (((140 as i32)) as u8);
__init[2].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[3].op_class = (((4 as i32)) as u8);
__init[3].chan_spacing = (((25 as i32)) as u16);
__init[3].offset = (0 as u32);
__init[3].behav_limit = (((1 as u64)) as u16);
__init[3].start_freq = (((2407 as i32)) as u32);
__init[3].channels[0] = (((1 as i32)) as u8);
__init[3].channels[1] = (((2 as i32)) as u8);
__init[3].channels[2] = (((3 as i32)) as u8);
__init[3].channels[3] = (((4 as i32)) as u8);
__init[3].channels[4] = (((5 as i32)) as u8);
__init[3].channels[5] = (((6 as i32)) as u8);
__init[3].channels[6] = (((7 as i32)) as u8);
__init[3].channels[7] = (((8 as i32)) as u8);
__init[3].channels[8] = (((9 as i32)) as u8);
__init[3].channels[9] = (((10 as i32)) as u8);
__init[3].channels[10] = (((11 as i32)) as u8);
__init[3].channels[11] = (((12 as i32)) as u8);
__init[3].channels[12] = (((13 as i32)) as u8);
__init[3].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[4].op_class = (((5 as i32)) as u8);
__init[4].chan_spacing = (((40 as i32)) as u16);
__init[4].offset = (((1 as i32)) as u32);
__init[4].behav_limit = (((2 as u64)) as u16);
__init[4].start_freq = (((5000 as i32)) as u32);
__init[4].channels[0] = (((36 as i32)) as u8);
__init[4].channels[1] = (((44 as i32)) as u8);
__init[4].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[5].op_class = (((6 as i32)) as u8);
__init[5].chan_spacing = (((40 as i32)) as u16);
__init[5].offset = (((1 as i32)) as u32);
__init[5].behav_limit = (((2 as u64)) as u16);
__init[5].start_freq = (((5000 as i32)) as u32);
__init[5].channels[0] = (((52 as i32)) as u8);
__init[5].channels[1] = (((60 as i32)) as u8);
__init[5].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[6].op_class = (((7 as i32)) as u8);
__init[6].chan_spacing = (((40 as i32)) as u16);
__init[6].offset = (((1 as i32)) as u32);
__init[6].behav_limit = (((2 as u64)) as u16);
__init[6].start_freq = (((5000 as i32)) as u32);
__init[6].channels[0] = (((100 as i32)) as u8);
__init[6].channels[1] = (((108 as i32)) as u8);
__init[6].channels[2] = (((116 as i32)) as u8);
__init[6].channels[3] = (((124 as i32)) as u8);
__init[6].channels[4] = (((132 as i32)) as u8);
__init[6].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[7].op_class = (((8 as i32)) as u8);
__init[7].chan_spacing = (((40 as i32)) as u16);
__init[7].offset = (((3 as i32)) as u32);
__init[7].behav_limit = (((4 as u64)) as u16);
__init[7].start_freq = (((5000 as i32)) as u32);
__init[7].channels[0] = (((40 as i32)) as u8);
__init[7].channels[1] = (((48 as i32)) as u8);
__init[7].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[8].op_class = (((9 as i32)) as u8);
__init[8].chan_spacing = (((40 as i32)) as u16);
__init[8].offset = (((3 as i32)) as u32);
__init[8].behav_limit = (((4 as u64)) as u16);
__init[8].start_freq = (((5000 as i32)) as u32);
__init[8].channels[0] = (((56 as i32)) as u8);
__init[8].channels[1] = (((64 as i32)) as u8);
__init[8].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[9].op_class = (((10 as i32)) as u8);
__init[9].chan_spacing = (((40 as i32)) as u16);
__init[9].offset = (((3 as i32)) as u32);
__init[9].behav_limit = (((4 as u64)) as u16);
__init[9].start_freq = (((5000 as i32)) as u32);
__init[9].channels[0] = (((104 as i32)) as u8);
__init[9].channels[1] = (((112 as i32)) as u8);
__init[9].channels[2] = (((120 as i32)) as u8);
__init[9].channels[3] = (((128 as i32)) as u8);
__init[9].channels[4] = (((136 as i32)) as u8);
__init[9].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[10].op_class = (((11 as i32)) as u8);
__init[10].chan_spacing = (((40 as i32)) as u16);
__init[10].offset = (((1 as i32)) as u32);
__init[10].behav_limit = (((2 as u64)) as u16);
__init[10].start_freq = (((2407 as i32)) as u32);
__init[10].channels[0] = (((1 as i32)) as u8);
__init[10].channels[1] = (((2 as i32)) as u8);
__init[10].channels[2] = (((3 as i32)) as u8);
__init[10].channels[3] = (((4 as i32)) as u8);
__init[10].channels[4] = (((5 as i32)) as u8);
__init[10].channels[5] = (((6 as i32)) as u8);
__init[10].channels[6] = (((7 as i32)) as u8);
__init[10].channels[7] = (((8 as i32)) as u8);
__init[10].channels[8] = (((9 as i32)) as u8);
__init[10].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[11].op_class = (((12 as i32)) as u8);
__init[11].chan_spacing = (((40 as i32)) as u16);
__init[11].offset = (((3 as i32)) as u32);
__init[11].behav_limit = (((4 as u64)) as u16);
__init[11].start_freq = (((2407 as i32)) as u32);
__init[11].channels[0] = (((5 as i32)) as u8);
__init[11].channels[1] = (((6 as i32)) as u8);
__init[11].channels[2] = (((7 as i32)) as u8);
__init[11].channels[3] = (((8 as i32)) as u8);
__init[11].channels[4] = (((9 as i32)) as u8);
__init[11].channels[5] = (((10 as i32)) as u8);
__init[11].channels[6] = (((11 as i32)) as u8);
__init[11].channels[7] = (((12 as i32)) as u8);
__init[11].channels[8] = (((13 as i32)) as u8);
__init[11].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[12].op_class = (((17 as i32)) as u8);
__init[12].chan_spacing = (((20 as i32)) as u16);
__init[12].offset = (0 as u32);
__init[12].behav_limit = (((1 as u64)) as u16);
__init[12].start_freq = (((5000 as i32)) as u32);
__init[12].channels[0] = (((149 as i32)) as u8);
__init[12].channels[1] = (((153 as i32)) as u8);
__init[12].channels[2] = (((157 as i32)) as u8);
__init[12].channels[3] = (((161 as i32)) as u8);
__init[12].channels[4] = (((165 as i32)) as u8);
__init[12].channels[5] = (((169 as i32)) as u8);
__init[12].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[13].op_class = (((128 as i32)) as u8);
__init[13].chan_spacing = (((80 as i32)) as u16);
__init[13].offset = (((4 as i32)) as u32);
__init[13].behav_limit = (((1 as u64)) as u16);
__init[13].start_freq = (((5000 as i32)) as u32);
__init[13].channels[0] = (((36 as i32)) as u8);
__init[13].channels[1] = (((40 as i32)) as u8);
__init[13].channels[2] = (((44 as i32)) as u8);
__init[13].channels[3] = (((48 as i32)) as u8);
__init[13].channels[4] = (((52 as i32)) as u8);
__init[13].channels[5] = (((56 as i32)) as u8);
__init[13].channels[6] = (((60 as i32)) as u8);
__init[13].channels[7] = (((64 as i32)) as u8);
__init[13].channels[8] = (((100 as i32)) as u8);
__init[13].channels[9] = (((104 as i32)) as u8);
__init[13].channels[10] = (((108 as i32)) as u8);
__init[13].channels[11] = (((112 as i32)) as u8);
__init[13].channels[12] = (((116 as i32)) as u8);
__init[13].channels[13] = (((120 as i32)) as u8);
__init[13].channels[14] = (((124 as i32)) as u8);
__init[13].channels[15] = (((128 as i32)) as u8);
__init[13].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[14].op_class = (((129 as i32)) as u8);
__init[14].chan_spacing = (((160 as i32)) as u16);
__init[14].offset = (((4 as i32)) as u32);
__init[14].behav_limit = (((1 as u64)) as u16);
__init[14].start_freq = (((5000 as i32)) as u32);
__init[14].channels[0] = (((36 as i32)) as u8);
__init[14].channels[1] = (((40 as i32)) as u8);
__init[14].channels[2] = (((44 as i32)) as u8);
__init[14].channels[3] = (((48 as i32)) as u8);
__init[14].channels[4] = (((52 as i32)) as u8);
__init[14].channels[5] = (((56 as i32)) as u8);
__init[14].channels[6] = (((60 as i32)) as u8);
__init[14].channels[7] = (((64 as i32)) as u8);
__init[14].channels[8] = (((100 as i32)) as u8);
__init[14].channels[9] = (((104 as i32)) as u8);
__init[14].channels[10] = (((108 as i32)) as u8);
__init[14].channels[11] = (((112 as i32)) as u8);
__init[14].channels[12] = (((116 as i32)) as u8);
__init[14].channels[13] = (((120 as i32)) as u8);
__init[14].channels[14] = (((124 as i32)) as u8);
__init[14].channels[15] = (((128 as i32)) as u8);
__init[14].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[15].op_class = (((130 as i32)) as u8);
__init[15].chan_spacing = (((80 as i32)) as u16);
__init[15].offset = (((4 as i32)) as u32);
__init[15].behav_limit = (((8 as u64)) as u16);
__init[15].start_freq = (((5000 as i32)) as u32);
__init[15].channels[0] = (((36 as i32)) as u8);
__init[15].channels[1] = (((40 as i32)) as u8);
__init[15].channels[2] = (((44 as i32)) as u8);
__init[15].channels[3] = (((48 as i32)) as u8);
__init[15].channels[4] = (((52 as i32)) as u8);
__init[15].channels[5] = (((56 as i32)) as u8);
__init[15].channels[6] = (((60 as i32)) as u8);
__init[15].channels[7] = (((64 as i32)) as u8);
__init[15].channels[8] = (((100 as i32)) as u8);
__init[15].channels[9] = (((104 as i32)) as u8);
__init[15].channels[10] = (((108 as i32)) as u8);
__init[15].channels[11] = (((112 as i32)) as u8);
__init[15].channels[12] = (((116 as i32)) as u8);
__init[15].channels[13] = (((120 as i32)) as u8);
__init[15].channels[14] = (((124 as i32)) as u8);
__init[15].channels[15] = (((128 as i32)) as u8);
__init[15].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[16].op_class = (0 as u8);
__init[16].chan_spacing = (0 as u16);
__init[16].offset = (0 as u32);
__init[16].behav_limit = (0 as u16);
__init[16].start_freq = (0 as u32);
__init[16].channels[0] = (0 as u8);
__init[16].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init } };
    pub static japan_op_class: [reg_dmn_op_class_map_t; 15] = unsafe { { let mut __init: [reg_dmn_op_class_map_t; 15] = core::mem::zeroed();
__init[0].op_class = (((1 as i32)) as u8);
__init[0].chan_spacing = (((20 as i32)) as u16);
__init[0].offset = (0 as u32);
__init[0].behav_limit = (((1 as u64)) as u16);
__init[0].start_freq = (((5000 as i32)) as u32);
__init[0].channels[0] = (((36 as i32)) as u8);
__init[0].channels[1] = (((40 as i32)) as u8);
__init[0].channels[2] = (((44 as i32)) as u8);
__init[0].channels[3] = (((48 as i32)) as u8);
__init[0].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[1].op_class = (((30 as i32)) as u8);
__init[1].chan_spacing = (((25 as i32)) as u16);
__init[1].offset = (0 as u32);
__init[1].behav_limit = (((1 as u64)) as u16);
__init[1].start_freq = (((2407 as i32)) as u32);
__init[1].channels[0] = (((1 as i32)) as u8);
__init[1].channels[1] = (((2 as i32)) as u8);
__init[1].channels[2] = (((3 as i32)) as u8);
__init[1].channels[3] = (((4 as i32)) as u8);
__init[1].channels[4] = (((5 as i32)) as u8);
__init[1].channels[5] = (((6 as i32)) as u8);
__init[1].channels[6] = (((7 as i32)) as u8);
__init[1].channels[7] = (((8 as i32)) as u8);
__init[1].channels[8] = (((9 as i32)) as u8);
__init[1].channels[9] = (((10 as i32)) as u8);
__init[1].channels[10] = (((11 as i32)) as u8);
__init[1].channels[11] = (((12 as i32)) as u8);
__init[1].channels[12] = (((13 as i32)) as u8);
__init[1].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[2].op_class = (((31 as i32)) as u8);
__init[2].chan_spacing = (((25 as i32)) as u16);
__init[2].offset = (0 as u32);
__init[2].behav_limit = (((1 as u64)) as u16);
__init[2].start_freq = (((2414 as i32)) as u32);
__init[2].channels[0] = (((14 as i32)) as u8);
__init[2].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[3].op_class = (((32 as i32)) as u8);
__init[3].chan_spacing = (((20 as i32)) as u16);
__init[3].offset = (0 as u32);
__init[3].behav_limit = (((1 as u64)) as u16);
__init[3].start_freq = (((5000 as i32)) as u32);
__init[3].channels[0] = (((52 as i32)) as u8);
__init[3].channels[1] = (((56 as i32)) as u8);
__init[3].channels[2] = (((60 as i32)) as u8);
__init[3].channels[3] = (((64 as i32)) as u8);
__init[3].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[4].op_class = (((34 as i32)) as u8);
__init[4].chan_spacing = (((20 as i32)) as u16);
__init[4].offset = (0 as u32);
__init[4].behav_limit = (((1 as u64)) as u16);
__init[4].start_freq = (((5000 as i32)) as u32);
__init[4].channels[0] = (((100 as i32)) as u8);
__init[4].channels[1] = (((104 as i32)) as u8);
__init[4].channels[2] = (((108 as i32)) as u8);
__init[4].channels[3] = (((112 as i32)) as u8);
__init[4].channels[4] = (((116 as i32)) as u8);
__init[4].channels[5] = (((120 as i32)) as u8);
__init[4].channels[6] = (((124 as i32)) as u8);
__init[4].channels[7] = (((128 as i32)) as u8);
__init[4].channels[8] = (((132 as i32)) as u8);
__init[4].channels[9] = (((136 as i32)) as u8);
__init[4].channels[10] = (((140 as i32)) as u8);
__init[4].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[5].op_class = (((36 as i32)) as u8);
__init[5].chan_spacing = (((40 as i32)) as u16);
__init[5].offset = (((1 as i32)) as u32);
__init[5].behav_limit = (((2 as u64)) as u16);
__init[5].start_freq = (((5000 as i32)) as u32);
__init[5].channels[0] = (((36 as i32)) as u8);
__init[5].channels[1] = (((44 as i32)) as u8);
__init[5].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[6].op_class = (((37 as i32)) as u8);
__init[6].chan_spacing = (((40 as i32)) as u16);
__init[6].offset = (((1 as i32)) as u32);
__init[6].behav_limit = (((2 as u64)) as u16);
__init[6].start_freq = (((5000 as i32)) as u32);
__init[6].channels[0] = (((52 as i32)) as u8);
__init[6].channels[1] = (((60 as i32)) as u8);
__init[6].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[7].op_class = (((39 as i32)) as u8);
__init[7].chan_spacing = (((40 as i32)) as u16);
__init[7].offset = (((1 as i32)) as u32);
__init[7].behav_limit = (((2 as u64)) as u16);
__init[7].start_freq = (((5000 as i32)) as u32);
__init[7].channels[0] = (((100 as i32)) as u8);
__init[7].channels[1] = (((108 as i32)) as u8);
__init[7].channels[2] = (((116 as i32)) as u8);
__init[7].channels[3] = (((124 as i32)) as u8);
__init[7].channels[4] = (((132 as i32)) as u8);
__init[7].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[8].op_class = (((41 as i32)) as u8);
__init[8].chan_spacing = (((40 as i32)) as u16);
__init[8].offset = (((3 as i32)) as u32);
__init[8].behav_limit = (((4 as u64)) as u16);
__init[8].start_freq = (((5000 as i32)) as u32);
__init[8].channels[0] = (((40 as i32)) as u8);
__init[8].channels[1] = (((48 as i32)) as u8);
__init[8].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[9].op_class = (((42 as i32)) as u8);
__init[9].chan_spacing = (((40 as i32)) as u16);
__init[9].offset = (((3 as i32)) as u32);
__init[9].behav_limit = (((4 as u64)) as u16);
__init[9].start_freq = (((5000 as i32)) as u32);
__init[9].channels[0] = (((56 as i32)) as u8);
__init[9].channels[1] = (((64 as i32)) as u8);
__init[9].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[10].op_class = (((44 as i32)) as u8);
__init[10].chan_spacing = (((40 as i32)) as u16);
__init[10].offset = (((3 as i32)) as u32);
__init[10].behav_limit = (((4 as u64)) as u16);
__init[10].start_freq = (((5000 as i32)) as u32);
__init[10].channels[0] = (((104 as i32)) as u8);
__init[10].channels[1] = (((112 as i32)) as u8);
__init[10].channels[2] = (((120 as i32)) as u8);
__init[10].channels[3] = (((128 as i32)) as u8);
__init[10].channels[4] = (((136 as i32)) as u8);
__init[10].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[11].op_class = (((128 as i32)) as u8);
__init[11].chan_spacing = (((80 as i32)) as u16);
__init[11].offset = (((4 as i32)) as u32);
__init[11].behav_limit = (((1 as u64)) as u16);
__init[11].start_freq = (((5000 as i32)) as u32);
__init[11].channels[0] = (((36 as i32)) as u8);
__init[11].channels[1] = (((40 as i32)) as u8);
__init[11].channels[2] = (((44 as i32)) as u8);
__init[11].channels[3] = (((48 as i32)) as u8);
__init[11].channels[4] = (((52 as i32)) as u8);
__init[11].channels[5] = (((56 as i32)) as u8);
__init[11].channels[6] = (((60 as i32)) as u8);
__init[11].channels[7] = (((64 as i32)) as u8);
__init[11].channels[8] = (((100 as i32)) as u8);
__init[11].channels[9] = (((104 as i32)) as u8);
__init[11].channels[10] = (((108 as i32)) as u8);
__init[11].channels[11] = (((112 as i32)) as u8);
__init[11].channels[12] = (((116 as i32)) as u8);
__init[11].channels[13] = (((120 as i32)) as u8);
__init[11].channels[14] = (((124 as i32)) as u8);
__init[11].channels[15] = (((128 as i32)) as u8);
__init[11].channels[16] = (((132 as i32)) as u8);
__init[11].channels[17] = (((136 as i32)) as u8);
__init[11].channels[18] = (((140 as i32)) as u8);
__init[11].channels[19] = (((144 as i32)) as u8);
__init[11].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[12].op_class = (((129 as i32)) as u8);
__init[12].chan_spacing = (((160 as i32)) as u16);
__init[12].offset = (((4 as i32)) as u32);
__init[12].behav_limit = (((1 as u64)) as u16);
__init[12].start_freq = (((5000 as i32)) as u32);
__init[12].channels[0] = (((36 as i32)) as u8);
__init[12].channels[1] = (((40 as i32)) as u8);
__init[12].channels[2] = (((44 as i32)) as u8);
__init[12].channels[3] = (((48 as i32)) as u8);
__init[12].channels[4] = (((52 as i32)) as u8);
__init[12].channels[5] = (((56 as i32)) as u8);
__init[12].channels[6] = (((60 as i32)) as u8);
__init[12].channels[7] = (((64 as i32)) as u8);
__init[12].channels[8] = (((100 as i32)) as u8);
__init[12].channels[9] = (((104 as i32)) as u8);
__init[12].channels[10] = (((108 as i32)) as u8);
__init[12].channels[11] = (((112 as i32)) as u8);
__init[12].channels[12] = (((116 as i32)) as u8);
__init[12].channels[13] = (((120 as i32)) as u8);
__init[12].channels[14] = (((124 as i32)) as u8);
__init[12].channels[15] = (((128 as i32)) as u8);
__init[12].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[13].op_class = (((130 as i32)) as u8);
__init[13].chan_spacing = (((80 as i32)) as u16);
__init[13].offset = (((4 as i32)) as u32);
__init[13].behav_limit = (((8 as u64)) as u16);
__init[13].start_freq = (((5000 as i32)) as u32);
__init[13].channels[0] = (((36 as i32)) as u8);
__init[13].channels[1] = (((40 as i32)) as u8);
__init[13].channels[2] = (((44 as i32)) as u8);
__init[13].channels[3] = (((48 as i32)) as u8);
__init[13].channels[4] = (((52 as i32)) as u8);
__init[13].channels[5] = (((56 as i32)) as u8);
__init[13].channels[6] = (((60 as i32)) as u8);
__init[13].channels[7] = (((64 as i32)) as u8);
__init[13].channels[8] = (((100 as i32)) as u8);
__init[13].channels[9] = (((104 as i32)) as u8);
__init[13].channels[10] = (((108 as i32)) as u8);
__init[13].channels[11] = (((112 as i32)) as u8);
__init[13].channels[12] = (((116 as i32)) as u8);
__init[13].channels[13] = (((120 as i32)) as u8);
__init[13].channels[14] = (((124 as i32)) as u8);
__init[13].channels[15] = (((128 as i32)) as u8);
__init[13].channels[16] = (((132 as i32)) as u8);
__init[13].channels[17] = (((136 as i32)) as u8);
__init[13].channels[18] = (((140 as i32)) as u8);
__init[13].channels[19] = (((144 as i32)) as u8);
__init[13].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[14].op_class = (0 as u8);
__init[14].chan_spacing = (0 as u16);
__init[14].offset = (0 as u32);
__init[14].behav_limit = (0 as u16);
__init[14].start_freq = (0 as u32);
__init[14].channels[0] = (0 as u8);
__init[14].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init } };
    pub static china_op_class: [reg_dmn_op_class_map_t; 14] = unsafe { { let mut __init: [reg_dmn_op_class_map_t; 14] = core::mem::zeroed();
__init[0].op_class = (((7 as i32)) as u8);
__init[0].chan_spacing = (((25 as i32)) as u16);
__init[0].offset = (0 as u32);
__init[0].behav_limit = (((1 as u64)) as u16);
__init[0].start_freq = (((2407 as i32)) as u32);
__init[0].channels[0] = (((1 as i32)) as u8);
__init[0].channels[1] = (((2 as i32)) as u8);
__init[0].channels[2] = (((3 as i32)) as u8);
__init[0].channels[3] = (((4 as i32)) as u8);
__init[0].channels[4] = (((5 as i32)) as u8);
__init[0].channels[5] = (((6 as i32)) as u8);
__init[0].channels[6] = (((7 as i32)) as u8);
__init[0].channels[7] = (((8 as i32)) as u8);
__init[0].channels[8] = (((9 as i32)) as u8);
__init[0].channels[9] = (((10 as i32)) as u8);
__init[0].channels[10] = (((11 as i32)) as u8);
__init[0].channels[11] = (((12 as i32)) as u8);
__init[0].channels[12] = (((13 as i32)) as u8);
__init[0].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[1].op_class = (((8 as i32)) as u8);
__init[1].chan_spacing = (((40 as i32)) as u16);
__init[1].offset = (((1 as i32)) as u32);
__init[1].behav_limit = (((2 as u64)) as u16);
__init[1].start_freq = (((2407 as i32)) as u32);
__init[1].channels[0] = (((1 as i32)) as u8);
__init[1].channels[1] = (((2 as i32)) as u8);
__init[1].channels[2] = (((3 as i32)) as u8);
__init[1].channels[3] = (((4 as i32)) as u8);
__init[1].channels[4] = (((5 as i32)) as u8);
__init[1].channels[5] = (((6 as i32)) as u8);
__init[1].channels[6] = (((7 as i32)) as u8);
__init[1].channels[7] = (((8 as i32)) as u8);
__init[1].channels[8] = (((9 as i32)) as u8);
__init[1].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[2].op_class = (((9 as i32)) as u8);
__init[2].chan_spacing = (((40 as i32)) as u16);
__init[2].offset = (((3 as i32)) as u32);
__init[2].behav_limit = (((4 as u64)) as u16);
__init[2].start_freq = (((2407 as i32)) as u32);
__init[2].channels[0] = (((5 as i32)) as u8);
__init[2].channels[1] = (((6 as i32)) as u8);
__init[2].channels[2] = (((7 as i32)) as u8);
__init[2].channels[3] = (((8 as i32)) as u8);
__init[2].channels[4] = (((9 as i32)) as u8);
__init[2].channels[5] = (((10 as i32)) as u8);
__init[2].channels[6] = (((11 as i32)) as u8);
__init[2].channels[7] = (((12 as i32)) as u8);
__init[2].channels[8] = (((13 as i32)) as u8);
__init[2].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[3].op_class = (((1 as i32)) as u8);
__init[3].chan_spacing = (((20 as i32)) as u16);
__init[3].offset = (0 as u32);
__init[3].behav_limit = (((1 as u64)) as u16);
__init[3].start_freq = (((5000 as i32)) as u32);
__init[3].channels[0] = (((36 as i32)) as u8);
__init[3].channels[1] = (((40 as i32)) as u8);
__init[3].channels[2] = (((44 as i32)) as u8);
__init[3].channels[3] = (((48 as i32)) as u8);
__init[3].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[4].op_class = (((4 as i32)) as u8);
__init[4].chan_spacing = (((40 as i32)) as u16);
__init[4].offset = (((1 as i32)) as u32);
__init[4].behav_limit = (((2 as u64)) as u16);
__init[4].start_freq = (((5000 as i32)) as u32);
__init[4].channels[0] = (((36 as i32)) as u8);
__init[4].channels[1] = (((44 as i32)) as u8);
__init[4].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[5].op_class = (((117 as i32)) as u8);
__init[5].chan_spacing = (((40 as i32)) as u16);
__init[5].offset = (((3 as i32)) as u32);
__init[5].behav_limit = (((4 as u64)) as u16);
__init[5].start_freq = (((5000 as i32)) as u32);
__init[5].channels[0] = (((40 as i32)) as u8);
__init[5].channels[1] = (((48 as i32)) as u8);
__init[5].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[6].op_class = (((2 as i32)) as u8);
__init[6].chan_spacing = (((20 as i32)) as u16);
__init[6].offset = (0 as u32);
__init[6].behav_limit = (((1 as u64)) as u16);
__init[6].start_freq = (((5000 as i32)) as u32);
__init[6].channels[0] = (((52 as i32)) as u8);
__init[6].channels[1] = (((56 as i32)) as u8);
__init[6].channels[2] = (((60 as i32)) as u8);
__init[6].channels[3] = (((64 as i32)) as u8);
__init[6].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[7].op_class = (((5 as i32)) as u8);
__init[7].chan_spacing = (((40 as i32)) as u16);
__init[7].offset = (((1 as i32)) as u32);
__init[7].behav_limit = (((2 as u64)) as u16);
__init[7].start_freq = (((5000 as i32)) as u32);
__init[7].channels[0] = (((52 as i32)) as u8);
__init[7].channels[1] = (((60 as i32)) as u8);
__init[7].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[8].op_class = (((3 as i32)) as u8);
__init[8].chan_spacing = (((20 as i32)) as u16);
__init[8].offset = (0 as u32);
__init[8].behav_limit = (((1 as u64)) as u16);
__init[8].start_freq = (((5000 as i32)) as u32);
__init[8].channels[0] = (((149 as i32)) as u8);
__init[8].channels[1] = (((153 as i32)) as u8);
__init[8].channels[2] = (((157 as i32)) as u8);
__init[8].channels[3] = (((161 as i32)) as u8);
__init[8].channels[4] = (((165 as i32)) as u8);
__init[8].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[9].op_class = (((6 as i32)) as u8);
__init[9].chan_spacing = (((40 as i32)) as u16);
__init[9].offset = (((1 as i32)) as u32);
__init[9].behav_limit = (((2 as u64)) as u16);
__init[9].start_freq = (((5000 as i32)) as u32);
__init[9].channels[0] = (((149 as i32)) as u8);
__init[9].channels[1] = (((157 as i32)) as u8);
__init[9].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[10].op_class = (((128 as i32)) as u8);
__init[10].chan_spacing = (((80 as i32)) as u16);
__init[10].offset = (((4 as i32)) as u32);
__init[10].behav_limit = (((1 as u64)) as u16);
__init[10].start_freq = (((5000 as i32)) as u32);
__init[10].channels[0] = (((36 as i32)) as u8);
__init[10].channels[1] = (((40 as i32)) as u8);
__init[10].channels[2] = (((44 as i32)) as u8);
__init[10].channels[3] = (((48 as i32)) as u8);
__init[10].channels[4] = (((52 as i32)) as u8);
__init[10].channels[5] = (((56 as i32)) as u8);
__init[10].channels[6] = (((60 as i32)) as u8);
__init[10].channels[7] = (((64 as i32)) as u8);
__init[10].channels[8] = (((149 as i32)) as u8);
__init[10].channels[9] = (((153 as i32)) as u8);
__init[10].channels[10] = (((157 as i32)) as u8);
__init[10].channels[11] = (((161 as i32)) as u8);
__init[10].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[11].op_class = (((129 as i32)) as u8);
__init[11].chan_spacing = (((160 as i32)) as u16);
__init[11].offset = (((4 as i32)) as u32);
__init[11].behav_limit = (((1 as u64)) as u16);
__init[11].start_freq = (((5000 as i32)) as u32);
__init[11].channels[0] = (((36 as i32)) as u8);
__init[11].channels[1] = (((40 as i32)) as u8);
__init[11].channels[2] = (((44 as i32)) as u8);
__init[11].channels[3] = (((48 as i32)) as u8);
__init[11].channels[4] = (((52 as i32)) as u8);
__init[11].channels[5] = (((56 as i32)) as u8);
__init[11].channels[6] = (((60 as i32)) as u8);
__init[11].channels[7] = (((64 as i32)) as u8);
__init[11].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[12].op_class = (((130 as i32)) as u8);
__init[12].chan_spacing = (((80 as i32)) as u16);
__init[12].offset = (((4 as i32)) as u32);
__init[12].behav_limit = (((8 as u64)) as u16);
__init[12].start_freq = (((5000 as i32)) as u32);
__init[12].channels[0] = (((36 as i32)) as u8);
__init[12].channels[1] = (((40 as i32)) as u8);
__init[12].channels[2] = (((44 as i32)) as u8);
__init[12].channels[3] = (((48 as i32)) as u8);
__init[12].channels[4] = (((52 as i32)) as u8);
__init[12].channels[5] = (((56 as i32)) as u8);
__init[12].channels[6] = (((60 as i32)) as u8);
__init[12].channels[7] = (((64 as i32)) as u8);
__init[12].channels[8] = (((149 as i32)) as u8);
__init[12].channels[9] = (((153 as i32)) as u8);
__init[12].channels[10] = (((157 as i32)) as u8);
__init[12].channels[11] = (((161 as i32)) as u8);
__init[12].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init[13].op_class = (0 as u8);
__init[13].chan_spacing = (0 as u16);
__init[13].offset = (0 as u32);
__init[13].behav_limit = (0 as u16);
__init[13].start_freq = (0 as u32);
__init[13].channels[0] = (0 as u8);
__init[13].p_cfi_lst_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *const c_freq_lst);
__init } };
}
use __globals::reg_dmn_curr_supp_opp_classes;
use __globals::opcls_131_cfis_arr;
use __globals::opcls_132_cfis_arr;
use __globals::opcls_133_cfis_arr;
use __globals::opcls_134_cfis_arr;
use __globals::opcls_135_cfis_arr;
use __globals::opcls_136_cfis_arr;
use __globals::opcls_137_cfis_arr;
use __globals::opcls_131_cfis_lst;
use __globals::opcls_132_cfis_lst;
use __globals::opcls_133_cfis_lst;
use __globals::opcls_134_cfis_lst;
use __globals::opcls_135_cfis_lst;
use __globals::opcls_136_cfis_lst;
use __globals::opcls_137_cfis_lst;
use __globals::global_op_class;
use __globals::us_op_class;
use __globals::euro_op_class;
use __globals::japan_op_class;
use __globals::china_op_class;

// source line 522
unsafe extern "C" fn reg_get_class_from_country(mut country: *const u8) -> *const reg_dmn_op_class_map_t {
    let mut class: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    if (!(!(country).is_null())) {
        return (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    }
    __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Country %c%c 0x%x\0".as_ptr()) as *const u8), (((*(country).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(country).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(country).wrapping_offset(((2 as i32)) as isize))) as i32));
    match (((((*(country).wrapping_offset(((2 as i32)) as isize))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            class = (((&raw const (us_op_class))) as *const reg_dmn_op_class_map_t);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            class = (((&raw const (euro_op_class))) as *const reg_dmn_op_class_map_t);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            class = (((&raw const (japan_op_class))) as *const reg_dmn_op_class_map_t);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            class = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            class = (((&raw const (china_op_class))) as *const reg_dmn_op_class_map_t);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if (!((qdf_mem_cmp(((country) as *const core::ffi::c_void), ((b"US\0".as_ptr()) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
                class = (((&raw const (us_op_class))) as *const reg_dmn_op_class_map_t);
            } else {
                if (!((qdf_mem_cmp(((country) as *const core::ffi::c_void), ((b"EU\0".as_ptr()) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
                    class = (((&raw const (euro_op_class))) as *const reg_dmn_op_class_map_t);
                } else {
                    if (!((qdf_mem_cmp(((country) as *const core::ffi::c_void), ((b"JP\0".as_ptr()) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
                        class = (((&raw const (japan_op_class))) as *const reg_dmn_op_class_map_t);
                    } else {
                        if (!((qdf_mem_cmp(((country) as *const core::ffi::c_void), ((b"CN\0".as_ptr()) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
                            class = (((&raw const (china_op_class))) as *const reg_dmn_op_class_map_t);
                        } else {
                            class = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
                        }
                    }
                }
            }
        },
    }
    return class;
}

// source line 975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmn_get_chanwidth_from_opclass(mut country: *mut u8, mut channel: u8, mut opclass: u8) -> u16 {
    let mut class: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut i: u16 = 0 as u16;
    class = reg_get_class_from_country(((country) as *const u8));
    '__kf_loop_1: while ((*(class)).op_class) != 0 {
        if ((((opclass) as i32)) == ((((*(class)).op_class) as i32))) {
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(class)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    if ((((channel) as i32)) == ((((*((((&raw const (*(class)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32))) {
                        return (*(class)).chan_spacing;
                    }
                }
            }
        }
        { let __old = class; let __nv = (__old).wrapping_offset(1); class = __nv; __old };
    }
    return (0 as u16);
}

// source line 997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmn_get_chanwidth_from_opclass_auto(mut country: *mut u8, mut channel: u8, mut opclass: u8) -> u16 {
    let mut ret: u16 = 0 as u16;
    let mut global_country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    ret = reg_dmn_get_chanwidth_from_opclass(country, channel, opclass);
    if (!((ret) != 0)) {
        (*((((&raw mut (global_country))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((4 as i32)) as u8);
        ret = reg_dmn_get_chanwidth_from_opclass((((&raw mut (global_country))) as *mut u8), channel, opclass);
    }
    return ret;
}

// source line 1015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmn_get_opclass_from_channel(mut country: *mut u8, mut channel: u8, mut offset: u8) -> u16 {
    let mut class: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut i: u16 = (0 as u16);
    class = reg_get_class_from_country(((country) as *const u8));
    '__kf_loop_1: while ((!(class).is_null()) && (((((*(class)).op_class) as i32)) != 0)) {
        if ((((((offset) as u32)) == ((*(class)).offset))) || (((((offset) as i32)) == ((5 as i32))))) {
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(class)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    if ((((channel) as i32)) == ((((*((((&raw const (*(class)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32))) {
                        return (((*(class)).op_class) as u16);
                    }
                }
            }
        }
        { let __old = class; let __nv = (__old).wrapping_offset(1); class = __nv; __old };
    }
    return (0 as u16);
}

// source line 1036
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmn_get_opclass_from_freq_width(mut country: *mut u8, mut freq: u32, mut ch_width: u16, mut behav_limit: u16) -> u8 {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut i: u16 = (0 as u16);
    op_class_tbl = reg_get_class_from_country(((country) as *const u8));
    '__kf_loop_1: while ((!(op_class_tbl).is_null()) && (((((*(op_class_tbl)).op_class) as i32)) != 0)) {
        if (((((*(op_class_tbl)).chan_spacing) as i32)) == (((ch_width) as i32))) {
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    if (((((((*(op_class_tbl)).start_freq).wrapping_add((((((5 as i32)).wrapping_mul((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)))) as u32)))) == (freq))) && ((((((behav_limit) as i32)) & ((((*(op_class_tbl)).behav_limit) as i32)))) != 0)) {
                        return (*(op_class_tbl)).op_class;
                    }
                }
            }
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    return (0 as u8);
}

// source line 1065
unsafe extern "C" fn reg_get_band_cap_from_chan_set(mut op_class_tbl: *const reg_dmn_op_class_map_t, mut supported_band: *mut u8) {
    let mut chan_freq: u32 = (((*(op_class_tbl)).start_freq).wrapping_add((((((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((5 as i32)))) as u32)));
    if reg_is_24ghz_ch_freq(chan_freq) {
        { let __lp = (supported_band) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u8))); *__lp = __nv; __nv };
    } else {
        if reg_is_5ghz_ch_freq(chan_freq) {
            { let __lp = (supported_band) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u8))); *__lp = __nv; __nv };
        } else {
            if reg_is_6ghz_chan_freq(((chan_freq) as u16)) {
                { let __lp = (supported_band) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u8))); *__lp = __nv; __nv };
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown band\0".as_ptr()) as *const u8), ((b"reg_get_band_cap_from_chan_set\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            }
        }
    }
}

// source line 1083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_band_cap_from_op_class(mut country: *const u8, mut num_of_opclass: u8, mut opclass: *const u8) -> u8 {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut supported_band: u8 = (0 as u8);
    let mut opclassidx: u8 = 0 as u8;
    op_class_tbl = reg_get_class_from_country(country);
    '__kf_loop_1: while ((!(op_class_tbl).is_null()) && (((((*(op_class_tbl)).op_class) as i32)) != 0)) {
        {
            opclassidx = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = opclassidx; let __nv = (__old).wrapping_add(1); opclassidx = __nv; __old }; }
                if !(((((opclassidx) as i32)) < (((num_of_opclass) as i32)))) { break '__kf_loop_2; }
                if (((((*(op_class_tbl)).op_class) as i32)) == ((((*(opclass).wrapping_offset((opclassidx) as isize))) as i32))) {
                    reg_get_band_cap_from_chan_set(op_class_tbl, (((&raw mut (supported_band))) as *mut u8));
                }
            }
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    if (!((supported_band) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: None of the operating classes is found\0".as_ptr()) as *const u8), ((b"reg_get_band_cap_from_op_class\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return supported_band;
}

// source line 1109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmn_print_channels_in_opclass(mut country: *mut u8, mut op_class: u8) {
    let mut class: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut i: u16 = (0 as u16);
    class = reg_get_class_from_country(((country) as *const u8));
    if (!(!(class).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: class is NULL\0".as_ptr()) as *const u8), ((b"reg_dmn_print_channels_in_opclass\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while ((*(class)).op_class) != 0 {
        if (((((*(class)).op_class) as i32)) == (((op_class) as i32))) {
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(class)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    __qdf_trace_noop((((81 as i32)) as u32), ((b"Valid channel(%d) in requested RC(%d)\0".as_ptr()) as *const u8), (((*((((&raw const (*(class)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32), ((op_class) as i32));
                }
            }
            break '__kf_loop_1;
        }
        { let __old = class; let __nv = (__old).wrapping_offset(1); class = __nv; __old };
    }
    if (!(((*(class)).op_class) != 0)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid requested RC (%d)\0".as_ptr()) as *const u8), ((op_class) as i32));
    }
}

// source line 1138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmn_set_curr_opclasses(mut num_classes: u8, mut class: *mut u8) -> u16 {
    let mut i: u8 = 0 as u8;
    if ((((num_classes) as i32)) > ((32 as i32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid num classes %d\0".as_ptr()) as *const u8), ((b"reg_dmn_set_curr_opclasses\0".as_ptr()) as *const u8), ((num_classes) as i32));
        return (0 as u16);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_classes) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (reg_dmn_curr_supp_opp_classes).classes)) as *mut u8)).wrapping_offset((i) as isize)) = (*(class).wrapping_offset((i) as isize));
        }
    }
    (reg_dmn_curr_supp_opp_classes).num_classes = num_classes;
    return (0 as u16);
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_dmn_get_curr_opclasses(mut num_classes: *mut u8, mut class: *mut u8) -> u16 {
    let mut i: u8 = 0 as u8;
    if (((!(!(num_classes).is_null()))) || ((!(!(class).is_null())))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: either num_classes or class is null\0".as_ptr()) as *const u8), ((b"reg_dmn_get_curr_opclasses\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((reg_dmn_curr_supp_opp_classes).num_classes) as i32)))) { break '__kf_loop_1; }
            (*(class).wrapping_offset((i) as isize)) = (*((((&raw mut (reg_dmn_curr_supp_opp_classes).classes)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    (*(num_classes)) = (reg_dmn_curr_supp_opp_classes).num_classes;
    return (0 as u16);
}

// source line 1187
unsafe extern "C" fn reg_find_opclass_absent_in_ctry_opclss_tables(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut chan_width: u16, mut global_tbl_lookup: bool, mut behav_limit: u16, mut op_class: *mut u8, mut chan_num: *mut u8) {
    if (((!(global_tbl_lookup))) && ((!(((*(op_class))) != 0)))) {
        global_tbl_lookup = ((1 as i32)) != 0;
        reg_freq_width_to_chan_op_class(pdev, freq, chan_width, global_tbl_lookup, behav_limit, op_class, chan_num);
    }
}

// source line 1207
unsafe extern "C" fn reg_is_country_opclass_global(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut opclass_tbl_idx: u8 = 0 as u8;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_is_country_opclass_global\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if (!(!(reg_tx_ops).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_tx_ops is NULL\0".as_ptr()) as *const u8), ((b"reg_is_country_opclass_global\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((*(reg_tx_ops)).get_opclass_tbl_idx).is_some() {
        (((*(reg_tx_ops)).get_opclass_tbl_idx).unwrap_unchecked())(pdev, (((&raw mut (opclass_tbl_idx))) as *mut u8));
        if ((((opclass_tbl_idx) as i32)) == ((4 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_freq_width_to_chan_op_class_auto(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut chan_width: u16, mut global_tbl_lookup: bool, mut behav_limit: u16, mut op_class: *mut u8, mut chan_num: *mut u8) {
    if ((reg_freq_to_band(freq)) == ((((2 as i32)) as u32))) {
        global_tbl_lookup = ((1 as i32)) != 0;
        if ((((chan_width) as i32)) == ((40 as i32))) {
            behav_limit = (((1 as u64)) as u16);
        }
    } else {
        if reg_is_5dot9_ghz_freq(pdev, freq) {
            global_tbl_lookup = ((1 as i32)) != 0;
        } else {
            global_tbl_lookup = reg_is_country_opclass_global(pdev);
        }
    }
    (*(op_class)) = (0 as u8);
    reg_freq_width_to_chan_op_class(pdev, freq, chan_width, global_tbl_lookup, behav_limit, op_class, chan_num);
    reg_find_opclass_absent_in_ctry_opclss_tables(pdev, freq, chan_width, global_tbl_lookup, behav_limit, op_class, chan_num);
}

// source line 1268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_freq_width_to_chan_op_class(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut chan_width: u16, mut global_tbl_lookup: bool, mut behav_limit: u16, mut op_class: *mut u8, mut chan_num: *mut u8) {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut chan_enum: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chan enum %d\0".as_ptr()) as *const u8), ((b"reg_freq_width_to_chan_op_class\0".as_ptr()) as *const u8), chan_enum);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if global_tbl_lookup {
        op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        if ((channel_map) == ((((&raw const (channel_map_us))) as *const chan_map))) {
            op_class_tbl = (((&raw const (us_op_class))) as *const reg_dmn_op_class_map_t);
        } else {
            if ((channel_map) == ((((&raw const (channel_map_eu))) as *const chan_map))) {
                op_class_tbl = (((&raw const (euro_op_class))) as *const reg_dmn_op_class_map_t);
            } else {
                if ((channel_map) == ((((&raw const (channel_map_china))) as *const chan_map))) {
                    op_class_tbl = (((&raw const (china_op_class))) as *const reg_dmn_op_class_map_t);
                } else {
                    if ((channel_map) == ((((&raw const (channel_map_jp))) as *const chan_map))) {
                        op_class_tbl = (((&raw const (japan_op_class))) as *const reg_dmn_op_class_map_t);
                    } else {
                        op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
                    }
                }
            }
        }
    }
    '__kf_loop_1: while ((*(op_class_tbl)).op_class) != 0 {
        if (((((*(op_class_tbl)).chan_spacing) as i32)) >= (((chan_width) as i32))) {
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    if (((((((*(op_class_tbl)).start_freq).wrapping_add((((((5 as i32)).wrapping_mul((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)))) as u32)))) == (freq))) && ((((((((behav_limit) as i32)) & ((((*(op_class_tbl)).behav_limit) as i32)))) != 0) || (((((behav_limit) as u64)) == ((1 as u64))))))) {
                        (*(chan_num)) = (*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize));
                        (*(op_class)) = (*(op_class_tbl)).op_class;
                        return;
                    }
                }
            }
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no op class for frequency %d\0".as_ptr()) as *const u8), ((b"reg_freq_width_to_chan_op_class\0".as_ptr()) as *const u8), freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
}

// source line 1323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_freq_to_chan_op_class(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut global_tbl_lookup: bool, mut behav_limit: u16, mut op_class: *mut u8, mut chan_num: *mut u8) {
    let mut chan_enum: u32 = 0 as u32;
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pdev reg obj\0".as_ptr()) as *const u8), ((b"reg_freq_to_chan_op_class\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chan enum %d\0".as_ptr()) as *const u8), ((b"reg_freq_to_chan_op_class\0".as_ptr()) as *const u8), chan_enum);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    (chan_params).ch_width = (((9 as i32)) as u32);
    reg_set_channel_params_for_pwrmode(pdev, freq, (0 as u32), (((&raw mut (chan_params))) as *mut ch_params), (0 as i32), ((1 as i32)) != 0);
    reg_freq_width_to_chan_op_class(pdev, freq, reg_get_bw_value((chan_params).ch_width), global_tbl_lookup, behav_limit, op_class, chan_num);
}

// source line 1365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_freq_in_country_opclass(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8, mut op_class: u8, mut chan_freq: u32) -> bool {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut i: u8 = 0 as u8;
    op_class_tbl = reg_get_class_from_country(((country) as *const u8));
    '__kf_loop_1: while ((!(op_class_tbl).is_null()) && (((((*(op_class_tbl)).op_class) as i32)) != 0)) {
        if (((((*(op_class_tbl)).op_class) as i32)) == (((op_class) as i32))) {
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    if (((((((((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)).wrapping_mul((5 as i32)))) as u32)).wrapping_add((*(op_class_tbl)).start_freq))) == (chan_freq)) {
                        return ((1 as i32)) != 0;
                    }
                }
            }
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    return ((0 as i32)) != 0;
}

// source line 1392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_op_class_width(mut pdev: *mut wlan_objmgr_pdev, mut op_class: u8, mut global_tbl_lookup: bool) -> u16 {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    if global_tbl_lookup {
        op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        if ((channel_map) == ((((&raw const (channel_map_us))) as *const chan_map))) {
            op_class_tbl = (((&raw const (us_op_class))) as *const reg_dmn_op_class_map_t);
        } else {
            if ((channel_map) == ((((&raw const (channel_map_eu))) as *const chan_map))) {
                op_class_tbl = (((&raw const (euro_op_class))) as *const reg_dmn_op_class_map_t);
            } else {
                if ((channel_map) == ((((&raw const (channel_map_china))) as *const chan_map))) {
                    op_class_tbl = (((&raw const (china_op_class))) as *const reg_dmn_op_class_map_t);
                } else {
                    if ((channel_map) == ((((&raw const (channel_map_jp))) as *const chan_map))) {
                        op_class_tbl = (((&raw const (japan_op_class))) as *const reg_dmn_op_class_map_t);
                    } else {
                        op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
                    }
                }
            }
        }
    }
    '__kf_loop_1: while ((*(op_class_tbl)).op_class) != 0 {
        if (((((*(op_class_tbl)).op_class) as i32)) == (((op_class) as i32))) {
            return (*(op_class_tbl)).chan_spacing;
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    return (0 as u16);
}

// source line 1422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_chan_opclass_to_freq(mut chan: u8, mut op_class: u8, mut global_tbl_lookup: bool) -> u16 {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut i: u8 = (0 as u8);
    if global_tbl_lookup {
        op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        if ((channel_map) == ((((&raw const (channel_map_global))) as *const chan_map))) {
            op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
        } else {
            if ((channel_map) == ((((&raw const (channel_map_us))) as *const chan_map))) {
                op_class_tbl = (((&raw const (us_op_class))) as *const reg_dmn_op_class_map_t);
            } else {
                if ((channel_map) == ((((&raw const (channel_map_eu))) as *const chan_map))) {
                    op_class_tbl = (((&raw const (euro_op_class))) as *const reg_dmn_op_class_map_t);
                } else {
                    if ((channel_map) == ((((&raw const (channel_map_china))) as *const chan_map))) {
                        op_class_tbl = (((&raw const (china_op_class))) as *const reg_dmn_op_class_map_t);
                    } else {
                        if ((channel_map) == ((((&raw const (channel_map_jp))) as *const chan_map))) {
                            op_class_tbl = (((&raw const (japan_op_class))) as *const reg_dmn_op_class_map_t);
                        } else {
                            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel map\0".as_ptr()) as *const u8), ((b"reg_chan_opclass_to_freq\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                            return (0 as u16);
                        }
                    }
                }
            }
        }
    }
    '__kf_loop_1: while ((*(op_class_tbl)).op_class) != 0 {
        if (((((*(op_class_tbl)).op_class) as i32)) == (((op_class) as i32))) {
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    if (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) == (((chan) as i32))) {
                        chan = (*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize));
                        return (((((*(op_class_tbl)).start_freq).wrapping_add(((((((chan) as i32)).wrapping_mul((5 as i32)))) as u32)))) as u16);
                    }
                }
            }
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel not found\0".as_ptr()) as *const u8), ((b"reg_chan_opclass_to_freq\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (0 as u16);
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    return (0 as u16);
}

// source line 1466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_chan_opclass_to_freq_auto(mut chan: u8, mut op_class: u8, mut global_tbl_lookup: bool) -> u32 {
    if ((((((op_class) as i32)) >= ((131 as i32)))) && (((((op_class) as i32)) <= ((137 as i32))))) {
        global_tbl_lookup = ((1 as i32)) != 0;
    } else {
        let mut freq: u32 = ((reg_chan_opclass_to_freq(chan, op_class, global_tbl_lookup)) as u32);
        if (freq) != 0 {
            return freq;
        }
        global_tbl_lookup = ((1 as i32)) != 0;
    }
    return ((reg_chan_opclass_to_freq(chan, op_class, global_tbl_lookup)) as u32);
}

// source line 1485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_country_chan_opclass_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8, mut chan: u8, mut op_class: u8, mut strict: bool) -> u32 {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut op_class_tbl_org: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut i: u16 = 0 as u16;
    if reg_is_6ghz_op_class(pdev, op_class) {
        op_class_tbl_org = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        op_class_tbl_org = reg_get_class_from_country(((country) as *const u8));
    }
    op_class_tbl = op_class_tbl_org;
    '__kf_loop_1: while ((!(op_class_tbl).is_null()) && (((((*(op_class_tbl)).op_class) as i32)) != 0)) {
        if (((((*(op_class_tbl)).op_class) as i32)) == (((op_class) as i32))) {
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
                    if (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) == (((chan) as i32))) {
                        return (((*(op_class_tbl)).start_freq).wrapping_add(((((((chan) as i32)).wrapping_mul((5 as i32)))) as u32)));
                    }
                }
            }
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Not found ch %d in op class %d ch list, strict %d\0".as_ptr()) as *const u8), ((chan) as i32), ((op_class) as i32), ((strict) as i32));
    if strict {
        return (0 as u32);
    }
    op_class_tbl = op_class_tbl_org;
    '__kf_loop_3: while ((!(op_class_tbl).is_null()) && (((((*(op_class_tbl)).op_class) as i32)) != 0)) {
        {
            i = (0 as u16);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as i32)) < ((70 as i32)))) && (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_4; }
                if (((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) == (((chan) as i32))) {
                    return (((*(op_class_tbl)).start_freq).wrapping_add(((((((chan) as i32)).wrapping_mul((5 as i32)))) as u32)));
                }
            }
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Got invalid freq 0 for ch %d\0".as_ptr()) as *const u8), ((chan) as i32));
    return (0 as u32);
}

// source line 1531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_chan_opclass_to_freq_prefer_global(mut pdev: *mut wlan_objmgr_pdev, mut country: *const u8, mut chan_num: u8, mut opclass: u8) -> u32 {
    let mut freq: u32 = ((reg_chan_opclass_to_freq(chan_num, opclass, ((1 as i32)) != 0)) as u32);
    if (((!((freq) != 0))) && (!(country).is_null())) {
        freq = reg_country_chan_opclass_to_freq(pdev, ((country) as *mut u8), chan_num, opclass, ((1 as i32)) != 0);
    }
    return freq;
}

// source line 1548
unsafe extern "C" fn reg_get_op_class_tbl_by_chan_map(mut op_class_tbl: *mut *const reg_dmn_op_class_map_t) {
    if ((channel_map) == ((((&raw const (channel_map_us))) as *const chan_map))) {
        (*(op_class_tbl)) = (((&raw const (us_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        if ((channel_map) == ((((&raw const (channel_map_eu))) as *const chan_map))) {
            (*(op_class_tbl)) = (((&raw const (euro_op_class))) as *const reg_dmn_op_class_map_t);
        } else {
            if ((channel_map) == ((((&raw const (channel_map_china))) as *const chan_map))) {
                (*(op_class_tbl)) = (((&raw const (china_op_class))) as *const reg_dmn_op_class_map_t);
            } else {
                if ((channel_map) == ((((&raw const (channel_map_jp))) as *const chan_map))) {
                    (*(op_class_tbl)) = (((&raw const (japan_op_class))) as *const reg_dmn_op_class_map_t);
                } else {
                    (*(op_class_tbl)) = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
                }
            }
        }
    }
}

// source line 1573
unsafe extern "C" fn reg_get_channel_cen(mut op_class_tbl: *const reg_dmn_op_class_map_t, mut idx: *mut u8, mut num_channels: u8, mut center_chan: *mut u8) {
    let mut i: u8 = 0 as u8;
    let mut new_chan: u16 = (0 as u16);
    {
        i = (*(idx));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((((*(idx))) as i32)).wrapping_add(((num_channels) as i32)))))) { break '__kf_loop_1; }
            { let __old = new_chan; let __nv = __old.wrapping_add((((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((i) as isize))) as i32)) as u16)); new_chan = __nv; __nv };
        }
    }
    new_chan = (({ let __a: i32 = ((new_chan) as i32); let __b: i32 = ((num_channels) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*(center_chan)) = ((new_chan) as u8);
    (*(idx)) = (((((((*(idx))) as i32)).wrapping_add(((num_channels) as i32)))) as u8);
}

// source line 1598
unsafe extern "C" fn reg_is_chan_320mhz(mut chan_spacing: u16) -> bool {
    if ((((chan_spacing) as i32)) == ((320 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1619
unsafe extern "C" fn reg_get_chan_or_chan_center(mut op_class_tbl: *const reg_dmn_op_class_map_t, mut idx: *mut u8) -> u8 {
    let mut center_chan: u8 = 0 as u8;
    if (((((((((*(op_class_tbl)).chan_spacing) as i32)) == ((80 as i32)))) && ((((((*(op_class_tbl)).behav_limit) as u64)) == ((1 as u64)))))) || ((((((((*(op_class_tbl)).chan_spacing) as i32)) == ((80 as i32)))) && ((((((*(op_class_tbl)).behav_limit) as u64)) == ((8 as u64))))))) {
        reg_get_channel_cen(op_class_tbl, idx, (((4 as i32)) as u8), (((&raw mut (center_chan))) as *mut u8));
    } else {
        if (((((*(op_class_tbl)).chan_spacing) as i32)) == ((160 as i32))) {
            reg_get_channel_cen(op_class_tbl, idx, (((8 as i32)) as u8), (((&raw mut (center_chan))) as *mut u8));
        } else {
            if reg_is_chan_320mhz((*(op_class_tbl)).chan_spacing) {
                reg_get_channel_cen(op_class_tbl, idx, (((16 as i32)) as u8), (((&raw mut (center_chan))) as *mut u8));
            } else {
                center_chan = (*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset(((*(idx))) as isize));
                (*(idx)) = (((((((*(idx))) as i32)).wrapping_add((1 as i32)))) as u8);
            }
        }
    }
    return center_chan;
}

// source line 1651
#[inline(always)]
unsafe extern "C" fn reg_get_nearest_primary_freq(mut bw: u16, mut cfi_freq: u32, mut op_class: u8) -> u32 {
    let mut pri_freq: u32 = 0 as u32;
    if ((((((bw) as i32)) <= ((40 as i32)))) && (((((op_class) as i32)) != ((132 as i32))))) {
        pri_freq = cfi_freq;
    } else {
        if ((cfi_freq) >= ((((10 as i32)) as u32))) {
            pri_freq = ((cfi_freq).wrapping_sub((((10 as i32)) as u32)));
        } else {
            pri_freq = (0 as u32);
        }
    }
    return pri_freq;
}

// source line 1716
#[inline(always)]
unsafe extern "C" fn reg_get_radar_puncture_bmap(mut pdev: *mut wlan_objmgr_pdev, mut pri_freq: u32, mut ch_width: u32, mut center_320: u32) -> u16 {
    return (0 as u16);
}

// source line 1737
unsafe extern "C" fn reg_is_chan_supported(mut pdev: *mut wlan_objmgr_pdev, mut pri_freq: u32, mut cfi_freq: u32, mut ch_width: u32, mut in_6g_pwr_mode: i32) -> bool {
    let mut chan_list: reg_channel_list = { let mut __init: reg_channel_list = core::mem::zeroed();
__init.num_ch_params = (0 as u8);
__init };
    let mut center_320: u32 = 0 as u32;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut radar_punc_bitmap: u16 = 0 as u16;
    center_320 = (if ((ch_width) == ((((7 as i32)) as u32))) { cfi_freq } else { (0 as u32) });
    radar_punc_bitmap = reg_get_radar_puncture_bmap(pdev, pri_freq, ch_width, center_320);
    ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).input_punc_bitmap = radar_punc_bitmap;
    reg_fill_channel_list_for_pwrmode(pdev, pri_freq, (0 as u32), ch_width, center_320, (((&raw mut (chan_list))) as *mut reg_channel_list), in_6g_pwr_mode, ((1 as i32)) != 0);
    ch_params = (*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize));
    if (((ch_params).ch_width) == (ch_width)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1798
unsafe extern "C" fn reg_is_cfi_supported(mut pdev: *mut wlan_objmgr_pdev, mut cfi_freq: u32, mut bw: u16, mut op_class: u8, mut in_6g_pwr_mode: i32) -> bool {
    let mut ch_width: u32 = 0 as u32;
    let mut pri_freq: u32 = 0 as u32;
    let mut is_cfi_supported: bool = false;
    ch_width = reg_find_chwidth_from_bw(bw);
    pri_freq = reg_get_nearest_primary_freq(bw, cfi_freq, op_class);
    is_cfi_supported = reg_is_chan_supported(pdev, pri_freq, cfi_freq, ch_width, in_6g_pwr_mode);
    return is_cfi_supported;
}

// source line 1825
unsafe extern "C" fn reg_is_opclass_entry_80p80(mut op_class_tbl: *const reg_dmn_op_class_map_t) -> bool {
    return (((((((*(op_class_tbl)).chan_spacing) as i32)) == ((80 as i32)))) && ((((((*(op_class_tbl)).behav_limit) as u64)) == ((8 as u64)))));
}

// source line 1846
unsafe extern "C" fn reg_get_cfis_from_opclassmap_for_6g(mut pdev: *mut wlan_objmgr_pdev, mut cap: *mut regdmn_ap_cap_opclass_t, mut op_class_tbl: *const reg_dmn_op_class_map_t, mut in_opclass_conf: u32, mut in_6g_pwr_mode: i32) {
    let mut n_sup_chans: u8 = (0 as u8);
    let mut n_unsup_chans: u8 = (0 as u8);
    let mut j: u8 = 0 as u8;
    let mut p_cfi_lst: *const c_freq_lst = (*(op_class_tbl)).p_cfi_lst_obj;
    let mut cfi_freq: u32 = 0 as u32;
    let mut start_freq: u32 = (*(op_class_tbl)).start_freq;
    let mut bw: u16 = (*(op_class_tbl)).chan_spacing;
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(p_cfi_lst)).num_cfis) as i32)))) { break '__kf_loop_1; }
            let mut cfi: u8 = (*((*(p_cfi_lst)).p_cfis_arr).wrapping_offset((j) as isize));
            let mut is_cfi_supported: bool = false;
            cfi_freq = ((start_freq).wrapping_add((((((5 as i32)).wrapping_mul(((cfi) as i32)))) as u32)));
            if reg_is_opclass_entry_80p80(op_class_tbl) {
                is_cfi_supported = ((0 as i32)) != 0;
            } else {
                is_cfi_supported = reg_is_cfi_supported(pdev, cfi_freq, bw, (*(op_class_tbl)).op_class, in_6g_pwr_mode);
            }
            if (((((is_cfi_supported) as i32)) != 0) && (((((in_opclass_conf) == ((((1 as i32)) as u32)))) || (((in_opclass_conf) == ((((3 as i32)) as u32))))))) {
                (*((((&raw mut (*(cap)).sup_chan_list)) as *mut u8)).wrapping_offset(({ let __old = n_sup_chans; let __nv = (__old).wrapping_add(1); n_sup_chans = __nv; __old }) as isize)) = cfi;
                { let __lp = ((&raw mut (*(cap)).num_supported_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                (*((((&raw mut (*(cap)).non_sup_chan_list)) as *mut u8)).wrapping_offset(({ let __old = n_unsup_chans; let __nv = (__old).wrapping_add(1); n_unsup_chans = __nv; __old }) as isize)) = cfi;
                { let __lp = ((&raw mut (*(cap)).num_non_supported_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
}

// source line 1885
unsafe extern "C" fn reg_find_nearest_ieee_bw(mut spacing: u16) -> u16 {
    return (((({ let __a: i32 = ((spacing) as i32); let __b: i32 = (20 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((20 as i32)))) as u16);
}

// source line 1901
unsafe extern "C" fn reg_is_freq_80p80_supported(mut pdev: *mut wlan_objmgr_pdev, mut primary_freq: u32) -> bool {
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if (!(!(reg_tx_ops).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((*(reg_tx_ops)).is_freq_80p80_supported).is_some()) && (((((((*(reg_tx_ops)).is_freq_80p80_supported).unwrap_unchecked())(pdev, primary_freq)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1937
unsafe extern "C" fn reg_get_cfis_from_opclassmap_for_non6g(mut pdev: *mut wlan_objmgr_pdev, mut cap: *mut regdmn_ap_cap_opclass_t, mut op_class_tbl: *const reg_dmn_op_class_map_t, mut in_opclass_conf: u32, mut in_6g_pwr_mode: i32) {
    let mut start_freq: u32 = (*(op_class_tbl)).start_freq;
    let mut chan_idx: u8 = (0 as u8);
    let mut n_sup_chans: u8 = (0 as u8);
    let mut n_unsup_chans: u8 = (0 as u8);
    '__kf_loop_1: while ((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset((chan_idx) as isize))) != 0 {
        let mut op_cls_chan: u8 = 0 as u8;
        let mut pri_freq: u32 = 0 as u32;
        let mut ch_width: u32 = 0 as u32;
        let mut is_supported: bool = false;
        let mut opcls_bw: u16 = 0 as u16;
        op_cls_chan = reg_get_chan_or_chan_center(op_class_tbl, (((&raw mut (chan_idx))) as *mut u8));
        pri_freq = ((start_freq).wrapping_add((((((5 as i32)).wrapping_mul(((op_cls_chan) as i32)))) as u32)));
        opcls_bw = reg_find_nearest_ieee_bw((*(op_class_tbl)).chan_spacing);
        ch_width = reg_find_chwidth_from_bw(opcls_bw);
        pri_freq = reg_get_nearest_primary_freq(opcls_bw, pri_freq, (*(op_class_tbl)).op_class);
        if reg_is_opclass_entry_80p80(op_class_tbl) {
            is_supported = reg_is_freq_80p80_supported(pdev, pri_freq);
        } else {
            is_supported = reg_is_chan_supported(pdev, pri_freq, (0 as u32), ch_width, in_6g_pwr_mode);
        }
        if (((((is_supported) as i32)) != 0) && (((((in_opclass_conf) == ((((1 as i32)) as u32)))) || (((in_opclass_conf) == ((((3 as i32)) as u32))))))) {
            (*((((&raw mut (*(cap)).sup_chan_list)) as *mut u8)).wrapping_offset(({ let __old = n_sup_chans; let __nv = (__old).wrapping_add(1); n_sup_chans = __nv; __old }) as isize)) = op_cls_chan;
            { let __lp = ((&raw mut (*(cap)).num_supported_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            (*((((&raw mut (*(cap)).non_sup_chan_list)) as *mut u8)).wrapping_offset(({ let __old = n_unsup_chans; let __nv = (__old).wrapping_add(1); n_unsup_chans = __nv; __old }) as isize)) = op_cls_chan;
            { let __lp = ((&raw mut (*(cap)).num_non_supported_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
}

// source line 2000
unsafe extern "C" fn reg_get_channels_from_opclassmap(mut pdev: *mut wlan_objmgr_pdev, mut reg_ap_cap: *mut regdmn_ap_cap_opclass_t, mut index: u8, mut op_class_tbl: *const reg_dmn_op_class_map_t, mut is_opclass_operable: *mut bool, mut in_opclass_conf: u32, mut in_6g_pwr_mode: i32) {
    let mut cap: *mut regdmn_ap_cap_opclass_t = ((((reg_ap_cap).wrapping_offset((index) as isize))) as *mut regdmn_ap_cap_opclass_t);
    if reg_is_6ghz_op_class(pdev, (*(op_class_tbl)).op_class) {
        reg_get_cfis_from_opclassmap_for_6g(pdev, cap, op_class_tbl, in_opclass_conf, in_6g_pwr_mode);
    } else {
        reg_get_cfis_from_opclassmap_for_non6g(pdev, cap, op_class_tbl, in_opclass_conf, in_6g_pwr_mode);
    }
    if (((((*(cap)).num_supported_chan) as i32)) >= ((1 as i32))) {
        (*(is_opclass_operable)) = ((1 as i32)) != 0;
    }
}

// source line 2029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_opclass_details(mut pdev: *mut wlan_objmgr_pdev, mut reg_ap_cap: *mut regdmn_ap_cap_opclass_t, mut n_opclasses: *mut u8, mut max_supp_op_class: u8, mut global_tbl_lookup: bool, mut in_6g_pwr_mode: i32) -> u32 {
    let mut max_reg_power: u8 = (0 as u8);
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut index: u8 = (0 as u8);
    let mut opclass_conf: u32 = (((3 as i32)) as u32);
    if global_tbl_lookup {
        op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        reg_get_op_class_tbl_by_chan_map((((&raw mut (op_class_tbl))) as *mut *const reg_dmn_op_class_map_t));
    }
    max_reg_power = reg_get_max_tx_power(pdev);
    '__kf_loop_1: while ((((((*(op_class_tbl)).op_class) as i32)) != 0) && (((((index) as i32)) < (((max_supp_op_class) as i32))))) {
        let mut is_opclass_operable: bool = ((0 as i32)) != 0;
        qdf_mem_zero((((((&raw mut ((*(reg_ap_cap).wrapping_offset((index) as isize))).sup_chan_list)) as *mut u8)) as *mut core::ffi::c_void), (((70 as i32)) as u32));
        ((*(reg_ap_cap).wrapping_offset((index) as isize))).num_supported_chan = (0 as u8);
        qdf_mem_zero((((((&raw mut ((*(reg_ap_cap).wrapping_offset((index) as isize))).non_sup_chan_list)) as *mut u8)) as *mut core::ffi::c_void), (((70 as i32)) as u32));
        ((*(reg_ap_cap).wrapping_offset((index) as isize))).num_non_supported_chan = (0 as u8);
        reg_get_channels_from_opclassmap(pdev, reg_ap_cap, index, op_class_tbl, (((&raw mut (is_opclass_operable))) as *mut bool), opclass_conf, in_6g_pwr_mode);
        if is_opclass_operable {
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).op_class = (*(op_class_tbl)).op_class;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).ch_width = (*(op_class_tbl)).chan_spacing;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).start_freq = (*(op_class_tbl)).start_freq;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).max_tx_pwr_dbm = max_reg_power;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).behav_limit = (*(op_class_tbl)).behav_limit;
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    (*(n_opclasses)) = index;
    return (0 as u32);
}

// source line 2084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6ghz_op_class(mut pdev: *mut wlan_objmgr_pdev, mut op_class: u8) -> bool {
    return ((((((op_class) as i32)) >= ((131 as i32)))) && (((((op_class) as i32)) <= ((137 as i32)))));
}

// source line 2099
unsafe extern "C" fn reg_is_opclass_band_found(mut country: *const u8, mut op_class: u8, mut bandmask: u8) -> bool {
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = reg_get_class_from_country(((((country) as *mut u8)) as *const u8));
    '__kf_loop_1: while ((!(op_class_tbl).is_null()) && (((((*(op_class_tbl)).op_class) as i32)) != 0)) {
        if (((((*(op_class_tbl)).op_class) as i32)) == (((op_class) as i32))) {
            let mut freq: u32 = (((*(op_class_tbl)).start_freq).wrapping_add((((((((*((((&raw const (*(op_class_tbl)).channels)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((5 as i32)))) as u32)));
            if (((((((bandmask) as u64)) & ((2 as u64)))) != 0) && (((((freq) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq)))))) {
                return ((1 as i32)) != 0;
            }
            if (((((((bandmask) as u64)) & ((1 as u64)))) != 0) && (((((freq) >= (((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq)))))) {
                return ((1 as i32)) != 0;
            }
            return ((0 as i32)) != 0;
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Opclass %d is not found\0".as_ptr()) as *const u8), ((b"reg_is_opclass_band_found\0".as_ptr()) as *const u8), ((op_class) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    return ((0 as i32)) != 0;
}

// source line 2131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_5ghz_op_class(mut country: *const u8, mut op_class: u8) -> bool {
    return reg_is_opclass_band_found(country, op_class, (((2 as u64)) as u8));
}

// source line 2136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_2ghz_op_class(mut country: *const u8, mut op_class: u8) -> bool {
    return reg_is_opclass_band_found(country, op_class, (((1 as u64)) as u8));
}

// source line 2150
unsafe extern "C" fn reg_convert_chan_spacing_to_width(mut chan_spacing: u16, mut opclass_chwidth: *mut u16) {
    match ((((chan_spacing) as i32)) as i128) {
        20 | 25 => '__kf_sw_1: {
            (*(opclass_chwidth)) = (((20 as i32)) as u16);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            (*(opclass_chwidth)) = (((40 as i32)) as u16);
            break '__kf_sw_1;
        },
        80 => '__kf_sw_1: {
            (*(opclass_chwidth)) = (((80 as i32)) as u16);
            break '__kf_sw_1;
        },
        160 => '__kf_sw_1: {
            (*(opclass_chwidth)) = (((160 as i32)) as u16);
            break '__kf_sw_1;
        },
        320 => '__kf_sw_1: {
            (*(opclass_chwidth)) = (((320 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(opclass_chwidth)) = (0 as u16);
        },
    }
}

// source line 2199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_opclass_for_cur_hwmode(mut pdev: *mut wlan_objmgr_pdev, mut reg_ap_cap: *mut regdmn_ap_cap_opclass_t, mut n_opclasses: *mut u8, mut max_supp_op_class: u8, mut global_tbl_lookup: bool, mut max_chwidth: u32, mut is_80p80_supp: bool, mut in_6g_pwr_mode: i32) -> u32 {
    let mut max_reg_power: u8 = (0 as u8);
    let mut op_class_tbl: *const reg_dmn_op_class_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_dmn_op_class_map_t);
    let mut index: u8 = (0 as u8);
    let mut out_width: u16 = 0 as u16;
    if global_tbl_lookup {
        op_class_tbl = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        reg_get_op_class_tbl_by_chan_map((((&raw mut (op_class_tbl))) as *mut *const reg_dmn_op_class_map_t));
    }
    max_reg_power = reg_get_max_tx_power(pdev);
    out_width = reg_get_bw_value(max_chwidth);
    '__kf_loop_1: while ((((((*(op_class_tbl)).op_class) as i32)) != 0) && (((((index) as i32)) < (((max_supp_op_class) as i32))))) {
        let mut is_opclass_operable: bool = ((0 as i32)) != 0;
        let mut opclass_in_config: u32 = (((1 as i32)) as u32);
        let mut opclass_width: u16 = 0 as u16;
        qdf_mem_zero((((((&raw mut ((*(reg_ap_cap).wrapping_offset((index) as isize))).sup_chan_list)) as *mut u8)) as *mut core::ffi::c_void), (((70 as i32)) as u32));
        ((*(reg_ap_cap).wrapping_offset((index) as isize))).num_supported_chan = (0 as u8);
        qdf_mem_zero((((((&raw mut ((*(reg_ap_cap).wrapping_offset((index) as isize))).non_sup_chan_list)) as *mut u8)) as *mut core::ffi::c_void), (((70 as i32)) as u32));
        ((*(reg_ap_cap).wrapping_offset((index) as isize))).num_non_supported_chan = (0 as u8);
        reg_convert_chan_spacing_to_width((*(op_class_tbl)).chan_spacing, (((&raw mut (opclass_width))) as *mut u16));
        if ((((((opclass_width) as i32)) > (((out_width) as i32)))) || ((((((((*(op_class_tbl)).behav_limit) as u64)) == ((8 as u64)))) && ((!(is_80p80_supp)))))) {
            opclass_in_config = (((2 as i32)) as u32);
        }
        reg_get_channels_from_opclassmap(pdev, reg_ap_cap, index, op_class_tbl, (((&raw mut (is_opclass_operable))) as *mut bool), opclass_in_config, in_6g_pwr_mode);
        if (((((is_opclass_operable) as i32)) != 0) && (((opclass_in_config) == ((((1 as i32)) as u32))))) {
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).op_class = (*(op_class_tbl)).op_class;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).ch_width = (*(op_class_tbl)).chan_spacing;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).start_freq = (*(op_class_tbl)).start_freq;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).max_tx_pwr_dbm = max_reg_power;
            ((*(reg_ap_cap).wrapping_offset((index) as isize))).behav_limit = (*(op_class_tbl)).behav_limit;
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        }
        { let __old = op_class_tbl; let __nv = (__old).wrapping_offset(1); op_class_tbl = __nv; __old };
    }
    (*(n_opclasses)) = index;
    return (0 as u32);
}

// source line 2467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_opclass_from_map(mut map: *mut *const reg_dmn_op_class_map_t, mut is_global_op_table_needed: bool) -> u32 {
    if is_global_op_table_needed {
        (*(map)) = (((&raw const (global_op_class))) as *const reg_dmn_op_class_map_t);
    } else {
        reg_get_op_class_tbl_by_chan_map(map);
    }
    return (0 as u32);
}

