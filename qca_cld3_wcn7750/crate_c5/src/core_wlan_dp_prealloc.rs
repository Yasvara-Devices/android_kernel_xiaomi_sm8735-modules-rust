// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_prealloc
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_prealloc.c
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
    pub static mut g_dp_context_allocs: [dp_prealloc_context; 8] = unsafe { { let mut __init: [dp_prealloc_context; 8] = core::mem::zeroed();
__init[0].ctxt_type = (0 as u32);
__init[0].size = (((83648u64)) as u32);
__init[0].in_use = ((0 as i32)) != 0;
__init[0].is_critical = ((1 as i32)) != 0;
__init[0].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].ctxt_type = (((6 as i32)) as u32);
__init[1].size = (((83968 as u64)) as u32);
__init[1].in_use = ((0 as i32)) != 0;
__init[1].is_critical = ((1 as i32)) != 0;
__init[1].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].ctxt_type = (((10 as i32)) as u32);
__init[2].size = (((20696u64)) as u32);
__init[2].in_use = ((0 as i32)) != 0;
__init[2].is_critical = ((0 as i32)) != 0;
__init[2].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].ctxt_type = (((15 as i32)) as u32);
__init[3].size = (((8176u64)) as u32);
__init[3].in_use = ((0 as i32)) != 0;
__init[3].is_critical = ((1 as i32)) != 0;
__init[3].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].ctxt_type = (((16 as i32)) as u32);
__init[4].size = (((47888u64)) as u32);
__init[4].in_use = ((0 as i32)) != 0;
__init[4].is_critical = ((1 as i32)) != 0;
__init[4].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].ctxt_type = (((17 as i32)) as u32);
__init[5].size = (((147456u64)) as u32);
__init[5].in_use = ((0 as i32)) != 0;
__init[5].is_critical = ((1 as i32)) != 0;
__init[5].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].ctxt_type = (((18 as i32)) as u32);
__init[6].size = (((147456u64)) as u32);
__init[6].in_use = ((0 as i32)) != 0;
__init[6].is_critical = ((1 as i32)) != 0;
__init[6].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].ctxt_type = (((19 as i32)) as u32);
__init[7].size = (((10248u64)) as u32);
__init[7].in_use = ((0 as i32)) != 0;
__init[7].is_critical = ((1 as i32)) != 0;
__init[7].addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut g_dp_consistent_allocs: [dp_consistent_prealloc; 26] = unsafe { { let mut __init: [dp_consistent_prealloc; 26] = core::mem::zeroed();
__init[0].ring_type = (0 as u32);
__init[0].size = (((32768 as u64)) as u32);
__init[0].in_use = (0 as u8);
__init[0].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].pa_unaligned = (0 as u64);
__init[0].pa_aligned = (0 as u64);
__init[1].ring_type = (0 as u32);
__init[1].size = (((32768 as u64)) as u32);
__init[1].in_use = (0 as u8);
__init[1].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].pa_unaligned = (0 as u64);
__init[1].pa_aligned = (0 as u64);
__init[2].ring_type = (0 as u32);
__init[2].size = (((32768 as u64)) as u32);
__init[2].in_use = (0 as u8);
__init[2].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].pa_unaligned = (0 as u64);
__init[2].pa_aligned = (0 as u64);
__init[3].ring_type = (0 as u32);
__init[3].size = (((32768 as u64)) as u32);
__init[3].in_use = (0 as u8);
__init[3].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].pa_unaligned = (0 as u64);
__init[3].pa_aligned = (0 as u64);
__init[4].ring_type = (0 as u32);
__init[4].size = (((32768 as u64)) as u32);
__init[4].in_use = (0 as u8);
__init[4].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].pa_unaligned = (0 as u64);
__init[4].pa_aligned = (0 as u64);
__init[5].ring_type = (0 as u32);
__init[5].size = (((32768 as u64)) as u32);
__init[5].in_use = (0 as u8);
__init[5].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].pa_unaligned = (0 as u64);
__init[5].pa_aligned = (0 as u64);
__init[6].ring_type = (0 as u32);
__init[6].size = (((32768 as u64)) as u32);
__init[6].in_use = (0 as u8);
__init[6].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].pa_unaligned = (0 as u64);
__init[6].pa_aligned = (0 as u64);
__init[7].ring_type = (0 as u32);
__init[7].size = (((32768 as u64)) as u32);
__init[7].in_use = (0 as u8);
__init[7].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].pa_unaligned = (0 as u64);
__init[7].pa_aligned = (0 as u64);
__init[8].ring_type = (((5 as i32)) as u32);
__init[8].size = (0 as u32);
__init[8].in_use = (0 as u8);
__init[8].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].pa_unaligned = (0 as u64);
__init[8].pa_aligned = (0 as u64);
__init[9].ring_type = (((5 as i32)) as u32);
__init[9].size = (0 as u32);
__init[9].in_use = (0 as u8);
__init[9].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].pa_unaligned = (0 as u64);
__init[9].pa_aligned = (0 as u64);
__init[10].ring_type = (((5 as i32)) as u32);
__init[10].size = (0 as u32);
__init[10].in_use = (0 as u8);
__init[10].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].pa_unaligned = (0 as u64);
__init[10].pa_aligned = (0 as u64);
__init[11].ring_type = (((13 as i32)) as u32);
__init[11].size = (0 as u32);
__init[11].in_use = (0 as u8);
__init[11].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].pa_unaligned = (0 as u64);
__init[11].pa_aligned = (0 as u64);
__init[12].ring_type = (((13 as i32)) as u32);
__init[12].size = (0 as u32);
__init[12].in_use = (0 as u8);
__init[12].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[12].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[12].pa_unaligned = (0 as u64);
__init[12].pa_aligned = (0 as u64);
__init[13].ring_type = (((13 as i32)) as u32);
__init[13].size = (0 as u32);
__init[13].in_use = (0 as u8);
__init[13].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[13].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[13].pa_unaligned = (0 as u64);
__init[13].pa_aligned = (0 as u64);
__init[14].ring_type = (((13 as i32)) as u32);
__init[14].size = (0 as u32);
__init[14].in_use = (0 as u8);
__init[14].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[14].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[14].pa_unaligned = (0 as u64);
__init[15].ring_type = (((12 as i32)) as u32);
__init[15].size = (0 as u32);
__init[15].in_use = (0 as u8);
__init[15].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[15].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[15].pa_unaligned = (0 as u64);
__init[16].ring_type = (((11 as i32)) as u32);
__init[16].size = (((262144 as u64)) as u32);
__init[16].in_use = (0 as u8);
__init[16].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[16].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[16].pa_unaligned = (0 as u64);
__init[16].pa_aligned = (0 as u64);
__init[17].ring_type = (((15 as i32)) as u32);
__init[17].size = (0 as u32);
__init[17].in_use = (0 as u8);
__init[17].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[17].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[17].pa_unaligned = (0 as u64);
__init[17].pa_aligned = (0 as u64);
__init[18].ring_type = (((15 as i32)) as u32);
__init[18].size = (0 as u32);
__init[18].in_use = (0 as u8);
__init[18].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[18].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[18].pa_unaligned = (0 as u64);
__init[18].pa_aligned = (0 as u64);
__init[19].ring_type = (((14 as i32)) as u32);
__init[19].size = (0 as u32);
__init[19].in_use = (0 as u8);
__init[19].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[19].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[19].pa_unaligned = (0 as u64);
__init[19].pa_aligned = (0 as u64);
__init[20].ring_type = (((14 as i32)) as u32);
__init[20].size = (0 as u32);
__init[20].in_use = (0 as u8);
__init[20].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[20].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[20].pa_unaligned = (0 as u64);
__init[20].pa_aligned = (0 as u64);
__init[21].ring_type = (((14 as i32)) as u32);
__init[21].size = (0 as u32);
__init[21].in_use = (0 as u8);
__init[21].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[21].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[21].pa_unaligned = (0 as u64);
__init[21].pa_aligned = (0 as u64);
__init[22].ring_type = (((1 as i32)) as u32);
__init[22].size = (0 as u32);
__init[22].in_use = (0 as u8);
__init[22].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[22].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[22].pa_unaligned = (0 as u64);
__init[22].pa_aligned = (0 as u64);
__init[23].ring_type = (((4 as i32)) as u32);
__init[23].size = (0 as u32);
__init[23].in_use = (0 as u8);
__init[23].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[23].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[23].pa_unaligned = (0 as u64);
__init[23].pa_aligned = (0 as u64);
__init[24].ring_type = (((17 as i32)) as u32);
__init[24].size = (0 as u32);
__init[24].in_use = (0 as u8);
__init[24].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[24].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[24].pa_unaligned = (0 as u64);
__init[24].pa_aligned = (0 as u64);
__init[25].ring_type = (((17 as i32)) as u32);
__init[25].size = (0 as u32);
__init[25].in_use = (0 as u8);
__init[25].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[25].va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[25].pa_unaligned = (0 as u64);
__init[25].pa_aligned = (0 as u64);
__init } };
    pub static mut g_dp_multi_page_allocs: [dp_multi_page_prealloc; 31] = unsafe { { let mut __init: [dp_multi_page_prealloc; 31] = core::mem::zeroed();
__init[0].desc_type = (0 as u32);
__init[0].element_size = (((128 as i32)) as u64);
__init[0].element_num = (0 as u16);
__init[0].in_use = ((0 as i32)) != 0;
__init[0].cacheable = ((1 as i32)) != 0;
__init[0].pages.num_element_per_page = (0 as u16);
__init[1].desc_type = (0 as u32);
__init[1].element_size = (((128 as i32)) as u64);
__init[1].element_num = (0 as u16);
__init[1].in_use = ((0 as i32)) != 0;
__init[1].cacheable = ((1 as i32)) != 0;
__init[1].pages.num_element_per_page = (0 as u16);
__init[2].desc_type = (0 as u32);
__init[2].element_size = (((128 as i32)) as u64);
__init[2].element_num = (0 as u16);
__init[2].in_use = ((0 as i32)) != 0;
__init[2].cacheable = ((1 as i32)) != 0;
__init[2].pages.num_element_per_page = (0 as u16);
__init[3].desc_type = (0 as u32);
__init[3].element_size = (((128 as i32)) as u64);
__init[3].element_num = (0 as u16);
__init[3].in_use = ((0 as i32)) != 0;
__init[3].cacheable = ((1 as i32)) != 0;
__init[3].pages.num_element_per_page = (0 as u16);
__init[4].desc_type = (((3 as i32)) as u32);
__init[4].element_size = (((136 as i32)) as u64);
__init[4].element_num = (0 as u16);
__init[4].in_use = ((0 as i32)) != 0;
__init[4].cacheable = ((0 as i32)) != 0;
__init[4].pages.num_element_per_page = (0 as u16);
__init[5].desc_type = (((3 as i32)) as u32);
__init[5].element_size = (((136 as i32)) as u64);
__init[5].element_num = (0 as u16);
__init[5].in_use = ((0 as i32)) != 0;
__init[5].cacheable = ((0 as i32)) != 0;
__init[5].pages.num_element_per_page = (0 as u16);
__init[6].desc_type = (((3 as i32)) as u32);
__init[6].element_size = (((136 as i32)) as u64);
__init[6].element_num = (0 as u16);
__init[6].in_use = ((0 as i32)) != 0;
__init[6].cacheable = ((0 as i32)) != 0;
__init[6].pages.num_element_per_page = (0 as u16);
__init[7].desc_type = (((3 as i32)) as u32);
__init[7].element_size = (((136 as i32)) as u64);
__init[7].element_num = (0 as u16);
__init[7].in_use = ((0 as i32)) != 0;
__init[7].cacheable = ((0 as i32)) != 0;
__init[7].pages.num_element_per_page = (0 as u16);
__init[8].desc_type = (((4 as i32)) as u32);
__init[8].element_size = (56u64);
__init[8].element_num = (0 as u16);
__init[8].in_use = ((0 as i32)) != 0;
__init[8].cacheable = ((1 as i32)) != 0;
__init[8].pages.num_element_per_page = (0 as u16);
__init[9].desc_type = (((4 as i32)) as u32);
__init[9].element_size = (56u64);
__init[9].element_num = (0 as u16);
__init[9].in_use = ((0 as i32)) != 0;
__init[9].cacheable = ((1 as i32)) != 0;
__init[9].pages.num_element_per_page = (0 as u16);
__init[10].desc_type = (((4 as i32)) as u32);
__init[10].element_size = (56u64);
__init[10].element_num = (0 as u16);
__init[10].in_use = ((0 as i32)) != 0;
__init[10].cacheable = ((1 as i32)) != 0;
__init[10].pages.num_element_per_page = (0 as u16);
__init[11].desc_type = (((4 as i32)) as u32);
__init[11].element_size = (56u64);
__init[11].element_num = (0 as u16);
__init[11].in_use = ((0 as i32)) != 0;
__init[11].cacheable = ((1 as i32)) != 0;
__init[11].pages.num_element_per_page = (0 as u16);
__init[12].desc_type = (((5 as i32)) as u32);
__init[12].element_size = (((256 as i32)) as u64);
__init[12].element_num = (0 as u16);
__init[12].in_use = ((0 as i32)) != 0;
__init[12].cacheable = ((1 as i32)) != 0;
__init[12].pages.num_element_per_page = (0 as u16);
__init[13].desc_type = (((5 as i32)) as u32);
__init[13].element_size = (((256 as i32)) as u64);
__init[13].element_num = (0 as u16);
__init[13].in_use = ((0 as i32)) != 0;
__init[13].cacheable = ((1 as i32)) != 0;
__init[13].pages.num_element_per_page = (0 as u16);
__init[14].desc_type = (((5 as i32)) as u32);
__init[14].element_size = (((256 as i32)) as u64);
__init[14].element_num = (0 as u16);
__init[14].in_use = ((0 as i32)) != 0;
__init[14].cacheable = ((1 as i32)) != 0;
__init[14].pages.num_element_per_page = (0 as u16);
__init[15].desc_type = (((5 as i32)) as u32);
__init[15].element_size = (((256 as i32)) as u64);
__init[15].element_num = (0 as u16);
__init[15].in_use = ((0 as i32)) != 0;
__init[15].cacheable = ((1 as i32)) != 0;
__init[15].pages.num_element_per_page = (0 as u16);
__init[16].desc_type = (((6 as i32)) as u32);
__init[16].element_size = (((16 as i32)) as u64);
__init[16].element_num = (0 as u16);
__init[16].in_use = ((0 as i32)) != 0;
__init[16].cacheable = ((1 as i32)) != 0;
__init[16].pages.num_element_per_page = (0 as u16);
__init[17].desc_type = (((6 as i32)) as u32);
__init[17].element_size = (((16 as i32)) as u64);
__init[17].element_num = (0 as u16);
__init[17].in_use = ((0 as i32)) != 0;
__init[17].cacheable = ((1 as i32)) != 0;
__init[17].pages.num_element_per_page = (0 as u16);
__init[18].desc_type = (((6 as i32)) as u32);
__init[18].element_size = (((16 as i32)) as u64);
__init[18].element_num = (0 as u16);
__init[18].in_use = ((0 as i32)) != 0;
__init[18].cacheable = ((1 as i32)) != 0;
__init[18].pages.num_element_per_page = (0 as u16);
__init[19].desc_type = (((6 as i32)) as u32);
__init[19].element_size = (((16 as i32)) as u64);
__init[19].element_num = (0 as u16);
__init[19].in_use = ((0 as i32)) != 0;
__init[19].cacheable = ((1 as i32)) != 0;
__init[19].pages.num_element_per_page = (0 as u16);
__init[20].desc_type = (((7 as i32)) as u32);
__init[20].element_size = (32u64);
__init[20].element_num = (0 as u16);
__init[20].in_use = ((0 as i32)) != 0;
__init[20].cacheable = ((1 as i32)) != 0;
__init[20].pages.num_element_per_page = (0 as u16);
__init[21].desc_type = (((8 as i32)) as u32);
__init[21].element_size = (32u64);
__init[21].element_num = (((1025 as i32)) as u16);
__init[21].in_use = ((0 as i32)) != 0;
__init[21].cacheable = ((1 as i32)) != 0;
__init[21].pages.num_element_per_page = (0 as u16);
__init[22].desc_type = (((8 as i32)) as u32);
__init[22].element_size = (32u64);
__init[22].element_num = (((1025 as i32)) as u16);
__init[22].in_use = ((0 as i32)) != 0;
__init[22].cacheable = ((1 as i32)) != 0;
__init[22].pages.num_element_per_page = (0 as u16);
__init[23].desc_type = (((9 as i32)) as u32);
__init[23].element_size = (((128 as i32)) as u64);
__init[23].element_num = (((32768 as i32)) as u16);
__init[23].in_use = ((0 as i32)) != 0;
__init[23].cacheable = ((0 as i32)) != 0;
__init[23].pages.num_element_per_page = (0 as u16);
__init[24].desc_type = (((10 as i32)) as u32);
__init[24].element_size = (4096 as u64);
__init[24].element_num = (((128 as u64)) as u16);
__init[24].in_use = ((0 as i32)) != 0;
__init[24].cacheable = ((0 as i32)) != 0;
__init[24].pages.num_element_per_page = (0 as u16);
__init[25].desc_type = (((10 as i32)) as u32);
__init[25].element_size = (4096 as u64);
__init[25].element_num = (((128 as u64)) as u16);
__init[25].in_use = ((0 as i32)) != 0;
__init[25].cacheable = ((0 as i32)) != 0;
__init[25].pages.num_element_per_page = (0 as u16);
__init[26].desc_type = (((10 as i32)) as u32);
__init[26].element_size = (4096 as u64);
__init[26].element_num = (((128 as u64)) as u16);
__init[26].in_use = ((0 as i32)) != 0;
__init[26].cacheable = ((0 as i32)) != 0;
__init[26].pages.num_element_per_page = (0 as u16);
__init[27].desc_type = (((11 as i32)) as u32);
__init[27].element_size = (4096 as u64);
__init[27].element_num = (((32 as u64)) as u16);
__init[27].in_use = ((0 as i32)) != 0;
__init[27].cacheable = ((0 as i32)) != 0;
__init[27].pages.num_element_per_page = (0 as u16);
__init[28].desc_type = (((13 as i32)) as u32);
__init[28].element_size = (((2048 as i32)) as u64);
__init[28].element_num = (((32 as i32)) as u16);
__init[28].in_use = ((0 as i32)) != 0;
__init[28].cacheable = ((0 as i32)) != 0;
__init[28].pages.num_element_per_page = (0 as u16);
__init[29].desc_type = (((14 as i32)) as u32);
__init[29].element_size = (((2048 as i32)) as u64);
__init[29].element_num = (((380 as i32)) as u16);
__init[29].in_use = ((0 as i32)) != 0;
__init[29].cacheable = ((0 as i32)) != 0;
__init[29].pages.num_element_per_page = (0 as u16);
__init[30].desc_type = (((15 as i32)) as u32);
__init[30].element_size = (((256 as i32)) as u64);
__init[30].element_num = (((30 as i32)) as u16);
__init[30].in_use = ((0 as i32)) != 0;
__init[30].cacheable = ((0 as i32)) != 0;
__init[30].pages.num_element_per_page = (0 as u16);
__init } };
    pub static mut g_dp_consistent_unaligned_allocs: [dp_consistent_prealloc_unaligned; 9] = unsafe { { let mut __init: [dp_consistent_prealloc_unaligned; 9] = core::mem::zeroed();
__init[0].ring_type = (((8 as i32)) as u32);
__init[0].size = (((520 as u64)) as u32);
__init[0].in_use = ((0 as i32)) != 0;
__init[0].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].pa_unaligned = (0 as u64);
__init[1].ring_type = (((9 as i32)) as u32);
__init[1].size = (((4104 as u64)) as u32);
__init[1].in_use = ((0 as i32)) != 0;
__init[1].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].pa_unaligned = (0 as u64);
__init[2].ring_type = (((10 as i32)) as u32);
__init[2].size = (((8200 as u64)) as u32);
__init[2].in_use = ((0 as i32)) != 0;
__init[2].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].pa_unaligned = (0 as u64);
__init[3].ring_type = (((9 as i32)) as u32);
__init[3].size = (((264 as u64)) as u32);
__init[3].in_use = ((0 as i32)) != 0;
__init[3].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].pa_unaligned = (0 as u64);
__init[4].ring_type = (((10 as i32)) as u32);
__init[4].size = (((520 as u64)) as u32);
__init[4].in_use = ((0 as i32)) != 0;
__init[4].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].pa_unaligned = (0 as u64);
__init[5].ring_type = (((8 as i32)) as u32);
__init[5].size = (((520 as u64)) as u32);
__init[5].in_use = ((0 as i32)) != 0;
__init[5].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].pa_unaligned = (0 as u64);
__init[6].ring_type = (((8 as i32)) as u32);
__init[6].size = (((4104 as u64)) as u32);
__init[6].in_use = ((0 as i32)) != 0;
__init[6].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].pa_unaligned = (0 as u64);
__init[7].ring_type = (((9 as i32)) as u32);
__init[7].size = (((4104 as u64)) as u32);
__init[7].in_use = ((0 as i32)) != 0;
__init[7].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].pa_unaligned = (0 as u64);
__init[8].ring_type = (((10 as i32)) as u32);
__init[8].size = (((8200 as u64)) as u32);
__init[8].in_use = ((0 as i32)) != 0;
__init[8].va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].pa_unaligned = (0 as u64);
__init } };
    pub static mut g_dp_page_pool_allocs: [dp_page_pool_t; 5] = unsafe { { let mut __init: [dp_page_pool_t; 5] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init[0].pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
__init[0].pool_size = (((6144 as i32)) as u32);
__init[0].pp_size = (0 as u64);
__init[0].page_size = (0 as u64);
__init[0].in_use = ((0 as i32)) != 0;
__init[1].r#type = (0 as u32);
__init[1].pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
__init[1].pool_size = (((2048 as i32)) as u32);
__init[1].pp_size = (0 as u64);
__init[1].page_size = (0 as u64);
__init[1].in_use = ((0 as i32)) != 0;
__init[2].r#type = (((1 as i32)) as u32);
__init[2].pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
__init[2].pool_size = (((10240 as i32)) as u32);
__init[2].pp_size = (0 as u64);
__init[2].page_size = (0 as u64);
__init[2].in_use = ((0 as i32)) != 0;
__init[3].r#type = (((1 as i32)) as u32);
__init[3].pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
__init[3].pool_size = (((10240 as i32)) as u32);
__init[3].pp_size = (0 as u64);
__init[3].page_size = (0 as u64);
__init[3].in_use = ((0 as i32)) != 0;
__init[4].r#type = (((1 as i32)) as u32);
__init[4].pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
__init[4].pool_size = (((10240 as i32)) as u32);
__init[4].pp_size = (0 as u64);
__init[4].page_size = (0 as u64);
__init[4].in_use = ((0 as i32)) != 0;
__init } };
}
use __globals::g_dp_context_allocs;
use __globals::g_dp_consistent_allocs;
use __globals::g_dp_multi_page_allocs;
use __globals::g_dp_consistent_unaligned_allocs;
use __globals::g_dp_page_pool_allocs;

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_get_page_pool(mut r#type: u32, mut pool_size: u32) -> *mut dp_page_pool_t {
    let mut pp_t: *mut dp_page_pool_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_page_pool_t);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            pp_t = (((((((&raw mut (g_dp_page_pool_allocs))) as *mut dp_page_pool_t)).wrapping_offset((i) as isize))) as *mut dp_page_pool_t);
            if ((((((r#type) == ((*(pp_t)).r#type))) && ((!((*(pp_t)).in_use))))) && (((pool_size) == ((*(pp_t)).pool_size)))) {
                (*(pp_t)).in_use = ((1 as i32)) != 0;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: get page pool %d type %d size %d success\0".as_ptr()) as *const u8), ((b"dp_prealloc_get_page_pool\0".as_ptr()) as *const u8), i, r#type, (*(pp_t)).pool_size);
                return pp_t;
            }
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get page pool %d type %d size %d failed\0".as_ptr()) as *const u8), ((b"dp_prealloc_get_page_pool\0".as_ptr()) as *const u8), i, r#type, pool_size);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_page_pool_t);
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_put_page_pool(mut pp: *mut page_pool, mut r#type: u32) {
    let mut pp_t: *mut dp_page_pool_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_page_pool_t);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            pp_t = (((((((&raw mut (g_dp_page_pool_allocs))) as *mut dp_page_pool_t)).wrapping_offset((i) as isize))) as *mut dp_page_pool_t);
            if ((((r#type) == ((*(pp_t)).r#type))) && (((pp) == ((*(pp_t)).pp)))) {
                (*(pp_t)).in_use = ((0 as i32)) != 0;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: put page pool:%d type %d to pre-alloc success\0".as_ptr()) as *const u8), ((b"dp_prealloc_put_page_pool\0".as_ptr()) as *const u8), i, (*(pp_t)).r#type);
                return;
            }
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put page pool type %d failed\0".as_ptr()) as *const u8), ((b"dp_prealloc_put_page_pool\0".as_ptr()) as *const u8), r#type);
}

// source line 569
unsafe extern "C" fn dp_page_pool_check_pages_availability(mut pp: *mut page_pool, mut pool_size: u32, mut page_size: u64) -> u32 {
    let mut pages_list: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut ret: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_out_put_page: {
        ret = (0 as u32);
        if (!(!(pp).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PP params passed\0".as_ptr()) as *const u8), ((b"dp_page_pool_check_pages_availability\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        pages_list = ((__qdf_mem_malloc(((((pool_size) as u64)).wrapping_mul((8u64))), ((b"dp_page_pool_check_pages_availability\0".as_ptr()) as *const u8), (((583 as i32)) as u32))) as *mut *mut page);
        if (!(!(pages_list).is_null())) {
            return (((2 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (pool_size))) { break '__kf_loop_1; }
                (*(pages_list).wrapping_offset((i) as isize)) = qdf_page_pool_alloc_frag(pp, (((&raw mut (offset))) as *mut u32), page_size);
                if (!(!((*(pages_list).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: page alloc failed for idx:%u\0".as_ptr()) as *const u8), ((b"dp_page_pool_check_pages_availability\0".as_ptr()) as *const u8), i);
                    ret = (((16 as i32)) as u32);
                    break '__lbl_out_put_page;
                }
            }
        }
    } // label: out_put_page
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (pool_size))) { break '__kf_loop_2; }
            if (!(!((*(pages_list).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            qdf_page_pool_put_page(pp, (*(pages_list).wrapping_offset((i) as isize)), ((0 as i32)) != 0);
        }
    }
    __qdf_mem_free(((pages_list) as *mut core::ffi::c_void));
    return ret;
    0 as u32
}

// source line 610
unsafe extern "C" fn dp_prealloc_page_pool_create(mut osdev: *mut __qdf_device, mut pool_size: u32, mut buf_size: u64, mut page_size: *mut u64, mut pp_size: *mut u64, mut dir: u32) -> *mut page_pool {
    let mut pp: *mut page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
    let mut bufs_per_page: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                (*(page_size)) = (32768 as u64);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc_page_pool
            1 => {
                bufs_per_page = { let __a: u64 = (*(page_size)); let __b: u64 = buf_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(pp_size)) = { let __a: u64 = ((pool_size) as u64); let __b: u64 = bufs_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if ({ let __a: u64 = ((pool_size) as u64); let __b: u64 = bufs_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                    (*(pp_size)) = (((*(pp_size))).wrapping_add((((1 as i32)) as u64)));
                }
                pp = qdf_page_pool_create(osdev, (*(pp_size)), (*(page_size)), dir);
                if (!(!(pp).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create Tx page pool\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_create\0".as_ptr()) as *const u8));
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
                }
                status = dp_page_pool_check_pages_availability(pp, (((*(pp_size))) as u32), (*(page_size)));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Tx page pool resource not available for page_size:%lu\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_create\0".as_ptr()) as *const u8), (*(page_size)));
                    qdf_page_pool_destroy(pp);
                    pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
                    if (((*(page_size))) == ((32768 as u64))) {
                        (*(page_size)) = (16384 as u64);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        if (((((*(page_size))) == ((16384 as u64)))) && (true)) {
                            (*(page_size)) = (4096 as u64);
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                return pp;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool)
}

// source line 657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_page_pool_init(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc) {
    let mut pp_t: *mut dp_page_pool_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_page_pool_t);
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"dp_prealloc_page_pool_init\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    let mut dir: u32 = 0 as u32;
    let mut buf_size: u64 = 0 as u64;
    let mut rx_buf_size: u32 = (0 as u32);
    let mut rx_pp_en: bool = ((0 as i32)) != 0;
    let mut tx_pp_en: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    if (!(!(qdf_ctx).is_null())) {
        return;
    }
    wlan_cfg_get_tx_pp_cfg(ctrl_psoc, (((&raw mut (tx_pp_en))) as *mut bool));
    wlan_cfg_get_rx_pp_cfg(ctrl_psoc, (((&raw mut (rx_pp_en))) as *mut bool), (((&raw mut (rx_buf_size))) as *mut u32));
    { let __old = rx_buf_size; let __nv = __old.wrapping_add((((320 as u64)) as u32)); rx_buf_size = __nv; __nv };
    rx_buf_size = ((((rx_buf_size).wrapping_add((63 as u32)))) & ((!((63 as u32)))));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            pp_t = (((((((&raw mut (g_dp_page_pool_allocs))) as *mut dp_page_pool_t)).wrapping_offset((i) as isize))) as *mut dp_page_pool_t);
            (*(pp_t)).in_use = ((0 as i32)) != 0;
            if !((*(pp_t)).pp).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: page pool %d type %d already initialized\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_init\0".as_ptr()) as *const u8), i, (*(pp_t)).r#type);
                continue '__kf_loop_1;
            }
            if (((*(pp_t)).r#type) == ((0 as u32))) {
                if (!(rx_pp_en)) {
                    continue '__kf_loop_1;
                }
                buf_size = ((rx_buf_size) as u64);
                dir = (((2 as i32)) as u32);
            } else {
                if (((*(pp_t)).r#type) == ((((1 as i32)) as u32))) {
                    if (!(tx_pp_en)) {
                        continue '__kf_loop_1;
                    }
                    buf_size = (((2048 as i32)) as u64);
                    dir = (0 as u32);
                } else {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid page pool %d type %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_init\0".as_ptr()) as *const u8), i, (*(pp_t)).r#type);
                    continue '__kf_loop_1;
                }
            }
            (*(pp_t)).pp = dp_prealloc_page_pool_create(qdf_ctx, (*(pp_t)).pool_size, buf_size, (((&raw mut (*(pp_t)).page_size)) as *mut u64), (((&raw mut (*(pp_t)).pp_size)) as *mut u64), dir);
            if !((*(pp_t)).pp).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: page pool %d type %d pre-alloc succ pool_size %u pp_size %zu page_size %zu\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_init\0".as_ptr()) as *const u8), i, (*(pp_t)).r#type, (*(pp_t)).pool_size, (*(pp_t)).pp_size, (*(pp_t)).page_size);
            } else {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to pre-allocate pool %d type %d size %u\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_init\0".as_ptr()) as *const u8), i, (*(pp_t)).r#type, (*(pp_t)).pool_size);
                (*(pp_t)).page_size = (0 as u64);
                (*(pp_t)).pp_size = (0 as u64);
            }
        }
    }
}

// source line 725
unsafe extern "C" fn dp_prealloc_page_pool_deinit() {
    let mut pp_t: *mut dp_page_pool_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_page_pool_t);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            pp_t = (((((((&raw mut (g_dp_page_pool_allocs))) as *mut dp_page_pool_t)).wrapping_offset((i) as isize))) as *mut dp_page_pool_t);
            if (*(pp_t)).in_use {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: page pool %d mem type %d in use while free\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_deinit\0".as_ptr()) as *const u8), i, (*(pp_t)).r#type);
            }
            if !((*(pp_t)).pp).is_null() {
                qdf_page_pool_destroy((*(pp_t)).pp);
                (*(pp_t)).in_use = ((0 as i32)) != 0;
                (*(pp_t)).pp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page_pool);
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: page pool %d type %d pre-alloc pool free succ\0".as_ptr()) as *const u8), ((b"dp_prealloc_page_pool_deinit\0".as_ptr()) as *const u8), i, (*(pp_t)).r#type);
            }
        }
    }
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_deinit() {
    let mut i: i32 = 0 as i32;
    let mut cp: *mut dp_prealloc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_prealloc_context);
    let mut p: *mut dp_consistent_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc);
    let mut mp: *mut dp_multi_page_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_multi_page_prealloc);
    let mut up: *mut dp_consistent_prealloc_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc_unaligned);
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"dp_prealloc_deinit\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return;
    }
    dp_prealloc_page_pool_deinit();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((26 as u64)))) { break '__kf_loop_1; }
            p = (((((((&raw mut (g_dp_consistent_allocs))) as *mut dp_consistent_prealloc)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc);
            if ((*(p)).in_use) != 0 {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: i %d: consistent_mem in use while free\0".as_ptr()) as *const u8), ((b"dp_prealloc_deinit\0".as_ptr()) as *const u8), i);
            }
            if !((*(p)).va_aligned).is_null() {
                __qdf_trace_noop((((69 as i32)) as u32), ((b"i %d: va aligned %pK pa aligned %pK size %d\0".as_ptr()) as *const u8), i, (*(p)).va_aligned, (((*(p)).pa_aligned) as *mut core::ffi::c_void), (*(p)).size);
                __qdf_mem_free_consistent(qdf_ctx, (((*(qdf_ctx)).dev) as *mut core::ffi::c_void), (((*(p)).size) as u64), (*(p)).va_unaligned, (*(p)).pa_unaligned, (0 as u64));
                (*(p)).in_use = (0 as u8);
                (*(p)).va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(p)).va_aligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(p)).pa_unaligned = (0 as u64);
                (*(p)).pa_aligned = (0 as u64);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((31 as u64)))) { break '__kf_loop_2; }
            mp = (((((((&raw mut (g_dp_multi_page_allocs))) as *mut dp_multi_page_prealloc)).wrapping_offset((i) as isize))) as *mut dp_multi_page_prealloc);
            if (*(mp)).in_use {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: i %d: multi-page mem in use while free\0".as_ptr()) as *const u8), ((b"dp_prealloc_deinit\0".as_ptr()) as *const u8), i);
            }
            if (((*(mp)).pages).num_pages) != 0 {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: type %d cacheable_pages %pK dma_pages %pK num_pages %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_deinit\0".as_ptr()) as *const u8), i, (*(mp)).desc_type, ((*(mp)).pages).cacheable_pages, ((*(mp)).pages).dma_pages, ((((*(mp)).pages).num_pages) as i32));
                qdf_mem_multi_pages_free(qdf_ctx, (((&raw mut (*(mp)).pages)) as *mut qdf_mem_multi_page_t), (0 as u64), (*(mp)).cacheable);
                (*(mp)).in_use = ((0 as i32)) != 0;
                qdf_mem_zero((((((&raw mut (*(mp)).pages)) as *mut qdf_mem_multi_page_t)) as *mut core::ffi::c_void), (((40u64)) as u32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_3; }
            up = (((((((&raw mut (g_dp_consistent_unaligned_allocs))) as *mut dp_consistent_prealloc_unaligned)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc_unaligned);
            if core::hint::unlikely((*(up)).in_use) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: unaligned mem in use while free\0".as_ptr()) as *const u8), ((b"dp_prealloc_deinit\0".as_ptr()) as *const u8), i);
            }
            if !((*(up)).va_unaligned).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: va unalign %pK pa unalign %pK size %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_deinit\0".as_ptr()) as *const u8), i, (*(up)).va_unaligned, (((*(up)).pa_unaligned) as *mut core::ffi::c_void), (*(up)).size);
                __qdf_mem_free_consistent(qdf_ctx, (((*(qdf_ctx)).dev) as *mut core::ffi::c_void), (((*(up)).size) as u64), (*(up)).va_unaligned, (*(up)).pa_unaligned, (0 as u64));
                (*(up)).in_use = ((0 as i32)) != 0;
                (*(up)).va_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(up)).pa_unaligned = (0 as u64);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_4; }
            cp = (((((((&raw mut (g_dp_context_allocs))) as *mut dp_prealloc_context)).wrapping_offset((i) as isize))) as *mut dp_prealloc_context);
            if core::hint::unlikely((*(cp)).in_use) {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: i %d: context in use while free\0".as_ptr()) as *const u8), ((b"dp_prealloc_deinit\0".as_ptr()) as *const u8), i);
            }
            if !((*(cp)).addr).is_null() {
                __qdf_mem_free((*(cp)).addr);
                (*(cp)).addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        }
    }
}

// source line 851
#[inline(always)]
unsafe extern "C" fn dp_get_tcl_data_srng_entrysize() -> u32 {
    return (((32u64)) as u32);
}

// source line 898
#[inline(always)]
unsafe extern "C" fn dp_get_tx_mon_mem_size(mut cfg: *mut wlan_dp_prealloc_cfg, mut ring_type: u32) -> u32 {
    return (0 as u32);
}

// source line 905
#[inline(always)]
unsafe extern "C" fn dp_get_tx_mon_desc_pool_mem_size(mut cfg: *mut wlan_dp_prealloc_cfg) -> u32 {
    return (0 as u32);
}

// source line 940
unsafe extern "C" fn dp_update_mem_size_by_ctx_type(mut cfg: *mut wlan_dp_prealloc_cfg, mut ctx_type: u32, mut mem_size: *mut u32) {
    match ((ctx_type) as i128) {
        13 => '__kf_sw_1: {
            (*(mem_size)) = dp_get_tx_mon_desc_pool_mem_size(cfg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
}

// source line 963
unsafe extern "C" fn dp_update_mem_size_by_ring_type(mut cfg: *mut wlan_dp_prealloc_cfg, mut ring_type: u32, mut mem_size: *mut u32) {
    match ((ring_type) as i128) {
        5 => '__kf_sw_1: {
            (*(mem_size)) = ((dp_get_tcl_data_srng_entrysize()).wrapping_mul((((*(cfg)).num_tx_ring_entries) as u32)));
            return;
        },
        13 => '__kf_sw_1: {
            (*(mem_size)) = (((((32u64)).wrapping_mul((((*(cfg)).num_tx_comp_ring_entries) as u64)))) as u32);
            return;
        },
        12 => '__kf_sw_1: {
            (*(mem_size)) = (((((32u64)).wrapping_mul((((*(cfg)).num_wbm_rel_ring_entries) as u64)))) as u32);
            return;
        },
        15 => '__kf_sw_1: {
            (*(mem_size)) = (((((32u64)).wrapping_mul((((*(cfg)).num_rxdma_err_dst_ring_entries) as u64)))) as u32);
            return;
        },
        1 => '__kf_sw_1: {
            (*(mem_size)) = (((((32u64)).wrapping_mul((((*(cfg)).num_reo_exception_ring_entries) as u64)))) as u32);
            return;
        },
        0 => '__kf_sw_1: {
            (*(mem_size)) = (((((32u64)).wrapping_mul((((*(cfg)).num_reo_dst_ring_entries) as u64)))) as u32);
            return;
        },
        14 => '__kf_sw_1: {
            (*(mem_size)) = (((((8u64)).wrapping_mul((((*(cfg)).num_rxdma_refill_ring_entries) as u64)))) as u32);
            return;
        },
        4 => '__kf_sw_1: {
            (*(mem_size)) = (((((112 as u64)).wrapping_mul((((*(cfg)).num_reo_status_ring_entries) as u64)))) as u32);
            return;
        },
        17 => '__kf_sw_1: {
            (*(mem_size)) = (((((8u64)).wrapping_mul((((*(cfg)).num_mon_status_ring_entries) as u64)))) as u32);
            return;
        },
        24 | 25 => '__kf_sw_1: {
            (*(mem_size)) = dp_get_tx_mon_mem_size(cfg, ring_type);
            return;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
}

// source line 1025
unsafe extern "C" fn dp_update_num_elements_by_desc_type(mut cfg: *mut wlan_dp_prealloc_cfg, mut desc_type: u32, mut num_elements: *mut u16, mut elem_size: *mut u64) {
    match ((desc_type) as i128) {
        0 => '__kf_sw_1: {
            (*(num_elements)) = (((*(cfg)).num_tx_desc) as u16);
            (*(elem_size)) = ((qdf_get_pwr2((((112u64)) as i32))) as u64);
            return;
        },
        3 | 4 | 5 | 6 => '__kf_sw_1: {
            (*(num_elements)) = (((*(cfg)).num_tx_ext_desc) as u16);
            return;
        },
        7 => '__kf_sw_1: {
            (*(num_elements)) = (((*(cfg)).num_rx_sw_desc) as u16);
            return;
        },
        10 => '__kf_sw_1: {
            (*(num_elements)) = (({ let __a: u64 = (((((*(cfg)).num_tx_desc) as u64)).wrapping_mul((8u64))); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
            return;
        },
        11 => '__kf_sw_1: {
            (*(num_elements)) = (({ let __a: u64 = (((((*(cfg)).num_rx_sw_desc) as u64)).wrapping_mul((8u64))); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
            return;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
}

// source line 1059
unsafe extern "C" fn wlan_dp_sync_prealloc_with_profile_cfg(mut cfg: *mut wlan_dp_prealloc_cfg) {
    let mut profile_info: *mut wlan_dp_memory_profile_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_memory_profile_info);
    let mut profile_ctx: *mut wlan_dp_memory_profile_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_memory_profile_ctx);
    let mut i: i32 = 0 as i32;
    profile_info = wlan_dp_get_profile_info();
    if (!((*(profile_info)).is_selected)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(profile_info)).size))) { break '__kf_loop_1; }
            profile_ctx = (((((*(profile_info)).ctx).wrapping_offset((i) as isize))) as *mut wlan_dp_memory_profile_ctx);
            match (((*(profile_ctx)).param_type) as i128) {
                0 => '__kf_sw_2: {
                    (*(cfg)).num_tx_desc = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    (*(cfg)).num_tx_ext_desc = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    (*(cfg)).num_tx_ring_entries = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    (*(cfg)).num_tx_comp_ring_entries = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    (*(cfg)).num_rx_sw_desc = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    (*(cfg)).num_reo_dst_ring_entries = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    (*(cfg)).num_rxdma_buf_ring_entries = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    (*(cfg)).num_rxdma_refill_ring_entries = (((*(profile_ctx)).size) as i32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
        }
    }
}

// source line 1110
#[inline(always)]
unsafe extern "C" fn wlan_cfg_is_stc_enabled(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc) -> bool {
    return (!((!((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_STC_ENABLE_internal))));
}

// source line 1123
unsafe extern "C" fn dp_is_prealloc_ctx_mem_required(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, mut ctxt_type: u32) -> bool {
    match ((ctxt_type) as i128) {
        15 | 16 | 17 | 18 | 19 => '__kf_sw_1: {
            return wlan_cfg_is_stc_enabled(ctrl_psoc);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 1141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_init(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut cp: *mut dp_prealloc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_prealloc_context);
    let mut p: *mut dp_consistent_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc);
    let mut mp: *mut dp_multi_page_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_multi_page_prealloc);
    let mut up: *mut dp_consistent_prealloc_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc_unaligned);
    let mut qdf_ctx: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut cfg: wlan_dp_prealloc_cfg = core::mem::zeroed::<wlan_dp_prealloc_cfg>();
    '__lbl_deinit: {
        qdf_ctx = ((__cds_get_context((((64 as i32)) as u32), ((b"dp_prealloc_init\0".as_ptr()) as *const u8))) as *mut __qdf_device);
        cfg = { let mut __init: wlan_dp_prealloc_cfg = core::mem::zeroed();
__init.num_tx_ring_entries = (0 as i32);
__init };
        if (((!(!(qdf_ctx).is_null()))) || ((!(!(ctrl_psoc).is_null())))) {
            {
                {
                }
            }
            return (((16 as i32)) as u32);
        }
        wlan_cfg_get_prealloc_cfg(ctrl_psoc, (((&raw mut (cfg))) as *mut wlan_dp_prealloc_cfg));
        wlan_dp_sync_prealloc_with_profile_cfg((((&raw mut (cfg))) as *mut wlan_dp_prealloc_cfg));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
                cp = (((((((&raw mut (g_dp_context_allocs))) as *mut dp_prealloc_context)).wrapping_offset((i) as isize))) as *mut dp_prealloc_context);
                if (!(dp_is_prealloc_ctx_mem_required(ctrl_psoc, (*(cp)).ctxt_type))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Skip context mem prealloc for type %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), (*(cp)).ctxt_type);
                    continue '__kf_loop_1;
                }
                dp_update_mem_size_by_ctx_type((((&raw mut (cfg))) as *mut wlan_dp_prealloc_cfg), (*(cp)).ctxt_type, (((&raw mut (*(cp)).size)) as *mut u32));
                (*(cp)).addr = __qdf_mem_malloc((((*(cp)).size) as u64), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), (((1171 as i32)) as u32));
                if ((core::hint::unlikely((!(!((*(cp)).addr).is_null())))) && (((((*(cp)).is_critical) as i32)) != 0)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: i %d: unable to preallocate %d bytes memory!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), i, (*(cp)).size);
                    break '__kf_loop_1;
                }
            }
        }
        if ((((i) as u64)) != ((8 as u64))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocate context memory!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8));
            break '__lbl_deinit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((26 as u64)))) { break '__kf_loop_2; }
                p = (((((((&raw mut (g_dp_consistent_allocs))) as *mut dp_consistent_prealloc)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc);
                (*(p)).in_use = (0 as u8);
                dp_update_mem_size_by_ring_type((((&raw mut (cfg))) as *mut wlan_dp_prealloc_cfg), (*(p)).ring_type, (((&raw mut (*(p)).size)) as *mut u32));
                (*(p)).va_aligned = qdf_aligned_mem_alloc_consistent_fl(qdf_ctx, (((&raw mut (*(p)).size)) as *mut u32), (((&raw mut (*(p)).va_unaligned)) as *mut *mut core::ffi::c_void), (((&raw mut (*(p)).pa_unaligned)) as *mut u64), (((&raw mut (*(p)).pa_aligned)) as *mut u64), (((32 as i32)) as u32), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), (((1195 as i32)) as u32));
                if core::hint::unlikely((!(!((*(p)).va_unaligned).is_null()))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: i %d: unable to preallocate %d bytes memory!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), i, (*(p)).size);
                    break '__kf_loop_2;
                }
                __qdf_trace_noop((((69 as i32)) as u32), ((b"i %d: va aligned %pK pa aligned %pK size %d\0".as_ptr()) as *const u8), i, (*(p)).va_aligned, (((*(p)).pa_aligned) as *mut core::ffi::c_void), (*(p)).size);
            }
        }
        if ((((i) as u64)) != ((26 as u64))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocate consistent memory!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8));
            break '__lbl_deinit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((31 as u64)))) { break '__kf_loop_3; }
                mp = (((((((&raw mut (g_dp_multi_page_allocs))) as *mut dp_multi_page_prealloc)).wrapping_offset((i) as isize))) as *mut dp_multi_page_prealloc);
                (*(mp)).in_use = ((0 as i32)) != 0;
                dp_update_num_elements_by_desc_type((((&raw mut (cfg))) as *mut wlan_dp_prealloc_cfg), (*(mp)).desc_type, (((&raw mut (*(mp)).element_num)) as *mut u16), (((&raw mut (*(mp)).element_size)) as *mut u64));
                if (*(mp)).cacheable {
                    ((*(mp)).pages).page_size = (((4096 as i32)) as u64);
                }
                qdf_mem_multi_pages_alloc(qdf_ctx, (((&raw mut (*(mp)).pages)) as *mut qdf_mem_multi_page_t), (*(mp)).element_size, (((*(mp)).element_num) as u32), (0 as u64), (*(mp)).cacheable);
                if core::hint::unlikely((!((((*(mp)).pages).num_pages) != 0))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: i %d: preallocate %d bytes multi-pages failed!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), i, (((((*(mp)).element_size).wrapping_mul((((*(mp)).element_num) as u64)))) as i32));
                    break '__kf_loop_3;
                }
                ((*(mp)).pages).is_mem_prealloc = (((1 as i32)) as u8);
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: cacheable_pages %pK dma_pages %pK num_pages %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), i, ((*(mp)).pages).cacheable_pages, ((*(mp)).pages).dma_pages, ((((*(mp)).pages).num_pages) as i32));
            }
        }
        if ((((i) as u64)) != ((31 as u64))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocate multi-pages memory!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8));
            break '__lbl_deinit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_4; }
                up = (((((((&raw mut (g_dp_consistent_unaligned_allocs))) as *mut dp_consistent_prealloc_unaligned)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc_unaligned);
                (*(up)).in_use = ((0 as i32)) != 0;
                (*(up)).va_unaligned = __qdf_mem_alloc_consistent(qdf_ctx, (((*(qdf_ctx)).dev) as *mut core::ffi::c_void), (((*(up)).size) as u64), (((&raw mut (*(up)).pa_unaligned)) as *mut u64), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), (((1247 as i32)) as u32));
                if core::hint::unlikely((!(!((*(up)).va_unaligned).is_null()))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: i %d: fail to prealloc unaligned %d bytes!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), i, (*(up)).size);
                    break '__kf_loop_4;
                }
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: va unalign %pK pa unalign %pK size %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8), i, (*(up)).va_unaligned, (((*(up)).pa_unaligned) as *mut core::ffi::c_void), (*(up)).size);
            }
        }
        if ((((i) as u64)) != ((9 as u64))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: unable to allocate unaligned memory!\0".as_ptr()) as *const u8), ((b"dp_prealloc_init\0".as_ptr()) as *const u8));
            break '__lbl_deinit;
        }
        dp_prealloc_page_pool_init(ctrl_psoc);
        return (0 as u32);
    } // label: deinit
    dp_prealloc_deinit();
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_get_context_memory(mut ctxt_type: u32, mut ctxt_size: u64) -> *mut core::ffi::c_void {
    let mut i: i32 = 0 as i32;
    let mut cp: *mut dp_prealloc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_prealloc_context);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            cp = (((((((&raw mut (g_dp_context_allocs))) as *mut dp_prealloc_context)).wrapping_offset((i) as isize))) as *mut dp_prealloc_context);
            if ((((((((ctxt_type) == ((*(cp)).ctxt_type))) && ((!((*(cp)).in_use))))) && (!((*(cp)).addr).is_null()))) && (((ctxt_size) <= ((((*(cp)).size) as u64))))) {
                (*(cp)).in_use = ((1 as i32)) != 0;
                return (*(cp)).addr;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_put_context_memory(mut ctxt_type: u32, mut vaddr: *mut core::ffi::c_void) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut cp: *mut dp_prealloc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_prealloc_context);
    if (!(!(vaddr).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            cp = (((((((&raw mut (g_dp_context_allocs))) as *mut dp_prealloc_context)).wrapping_offset((i) as isize))) as *mut dp_prealloc_context);
            if ((((ctxt_type) == ((*(cp)).ctxt_type))) && (((vaddr) == ((*(cp)).addr)))) {
                qdf_mem_zero((*(cp)).addr, (*(cp)).size);
                (*(cp)).in_use = ((0 as i32)) != 0;
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 1314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_get_coherent(mut size: *mut u32, mut base_vaddr_unaligned: *mut *mut core::ffi::c_void, mut paddr_unaligned: *mut u64, mut paddr_aligned: *mut u64, mut align: u32, mut ring_type: u32) -> *mut core::ffi::c_void {
    let mut i: i32 = 0 as i32;
    let mut p: *mut dp_consistent_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc);
    let mut va_aligned: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((26 as u64)))) { break '__kf_loop_1; }
            p = (((((((&raw mut (g_dp_consistent_allocs))) as *mut dp_consistent_prealloc)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc);
            if (((((((((*(p)).ring_type) == (ring_type))) && ((!(((*(p)).in_use) != 0))))) && (!((*(p)).va_unaligned).is_null()))) && ((((*(size))) <= ((*(p)).size)))) {
                (*(p)).in_use = (((1 as i32)) as u8);
                (*(base_vaddr_unaligned)) = (*(p)).va_unaligned;
                (*(paddr_unaligned)) = (*(p)).pa_unaligned;
                (*(paddr_aligned)) = (*(p)).pa_aligned;
                va_aligned = (*(p)).va_aligned;
                (*(size)) = (*(p)).size;
                __qdf_trace_noop((((69 as i32)) as u32), ((b"index %i -> ring type %s va-aligned %pK\0".as_ptr()) as *const u8), i, dp_srng_get_str_from_hal_ring_type(ring_type), va_aligned);
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u64)) == ((26 as u64))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: unable to allocate memory for ring type %s (%d) size %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_get_coherent\0".as_ptr()) as *const u8), dp_srng_get_str_from_hal_ring_type(ring_type), ring_type, (*(size)));
    }
    return va_aligned;
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_put_coherent(mut size: u64, mut vaddr_unligned: *mut core::ffi::c_void, mut paddr: u64) {
    let mut i: i32 = 0 as i32;
    let mut p: *mut dp_consistent_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((26 as u64)))) { break '__kf_loop_1; }
            p = (((((((&raw mut (g_dp_consistent_allocs))) as *mut dp_consistent_prealloc)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc);
            if (((*(p)).va_unaligned) == (vaddr_unligned)) {
                __qdf_trace_noop((((69 as i32)) as u32), ((b"index %d, returned\0".as_ptr()) as *const u8), i);
                (*(p)).in_use = (0 as u8);
                qdf_mem_zero((*(p)).va_unaligned, (*(p)).size);
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u64)) == ((26 as u64))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to find vaddr %pK\0".as_ptr()) as *const u8), ((b"dp_prealloc_put_coherent\0".as_ptr()) as *const u8), vaddr_unligned);
    }
}

// source line 1368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_get_multi_pages(mut desc_type: u32, mut element_size: u64, mut element_num: u16, mut pages: *mut qdf_mem_multi_page_t, mut cacheable: bool) {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dp_multi_page_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_multi_page_prealloc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((31 as u64)))) { break '__kf_loop_1; }
            mp = (((((((&raw mut (g_dp_multi_page_allocs))) as *mut dp_multi_page_prealloc)).wrapping_offset((i) as isize))) as *mut dp_multi_page_prealloc);
            if ((((((((((desc_type) == ((*(mp)).desc_type))) && ((!((*(mp)).in_use))))) && ((((((*(mp)).pages).num_pages) as i32)) != 0))) && (((element_size) == ((*(mp)).element_size))))) && (((((element_num) as i32)) <= ((((*(mp)).element_num) as i32))))) {
                (*(mp)).in_use = ((1 as i32)) != 0;
                (*(pages)) = (*(mp)).pages;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: desc_type %d cacheable_pages %pK dma_pages %pK num_pages %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_get_multi_pages\0".as_ptr()) as *const u8), i, desc_type, ((*(mp)).pages).cacheable_pages, ((*(mp)).pages).dma_pages, ((((*(mp)).pages).num_pages) as i32));
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_put_multi_pages(mut desc_type: u32, mut pages: *mut qdf_mem_multi_page_t) {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dp_multi_page_prealloc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_multi_page_prealloc);
    let mut mp_found: bool = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((31 as u64)))) { break '__kf_loop_1; }
            mp = (((((((&raw mut (g_dp_multi_page_allocs))) as *mut dp_multi_page_prealloc)).wrapping_offset((i) as isize))) as *mut dp_multi_page_prealloc);
            if ((desc_type) == ((*(mp)).desc_type)) {
                mp_found = ((if ((((*(mp)).cacheable) as i32)) != 0 { ((((((*(mp)).pages).cacheable_pages) == ((*(pages)).cacheable_pages))) as i32) } else { ((((((*(mp)).pages).dma_pages) == ((*(pages)).dma_pages))) as i32) })) != 0;
                if mp_found {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: desc_type %d returned\0".as_ptr()) as *const u8), ((b"dp_prealloc_put_multi_pages\0".as_ptr()) as *const u8), i, desc_type);
                    (*(mp)).in_use = ((0 as i32)) != 0;
                    qdf_mem_multi_pages_zero((((&raw mut (*(mp)).pages)) as *mut qdf_mem_multi_page_t), (*(mp)).cacheable);
                    break '__kf_loop_1;
                }
            }
        }
    }
    if core::hint::unlikely((!(mp_found))) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Not prealloc pages %pK desc_type %d cacheable_pages %pK dma_pages %pK\0".as_ptr()) as *const u8), ((b"dp_prealloc_put_multi_pages\0".as_ptr()) as *const u8), pages, desc_type, (*(pages)).cacheable_pages, (*(pages)).dma_pages);
    }
}

