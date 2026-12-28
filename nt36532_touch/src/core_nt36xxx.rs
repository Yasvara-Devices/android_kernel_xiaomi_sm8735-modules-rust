// ===========================================================================
// LAYER 1: Module Core Logic — nt36xxx
// Source: qcom/opensource/touch-drivers/nt36532/nt36xxx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_nt36532_touch_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut htc_ic_mode: i32 = (0 as i32);
    #[unsafe(no_mangle)]
    pub static mut ts: *mut nvt_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data);
    #[unsafe(no_mangle)]
    pub static mut nvt_fwu_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    #[unsafe(no_mangle)]
    pub static mut ENG_RST_ADDR: u32 = (((8388480 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut SPI_RD_FAST_ADDR: u32 = (0 as u32);
    pub static mut edge_filter_params: [i32; 128] = unsafe { { let mut __init: [i32; 128] = core::mem::zeroed();
__init[0] = (2 as i32);
__init[1] = (0 as i32);
__init[2] = (0 as i32);
__init[3] = (0 as i32);
__init[4] = (0 as i32);
__init[5] = (0 as i32);
__init[6] = (0 as i32);
__init[7] = (0 as i32);
__init[8] = (2 as i32);
__init[9] = (1 as i32);
__init[10] = (0 as i32);
__init[11] = (0 as i32);
__init[12] = (0 as i32);
__init[13] = (0 as i32);
__init[14] = (0 as i32);
__init[15] = (0 as i32);
__init[16] = (2 as i32);
__init[17] = (2 as i32);
__init[18] = (0 as i32);
__init[19] = (0 as i32);
__init[20] = (1279 as i32);
__init[21] = (0 as i32);
__init[22] = (0 as i32);
__init[23] = (0 as i32);
__init[24] = (2 as i32);
__init[25] = (3 as i32);
__init[26] = (1279 as i32);
__init[27] = (0 as i32);
__init[28] = (1279 as i32);
__init[29] = (2771 as i32);
__init[30] = (0 as i32);
__init[31] = (0 as i32);
__init[32] = (1 as i32);
__init[33] = (0 as i32);
__init[34] = (0 as i32);
__init[35] = (0 as i32);
__init[36] = (0 as i32);
__init[37] = (0 as i32);
__init[38] = (0 as i32);
__init[39] = (0 as i32);
__init[40] = (1 as i32);
__init[41] = (1 as i32);
__init[42] = (0 as i32);
__init[43] = (0 as i32);
__init[44] = (0 as i32);
__init[45] = (0 as i32);
__init[46] = (0 as i32);
__init[47] = (0 as i32);
__init[48] = (1 as i32);
__init[49] = (2 as i32);
__init[50] = (0 as i32);
__init[51] = (0 as i32);
__init[52] = (28 as i32);
__init[53] = (2771 as i32);
__init[54] = (0 as i32);
__init[55] = (0 as i32);
__init[56] = (1 as i32);
__init[57] = (3 as i32);
__init[58] = (1251 as i32);
__init[59] = (0 as i32);
__init[60] = (1279 as i32);
__init[61] = (2771 as i32);
__init[62] = (0 as i32);
__init[63] = (0 as i32);
__init[64] = (0 as i32);
__init[65] = (0 as i32);
__init[66] = (0 as i32);
__init[67] = (0 as i32);
__init[68] = (0 as i32);
__init[69] = (0 as i32);
__init[70] = (0 as i32);
__init[71] = (0 as i32);
__init[72] = (0 as i32);
__init[73] = (1 as i32);
__init[74] = (0 as i32);
__init[75] = (0 as i32);
__init[76] = (0 as i32);
__init[77] = (0 as i32);
__init[78] = (0 as i32);
__init[79] = (0 as i32);
__init[80] = (0 as i32);
__init[81] = (2 as i32);
__init[82] = (0 as i32);
__init[83] = (2407 as i32);
__init[84] = (113 as i32);
__init[85] = (2771 as i32);
__init[86] = (0 as i32);
__init[87] = (0 as i32);
__init[88] = (0 as i32);
__init[89] = (3 as i32);
__init[90] = (1166 as i32);
__init[91] = (2407 as i32);
__init[92] = (1279 as i32);
__init[93] = (2771 as i32);
__init[94] = (0 as i32);
__init[95] = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static gesture_key_array: [u16; 14] = unsafe { { let mut __init: [u16; 14] = core::mem::zeroed();
__init[0] = (((116 as i32)) as u16);
__init[1] = (((116 as i32)) as u16);
__init[2] = (((116 as i32)) as u16);
__init[3] = (((143 as i32)) as u16);
__init[4] = (((116 as i32)) as u16);
__init[5] = (((116 as i32)) as u16);
__init[6] = (((116 as i32)) as u16);
__init[7] = (((116 as i32)) as u16);
__init[8] = (((116 as i32)) as u16);
__init[9] = (((116 as i32)) as u16);
__init[10] = (((116 as i32)) as u16);
__init[11] = (((116 as i32)) as u16);
__init[12] = (((116 as i32)) as u16);
__init[13] = (((143 as i32)) as u16);
__init } };
    pub static mut bTouchIsAwake: u8 = (0 as u8);
    pub static mut NVT_proc_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static nvt_flash_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_flash_open);
__init.proc_release = Some(nvt_flash_close);
__init.proc_read = Some(nvt_flash_read);
__init } };
    pub static mut recovery_cnt: u8 = (0 as u8);
    pub static mut thp_cnt: u64 = (0 as u64);
    pub static trim_id_table: [nvt_ts_trim_id_table; 44] = unsafe { { let mut __init: [nvt_ts_trim_id_table; 44] = core::mem::zeroed();
__init[0].id[0] = (((255 as i32)) as u8);
__init[0].id[1] = (((255 as i32)) as u8);
__init[0].id[2] = (((255 as i32)) as u8);
__init[0].id[3] = (((114 as i32)) as u8);
__init[0].id[4] = (((135 as i32)) as u8);
__init[0].id[5] = (((3 as i32)) as u8);
__init[0].mask[0] = (0 as u8);
__init[0].mask[1] = (0 as u8);
__init[0].mask[2] = (0 as u8);
__init[0].mask[3] = (((1 as i32)) as u8);
__init[0].mask[4] = (((1 as i32)) as u8);
__init[0].mask[5] = (((1 as i32)) as u8);
__init[0].mmap = (((&raw const (NT38771_memory_map))) as *const nvt_ts_mem_map);
__init[0].hwinfo = (((((&raw mut (NT38771_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[1].id[0] = (((255 as i32)) as u8);
__init[1].id[1] = (((255 as i32)) as u8);
__init[1].id[2] = (((255 as i32)) as u8);
__init[1].id[3] = (((113 as i32)) as u8);
__init[1].id[4] = (((135 as i32)) as u8);
__init[1].id[5] = (((3 as i32)) as u8);
__init[1].mask[0] = (0 as u8);
__init[1].mask[1] = (0 as u8);
__init[1].mask[2] = (0 as u8);
__init[1].mask[3] = (((1 as i32)) as u8);
__init[1].mask[4] = (((1 as i32)) as u8);
__init[1].mask[5] = (((1 as i32)) as u8);
__init[1].mmap = (((&raw const (NT38771_memory_map))) as *const nvt_ts_mem_map);
__init[1].hwinfo = (((((&raw mut (NT38771_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[2].id[0] = (((20 as i32)) as u8);
__init[2].id[1] = (((255 as i32)) as u8);
__init[2].id[2] = (((255 as i32)) as u8);
__init[2].id[3] = (((35 as i32)) as u8);
__init[2].id[4] = (((101 as i32)) as u8);
__init[2].id[5] = (((3 as i32)) as u8);
__init[2].mask[0] = (((1 as i32)) as u8);
__init[2].mask[1] = (0 as u8);
__init[2].mask[2] = (0 as u8);
__init[2].mask[3] = (((1 as i32)) as u8);
__init[2].mask[4] = (((1 as i32)) as u8);
__init[2].mask[5] = (((1 as i32)) as u8);
__init[2].mmap = (((&raw const (NT36536_single_memory_map))) as *const nvt_ts_mem_map);
__init[2].mmap_casc = (((&raw const (NT36536_cascade_memory_map))) as *const nvt_ts_mem_map);
__init[2].hwinfo = (((((&raw mut (NT36536_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[3].id[0] = (((21 as i32)) as u8);
__init[3].id[1] = (((255 as i32)) as u8);
__init[3].id[2] = (((255 as i32)) as u8);
__init[3].id[3] = (((35 as i32)) as u8);
__init[3].id[4] = (((101 as i32)) as u8);
__init[3].id[5] = (((3 as i32)) as u8);
__init[3].mask[0] = (((1 as i32)) as u8);
__init[3].mask[1] = (0 as u8);
__init[3].mask[2] = (0 as u8);
__init[3].mask[3] = (((1 as i32)) as u8);
__init[3].mask[4] = (((1 as i32)) as u8);
__init[3].mask[5] = (((1 as i32)) as u8);
__init[3].mmap = (((&raw const (NT36536_single_memory_map))) as *const nvt_ts_mem_map);
__init[3].mmap_casc = (((&raw const (NT36536_cascade_memory_map))) as *const nvt_ts_mem_map);
__init[3].hwinfo = (((((&raw mut (NT36536_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[4].id[0] = (((21 as i32)) as u8);
__init[4].id[1] = (((14 as i32)) as u8);
__init[4].id[2] = (((255 as i32)) as u8);
__init[4].id[3] = (((35 as i32)) as u8);
__init[4].id[4] = (((101 as i32)) as u8);
__init[4].id[5] = (((3 as i32)) as u8);
__init[4].mask[0] = (((1 as i32)) as u8);
__init[4].mask[1] = (((1 as i32)) as u8);
__init[4].mask[2] = (0 as u8);
__init[4].mask[3] = (((1 as i32)) as u8);
__init[4].mask[4] = (((1 as i32)) as u8);
__init[4].mask[5] = (((1 as i32)) as u8);
__init[4].mmap = (((&raw const (NT36536_single_memory_map))) as *const nvt_ts_mem_map);
__init[4].mmap_casc = (((&raw const (NT36536_cascade_memory_map))) as *const nvt_ts_mem_map);
__init[4].hwinfo = (((((&raw mut (NT36536_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[5].id[0] = (((13 as i32)) as u8);
__init[5].id[1] = (((255 as i32)) as u8);
__init[5].id[2] = (((255 as i32)) as u8);
__init[5].id[3] = (((35 as i32)) as u8);
__init[5].id[4] = (((101 as i32)) as u8);
__init[5].id[5] = (((3 as i32)) as u8);
__init[5].mask[0] = (((1 as i32)) as u8);
__init[5].mask[1] = (0 as u8);
__init[5].mask[2] = (0 as u8);
__init[5].mask[3] = (((1 as i32)) as u8);
__init[5].mask[4] = (((1 as i32)) as u8);
__init[5].mask[5] = (((1 as i32)) as u8);
__init[5].mmap = (((&raw const (NT36523D_memory_map))) as *const nvt_ts_mem_map);
__init[5].hwinfo = (((((&raw mut (NT36523D_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[6].id[0] = (((10 as i32)) as u8);
__init[6].id[1] = (((255 as i32)) as u8);
__init[6].id[2] = (((255 as i32)) as u8);
__init[6].id[3] = (((40 as i32)) as u8);
__init[6].id[4] = (((101 as i32)) as u8);
__init[6].id[5] = (((3 as i32)) as u8);
__init[6].mask[0] = (((1 as i32)) as u8);
__init[6].mask[1] = (0 as u8);
__init[6].mask[2] = (0 as u8);
__init[6].mask[3] = (((1 as i32)) as u8);
__init[6].mask[4] = (((1 as i32)) as u8);
__init[6].mask[5] = (((1 as i32)) as u8);
__init[6].mmap = (((&raw const (NT36528A_memory_map))) as *const nvt_ts_mem_map);
__init[6].hwinfo = (((((&raw mut (NT36528A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[7].id[0] = (((28 as i32)) as u8);
__init[7].id[1] = (((255 as i32)) as u8);
__init[7].id[2] = (((255 as i32)) as u8);
__init[7].id[3] = (((114 as i32)) as u8);
__init[7].id[4] = (((102 as i32)) as u8);
__init[7].id[5] = (((3 as i32)) as u8);
__init[7].mask[0] = (((1 as i32)) as u8);
__init[7].mask[1] = (0 as u8);
__init[7].mask[2] = (0 as u8);
__init[7].mask[3] = (((1 as i32)) as u8);
__init[7].mask[4] = (((1 as i32)) as u8);
__init[7].mask[5] = (((1 as i32)) as u8);
__init[7].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[7].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[8].id[0] = (((23 as i32)) as u8);
__init[8].id[1] = (((255 as i32)) as u8);
__init[8].id[2] = (((255 as i32)) as u8);
__init[8].id[3] = (((114 as i32)) as u8);
__init[8].id[4] = (((102 as i32)) as u8);
__init[8].id[5] = (((3 as i32)) as u8);
__init[8].mask[0] = (((1 as i32)) as u8);
__init[8].mask[1] = (0 as u8);
__init[8].mask[2] = (0 as u8);
__init[8].mask[3] = (((1 as i32)) as u8);
__init[8].mask[4] = (((1 as i32)) as u8);
__init[8].mask[5] = (((1 as i32)) as u8);
__init[8].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[8].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[9].id[0] = (((255 as i32)) as u8);
__init[9].id[1] = (((255 as i32)) as u8);
__init[9].id[2] = (((255 as i32)) as u8);
__init[9].id[3] = (((50 as i32)) as u8);
__init[9].id[4] = (((101 as i32)) as u8);
__init[9].id[5] = (((3 as i32)) as u8);
__init[9].mask[0] = (0 as u8);
__init[9].mask[1] = (0 as u8);
__init[9].mask[2] = (0 as u8);
__init[9].mask[3] = (((1 as i32)) as u8);
__init[9].mask[4] = (((1 as i32)) as u8);
__init[9].mask[5] = (((1 as i32)) as u8);
__init[9].mmap = (((&raw const (NT36532_single_memory_map))) as *const nvt_ts_mem_map);
__init[9].mmap_casc = (((&raw const (NT36532_cascade_memory_map))) as *const nvt_ts_mem_map);
__init[9].hwinfo = (((((&raw mut (NT36532_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[10].id[0] = (((23 as i32)) as u8);
__init[10].id[1] = (((255 as i32)) as u8);
__init[10].id[2] = (((255 as i32)) as u8);
__init[10].id[3] = (((35 as i32)) as u8);
__init[10].id[4] = (((101 as i32)) as u8);
__init[10].id[5] = (((3 as i32)) as u8);
__init[10].mask[0] = (((1 as i32)) as u8);
__init[10].mask[1] = (0 as u8);
__init[10].mask[2] = (0 as u8);
__init[10].mask[3] = (((1 as i32)) as u8);
__init[10].mask[4] = (((1 as i32)) as u8);
__init[10].mask[5] = (((1 as i32)) as u8);
__init[10].mmap = (((&raw const (NT36523N_memory_map))) as *const nvt_ts_mem_map);
__init[10].mmap_casc = (((&raw const (NT36523N_memory_map))) as *const nvt_ts_mem_map);
__init[10].hwinfo = (((((&raw mut (NT36523_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[11].id[0] = (((255 as i32)) as u8);
__init[11].id[1] = (((255 as i32)) as u8);
__init[11].id[2] = (((255 as i32)) as u8);
__init[11].id[3] = (((40 as i32)) as u8);
__init[11].id[4] = (((101 as i32)) as u8);
__init[11].id[5] = (((3 as i32)) as u8);
__init[11].mask[0] = (0 as u8);
__init[11].mask[1] = (0 as u8);
__init[11].mask[2] = (0 as u8);
__init[11].mask[3] = (((1 as i32)) as u8);
__init[11].mask[4] = (((1 as i32)) as u8);
__init[11].mask[5] = (((1 as i32)) as u8);
__init[11].mmap = (((&raw const (NT36528_memory_map))) as *const nvt_ts_mem_map);
__init[11].hwinfo = (((((&raw mut (NT36528_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[12].id[0] = (((13 as i32)) as u8);
__init[12].id[1] = (((255 as i32)) as u8);
__init[12].id[2] = (((255 as i32)) as u8);
__init[12].id[3] = (((114 as i32)) as u8);
__init[12].id[4] = (((102 as i32)) as u8);
__init[12].id[5] = (((3 as i32)) as u8);
__init[12].mask[0] = (((1 as i32)) as u8);
__init[12].mask[1] = (0 as u8);
__init[12].mask[2] = (0 as u8);
__init[12].mask[3] = (((1 as i32)) as u8);
__init[12].mask[4] = (((1 as i32)) as u8);
__init[12].mask[5] = (((1 as i32)) as u8);
__init[12].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[12].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[13].id[0] = (((32 as i32)) as u8);
__init[13].id[1] = (((255 as i32)) as u8);
__init[13].id[2] = (((255 as i32)) as u8);
__init[13].id[3] = (((114 as i32)) as u8);
__init[13].id[4] = (((102 as i32)) as u8);
__init[13].id[5] = (((3 as i32)) as u8);
__init[13].mask[0] = (((1 as i32)) as u8);
__init[13].mask[1] = (0 as u8);
__init[13].mask[2] = (0 as u8);
__init[13].mask[3] = (((1 as i32)) as u8);
__init[13].mask[4] = (((1 as i32)) as u8);
__init[13].mask[5] = (((1 as i32)) as u8);
__init[13].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[13].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[14].id[0] = (0 as u8);
__init[14].id[1] = (((255 as i32)) as u8);
__init[14].id[2] = (((255 as i32)) as u8);
__init[14].id[3] = (((128 as i32)) as u8);
__init[14].id[4] = (((102 as i32)) as u8);
__init[14].id[5] = (((3 as i32)) as u8);
__init[14].mask[0] = (((1 as i32)) as u8);
__init[14].mask[1] = (0 as u8);
__init[14].mask[2] = (0 as u8);
__init[14].mask[3] = (((1 as i32)) as u8);
__init[14].mask[4] = (((1 as i32)) as u8);
__init[14].mask[5] = (((1 as i32)) as u8);
__init[14].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[14].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[15].id[0] = (((12 as i32)) as u8);
__init[15].id[1] = (((255 as i32)) as u8);
__init[15].id[2] = (((255 as i32)) as u8);
__init[15].id[3] = (((37 as i32)) as u8);
__init[15].id[4] = (((101 as i32)) as u8);
__init[15].id[5] = (((3 as i32)) as u8);
__init[15].mask[0] = (((1 as i32)) as u8);
__init[15].mask[1] = (0 as u8);
__init[15].mask[2] = (0 as u8);
__init[15].mask[3] = (((1 as i32)) as u8);
__init[15].mask[4] = (((1 as i32)) as u8);
__init[15].mask[5] = (((1 as i32)) as u8);
__init[15].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[15].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[16].id[0] = (((14 as i32)) as u8);
__init[16].id[1] = (((255 as i32)) as u8);
__init[16].id[2] = (((255 as i32)) as u8);
__init[16].id[3] = (((114 as i32)) as u8);
__init[16].id[4] = (((102 as i32)) as u8);
__init[16].id[5] = (((3 as i32)) as u8);
__init[16].mask[0] = (((1 as i32)) as u8);
__init[16].mask[1] = (0 as u8);
__init[16].mask[2] = (0 as u8);
__init[16].mask[3] = (((1 as i32)) as u8);
__init[16].mask[4] = (((1 as i32)) as u8);
__init[16].mask[5] = (((1 as i32)) as u8);
__init[16].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[16].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[17].id[0] = (((32 as i32)) as u8);
__init[17].id[1] = (((255 as i32)) as u8);
__init[17].id[2] = (((255 as i32)) as u8);
__init[17].id[3] = (((35 as i32)) as u8);
__init[17].id[4] = (((101 as i32)) as u8);
__init[17].id[5] = (((3 as i32)) as u8);
__init[17].mask[0] = (((1 as i32)) as u8);
__init[17].mask[1] = (0 as u8);
__init[17].mask[2] = (0 as u8);
__init[17].mask[3] = (((1 as i32)) as u8);
__init[17].mask[4] = (((1 as i32)) as u8);
__init[17].mask[5] = (((1 as i32)) as u8);
__init[17].mmap = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[17].mmap_casc = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[17].hwinfo = (((((&raw mut (NT36523_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[18].id[0] = (((12 as i32)) as u8);
__init[18].id[1] = (((255 as i32)) as u8);
__init[18].id[2] = (((255 as i32)) as u8);
__init[18].id[3] = (((35 as i32)) as u8);
__init[18].id[4] = (((101 as i32)) as u8);
__init[18].id[5] = (((3 as i32)) as u8);
__init[18].mask[0] = (((1 as i32)) as u8);
__init[18].mask[1] = (0 as u8);
__init[18].mask[2] = (0 as u8);
__init[18].mask[3] = (((1 as i32)) as u8);
__init[18].mask[4] = (((1 as i32)) as u8);
__init[18].mask[5] = (((1 as i32)) as u8);
__init[18].mmap = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[18].mmap_casc = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[18].hwinfo = (((((&raw mut (NT36523_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[19].id[0] = (((11 as i32)) as u8);
__init[19].id[1] = (((255 as i32)) as u8);
__init[19].id[2] = (((255 as i32)) as u8);
__init[19].id[3] = (((35 as i32)) as u8);
__init[19].id[4] = (((101 as i32)) as u8);
__init[19].id[5] = (((3 as i32)) as u8);
__init[19].mask[0] = (((1 as i32)) as u8);
__init[19].mask[1] = (0 as u8);
__init[19].mask[2] = (0 as u8);
__init[19].mask[3] = (((1 as i32)) as u8);
__init[19].mask[4] = (((1 as i32)) as u8);
__init[19].mask[5] = (((1 as i32)) as u8);
__init[19].mmap = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[19].mmap_casc = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[19].hwinfo = (((((&raw mut (NT36523_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[20].id[0] = (((10 as i32)) as u8);
__init[20].id[1] = (((255 as i32)) as u8);
__init[20].id[2] = (((255 as i32)) as u8);
__init[20].id[3] = (((35 as i32)) as u8);
__init[20].id[4] = (((101 as i32)) as u8);
__init[20].id[5] = (((3 as i32)) as u8);
__init[20].mask[0] = (((1 as i32)) as u8);
__init[20].mask[1] = (0 as u8);
__init[20].mask[2] = (0 as u8);
__init[20].mask[3] = (((1 as i32)) as u8);
__init[20].mask[4] = (((1 as i32)) as u8);
__init[20].mask[5] = (((1 as i32)) as u8);
__init[20].mmap = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[20].mmap_casc = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[20].hwinfo = (((((&raw mut (NT36523_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[21].id[0] = (((255 as i32)) as u8);
__init[21].id[1] = (((255 as i32)) as u8);
__init[21].id[2] = (((255 as i32)) as u8);
__init[21].id[3] = (((35 as i32)) as u8);
__init[21].id[4] = (((101 as i32)) as u8);
__init[21].id[5] = (((3 as i32)) as u8);
__init[21].mask[0] = (0 as u8);
__init[21].mask[1] = (0 as u8);
__init[21].mask[2] = (0 as u8);
__init[21].mask[3] = (((1 as i32)) as u8);
__init[21].mask[4] = (((1 as i32)) as u8);
__init[21].mask[5] = (((1 as i32)) as u8);
__init[21].mmap = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[21].mmap_casc = (((&raw const (NT36523_memory_map))) as *const nvt_ts_mem_map);
__init[21].hwinfo = (((((&raw mut (NT36523_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[22].id[0] = (((12 as i32)) as u8);
__init[22].id[1] = (((255 as i32)) as u8);
__init[22].id[2] = (((255 as i32)) as u8);
__init[22].id[3] = (((114 as i32)) as u8);
__init[22].id[4] = (((102 as i32)) as u8);
__init[22].id[5] = (((3 as i32)) as u8);
__init[22].mask[0] = (((1 as i32)) as u8);
__init[22].mask[1] = (0 as u8);
__init[22].mask[2] = (0 as u8);
__init[22].mask[3] = (((1 as i32)) as u8);
__init[22].mask[4] = (((1 as i32)) as u8);
__init[22].mask[5] = (((1 as i32)) as u8);
__init[22].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[22].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[23].id[0] = (((255 as i32)) as u8);
__init[23].id[1] = (((255 as i32)) as u8);
__init[23].id[2] = (((255 as i32)) as u8);
__init[23].id[3] = (((38 as i32)) as u8);
__init[23].id[4] = (((101 as i32)) as u8);
__init[23].id[5] = (((3 as i32)) as u8);
__init[23].mask[0] = (0 as u8);
__init[23].mask[1] = (0 as u8);
__init[23].mask[2] = (0 as u8);
__init[23].mask[3] = (((1 as i32)) as u8);
__init[23].mask[4] = (((1 as i32)) as u8);
__init[23].mask[5] = (((1 as i32)) as u8);
__init[23].mmap = (((&raw const (NT36526_memory_map))) as *const nvt_ts_mem_map);
__init[23].hwinfo = (((((&raw mut (NT36526_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[24].id[0] = (((255 as i32)) as u8);
__init[24].id[1] = (((255 as i32)) as u8);
__init[24].id[2] = (((255 as i32)) as u8);
__init[24].id[3] = (((117 as i32)) as u8);
__init[24].id[4] = (((102 as i32)) as u8);
__init[24].id[5] = (((3 as i32)) as u8);
__init[24].mask[0] = (0 as u8);
__init[24].mask[1] = (0 as u8);
__init[24].mask[2] = (0 as u8);
__init[24].mask[3] = (((1 as i32)) as u8);
__init[24].mask[4] = (((1 as i32)) as u8);
__init[24].mask[5] = (((1 as i32)) as u8);
__init[24].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[24].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[25].id[0] = (((11 as i32)) as u8);
__init[25].id[1] = (((255 as i32)) as u8);
__init[25].id[2] = (((255 as i32)) as u8);
__init[25].id[3] = (((114 as i32)) as u8);
__init[25].id[4] = (((102 as i32)) as u8);
__init[25].id[5] = (((3 as i32)) as u8);
__init[25].mask[0] = (((1 as i32)) as u8);
__init[25].mask[1] = (0 as u8);
__init[25].mask[2] = (0 as u8);
__init[25].mask[3] = (((1 as i32)) as u8);
__init[25].mask[4] = (((1 as i32)) as u8);
__init[25].mask[5] = (((1 as i32)) as u8);
__init[25].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[25].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[26].id[0] = (((11 as i32)) as u8);
__init[26].id[1] = (((255 as i32)) as u8);
__init[26].id[2] = (((255 as i32)) as u8);
__init[26].id[3] = (((130 as i32)) as u8);
__init[26].id[4] = (((102 as i32)) as u8);
__init[26].id[5] = (((3 as i32)) as u8);
__init[26].mask[0] = (((1 as i32)) as u8);
__init[26].mask[1] = (0 as u8);
__init[26].mask[2] = (0 as u8);
__init[26].mask[3] = (((1 as i32)) as u8);
__init[26].mask[4] = (((1 as i32)) as u8);
__init[26].mask[5] = (((1 as i32)) as u8);
__init[26].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[26].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[27].id[0] = (((11 as i32)) as u8);
__init[27].id[1] = (((255 as i32)) as u8);
__init[27].id[2] = (((255 as i32)) as u8);
__init[27].id[3] = (((37 as i32)) as u8);
__init[27].id[4] = (((101 as i32)) as u8);
__init[27].id[5] = (((3 as i32)) as u8);
__init[27].mask[0] = (((1 as i32)) as u8);
__init[27].mask[1] = (0 as u8);
__init[27].mask[2] = (0 as u8);
__init[27].mask[3] = (((1 as i32)) as u8);
__init[27].mask[4] = (((1 as i32)) as u8);
__init[27].mask[5] = (((1 as i32)) as u8);
__init[27].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[27].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[28].id[0] = (((10 as i32)) as u8);
__init[28].id[1] = (((255 as i32)) as u8);
__init[28].id[2] = (((255 as i32)) as u8);
__init[28].id[3] = (((114 as i32)) as u8);
__init[28].id[4] = (((101 as i32)) as u8);
__init[28].id[5] = (((3 as i32)) as u8);
__init[28].mask[0] = (((1 as i32)) as u8);
__init[28].mask[1] = (0 as u8);
__init[28].mask[2] = (0 as u8);
__init[28].mask[3] = (((1 as i32)) as u8);
__init[28].mask[4] = (((1 as i32)) as u8);
__init[28].mask[5] = (((1 as i32)) as u8);
__init[28].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[28].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[29].id[0] = (((10 as i32)) as u8);
__init[29].id[1] = (((255 as i32)) as u8);
__init[29].id[2] = (((255 as i32)) as u8);
__init[29].id[3] = (((114 as i32)) as u8);
__init[29].id[4] = (((102 as i32)) as u8);
__init[29].id[5] = (((3 as i32)) as u8);
__init[29].mask[0] = (((1 as i32)) as u8);
__init[29].mask[1] = (0 as u8);
__init[29].mask[2] = (0 as u8);
__init[29].mask[3] = (((1 as i32)) as u8);
__init[29].mask[4] = (((1 as i32)) as u8);
__init[29].mask[5] = (((1 as i32)) as u8);
__init[29].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[29].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[30].id[0] = (((10 as i32)) as u8);
__init[30].id[1] = (((255 as i32)) as u8);
__init[30].id[2] = (((255 as i32)) as u8);
__init[30].id[3] = (((130 as i32)) as u8);
__init[30].id[4] = (((102 as i32)) as u8);
__init[30].id[5] = (((3 as i32)) as u8);
__init[30].mask[0] = (((1 as i32)) as u8);
__init[30].mask[1] = (0 as u8);
__init[30].mask[2] = (0 as u8);
__init[30].mask[3] = (((1 as i32)) as u8);
__init[30].mask[4] = (((1 as i32)) as u8);
__init[30].mask[5] = (((1 as i32)) as u8);
__init[30].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[30].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[31].id[0] = (((10 as i32)) as u8);
__init[31].id[1] = (((255 as i32)) as u8);
__init[31].id[2] = (((255 as i32)) as u8);
__init[31].id[3] = (((112 as i32)) as u8);
__init[31].id[4] = (((102 as i32)) as u8);
__init[31].id[5] = (((3 as i32)) as u8);
__init[31].mask[0] = (((1 as i32)) as u8);
__init[31].mask[1] = (0 as u8);
__init[31].mask[2] = (0 as u8);
__init[31].mask[3] = (((1 as i32)) as u8);
__init[31].mask[4] = (((1 as i32)) as u8);
__init[31].mask[5] = (((1 as i32)) as u8);
__init[31].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[31].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[32].id[0] = (((11 as i32)) as u8);
__init[32].id[1] = (((255 as i32)) as u8);
__init[32].id[2] = (((255 as i32)) as u8);
__init[32].id[3] = (((112 as i32)) as u8);
__init[32].id[4] = (((102 as i32)) as u8);
__init[32].id[5] = (((3 as i32)) as u8);
__init[32].mask[0] = (((1 as i32)) as u8);
__init[32].mask[1] = (0 as u8);
__init[32].mask[2] = (0 as u8);
__init[32].mask[3] = (((1 as i32)) as u8);
__init[32].mask[4] = (((1 as i32)) as u8);
__init[32].mask[5] = (((1 as i32)) as u8);
__init[32].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[32].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[33].id[0] = (((10 as i32)) as u8);
__init[33].id[1] = (((255 as i32)) as u8);
__init[33].id[2] = (((255 as i32)) as u8);
__init[33].id[3] = (((114 as i32)) as u8);
__init[33].id[4] = (((103 as i32)) as u8);
__init[33].id[5] = (((3 as i32)) as u8);
__init[33].mask[0] = (((1 as i32)) as u8);
__init[33].mask[1] = (0 as u8);
__init[33].mask[2] = (0 as u8);
__init[33].mask[3] = (((1 as i32)) as u8);
__init[33].mask[4] = (((1 as i32)) as u8);
__init[33].mask[5] = (((1 as i32)) as u8);
__init[33].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[33].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[34].id[0] = (((85 as i32)) as u8);
__init[34].id[1] = (0 as u8);
__init[34].id[2] = (((255 as i32)) as u8);
__init[34].id[3] = (0 as u8);
__init[34].id[4] = (0 as u8);
__init[34].id[5] = (0 as u8);
__init[34].mask[0] = (((1 as i32)) as u8);
__init[34].mask[1] = (((1 as i32)) as u8);
__init[34].mask[2] = (0 as u8);
__init[34].mask[3] = (((1 as i32)) as u8);
__init[34].mask[4] = (((1 as i32)) as u8);
__init[34].mask[5] = (((1 as i32)) as u8);
__init[34].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[34].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[35].id[0] = (((85 as i32)) as u8);
__init[35].id[1] = (((114 as i32)) as u8);
__init[35].id[2] = (((255 as i32)) as u8);
__init[35].id[3] = (0 as u8);
__init[35].id[4] = (0 as u8);
__init[35].id[5] = (0 as u8);
__init[35].mask[0] = (((1 as i32)) as u8);
__init[35].mask[1] = (((1 as i32)) as u8);
__init[35].mask[2] = (0 as u8);
__init[35].mask[3] = (((1 as i32)) as u8);
__init[35].mask[4] = (((1 as i32)) as u8);
__init[35].mask[5] = (((1 as i32)) as u8);
__init[35].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[35].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[36].id[0] = (((170 as i32)) as u8);
__init[36].id[1] = (0 as u8);
__init[36].id[2] = (((255 as i32)) as u8);
__init[36].id[3] = (0 as u8);
__init[36].id[4] = (0 as u8);
__init[36].id[5] = (0 as u8);
__init[36].mask[0] = (((1 as i32)) as u8);
__init[36].mask[1] = (((1 as i32)) as u8);
__init[36].mask[2] = (0 as u8);
__init[36].mask[3] = (((1 as i32)) as u8);
__init[36].mask[4] = (((1 as i32)) as u8);
__init[36].mask[5] = (((1 as i32)) as u8);
__init[36].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[36].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[37].id[0] = (((170 as i32)) as u8);
__init[37].id[1] = (((114 as i32)) as u8);
__init[37].id[2] = (((255 as i32)) as u8);
__init[37].id[3] = (0 as u8);
__init[37].id[4] = (0 as u8);
__init[37].id[5] = (0 as u8);
__init[37].mask[0] = (((1 as i32)) as u8);
__init[37].mask[1] = (((1 as i32)) as u8);
__init[37].mask[2] = (0 as u8);
__init[37].mask[3] = (((1 as i32)) as u8);
__init[37].mask[4] = (((1 as i32)) as u8);
__init[37].mask[5] = (((1 as i32)) as u8);
__init[37].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[37].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[38].id[0] = (((255 as i32)) as u8);
__init[38].id[1] = (((255 as i32)) as u8);
__init[38].id[2] = (((255 as i32)) as u8);
__init[38].id[3] = (((114 as i32)) as u8);
__init[38].id[4] = (((103 as i32)) as u8);
__init[38].id[5] = (((3 as i32)) as u8);
__init[38].mask[0] = (0 as u8);
__init[38].mask[1] = (0 as u8);
__init[38].mask[2] = (0 as u8);
__init[38].mask[3] = (((1 as i32)) as u8);
__init[38].mask[4] = (((1 as i32)) as u8);
__init[38].mask[5] = (((1 as i32)) as u8);
__init[38].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[38].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[39].id[0] = (((255 as i32)) as u8);
__init[39].id[1] = (((255 as i32)) as u8);
__init[39].id[2] = (((255 as i32)) as u8);
__init[39].id[3] = (((112 as i32)) as u8);
__init[39].id[4] = (((102 as i32)) as u8);
__init[39].id[5] = (((3 as i32)) as u8);
__init[39].mask[0] = (0 as u8);
__init[39].mask[1] = (0 as u8);
__init[39].mask[2] = (0 as u8);
__init[39].mask[3] = (((1 as i32)) as u8);
__init[39].mask[4] = (((1 as i32)) as u8);
__init[39].mask[5] = (((1 as i32)) as u8);
__init[39].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[39].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[40].id[0] = (((255 as i32)) as u8);
__init[40].id[1] = (((255 as i32)) as u8);
__init[40].id[2] = (((255 as i32)) as u8);
__init[40].id[3] = (((112 as i32)) as u8);
__init[40].id[4] = (((103 as i32)) as u8);
__init[40].id[5] = (((3 as i32)) as u8);
__init[40].mask[0] = (0 as u8);
__init[40].mask[1] = (0 as u8);
__init[40].mask[2] = (0 as u8);
__init[40].mask[3] = (((1 as i32)) as u8);
__init[40].mask[4] = (((1 as i32)) as u8);
__init[40].mask[5] = (((1 as i32)) as u8);
__init[40].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[40].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[41].id[0] = (((255 as i32)) as u8);
__init[41].id[1] = (((255 as i32)) as u8);
__init[41].id[2] = (((255 as i32)) as u8);
__init[41].id[3] = (((114 as i32)) as u8);
__init[41].id[4] = (((102 as i32)) as u8);
__init[41].id[5] = (((3 as i32)) as u8);
__init[41].mask[0] = (0 as u8);
__init[41].mask[1] = (0 as u8);
__init[41].mask[2] = (0 as u8);
__init[41].mask[3] = (((1 as i32)) as u8);
__init[41].mask[4] = (((1 as i32)) as u8);
__init[41].mask[5] = (((1 as i32)) as u8);
__init[41].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[41].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[42].id[0] = (((255 as i32)) as u8);
__init[42].id[1] = (((255 as i32)) as u8);
__init[42].id[2] = (((255 as i32)) as u8);
__init[42].id[3] = (((37 as i32)) as u8);
__init[42].id[4] = (((101 as i32)) as u8);
__init[42].id[5] = (((3 as i32)) as u8);
__init[42].mask[0] = (0 as u8);
__init[42].mask[1] = (0 as u8);
__init[42].mask[2] = (0 as u8);
__init[42].mask[3] = (((1 as i32)) as u8);
__init[42].mask[4] = (((1 as i32)) as u8);
__init[42].mask[5] = (((1 as i32)) as u8);
__init[42].mmap = (((&raw const (NT36525_memory_map))) as *const nvt_ts_mem_map);
__init[42].hwinfo = (((((&raw mut (NT36525_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[43].id[0] = (((255 as i32)) as u8);
__init[43].id[1] = (((255 as i32)) as u8);
__init[43].id[2] = (((255 as i32)) as u8);
__init[43].id[3] = (((118 as i32)) as u8);
__init[43].id[4] = (((102 as i32)) as u8);
__init[43].id[5] = (((3 as i32)) as u8);
__init[43].mask[0] = (0 as u8);
__init[43].mask[1] = (0 as u8);
__init[43].mask[2] = (0 as u8);
__init[43].mask[3] = (((1 as i32)) as u8);
__init[43].mask[4] = (((1 as i32)) as u8);
__init[43].mask[5] = (((1 as i32)) as u8);
__init[43].mmap = (((&raw const (NT36676F_memory_map))) as *const nvt_ts_mem_map);
__init[43].hwinfo = (((((&raw mut (NT36676F_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init } };
    pub static NT38771_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((201728 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((192200 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((192200 as i32)) as u32);
__init.BASELINE_ADDR = (((197800 as i32)) as u32);
__init.DIFF_PIPE0_ADDR = (((194600 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((196200 as i32)) as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (((177600 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((177664 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258306 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258316 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((260024 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((261000 as i32)) as u32);
__init.BLD_DES_ADDR = (((258312 as i32)) as u32);
__init.ILM_DES_ADDR = (((260020 as i32)) as u32);
__init.DLM_DES_ADDR = (((260996 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((260028 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((261004 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((261052 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((261056 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258319 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258343 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258345 as i32)) as u32);
__init.XM_HTC_POLL_INFO_ADDR = (((154432 as i32)) as u32);
__init } };
    pub static mut NT38771_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (((1 as i32)) as u8);
__init.bld_multi_header = (((2 as i32)) as u8);
__init.use_gcm = ((1 as i32)) != 0;
__init.hw_regs = (((&raw const (hw_reg_addr_info_nt38771))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static hw_reg_addr_info_nt38771: nvt_ts_hw_reg_addr_info = unsafe { { let mut __init: nvt_ts_hw_reg_addr_info = core::mem::zeroed();
__init.chip_ver_trim_addr = (((258052 as i32)) as u32);
__init.swrst_sif_addr = (((258302 as i32)) as u32);
__init.bld_spe_pups_addr = (((258346 as i32)) as u32);
__init } };
    pub static NT36536_single_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((1247488 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((1103688 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((1103688 as i32)) as u32);
__init.BASELINE_ADDR = (((1098568 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((1170256 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((1175376 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.PEN_2D_BL_TIP_X_ADDR = (((1185616 as i32)) as u32);
__init.PEN_2D_BL_TIP_Y_ADDR = (((1186192 as i32)) as u32);
__init.PEN_2D_BL_RING_X_ADDR = (((1187344 as i32)) as u32);
__init.PEN_2D_BL_RING_Y_ADDR = (((1187920 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_X_ADDR = (((1116948 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_Y_ADDR = (((1117524 as i32)) as u32);
__init.PEN_2D_DIFF_RING_X_ADDR = (((1118676 as i32)) as u32);
__init.PEN_2D_DIFF_RING_Y_ADDR = (((1119252 as i32)) as u32);
__init.PEN_2D_RAW_TIP_X_ADDR = (((1120980 as i32)) as u32);
__init.PEN_2D_RAW_TIP_Y_ADDR = (((1121556 as i32)) as u32);
__init.PEN_2D_RAW_RING_X_ADDR = (((1122708 as i32)) as u32);
__init.PEN_2D_RAW_RING_Y_ADDR = (((1123284 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_X_ADDR = (((1248000 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_Y_ADDR = (((1248144 as i32)) as u32);
__init.PEN_1D_DIFF_RING_X_ADDR = (((1248288 as i32)) as u32);
__init.PEN_1D_DIFF_RING_Y_ADDR = (((1248432 as i32)) as u32);
__init.ENB_CASC_REG.addr = (((2076972 as i32)) as u32);
__init.ENB_CASC_REG.mask = (((1 as i32)) as u8);
__init.MMAP_HISTORY_EVENT0 = (((1231660 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((1231724 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((2077965 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((2078213 as i32)) as u32);
__init.TX_AUTO_COPY_EN = (((2082853 as i32)) as u32);
__init.SPI_DMA_TX_INFO = (((2082836 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((2077976 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((2083892 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((2083908 as i32)) as u32);
__init.BLD_DES_ADDR = (((2077972 as i32)) as u32);
__init.ILM_DES_ADDR = (((2083888 as i32)) as u32);
__init.DLM_DES_ADDR = (((2083904 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((2083896 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((2083912 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((2083964 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((2083968 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((2077979 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((2078002 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((2078004 as i32)) as u32);
__init } };
    pub static NT36536_cascade_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((1258240 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((1096352 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((1096352 as i32)) as u32);
__init.BASELINE_ADDR = (((1089440 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((1212016 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((1218928 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.PEN_2D_BL_TIP_X_ADDR = (((1117088 as i32)) as u32);
__init.PEN_2D_BL_TIP_Y_ADDR = (((1118240 as i32)) as u32);
__init.PEN_2D_BL_RING_X_ADDR = (((1119392 as i32)) as u32);
__init.PEN_2D_BL_RING_Y_ADDR = (((1120544 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_X_ADDR = (((1124000 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_Y_ADDR = (((1125152 as i32)) as u32);
__init.PEN_2D_DIFF_RING_X_ADDR = (((1126304 as i32)) as u32);
__init.PEN_2D_DIFF_RING_Y_ADDR = (((1127456 as i32)) as u32);
__init.PEN_2D_RAW_TIP_X_ADDR = (((1248000 as i32)) as u32);
__init.PEN_2D_RAW_TIP_Y_ADDR = (((1249168 as i32)) as u32);
__init.PEN_2D_RAW_RING_X_ADDR = (((1250336 as i32)) as u32);
__init.PEN_2D_RAW_RING_Y_ADDR = (((1251504 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_X_ADDR = (((1252672 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_Y_ADDR = (((1252816 as i32)) as u32);
__init.PEN_1D_DIFF_RING_X_ADDR = (((1252960 as i32)) as u32);
__init.PEN_1D_DIFF_RING_Y_ADDR = (((1253104 as i32)) as u32);
__init.ENB_CASC_REG.addr = (((2076972 as i32)) as u32);
__init.ENB_CASC_REG.mask = (((1 as i32)) as u8);
__init.MMAP_HISTORY_EVENT0 = (((1199484 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((1199548 as i32)) as u32);
__init.MMAP_HISTORY_EVENT0_ICS = (((1199616 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1_ICS = (((1199680 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((2077965 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((2078213 as i32)) as u32);
__init.TX_AUTO_COPY_EN = (((2082853 as i32)) as u32);
__init.SPI_DMA_TX_INFO = (((2082836 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((2077976 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((2083892 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((2083908 as i32)) as u32);
__init.BLD_DES_ADDR = (((2077972 as i32)) as u32);
__init.ILM_DES_ADDR = (((2083888 as i32)) as u32);
__init.DLM_DES_ADDR = (((2083904 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((2083896 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((2083912 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((2083964 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((2083968 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((2077979 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((2078002 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((2078004 as i32)) as u32);
__init.XM_HTC_POLL_INFO_ADDR = (((1089400 as i32)) as u32);
__init } };
    pub static mut NT36536_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (((2 as i32)) as u8);
__init.bld_multi_header = (((1 as i32)) as u8);
__init.use_gcm = ((1 as i32)) != 0;
__init.hw_regs = (((&raw const (hw_reg_addr_info))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static hw_reg_addr_info: nvt_ts_hw_reg_addr_info = unsafe { { let mut __init: nvt_ts_hw_reg_addr_info = core::mem::zeroed();
__init.chip_ver_trim_addr = (((2076932 as i32)) as u32);
__init.swrst_sif_addr = (((2077758 as i32)) as u32);
__init.bld_spe_pups_addr = (((2078005 as i32)) as u32);
__init } };
    pub static NT36523D_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((173568 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((176000 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((176000 as i32)) as u32);
__init.BASELINE_ADDR = (((186512 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((191512 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((193112 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.PEN_2D_BL_TIP_X_ADDR = (((204784 as i32)) as u32);
__init.PEN_2D_BL_TIP_Y_ADDR = (((204944 as i32)) as u32);
__init.PEN_2D_BL_RING_X_ADDR = (((205104 as i32)) as u32);
__init.PEN_2D_BL_RING_Y_ADDR = (((205264 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_X_ADDR = (((205424 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_Y_ADDR = (((205584 as i32)) as u32);
__init.PEN_2D_DIFF_RING_X_ADDR = (((205744 as i32)) as u32);
__init.PEN_2D_DIFF_RING_Y_ADDR = (((205904 as i32)) as u32);
__init.PEN_2D_RAW_TIP_X_ADDR = (((207024 as i32)) as u32);
__init.PEN_2D_RAW_TIP_Y_ADDR = (((207184 as i32)) as u32);
__init.PEN_2D_RAW_RING_X_ADDR = (((207344 as i32)) as u32);
__init.PEN_2D_RAW_RING_Y_ADDR = (((207504 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_X_ADDR = (((206704 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_Y_ADDR = (((206784 as i32)) as u32);
__init.PEN_1D_DIFF_RING_X_ADDR = (((206864 as i32)) as u32);
__init.PEN_1D_DIFF_RING_Y_ADDR = (((206944 as i32)) as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (((202868 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((202932 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258360 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258358 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init } };
    pub static mut NT36523D_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_old_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static hw_reg_addr_info_old_w_isp: nvt_ts_hw_reg_addr_info = unsafe { { let mut __init: nvt_ts_hw_reg_addr_info = core::mem::zeroed();
__init.chip_ver_trim_addr = (((258052 as i32)) as u32);
__init.swrst_sif_addr = (((258302 as i32)) as u32);
__init.bld_spe_pups_addr = (((258357 as i32)) as u32);
__init } };
    pub static NT36528A_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((142592 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((147456 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((147456 as i32)) as u32);
__init.BASELINE_ADDR = (((133504 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((132224 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((148608 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (((139520 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((139584 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259781 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258360 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258358 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init } };
    pub static mut NT36528A_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_old_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36675_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((142592 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((147456 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((147456 as i32)) as u32);
__init.BASELINE_ADDR = (((138128 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((134240 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((150624 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (((146704 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((146768 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258360 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258358 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init } };
    pub static mut NT36675_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_old_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36532_single_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((1202176 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((1098220 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((1098220 as i32)) as u32);
__init.BASELINE_ADDR = (((1094124 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((1163204 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((1167300 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.PEN_2D_BL_TIP_X_ADDR = (((1172972 as i32)) as u32);
__init.PEN_2D_BL_TIP_Y_ADDR = (((1207296 as i32)) as u32);
__init.PEN_2D_BL_RING_X_ADDR = (((1173484 as i32)) as u32);
__init.PEN_2D_BL_RING_Y_ADDR = (((1207808 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_X_ADDR = (((1171948 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_Y_ADDR = (((1173996 as i32)) as u32);
__init.PEN_2D_DIFF_RING_X_ADDR = (((1172460 as i32)) as u32);
__init.PEN_2D_DIFF_RING_Y_ADDR = (((1174508 as i32)) as u32);
__init.PEN_2D_RAW_TIP_X_ADDR = (((1182956 as i32)) as u32);
__init.PEN_2D_RAW_TIP_Y_ADDR = (((1183484 as i32)) as u32);
__init.PEN_2D_RAW_RING_X_ADDR = (((1184012 as i32)) as u32);
__init.PEN_2D_RAW_RING_Y_ADDR = (((1184540 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_X_ADDR = (((1206784 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_Y_ADDR = (((1206912 as i32)) as u32);
__init.PEN_1D_DIFF_RING_X_ADDR = (((1207040 as i32)) as u32);
__init.PEN_1D_DIFF_RING_Y_ADDR = (((1207168 as i32)) as u32);
__init.ENB_CASC_REG.addr = (((2076972 as i32)) as u32);
__init.ENB_CASC_REG.mask = (((1 as i32)) as u8);
__init.MMAP_HISTORY_EVENT0 = (((1190192 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((1190256 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((2077965 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((2078213 as i32)) as u32);
__init.TX_AUTO_COPY_EN = (((2083109 as i32)) as u32);
__init.SPI_DMA_TX_INFO = (((2083092 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((2078008 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((2077976 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((2078000 as i32)) as u32);
__init.BLD_DES_ADDR = (((2077972 as i32)) as u32);
__init.ILM_DES_ADDR = (((2077992 as i32)) as u32);
__init.DLM_DES_ADDR = (((2077996 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((2077952 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((2077956 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((2077984 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((2077988 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((2078006 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((2078003 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((2078004 as i32)) as u32);
__init } };
    pub static NT36532_cascade_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((1164288 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((1094144 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((1094144 as i32)) as u32);
__init.BASELINE_ADDR = (((1089024 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((1212736 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((1217856 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.PEN_2D_BL_TIP_X_ADDR = (((1112384 as i32)) as u32);
__init.PEN_2D_BL_TIP_Y_ADDR = (((1113408 as i32)) as u32);
__init.PEN_2D_BL_RING_X_ADDR = (((1114432 as i32)) as u32);
__init.PEN_2D_BL_RING_Y_ADDR = (((1115456 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_X_ADDR = (((1118528 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_Y_ADDR = (((1119552 as i32)) as u32);
__init.PEN_2D_DIFF_RING_X_ADDR = (((1120576 as i32)) as u32);
__init.PEN_2D_DIFF_RING_Y_ADDR = (((1121600 as i32)) as u32);
__init.PEN_2D_RAW_TIP_X_ADDR = (((1207808 as i32)) as u32);
__init.PEN_2D_RAW_TIP_Y_ADDR = (((1208848 as i32)) as u32);
__init.PEN_2D_RAW_RING_X_ADDR = (((1209888 as i32)) as u32);
__init.PEN_2D_RAW_RING_Y_ADDR = (((1210928 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_X_ADDR = (((1211968 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_Y_ADDR = (((1212096 as i32)) as u32);
__init.PEN_1D_DIFF_RING_X_ADDR = (((1212224 as i32)) as u32);
__init.PEN_1D_DIFF_RING_Y_ADDR = (((1212352 as i32)) as u32);
__init.ENB_CASC_REG.addr = (((2076972 as i32)) as u32);
__init.ENB_CASC_REG.mask = (((1 as i32)) as u8);
__init.MMAP_HISTORY_EVENT0 = (((1186556 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((1186620 as i32)) as u32);
__init.MMAP_HISTORY_EVENT0_ICS = (((1186688 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1_ICS = (((1186752 as i32)) as u32);
__init.FW_FLOW_DEBUG_MESSAGE_ADDR = (((1202512 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((2077965 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((2078213 as i32)) as u32);
__init.TX_AUTO_COPY_EN = (((2083109 as i32)) as u32);
__init.SPI_DMA_TX_INFO = (((2083092 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((2078008 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((2077976 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((2078000 as i32)) as u32);
__init.BLD_DES_ADDR = (((2077972 as i32)) as u32);
__init.ILM_DES_ADDR = (((2077992 as i32)) as u32);
__init.DLM_DES_ADDR = (((2077996 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((2077952 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((2077956 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((2077984 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((2077988 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((2078006 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((2078003 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((2078004 as i32)) as u32);
__init.XM_HTC_POLL_INFO_ADDR = (((1086424 as i32)) as u32);
__init } };
    pub static mut NT36532_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (((2 as i32)) as u8);
__init.bld_multi_header = (0 as u8);
__init.use_gcm = ((1 as i32)) != 0;
__init.hw_regs = (((&raw const (hw_reg_addr_info))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36523N_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((195840 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((200608 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((200608 as i32)) as u32);
__init.BASELINE_ADDR = (((222480 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((226280 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((229480 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.PEN_2D_BL_TIP_X_ADDR = (((170122 as i32)) as u32);
__init.PEN_2D_BL_TIP_Y_ADDR = (((170522 as i32)) as u32);
__init.PEN_2D_BL_RING_X_ADDR = (((170922 as i32)) as u32);
__init.PEN_2D_BL_RING_Y_ADDR = (((171322 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_X_ADDR = (((171722 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_Y_ADDR = (((172122 as i32)) as u32);
__init.PEN_2D_DIFF_RING_X_ADDR = (((172522 as i32)) as u32);
__init.PEN_2D_DIFF_RING_Y_ADDR = (((172922 as i32)) as u32);
__init.PEN_2D_RAW_TIP_X_ADDR = (((173322 as i32)) as u32);
__init.PEN_2D_RAW_TIP_Y_ADDR = (((173722 as i32)) as u32);
__init.PEN_2D_RAW_RING_X_ADDR = (((174122 as i32)) as u32);
__init.PEN_2D_RAW_RING_Y_ADDR = (((174522 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_X_ADDR = (((174922 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_Y_ADDR = (((175022 as i32)) as u32);
__init.PEN_1D_DIFF_RING_X_ADDR = (((175122 as i32)) as u32);
__init.PEN_1D_DIFF_RING_Y_ADDR = (((175222 as i32)) as u32);
__init.ENB_CASC_REG.addr = (((258092 as i32)) as u32);
__init.ENB_CASC_REG.mask = (((1 as i32)) as u8);
__init.MMAP_HISTORY_EVENT0 = (((232788 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((232852 as i32)) as u32);
__init.MMAP_HISTORY_EVENT0_ICS = (((235264 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1_ICS = (((235328 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.TX_AUTO_COPY_EN = (((260072 as i32)) as u32);
__init.SPI_DMA_TX_INFO = (((260081 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258360 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258358 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init.SPI_DMA_VAL_ADDR = (((260048 as i32)) as u32);
__init } };
    pub static mut NT36523_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (((1 as i32)) as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_old_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36528_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((142592 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((147456 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((147456 as i32)) as u32);
__init.BASELINE_ADDR = (((137344 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((133888 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((150272 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (((145256 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((145320 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258360 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258358 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init } };
    pub static mut NT36528_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_old_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36672A_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((138240 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((131072 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((143360 as i32)) as u32);
__init.BASELINE_ADDR = (((134140 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (((146428 as i32)) as u32);
__init.DIFF_PIPE0_ADDR = (((132828 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((145116 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (((132368 as i32)) as u32);
__init.RAW_BTN_PIPE1_ADDR = (((144656 as i32)) as u32);
__init.DIFF_BTN_PIPE0_ADDR = (((134128 as i32)) as u32);
__init.DIFF_BTN_PIPE1_ADDR = (((146416 as i32)) as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (((137430 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((150317 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258318 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258354 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init } };
    pub static mut NT36672A_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((1 as i32)) as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_old_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36523_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((196096 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((200608 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((200608 as i32)) as u32);
__init.BASELINE_ADDR = (((222480 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((226280 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((229480 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.PEN_2D_BL_TIP_X_ADDR = (((170122 as i32)) as u32);
__init.PEN_2D_BL_TIP_Y_ADDR = (((170522 as i32)) as u32);
__init.PEN_2D_BL_RING_X_ADDR = (((170922 as i32)) as u32);
__init.PEN_2D_BL_RING_Y_ADDR = (((171322 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_X_ADDR = (((171722 as i32)) as u32);
__init.PEN_2D_DIFF_TIP_Y_ADDR = (((172122 as i32)) as u32);
__init.PEN_2D_DIFF_RING_X_ADDR = (((172522 as i32)) as u32);
__init.PEN_2D_DIFF_RING_Y_ADDR = (((172922 as i32)) as u32);
__init.PEN_2D_RAW_TIP_X_ADDR = (((173322 as i32)) as u32);
__init.PEN_2D_RAW_TIP_Y_ADDR = (((173722 as i32)) as u32);
__init.PEN_2D_RAW_RING_X_ADDR = (((174122 as i32)) as u32);
__init.PEN_2D_RAW_RING_Y_ADDR = (((174522 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_X_ADDR = (((174922 as i32)) as u32);
__init.PEN_1D_DIFF_TIP_Y_ADDR = (((175022 as i32)) as u32);
__init.PEN_1D_DIFF_RING_X_ADDR = (((175122 as i32)) as u32);
__init.PEN_1D_DIFF_RING_Y_ADDR = (((175222 as i32)) as u32);
__init.ENB_CASC_REG.addr = (((258092 as i32)) as u32);
__init.ENB_CASC_REG.mask = (((1 as i32)) as u8);
__init.MMAP_HISTORY_EVENT0 = (((232788 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((232852 as i32)) as u32);
__init.MMAP_HISTORY_EVENT0_ICS = (((235264 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1_ICS = (((235328 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.TX_AUTO_COPY_EN = (((260072 as i32)) as u32);
__init.SPI_DMA_TX_INFO = (((260081 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258360 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258358 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init } };
    pub static NT36526_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((142592 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((147456 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((147456 as i32)) as u32);
__init.BASELINE_ADDR = (((137048 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (0 as u32);
__init.DIFF_PIPE0_ADDR = (((133808 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((150192 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (0 as u32);
__init.RAW_BTN_PIPE1_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE0_ADDR = (0 as u32);
__init.DIFF_BTN_PIPE1_ADDR = (0 as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (((146488 as i32)) as u32);
__init.MMAP_HISTORY_EVENT1 = (((146552 as i32)) as u32);
__init.BOOT_RDY_ADDR = (((258317 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (((259845 as i32)) as u32);
__init.BLD_LENGTH_ADDR = (((258360 as i32)) as u32);
__init.ILM_LENGTH_ADDR = (((258328 as i32)) as u32);
__init.DLM_LENGTH_ADDR = (((258352 as i32)) as u32);
__init.BLD_DES_ADDR = (((258324 as i32)) as u32);
__init.ILM_DES_ADDR = (((258344 as i32)) as u32);
__init.DLM_DES_ADDR = (((258348 as i32)) as u32);
__init.G_ILM_CHECKSUM_ADDR = (((258304 as i32)) as u32);
__init.G_DLM_CHECKSUM_ADDR = (((258308 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((258336 as i32)) as u32);
__init.R_DLM_CHECKSUM_ADDR = (((258340 as i32)) as u32);
__init.DMA_CRC_EN_ADDR = (((258358 as i32)) as u32);
__init.BLD_ILM_DLM_CRC_ADDR = (((258355 as i32)) as u32);
__init.DMA_CRC_FLAG_ADDR = (((258356 as i32)) as u32);
__init } };
    pub static mut NT36526_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (((2 as i32)) as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_old_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36772_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((73216 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((65536 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((73728 as i32)) as u32);
__init.BASELINE_ADDR = (((69232 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (((77424 as i32)) as u32);
__init.DIFF_PIPE0_ADDR = (((67632 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((75824 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (((69216 as i32)) as u32);
__init.RAW_BTN_PIPE1_ADDR = (((77408 as i32)) as u32);
__init.DIFF_BTN_PIPE0_ADDR = (((69224 as i32)) as u32);
__init.DIFF_BTN_PIPE1_ADDR = (((77416 as i32)) as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (0 as u32);
__init.MMAP_HISTORY_EVENT1 = (0 as u32);
__init.BOOT_RDY_ADDR = (((127297 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (0 as u32);
__init.POR_CD_ADDR = (((128540 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((114432 as i32)) as u32);
__init } };
    pub static mut NT36772_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (0 as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_legacy_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static hw_reg_addr_info_legacy_w_isp: nvt_ts_hw_reg_addr_info = unsafe { { let mut __init: nvt_ts_hw_reg_addr_info = core::mem::zeroed();
__init.chip_ver_trim_addr = (((128590 as i32)) as u32);
__init.swrst_sif_addr = (((127002 as i32)) as u32);
__init.bld_spe_pups_addr = (0 as u32);
__init } };
    pub static NT36525_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((72192 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((65536 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((73728 as i32)) as u32);
__init.BASELINE_ADDR = (((68360 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (((76552 as i32)) as u32);
__init.DIFF_PIPE0_ADDR = (((67148 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((75340 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (((67124 as i32)) as u32);
__init.RAW_BTN_PIPE1_ADDR = (((75316 as i32)) as u32);
__init.DIFF_BTN_PIPE0_ADDR = (((68348 as i32)) as u32);
__init.DIFF_BTN_PIPE1_ADDR = (((76540 as i32)) as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (0 as u32);
__init.MMAP_HISTORY_EVENT1 = (0 as u32);
__init.BOOT_RDY_ADDR = (((127297 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (0 as u32);
__init.POR_CD_ADDR = (((128540 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((114432 as i32)) as u32);
__init } };
    pub static mut NT36525_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (0 as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_legacy_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static NT36676F_memory_map: nvt_ts_mem_map = unsafe { { let mut __init: nvt_ts_mem_map = core::mem::zeroed();
__init.EVENT_BUF_ADDR = (((72192 as i32)) as u32);
__init.RAW_PIPE0_ADDR = (((65536 as i32)) as u32);
__init.RAW_PIPE1_ADDR = (((73728 as i32)) as u32);
__init.BASELINE_ADDR = (((68360 as i32)) as u32);
__init.BASELINE_BTN_ADDR = (((76552 as i32)) as u32);
__init.DIFF_PIPE0_ADDR = (((67148 as i32)) as u32);
__init.DIFF_PIPE1_ADDR = (((75340 as i32)) as u32);
__init.RAW_BTN_PIPE0_ADDR = (((67124 as i32)) as u32);
__init.RAW_BTN_PIPE1_ADDR = (((75316 as i32)) as u32);
__init.DIFF_BTN_PIPE0_ADDR = (((68348 as i32)) as u32);
__init.DIFF_BTN_PIPE1_ADDR = (((76540 as i32)) as u32);
__init.ENB_CASC_REG.addr = (0 as u32);
__init.ENB_CASC_REG.mask = (0 as u8);
__init.MMAP_HISTORY_EVENT0 = (0 as u32);
__init.MMAP_HISTORY_EVENT1 = (0 as u32);
__init.BOOT_RDY_ADDR = (((127297 as i32)) as u32);
__init.ACI_ERR_CLR_ADDR = (0 as u32);
__init.POR_CD_ADDR = (((128540 as i32)) as u32);
__init.R_ILM_CHECKSUM_ADDR = (((114432 as i32)) as u32);
__init } };
    pub static mut NT36676F_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.hw_crc = (0 as u8);
__init.auto_copy = (0 as u8);
__init.bld_multi_header = (0 as u8);
__init.hw_regs = (((&raw const (hw_reg_addr_info_legacy_w_isp))) as *const nvt_ts_hw_reg_addr_info);
__init } };
    pub static mut hardware_operation: hardware_operation = unsafe { core::mem::zeroed() };
    pub static mut hardware_param: hardware_param = unsafe { core::mem::zeroed() };
    pub static mut touch_mode: [[i32; 5]; 38] = [[0 as i32; 5]; 38];
    pub static tpdbg_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(tpdbg_open);
__init.read = Some(tpdbg_read);
__init.write = Some(tpdbg_write);
__init.release = Some(tpdbg_release);
__init } };
    pub static nvt_ts_id: [spi_device_id; 2] = unsafe { { let mut __init: [spi_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 78u8;
__init[0].name[1] = 86u8;
__init[0].name[2] = 84u8;
__init[0].name[3] = 45u8;
__init[0].name[4] = 116u8;
__init[0].name[5] = 115u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static mut nvt_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 110u8;
__init[0].compatible[1] = 111u8;
__init[0].compatible[2] = 118u8;
__init[0].compatible[3] = 97u8;
__init[0].compatible[4] = 116u8;
__init[0].compatible[5] = 101u8;
__init[0].compatible[6] = 107u8;
__init[0].compatible[7] = 44u8;
__init[0].compatible[8] = 78u8;
__init[0].compatible[9] = 86u8;
__init[0].compatible[10] = 84u8;
__init[0].compatible[11] = 45u8;
__init[0].compatible[12] = 116u8;
__init[0].compatible[13] = 115u8;
__init[0].compatible[14] = 45u8;
__init[0].compatible[15] = 115u8;
__init[0].compatible[16] = 112u8;
__init[0].compatible[17] = 105u8;
__init } };
    pub static nvt_dev_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(nvt_pm_suspend);
__init.resume = Some(nvt_pm_resume);
__init } };
    pub static mut nvt_spi_driver: spi_driver = unsafe { { let mut __init: spi_driver = core::mem::zeroed();
__init.probe = Some(nvt_ts_probe);
__init.remove = Some(nvt_ts_remove);
__init.id_table = (((&raw const (nvt_ts_id))) as *const spi_device_id);
__init.driver.name = ((b"NVT-ts\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((((&raw mut (nvt_match_table))) as *mut of_device_id)) as *const of_device_id);
__init.driver.pm = (((&raw const (nvt_dev_pm_ops))) as *const dev_pm_ops);
__init } };
}
use __globals::htc_ic_mode;
pub use __globals::ts;
pub use __globals::nvt_fwu_wq;
pub use __globals::ENG_RST_ADDR;
pub use __globals::SPI_RD_FAST_ADDR;
use __globals::edge_filter_params;
pub use __globals::gesture_key_array;
use __globals::bTouchIsAwake;
use __globals::NVT_proc_entry;
use __globals::nvt_flash_fops;
use __globals::recovery_cnt;
use __globals::thp_cnt;
use __globals::trim_id_table;
use __globals::NT38771_memory_map;
use __globals::NT38771_hw_info;
use __globals::hw_reg_addr_info_nt38771;
use __globals::NT36536_single_memory_map;
use __globals::NT36536_cascade_memory_map;
use __globals::NT36536_hw_info;
use __globals::hw_reg_addr_info;
use __globals::NT36523D_memory_map;
use __globals::NT36523D_hw_info;
use __globals::hw_reg_addr_info_old_w_isp;
use __globals::NT36528A_memory_map;
use __globals::NT36528A_hw_info;
use __globals::NT36675_memory_map;
use __globals::NT36675_hw_info;
use __globals::NT36532_single_memory_map;
use __globals::NT36532_cascade_memory_map;
use __globals::NT36532_hw_info;
use __globals::NT36523N_memory_map;
use __globals::NT36523_hw_info;
use __globals::NT36528_memory_map;
use __globals::NT36528_hw_info;
use __globals::NT36672A_memory_map;
use __globals::NT36672A_hw_info;
use __globals::NT36523_memory_map;
use __globals::NT36526_memory_map;
use __globals::NT36526_hw_info;
use __globals::NT36772_memory_map;
use __globals::NT36772_hw_info;
use __globals::hw_reg_addr_info_legacy_w_isp;
use __globals::NT36525_memory_map;
use __globals::NT36525_hw_info;
use __globals::NT36676F_memory_map;
use __globals::NT36676F_hw_info;
use __globals::hardware_operation;
use __globals::hardware_param;
use __globals::touch_mode;
use __globals::tpdbg_ops;
use __globals::nvt_ts_id;
use __globals::nvt_match_table;
use __globals::nvt_dev_pm_ops;
use __globals::nvt_spi_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, nvt_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, nvt_driver_exit");

// source line 162
unsafe extern "C" fn nvt_edge_filter_params_valid(mut p: *const i32, mut entries: i32) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (entries))) { break '__kf_loop_1; }
            let mut z: *const i32 = (p).wrapping_offset((((i).wrapping_mul((8 as i32)))) as isize);
            if (((((*(z).wrapping_offset(((2 as i32)) as isize))) > ((*(z).wrapping_offset(((4 as i32)) as isize))))) || ((((*(z).wrapping_offset(((3 as i32)) as isize))) > ((*(z).wrapping_offset(((5 as i32)) as isize)))))) {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: zone %d inverted rect\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_edge_filter_params_valid\0".as_ptr()) as *const u8), (169 as i32), i) };
                }
                return ((0 as i32)) != 0;
            }
            if (((((*(z).wrapping_offset(((4 as i32)) as isize))) >= ((1280 as i32)))) || ((((*(z).wrapping_offset(((5 as i32)) as isize))) >= ((2772 as i32))))) {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: zone %d out of panel (%d,%d)\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_edge_filter_params_valid\0".as_ptr()) as *const u8), (174 as i32), i, (*(z).wrapping_offset(((4 as i32)) as isize)), (*(z).wrapping_offset(((5 as i32)) as isize))) };
                }
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_address(mut addr: i32) -> bool {
    match ((addr) as i128) {
        0 | 1094144 | 1089024 | 1212736 | 1217856 | 1112384 | 1113408 | 1114432 | 1115456 | 1118528 | 1119552 | 1120576 | 1121600 | 1207808 | 1208848 | 1209888 | 1210928 | 1211968 | 1212096 | 1212224 | 1212352 | 2076972 | 1186556 | 1186620 | 1186688 | 1186752 | 2077965 | 2078213 | 2083109 | 2083092 | 2078008 | 2077976 | 2078000 | 2077972 | 2077992 | 2077996 | 2077952 | 2077956 | 2077984 | 2077988 | 2078006 | 2078003 | 2078004 => '__kf_sw_1: {
            (0 as i32);
            return ((1 as i32)) != 0;
        },
        1086424 => '__kf_sw_1: {
            (0 as i32);
            return ((1 as i32)) != 0;
        },
        1164288 => '__kf_sw_1: {
            if (*(ts)).enable_touch_raw {
                (0 as i32);
                return ((1 as i32)) != 0;
            } else {
                (0 as i32);
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
        },
    }
    return ((0 as i32)) != 0;
}

// source line 403
unsafe extern "C" fn nvt_irq_enable(mut enable: bool) {
    let mut desc: *mut irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_desc);
    if enable {
        if (!((*(ts)).irq_enabled)) {
            enable_irq((((*((*(ts)).client)).irq) as u32));
            (*(ts)).irq_enabled = ((1 as i32)) != 0;
        }
    } else {
        if (*(ts)).irq_enabled {
            disable_irq((((*((*(ts)).client)).irq) as u32));
            (*(ts)).irq_enabled = ((0 as i32)) != 0;
        }
    }
    desc = irq_to_desc((((*((*(ts)).client)).irq) as u32));
    (0 as i32);
}

// source line 430
#[inline(always)]
unsafe extern "C" fn spi_read_write(mut client: *mut spi_device, mut buf: *mut u8, mut len: u64, mut rw: u32) -> i32 {
    let mut m: spi_message = core::mem::zeroed::<spi_message>();
    let mut t: spi_transfer = { let mut __init: spi_transfer = core::mem::zeroed();
__init.len = ((len) as u32);
__init };
    memcpy((((*(ts)).xbuf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), len);
    match ((rw) as i128) {
        1 => '__kf_sw_1: {
            (t).tx_buf = (((*(ts)).xbuf) as *const core::ffi::c_void);
            (t).rx_buf = (((*(ts)).rbuf) as *mut core::ffi::c_void);
            (t).len = ((((len).wrapping_add((((1 as i32)) as u64)))) as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (t).tx_buf = (((*(ts)).xbuf) as *const core::ffi::c_void);
            break '__kf_sw_1;
        },
        _ => {}
    }
    spi_message_init((((&raw mut (m))) as *mut spi_message));
    spi_message_add_tail((((&raw mut (t))) as *mut spi_transfer), (((&raw mut (m))) as *mut spi_message));
    return spi_sync(client, (((&raw mut (m))) as *mut spi_message));
}

// source line 467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn CTP_SPI_READ(mut client: *mut spi_device, mut buf: *mut u8, mut len: u16) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retries: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) as u8);
    '__kf_loop_1: while ((retries) < ((5 as i32))) {
        ret = spi_read_write(client, buf, ((len) as u64), (((1 as i32)) as u32));
        if ((ret) == ((0 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
    }
    if core::hint::unlikely(((retries) == ((5 as i32)))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: read error, ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"CTP_SPI_READ\0".as_ptr()) as *const u8), (484 as i32), ret) };
        }
        ret = ((5 as i32)).wrapping_neg();
    } else {
        memcpy((((buf).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), ((((*(ts)).rbuf).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), ((((((len) as i32)).wrapping_sub((1 as i32)))) as u64));
    }
    mutex_unlock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    return ret;
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn CTP_SPI_WRITE(mut client: *mut spi_device, mut buf: *mut u8, mut len: u16) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retries: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((128 as i32)))) as u8);
    '__kf_loop_1: while ((retries) < ((5 as i32))) {
        ret = spi_read_write(client, buf, ((len) as u64), (0 as u32));
        if ((ret) == ((0 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
    }
    if core::hint::unlikely(((retries) == ((5 as i32)))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"CTP_SPI_WRITE\0".as_ptr()) as *const u8), (519 as i32), ret) };
        }
        ret = ((5 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    return ret;
}

// source line 535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_set_page(mut addr: u32) -> i32 {
    let mut buf: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((15 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((7 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    return CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_write_addr(mut addr: u32, mut data: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut buf: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((15 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((7 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
    if (ret) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set page 0x%06X failed, ret = %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_write_addr\0".as_ptr()) as *const u8), (564 as i32), addr, ret) };
        }
        return ret;
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((addr) & ((((127 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = data;
    ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    if (ret) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: write data to 0x%06X failed, ret = %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_write_addr\0".as_ptr()) as *const u8), (573 as i32), addr, ret) };
        }
        return ret;
    }
    return ret;
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_reg(mut reg: nvt_ts_reg, mut val: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut addr: u32 = 0 as u32;
    let mut mask: u8 = 0 as u8;
    let mut shift: u8 = 0 as u8;
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut temp: u8 = 0 as u8;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    '__lbl_nvt_read_register_exit: {
        ret = (0 as i32);
        addr = (0 as u32);
        mask = (0 as u8);
        shift = (0 as u8);
        buf = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        temp = (0 as u8);
        addr = (reg).addr;
        mask = (reg).mask;
        temp = (reg).mask;
        shift = (0 as u8);
        '__kf_loop_1: while ((1 as i32)) != 0 {
            if (((((((temp) as i32)) >> ((((shift) as i32)) as u32))) & ((1 as i32)))) != 0 {
                break '__kf_loop_1;
            }
            if ((((shift) as i32)) == ((8 as i32))) {
                {
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: mask all bits zero!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_reg\0".as_ptr()) as *const u8), (605 as i32)) };
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            { let __old = shift; let __nv = (__old).wrapping_add(1); shift = __nv; __old };
        }
        nvt_set_page(addr);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        ret = CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: CTP_SPI_READ failed!(%d)\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_reg\0".as_ptr()) as *const u8), (617 as i32), ret) };
            }
            break '__lbl_nvt_read_register_exit;
        }
        (*(val)) = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & (((mask) as i32)))) >> ((((shift) as i32)) as u32))) as u8);
    } // label: nvt_read_register_exit
    return ret;
    0 as i32
}

// source line 629
unsafe extern "C" fn integer_conver(mut value: *mut u8) -> i16 {
    let mut p: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut result: i16 = (0 as i16);
    (0 as i32);
    {
        p = value;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old }; }
            if !((((((*(p))) as i32)) != ((0 as i32)))) { break '__kf_loop_1; }
            if (((((((*(p))) as i32)) >= ((48 as i32)))) && ((((((*(p))) as i32)) <= ((57 as i32))))) {
                result = ((((((((result) as i32)).wrapping_mul((10 as i32)))).wrapping_add((((((*(p))) as i32)).wrapping_sub((48 as i32)))))) as i16);
            } else {
                (0 as i32);
                return result;
            }
        }
    }
    (0 as i32);
    return result;
}

// source line 646
unsafe extern "C" fn nvt_parse_open_data(mut buf: *mut u8, mut input: *mut u8) {
    let mut p: *const u8 = ((buf) as *const u8);
    let mut new_data: bool = ((0 as i32)) != 0;
    let mut i: i32 = (0 as i32);
    let mut para_cnt: i32 = (0 as i32);
    let mut temp: i32 = (0 as i32);
    memset(((input) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
    {
        p = ((buf) as *const u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old }; }
            if !((((((*(p))) as i32)) != ((0 as i32)))) { break '__kf_loop_1; }
            if (((((((*(p))) as i32)) >= ((48 as i32)))) && ((((((*(p))) as i32)) <= ((57 as i32))))) {
                temp = (((((((*(input).wrapping_offset((i) as isize))) as i32)).wrapping_mul((10 as i32)))).wrapping_add((((((*(p))) as i32)).wrapping_sub((48 as i32)))));
                if ((temp) > ((255 as i32))) {
                    temp = (255 as i32);
                }
                (*(input).wrapping_offset((i) as isize)) = ((temp) as u8);
                if (!(new_data)) {
                    new_data = ((1 as i32)) != 0;
                    { let __old = para_cnt; let __nv = (__old).wrapping_add(1); para_cnt = __nv; __old };
                }
            } else {
                if (((((((*(p))) as i32)) == ((44 as i32)))) || ((((((*(p))) as i32)) == ((32 as i32))))) {
                    if new_data {
                        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                        new_data = ((0 as i32)) != 0;
                    }
                } else {
                    break '__kf_loop_1;
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (para_cnt))) { break '__kf_loop_2; }
            (0 as i32);
        }
    }
}

// source line 680
unsafe extern "C" fn nvt_thp_ic_write_interfaces(mut addr: u32, mut value: *mut u8, mut value_len: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (1 as i32);
    let mut input_data: [u8; 256] = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut input: i16 = (0 as i16);
    if (*(ts)).xm_htc_sw_reset {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts->xm_htc_sw_reset=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_thp_ic_write_interfaces\0".as_ptr()) as *const u8), (688 as i32), (((*(ts)).xm_htc_sw_reset) as i32)) };
        }
        return ((16 as i32)).wrapping_neg();
    }
    if (*(ts)).nvt_tool_in_use {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: NVT tool in use.\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_thp_ic_write_interfaces\0".as_ptr()) as *const u8), (693 as i32)) };
        }
        return ((16 as i32)).wrapping_neg();
    }
    (0 as i32);
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    if ((htc_ic_mode) == ((3045 as i32))) {
        if check_address(((addr) as i32)) {
            nvt_set_page(addr);
        } else {
            ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        }
        nvt_parse_open_data(value, (((&raw mut (input_data))) as *mut u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (value_len))) { break '__kf_loop_1; }
                (0 as i32);
            }
        }
        ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (input_data))) as *mut u8), ((value_len) as u16));
    } else {
        input = integer_conver(value);
        (0 as i32);
        nvt_set_extend_custom_cmd(((((addr) & ((((255 as i32)) as u32)))) as u8), input);
    }
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    (0 as i32);
    return ret;
}

// source line 723
unsafe extern "C" fn nvt_thp_ic_read_interfaces(mut addr: u32, mut value: *mut u8, mut value_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    '__lbl_out: {
        if (*(ts)).xm_htc_sw_reset {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts->xm_htc_sw_reset=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_thp_ic_read_interfaces\0".as_ptr()) as *const u8), (728 as i32), (((*(ts)).xm_htc_sw_reset) as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        if (*(ts)).nvt_tool_in_use {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: NVT tool in use.\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_thp_ic_read_interfaces\0".as_ptr()) as *const u8), (733 as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        if ((htc_ic_mode) != ((3045 as i32))) {
            value_len = (2 as i32);
        }
        (0 as i32);
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        if check_address(((addr) as i32)) {
            nvt_set_page(addr);
        } else {
            ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        }
        ret = CTP_SPI_READ((*(ts)).client, value, ((((value_len) as i16)) as u16));
        (0 as i32);
        if ((ret) < ((0 as i32))) {
            (0 as i32);
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    (0 as i32);
    return ret;
    0 as i32
}

// source line 773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_htc_ic_setModeValue(mut common_data: *mut common_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut mode: i32 = (((*(common_data)).mode) as i32);
    let mut value: *mut u8 = (((((&raw mut (*(common_data)).data_buf)) as *mut i32)) as *mut u8);
    let mut value_len: i32 = (((*(common_data)).data_len) as i32);
    let mut addr: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    addr = (*((*(ts)).mmap)).EVENT_BUF_ADDR;
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (value_len))) { break '__kf_loop_1; }
            (0 as i32);
        }
    }
    if ((mode) < ((3000 as i32))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: mode is error!!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_htc_ic_setModeValue\0".as_ptr()) as *const u8), (788 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    htc_ic_mode = mode;
    match ((mode) as i128) {
        3001 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((2 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3002 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((255 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3003 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((255 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3004 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3005 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3006 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3007 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3008 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((9 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3009 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((8 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3010 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3011 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3012 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3013 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3014 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3015 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3016 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3017 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3018 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3019 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3020 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((16 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3021 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3022 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3023 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3024 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((17 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3025 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3026 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3027 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3028 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((5 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3029 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3030 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3031 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3032 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3033 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3034 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((19 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3035 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3036 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3037 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3038 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3039 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3040 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3041 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3042 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        3043 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((20 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3044 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces((((6 as i32)) as u32), value, value_len);
            break '__kf_sw_2;
        },
        3045 => '__kf_sw_2: {
            ret = nvt_thp_ic_write_interfaces(addr, value, value_len);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            break '__kf_sw_2;
        },
    }
    return ret;
}

// source line 936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_htc_ic_getModeValue(mut common_data: *mut common_data) -> i32 {
    let mut addr: u32 = 0 as u32;
    let mut mode: i32 = (((*(common_data)).mode) as i32);
    let mut value: *mut u8 = (((((&raw mut (*(common_data)).data_buf)) as *mut i32)) as *mut u8);
    let mut value_len: i32 = (((*(common_data)).data_len) as i32);
    addr = (*((*(ts)).mmap)).EVENT_BUF_ADDR;
    (0 as i32);
    if ((mode) < ((3000 as i32))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: mode is error!!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_htc_ic_getModeValue\0".as_ptr()) as *const u8), (946 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    htc_ic_mode = mode;
    match ((mode) as i128) {
        3001 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3002 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3003 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3004 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3005 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3006 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3007 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3008 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3009 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3010 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3011 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3012 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3013 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3014 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3015 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3016 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3017 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3018 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3019 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3020 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3021 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3022 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3023 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3024 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3025 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces((((18 as i32)) as u32), value, value_len);
            break '__kf_sw_1;
        },
        3026 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3027 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3028 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3029 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3030 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3031 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3032 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3033 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3034 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3035 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3036 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3037 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3038 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3039 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3040 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3041 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3042 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3043 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3044 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        3045 => '__kf_sw_1: {
            nvt_thp_ic_read_interfaces(addr, value, value_len);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_fw_crc_enable() {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((*((*(ts)).mmap)).EVENT_BUF_ADDR);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((96 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (0 as u8);
    CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((7 as i32)) as u16));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((174 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_boot_ready() {
    nvt_write_addr((*((*(ts)).mmap)).BOOT_RDY_ADDR, (((1 as i32)) as u8));
    udelay((((5000 as i32)) as u64));
    if (((((*(ts)).hw_crc) as i32)) == ((0 as i32))) {
        nvt_write_addr((*((*(ts)).mmap)).BOOT_RDY_ADDR, (0 as u8));
        nvt_write_addr((*((*(ts)).mmap)).POR_CD_ADDR, (((160 as i32)) as u8));
    }
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_tx_auto_copy_mode() {
    if (((((*(ts)).auto_copy) as i32)) == ((1 as i32))) {
        nvt_write_addr((*((*(ts)).mmap)).TX_AUTO_COPY_EN, (((105 as i32)) as u8));
    } else {
        if (((((*(ts)).auto_copy) as i32)) == ((2 as i32))) {
            nvt_write_addr((*((*(ts)).mmap)).TX_AUTO_COPY_EN, (((86 as i32)) as u8));
        }
    }
    {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: tx auto copy mode %d enable\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_tx_auto_copy_mode\0".as_ptr()) as *const u8), (1165 as i32), (((*(ts)).auto_copy) as i32)) };
    }
}

// source line 1175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_check_spi_dma_tx_info() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut deadline: i64 = 0 as i64;
    if (((*((*(ts)).mmap)).SPI_DMA_TX_INFO) == ((0 as u32))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, SPI_DMA_TX_INFO = 0\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_spi_dma_tx_info\0".as_ptr()) as *const u8), (1181 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    deadline = ktime_add_ms(ktime_get(), (((200 as i32)) as u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            nvt_set_page((*((*(ts)).mmap)).SPI_DMA_TX_INFO);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).SPI_DMA_TX_INFO) & ((((127 as i32)) as u32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
            CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                return (0 as i32);
            }
            usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
        }
        if !(ktime_before(ktime_get(), deadline)) { break '__kf_loop_1; }
    }
    {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: timeout, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_spi_dma_tx_info\0".as_ptr()) as *const u8), (1202 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 1213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_check_tx_auto_copy() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut deadline: i64 = 0 as i64;
    if (((*((*(ts)).mmap)).TX_AUTO_COPY_EN) == ((0 as u32))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, TX_AUTO_COPY_EN = 0\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_tx_auto_copy\0".as_ptr()) as *const u8), (1219 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    deadline = ktime_add_ms(ktime_get(), (((200 as i32)) as u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            nvt_set_page((*((*(ts)).mmap)).TX_AUTO_COPY_EN);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).TX_AUTO_COPY_EN) & ((((127 as i32)) as u32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
            CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                return (0 as i32);
            }
            usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
        }
        if !(ktime_before(ktime_get(), deadline)) { break '__kf_loop_1; }
    }
    {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: timeout, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_tx_auto_copy\0".as_ptr()) as *const u8), (1240 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 1251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_wait_auto_copy() -> i32 {
    if (((((*(ts)).auto_copy) as i32)) == ((1 as i32))) {
        return nvt_check_spi_dma_tx_info();
    } else {
        if (((((*(ts)).auto_copy) as i32)) == ((2 as i32))) {
            return nvt_check_tx_auto_copy();
        } else {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: failed, not support mode %d!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_wait_auto_copy\0".as_ptr()) as *const u8), (1258 as i32), (((*(ts)).auto_copy) as i32)) };
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    0 as i32
}

// source line 1271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_eng_reset() {
    nvt_write_addr(ENG_RST_ADDR, (((90 as i32)) as u8));
    udelay((((1000 as i32)) as u64));
}

// source line 1287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_sw_reset() {
    nvt_write_addr((*(ts)).swrst_sif_addr, (((85 as i32)) as u8));
    msleep((((10 as i32)) as u32));
}

// source line 1303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_sw_reset_idle() {
    nvt_write_addr((*(ts)).swrst_sif_addr, (((170 as i32)) as u8));
    msleep((((15 as i32)) as u32));
}

// source line 1318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_bootloader_reset() {
    nvt_write_addr((*(ts)).swrst_sif_addr, (((105 as i32)) as u8));
    udelay((((5000 as i32)) as u64));
    if (SPI_RD_FAST_ADDR) != 0 {
        nvt_write_addr(SPI_RD_FAST_ADDR, (0 as u8));
    }
    (0 as i32);
}

// source line 1340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_clear_fw_status() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = (0 as i32);
    let mut retry: i32 = (20 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retry))) { break '__kf_loop_1; }
            nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((81 as i32)) as u32))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
            CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        }
    }
    if ((i) >= (retry)) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: failed, i=%d, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_clear_fw_status\0".as_ptr()) as *const u8), (1368 as i32), i, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 1382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_check_fw_status() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = (0 as i32);
    let mut retry: i32 = (50 as i32);
    usleep_range((((20000 as i32)) as u64), (((20000 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retry))) { break '__kf_loop_1; }
            nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((81 as i32)) as u32))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((240 as i32)))) == ((160 as i32))) {
                break '__kf_loop_1;
            }
            usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        }
    }
    if ((i) >= (retry)) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: failed, i=%d, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_fw_status\0".as_ptr()) as *const u8), (1407 as i32), i, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 1421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_check_fw_reset_state(mut check_reset_state: u32) -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut retry: i32 = (0 as i32);
    let mut retry_max: i32 = (if ((check_reset_state) == ((((160 as i32)) as u32))) { (10 as i32) } else { (50 as i32) });
    nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((96 as i32)) as u32))));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((96 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((6 as i32)) as u16));
        if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) >= (check_reset_state))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) <= ((175 as i32))))) {
            ret = (0 as i32);
            break '__kf_loop_1;
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if core::hint::unlikely(((retry) > (retry_max))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, retry=%d, buf[1]=0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_fw_reset_state\0".as_ptr()) as *const u8), (1446 as i32), retry, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) };
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__kf_loop_1;
        }
        usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
    }
    return ret;
}

// source line 1465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_fw_info() -> i32 {
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut retry_count: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                buf = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                retry_count = (0 as u32);
                ret = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: info_retry
            1 => {
                nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((120 as i32)) as u32))));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((120 as i32)) as u8);
                CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((39 as i32)) as u16));
                if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)))) != ((255 as i32))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: FW info is broken! fw_ver=0x%02X, ~fw_ver=0x%02X\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_info\0".as_ptr()) as *const u8), (1480 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) };
                    }
                    if ((retry_count) < ((((3 as i32)) as u32))) {
                        { let __old = retry_count; let __nv = (__old).wrapping_add(1); retry_count = __nv; __old };
                        {
                            ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                            local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: retry_count=%d\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_info\0".as_ptr()) as *const u8), (1483 as i32), retry_count) };
                        }
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        (*(ts)).fw_ver = (0 as u8);
                        (*(ts)).max_button_num = (0 as u8);
                        {
                            ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                            local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Set default fw_ver=%d, max_button_num=%d!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_info\0".as_ptr()) as *const u8), (1489 as i32), (((*(ts)).fw_ver) as i32), (((*(ts)).max_button_num) as i32)) };
                        }
                        ret = ((1 as i32)).wrapping_neg();
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                (*(ts)).fw_ver = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
                (*(ts)).x_num = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize));
                (*(ts)).y_num = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize));
                (*(ts)).max_button_num = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((11 as i32)) as isize));
                (*(ts)).fw_type = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((14 as i32)) as isize));
                (*(ts)).nvt_pid = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((36 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((35 as i32)) as isize))) as i32)))) as u16);
                (0 as i32);
                ret = (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: out
            2 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_xm_htc_poll_info() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buf: [u8; 41] = core::mem::zeroed::<[u8; 41]>();
    let mut i: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    '__lbl_out: {
        buf = { let mut __init: [u8; 41] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        nvt_set_page((*((*(ts)).mmap)).XM_HTC_POLL_INFO_ADDR);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).XM_HTC_POLL_INFO_ADDR) & ((((127 as i32)) as u32)))) as u8);
        ret = CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((40 as i32)) as u16));
        if (ret) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: CTP_SPI_READ failed!(%d)\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_xm_htc_poll_info\0".as_ptr()) as *const u8), (1528 as i32), ret) };
            }
            break '__lbl_out;
        }
        (*(ts)).frame_len = (*((((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)));
        if (((((*(ts)).frame_len) as i32)) > ((7934 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: get frame_len = %d > %d! set frame_len = %d.\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_xm_htc_poll_info\0".as_ptr()) as *const u8), (1537 as i32), (((*(ts)).frame_len) as i32), (7934 as i32), (7934 as i32)) };
            }
            (*(ts)).frame_len = (((7934 as i32)) as u16);
        }
        (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((39 as i32)))) { break '__kf_loop_1; }
                if (({ let __a: i32 = ((i).wrapping_add((1 as i32))); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                    (0 as i32);
                } else {
                    (0 as i32);
                }
            }
        }
        (0 as i32);
        ret = (0 as i32);
    } // label: out
    nvt_set_page((*((*(ts)).mmap)).EVENT_BUF_ADDR);
    return ret;
    0 as i32
}

// source line 1576
unsafe extern "C" fn nvt_flash_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut offp: *mut i64) -> i64 {
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut retries: i32 = 0 as i32;
    let mut locked: i32 = 0 as i32;
    let mut spi_wr: i8 = 0 as i8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut _res__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__6: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__7: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__8: u64 = 0 as u64;
    let mut tm__9: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__10: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__11: u64 = 0 as u64;
    let mut tm__12: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__13: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__14: u64 = 0 as u64;
    let mut tm__15: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__16: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__17: u64 = 0 as u64;
    let mut tm__18: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__19: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__20: u64 = 0 as u64;
    let mut tm__21: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__22: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__23: u64 = 0 as u64;
    let mut tm__24: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__25: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__26: u64 = 0 as u64;
    '__lbl_kzalloc_failed: {
        '__lbl_out: {
            str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            ret = (0 as i32);
            retries = (0 as i32);
            locked = (0 as i32);
            spi_wr = (0 as i8);
            if ((((count) > ((((64515 as i32)) as u64)))) || (((count) < ((((3 as i32)) as u64))))) {
                {
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: invalid transfer len!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1587 as i32)) };
                }
                return ((((14 as i32)).wrapping_neg()) as i64);
            }
            str = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if ((str) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                {
                    ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                    local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for buf failed!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1594 as i32)) };
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_kzalloc_failed;
            }
            buf = (({ { let mut _res__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__4 = _kzalloc_noprof(count, (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__4 = _kzalloc_noprof(count, (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__4 } }) as *mut u8);
            if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                {
                    ktime_get_real_ts64((((&raw mut (tv__7))) as *mut timespec64));
                    local_time__8 = (((((((tv__7).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__8) as i64), (((&raw mut (tm__6))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for buf failed!\n\0".as_ptr()) as *const u8), (tm__6).tm_hour, (tm__6).tm_min, (tm__6).tm_sec, { let __a: i64 = (tv__7).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1601 as i32)) };
                }
                ret = ((12 as i32)).wrapping_neg();
                kfree(((str) as *const core::ffi::c_void));
                str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                break '__lbl_kzalloc_failed;
            }
            if (copy_from_user(((str) as *mut core::ffi::c_void), ((buff) as *const core::ffi::c_void), count)) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv__10))) as *mut timespec64));
                    local_time__11 = (((((((tv__10).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__11) as i64), (((&raw mut (tm__9))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy from user error\n\0".as_ptr()) as *const u8), (tm__9).tm_hour, (tm__9).tm_min, (tm__9).tm_sec, { let __a: i64 = (tv__10).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1609 as i32)) };
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
                ret = ((512 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            locked = (1 as i32);
            spi_wr = (((((((*(str).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((7 as i32)) as u32))) as i8);
            memcpy(((buf) as *mut core::ffi::c_void), (((str).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((((((((((*(str).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))) | ((((*(str).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u64));
            if ((((spi_wr) as i32)) == ((0 as i32))) {
                '__kf_loop_1: while ((retries) < ((20 as i32))) {
                    ret = CTP_SPI_WRITE((*(ts)).client, buf, (((((((((((*(str).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))) | ((((*(str).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16));
                    if (!((ret) != 0)) {
                        break '__kf_loop_1;
                    } else {
                        ktime_get_real_ts64((((&raw mut (tv__13))) as *mut timespec64));
                        local_time__14 = (((((((tv__13).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__14) as i64), (((&raw mut (tm__12))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, retries=%d, ret=%d\n\0".as_ptr()) as *const u8), (tm__12).tm_hour, (tm__12).tm_min, (tm__12).tm_sec, { let __a: i64 = (tv__13).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1644 as i32), retries, ret) };
                    }
                    { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
                }
                if core::hint::unlikely(((retries) == ((20 as i32)))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__16))) as *mut timespec64));
                        local_time__17 = (((((((tv__16).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__17) as i64), (((&raw mut (tm__15))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, ret = %d\n\0".as_ptr()) as *const u8), (tm__15).tm_hour, (tm__15).tm_min, (tm__15).tm_sec, { let __a: i64 = (tv__16).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1650 as i32), ret) };
                    }
                    ret = ((5 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            } else {
                if ((((spi_wr) as i32)) == ((1 as i32))) {
                    '__kf_loop_2: while ((retries) < ((20 as i32))) {
                        ret = CTP_SPI_READ((*(ts)).client, buf, (((((((((((*(str).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))) | ((((*(str).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16));
                        if (!((ret) != 0)) {
                            break '__kf_loop_2;
                        } else {
                            ktime_get_real_ts64((((&raw mut (tv__19))) as *mut timespec64));
                            local_time__20 = (((((((tv__19).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__20) as i64), (((&raw mut (tm__18))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, retries=%d, ret=%d\n\0".as_ptr()) as *const u8), (tm__18).tm_hour, (tm__18).tm_min, (tm__18).tm_sec, { let __a: i64 = (tv__19).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1662 as i32), retries, ret) };
                        }
                        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
                    }
                    memcpy((((str).wrapping_offset(((2 as i32)) as isize)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), (((((((((((*(str).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))) | ((((*(str).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u64));
                    if ((retries) < ((20 as i32))) {
                        if (copy_to_user(((buff) as *mut core::ffi::c_void), ((str) as *const core::ffi::c_void), count)) != 0 {
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_out;
                        }
                    }
                    if core::hint::unlikely(((retries) == ((20 as i32)))) {
                        {
                            ktime_get_real_ts64((((&raw mut (tv__22))) as *mut timespec64));
                            local_time__23 = (((((((tv__22).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__23) as i64), (((&raw mut (tm__21))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: error, ret = %d\n\0".as_ptr()) as *const u8), (tm__21).tm_hour, (tm__21).tm_min, (tm__21).tm_sec, { let __a: i64 = (tv__22).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1677 as i32), ret) };
                        }
                        ret = ((5 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                } else {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__25))) as *mut timespec64));
                        local_time__26 = (((((((tv__25).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__26) as i64), (((&raw mut (tm__24))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Call error, str[0]=%d\n\0".as_ptr()) as *const u8), (tm__24).tm_hour, (tm__24).tm_min, (tm__24).tm_sec, { let __a: i64 = (tv__25).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (1682 as i32), (((*(str).wrapping_offset(((0 as i32)) as isize))) as i32)) };
                    }
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            }
        } // label: out
        if (locked) != 0 {
            mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        }
        kfree(((str) as *const core::ffi::c_void));
        kfree(((buf) as *const core::ffi::c_void));
    } // label: kzalloc_failed
    return ((ret) as i64);
    0 as i64
}

// source line 1703
unsafe extern "C" fn nvt_flash_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut dev: *mut nvt_flash_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_flash_data);
    dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut nvt_flash_data);
    if ((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_flash_data))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to allocate memory for nvt flash data\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_open\0".as_ptr()) as *const u8), (1709 as i32)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(ts)).nvt_tool_in_use = ((1 as i32)) != 0;
    {
        (*((((&raw mut (*(dev)).lock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
    }
    (*(file)).private_data = ((dev) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1728
unsafe extern "C" fn nvt_flash_close(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut dev: *mut nvt_flash_data = (((*(file)).private_data) as *mut nvt_flash_data);
    if !(dev).is_null() {
        kfree(((dev) as *const core::ffi::c_void));
    }
    (*(ts)).nvt_tool_in_use = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1762
unsafe extern "C" fn nvt_flash_proc_init() -> i32 {
    NVT_proc_entry = proc_create(((b"NVTSPI\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_flash_fops))) as *const proc_ops));
    if ((NVT_proc_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_proc_init\0".as_ptr()) as *const u8), (1766 as i32)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    (0 as i32);
    (0 as i32);
    (0 as i32);
    return (0 as i32);
}

// source line 1786
unsafe extern "C" fn nvt_flash_proc_deinit() {
    if ((NVT_proc_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"NVTSPI\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
}

// source line 1830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_ts_fod_down_report(mut fod_x: u16, mut fod_y: u16) {
    (*(ts)).fod_finger = ((1 as i32)) != 0;
    update_fod_press_status((1 as i32));
    input_mt_slot((*(ts)).input_dev, (9 as i32));
    input_mt_report_slot_state((*(ts)).input_dev, (0 as u32), ((1 as i32)) != 0);
    input_report_key((*(ts)).input_dev, (((330 as i32)) as u32), (1 as i32));
    input_report_key((*(ts)).input_dev, (((338 as i32)) as u32), (1 as i32));
    input_report_key((*(ts)).input_dev, (((325 as i32)) as u32), (1 as i32));
    input_report_abs((*(ts)).input_dev, (((53 as i32)) as u32), ((fod_x) as i32));
    input_report_abs((*(ts)).input_dev, (((54 as i32)) as u32), ((fod_y) as i32));
    input_sync((*(ts)).input_dev);
}

// source line 1844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_ts_fod_up_report() {
    input_mt_slot((*(ts)).input_dev, (9 as i32));
    input_mt_report_slot_state((*(ts)).input_dev, (0 as u32), ((0 as i32)) != 0);
    input_report_key((*(ts)).input_dev, (((330 as i32)) as u32), (0 as i32));
    input_report_key((*(ts)).input_dev, (((338 as i32)) as u32), (0 as i32));
    input_report_key((*(ts)).input_dev, (((325 as i32)) as u32), (0 as i32));
    input_sync((*(ts)).input_dev);
    update_fod_press_status((0 as i32));
    (*(ts)).fod_finger = ((0 as i32)) != 0;
}

// source line 1863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_ts_wakeup_gesture_report(mut gesture_id: u8, mut data: *mut u8) {
    let mut keycode: u32 = (0 as u32);
    let mut func_type: u8 = (*(data).wrapping_offset(((2 as i32)) as isize));
    let mut func_id: u8 = (*(data).wrapping_offset(((3 as i32)) as isize));
    let mut fod_status: u8 = 0 as u8;
    let mut input_x: u16 = 0 as u16;
    let mut input_y: u16 = 0 as u16;
    if ((((((gesture_id) as i32)) == ((30 as i32)))) && (((((func_type) as i32)) == ((1 as i32))))) {
        gesture_id = func_id;
    } else {
        if ((((gesture_id) as i32)) > ((30 as i32))) {
            return;
        }
    }
    match ((((gesture_id) as i32)) as i128) {
        12 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((1 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((2 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (0 as i32);
            if ((((*(ts)).gesture_command) & ((1 as i32)))) != 0 {
                if xiaomi_double_tap_wants_sensor() {
                    keycode = (0 as u32);
                    notify_gesture_double_tap();
                } else {
                    keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((3 as i32)) as isize))) as u32);
                }
            } else {
                (0 as i32);
                keycode = (0 as u32);
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((4 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((5 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((6 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((7 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((8 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((9 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((10 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((11 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            (0 as i32);
            keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((12 as i32)) as isize))) as u32);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            (0 as i32);
            if ((((*(ts)).gesture_command) & ((2 as i32)))) != 0 {
                if xiaomi_single_tap_wants_sensor() {
                    keycode = (0 as u32);
                    notify_gesture_single_tap();
                } else {
                    keycode = (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset(((13 as i32)) as isize))) as u32);
                }
            } else {
                (0 as i32);
                keycode = (0 as u32);
            }
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            if (!(((((*(ts)).gesture_command) & ((4 as i32)))) != 0)) {
                (0 as i32);
                break '__kf_sw_1;
            }
            fod_status = (*(data).wrapping_offset(((4 as i32)) as isize));
            input_x = (((((((((*(data).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset(((6 as i32)) as isize))) as i32)))) as u16);
            input_y = (((((((((*(data).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset(((8 as i32)) as isize))) as i32)))) as u16);
            if ((((fod_status) as i32)) == ((1 as i32))) {
                if (!((*(ts)).fod_finger)) {
                    (0 as i32);
                }
                nvt_ts_fod_down_report(input_x, input_y);
            } else {
                if ((((fod_status) as i32)) == ((2 as i32))) {
                    if (*(ts)).fod_finger {
                        (0 as i32);
                        nvt_ts_fod_up_report();
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((keycode) > ((0 as u32))) {
        input_report_key((*(ts)).input_dev, keycode, (1 as i32));
        input_sync((*(ts)).input_dev);
        input_report_key((*(ts)).input_dev, keycode, (0 as i32));
        input_sync((*(ts)).input_dev);
    }
}

// source line 1999
unsafe extern "C" fn nvt_parse_irq_cpus(mut dev: *mut device, mut t: *mut nvt_ts_data) {
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut cnt: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cpu_id: u32 = 0 as u32;
    (*(t)).irq_affinity_valid = ((0 as i32)) != 0;
    if (!(!(np).is_null())) {
        return;
    }
    cnt = of_property_count_u32_elems(((np) as *const device_node), ((b"novatek,irq-thread-cpus\0".as_ptr()) as *const u8));
    if ((cnt) <= ((0 as i32))) {
        (0 as i32);
        return;
    }
    cpumask_clear((((&raw mut (*(t)).irq_affinity)) as *mut cpumask));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cnt))) { break '__kf_loop_1; }
            if (of_property_read_u32_index(((np) as *const device_node), ((b"novatek,irq-thread-cpus\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut (cpu_id))) as *mut u32))) != 0 {
                break '__kf_loop_1;
            }
            if ((((cpu_id) < (nr_cpu_ids))) && ((((cpu_possible(cpu_id)) as i32)) != 0)) {
                cpumask_set_cpu(cpu_id, (((&raw mut (*(t)).irq_affinity)) as *mut cpumask));
            }
        }
    }
    (*(t)).irq_affinity_valid = (!(cpumask_empty((((((&raw mut (*(t)).irq_affinity)) as *mut cpumask)) as *const cpumask))));
    (0 as i32);
}

// source line 2036
unsafe extern "C" fn nvt_apply_irq_affinity(mut t: *mut nvt_ts_data) {
    let mut ret: i32 = 0 as i32;
    if (((!((*(t)).irq_affinity_valid))) || ((!(((*((*(t)).client)).irq) != 0)))) {
        return;
    }
    ret = irq_set_affinity((((*((*(t)).client)).irq) as u32), (((((&raw mut (*(t)).irq_affinity)) as *mut cpumask)) as *const cpumask));
    if (ret) != 0 {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set irq %d affinity to %*pbl failed. ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_apply_irq_affinity\0".as_ptr()) as *const u8), (2054 as i32), (*((*(t)).client)).irq, nr_cpu_ids, (((&raw mut (*((((&raw mut (*(t)).irq_affinity)) as *mut cpumask))).bits)) as *mut u64), ret) };
    } else {
        (0 as i32);
    }
}

// source line 2061
unsafe extern "C" fn nvt_parse_dt(mut dev: *mut device) -> i32 {
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut ret: i32 = (0 as i32);
    (*(ts)).irq_gpio = of_get_named_gpio(((np) as *const device_node), ((b"novatek,irq-gpio\0".as_ptr()) as *const u8), (0 as i32));
    (0 as i32);
    (*(ts)).lcd_id_gpio = of_get_named_gpio(((np) as *const device_node), ((b"novatek,lcd_id-gpio1\0".as_ptr()) as *const u8), (0 as i32));
    (*(ts)).lcd_id_gpio2 = of_get_named_gpio(((np) as *const device_node), ((b"novatek,lcd_id-gpio2\0".as_ptr()) as *const u8), (0 as i32));
    (0 as i32);
    gpio_direction_input((((*(ts)).lcd_id_gpio) as u32));
    gpio_direction_input((((*(ts)).lcd_id_gpio2) as u32));
    {
        let mut lcd_id_value1: i32 = gpio_get_value((((*(ts)).lcd_id_gpio) as u32));
        let mut lcd_id_value2: i32 = gpio_get_value((((*(ts)).lcd_id_gpio2) as u32));
        if ((((lcd_id_value1) == ((0 as i32)))) && (((lcd_id_value2) == ((1 as i32))))) {
            (*(ts)).lcd_id_value = (1 as i32);
        } else {
            (*(ts)).lcd_id_value = (0 as i32);
        }
        (0 as i32);
    }
    ret = of_property_read_u32(((np) as *const device_node), ((b"novatek,spi-rd-fast-addr\0".as_ptr()) as *const u8), (((&raw mut (SPI_RD_FAST_ADDR))) as *mut u32));
    if (ret) != 0 {
        (0 as i32);
        SPI_RD_FAST_ADDR = (0 as u32);
        ret = (0 as i32);
    } else {
        (0 as i32);
    }
    ret = of_property_read_u32_array(((np) as *const device_node), ((b"novatek,touch-game-param-config1\0".as_ptr()) as *const u8), (((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((5 as i32)) as u64));
    if (ret) != 0 {
        (0 as i32);
        ret = (0 as i32);
    } else {
        (0 as i32);
    }
    ret = of_property_read_u32_array(((np) as *const device_node), ((b"novatek,touch-game-param-config2\0".as_ptr()) as *const u8), (((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut u32), (((5 as i32)) as u64));
    if (ret) != 0 {
        (0 as i32);
        ret = (0 as i32);
    } else {
        (0 as i32);
    }
    ret = of_property_read_u32_array(((np) as *const device_node), ((b"novatek,touch-game-param-config3\0".as_ptr()) as *const u8), (((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut u32), (((5 as i32)) as u64));
    if (ret) != 0 {
        (0 as i32);
        ret = (0 as i32);
    } else {
        (0 as i32);
    }
    nvt_parse_irq_cpus(dev, ts);
    return ret;
}

// source line 2163
unsafe extern "C" fn nvt_gpio_config(mut __loc_ts: *mut nvt_ts_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_err_request_irq_gpio: {
        ret = (0 as i32);
        if gpio_is_valid((*(__loc_ts)).irq_gpio) {
            ret = gpio_request_one((((*(__loc_ts)).irq_gpio) as u32), (((1 as i32)) as u64), ((b"NVT-int\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to request NVT-int GPIO\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_gpio_config\0".as_ptr()) as *const u8), (2183 as i32)) };
                }
                break '__lbl_err_request_irq_gpio;
            }
        }
        return ret;
    } // label: err_request_irq_gpio
    return ret;
    0 as i32
}

// source line 2205
unsafe extern "C" fn nvt_gpio_deconfig(mut __loc_ts: *mut nvt_ts_data) {
    if gpio_is_valid((*(__loc_ts)).irq_gpio) {
        gpio_free((((*(__loc_ts)).irq_gpio) as u32));
    }
}

// source line 2271
unsafe extern "C" fn nvt_wdt_fw_recovery(mut point_data: *mut u8) -> u8 {
    let mut recovery_cnt_max: u32 = (((10 as i32)) as u32);
    let mut recovery_enable: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    { let __old = recovery_cnt; let __nv = (__old).wrapping_add(1); recovery_cnt = __nv; __old };
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_1; }
            if (((((((*(point_data).wrapping_offset((i) as isize))) as i32)) != ((253 as i32)))) && ((((((*(point_data).wrapping_offset((i) as isize))) as i32)) != ((254 as i32))))) {
                recovery_cnt = (0 as u8);
                break '__kf_loop_1;
            }
        }
    }
    if ((((recovery_cnt) as u32)) > (recovery_cnt_max)) {
        recovery_enable = (((1 as i32)) as u8);
        recovery_cnt = (0 as u8);
    }
    return recovery_enable;
}

// source line 2295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_clear_aci_error_flag() {
    if (((*((*(ts)).mmap)).ACI_ERR_CLR_ADDR) == ((0 as u32))) {
        return;
    }
    nvt_write_addr((*((*(ts)).mmap)).ACI_ERR_CLR_ADDR, (((165 as i32)) as u8));
    nvt_set_page((*((*(ts)).mmap)).EVENT_BUF_ADDR);
}

// source line 2306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_fw_history(mut fw_history_addr: u32) {
    let mut i: u8 = (0 as u8);
    let mut buf: [u8; 65] = core::mem::zeroed::<[u8; 65]>();
    let mut str: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    if ((fw_history_addr) == ((0 as u32))) {
        return;
    }
    nvt_set_page(fw_history_addr);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((fw_history_addr) & ((((127 as i32)) as u32)))) as u8);
    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((65 as i32)) as u16));
    (0 as i32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            snprintf((((&raw mut (str))) as *mut u8), (128u64), ((b"%02X %02X %02X %02X %02X %02X %02X %02X  %02X %02X %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((1 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((2 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((3 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((4 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((5 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((6 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((7 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((8 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((9 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((10 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((11 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((12 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((13 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((14 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((15 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((16 as i32)).wrapping_add(((((i) as i32)).wrapping_mul((16 as i32)))))) as isize))) as i32));
            (0 as i32);
        }
    }
    nvt_set_page((*((*(ts)).mmap)).EVENT_BUF_ADDR);
}

// source line 2338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_fw_history_all() {
    nvt_read_fw_history((*((*(ts)).mmap)).MMAP_HISTORY_EVENT0);
    nvt_read_fw_history((*((*(ts)).mmap)).MMAP_HISTORY_EVENT1);
    if (*(ts)).is_cascade {
        nvt_read_fw_history((*((*(ts)).mmap)).MMAP_HISTORY_EVENT0_ICS);
        nvt_read_fw_history((*((*(ts)).mmap)).MMAP_HISTORY_EVENT1_ICS);
    }
}

// source line 2352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_print_fw_flow_debug_message() {
    let mut buf: [u8; 178] = core::mem::zeroed::<[u8; 178]>();
    let mut fw_flow_debug_message_addr: u32 = 0 as u32;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_len: u32 = 0 as u32;
    let mut x_num: i32 = 0 as i32;
    let mut y_num: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut tmp_log: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_char_num: i32 = 0 as i32;
    if (((*((*(ts)).mmap)).FW_FLOW_DEBUG_MESSAGE_ADDR) == ((0 as u32))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: fw flow debug message not support\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_print_fw_flow_debug_message\0".as_ptr()) as *const u8), (2365 as i32)) };
        }
        return;
    }
    fw_flow_debug_message_addr = (*((*(ts)).mmap)).FW_FLOW_DEBUG_MESSAGE_ADDR;
    nvt_set_page(fw_flow_debug_message_addr);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((fw_flow_debug_message_addr) & ((((255 as i32)) as u32)))) as u8);
    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((177 as i32)) as u16));
    nvt_set_page((*((*(ts)).mmap)).EVENT_BUF_ADDR);
    data = ((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize);
    data_len = (((176 as i32)) as u32);
    x_num = (32 as i32);
    y_num = (({ let __a: u32 = data_len; let __b: u32 = ((x_num) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    data_char_num = (3 as i32);
    tmp_log = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((((x_num).wrapping_mul(data_char_num))).wrapping_add((1 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((((x_num).wrapping_mul(data_char_num))).wrapping_add((1 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(tmp_log).is_null())) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for tmp_log failed!\n \0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_print_fw_flow_debug_message\0".as_ptr()) as *const u8), (2381 as i32)) };
        }
        return;
    }
    (0 as i32);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (y_num))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (x_num))) { break '__kf_loop_2; }
                    sprintf((tmp_log).wrapping_offset((((i).wrapping_mul(data_char_num))) as isize), ((b"%02X \0".as_ptr()) as *const u8), (((*(data).wrapping_offset((((((j).wrapping_mul(x_num))).wrapping_add(i))) as isize))) as i32));
                }
            }
            (*(tmp_log).wrapping_offset((((x_num).wrapping_mul(data_char_num))) as isize)) = (0 as u8);
            (0 as i32);
            memset(((tmp_log) as *mut core::ffi::c_void), (0 as i32), ((((((x_num).wrapping_mul(data_char_num))).wrapping_add((1 as i32)))) as u64));
        }
    }
    if ({ let __a: u32 = data_len; let __b: u32 = ((x_num) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ({ let __a: u32 = data_len; let __b: u32 = ((x_num) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) { break '__kf_loop_3; }
                sprintf((tmp_log).wrapping_offset((((i).wrapping_mul(data_char_num))) as isize), ((b"%02X \0".as_ptr()) as *const u8), (((*(data).wrapping_offset((((((y_num).wrapping_mul(x_num))).wrapping_add(i))) as isize))) as i32));
            }
        }
        (*(tmp_log).wrapping_offset(((({ let __a: u32 = data_len; let __b: u32 = ((x_num) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul(((data_char_num) as u32)))) as isize)) = (0 as u8);
        (0 as i32);
        memset(((tmp_log) as *mut core::ffi::c_void), (0 as i32), ((((((x_num).wrapping_mul(data_char_num))).wrapping_add((1 as i32)))) as u64));
    }
    if !(tmp_log).is_null() {
        kfree(((tmp_log) as *const core::ffi::c_void));
        tmp_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
}

// source line 2411
unsafe extern "C" fn nvt_ts_point_data_checksum(mut buf: *mut u8, mut length: u8) -> i32 {
    let mut checksum: u8 = (0 as u8);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((length) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_1; }
            { let __old = checksum; let __nv = __old.wrapping_add((((((*(buf).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32)) as u8)); checksum = __nv; __nv };
        }
    }
    checksum = (((((!(((checksum) as i32)))).wrapping_add((1 as i32)))) as u8);
    if ((((checksum) as i32)) != ((((*(buf).wrapping_offset((length) as isize))) as i32))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: i2c/spi packet checksum not match. (point_data[%d]=0x%02X, checksum=0x%02X)\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_point_data_checksum\0".as_ptr()) as *const u8), (2425 as i32), ((length) as i32), (((*(buf).wrapping_offset((length) as isize))) as i32), ((checksum) as i32)) };
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((10 as i32)))) { break '__kf_loop_2; }
                (0 as i32);
            }
        }
        (0 as i32);
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_cal_checksum(mut u16_message: *mut u16, mut data_len: i32) -> u16 {
    let mut i: i32 = 0 as i32;
    let mut tmp_val: u32 = (0 as u32);
    let mut checksum: u16 = 0 as u16;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (data_len))) { break '__kf_loop_1; }
            { let __old = tmp_val; let __nv = __old.wrapping_add((((*(u16_message).wrapping_offset((i) as isize))) as u32)); tmp_val = __nv; __nv };
        }
    }
    checksum = (((((((!(tmp_val))).wrapping_add((((1 as i32)) as u32)))) & ((((65535 as i32)) as u32)))) as u16);
    return checksum;
}

// source line 2462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn thp_crc32_check(mut s32_message: *mut i32, mut s32_len: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut s32_remainder: i32 = 0 as i32;
    let mut u8_byteData: u8 = 0 as u8;
    s32_remainder = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (s32_len))) { break '__kf_loop_1; }
            {
                j = (3 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                    if !(((j) >= ((0 as i32)))) { break '__kf_loop_2; }
                    u8_byteData = (((((*(s32_message).wrapping_offset((i) as isize))) >> ((((j).wrapping_mul((8 as i32)))) as u32))) as u8);
                    { let __old = s32_remainder; let __nv = (__old ^ (((((u8_byteData) as i32)) << (((24 as i32)) as u32)))); s32_remainder = __nv; __nv };
                    {
                        k = (8 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_sub(1); k = __nv; __nv }; }
                            if !(((k) > ((0 as i32)))) { break '__kf_loop_3; }
                            if (((((s32_remainder) as u64)) & ((2147483648 as u64)))) != 0 {
                                s32_remainder = ((((((((s32_remainder) << (((1 as i32)) as u32))) as u32)) ^ ((3901776347 as u32)))) as i32);
                            } else {
                                s32_remainder = ((s32_remainder) << (((1 as i32)) as u32));
                            }
                        }
                    }
                }
            }
        }
    }
    return s32_remainder;
}

// source line 2569
unsafe extern "C" fn nvt_ts_work_func_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    return (((2 as i32)) as u32);
}

// source line 2582
unsafe extern "C" fn nvt_ts_work_func(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut point_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_id: u8 = 0 as u8;
    let mut protocol_type: u16 = 0 as u16;
    let mut crc: u16 = 0 as u16;
    let mut crc_r: u16 = 0 as u16;
    let mut crc_len: i32 = 0 as i32;
    let mut crc_r_len: i32 = 0 as i32;
    let mut tp_frame: *mut tp_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tp_frame);
    let mut frame_data_packet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut par: sched_param = core::mem::zeroed::<sched_param>();
    '__lbl_XFER_ERROR: {
        ret = ((1 as i32)).wrapping_neg();
        input_id = (0 as u8);
        tp_frame = ((get_raw_data_base((0 as i8))) as *mut tp_frame);
        par = { let mut __init: sched_param = core::mem::zeroed();
__init.sched_priority = (99 as i32);
__init };
        if (!((*(ts)).irq_thread_tuned)) {
            (*(ts)).irq_thread_tuned = ((1 as i32)) != 0;
            sched_setscheduler_nocheck(get_current(), (1 as i32), (((((&raw mut (par))) as *mut sched_param)) as *const sched_param));
            if (*(ts)).irq_affinity_valid {
                set_cpus_allowed_ptr(get_current(), (((((&raw mut (*(ts)).irq_affinity)) as *mut cpumask)) as *const cpumask));
                { {
}
_printk(((b"nvt-ts: touch_irq_thread prio=%d affinity=%*pbl\n\0".as_ptr()) as *const u8), (99 as i32), nr_cpu_ids, (((&raw mut (*((((&raw mut (*(ts)).irq_affinity)) as *mut cpumask))).bits)) as *mut u64)) };
            } else {
                { {
}
_printk(((b"nvt-ts: touch_irq_thread prio=%d affinity=not pinned\n\0".as_ptr()) as *const u8), (99 as i32)) };
            }
        }
        if (*(ts)).ts_selftest_process {
            { {
}
_printk(((b"nvt-ts:      ts_selftest_process is true\0".as_ptr()) as *const u8)) };
            return (((1 as i32)) as u32);
        }
        if { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *const bool)) as *const bool) } {
            return (((1 as i32)) as u32);
        }
        if { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(ts)).dev_pm_suspend)) as *mut bool)) as *const bool)) as *const bool) } {
            ret = ((wait_for_completion_timeout((((&raw mut (*(ts)).dev_pm_suspend_completion)) as *mut completion), msecs_to_jiffies((((500 as i32)) as u32)))) as i32);
            if (!((ret) != 0)) {
                { {
}
_printk(((b"nvt-ts:     system(spi) can't finished resuming procedure, skip it\n\0".as_ptr()) as *const u8)) };
                return (((1 as i32)) as u32);
            }
        }
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        if ((((bTouchIsAwake) as i32)) == ((0 as i32))) {
            pm_wakeup_event((((&raw mut (*((*(ts)).client)).dev)) as *mut device), (((5000 as i32)) as u32));
        }
        point_data = (*(ts)).data_buf;
        (*((*(ts)).data_buf).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        if ((((bTouchIsAwake) as i32)) == ((0 as i32))) {
            ret = CTP_SPI_READ((*(ts)).client, (*(ts)).data_buf, (((257 as i32)) as u16));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"nvt-ts:     CTP_SPI_READ failed!(%d)\n\0".as_ptr()) as *const u8), ret) };
                break '__lbl_XFER_ERROR;
            }
            if (nvt_wdt_fw_recovery(point_data)) != 0 {
                { {
}
_printk(((b"nvt-ts:  [DIS-TF-TOUCH] Recover for fw reset, %02X\n\0".as_ptr()) as *const u8), (((*(point_data).wrapping_offset(((1 as i32)) as isize))) as i32)) };
                if (((((*(point_data).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((254 as i32))) {
                    nvt_sw_reset_idle();
                    nvt_clear_aci_error_flag();
                }
                nvt_read_fw_history_all();
                nvt_read_print_fw_flow_debug_message();
                nvt_update_firmware(((b"novatek_ts_fw.bin\0".as_ptr()) as *mut u8));
                nvt_read_fw_history_all();
                nvt_fw_reload_recovery();
                break '__lbl_XFER_ERROR;
            }
            ret = nvt_ts_point_data_checksum(point_data, (((65 as i32)) as u8));
            if (ret) != 0 {
                break '__lbl_XFER_ERROR;
            }
            input_id = (((((((*(point_data).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((3 as i32)) as u32))) as u8);
            nvt_ts_wakeup_gesture_report(input_id, point_data);
            break '__lbl_XFER_ERROR;
        }
        ret = CTP_SPI_READ((*(ts)).client, (*(ts)).data_buf, (((((((256 as i32)).wrapping_add((((*(ts)).frame_len) as i32)))).wrapping_add((1 as i32)))) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"nvt-ts:     CTP_SPI_READ failed!(%d)\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_XFER_ERROR;
        }
        if (nvt_wdt_fw_recovery(point_data)) != 0 {
            { {
}
_printk(((b"nvt-ts:  [DIS-TF-TOUCH]  Recover for fw reset, %02X\n\0".as_ptr()) as *const u8), (((*(point_data).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            if (((((*(point_data).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((254 as i32))) {
                nvt_sw_reset_idle();
                nvt_clear_aci_error_flag();
            }
            nvt_read_fw_history_all();
            nvt_read_print_fw_flow_debug_message();
            nvt_update_firmware(((b"novatek_ts_fw.bin\0".as_ptr()) as *mut u8));
            nvt_read_fw_history_all();
            nvt_fw_reload_recovery();
            break '__lbl_XFER_ERROR;
        }
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut tp_frame)) == (tp_frame)) {
            { {
}
_printk(((b"nvt-ts:     tp_frame is null, check get_raw_data_base\0".as_ptr()) as *const u8)) };
            break '__lbl_XFER_ERROR;
        }
        if core::hint::unlikely((*(ts)).fw_debug) {
            memcpy((((*(ts)).eventbuf_debug) as *mut core::ffi::c_void), ((((*(ts)).data_buf).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), (((256 as i32)) as u64));
        }
        frame_data_packet = (((*(ts)).data_buf).wrapping_offset(((1 as i32)) as isize)).wrapping_offset(((256 as i32)) as isize);
        protocol_type = (((*(frame_data_packet))) as u16);
        crc = (*((((frame_data_packet).wrapping_offset(((4 as i32)) as isize)) as *mut u16)));
        crc_len = (*((((frame_data_packet).wrapping_offset(((8 as i32)) as isize)) as *mut i32)));
        crc_r = (*((((frame_data_packet).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
        crc_r_len = (*((((frame_data_packet).wrapping_offset(((16 as i32)) as isize)) as *mut i32)));
        if ((((((((crc_len) != ((507 as i32)))) && (((crc_len) != ((1289 as i32)))))) || (((((crc_r) as i32)) != ((((((!(((crc) as i32)))) as u16)) as i32)))))) || (((crc_r_len) != ((!(crc_len)))))) {
            { {
}
_printk(((b"nvt-ts:  packet  wrong(crc=0x%04X, crc_len=0x%08X, crc_r=0x%04X, crc_r_len=0x%08X)!\n\0".as_ptr()) as *const u8), ((crc) as i32), crc_len, ((crc_r) as i32), crc_r_len) };
            break '__lbl_XFER_ERROR;
        }
        (*(tp_frame)).time_ns = ((ktime_get_ns()) as i64);
        memcpy((((((&raw mut (*(tp_frame)).tp_raw)) as *mut u8)) as *mut core::ffi::c_void), ((frame_data_packet) as *const core::ffi::c_void), (((*(ts)).frame_len) as u64));
        (*(tp_frame)).fod_pressed = (0 as i32);
        (*(tp_frame)).fod_trackingId = (0 as i32);
        (*(tp_frame)).frame_cnt = { let __old = thp_cnt; let __nv = (__old).wrapping_add(1); thp_cnt = __nv; __old };
        notify_raw_data_update((0 as i8));
    } // label: XFER_ERROR
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 2774
unsafe extern "C" fn nvt_ts_check_chip_ver_trim(mut hw_regs: nvt_ts_hw_reg_addr_info) -> i32 {
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut retry: i32 = 0 as i32;
    let mut list: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut found_nvt_chip: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut enb_casc: u8 = 0 as u8;
    '__lbl_out: {
        buf = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        retry = (0 as i32);
        list = (0 as i32);
        i = (0 as i32);
        found_nvt_chip = (0 as i32);
        ret = ((1 as i32)).wrapping_neg();
        enb_casc = (0 as u8);
        (*(ts)).chip_ver_trim_addr = (hw_regs).chip_ver_trim_addr;
        (*(ts)).swrst_sif_addr = (hw_regs).swrst_sif_addr;
        (*(ts)).bld_spe_pups_addr = (hw_regs).bld_spe_pups_addr;
        (0 as i32);
        {
            retry = (5 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }; }
                if !(((retry) > ((0 as i32)))) { break '__kf_loop_1; }
                nvt_bootloader_reset();
                nvt_set_page((*(ts)).chip_ver_trim_addr);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*(ts)).chip_ver_trim_addr) & ((((127 as i32)) as u32)))) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (0 as u8);
                CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((7 as i32)) as u16));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*(ts)).chip_ver_trim_addr) & ((((127 as i32)) as u32)))) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (0 as u8);
                CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((7 as i32)) as u16));
                (0 as i32);
                {
                    list = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = list; let __nv = (__old).wrapping_add(1); list = __nv; __old }; }
                        if !(((((list) as u64)) < ((44 as u64)))) { break '__kf_loop_2; }
                        found_nvt_chip = (0 as i32);
                        {
                            i = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((6 as i32)))) { break '__kf_loop_3; }
                                if ((*((((&raw const ((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).mask)) as *const u8)).wrapping_offset((i) as isize))) != 0 {
                                    if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32)) != ((((*((((&raw const ((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).id)) as *const u8)).wrapping_offset((i) as isize))) as i32))) {
                                        break '__kf_loop_3;
                                    }
                                }
                            }
                        }
                        if ((i) == ((6 as i32))) {
                            found_nvt_chip = (1 as i32);
                        }
                        if (found_nvt_chip) != 0 {
                            (0 as i32);
                            if (((*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).mmap)).ENB_CASC_REG).addr) != 0 {
                                nvt_read_reg((*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).mmap)).ENB_CASC_REG, (((&raw mut (enb_casc))) as *mut u8));
                                if (((((enb_casc) as i32)) & ((1 as i32)))) != 0 {
                                    (0 as i32);
                                    (*(ts)).mmap = ((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).mmap;
                                    (*(ts)).is_cascade = ((0 as i32)) != 0;
                                } else {
                                    (0 as i32);
                                    (*(ts)).mmap = ((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).mmap_casc;
                                    (*(ts)).is_cascade = ((1 as i32)) != 0;
                                }
                            } else {
                                (*(ts)).mmap = ((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).mmap;
                            }
                            (*(ts)).hw_crc = (*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).hwinfo)).hw_crc;
                            (*(ts)).auto_copy = (*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).hwinfo)).auto_copy;
                            (*(ts)).bld_multi_header = (*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).hwinfo)).bld_multi_header;
                            (*(ts)).chip_ver_trim_addr = (*((*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).hwinfo)).hw_regs)).chip_ver_trim_addr;
                            (*(ts)).swrst_sif_addr = (*((*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).hwinfo)).hw_regs)).swrst_sif_addr;
                            (*(ts)).bld_spe_pups_addr = (*((*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).hwinfo)).hw_regs)).bld_spe_pups_addr;
                            (0 as i32);
                            ret = (0 as i32);
                            break '__lbl_out;
                        } else {
                            (*(ts)).mmap = (core::ptr::null_mut::<core::ffi::c_void>() as *const nvt_ts_mem_map);
                            ret = ((1 as i32)).wrapping_neg();
                        }
                    }
                }
                msleep((((10 as i32)) as u32));
            }
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 2913
unsafe extern "C" fn nvt_ts_check_chip_ver_trim_loop() -> i32 {
    let mut i: u8 = (0 as u8);
    let mut ret: i32 = (0 as i32);
    let mut hw_regs_table: [nvt_ts_hw_reg_addr_info; 3] = { let mut __init: [nvt_ts_hw_reg_addr_info; 3] = core::mem::zeroed();
__init[0] = hw_reg_addr_info;
__init[1] = hw_reg_addr_info_old_w_isp;
__init[2] = hw_reg_addr_info_legacy_w_isp;
__init };
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
            ret = nvt_ts_check_chip_ver_trim((*((((&raw mut (hw_regs_table))) as *mut nvt_ts_hw_reg_addr_info)).wrapping_offset((i) as isize)));
            if (!((ret) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    return ret;
}

// source line 2938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_enable_touch_raw(mut en: i32) -> i32 {
    (*(ts)).enable_touch_raw = (!((!((en) != 0))));
    add_common_data_to_buf((0 as i8), (0 as u32), (((1010 as i32)) as u32), (1 as i32), (((&raw mut (*(ts)).is_usb_exist)) as *mut i32));
    if (en) != 0 {
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        nvt_update_firmware(((b"novatek_ts_fw.bin\0".as_ptr()) as *mut u8));
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    }
    return (0 as i32);
}

// source line 2959
unsafe extern "C" fn nvt_init_touchmode_data() {
    let mut i: i32 = 0 as i32;
    (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((1 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (4 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (2 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (4 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (2 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (4 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (2 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (4 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (2 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((6 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (3 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((6 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((6 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((6 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((6 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (3 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (3 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (2 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((14 as i32)) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (1 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((14 as i32)) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((14 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((14 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((14 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((38 as i32)))) { break '__kf_loop_1; }
            (0 as i32);
        }
    }
    return;
}

// source line 3057
unsafe extern "C" fn nvt_gesture_cmd(mut gesture_type: u8) -> i32 {
    let mut cmd: i32 = (0 as i32);
    if (((((gesture_type) as i32)) & ((4 as i32)))) != 0 {
        { let __old = cmd; let __nv = (__old | ((1 as i32))); cmd = __nv; __nv };
    }
    if (((((gesture_type) as i32)) & ((2 as i32)))) != 0 {
        { let __old = cmd; let __nv = (__old | ((2 as i32))); cmd = __nv; __nv };
    }
    if (((((gesture_type) as i32)) & ((1 as i32)))) != 0 {
        { let __old = cmd; let __nv = (__old | ((4 as i32))); cmd = __nv; __nv };
    }
    return cmd;
}

// source line 3070
unsafe extern "C" fn nvt_log_gesture_state(mut ctx: *const u8, mut cmd: i32) {
    (0 as i32);
}

// source line 3078
unsafe extern "C" fn nvt_set_gesture_mode(mut value: i32) {
    if (!(!(ts).is_null())) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Driver data is not initialized\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_gesture_mode\0".as_ptr()) as *const u8), (3081 as i32)) };
        }
        return;
    }
    if (((((*(ts)).ic_state) <= ((2 as i32)))) && ((((*(ts)).ic_state) != ((4 as i32))))) {
        if (((!((*(ts)).ic_deep_sleep))) && (((((value) & ((4 as i32)))) != ((((*(ts)).gesture_command) & ((4 as i32))))))) {
            mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
            if (((value) & ((4 as i32)))) != 0 {
                nvt_irq_enable(((1 as i32)) != 0);
                nvt_xm_htc_set_fod_enable((((1 as i32)) as i16));
                { let __lp = ((&raw mut (*(ts)).gesture_command)) as *mut i32; let __old = *__lp; let __nv = (__old | ((4 as i32))); *__lp = __nv; __nv };
                (*(ts)).gesture_state = ((1 as i32)) != 0;
                dsi_panel_gesture_enable(((1 as i32)) != 0);
            } else {
                nvt_xm_htc_set_fod_enable((0 as i16));
                { let __lp = ((&raw mut (*(ts)).gesture_command)) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((4 as i32))))); *__lp = __nv; __nv };
            }
            mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        }
        (*(ts)).gesture_command_delayed = value;
        (0 as i32);
    } else {
        if (((*(ts)).ic_state) >= ((3 as i32))) {
            (0 as i32);
            (*(ts)).gesture_command = value;
            dsi_panel_gesture_enable((!((!(((*(ts)).gesture_command) != 0)))));
        }
    }
}

// source line 3151
unsafe extern "C" fn nvt_ts_gesture_rearm() -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((!(!(ts).is_null()))) || ((((bTouchIsAwake) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = nvt_ts_resume((((&raw mut (*((*(ts)).client)).dev)) as *mut device));
    if (ret) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: gesture re-arm: resume failed (%d), leaving IC alone\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_gesture_rearm\0".as_ptr()) as *const u8), (3161 as i32), ret) };
        }
        return ret;
    }
    ret = nvt_ts_suspend((((&raw mut (*((*(ts)).client)).dev)) as *mut device));
    if (ret) != 0 {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: gesture re-arm: suspend failed (%d)\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_gesture_rearm\0".as_ptr()) as *const u8), (3167 as i32), ret) };
    } else {
        (0 as i32);
    }
    return ret;
}

// source line 3175
unsafe extern "C" fn nvt_enable_gesture_mode(mut value: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut buf: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_xm_htc_set_gesture_switch((((((*(ts)).gesture_command) & ((65535 as i32)))) as i16));
    if (value) != 0 {
        msleep((((35 as i32)) as u32));
        ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        if ((ret) < ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set event page failed! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_gesture_mode\0".as_ptr()) as *const u8), (3190 as i32), ret) };
            }
            return ret;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((19 as i32)) as u8);
        ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set cmd failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_gesture_mode\0".as_ptr()) as *const u8), (3198 as i32)) };
            }
        }
        if ((((*(ts)).gesture_command) & ((4 as i32)))) != 0 {
            nvt_xm_htc_set_fod_enable((((1 as i32)) as i16));
        }
        nvt_log_gesture_state(((b"Gesture mode on\0".as_ptr()) as *const u8), nvt_gesture_cmd(xiaomi_get_gesture_type((0 as i8))));
    } else {
        ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        if ((ret) < ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set event page failed! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_gesture_mode\0".as_ptr()) as *const u8), (3207 as i32), ret) };
            }
            return ret;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((17 as i32)) as u8);
        ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set cmd failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_gesture_mode\0".as_ptr()) as *const u8), (3215 as i32)) };
            }
        }
        if !((*(ts)).ts_pinctrl).is_null() {
            ret = pinctrl_select_state((*(ts)).ts_pinctrl, (*(ts)).pinctrl_state_suspend);
            if ((ret) < ((0 as i32))) {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to select %s pinstate %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_gesture_mode\0".as_ptr()) as *const u8), (3223 as i32), ((b"pmx_ts_suspend\0".as_ptr()) as *mut u8), ret) };
                }
            }
        } else {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to init pinctrl\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_gesture_mode\0".as_ptr()) as *const u8), (3226 as i32)) };
            }
        }
        (0 as i32);
    }
    return ret;
}

// source line 3237
unsafe extern "C" fn nvt_enable_game_mode(mut value: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_nvt_enable_game_mode_err: {
        buf = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        if (*(ts)).xm_htc_sw_reset {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts->xm_htc_sw_reset=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_game_mode\0".as_ptr()) as *const u8), (3243 as i32), (((*(ts)).xm_htc_sw_reset) as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        if (*(ts)).nvt_tool_in_use {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: NVT tool in use.\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_game_mode\0".as_ptr()) as *const u8), (3248 as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        (0 as i32);
        ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Set event buffer index fail!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_game_mode\0".as_ptr()) as *const u8), (3256 as i32)) };
            }
            break '__lbl_nvt_enable_game_mode_err;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((191 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((15 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((value) & ((255 as i32)))) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
        ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((6 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Write sensitivity switch command fail!\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_enable_game_mode\0".as_ptr()) as *const u8), (3269 as i32)) };
            }
            break '__lbl_nvt_enable_game_mode_err;
        }
    } // label: nvt_enable_game_mode_err
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3278
unsafe extern "C" fn nvt_enable_thp_onoff(mut value: u32) -> i32 {
    (*(ts)).enable_touch_raw = (!((!((value) != 0))));
    return (1 as i32);
}

// source line 3284
unsafe extern "C" fn nvt_enable_thp_selfcap_scan(mut en: i32) -> i32 {
    return (0 as i32);
}

// source line 3291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_fw_reload_recovery() {
    let mut i: i32 = (0 as i32);
    (0 as i32);
    if ((!(ts).is_null()) && (!((*(ts)).input_dev).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(ts)).max_touch_num) as i32)))) { break '__kf_loop_1; }
                input_mt_slot((*(ts)).input_dev, i);
                input_report_abs((*(ts)).input_dev, (((48 as i32)) as u32), (0 as i32));
                input_report_abs((*(ts)).input_dev, (((58 as i32)) as u32), (0 as i32));
                input_mt_report_slot_state((*(ts)).input_dev, (0 as u32), ((0 as i32)) != 0);
            }
        }
        input_report_key((*(ts)).input_dev, (((330 as i32)) as u32), (0 as i32));
        input_sync((*(ts)).input_dev);
    }
    (*(ts)).is_usb_exist = ((1 as i32)).wrapping_neg();
    queue_work((*(ts)).event_wq, (((&raw mut (*(ts)).power_supply_work)) as *mut work_struct));
    if (((((!((!(!(ts).is_null()))))) && ((!((bTouchIsAwake) != 0))))) && (((*(ts)).gesture_command) != 0)) {
        nvt_enable_gesture_mode((1 as i32));
    }
    if (!((*(ts)).gamemode_enable)) {
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((12 as i32)) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((13 as i32)))) { break '__kf_loop_2; }
                (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
            }
        }
    }
    (0 as i32);
}

// source line 3339
unsafe extern "C" fn nvt_ic_switch_mode(mut gesture_type: u8) {
    nvt_set_gesture_mode(nvt_gesture_cmd(gesture_type));
}

// source line 3345
unsafe extern "C" fn nvt_cmd_mode_update(mut mode_update_flag: i64, mut mode_value: *mut i32) {
    let mut nvt_value: i32 = 0 as i32;
    if (((mode_update_flag) & ((((1 as i32)) as i64)))) != 0 {
        nvt_value = (*(mode_value).wrapping_offset(((0 as i32)) as isize));
        (0 as i32);
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        nvt_enable_game_mode(nvt_value);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        (*(ts)).gamemode_enable = (!((!((nvt_value) != 0))));
    }
}

// source line 3360
unsafe extern "C" fn nvt_set_cur_value(mut mode: i32, mut value: *mut i32) {
    let mut nvt_mode: i32 = mode;
    let mut nvt_value: i32 = (*(value).wrapping_offset(((0 as i32)) as isize));
    (0 as i32);
    if ((nvt_mode) < ((38 as i32))) {
        if ((nvt_value) > ((*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset((nvt_mode) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)))) {
            nvt_value = (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset((nvt_mode) as isize))) as *mut i32)).wrapping_offset(((4 as i32)) as isize));
        } else {
            if ((nvt_value) < ((*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset((nvt_mode) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)))) {
                nvt_value = (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset((nvt_mode) as isize))) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
            }
        }
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset((nvt_mode) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = nvt_value;
    }
    if ((((nvt_mode) == ((3058 as i32)))) && (!(ts).is_null())) {
        if ((nvt_value) == ((1 as i32))) {
            (*(ts)).gamemode_enable = ((1 as i32)) != 0;
        } else {
            if ((nvt_value) == ((0 as i32))) {
                (*(ts)).gamemode_enable = ((0 as i32)) != 0;
            }
        }
        return;
    }
    if ((((((nvt_mode) == ((1001 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        (0 as i32);
        input_report_key((*(ts)).input_dev, (((338 as i32)) as u32), (((!((!((nvt_value) != 0))))) as i32));
        input_sync((*(ts)).input_dev);
        update_fod_press_status((((!((!((nvt_value) != 0))))) as i32));
        (*(ts)).fod_finger = (!((!((nvt_value) != 0))));
        return;
    }
    if ((nvt_mode) == ((6 as i32))) {
        (0 as i32);
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset((((nvt_value).wrapping_sub((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset((((nvt_value).wrapping_sub((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset((((nvt_value).wrapping_sub((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((5 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset((((nvt_value).wrapping_sub((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i32);
        (*((((((((&raw mut (touch_mode))) as *mut [i32; 5])).wrapping_offset(((7 as i32)) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((((((&raw mut (*(ts)).gamemode_config)) as *mut [u32; 5])).wrapping_offset((((nvt_value).wrapping_sub((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i32);
    }
    if ((((((nvt_mode) == ((19 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        (0 as i32);
        if (nvt_value) != 0 {
            { let mut _wq: *mut workqueue_struct = (*(ts)).event_wq;
__flush_workqueue(_wq);
 };
            queue_work((*(ts)).event_wq, (((&raw mut (*(ts)).resume_work)) as *mut work_struct));
        } else {
            nvt_ts_suspend((((&raw mut (*((*(ts)).client)).dev)) as *mut device));
        }
        return;
    }
    if ((((((nvt_mode) == ((1000 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        if (*(ts)).ts_selftest_process {
            (*(ts)).ts_selftest_process_cmd = ((1 as i32)) != 0;
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts_selftest_process in true, delay!\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_cur_value\0".as_ptr()) as *const u8), (3423 as i32)) };
            }
            return;
        }
        if ((((((*(ts)).enable_touch_raw) as i32)) != 0) && ((((*(ts)).ic_state) >= ((3 as i32))))) {
            mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
            if (*(ts)).ts_probe_start {
                (*(ts)).ts_probe_start = ((0 as i32)) != 0;
            }
            match ((nvt_value) as i128) {
                0 => '__kf_sw_1: {
                    nvt_xm_htc_set_op_mode((((1 as i32)) as i16));
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    nvt_xm_htc_set_op_mode((((2 as i32)) as i16));
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    (0 as i32);
                    break '__kf_sw_1;
                },
            }
            mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        }
        return;
    }
    if ((((((nvt_mode) == ((1071 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        if (*(ts)).ts_selftest_process {
            (*(ts)).ts_selftest_process_cmd = ((1 as i32)) != 0;
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts_selftest_process in true, delay!\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_cur_value\0".as_ptr()) as *const u8), (3451 as i32)) };
            }
            return;
        }
        if ((((((*(ts)).enable_touch_raw) as i32)) != 0) && ((((*(ts)).ic_state) >= ((3 as i32))))) {
            mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
            nvt_xm_htc_set_idle_baseline_update();
            mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        }
        return;
    }
    if ((((nvt_mode) == ((1002 as i32)))) && (((nvt_value) >= ((0 as i32))))) {
        if (*(ts)).enable_touch_raw {
            nvt_enable_thp_selfcap_scan(nvt_value);
        }
        return;
    }
    if ((((((nvt_mode) == ((1003 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        nvt_enable_thp_onoff(((nvt_value) as u32));
        return;
    }
    if ((((((nvt_mode) == ((1004 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        return;
    }
    if ((((((nvt_mode) == ((204 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        nvt_xm_htc_set_idle_high_base_en(((nvt_value) as i16));
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return;
    }
    if ((((((nvt_mode) == ((1011 as i32)))) && (!(ts).is_null()))) && (((nvt_value) >= ((0 as i32))))) {
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        nvt_xm_htc_set_report_rate(((nvt_value) as i16));
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return;
    }
    return;
}

// source line 3494
unsafe extern "C" fn nvt_set_charge_state(mut state: i32) {
    let mut ret: i32 = 0 as i32;
    let mut buf: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    let mut tm__10: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__11: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__12: u64 = 0 as u64;
    '__lbl_charge_out: {
        buf = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        if (!(!(ts).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Driver data is not initialized\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_charge_state\0".as_ptr()) as *const u8), (3500 as i32)) };
            }
            return;
        }
        if (*(ts)).xm_htc_sw_reset {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts->xm_htc_sw_reset=%d\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_charge_state\0".as_ptr()) as *const u8), (3505 as i32), (((*(ts)).xm_htc_sw_reset) as i32)) };
            }
            return;
        }
        if (*(ts)).nvt_tool_in_use {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: NVT tool in use.\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_charge_state\0".as_ptr()) as *const u8), (3510 as i32)) };
            }
            return;
        }
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        if (bTouchIsAwake) != 0 {
            (*(ts)).is_usb_exist = (((!((!((state) != 0))))) as i32);
            (0 as i32);
            ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
            if (ret) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                    local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: set event page failed, ret = %d!\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_charge_state\0".as_ptr()) as *const u8), (3524 as i32), ret) };
                }
                break '__lbl_charge_out;
            }
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
            if ((*(ts)).is_usb_exist) != 0 {
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((83 as i32)) as u8);
            } else {
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((81 as i32)) as u8);
            }
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
            ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
            if (ret) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv__11))) as *mut timespec64));
                    local_time__12 = (((((((tv__11).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__12) as i64), (((&raw mut (tm__10))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: USB status set failed, ret = %d!\0".as_ptr()) as *const u8), (tm__10).tm_hour, (tm__10).tm_min, (tm__10).tm_sec, { let __a: i64 = (tv__11).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_charge_state\0".as_ptr()) as *const u8), (3537 as i32), ret) };
                }
            }
        }
    } // label: charge_out
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
}

// source line 3544
unsafe extern "C" fn nvt_power_supply_work(mut work: *mut work_struct) {
    let mut is_usb_exist: i32 = (0 as i32);
    is_usb_exist = (((!((!((power_supply_is_system_supplied()) != 0))))) as i32);
    nvt_set_charge_state(is_usb_exist);
}

// source line 3552
unsafe extern "C" fn nvt_touch_vendor_read() -> u8 {
    let mut value: u8 = (((52 as i32)) as u8);
    (0 as i32);
    return value;
}

// source line 3559
unsafe extern "C" fn nvt_panel_vendor_read() -> u8 {
    let mut value: u8 = (((48 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    if (!(!(ts).is_null())) {
        return value;
    }
    if (*(ts)).lkdown_readed {
        value = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    } else {
        ret = ((mi_dsi_panel_lockdown_info_read((((&raw mut (*(ts)).lockdown_info)) as *mut u8))) as i32);
        if ((ret) <= ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: can't get lockdown info\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_panel_vendor_read\0".as_ptr()) as *const u8), (3570 as i32)) };
            }
            return value;
        }
        value = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*(ts)).lkdown_readed = ((1 as i32)) != 0;
    }
    (0 as i32);
    return value;
}

// source line 3581
unsafe extern "C" fn nvt_panel_color_read() -> u8 {
    let mut value: u8 = (((50 as i32)) as u8);
    return value;
}

// source line 3587
unsafe extern "C" fn nvt_panel_display_read() -> u8 {
    let mut value: u8 = (((48 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    if (!(!(ts).is_null())) {
        return value;
    }
    if (*(ts)).lkdown_readed {
        value = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
    } else {
        ret = ((mi_dsi_panel_lockdown_info_read((((&raw mut (*(ts)).lockdown_info)) as *mut u8))) as i32);
        if ((ret) <= ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: can't get lockdown info\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_panel_display_read\0".as_ptr()) as *const u8), (3599 as i32)) };
            }
            return value;
        }
        value = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*(ts)).lkdown_readed = ((1 as i32)) != 0;
    }
    (0 as i32);
    return value;
}

// source line 3609
unsafe extern "C" fn nvt_ic_self_test(mut r#type: *mut u8, mut result: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(ts).is_null())) {
        (0 as i32);
        return ((5 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (!((strncmp(((b"short\0".as_ptr()) as *const u8), ((r#type) as *const u8), (((5 as i32)) as u64))) != 0)) {
        ret = nvt_ic_self_test_short();
        if (ret) != 0 {
            (0 as i32);
        }
    } else {
        if (!((strncmp(((b"open\0".as_ptr()) as *const u8), ((r#type) as *const u8), (((4 as i32)) as u64))) != 0)) {
            ret = nvt_ic_self_test_open();
            if (ret) != 0 {
                (0 as i32);
            }
        } else {
            if (!((strncmp(((b"i2c\0".as_ptr()) as *const u8), ((r#type) as *const u8), (((3 as i32)) as u64))) != 0)) {
                ret = nvt_get_fw_info();
            } else {
                ret = (1 as i32);
            }
        }
    }
    if ((ret) == ((0 as i32))) {
        (*(result)) = (2 as i32);
    } else {
        (*(result)) = (1 as i32);
    }
    return (0 as i32);
}

// source line 3649
unsafe extern "C" fn nvt_touch_doze_analysis(mut input: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut irq_status: i32 = ((1 as i32)).wrapping_neg();
    (0 as i32);
    if (!(!(ts).is_null())) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    match ((input) as i128) {
        0 => '__kf_sw_1: {
            { let mut _wq: *mut workqueue_struct = (*(ts)).event_wq;
__flush_workqueue(_wq);
 };
            (*(ts)).doze_test = ((1 as i32)) != 0;
            nvt_ts_suspend((((&raw mut (*((*(ts)).client)).dev)) as *mut device));
            queue_work((*(ts)).event_wq, (((&raw mut (*(ts)).resume_work)) as *mut work_struct));
            { let mut _wq: *mut workqueue_struct = (*(ts)).event_wq;
__flush_workqueue(_wq);
 };
            (*(ts)).doze_test = ((0 as i32)) != 0;
            (0 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
            ret = nvt_update_firmware(((b"novatek_ts_fw.bin\0".as_ptr()) as *mut u8));
            mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
            if (ret) != 0 {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_update_firmware failed. ret = %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_touch_doze_analysis\0".as_ptr()) as *const u8), (3673 as i32), ret) };
                }
            }
            (0 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            nvt_irq_enable(((1 as i32)) != 0);
            (0 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            nvt_irq_enable(((0 as i32)) != 0);
            (0 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((*((*(ts)).client)).irq) != 0 {
                (*(ts)).irq_thread_tuned = ((0 as i32)) != 0;
                ret = request_threaded_irq((((*((*(ts)).client)).irq) as u32), Some(nvt_ts_work_func_irq_handler), Some(nvt_ts_work_func), (((((*(ts)).int_trigger_type) | ((((8192 as i32)) as u32)))) as u64), ((b"xiaomi_tp\0".as_ptr()) as *const u8), ((ts) as *mut core::ffi::c_void));
                if ((ret) != ((0 as i32))) {
                    {
                        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                        let mut local_time: u64 = 0 as u64;
                        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: request irq failed. ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_touch_doze_analysis\0".as_ptr()) as *const u8), (3694 as i32), ret) };
                    }
                } else {
                    nvt_irq_enable(((1 as i32)) != 0);
                    nvt_apply_irq_affinity(ts);
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            irq_status = (if ((gpio_get_value((((*(ts)).irq_gpio) as u32))) == ((0 as i32))) { (0 as i32) } else { (1 as i32) });
            (0 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            nvt_ts_suspend((((&raw mut (*((*(ts)).client)).dev)) as *mut device));
            (0 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            { let mut _wq: *mut workqueue_struct = (*(ts)).event_wq;
__flush_workqueue(_wq);
 };
            queue_work((*(ts)).event_wq, (((&raw mut (*(ts)).resume_work)) as *mut work_struct));
            (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
        },
    }
    return irq_status;
}

// source line 3723
unsafe extern "C" fn nvt_lockdown_info_read(mut lockdown_info_buf: *mut u8) -> i32 {
    let mut value: u8 = (((48 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    if (!(!(ts).is_null())) {
        return ((value) as i32);
    }
    if (*(ts)).lkdown_readed {
        (*(lockdown_info_buf).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((3 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((4 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((4 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((5 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((6 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((6 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((7 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((7 as i32)) as isize));
    } else {
        ret = ((mi_dsi_panel_lockdown_info_read((((&raw mut (*(ts)).lockdown_info)) as *mut u8))) as i32);
        if ((ret) <= ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: can't get lockdown info\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_lockdown_info_read\0".as_ptr()) as *const u8), (3743 as i32)) };
            }
            return ((value) as i32);
        }
        (*(lockdown_info_buf).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((3 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((4 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((4 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((5 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((6 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((6 as i32)) as isize));
        (*(lockdown_info_buf).wrapping_offset(((7 as i32)) as isize)) = (*((((&raw mut (*(ts)).lockdown_info)) as *mut u8)).wrapping_offset(((7 as i32)) as isize));
        (*(ts)).lkdown_readed = ((1 as i32)) != 0;
    }
    (0 as i32);
    return (0 as i32);
}

// source line 3760
unsafe extern "C" fn nvt_ic_get_fw_version(mut fw_version_buf: *mut u8) -> i32 {
    let mut cnt: i32 = (0 as i32);
    if (nvt_get_fw_info()) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_fw_info ERROR\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ic_get_fw_version\0".as_ptr()) as *const u8), (3764 as i32)) };
        }
        return ((11 as i32)).wrapping_neg();
    }
    cnt = snprintf(((((fw_version_buf).wrapping_offset((cnt) as isize))) as *mut u8), (((((64 as i32)).wrapping_sub(cnt))) as u64), ((b"fw_ver:0x%02X  \0".as_ptr()) as *const u8), (((*(ts)).fw_ver) as i32));
    { let __old = cnt; let __nv = __old.wrapping_add(snprintf(((((fw_version_buf).wrapping_offset((cnt) as isize))) as *mut u8), (((((64 as i32)).wrapping_sub(cnt))) as u64), ((b"fw_type:0x%02X  \0".as_ptr()) as *const u8), (((*(ts)).fw_type) as i32))); cnt = __nv; __nv };
    { let __old = cnt; let __nv = __old.wrapping_add(snprintf(((((fw_version_buf).wrapping_offset((cnt) as isize))) as *mut u8), (((((64 as i32)).wrapping_sub(cnt))) as u64), ((b"nvt_pid:0x%04X\n\0".as_ptr()) as *const u8), (((*(ts)).nvt_pid) as i32))); cnt = __nv; __nv };
    (0 as i32);
    return (0 as i32);
}

// source line 3794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_set_dbgfw_status(mut enable: bool) {
    (*(ts)).fw_debug = enable;
}

// source line 3799
unsafe extern "C" fn tpdbg_shutdown(mut ts_core: *mut nvt_ts_data, mut enable: bool) {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    if enable {
        ret = nvt_write_addr((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))), (((26 as i32)) as u8));
        if ((ret) < ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: disable tp sensor failed!\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"tpdbg_shutdown\0".as_ptr()) as *const u8), (3807 as i32)) };
            }
        }
    } else {
        ret = nvt_write_addr((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))), (((21 as i32)) as u8));
        if ((ret) < ((0 as i32))) {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: enable tp sensor failed!\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"tpdbg_shutdown\0".as_ptr()) as *const u8), (3813 as i32)) };
            }
        }
    }
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
}

// source line 3819
unsafe extern "C" fn tpdbg_suspend(mut ts_core: *mut nvt_ts_data, mut enable: bool) {
    if enable {
        nvt_ts_suspend((((&raw mut (*((*(ts_core)).client)).dev)) as *mut device));
    } else {
        nvt_ts_resume((((&raw mut (*((*(ts_core)).client)).dev)) as *mut device));
    }
}

// source line 3827
unsafe extern "C" fn tpdbg_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 3834
unsafe extern "C" fn tpdbg_read(mut file: *mut file, mut buf: *mut u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut str: *const u8 = ((b"cmd support as below:\n \t\t\t\techo \"irq-disable\" or \"irq-enable\" to ctrl irq\n \t\t\t\techo \"tp-sd-en\" or \"tp-sd-off\" to ctrl panel on or off sensor\n \t\t\t\techo \"tp-suspend-en\" or \"tp-suspend-off\" to ctrl panel in or off suspend status\n \t\t\t\techo \"fw-debug-on\" or \"fw-debug-off\" to on or off fw debug function\n\0".as_ptr()) as *const u8);
    let mut pos: i64 = (*(ppos));
    let mut len: i32 = ((strlen(str)) as i32);
    if ((pos) < ((0 as i64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((pos) >= (((len) as i64))) {
        return (0 as i64);
    }
    if (copy_to_user(((buf) as *mut core::ffi::c_void), ((str) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*(ppos)) = ((pos).wrapping_add(((len) as i64)));
    return ((len) as i64);
}

// source line 3859
unsafe extern "C" fn tpdbg_write(mut file: *mut file, mut buf: *const u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut ts_core: *mut nvt_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data);
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ts_core = (((*(file)).private_data) as *mut nvt_ts_data);
        cmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        ret = ((size) as i32);
        if (!(!(cmd).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((cmd) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), size)) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (*(cmd).wrapping_offset((size) as isize)) = (0 as u8);
        if (!((strncmp(((cmd) as *const u8), ((b"irq-disable\0".as_ptr()) as *const u8), (((11 as i32)) as u64))) != 0)) {
            nvt_irq_enable(((0 as i32)) != 0);
        } else {
            if (!((strncmp(((cmd) as *const u8), ((b"irq-enable\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)) {
                nvt_irq_enable(((1 as i32)) != 0);
            } else {
                if (!((strncmp(((cmd) as *const u8), ((b"tp-sd-en\0".as_ptr()) as *const u8), (((8 as i32)) as u64))) != 0)) {
                    tpdbg_shutdown(ts_core, ((1 as i32)) != 0);
                } else {
                    if (!((strncmp(((cmd) as *const u8), ((b"tp-sd-off\0".as_ptr()) as *const u8), (((9 as i32)) as u64))) != 0)) {
                        tpdbg_shutdown(ts_core, ((0 as i32)) != 0);
                    } else {
                        if (!((strncmp(((cmd) as *const u8), ((b"tp-suspend-en\0".as_ptr()) as *const u8), (((13 as i32)) as u64))) != 0)) {
                            tpdbg_suspend(ts_core, ((1 as i32)) != 0);
                        } else {
                            if (!((strncmp(((cmd) as *const u8), ((b"tp-suspend-off\0".as_ptr()) as *const u8), (((14 as i32)) as u64))) != 0)) {
                                tpdbg_suspend(ts_core, ((0 as i32)) != 0);
                            } else {
                                if (!((strncmp(((cmd) as *const u8), ((b"fw-debug-on\0".as_ptr()) as *const u8), (((11 as i32)) as u64))) != 0)) {
                                    nvt_set_dbgfw_status(((1 as i32)) != 0);
                                } else {
                                    if (!((strncmp(((cmd) as *const u8), ((b"fw-debug-off\0".as_ptr()) as *const u8), (((12 as i32)) as u64))) != 0)) {
                                        nvt_set_dbgfw_status(((0 as i32)) != 0);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } // label: out
    kfree(((cmd) as *const core::ffi::c_void));
    return ((ret) as i64);
    0 as i64
}

// source line 3903
unsafe extern "C" fn tpdbg_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 3918
unsafe extern "C" fn nvt_resume_work(mut work: *mut work_struct) {
    let mut ts_core: *mut nvt_ts_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((416 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut nvt_ts_data) };
    nvt_ts_resume((((&raw mut (*((*(ts_core)).client)).dev)) as *mut device));
}

// source line 3925
unsafe extern "C" fn nvt_pinctrl_init(mut nvt_data: *mut nvt_ts_data) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    '__lbl_err_pinctrl_get: {
        '__lbl_err_pinctrl_lookup: {
            retval = (0 as i32);
            (*(nvt_data)).ts_pinctrl = devm_pinctrl_get((((&raw mut (*((*(nvt_data)).client)).dev)) as *mut device));
            (0 as i32);
            if IS_ERR_OR_NULL((((*(nvt_data)).ts_pinctrl) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err((((*(nvt_data)).ts_pinctrl) as *const core::ffi::c_void))) as i32);
                {
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Target does not use pinctrl %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_pinctrl_init\0".as_ptr()) as *const u8), (3933 as i32), retval) };
                }
                break '__lbl_err_pinctrl_get;
            }
            (*(nvt_data)).pinctrl_state_active = pinctrl_lookup_state((*(nvt_data)).ts_pinctrl, ((b"pmx_ts_active\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(nvt_data)).pinctrl_state_active) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err((((*(nvt_data)).pinctrl_state_active) as *const core::ffi::c_void))) as i32);
                {
                    ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                    local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Can not lookup %s pinstate %d\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_pinctrl_init\0".as_ptr()) as *const u8), (3943 as i32), ((b"pmx_ts_active\0".as_ptr()) as *mut u8), retval) };
                }
                break '__lbl_err_pinctrl_lookup;
            }
            (*(nvt_data)).pinctrl_state_suspend = pinctrl_lookup_state((*(nvt_data)).ts_pinctrl, ((b"pmx_ts_suspend\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(nvt_data)).pinctrl_state_suspend) as *const core::ffi::c_void)) {
                retval = ((__kforge_ptr_err((((*(nvt_data)).pinctrl_state_suspend) as *const core::ffi::c_void))) as i32);
                {
                    ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                    local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Can not lookup %s pinstate %d\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_pinctrl_init\0".as_ptr()) as *const u8), (3953 as i32), ((b"pmx_ts_suspend\0".as_ptr()) as *mut u8), retval) };
                }
                break '__lbl_err_pinctrl_lookup;
            }
            return (0 as i32);
        } // label: err_pinctrl_lookup
        devm_pinctrl_put((*(nvt_data)).ts_pinctrl);
    } // label: err_pinctrl_get
    (*(nvt_data)).ts_pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
    return retval;
    0 as i32
}

// source line 3974
unsafe extern "C" fn nvt_ts_probe(mut client: *mut spi_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut par: sched_param = core::mem::zeroed::<sched_param>();
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut _res__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__6: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__7: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__8: u64 = 0 as u64;
    let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__11: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__12: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__13: u64 = 0 as u64;
    let mut _res__14: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__15: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__16: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__17: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__18: u64 = 0 as u64;
    let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__21: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__22: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__23: u64 = 0 as u64;
    let mut tm__24: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__25: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__26: u64 = 0 as u64;
    let mut tm__27: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__28: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__29: u64 = 0 as u64;
    let mut tm__30: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__31: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__32: u64 = 0 as u64;
    let mut tm__33: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__34: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__35: u64 = 0 as u64;
    let mut tm__36: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__37: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__38: u64 = 0 as u64;
    let mut tm__39: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__40: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__41: u64 = 0 as u64;
    let mut tm__43: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__44: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__45: u64 = 0 as u64;
    let mut tm__46: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__47: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__48: u64 = 0 as u64;
    let mut tm__49: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__50: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__51: u64 = 0 as u64;
    let mut tm__52: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__53: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__54: u64 = 0 as u64;
    let mut _res__55: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__56: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__57: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__58: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__59: u64 = 0 as u64;
    let mut tm__61: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__62: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__63: u64 = 0 as u64;
    let mut tm__64: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__65: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__66: u64 = 0 as u64;
    let mut tm__67: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__68: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__69: u64 = 0 as u64;
    let mut _res__70: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__71: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__72: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__73: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__74: u64 = 0 as u64;
    let mut tm__77: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__78: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__79: u64 = 0 as u64;
    let mut tm__80: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__81: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__82: u64 = 0 as u64;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__42: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__60: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__75: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__76: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_malloc_xbuf: {
        '__lbl_err_malloc_rbuf: {
            '__lbl_err_malloc_data_buf: {
                '__lbl_err_malloc_eventbuf_debug: {
                    '__lbl_err_ckeck_full_duplex: {
                        '__lbl_err_spi_setup: {
                            '__lbl_err_gpio_config_failed: {
                                '__lbl_err_chipvertrim_failed: {
                                    '__lbl_err_input_dev_alloc_failed: {
                                        '__lbl_err_input_register_device_failed: {
                                            '__lbl_err_int_request_failed: {
                                                '__lbl_err_create_nvt_fwu_wq_failed: {
                                                '__lbl_err_flash_proc_init_failed: {
                                                '__lbl_err_extra_proc_init_failed: {
                                                '__lbl_err_mp_proc_init_failed: {
                                                '__lbl_err_alloc_work_thread_failed: {
                                                ret = (0 as i32);
                                                retry = (0 as i32);
                                                par = { let mut __init: sched_param = core::mem::zeroed();
__init.sched_priority = (99 as i32);
__init };
                                                (0 as i32);
                                                if !((*(client)).controller).is_null() {
                                                    ret = sched_setscheduler_nocheck((*((*((*(client)).controller)).kworker)).task, (1 as i32), (((((&raw mut (par))) as *mut sched_param)) as *const sched_param));
                                                    if ((ret) < ((0 as i32))) {
                                                        {
                                                            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                                                            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                                                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to improve SPI thread prio\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (3990 as i32)) };
                                                        }
                                                    } else {
                                                        (0 as i32);
                                                    }
                                                }
                                                ts = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((5880u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((5880u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut nvt_ts_data);
                                                if ((ts) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                                                        local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: failed to allocated memory for nvt ts data\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4000 as i32)) };
                                                    }
                                                    return ((12 as i32)).wrapping_neg();
                                                }
                                                (*(ts)).xbuf = (({ { let mut _res__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__4 = __kvmalloc_node_noprof((((64514 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__4 = __kvmalloc_node_noprof((((64514 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__4 } }) as *mut u8);
                                                if (((*(ts)).xbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__7))) as *mut timespec64));
                                                        local_time__8 = (((((((tv__7).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__8) as i64), (((&raw mut (tm__6))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for xbuf failed!\n\0".as_ptr()) as *const u8), (tm__6).tm_hour, (tm__6).tm_min, (tm__6).tm_sec, { let __a: i64 = (tv__7).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4006 as i32)) };
                                                    }
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_err_malloc_xbuf;
                                                }
                                                (*(ts)).rbuf = (({ { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = __kvmalloc_node_noprof((((8192 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__9 = __kvmalloc_node_noprof((((8192 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__9 } }) as *mut u8);
                                                if (((*(ts)).rbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__12))) as *mut timespec64));
                                                        local_time__13 = (((((((tv__12).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__13) as i64), (((&raw mut (tm__11))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for rbuf failed!\n\0".as_ptr()) as *const u8), (tm__11).tm_hour, (tm__11).tm_min, (tm__11).tm_sec, { let __a: i64 = (tv__12).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4013 as i32)) };
                                                    }
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_err_malloc_rbuf;
                                                }
                                                (*(ts)).data_buf = (({ { let mut _res__14: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__15: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__14 = __kvmalloc_node_noprof((((8192 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__14 = __kvmalloc_node_noprof((((8192 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__14 } }) as *mut u8);
                                                if (((*(ts)).data_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__17))) as *mut timespec64));
                                                        local_time__18 = (((((((tv__17).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__18) as i64), (((&raw mut (tm__16))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for data_buf failed!\n\0".as_ptr()) as *const u8), (tm__16).tm_hour, (tm__16).tm_min, (tm__16).tm_sec, { let __a: i64 = (tv__17).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4021 as i32)) };
                                                    }
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_err_malloc_data_buf;
                                                }
                                                (*(ts)).eventbuf_debug = (({ { let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__19 = __kvmalloc_node_noprof((((256 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__19 = __kvmalloc_node_noprof((((256 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__19 } }) as *mut u8);
                                                if (((*(ts)).eventbuf_debug) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__22))) as *mut timespec64));
                                                        local_time__23 = (((((((tv__22).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__23) as i64), (((&raw mut (tm__21))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: kzalloc for eventbuf_debug failed!\n\0".as_ptr()) as *const u8), (tm__21).tm_hour, (tm__21).tm_min, (tm__21).tm_sec, { let __a: i64 = (tv__22).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4028 as i32)) };
                                                    }
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_err_malloc_eventbuf_debug;
                                                }
                                                (*(ts)).frame_len = (((7934 as i32)) as u16);
                                                (*(ts)).client = client;
                                                spi_set_drvdata(client, ((ts) as *mut core::ffi::c_void));
                                                if ((((((*((*((*(ts)).client)).controller)).flags) as u64)) & ((1 as u64)))) != 0 {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__25))) as *mut timespec64));
                                                        local_time__26 = (((((((tv__25).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__26) as i64), (((&raw mut (tm__24))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Full duplex not supported by master\n\0".as_ptr()) as *const u8), (tm__24).tm_hour, (tm__24).tm_min, (tm__24).tm_sec, { let __a: i64 = (tv__25).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4041 as i32)) };
                                                    }
                                                    ret = ((5 as i32)).wrapping_neg();
                                                    break '__lbl_err_ckeck_full_duplex;
                                                }
                                                (*((*(ts)).client)).bits_per_word = (((8 as i32)) as u8);
                                                (*((*(ts)).client)).mode = (0 as u32);
                                                ((*((*(ts)).client)).cs_setup).value = (((300 as i32)) as u16);
                                                ((*((*(ts)).client)).cs_setup).unit = (((1 as i32)) as u8);
                                                ((*((*(ts)).client)).cs_hold).value = (((300 as i32)) as u16);
                                                ((*((*(ts)).client)).cs_hold).unit = (((1 as i32)) as u8);
                                                (0 as i32);
                                                ret = spi_setup((*(ts)).client);
                                                if ((ret) < ((0 as i32))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__28))) as *mut timespec64));
                                                        local_time__29 = (((((((tv__28).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__29) as i64), (((&raw mut (tm__27))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to perform SPI setup\n\0".as_ptr()) as *const u8), (tm__27).tm_hour, (tm__27).tm_min, (tm__27).tm_sec, { let __a: i64 = (tv__28).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4061 as i32)) };
                                                    }
                                                    break '__lbl_err_spi_setup;
                                                }
                                                (0 as i32);
                                                ret = nvt_parse_dt((((&raw mut (*(client)).dev)) as *mut device));
                                                if (ret) != 0 {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__31))) as *mut timespec64));
                                                        local_time__32 = (((((((tv__31).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__32) as i64), (((&raw mut (tm__30))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: [DIS-TF-TOUCH] parse dt error\n\0".as_ptr()) as *const u8), (tm__30).tm_hour, (tm__30).tm_min, (tm__30).tm_sec, { let __a: i64 = (tv__31).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4083 as i32)) };
                                                    }
                                                    break '__lbl_err_spi_setup;
                                                }
                                                ret = nvt_pinctrl_init(ts);
                                                if (((!((ret) != 0))) && (!((*(ts)).ts_pinctrl).is_null())) {
                                                    ret = pinctrl_select_state((*(ts)).ts_pinctrl, (*(ts)).pinctrl_state_active);
                                                    if ((ret) < ((0 as i32))) {
                                                        {
                                                            ktime_get_real_ts64((((&raw mut (tv__34))) as *mut timespec64));
                                                            local_time__35 = (((((((tv__34).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                            rtc_time64_to_tm(((local_time__35) as i64), (((&raw mut (tm__33))) as *mut rtc_time));
                                                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to select %s pinstate %d\n\0".as_ptr()) as *const u8), (tm__33).tm_hour, (tm__33).tm_min, (tm__33).tm_sec, { let __a: i64 = (tv__34).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4093 as i32), ((b"pmx_ts_active\0".as_ptr()) as *mut u8), ret) };
                                                        }
                                                    }
                                                } else {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__37))) as *mut timespec64));
                                                        local_time__38 = (((((((tv__37).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__38) as i64), (((&raw mut (tm__36))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to init pinctrl\n\0".as_ptr()) as *const u8), (tm__36).tm_hour, (tm__36).tm_min, (tm__36).tm_sec, { let __a: i64 = (tv__37).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4096 as i32)) };
                                                    }
                                                }
                                                ret = nvt_gpio_config(ts);
                                                if (ret) != 0 {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__40))) as *mut timespec64));
                                                        local_time__41 = (((((((tv__40).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__41) as i64), (((&raw mut (tm__39))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: [DIS-TF-TOUCH] gpio config error!\n\0".as_ptr()) as *const u8), (tm__39).tm_hour, (tm__39).tm_min, (tm__39).tm_sec, { let __a: i64 = (tv__40).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4103 as i32)) };
                                                    }
                                                    break '__lbl_err_gpio_config_failed;
                                                }
                                                {
                                                    __mutex_init((((&raw mut (*(ts)).lock)) as *mut mutex), ((b"&ts->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                                }
                                                {
                                                    __mutex_init((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex), ((b"&ts->xbuf_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__42))) as *mut lock_class_key));
                                                }
                                                nvt_eng_reset();
                                                msleep((((10 as i32)) as u32));
                                                ret = nvt_ts_check_chip_ver_trim_loop();
                                                if (ret) != 0 {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__44))) as *mut timespec64));
                                                        local_time__45 = (((((((tv__44).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__45) as i64), (((&raw mut (tm__43))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: [DIS-TF-TOUCH] chip is not identified\n\0".as_ptr()) as *const u8), (tm__43).tm_hour, (tm__43).tm_min, (tm__43).tm_sec, { let __a: i64 = (tv__44).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4123 as i32)) };
                                                    }
                                                    ret = ((22 as i32)).wrapping_neg();
                                                    break '__lbl_err_chipvertrim_failed;
                                                }
                                                (*(ts)).input_dev = input_allocate_device();
                                                if (((*(ts)).input_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__47))) as *mut timespec64));
                                                        local_time__48 = (((((((tv__47).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__48) as i64), (((&raw mut (tm__46))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: allocate input device failed\n\0".as_ptr()) as *const u8), (tm__46).tm_hour, (tm__46).tm_min, (tm__46).tm_sec, { let __a: i64 = (tv__47).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4131 as i32)) };
                                                    }
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_err_input_dev_alloc_failed;
                                                }
                                                (*(ts)).max_touch_num = (((10 as i32)) as u8);
                                                (*(ts)).int_trigger_type = (((1 as i32)) as u32);
                                                (*(ts)).ts_probe_start = ((1 as i32)) != 0;
                                                (*((((&raw mut (*((*(ts)).input_dev)).evbit)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (11 as u64);
                                                (*((((&raw mut (*((*(ts)).input_dev)).keybit)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = (1024 as u64);
                                                { let __lp = ((((((&raw mut (*((*(ts)).input_dev)).keybit)) as *mut u64)).wrapping_offset(((5 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
                                                { let __lp = ((((((&raw mut (*((*(ts)).input_dev)).keybit)) as *mut u64)).wrapping_offset(((5 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((262144 as u64))); *__lp = __nv; __nv };
                                                (*((((&raw mut (*((*(ts)).input_dev)).propbit)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (2 as u64);
                                                input_mt_init_slots((*(ts)).input_dev, (((*(ts)).max_touch_num) as u32), (0 as u32));
                                                input_set_abs_params((*(ts)).input_dev, (((58 as i32)) as u32), (0 as i32), (1 as i32), (0 as i32), (0 as i32));
                                                input_set_abs_params((*(ts)).input_dev, (((48 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
                                                input_set_abs_params((*(ts)).input_dev, (((53 as i32)) as u32), (0 as i32), (127999 as i32), (0 as i32), (0 as i32));
                                                input_set_abs_params((*(ts)).input_dev, (((54 as i32)) as u32), (0 as i32), (277199 as i32), (0 as i32), (0 as i32));
                                                {
                                                    retry = (0 as i32);
                                                    let mut __kf_first_1: bool = true;
                                                    '__kf_loop_1: loop {
                                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
                                                        if !(((((retry) as u64)) < ((14 as u64)))) { break '__kf_loop_1; }
                                                        input_set_capability((*(ts)).input_dev, (((1 as i32)) as u32), (((*((((&raw const (gesture_key_array))) as *const u16)).wrapping_offset((retry) as isize))) as u32));
                                                    }
                                                }
                                                sprintf((((((&raw mut (*(ts)).phys)) as *mut i8)) as *mut u8), ((b"input/ts\0".as_ptr()) as *const u8));
                                                (*((*(ts)).input_dev)).name = ((b"NVTCapacitiveTouchScreen\0".as_ptr()) as *const u8);
                                                (*((*(ts)).input_dev)).phys = (((((&raw mut (*(ts)).phys)) as *mut i8)) as *const u8);
                                                ((*((*(ts)).input_dev)).id).bustype = (((28 as i32)) as u16);
                                                input_set_events_per_packet((*(ts)).input_dev, (1024 as i32));
                                                ret = input_register_device((*(ts)).input_dev);
                                                if (ret) != 0 {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__50))) as *mut timespec64));
                                                        local_time__51 = (((((((tv__50).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__51) as i64), (((&raw mut (tm__49))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: register input device (%s) failed. ret=%d\n\0".as_ptr()) as *const u8), (tm__49).tm_hour, (tm__49).tm_min, (tm__49).tm_sec, { let __a: i64 = (tv__50).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4214 as i32), (*((*(ts)).input_dev)).name, ret) };
                                                    }
                                                    break '__lbl_err_input_register_device_failed;
                                                }
                                                (*(client)).irq = gpio_to_irq((((*(ts)).irq_gpio) as u32));
                                                if ((*(client)).irq) != 0 {
                                                    (0 as i32);
                                                    (*(ts)).irq_enabled = ((1 as i32)) != 0;
                                                    ret = request_threaded_irq((((*(client)).irq) as u32), Some(nvt_ts_work_func_irq_handler), Some(nvt_ts_work_func), (((((*(ts)).int_trigger_type) | ((((8192 as i32)) as u32)))) as u64), ((b"xiaomi_tp\0".as_ptr()) as *const u8), ((ts) as *mut core::ffi::c_void));
                                                    if ((ret) != ((0 as i32))) {
                                                        {
                                                            ktime_get_real_ts64((((&raw mut (tv__53))) as *mut timespec64));
                                                            local_time__54 = (((((((tv__53).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                            rtc_time64_to_tm(((local_time__54) as i64), (((&raw mut (tm__52))) as *mut rtc_time));
                                                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: request irq failed. ret=%d\n\0".as_ptr()) as *const u8), (tm__52).tm_hour, (tm__52).tm_min, (tm__52).tm_sec, { let __a: i64 = (tv__53).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4231 as i32), ret) };
                                                        }
                                                        break '__lbl_err_int_request_failed;
                                                    } else {
                                                        nvt_irq_enable(((0 as i32)) != 0);
                                                        nvt_apply_irq_affinity(ts);
                                                        (0 as i32);
                                                    }
                                                }
                                                device_init_wakeup((((&raw mut (*((*(ts)).client)).dev)) as *mut device), ((1 as i32)) != 0);
                                                (*(ts)).nvt_tool_in_use = ((0 as i32)) != 0;
                                                (*(ts)).limit_version = (0 as u32);
                                                (*(ts)).xm_htc_sw_reset = ((1 as i32)) != 0;
                                                nvt_fwu_wq = { { let mut _res__55: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__56: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__55 = alloc_workqueue_noprof(((b"nvt_fwu_wq\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__55 = alloc_workqueue_noprof(((b"nvt_fwu_wq\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (1 as i32));
}
_res__55 } };
                                                if (!(!(nvt_fwu_wq).is_null())) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__58))) as *mut timespec64));
                                                        local_time__59 = (((((((tv__58).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__59) as i64), (((&raw mut (tm__57))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_fwu_wq create workqueue failed\n\0".as_ptr()) as *const u8), (tm__57).tm_hour, (tm__57).tm_min, (tm__57).tm_sec, { let __a: i64 = (tv__58).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4253 as i32)) };
                                                    }
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_err_create_nvt_fwu_wq_failed;
                                                }
                                                {
                                                    {
                                                        {
                                                            __init_work((((&raw mut (*((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                                            (*((((&raw mut (*((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                                            (*((((&raw mut (*((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(Boot_Update_Firmware);
                                                        }
                                                    }
                                                    timer_init_key((((&raw mut (*((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                                }
                                                queue_delayed_work(nvt_fwu_wq, (((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work), msecs_to_jiffies((((3000 as i32)) as u32)));
                                                (0 as i32);
                                                ret = nvt_flash_proc_init();
                                                if ((ret) != ((0 as i32))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__62))) as *mut timespec64));
                                                        local_time__63 = (((((((tv__62).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__63) as i64), (((&raw mut (tm__61))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt flash proc init failed. ret=%d\n\0".as_ptr()) as *const u8), (tm__61).tm_hour, (tm__61).tm_min, (tm__61).tm_sec, { let __a: i64 = (tv__62).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4281 as i32), ret) };
                                                    }
                                                    break '__lbl_err_flash_proc_init_failed;
                                                }
                                                ret = nvt_extra_proc_init();
                                                if ((ret) != ((0 as i32))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__65))) as *mut timespec64));
                                                        local_time__66 = (((((((tv__65).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__66) as i64), (((&raw mut (tm__64))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt extra proc init failed. ret=%d\n\0".as_ptr()) as *const u8), (tm__64).tm_hour, (tm__64).tm_min, (tm__64).tm_sec, { let __a: i64 = (tv__65).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4289 as i32), ret) };
                                                    }
                                                    break '__lbl_err_extra_proc_init_failed;
                                                }
                                                ret = nvt_mp_proc_init();
                                                if ((ret) != ((0 as i32))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__68))) as *mut timespec64));
                                                        local_time__69 = (((((((tv__68).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__69) as i64), (((&raw mut (tm__67))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt mp proc init failed. ret=%d\n\0".as_ptr()) as *const u8), (tm__67).tm_hour, (tm__67).tm_min, (tm__67).tm_sec, { let __a: i64 = (tv__68).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4297 as i32), ret) };
                                                    }
                                                    break '__lbl_err_mp_proc_init_failed;
                                                }
                                                (*(ts)).fw_debug = ((0 as i32)) != 0;
                                                (*(ts)).lkdown_readed = ((0 as i32)) != 0;
                                                (*(ts)).xm_htc_polled = ((0 as i32)) != 0;
                                                (*(ts)).ts_selftest_process = ((0 as i32)) != 0;
                                                (*(ts)).ts_selftest_process_cmd = ((0 as i32)) != 0;
                                                (*(ts)).event_wq = { { let mut _res__70: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__71: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__70 = alloc_workqueue_noprof(((b"nvt-event-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__70 = alloc_workqueue_noprof(((b"nvt-event-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
}
_res__70 } };
                                                if (!(!((*(ts)).event_wq).is_null())) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__73))) as *mut timespec64));
                                                        local_time__74 = (((((((tv__73).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__74) as i64), (((&raw mut (tm__72))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Can not create work thread for suspend/resume!!\0".as_ptr()) as *const u8), (tm__72).tm_hour, (tm__72).tm_min, (tm__72).tm_sec, { let __a: i64 = (tv__73).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4343 as i32)) };
                                                    }
                                                    ret = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_err_alloc_work_thread_failed;
                                                }
                                                (*(ts)).is_usb_exist = ((1 as i32)).wrapping_neg();
                                                {
                                                    {
                                                        __init_work((((&raw mut (*(ts)).power_supply_work)) as *mut work_struct), (0 as i32));
                                                        (*((((&raw mut (*(ts)).power_supply_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(ts)).power_supply_work)) as *mut work_struct))).entry)) as *mut list_head));
                                                        (*((((&raw mut (*(ts)).power_supply_work)) as *mut work_struct))).func = Some(nvt_power_supply_work);
                                                    }
                                                }
                                                (*(ts)).xm_htc_report_coordinate = ((0 as i32)) != 0;
                                                (*(ts)).enable_touch_raw = ((1 as i32)) != 0;
                                                (*(ts)).report_rate = (((240 as i32)) as i16);
                                                (*(ts)).gesture_command = (0 as i32);
                                                (*(ts)).ic_state = (4 as i32);
                                                (*(ts)).dev_pm_suspend = ((0 as i32)) != 0;
                                                init_completion((((&raw mut (*(ts)).dev_pm_suspend_completion)) as *mut completion));
                                                (*(ts)).gesture_command_delayed = ((1 as i32)).wrapping_neg();
                                                (*(ts)).gamemode_enable = ((0 as i32)) != 0;
                                                (*(ts)).game_in_whitelist = ((0 as i32)) != 0;
                                                (*(ts)).game_in_whitelist_bak = ((0 as i32)) != 0;
                                                {
                                                    {
                                                        __init_work((((&raw mut (*(ts)).resume_work)) as *mut work_struct), (0 as i32));
                                                        (*((((&raw mut (*(ts)).resume_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(ts)).resume_work)) as *mut work_struct))).entry)) as *mut list_head));
                                                        (*((((&raw mut (*(ts)).resume_work)) as *mut work_struct))).func = Some(nvt_resume_work);
                                                    }
                                                }
                                                memset((((((&raw mut (hardware_param).config_file_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
                                                if (!(((*(ts)).lcd_id_value) != 0)) {
                                                    memcpy((((((&raw mut (hardware_param).config_file_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"o10u_nova_csot_thp_config.ini\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"o10u_nova_csot_thp_config.ini\0".as_ptr()) as *const u8)));
                                                } else {
                                                    memcpy((((((&raw mut (hardware_param).config_file_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"o10u_nova_tm_thp_config.ini\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"o10u_nova_tm_thp_config.ini\0".as_ptr()) as *const u8)));
                                                }
                                                memset((((((&raw mut (hardware_param).driver_version)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
                                                memcpy((((((&raw mut (hardware_param).driver_version)) as *mut u8)) as *mut core::ffi::c_void), ((b"nvt_version_2025.08.28-001\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"nvt_version_2025.08.28-001\0".as_ptr()) as *const u8)));
                                                nvt_lockdown_info_read((((&raw mut (hardware_param).lockdown_info)) as *mut u8));
                                                (hardware_param).x_resolution = (((1280 as i32)) as u16);
                                                (hardware_param).y_resolution = (((2772 as i32)) as u16);
                                                (hardware_param).super_resolution_factor = (((100 as i32)) as u8);
                                                (hardware_param).rx_num = (((18 as i32)) as u16);
                                                (hardware_param).tx_num = (((39 as i32)) as u16);
                                                (hardware_param).frame_data_page_size = (((2 as i32)) as u8);
                                                (hardware_param).frame_data_buf_size = (((10 as i32)) as u8);
                                                (hardware_param).raw_data_page_size = (((8 as i32)) as u8);
                                                (hardware_param).raw_data_buf_size = (((5 as i32)) as u8);
                                                (0 as i32);
                                                (0 as i32);
                                                (0 as i32);
                                                (0 as i32);
                                                (0 as i32);
                                                (0 as i32);
                                                (0 as i32);
                                                (0 as i32);
                                                memset((((((&raw mut (hardware_operation))) as *mut hardware_operation)) as *mut core::ffi::c_void), (0 as i32), (264u64));
                                                (hardware_operation).ic_resume_suspend = Some(nvt_ts_resume_suspend);
                                                (hardware_operation).ic_self_test = Some(nvt_ic_self_test);
                                                (hardware_operation).ic_data_collect = (Option::<unsafe extern "C" fn(*mut u8, *mut i32) -> i32>::None);
                                                (hardware_operation).ic_get_lockdown_info = Some(nvt_lockdown_info_read);
                                                (hardware_operation).ic_set_charge_state = Some(nvt_set_charge_state);
                                                (hardware_operation).ic_get_fw_version = Some(nvt_ic_get_fw_version);
                                                (hardware_operation).ic_switch_mode = Some(nvt_ic_switch_mode);
                                                (hardware_operation).set_mode_value = Some(nvt_set_cur_value);
                                                (hardware_operation).ic_gesture_rearm = Some(nvt_ts_gesture_rearm);
                                                (hardware_operation).set_mode_long_value = (Option::<unsafe extern "C" fn(*mut i32, i32)>::None);
                                                (hardware_operation).palm_sensor_write = (Option::<unsafe extern "C" fn(i32) -> i32>::None);
                                                (hardware_operation).cmd_update_func = Some(nvt_cmd_mode_update);
                                                (hardware_operation).panel_vendor_read = Some(nvt_panel_vendor_read);
                                                (hardware_operation).panel_color_read = Some(nvt_panel_color_read);
                                                (hardware_operation).panel_display_read = Some(nvt_panel_display_read);
                                                (hardware_operation).touch_vendor_read = Some(nvt_touch_vendor_read);
                                                (hardware_operation).get_touch_ic_buffer = (Option::<unsafe extern "C" fn(u64, *mut u8)>::None);
                                                (hardware_operation).touch_doze_analysis = Some(nvt_touch_doze_analysis);
                                                (hardware_operation).enable_touch_raw = Some(nvt_enable_touch_raw);
                                                (hardware_operation).htc_ic_setModeValue = Some(nvt_htc_ic_setModeValue);
                                                (hardware_operation).htc_ic_getModeValue = Some(nvt_htc_ic_getModeValue);
                                                nvt_init_touchmode_data();
                                                register_touch_panel((((&raw mut (*(client)).dev)) as *mut device), (0 as i8), (((&raw mut (hardware_param))) as *mut hardware_param), (((&raw mut (hardware_operation))) as *mut hardware_operation));
                                                xiaomi_register_panel_notifier((((&raw mut (*(client)).dev)) as *mut device), (0 as i8), (1 as i32), (0 as i32));
                                                (*(ts)).debugfs = debugfs_create_dir(((b"tp_debug\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
                                                if !((*(ts)).debugfs).is_null() {
                                                    debugfs_create_file_full(((b"switch_state\0".as_ptr()) as *const u8), (((432 as i32)) as u16), (*(ts)).debugfs, ((ts) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (tpdbg_ops))) as *const file_operations));
                                                }
                                                bTouchIsAwake = (((1 as i32)) as u8);
                                                nvt_irq_enable(((1 as i32)) != 0);
                                                ret = ((mi_dsi_panel_lockdown_info_read((((&raw mut (*(ts)).lockdown_info)) as *mut u8))) as i32);
                                                if ((ret) < ((0 as i32))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__78))) as *mut timespec64));
                                                        local_time__79 = (((((((tv__78).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__79) as i64), (((&raw mut (tm__77))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: can't get lockdown info\0".as_ptr()) as *const u8), (tm__77).tm_hour, (tm__77).tm_min, (tm__77).tm_sec, { let __a: i64 = (tv__78).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4465 as i32)) };
                                                    }
                                                } else {
                                                    (0 as i32);
                                                    (*(ts)).lkdown_readed = ((1 as i32)) != 0;
                                                    (0 as i32);
                                                }
                                                {
                                                    {
                                                    }
                                                }
                                                if (!(nvt_edge_filter_params_valid((((((&raw mut (edge_filter_params))) as *mut i32)) as *const i32), (12 as i32)))) {
                                                    {
                                                        ktime_get_real_ts64((((&raw mut (tv__81))) as *mut timespec64));
                                                        local_time__82 = (((((((tv__81).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                                                        rtc_time64_to_tm(((local_time__82) as i64), (((&raw mut (tm__80))) as *mut rtc_time));
                                                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: [DIS-TF-TOUCH] edge filter params invalid, skip!\n\0".as_ptr()) as *const u8), (tm__80).tm_hour, (tm__80).tm_min, (tm__80).tm_sec, { let __a: i64 = (tv__81).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (4478 as i32)) };
                                                    }
                                                } else {
                                                    add_common_data_to_buf((0 as i8), (((7 as i32)) as u32), (((15 as i32)) as u32), (96 as i32), (((&raw mut (edge_filter_params))) as *mut i32));
                                                }
                                                (0 as i32);
                                                return (0 as i32);
                                                } // label: err_alloc_work_thread_failed
                                                if !((*(ts)).event_wq).is_null() {
                                                    cancel_work_sync((((&raw mut (*(ts)).power_supply_work)) as *mut work_struct));
                                                    destroy_workqueue((*(ts)).event_wq);
                                                    (*(ts)).event_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
                                                }
                                                nvt_mp_proc_deinit();
                                                } // label: err_mp_proc_init_failed
                                                nvt_extra_proc_deinit();
                                                } // label: err_extra_proc_init_failed
                                                nvt_flash_proc_deinit();
                                                } // label: err_flash_proc_init_failed
                                                if !(nvt_fwu_wq).is_null() {
                                                    cancel_delayed_work_sync((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work));
                                                    destroy_workqueue(nvt_fwu_wq);
                                                    nvt_fwu_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
                                                }
                                                } // label: err_create_nvt_fwu_wq_failed
                                                device_init_wakeup((((&raw mut (*((*(ts)).client)).dev)) as *mut device), ((0 as i32)) != 0);
                                                free_irq((((*(client)).irq) as u32), ((ts) as *mut core::ffi::c_void));
                                            } // label: err_int_request_failed
                                            input_unregister_device((*(ts)).input_dev);
                                            (*(ts)).input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
                                        } // label: err_input_register_device_failed
                                        if !((*(ts)).input_dev).is_null() {
                                            input_free_device((*(ts)).input_dev);
                                            (*(ts)).input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
                                        }
                                    } // label: err_input_dev_alloc_failed
                                } // label: err_chipvertrim_failed
                                mutex_destroy((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
                                mutex_destroy((((&raw mut (*(ts)).lock)) as *mut mutex));
                                nvt_gpio_deconfig(ts);
                            } // label: err_gpio_config_failed
                        } // label: err_spi_setup
                    } // label: err_ckeck_full_duplex
                    spi_set_drvdata(client, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if !((*(ts)).eventbuf_debug).is_null() {
                        kfree((((*(ts)).eventbuf_debug) as *const core::ffi::c_void));
                        (*(ts)).eventbuf_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                } // label: err_malloc_eventbuf_debug
                if !((*(ts)).data_buf).is_null() {
                    kvfree((((*(ts)).data_buf) as *const core::ffi::c_void));
                    (*(ts)).data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                }
            } // label: err_malloc_data_buf
            if !((*(ts)).rbuf).is_null() {
                kvfree((((*(ts)).rbuf) as *const core::ffi::c_void));
                (*(ts)).rbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
        } // label: err_malloc_rbuf
        if !((*(ts)).xbuf).is_null() {
            kvfree((((*(ts)).xbuf) as *const core::ffi::c_void));
            (*(ts)).xbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    } // label: err_malloc_xbuf
    if !(ts).is_null() {
        kfree(((ts) as *const core::ffi::c_void));
        ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data);
    }
    return ret;
    0 as i32
}

// source line 4596
unsafe extern "C" fn nvt_ts_remove(mut client: *mut spi_device) {
    (0 as i32);
    nvt_mp_proc_deinit();
    nvt_extra_proc_deinit();
    nvt_flash_proc_deinit();
    if !(nvt_fwu_wq).is_null() {
        cancel_delayed_work_sync((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work));
        destroy_workqueue(nvt_fwu_wq);
        nvt_fwu_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    device_init_wakeup((((&raw mut (*((*(ts)).client)).dev)) as *mut device), ((0 as i32)) != 0);
    nvt_irq_enable(((0 as i32)) != 0);
    free_irq((((*(client)).irq) as u32), ((ts) as *mut core::ffi::c_void));
    mutex_destroy((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(ts)).lock)) as *mut mutex));
    nvt_gpio_deconfig(ts);
    if !((*(ts)).input_dev).is_null() {
        input_unregister_device((*(ts)).input_dev);
        (*(ts)).input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    spi_set_drvdata(client, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if !((*(ts)).eventbuf_debug).is_null() {
        kvfree((((*(ts)).eventbuf_debug) as *const core::ffi::c_void));
        (*(ts)).eventbuf_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(ts)).data_buf).is_null() {
        kvfree((((*(ts)).data_buf) as *const core::ffi::c_void));
        (*(ts)).data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(ts)).rbuf).is_null() {
        kvfree((((*(ts)).rbuf) as *const core::ffi::c_void));
        (*(ts)).rbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(ts)).xbuf).is_null() {
        kvfree((((*(ts)).xbuf) as *const core::ffi::c_void));
        (*(ts)).xbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(ts).is_null() {
        kfree(((ts) as *const core::ffi::c_void));
        ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data);
    }
    if !((*(ts)).event_wq).is_null() {
        cancel_work_sync((((&raw mut (*(ts)).power_supply_work)) as *mut work_struct));
        destroy_workqueue((*(ts)).event_wq);
        (*(ts)).event_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    if !((*(ts)).data_buf).is_null() {
        kfree((((*(ts)).data_buf) as *const core::ffi::c_void));
        (*(ts)).data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
}

// source line 4699
unsafe extern "C" fn suspend_mode_proc(mut state: u32) {
    let mut suspend_status: i32 = ((state) as i32);
    add_common_data_to_buf((0 as i8), (0 as u32), (((27 as i32)) as u32), (1 as i32), (((&raw mut (suspend_status))) as *mut i32));
}

// source line 4706
unsafe extern "C" fn nvt_ts_resume_suspend(mut is_resume: bool, mut gesture_type: u8) -> i32 {
    let mut result: i32 = (0 as i32);
    result = (if (((is_resume) as i32)) != 0 { nvt_ts_resume((((&raw mut (*((*(ts)).client)).dev)) as *mut device)) } else { nvt_ts_suspend((((&raw mut (*((*(ts)).client)).dev)) as *mut device)) });
    return result;
}

// source line 4722
unsafe extern "C" fn nvt_ts_suspend(mut dev: *mut device) -> i32 {
    let mut gesture_command: i32 = 0 as i32;
    (*(ts)).nvt_tool_in_use = ((0 as i32)) != 0;
    if (!((bTouchIsAwake) != 0)) {
        (0 as i32);
        return (0 as i32);
    }
    (0 as i32);
    pm_stay_awake(dev);
    (*(ts)).ic_state = (0 as i32);
    gesture_command = nvt_gesture_cmd(xiaomi_get_gesture_type((0 as i8)));
    if (!((gesture_command) != 0)) {
        nvt_irq_enable(((0 as i32)) != 0);
    }
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    (*(ts)).gesture_command = gesture_command;
    (*(ts)).gesture_state = (!((!(((*(ts)).gesture_command) != 0))));
    dsi_panel_gesture_enable((*(ts)).gesture_state);
    if ((*(ts)).gesture_command) != 0 {
        nvt_enable_gesture_mode((1 as i32));
    } else {
        nvt_enable_gesture_mode((0 as i32));
        (*(ts)).ic_deep_sleep = ((1 as i32)) != 0;
    }
    msleep((((50 as i32)) as u32));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    if (*(ts)).fod_finger {
        (0 as i32);
        nvt_ts_fod_up_report();
    }
    if (*(ts)).enable_touch_raw {
        suspend_mode_proc((((1 as i32)) as u32));
    }
    (*(ts)).gamemode_enable = ((0 as i32)) != 0;
    bTouchIsAwake = (0 as u8);
    if core::hint::likely((((*(ts)).ic_state) == ((0 as i32)))) {
        (*(ts)).ic_state = (1 as i32);
    } else {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: IC state may error,caused by suspend/resume flow, please CHECK!!\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_suspend\0".as_ptr()) as *const u8), (4797 as i32)) };
        }
    }
    pm_relax(dev);
    (0 as i32);
    return (0 as i32);
}

// source line 4814
unsafe extern "C" fn nvt_ts_resume(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ic_ret: i32 = (0 as i32);
    let mut pm_wake_status: bool = ((0 as i32)) != 0;
    (*(ts)).nvt_tool_in_use = ((0 as i32)) != 0;
    if (bTouchIsAwake) != 0 {
        (0 as i32);
        return (0 as i32);
    }
    (0 as i32);
    if (*(ts)).dev_pm_suspend {
        pm_stay_awake(dev);
        pm_wake_status = ((1 as i32)) != 0;
    }
    (*(ts)).ic_state = (2 as i32);
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    if (*(ts)).ic_deep_sleep {
        if !((*(ts)).ts_pinctrl).is_null() {
            ret = pinctrl_select_state((*(ts)).ts_pinctrl, (*(ts)).pinctrl_state_active);
            if ((ret) < ((0 as i32))) {
                {
                    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                    let mut local_time: u64 = 0 as u64;
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to select %s pinstate %d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (4843 as i32), ((b"pmx_ts_active\0".as_ptr()) as *mut u8), ret) };
                }
            }
        } else {
            {
                let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
                let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
                let mut local_time: u64 = 0 as u64;
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Failed to init pinctrl\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (4846 as i32)) };
            }
        }
    }
    if (nvt_update_firmware(((b"novatek_ts_fw.bin\0".as_ptr()) as *mut u8))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: download firmware failed, ignore check fw state\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (4863 as i32)) };
        }
        ic_ret = ((5 as i32)).wrapping_neg();
    } else {
        ic_ret = nvt_check_fw_reset_state((((161 as i32)) as u32));
        if (ic_ret) != 0 {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: IC did not come back after reset (%d), touch and wake gestures are dead until the next resume\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (4869 as i32), ic_ret) };
        }
    }
    if (*(ts)).ic_deep_sleep {
        nvt_irq_enable(((1 as i32)) != 0);
        (*(ts)).ic_deep_sleep = ((0 as i32)) != 0;
    }
    bTouchIsAwake = (((1 as i32)) as u8);
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    if (*(ts)).fod_finger {
        nvt_ts_fod_up_report();
    }
    if (*(ts)).enable_touch_raw {
        suspend_mode_proc((0 as u32));
    }
    if core::hint::likely((((*(ts)).ic_state) == ((2 as i32)))) {
        (*(ts)).ic_state = (3 as i32);
    } else {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: IC state may error,caused by suspend/resume flow, please CHECK!!\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (4900 as i32)) };
        }
    }
    queue_work((*(ts)).event_wq, (((&raw mut (*(ts)).power_supply_work)) as *mut work_struct));
    if (((*(ts)).gesture_command_delayed) >= ((0 as i32))) {
        nvt_set_gesture_mode((*(ts)).gesture_command_delayed);
        (*(ts)).gesture_command_delayed = ((1 as i32)).wrapping_neg();
    }
    if pm_wake_status {
        pm_relax(dev);
    }
    (0 as i32);
    return ic_ret;
}

// source line 5015
unsafe extern "C" fn nvt_pm_suspend(mut dev: *mut device) -> i32 {
    (0 as i32);
    if (((((((device_may_wakeup(dev)) as i32)) != 0) && (((*(ts)).gesture_command) != 0))) && ((!((*(ts)).ic_deep_sleep)))) {
        (0 as i32);
        (*(ts)).irq_wake_armed = (!((enable_irq_wake((((*((*(ts)).client)).irq) as u32))) != 0));
    }
    (*(ts)).dev_pm_suspend = ((1 as i32)) != 0;
    reinit_completion((((&raw mut (*(ts)).dev_pm_suspend_completion)) as *mut completion));
    (0 as i32);
    return (0 as i32);
}

// source line 5031
unsafe extern "C" fn nvt_pm_resume(mut dev: *mut device) -> i32 {
    (0 as i32);
    if (*(ts)).irq_wake_armed {
        (0 as i32);
        disable_irq_wake((((*((*(ts)).client)).irq) as u32));
        (*(ts)).irq_wake_armed = ((0 as i32)) != 0;
    }
    (*(ts)).dev_pm_suspend = ((0 as i32)) != 0;
    complete((((&raw mut (*(ts)).dev_pm_suspend_completion)) as *mut completion));
    (0 as i32);
    return (0 as i32);
}

// source line 5078
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn nvt_driver_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_err_driver: {
        ret = (0 as i32);
        (0 as i32);
        ret = __spi_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (nvt_spi_driver))) as *mut spi_driver));
        if (ret) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: failed to add spi driver\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_driver_init\0".as_ptr()) as *const u8), (5087 as i32)) };
            }
            break '__lbl_err_driver;
        }
        (0 as i32);
    } // label: err_driver
    return ret;
    0 as i32
}

// source line 5104
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn nvt_driver_exit() {
    spi_unregister_driver((((&raw mut (nvt_spi_driver))) as *mut spi_driver));
}

