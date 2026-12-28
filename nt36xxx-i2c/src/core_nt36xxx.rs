// ===========================================================================
// LAYER 1: Module Core Logic — nt36xxx
// Source: qcom/opensource/touch-drivers/nt36xxx/nt36xxx.c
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
    #[unsafe(no_mangle)]
    pub static mut ts: *mut nvt_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data);
    pub static mut nvt_fwu_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    pub static mut active_panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    pub static mut bTouchIsAwake: u8 = (0 as u8);
    pub static mut NVT_proc_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static nvt_flash_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_flash_open);
__init.proc_release = Some(nvt_flash_close);
__init.proc_read = Some(nvt_flash_read);
__init } };
    pub static trim_id_table: [nvt_ts_trim_id_table; 26] = unsafe { { let mut __init: [nvt_ts_trim_id_table; 26] = core::mem::zeroed();
__init[0].id[0] = (((32 as i32)) as u8);
__init[0].id[1] = (((255 as i32)) as u8);
__init[0].id[2] = (((255 as i32)) as u8);
__init[0].id[3] = (((114 as i32)) as u8);
__init[0].id[4] = (((102 as i32)) as u8);
__init[0].id[5] = (((3 as i32)) as u8);
__init[0].mask[0] = (((1 as i32)) as u8);
__init[0].mask[1] = (0 as u8);
__init[0].mask[2] = (0 as u8);
__init[0].mask[3] = (((1 as i32)) as u8);
__init[0].mask[4] = (((1 as i32)) as u8);
__init[0].mask[5] = (((1 as i32)) as u8);
__init[0].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[0].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[1].id[0] = (0 as u8);
__init[1].id[1] = (((255 as i32)) as u8);
__init[1].id[2] = (((255 as i32)) as u8);
__init[1].id[3] = (((128 as i32)) as u8);
__init[1].id[4] = (((102 as i32)) as u8);
__init[1].id[5] = (((3 as i32)) as u8);
__init[1].mask[0] = (((1 as i32)) as u8);
__init[1].mask[1] = (0 as u8);
__init[1].mask[2] = (0 as u8);
__init[1].mask[3] = (((1 as i32)) as u8);
__init[1].mask[4] = (((1 as i32)) as u8);
__init[1].mask[5] = (((1 as i32)) as u8);
__init[1].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[1].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[2].id[0] = (((12 as i32)) as u8);
__init[2].id[1] = (((255 as i32)) as u8);
__init[2].id[2] = (((255 as i32)) as u8);
__init[2].id[3] = (((37 as i32)) as u8);
__init[2].id[4] = (((101 as i32)) as u8);
__init[2].id[5] = (((3 as i32)) as u8);
__init[2].mask[0] = (((1 as i32)) as u8);
__init[2].mask[1] = (0 as u8);
__init[2].mask[2] = (0 as u8);
__init[2].mask[3] = (((1 as i32)) as u8);
__init[2].mask[4] = (((1 as i32)) as u8);
__init[2].mask[5] = (((1 as i32)) as u8);
__init[2].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[2].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[3].id[0] = (((14 as i32)) as u8);
__init[3].id[1] = (((255 as i32)) as u8);
__init[3].id[2] = (((255 as i32)) as u8);
__init[3].id[3] = (((114 as i32)) as u8);
__init[3].id[4] = (((102 as i32)) as u8);
__init[3].id[5] = (((3 as i32)) as u8);
__init[3].mask[0] = (((1 as i32)) as u8);
__init[3].mask[1] = (0 as u8);
__init[3].mask[2] = (0 as u8);
__init[3].mask[3] = (((1 as i32)) as u8);
__init[3].mask[4] = (((1 as i32)) as u8);
__init[3].mask[5] = (((1 as i32)) as u8);
__init[3].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[3].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[4].id[0] = (((12 as i32)) as u8);
__init[4].id[1] = (((255 as i32)) as u8);
__init[4].id[2] = (((255 as i32)) as u8);
__init[4].id[3] = (((114 as i32)) as u8);
__init[4].id[4] = (((102 as i32)) as u8);
__init[4].id[5] = (((3 as i32)) as u8);
__init[4].mask[0] = (((1 as i32)) as u8);
__init[4].mask[1] = (0 as u8);
__init[4].mask[2] = (0 as u8);
__init[4].mask[3] = (((1 as i32)) as u8);
__init[4].mask[4] = (((1 as i32)) as u8);
__init[4].mask[5] = (((1 as i32)) as u8);
__init[4].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[4].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[5].id[0] = (((255 as i32)) as u8);
__init[5].id[1] = (((255 as i32)) as u8);
__init[5].id[2] = (((255 as i32)) as u8);
__init[5].id[3] = (((38 as i32)) as u8);
__init[5].id[4] = (((101 as i32)) as u8);
__init[5].id[5] = (((3 as i32)) as u8);
__init[5].mask[0] = (0 as u8);
__init[5].mask[1] = (0 as u8);
__init[5].mask[2] = (0 as u8);
__init[5].mask[3] = (((1 as i32)) as u8);
__init[5].mask[4] = (((1 as i32)) as u8);
__init[5].mask[5] = (((1 as i32)) as u8);
__init[5].mmap = (((&raw const (NT36526_memory_map))) as *const nvt_ts_mem_map);
__init[5].hwinfo = (((((&raw mut (NT36526_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[6].id[0] = (((255 as i32)) as u8);
__init[6].id[1] = (((255 as i32)) as u8);
__init[6].id[2] = (((255 as i32)) as u8);
__init[6].id[3] = (((117 as i32)) as u8);
__init[6].id[4] = (((102 as i32)) as u8);
__init[6].id[5] = (((3 as i32)) as u8);
__init[6].mask[0] = (0 as u8);
__init[6].mask[1] = (0 as u8);
__init[6].mask[2] = (0 as u8);
__init[6].mask[3] = (((1 as i32)) as u8);
__init[6].mask[4] = (((1 as i32)) as u8);
__init[6].mask[5] = (((1 as i32)) as u8);
__init[6].mmap = (((&raw const (NT36675_memory_map))) as *const nvt_ts_mem_map);
__init[6].hwinfo = (((((&raw mut (NT36675_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[7].id[0] = (((11 as i32)) as u8);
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
__init[7].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[7].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[8].id[0] = (((11 as i32)) as u8);
__init[8].id[1] = (((255 as i32)) as u8);
__init[8].id[2] = (((255 as i32)) as u8);
__init[8].id[3] = (((130 as i32)) as u8);
__init[8].id[4] = (((102 as i32)) as u8);
__init[8].id[5] = (((3 as i32)) as u8);
__init[8].mask[0] = (((1 as i32)) as u8);
__init[8].mask[1] = (0 as u8);
__init[8].mask[2] = (0 as u8);
__init[8].mask[3] = (((1 as i32)) as u8);
__init[8].mask[4] = (((1 as i32)) as u8);
__init[8].mask[5] = (((1 as i32)) as u8);
__init[8].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[8].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[9].id[0] = (((11 as i32)) as u8);
__init[9].id[1] = (((255 as i32)) as u8);
__init[9].id[2] = (((255 as i32)) as u8);
__init[9].id[3] = (((37 as i32)) as u8);
__init[9].id[4] = (((101 as i32)) as u8);
__init[9].id[5] = (((3 as i32)) as u8);
__init[9].mask[0] = (((1 as i32)) as u8);
__init[9].mask[1] = (0 as u8);
__init[9].mask[2] = (0 as u8);
__init[9].mask[3] = (((1 as i32)) as u8);
__init[9].mask[4] = (((1 as i32)) as u8);
__init[9].mask[5] = (((1 as i32)) as u8);
__init[9].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[9].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[10].id[0] = (((10 as i32)) as u8);
__init[10].id[1] = (((255 as i32)) as u8);
__init[10].id[2] = (((255 as i32)) as u8);
__init[10].id[3] = (((114 as i32)) as u8);
__init[10].id[4] = (((101 as i32)) as u8);
__init[10].id[5] = (((3 as i32)) as u8);
__init[10].mask[0] = (((1 as i32)) as u8);
__init[10].mask[1] = (0 as u8);
__init[10].mask[2] = (0 as u8);
__init[10].mask[3] = (((1 as i32)) as u8);
__init[10].mask[4] = (((1 as i32)) as u8);
__init[10].mask[5] = (((1 as i32)) as u8);
__init[10].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[10].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[11].id[0] = (((10 as i32)) as u8);
__init[11].id[1] = (((255 as i32)) as u8);
__init[11].id[2] = (((255 as i32)) as u8);
__init[11].id[3] = (((114 as i32)) as u8);
__init[11].id[4] = (((102 as i32)) as u8);
__init[11].id[5] = (((3 as i32)) as u8);
__init[11].mask[0] = (((1 as i32)) as u8);
__init[11].mask[1] = (0 as u8);
__init[11].mask[2] = (0 as u8);
__init[11].mask[3] = (((1 as i32)) as u8);
__init[11].mask[4] = (((1 as i32)) as u8);
__init[11].mask[5] = (((1 as i32)) as u8);
__init[11].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[11].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[12].id[0] = (((10 as i32)) as u8);
__init[12].id[1] = (((255 as i32)) as u8);
__init[12].id[2] = (((255 as i32)) as u8);
__init[12].id[3] = (((130 as i32)) as u8);
__init[12].id[4] = (((102 as i32)) as u8);
__init[12].id[5] = (((3 as i32)) as u8);
__init[12].mask[0] = (((1 as i32)) as u8);
__init[12].mask[1] = (0 as u8);
__init[12].mask[2] = (0 as u8);
__init[12].mask[3] = (((1 as i32)) as u8);
__init[12].mask[4] = (((1 as i32)) as u8);
__init[12].mask[5] = (((1 as i32)) as u8);
__init[12].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[12].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[13].id[0] = (((10 as i32)) as u8);
__init[13].id[1] = (((255 as i32)) as u8);
__init[13].id[2] = (((255 as i32)) as u8);
__init[13].id[3] = (((112 as i32)) as u8);
__init[13].id[4] = (((102 as i32)) as u8);
__init[13].id[5] = (((3 as i32)) as u8);
__init[13].mask[0] = (((1 as i32)) as u8);
__init[13].mask[1] = (0 as u8);
__init[13].mask[2] = (0 as u8);
__init[13].mask[3] = (((1 as i32)) as u8);
__init[13].mask[4] = (((1 as i32)) as u8);
__init[13].mask[5] = (((1 as i32)) as u8);
__init[13].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[13].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[14].id[0] = (((11 as i32)) as u8);
__init[14].id[1] = (((255 as i32)) as u8);
__init[14].id[2] = (((255 as i32)) as u8);
__init[14].id[3] = (((112 as i32)) as u8);
__init[14].id[4] = (((102 as i32)) as u8);
__init[14].id[5] = (((3 as i32)) as u8);
__init[14].mask[0] = (((1 as i32)) as u8);
__init[14].mask[1] = (0 as u8);
__init[14].mask[2] = (0 as u8);
__init[14].mask[3] = (((1 as i32)) as u8);
__init[14].mask[4] = (((1 as i32)) as u8);
__init[14].mask[5] = (((1 as i32)) as u8);
__init[14].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[14].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[15].id[0] = (((10 as i32)) as u8);
__init[15].id[1] = (((255 as i32)) as u8);
__init[15].id[2] = (((255 as i32)) as u8);
__init[15].id[3] = (((114 as i32)) as u8);
__init[15].id[4] = (((103 as i32)) as u8);
__init[15].id[5] = (((3 as i32)) as u8);
__init[15].mask[0] = (((1 as i32)) as u8);
__init[15].mask[1] = (0 as u8);
__init[15].mask[2] = (0 as u8);
__init[15].mask[3] = (((1 as i32)) as u8);
__init[15].mask[4] = (((1 as i32)) as u8);
__init[15].mask[5] = (((1 as i32)) as u8);
__init[15].mmap = (((&raw const (NT36672A_memory_map))) as *const nvt_ts_mem_map);
__init[15].hwinfo = (((((&raw mut (NT36672A_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[16].id[0] = (((85 as i32)) as u8);
__init[16].id[1] = (0 as u8);
__init[16].id[2] = (((255 as i32)) as u8);
__init[16].id[3] = (0 as u8);
__init[16].id[4] = (0 as u8);
__init[16].id[5] = (0 as u8);
__init[16].mask[0] = (((1 as i32)) as u8);
__init[16].mask[1] = (((1 as i32)) as u8);
__init[16].mask[2] = (0 as u8);
__init[16].mask[3] = (((1 as i32)) as u8);
__init[16].mask[4] = (((1 as i32)) as u8);
__init[16].mask[5] = (((1 as i32)) as u8);
__init[16].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[16].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[17].id[0] = (((85 as i32)) as u8);
__init[17].id[1] = (((114 as i32)) as u8);
__init[17].id[2] = (((255 as i32)) as u8);
__init[17].id[3] = (0 as u8);
__init[17].id[4] = (0 as u8);
__init[17].id[5] = (0 as u8);
__init[17].mask[0] = (((1 as i32)) as u8);
__init[17].mask[1] = (((1 as i32)) as u8);
__init[17].mask[2] = (0 as u8);
__init[17].mask[3] = (((1 as i32)) as u8);
__init[17].mask[4] = (((1 as i32)) as u8);
__init[17].mask[5] = (((1 as i32)) as u8);
__init[17].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[17].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[18].id[0] = (((170 as i32)) as u8);
__init[18].id[1] = (0 as u8);
__init[18].id[2] = (((255 as i32)) as u8);
__init[18].id[3] = (0 as u8);
__init[18].id[4] = (0 as u8);
__init[18].id[5] = (0 as u8);
__init[18].mask[0] = (((1 as i32)) as u8);
__init[18].mask[1] = (((1 as i32)) as u8);
__init[18].mask[2] = (0 as u8);
__init[18].mask[3] = (((1 as i32)) as u8);
__init[18].mask[4] = (((1 as i32)) as u8);
__init[18].mask[5] = (((1 as i32)) as u8);
__init[18].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[18].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[19].id[0] = (((170 as i32)) as u8);
__init[19].id[1] = (((114 as i32)) as u8);
__init[19].id[2] = (((255 as i32)) as u8);
__init[19].id[3] = (0 as u8);
__init[19].id[4] = (0 as u8);
__init[19].id[5] = (0 as u8);
__init[19].mask[0] = (((1 as i32)) as u8);
__init[19].mask[1] = (((1 as i32)) as u8);
__init[19].mask[2] = (0 as u8);
__init[19].mask[3] = (((1 as i32)) as u8);
__init[19].mask[4] = (((1 as i32)) as u8);
__init[19].mask[5] = (((1 as i32)) as u8);
__init[19].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[19].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[20].id[0] = (((255 as i32)) as u8);
__init[20].id[1] = (((255 as i32)) as u8);
__init[20].id[2] = (((255 as i32)) as u8);
__init[20].id[3] = (((114 as i32)) as u8);
__init[20].id[4] = (((103 as i32)) as u8);
__init[20].id[5] = (((3 as i32)) as u8);
__init[20].mask[0] = (0 as u8);
__init[20].mask[1] = (0 as u8);
__init[20].mask[2] = (0 as u8);
__init[20].mask[3] = (((1 as i32)) as u8);
__init[20].mask[4] = (((1 as i32)) as u8);
__init[20].mask[5] = (((1 as i32)) as u8);
__init[20].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[20].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[21].id[0] = (((255 as i32)) as u8);
__init[21].id[1] = (((255 as i32)) as u8);
__init[21].id[2] = (((255 as i32)) as u8);
__init[21].id[3] = (((112 as i32)) as u8);
__init[21].id[4] = (((102 as i32)) as u8);
__init[21].id[5] = (((3 as i32)) as u8);
__init[21].mask[0] = (0 as u8);
__init[21].mask[1] = (0 as u8);
__init[21].mask[2] = (0 as u8);
__init[21].mask[3] = (((1 as i32)) as u8);
__init[21].mask[4] = (((1 as i32)) as u8);
__init[21].mask[5] = (((1 as i32)) as u8);
__init[21].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[21].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[22].id[0] = (((255 as i32)) as u8);
__init[22].id[1] = (((255 as i32)) as u8);
__init[22].id[2] = (((255 as i32)) as u8);
__init[22].id[3] = (((112 as i32)) as u8);
__init[22].id[4] = (((103 as i32)) as u8);
__init[22].id[5] = (((3 as i32)) as u8);
__init[22].mask[0] = (0 as u8);
__init[22].mask[1] = (0 as u8);
__init[22].mask[2] = (0 as u8);
__init[22].mask[3] = (((1 as i32)) as u8);
__init[22].mask[4] = (((1 as i32)) as u8);
__init[22].mask[5] = (((1 as i32)) as u8);
__init[22].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[22].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[23].id[0] = (((255 as i32)) as u8);
__init[23].id[1] = (((255 as i32)) as u8);
__init[23].id[2] = (((255 as i32)) as u8);
__init[23].id[3] = (((114 as i32)) as u8);
__init[23].id[4] = (((102 as i32)) as u8);
__init[23].id[5] = (((3 as i32)) as u8);
__init[23].mask[0] = (0 as u8);
__init[23].mask[1] = (0 as u8);
__init[23].mask[2] = (0 as u8);
__init[23].mask[3] = (((1 as i32)) as u8);
__init[23].mask[4] = (((1 as i32)) as u8);
__init[23].mask[5] = (((1 as i32)) as u8);
__init[23].mmap = (((&raw const (NT36772_memory_map))) as *const nvt_ts_mem_map);
__init[23].hwinfo = (((((&raw mut (NT36772_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[24].id[0] = (((255 as i32)) as u8);
__init[24].id[1] = (((255 as i32)) as u8);
__init[24].id[2] = (((255 as i32)) as u8);
__init[24].id[3] = (((37 as i32)) as u8);
__init[24].id[4] = (((101 as i32)) as u8);
__init[24].id[5] = (((3 as i32)) as u8);
__init[24].mask[0] = (0 as u8);
__init[24].mask[1] = (0 as u8);
__init[24].mask[2] = (0 as u8);
__init[24].mask[3] = (((1 as i32)) as u8);
__init[24].mask[4] = (((1 as i32)) as u8);
__init[24].mask[5] = (((1 as i32)) as u8);
__init[24].mmap = (((&raw const (NT36525_memory_map))) as *const nvt_ts_mem_map);
__init[24].hwinfo = (((((&raw mut (NT36525_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
__init[25].id[0] = (((255 as i32)) as u8);
__init[25].id[1] = (((255 as i32)) as u8);
__init[25].id[2] = (((255 as i32)) as u8);
__init[25].id[3] = (((118 as i32)) as u8);
__init[25].id[4] = (((102 as i32)) as u8);
__init[25].id[5] = (((3 as i32)) as u8);
__init[25].mask[0] = (0 as u8);
__init[25].mask[1] = (0 as u8);
__init[25].mask[2] = (0 as u8);
__init[25].mask[3] = (((1 as i32)) as u8);
__init[25].mask[4] = (((1 as i32)) as u8);
__init[25].mask[5] = (((1 as i32)) as u8);
__init[25].mmap = (((&raw const (NT36676F_memory_map))) as *const nvt_ts_mem_map);
__init[25].hwinfo = (((((&raw mut (NT36676F_hw_info))) as *mut nvt_ts_hw_info)) as *const nvt_ts_hw_info);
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
__init.READ_FLASH_CHECKSUM_ADDR = (((147456 as i32)) as u32);
__init.RW_FLASH_DATA_ADDR = (((147458 as i32)) as u32);
__init } };
    pub static mut NT36675_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.carrier_system = (((2 as i32)) as u8);
__init.hw_crc = (((2 as i32)) as u8);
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
__init.READ_FLASH_CHECKSUM_ADDR = (((147456 as i32)) as u32);
__init.RW_FLASH_DATA_ADDR = (((147458 as i32)) as u32);
__init } };
    pub static mut NT36672A_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.carrier_system = (0 as u8);
__init.hw_crc = (((1 as i32)) as u8);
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
__init.READ_FLASH_CHECKSUM_ADDR = (((147456 as i32)) as u32);
__init.RW_FLASH_DATA_ADDR = (((147458 as i32)) as u32);
__init } };
    pub static mut NT36526_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.carrier_system = (((2 as i32)) as u8);
__init.hw_crc = (((2 as i32)) as u8);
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
__init.READ_FLASH_CHECKSUM_ADDR = (((81920 as i32)) as u32);
__init.RW_FLASH_DATA_ADDR = (((81922 as i32)) as u32);
__init } };
    pub static mut NT36772_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.carrier_system = (0 as u8);
__init.hw_crc = (0 as u8);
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
__init.READ_FLASH_CHECKSUM_ADDR = (((81920 as i32)) as u32);
__init.RW_FLASH_DATA_ADDR = (((81922 as i32)) as u32);
__init } };
    pub static mut NT36525_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.carrier_system = (0 as u8);
__init.hw_crc = (0 as u8);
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
__init.READ_FLASH_CHECKSUM_ADDR = (((81920 as i32)) as u32);
__init.RW_FLASH_DATA_ADDR = (((81922 as i32)) as u32);
__init } };
    pub static mut NT36676F_hw_info: nvt_ts_hw_info = unsafe { { let mut __init: nvt_ts_hw_info = core::mem::zeroed();
__init.carrier_system = (0 as u8);
__init.hw_crc = (0 as u8);
__init } };
    pub static nvt_ts_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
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
__init } };
    pub static mut nvt_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.probe = Some(nvt_ts_probe);
__init.remove = Some(nvt_ts_remove);
__init.shutdown = Some(nvt_ts_shutdown);
__init.id_table = (((&raw const (nvt_ts_id))) as *const i2c_device_id);
__init.driver.name = ((b"NVT-ts\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((((&raw mut (nvt_match_table))) as *mut of_device_id)) as *const of_device_id);
__init } };
}
pub use __globals::ts;
use __globals::nvt_fwu_wq;
use __globals::active_panel;
use __globals::bTouchIsAwake;
use __globals::NVT_proc_entry;
use __globals::nvt_flash_fops;
use __globals::trim_id_table;
use __globals::NT36675_memory_map;
use __globals::NT36675_hw_info;
use __globals::NT36672A_memory_map;
use __globals::NT36672A_hw_info;
use __globals::NT36526_memory_map;
use __globals::NT36526_hw_info;
use __globals::NT36772_memory_map;
use __globals::NT36772_hw_info;
use __globals::NT36525_memory_map;
use __globals::NT36525_hw_info;
use __globals::NT36676F_memory_map;
use __globals::NT36676F_hw_info;
use __globals::nvt_ts_id;
use __globals::nvt_match_table;
use __globals::nvt_i2c_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, nvt_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, nvt_driver_exit");

// source line 117
unsafe extern "C" fn nvt_i2c_register_for_panel_events(mut dp: *mut device_node, mut __loc_ts: *mut nvt_ts_data) {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    cookie = panel_event_notifier_register((((1 as i32)) as u32), (0 as u32), active_panel, Some(nvt_i2c_panel_notifier_callback), ((__loc_ts) as *mut core::ffi::c_void));
    if (!(!(cookie).is_null())) {
        { {
}
_printk(((b"\x013Failed to register for panel events\n\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(__loc_ts)).notifier_cookie = cookie;
}

// source line 139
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
    { {
}
_printk(((b"\x013[%s] %s %d: enable=%d, desc->depth=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_irq_enable\0".as_ptr()) as *const u8), (156 as i32), ((enable) as i32), (*(desc)).depth) };
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn CTP_I2C_READ(mut client: *mut i2c_client, mut address: u16, mut buf: *mut u8, mut len: u16) -> i32 {
    let mut msgs: [i2c_msg; 2] = core::mem::zeroed::<[i2c_msg; 2]>();
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retries: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = ((false) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = address;
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = (((1 as i32)) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = ((((buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).flags = (((1 as i32)) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).addr = address;
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).len = ((((((len) as i32)).wrapping_sub((1 as i32)))) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = (((&raw mut (*(ts)).xbuf)) as *mut u8);
    '__kf_loop_1: while ((retries) < ((5 as i32))) {
        ret = i2c_transfer((*(client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (2 as i32));
        if ((ret) == ((2 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
    }
    if core::hint::unlikely(((retries) == ((5 as i32)))) {
        { {
}
_printk(((b"\x013[%s] %s %d: error, ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"CTP_I2C_READ\0".as_ptr()) as *const u8), (192 as i32), ret) };
        ret = ((5 as i32)).wrapping_neg();
    }
    memcpy((((buf).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(ts)).xbuf)) as *mut u8)) as *const core::ffi::c_void), ((((((len) as i32)).wrapping_sub((1 as i32)))) as u64));
    mutex_unlock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    return ret;
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn CTP_I2C_WRITE(mut client: *mut i2c_client, mut address: u16, mut buf: *mut u8, mut len: u16) -> i32 {
    let mut msg: i2c_msg = core::mem::zeroed::<i2c_msg>();
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retries: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    (msg).flags = ((false) as u16);
    (msg).addr = address;
    (msg).len = len;
    memcpy((((((&raw mut (*(ts)).xbuf)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64));
    (msg).buf = (((&raw mut (*(ts)).xbuf)) as *mut u8);
    '__kf_loop_1: while ((retries) < ((5 as i32))) {
        ret = i2c_transfer((*(client)).adapter, (((&raw mut (msg))) as *mut i2c_msg), (1 as i32));
        if ((ret) == ((1 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
    }
    if core::hint::unlikely(((retries) == ((5 as i32)))) {
        { {
}
_printk(((b"\x013[%s] %s %d: error, ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"CTP_I2C_WRITE\0".as_ptr()) as *const u8), (232 as i32), ret) };
        ret = ((5 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    return ret;
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_set_page(mut i2c_addr: u16, mut addr: u32) -> i32 {
    let mut buf: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    return CTP_I2C_WRITE((*(ts)).client, i2c_addr, (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_sw_reset_idle() {
    let mut buf: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((165 as i32)) as u8);
    CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    msleep((((15 as i32)) as u32));
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_bootloader_reset() {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    { {
}
_printk(((b"\x013[%s] %s %d: start\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_bootloader_reset\0".as_ptr()) as *const u8), (290 as i32)) };
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((105 as i32)) as u8);
    CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    msleep((((35 as i32)) as u32));
    { {
}
_printk(((b"\x013[%s] %s %d: end\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_bootloader_reset\0".as_ptr()) as *const u8), (300 as i32)) };
}

// source line 310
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
            nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((81 as i32)) as u32))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
            CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        }
    }
    if ((i) >= (retry)) {
        { {
}
_printk(((b"\x013[%s] %s %d: failed, i=%d, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_clear_fw_status\0".as_ptr()) as *const u8), (337 as i32), i, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        return ((1 as i32)).wrapping_neg();
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_check_fw_status() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = (0 as i32);
    let mut retry: i32 = (50 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retry))) { break '__kf_loop_1; }
            nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((81 as i32)) as u32))));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((240 as i32)))) == ((160 as i32))) {
                break '__kf_loop_1;
            }
            usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        }
    }
    if ((i) >= (retry)) {
        { {
}
_printk(((b"\x013[%s] %s %d: failed, i=%d, buf[1]=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_fw_status\0".as_ptr()) as *const u8), (373 as i32), i, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        return ((1 as i32)).wrapping_neg();
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_check_fw_reset_state(mut check_reset_state: u32) -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut retry: i32 = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        usleep_range((((10000 as i32)) as u64), (((10000 as i32)) as u64));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((96 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((6 as i32)) as u16));
        if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) >= (check_reset_state))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) <= ((175 as i32))))) {
            ret = (0 as i32);
            break '__kf_loop_1;
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if core::hint::unlikely(((retry) > ((100 as i32)))) {
            { {
}
_printk(((b"\x013[%s] %s %d: error, retry=%d, buf[1]=0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_fw_reset_state\0".as_ptr()) as *const u8), (409 as i32), retry, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__kf_loop_1;
        }
    }
    return ret;
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_pid() -> i32 {
    let mut buf: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((154 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((154 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
    (*(ts)).nvt_pid = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))).wrapping_add((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
    { {
}
_printk(((b"\x013[%s] %s %d: PID=%04X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_read_pid\0".as_ptr()) as *const u8), (441 as i32), (((*(ts)).nvt_pid) as i32)) };
    return (0 as i32);
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_fw_info() -> i32 {
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut retry_count: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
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
                nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((120 as i32)) as u32))));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((120 as i32)) as u8);
                CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((17 as i32)) as u16));
                (*(ts)).fw_ver = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
                (*(ts)).x_num = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize));
                (*(ts)).y_num = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize));
                (*(ts)).abs_x_max = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)))) as u16);
                (*(ts)).abs_y_max = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)))) as u16);
                (*(ts)).max_button_num = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((11 as i32)) as isize));
                if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)))) != ((255 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: FW info is broken! fw_ver=0x%02X, ~fw_ver=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_info\0".as_ptr()) as *const u8), (476 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) };
                    (*(ts)).fw_ver = (0 as u8);
                    (*(ts)).x_num = (((18 as i32)) as u8);
                    (*(ts)).y_num = (((32 as i32)) as u8);
                    (*(ts)).abs_x_max = (((1080 as i32)) as u16);
                    (*(ts)).abs_y_max = (((2408 as i32)) as u16);
                    (*(ts)).max_button_num = (0 as u8);
                    if ((retry_count) < ((((3 as i32)) as u32))) {
                        { let __old = retry_count; let __nv = (__old).wrapping_add(1); retry_count = __nv; __old };
                        { {
}
_printk(((b"\x013[%s] %s %d: retry_count=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_info\0".as_ptr()) as *const u8), (486 as i32), retry_count) };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        { {
}
_printk(((b"\x013[%s] %s %d: Set default fw_ver=%d, x_num=%d, y_num=%d, abs_x_max=%d, abs_y_max=%d, max_button_num=%d!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_info\0".as_ptr()) as *const u8), (492 as i32), (((*(ts)).fw_ver) as i32), (((*(ts)).x_num) as i32), (((*(ts)).y_num) as i32), (((*(ts)).abs_x_max) as i32), (((*(ts)).abs_y_max) as i32), (((*(ts)).max_button_num) as i32)) };
                        ret = ((1 as i32)).wrapping_neg();
                    }
                } else {
                    ret = (0 as i32);
                }
                nvt_read_pid();
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 519
unsafe extern "C" fn nvt_flash_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut offp: *mut i64) -> i64 {
    let mut str: [u8; 68] = { let mut __init: [u8; 68] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut retries: i32 = (0 as i32);
    let mut i2c_wr: i8 = (0 as i8);
    if ((count) > ((68u64))) {
        { {
}
_printk(((b"\x013[%s] %s %d: error count=%zu\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (528 as i32), count) };
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (str))) as *mut u8)) as *mut core::ffi::c_void), ((buff) as *const core::ffi::c_void), count)) != 0 {
        { {
}
_printk(((b"\x013[%s] %s %d: copy from user error\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (533 as i32)) };
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    i2c_wr = (((((((*((((&raw mut (str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((7 as i32)) as u32))) as i8);
    if ((((i2c_wr) as i32)) == ((0 as i32))) {
        '__kf_loop_1: while ((retries) < ((20 as i32))) {
            ret = CTP_I2C_WRITE((*(ts)).client, (((((((*((((&raw mut (str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) as u16), (((((((&raw mut (str))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((*((((&raw mut (str))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u16));
            if ((ret) == ((1 as i32))) {
                break '__kf_loop_1;
            } else {
                { {
}
_printk(((b"\x013[%s] %s %d: error, retries=%d, ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (554 as i32), retries, ret) };
            }
            { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
        }
        if core::hint::unlikely(((retries) == ((20 as i32)))) {
            { {
}
_printk(((b"\x013[%s] %s %d: error, ret = %d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (560 as i32), ret) };
            return ((((5 as i32)).wrapping_neg()) as i64);
        }
        return ((ret) as i64);
    } else {
        if ((((i2c_wr) as i32)) == ((1 as i32))) {
            '__kf_loop_2: while ((retries) < ((20 as i32))) {
                ret = CTP_I2C_READ((*(ts)).client, (((((((*((((&raw mut (str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) as u16), (((((((&raw mut (str))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((*((((&raw mut (str))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u16));
                if ((ret) == ((2 as i32))) {
                    break '__kf_loop_2;
                } else {
                    { {
}
_printk(((b"\x013[%s] %s %d: error, retries=%d, ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (571 as i32), retries, ret) };
                }
                { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
            }
            if ((retries) < ((20 as i32))) {
                if (copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (str))) as *mut u8)) as *const core::ffi::c_void), count)) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
            }
            if core::hint::unlikely(((retries) == ((20 as i32)))) {
                { {
}
_printk(((b"\x013[%s] %s %d: error, ret = %d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (583 as i32), ret) };
                return ((((5 as i32)).wrapping_neg()) as i64);
            }
            return ((ret) as i64);
        } else {
            { {
}
_printk(((b"\x013[%s] %s %d: Call error, str[0]=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_read\0".as_ptr()) as *const u8), (589 as i32), (((*((((&raw mut (str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    }
    0 as i64
}

// source line 601
unsafe extern "C" fn nvt_flash_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut dev: *mut nvt_flash_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_flash_data);
    dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut nvt_flash_data);
    if ((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_flash_data))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Failed to allocate memory for nvt flash data\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_open\0".as_ptr()) as *const u8), (607 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        (*((((&raw mut (*(dev)).lock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
    }
    (*(file)).private_data = ((dev) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 624
unsafe extern "C" fn nvt_flash_close(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut dev: *mut nvt_flash_data = (((*(file)).private_data) as *mut nvt_flash_data);
    kfree(((dev) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 646
unsafe extern "C" fn nvt_flash_proc_init() -> i32 {
    NVT_proc_entry = proc_create(((b"NVTflash\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_flash_fops))) as *const proc_ops));
    if ((NVT_proc_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Failed!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_proc_init\0".as_ptr()) as *const u8), (650 as i32)) };
        return ((12 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: Succeeded!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_proc_init\0".as_ptr()) as *const u8), (653 as i32)) };
    }
    { {
}
_printk(((b"\x013[%s] %s %d: ==========================================================\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_proc_init\0".as_ptr()) as *const u8), (656 as i32)) };
    { {
}
_printk(((b"\x013[%s] %s %d: Create /proc/%s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_proc_init\0".as_ptr()) as *const u8), (657 as i32), ((b"NVTflash\0".as_ptr()) as *mut u8)) };
    { {
}
_printk(((b"\x013[%s] %s %d: ==========================================================\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_proc_init\0".as_ptr()) as *const u8), (658 as i32)) };
    return (0 as i32);
}

// source line 670
unsafe extern "C" fn nvt_flash_proc_deinit() {
    if ((NVT_proc_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"NVTflash\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        { {
}
_printk(((b"\x013[%s] %s %d: Removed /proc/%s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_flash_proc_deinit\0".as_ptr()) as *const u8), (675 as i32), ((b"NVTflash\0".as_ptr()) as *mut u8)) };
    }
}

// source line 797
unsafe extern "C" fn nvt_parse_dt(mut dev: *mut device) {
    let mut np: *mut device_node = (*(dev)).of_node;
    (*(ts)).reset_gpio = of_get_named_gpio(((np) as *const device_node), ((b"novatek,reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
    { {
}
_printk(((b"\x013[%s] %s %d: novatek,reset-gpio=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_parse_dt\0".as_ptr()) as *const u8), (803 as i32), (*(ts)).reset_gpio) };
    (*(ts)).irq_gpio = of_get_named_gpio(((np) as *const device_node), ((b"novatek,irq-gpio\0".as_ptr()) as *const u8), (0 as i32));
    { {
}
_printk(((b"\x013[%s] %s %d: novatek,irq-gpio=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_parse_dt\0".as_ptr()) as *const u8), (806 as i32), (*(ts)).irq_gpio) };
}

// source line 826
unsafe extern "C" fn nvt_gpio_config(mut __loc_ts: *mut nvt_ts_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_request_reset_gpio: {
        '__lbl_err_request_irq_gpio: {
            ret = (0 as i32);
            if gpio_is_valid((*(__loc_ts)).reset_gpio) {
                ret = gpio_request_one((((*(__loc_ts)).reset_gpio) as u32), (((2 as i32)) as u64), ((b"NVT-tp-rst\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[%s] %s %d: Failed to request NVT-tp-rst GPIO\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_gpio_config\0".as_ptr()) as *const u8), (835 as i32)) };
                    break '__lbl_err_request_reset_gpio;
                }
            }
            if gpio_is_valid((*(__loc_ts)).irq_gpio) {
                ret = gpio_request_one((((*(__loc_ts)).irq_gpio) as u32), (((1 as i32)) as u64), ((b"NVT-int\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[%s] %s %d: Failed to request NVT-int GPIO\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_gpio_config\0".as_ptr()) as *const u8), (845 as i32)) };
                    break '__lbl_err_request_irq_gpio;
                }
            }
            return ret;
        } // label: err_request_irq_gpio
        gpio_free((((*(__loc_ts)).reset_gpio) as u32));
    } // label: err_request_reset_gpio
    return ret;
    0 as i32
}

// source line 867
unsafe extern "C" fn nvt_gpio_deconfig(mut __loc_ts: *mut nvt_ts_data) {
    if gpio_is_valid((*(__loc_ts)).irq_gpio) {
        gpio_free((((*(__loc_ts)).irq_gpio) as u32));
    }
    if gpio_is_valid((*(__loc_ts)).reset_gpio) {
        gpio_free((((*(__loc_ts)).reset_gpio) as u32));
    }
}

// source line 877
unsafe extern "C" fn nvt_fw_recovery(mut point_data: *mut u8) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut detected: u8 = (((1 as i32)) as u8);
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_1; }
            if (((((*(point_data).wrapping_offset((i) as isize))) as i32)) != ((119 as i32))) {
                detected = (0 as u8);
                break '__kf_loop_1;
            }
        }
    }
    return detected;
}

// source line 935
unsafe extern "C" fn nvt_ts_work_func(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut point_data: [u8; 66] = core::mem::zeroed::<[u8; 66]>();
    let mut position: u32 = 0 as u32;
    let mut input_x: u32 = 0 as u32;
    let mut input_y: u32 = 0 as u32;
    let mut input_w: u32 = 0 as u32;
    let mut input_p: u32 = 0 as u32;
    let mut input_id: u8 = 0 as u8;
    let mut press_id: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut i: i32 = 0 as i32;
    let mut finger_cnt: i32 = 0 as i32;
    '__lbl_XFER_ERROR: {
        ret = ((1 as i32)).wrapping_neg();
        point_data = { let mut __init: [u8; 66] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        position = (0 as u32);
        input_x = (0 as u32);
        input_y = (0 as u32);
        input_w = (0 as u32);
        input_p = (0 as u32);
        input_id = (0 as u8);
        press_id = { let mut __init: [u8; 10] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        i = (0 as i32);
        finger_cnt = (0 as i32);
        mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (point_data))) as *mut u8), (((66 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: CTP_I2C_READ failed.(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_work_func\0".as_ptr()) as *const u8), (961 as i32), ret) };
            break '__lbl_XFER_ERROR;
        }
        if (nvt_fw_recovery((((&raw mut (point_data))) as *mut u8))) != 0 {
            break '__lbl_XFER_ERROR;
        }
        finger_cnt = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(ts)).max_touch_num) as i32)))) { break '__kf_loop_1; }
                position = (((((1 as i32)).wrapping_add((((6 as i32)).wrapping_mul(i))))) as u32);
                input_id = (((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((position) as isize))) as i32)) >> (((3 as i32)) as u32))) as u8);
                if ((((((input_id) as i32)) == ((0 as i32)))) || (((((input_id) as i32)) > ((((*(ts)).max_touch_num) as i32))))) {
                    continue '__kf_loop_1;
                }
                if (((((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((position) as isize))) as i32)) & ((7 as i32)))) == ((1 as i32)))) || ((((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((position) as isize))) as i32)) & ((7 as i32)))) == ((2 as i32))))) {
                    input_x = (((((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((position).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) << (((4 as i32)) as u32))) as u32)).wrapping_add((((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((position).wrapping_add((((3 as i32)) as u32)))) as isize))) as i32)) >> (((4 as i32)) as u32))) as u32)));
                    input_y = (((((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((position).wrapping_add((((2 as i32)) as u32)))) as isize))) as i32)) << (((4 as i32)) as u32))) as u32)).wrapping_add((((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((position).wrapping_add((((3 as i32)) as u32)))) as isize))) as i32)) & ((15 as i32)))) as u32)));
                    if ((((input_x) < ((0 as u32)))) || (((input_y) < ((0 as u32))))) {
                        continue '__kf_loop_1;
                    }
                    if ((((input_x) > ((((*(ts)).abs_x_max) as u32)))) || (((input_y) > ((((*(ts)).abs_y_max) as u32))))) {
                        continue '__kf_loop_1;
                    }
                    input_w = (((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((position).wrapping_add((((4 as i32)) as u32)))) as isize))) as u32);
                    if ((input_w) == ((0 as u32))) {
                        input_w = (((1 as i32)) as u32);
                    }
                    if ((i) < ((2 as i32))) {
                        input_p = (((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((position).wrapping_add((((5 as i32)) as u32)))) as isize))) as u32)).wrapping_add((((((((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((i).wrapping_add((63 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) as u32)));
                        if ((input_p) > ((((1000 as i32)) as u32))) {
                            input_p = (((1000 as i32)) as u32);
                        }
                    } else {
                        input_p = (((*((((&raw mut (point_data))) as *mut u8)).wrapping_offset((((position).wrapping_add((((5 as i32)) as u32)))) as isize))) as u32);
                    }
                    if ((input_p) == ((0 as u32))) {
                        input_p = (((1 as i32)) as u32);
                    }
                    (*((((&raw mut (press_id))) as *mut u8)).wrapping_offset((((((input_id) as i32)).wrapping_sub((1 as i32)))) as isize)) = (((1 as i32)) as u8);
                    input_mt_slot((*(ts)).input_dev, ((((input_id) as i32)).wrapping_sub((1 as i32))));
                    input_mt_report_slot_state((*(ts)).input_dev, (0 as u32), ((1 as i32)) != 0);
                    input_report_abs((*(ts)).input_dev, (((53 as i32)) as u32), ((input_x) as i32));
                    input_report_abs((*(ts)).input_dev, (((54 as i32)) as u32), ((input_y) as i32));
                    input_report_abs((*(ts)).input_dev, (((48 as i32)) as u32), ((input_w) as i32));
                    input_report_abs((*(ts)).input_dev, (((58 as i32)) as u32), ((input_p) as i32));
                    { let __old = finger_cnt; let __nv = (__old).wrapping_add(1); finger_cnt = __nv; __old };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(ts)).max_touch_num) as i32)))) { break '__kf_loop_2; }
                if (((((*((((&raw mut (press_id))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((1 as i32))) {
                    input_mt_slot((*(ts)).input_dev, i);
                    input_report_abs((*(ts)).input_dev, (((48 as i32)) as u32), (0 as i32));
                    input_report_abs((*(ts)).input_dev, (((58 as i32)) as u32), (0 as i32));
                    input_mt_report_slot_state((*(ts)).input_dev, (0 as u32), ((0 as i32)) != 0);
                }
            }
        }
        input_report_key((*(ts)).input_dev, (((330 as i32)) as u32), ((((finger_cnt) > ((0 as i32)))) as i32));
        input_sync((*(ts)).input_dev);
    } // label: XFER_ERROR
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_stop_crc_reboot() {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut retry: i32 = (0 as i32);
    nvt_set_page((((1 as i32)) as u16), (((128590 as i32)) as u32));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((78 as i32)) as u8);
    CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((4 as i32)) as u16));
    if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((252 as i32)))) || ((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32))))))) {
        {
            retry = (5 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }; }
                if !(((retry) > ((0 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((165 as i32)) as u8);
                CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((165 as i32)) as u8);
                CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                msleep((((1 as i32)) as u32));
                nvt_set_page((((1 as i32)) as u16), (((258346 as i32)) as u32));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((53 as i32)) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((165 as i32)) as u8);
                CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                nvt_set_page((((1 as i32)) as u16), (((258346 as i32)) as u32));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((53 as i32)) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((165 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((retry) == ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: CRC auto reboot is not able to be stopped!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_stop_crc_reboot\0".as_ptr()) as *const u8), (1135 as i32)) };
        }
    }
    return;
}

// source line 1148
unsafe extern "C" fn nvt_ts_check_chip_ver_trim(mut chip_ver_trim_addr: u32) -> i8 {
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut retry: i32 = 0 as i32;
    let mut list: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut found_nvt_chip: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        buf = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        retry = (0 as i32);
        list = (0 as i32);
        i = (0 as i32);
        found_nvt_chip = (0 as i32);
        ret = ((1 as i32)).wrapping_neg();
        nvt_bootloader_reset();
        {
            retry = (5 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }; }
                if !(((retry) > ((0 as i32)))) { break '__kf_loop_1; }
                nvt_sw_reset_idle();
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((53 as i32)) as u8);
                CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                msleep((((10 as i32)) as u32));
                nvt_set_page((((1 as i32)) as u16), chip_ver_trim_addr);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((chip_ver_trim_addr) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (0 as u8);
                CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((7 as i32)) as u16));
                { {
}
_printk(((b"\x013[%s] %s %d: buf[1]=0x%02X, buf[2]=0x%02X, buf[3]=0x%02X, buf[4]=0x%02X, buf[5]=0x%02X, buf[6]=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_check_chip_ver_trim\0".as_ptr()) as *const u8), (1179 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) };
                if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((252 as i32)))) || ((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32))))))) {
                    nvt_stop_crc_reboot();
                    continue '__kf_loop_1;
                }
                {
                    list = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = list; let __nv = (__old).wrapping_add(1); list = __nv; __old }; }
                        if !(((((list) as u64)) < ((26 as u64)))) { break '__kf_loop_2; }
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
                            { {
}
_printk(((b"\x013[%s] %s %d: This is NVT touch IC\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_check_chip_ver_trim\0".as_ptr()) as *const u8), (1205 as i32)) };
                            (*(ts)).mmap = ((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).mmap;
                            (*(ts)).carrier_system = (*(((*((((&raw const (trim_id_table))) as *const nvt_ts_trim_id_table)).wrapping_offset((list) as isize))).hwinfo)).carrier_system;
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
    return ((ret) as i8);
    0 as i8
}

// source line 1224
unsafe extern "C" fn nvt_ts_check_dt(mut np: *mut device_node) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    count = of_count_phandle_with_args(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if ((count) <= ((0 as i32))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            node = of_parse_phandle(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), i);
            panel = of_drm_find_panel(((node) as *const device_node));
            of_node_put(node);
            if (!(__kforge_is_err(((panel) as *const core::ffi::c_void)))) {
                active_panel = panel;
                { {
}
_printk(((b"\x013[%s] %s %d:  %s:find\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_check_dt\0".as_ptr()) as *const u8), (1241 as i32), ((b"nvt_ts_check_dt\0".as_ptr()) as *const u8)) };
                return (0 as i32);
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d:  %s: not find\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_check_dt\0".as_ptr()) as *const u8), (1246 as i32), ((b"nvt_ts_check_dt\0".as_ptr()) as *const u8)) };
    return ((19 as i32)).wrapping_neg();
}

// source line 1250
unsafe extern "C" fn nvt_ts_check_default_tp(mut dt: *mut device_node, mut prop: *const u8) -> i32 {
    let mut active_tp: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut count: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut score: i32 = 0 as i32;
    let mut active: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        active_tp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
        score = (0 as i32);
        count = of_property_count_strings((((*(dt)).parent) as *const device_node), prop);
        if ((((count) <= ((0 as i32)))) || (((count) > ((3 as i32))))) {
            return ((19 as i32)).wrapping_neg();
        }
        active_tp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if (!(!(active_tp).is_null())) {
            { {
}
_printk(((b"\x013[%s] %s %d: FTS alloc failed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_check_default_tp\0".as_ptr()) as *const u8), (1263 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
        ret = of_property_read_string_array((((*(dt)).parent) as *const device_node), prop, active_tp, ((count) as u64));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: fail to read %s %d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_check_default_tp\0".as_ptr()) as *const u8), (1270 as i32), prop, ret) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                active = (*(active_tp).wrapping_offset((i) as isize));
                if ((active) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                    tmp = of_device_is_compatible(((dt) as *const device_node), active);
                    if ((tmp) > ((0 as i32))) {
                        { let __old = score; let __nv = (__old).wrapping_add(1); score = __nv; __old };
                    }
                }
            }
        }
        if ((score) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: not match this driver\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_check_default_tp\0".as_ptr()) as *const u8), (1285 as i32)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((active_tp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1303
unsafe extern "C" fn nvt_ts_late_probe(mut client: *mut i2c_client, mut id: *const i2c_device_id) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_gpio_config_failed: {
        '__lbl_err_chipvertrim_failed: {
            '__lbl_err_input_dev_alloc_failed: {
                '__lbl_err_input_register_device_failed: {
                    '__lbl_err_int_request_failed: {
                        '__lbl_err_create_nvt_fwu_wq_failed: {
                            '__lbl_err_flash_proc_init_failed: {
                                '__lbl_err_extra_proc_init_failed: {
                                    '__lbl_err_mp_proc_init_failed: {
                                        ret = (0 as i32);
                                        ret = nvt_gpio_config(ts);
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013[%s] %s %d: gpio config error!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1313 as i32)) };
                                            break '__lbl_err_gpio_config_failed;
                                        }
                                        ret = ((nvt_ts_check_chip_ver_trim((((258052 as i32)) as u32))) as i32);
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013[%s] %s %d: try to check from old chip ver trim address\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1320 as i32)) };
                                            ret = ((nvt_ts_check_chip_ver_trim((((128590 as i32)) as u32))) as i32);
                                            if (ret) != 0 {
                                                { {
}
_printk(((b"\x013[%s] %s %d: chip is not identified\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1323 as i32)) };
                                                ret = ((22 as i32)).wrapping_neg();
                                                break '__lbl_err_chipvertrim_failed;
                                            }
                                        }
                                        nvt_bootloader_reset();
                                        nvt_check_fw_reset_state((((160 as i32)) as u32));
                                        nvt_get_fw_info();
                                        (*(ts)).input_dev = input_allocate_device();
                                        if (((*(ts)).input_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
                                            { {
}
_printk(((b"\x013[%s] %s %d: allocate input device failed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1336 as i32)) };
                                            ret = ((12 as i32)).wrapping_neg();
                                            break '__lbl_err_input_dev_alloc_failed;
                                        }
                                        (*(ts)).max_touch_num = (((10 as i32)) as u8);
                                        (*(ts)).int_trigger_type = (((1 as i32)) as u32);
                                        (*((((&raw mut (*((*(ts)).input_dev)).evbit)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (11 as u64);
                                        (*((((&raw mut (*((*(ts)).input_dev)).keybit)) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = (1024 as u64);
                                        (*((((&raw mut (*((*(ts)).input_dev)).propbit)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (2 as u64);
                                        input_mt_init_slots((*(ts)).input_dev, (((*(ts)).max_touch_num) as u32), (0 as u32));
                                        input_set_abs_params((*(ts)).input_dev, (((58 as i32)) as u32), (0 as i32), (1000 as i32), (0 as i32), (0 as i32));
                                        input_set_abs_params((*(ts)).input_dev, (((48 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
                                        input_set_abs_params((*(ts)).input_dev, (((53 as i32)) as u32), (0 as i32), (((*(ts)).abs_x_max) as i32), (0 as i32), (0 as i32));
                                        input_set_abs_params((*(ts)).input_dev, (((54 as i32)) as u32), (0 as i32), (((*(ts)).abs_y_max) as i32), (0 as i32), (0 as i32));
                                        snprintf((((((&raw mut (*(ts)).phys)) as *mut i8)) as *mut u8), (32u64), ((b"input/ts\0".as_ptr()) as *const u8));
                                        (*((*(ts)).input_dev)).name = ((b"NVTCapacitiveTouchScreen\0".as_ptr()) as *const u8);
                                        (*((*(ts)).input_dev)).phys = (((((&raw mut (*(ts)).phys)) as *mut i8)) as *const u8);
                                        ((*((*(ts)).input_dev)).id).bustype = (((24 as i32)) as u16);
                                        ret = input_register_device((*(ts)).input_dev);
                                        if (ret) != 0 {
                                            { {
}
_printk(((b"\x013[%s] %s %d: register input device (%s) failed. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1393 as i32), (*((*(ts)).input_dev)).name, ret) };
                                            break '__lbl_err_input_register_device_failed;
                                        }
                                        (*(client)).irq = gpio_to_irq((((*(ts)).irq_gpio) as u32));
                                        if ((*(client)).irq) != 0 {
                                            { {
}
_printk(((b"\x013[%s] %s %d: int_trigger_type=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1400 as i32), (*(ts)).int_trigger_type) };
                                            (*(ts)).irq_enabled = ((1 as i32)) != 0;
                                            ret = request_threaded_irq((((*(client)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(nvt_ts_work_func), (((((*(ts)).int_trigger_type) | ((((8192 as i32)) as u32)))) as u64), ((b"NVT-ts\0".as_ptr()) as *const u8), ((ts) as *mut core::ffi::c_void));
                                            if ((ret) != ((0 as i32))) {
                                                { {
}
_printk(((b"\x013[%s] %s %d: request irq failed. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1405 as i32), ret) };
                                                break '__lbl_err_int_request_failed;
                                            } else {
                                                nvt_irq_enable(((0 as i32)) != 0);
                                                { {
}
_printk(((b"\x013[%s] %s %d: request irq %d succeed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1409 as i32), (*(client)).irq) };
                                            }
                                        }
                                        nvt_fwu_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"nvt_fwu_wq\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"nvt_fwu_wq\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (1 as i32));
}
_res } };
                                        if (!(!(nvt_fwu_wq).is_null())) {
                                            { {
}
_printk(((b"\x013[%s] %s %d: nvt_fwu_wq create workqueue failed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1420 as i32)) };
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
                                        queue_delayed_work(nvt_fwu_wq, (((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work), msecs_to_jiffies((((14000 as i32)) as u32)));
                                        { {
}
_printk(((b"\x013[%s] %s %d: NVT_TOUCH_ESD_PROTECT is %d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1429 as i32), (0 as i32)) };
                                        ret = nvt_flash_proc_init();
                                        if ((ret) != ((0 as i32))) {
                                            { {
}
_printk(((b"\x013[%s] %s %d: nvt flash proc init failed. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1446 as i32), ret) };
                                            break '__lbl_err_flash_proc_init_failed;
                                        }
                                        ret = nvt_extra_proc_init();
                                        if ((ret) != ((0 as i32))) {
                                            { {
}
_printk(((b"\x013[%s] %s %d: nvt extra proc init failed. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1454 as i32), ret) };
                                            break '__lbl_err_extra_proc_init_failed;
                                        }
                                        ret = nvt_mp_proc_init();
                                        if ((ret) != ((0 as i32))) {
                                            { {
}
_printk(((b"\x013[%s] %s %d: nvt mp proc init failed. ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1462 as i32), ret) };
                                            break '__lbl_err_mp_proc_init_failed;
                                        }
                                        bTouchIsAwake = (((1 as i32)) as u8);
                                        { {
}
_printk(((b"\x013[%s] %s %d: end\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1468 as i32)) };
                                        nvt_irq_enable(((1 as i32)) != 0);
                                        return (0 as i32);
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
        nvt_gpio_deconfig(ts);
    } // label: err_gpio_config_failed
    { {
}
_printk(((b"\x013[%s] %s %d: ret = %d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_late_probe\0".as_ptr()) as *const u8), (1518 as i32), ret) };
    return ret;
    0 as i32
}

// source line 1564
unsafe extern "C" fn nvt_ts_probe(mut client: *mut i2c_client) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dp: *mut device_node = ((*(client)).dev).of_node;
    { {
}
_printk(((b"\x013[%s] %s %d: start\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (1570 as i32)) };
    if (nvt_ts_check_dt(dp)) != 0 {
        if (!((nvt_ts_check_default_tp(dp, ((b"qcom,i2c-touch-active\0".as_ptr()) as *const u8))) != 0)) {
            ret = ((517 as i32)).wrapping_neg();
        } else {
            ret = ((19 as i32)).wrapping_neg();
        }
        return ret;
    }
    ts = ((devm_kzalloc((((&raw mut (*(client)).dev)) as *mut device), (1312u64), (3264 as u32))) as *mut nvt_ts_data);
    if ((ts) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data))) {
        { {
}
_printk(((b"\x013[%s] %s %d: failed to allocated memory for nvt ts data\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (1585 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ts)).client = client;
    i2c_set_clientdata(client, ((ts) as *mut core::ffi::c_void));
    nvt_parse_dt((((&raw mut (*(client)).dev)) as *mut device));
    if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
        { {
}
_printk(((b"\x013[%s] %s %d: i2c_check_functionality failed. (no I2C_FUNC_I2C)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (1597 as i32)) };
        return ((19 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ts)).lock)) as *mut mutex), ((b"&ts->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex), ((b"&ts->xbuf_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    nvt_i2c_register_for_panel_events(((*(client)).dev).of_node, ts);
    { {
}
_printk(((b"\x013[%s] %s %d: end\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_probe\0".as_ptr()) as *const u8), (1621 as i32)) };
    return (0 as i32);
    return ((19 as i32)).wrapping_neg();
}

// source line 1644
unsafe extern "C" fn nvt_ts_remove(mut client: *mut i2c_client) {
    { {
}
_printk(((b"\x013[%s] %s %d: Removing driver...\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_remove\0".as_ptr()) as *const u8), (1649 as i32)) };
    if ((!(active_panel).is_null()) && (!((*(ts)).notifier_cookie).is_null())) {
        panel_event_notifier_unregister((*(ts)).notifier_cookie);
    }
    nvt_mp_proc_deinit();
    nvt_extra_proc_deinit();
    nvt_flash_proc_deinit();
    if !(nvt_fwu_wq).is_null() {
        cancel_delayed_work_sync((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work));
        destroy_workqueue(nvt_fwu_wq);
        nvt_fwu_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    nvt_irq_enable(((0 as i32)) != 0);
    free_irq((((*(client)).irq) as u32), ((ts) as *mut core::ffi::c_void));
    mutex_destroy((((&raw mut (*(ts)).xbuf_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(ts)).lock)) as *mut mutex));
    nvt_gpio_deconfig(ts);
    if !((*(ts)).input_dev).is_null() {
        input_unregister_device((*(ts)).input_dev);
        (*(ts)).input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    i2c_set_clientdata(client, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if !(ts).is_null() {
        kfree(((ts) as *const core::ffi::c_void));
        ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvt_ts_data);
    }
}

// source line 1719
unsafe extern "C" fn nvt_ts_shutdown(mut client: *mut i2c_client) {
    { {
}
_printk(((b"\x013[%s] %s %d: Shutdown driver...\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_shutdown\0".as_ptr()) as *const u8), (1721 as i32)) };
    nvt_irq_enable(((0 as i32)) != 0);
    if ((!(active_panel).is_null()) && (!((*(ts)).notifier_cookie).is_null())) {
        panel_event_notifier_unregister((*(ts)).notifier_cookie);
    }
    nvt_mp_proc_deinit();
    nvt_extra_proc_deinit();
    nvt_flash_proc_deinit();
    if !(nvt_fwu_wq).is_null() {
        cancel_delayed_work_sync((((&raw mut (*(ts)).nvt_fwu_work)) as *mut delayed_work));
        destroy_workqueue(nvt_fwu_wq);
        nvt_fwu_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
}

// source line 1776
unsafe extern "C" fn nvt_ts_suspend(mut dev: *mut device) -> i32 {
    let mut buf: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: u32 = (0 as u32);
    if (!((bTouchIsAwake) != 0)) {
        { {
}
_printk(((b"\x013[%s] %s %d: Touch is already suspend\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_suspend\0".as_ptr()) as *const u8), (1784 as i32)) };
        return (0 as i32);
    }
    nvt_irq_enable(((0 as i32)) != 0);
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013[%s] %s %d: start\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_suspend\0".as_ptr()) as *const u8), (1800 as i32)) };
    bTouchIsAwake = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((17 as i32)) as u8);
    CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(ts)).max_touch_num) as u32)))) { break '__kf_loop_1; }
            input_mt_slot((*(ts)).input_dev, ((i) as i32));
            input_report_abs((*(ts)).input_dev, (((48 as i32)) as u32), (0 as i32));
            input_report_abs((*(ts)).input_dev, (((58 as i32)) as u32), (0 as i32));
            input_mt_report_slot_state((*(ts)).input_dev, (0 as u32), ((0 as i32)) != 0);
        }
    }
    input_report_key((*(ts)).input_dev, (((330 as i32)) as u32), (0 as i32));
    input_sync((*(ts)).input_dev);
    msleep((((50 as i32)) as u32));
    { {
}
_printk(((b"\x013[%s] %s %d: end\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_suspend\0".as_ptr()) as *const u8), (1840 as i32)) };
    return (0 as i32);
}

// source line 1852
unsafe extern "C" fn nvt_ts_resume(mut dev: *mut device) -> i32 {
    { {
}
_printk(((b"\x013[%s] %s %d: start\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (1854 as i32)) };
    if (((((bTouchIsAwake) as i32)) != 0) || ((((((*(ts)).fw_ver) as i32)) == ((0 as i32))))) {
        nvt_ts_late_probe((*(ts)).client, (*(ts)).id);
        { {
}
_printk(((b"\x013[%s] %s %d: nvt_ts_late_probe\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (1858 as i32)) };
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    gpio_set_value((((*(ts)).reset_gpio) as u32), (1 as i32));
    if (nvt_check_fw_reset_state((((161 as i32)) as u32))) != 0 {
        { {
}
_printk(((b"\x013[%s] %s %d: FW is not ready! Try to bootloader reset...\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (1872 as i32)) };
        nvt_bootloader_reset();
        nvt_check_fw_reset_state((((161 as i32)) as u32));
    }
    nvt_irq_enable(((1 as i32)) != 0);
    bTouchIsAwake = (((1 as i32)) as u8);
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013[%s] %s %d: end\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_ts_resume\0".as_ptr()) as *const u8), (1891 as i32)) };
    return (0 as i32);
}

// source line 1898
unsafe extern "C" fn nvt_i2c_panel_notifier_callback(mut tag: u32, mut notification: *mut panel_event_notification, mut client_data: *mut core::ffi::c_void) {
    let mut __loc_ts: *mut nvt_ts_data = ((client_data) as *mut nvt_ts_data);
    if (!(!(notification).is_null())) {
        { {
}
_printk(((b"\x013Invalid notification\n\0".as_ptr()) as *const u8)) };
        return;
    }
    { {
}
_printk(((b"\x013[%s] %s %d: Notification type:%d, early_trigger:%d\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_i2c_panel_notifier_callback\0".as_ptr()) as *const u8), (1910 as i32), (*(notification)).notif_type, ((((*(notification)).notif_data).early_trigger) as i32)) };
    match (((*(notification)).notif_type) as i128) {
        2 => '__kf_sw_1: {
            if ((*(notification)).notif_data).early_trigger {
                { {
}
_printk(((b"\x013[%s] %s %d: resume notification pre commit\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_i2c_panel_notifier_callback\0".as_ptr()) as *const u8), (1915 as i32)) };
            } else {
                nvt_ts_resume((((&raw mut (*((*(__loc_ts)).client)).dev)) as *mut device));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((*(notification)).notif_data).early_trigger {
                nvt_ts_suspend((((&raw mut (*((*(__loc_ts)).client)).dev)) as *mut device));
            } else {
                { {
}
_printk(((b"\x013[%s] %s %d: suspend notification post commit\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_i2c_panel_notifier_callback\0".as_ptr()) as *const u8), (1924 as i32)) };
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[%s] %s %d: received lp event\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_i2c_panel_notifier_callback\0".as_ptr()) as *const u8), (1928 as i32)) };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[%s] %s %d: Received fps change old fps:%d new fps:%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_i2c_panel_notifier_callback\0".as_ptr()) as *const u8), (1934 as i32), ((*(notification)).notif_data).old_fps, ((*(notification)).notif_data).new_fps) };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[%s] %s %d: notification serviced :%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_i2c_panel_notifier_callback\0".as_ptr()) as *const u8), (1938 as i32), (*(notification)).notif_type) };
            break '__kf_sw_1;
        },
    }
}

// source line 2030
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn nvt_driver_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_driver: {
        ret = (0 as i32);
        { {
}
_printk(((b"\x013[%s] %s %d: start\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_driver_init\0".as_ptr()) as *const u8), (2034 as i32)) };
        ret = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (nvt_i2c_driver))) as *mut i2c_driver));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[%s] %s %d: failed to add i2c driver\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_driver_init\0".as_ptr()) as *const u8), (2038 as i32)) };
            break '__lbl_err_driver;
        }
        { {
}
_printk(((b"\x013[%s] %s %d: finished\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_driver_init\0".as_ptr()) as *const u8), (2042 as i32)) };
    } // label: err_driver
    return ret;
    0 as i32
}

// source line 2055
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn nvt_driver_exit() {
    i2c_del_driver((((&raw mut (nvt_i2c_driver))) as *mut i2c_driver));
}