// source line 1432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_get_consistent_mem_unaligned(mut size: u64, mut base_addr: *mut u64, mut ring_type: u32) -> *mut core::ffi::c_void {
    let mut i: i32 = 0 as i32;
    let mut up: *mut dp_consistent_prealloc_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc_unaligned);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            up = (((((((&raw mut (g_dp_consistent_unaligned_allocs))) as *mut dp_consistent_prealloc_unaligned)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc_unaligned);
            if ((((((((ring_type) == ((*(up)).ring_type))) && (((size) == ((((*(up)).size) as u64)))))) && (!((*(up)).va_unaligned).is_null()))) && ((!((*(up)).in_use)))) {
                (*(up)).in_use = ((1 as i32)) != 0;
                (*(base_addr)) = (*(up)).pa_unaligned;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d: va unalign %pK pa unalign %pK size %d\0".as_ptr()) as *const u8), ((b"dp_prealloc_get_consistent_mem_unaligned\0".as_ptr()) as *const u8), i, (*(up)).va_unaligned, (((*(up)).pa_unaligned) as *mut core::ffi::c_void), (*(up)).size);
                return (*(up)).va_unaligned;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 1456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_prealloc_put_consistent_mem_unaligned(mut va_unaligned: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut up: *mut dp_consistent_prealloc_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_consistent_prealloc_unaligned);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            up = (((((((&raw mut (g_dp_consistent_unaligned_allocs))) as *mut dp_consistent_prealloc_unaligned)).wrapping_offset((i) as isize))) as *mut dp_consistent_prealloc_unaligned);
            if ((va_unaligned) == ((*(up)).va_unaligned)) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: index %d, returned\0".as_ptr()) as *const u8), ((b"dp_prealloc_put_consistent_mem_unaligned\0".as_ptr()) as *const u8), i);
                (*(up)).in_use = ((0 as i32)) != 0;
                qdf_mem_zero((*(up)).va_unaligned, (*(up)).size);
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u64)) == ((9 as u64))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to find vaddr %pK\0".as_ptr()) as *const u8), ((b"dp_prealloc_put_consistent_mem_unaligned\0".as_ptr()) as *const u8), va_unaligned);
    }
}

// source line 1478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_tx_inqueue(mut soc: *mut cdp_soc_t) -> u32 {
    let mut dp_soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc);
    return ((qdf_atomic_read((((&raw mut (*(dp_soc)).tx_pending_rtpm)) as *mut atomic_t))) as u32);
}

