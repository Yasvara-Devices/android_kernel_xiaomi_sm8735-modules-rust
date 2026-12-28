// ===========================================================================
// LAYER 1: Module Core Logic — sde_dbg
// Source: qcom/opensource/display-drivers/msm/sde_dbg.c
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
    pub static mut sde_dbg_base: sde_dbg_base = unsafe { core::mem::zeroed() };
    pub static mut sde_dbg_dsi_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (sde_dbg_dsi_list))) as *mut list_head);
__init.prev = (((&raw mut (sde_dbg_dsi_list))) as *mut list_head);
__init } };
    pub static mut sde_dbg_dsi_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sde_dbg_base_evtlog: *mut sde_dbg_evtlog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_evtlog);
    #[unsafe(no_mangle)]
    pub static mut sde_dbg_base_reglog: *mut sde_dbg_reglog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reglog);
    pub static mut dsi_block_offset: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((16384 as i32)) as u32);
__init[1] = (((24576 as i32)) as u32);
__init } };
    pub static mut dbg_bus_sde_limited: [sde_debug_bus_entry; 22] = unsafe { { let mut __init: [sde_debug_bus_entry; 22] = core::mem::zeroed();
__init[0].wr_addr = (((392 as i32)) as u32);
__init[0].rd_addr = (((844 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((9 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((8 as i32)) as u32);
__init[1].wr_addr = (((392 as i32)) as u32);
__init[1].rd_addr = (((844 as i32)) as u32);
__init[1].block_id = (((20 as i32)) as u32);
__init[1].block_id_max = (((34 as i32)) as u32);
__init[1].test_id = (0 as u32);
__init[1].test_id_max = (((8 as i32)) as u32);
__init[2].wr_addr = (((392 as i32)) as u32);
__init[2].rd_addr = (((844 as i32)) as u32);
__init[2].block_id = (((60 as i32)) as u32);
__init[2].block_id_max = (((4 as i32)) as u32);
__init[2].test_id = (0 as u32);
__init[2].test_id_max = (((8 as i32)) as u32);
__init[3].wr_addr = (((392 as i32)) as u32);
__init[3].rd_addr = (((844 as i32)) as u32);
__init[3].block_id = (((70 as i32)) as u32);
__init[3].block_id_max = (((4 as i32)) as u32);
__init[3].test_id = (0 as u32);
__init[3].test_id_max = (((8 as i32)) as u32);
__init[4].wr_addr = (((664 as i32)) as u32);
__init[4].rd_addr = (((844 as i32)) as u32);
__init[4].block_id = (0 as u32);
__init[4].block_id_max = (((9 as i32)) as u32);
__init[4].test_id = (0 as u32);
__init[4].test_id_max = (((8 as i32)) as u32);
__init[5].wr_addr = (((664 as i32)) as u32);
__init[5].rd_addr = (((844 as i32)) as u32);
__init[5].block_id = (((20 as i32)) as u32);
__init[5].block_id_max = (((34 as i32)) as u32);
__init[5].test_id = (0 as u32);
__init[5].test_id_max = (((8 as i32)) as u32);
__init[6].wr_addr = (((664 as i32)) as u32);
__init[6].rd_addr = (((844 as i32)) as u32);
__init[6].block_id = (((60 as i32)) as u32);
__init[6].block_id_max = (((4 as i32)) as u32);
__init[6].test_id = (0 as u32);
__init[6].test_id_max = (((8 as i32)) as u32);
__init[7].wr_addr = (((664 as i32)) as u32);
__init[7].rd_addr = (((844 as i32)) as u32);
__init[7].block_id = (((70 as i32)) as u32);
__init[7].block_id_max = (((4 as i32)) as u32);
__init[7].test_id = (0 as u32);
__init[7].test_id_max = (((8 as i32)) as u32);
__init[8].wr_addr = (((840 as i32)) as u32);
__init[8].rd_addr = (((844 as i32)) as u32);
__init[8].block_id = (0 as u32);
__init[8].block_id_max = (((1 as i32)) as u32);
__init[8].test_id = (0 as u32);
__init[8].test_id_max = (((8 as i32)) as u32);
__init[9].wr_addr = (((840 as i32)) as u32);
__init[9].rd_addr = (((844 as i32)) as u32);
__init[9].block_id = (((9 as i32)) as u32);
__init[9].block_id_max = (((1 as i32)) as u32);
__init[9].test_id = (0 as u32);
__init[9].test_id_max = (((8 as i32)) as u32);
__init[10].wr_addr = (((840 as i32)) as u32);
__init[10].rd_addr = (((844 as i32)) as u32);
__init[10].block_id = (((13 as i32)) as u32);
__init[10].block_id_max = (((2 as i32)) as u32);
__init[10].test_id = (0 as u32);
__init[10].test_id_max = (((8 as i32)) as u32);
__init[11].wr_addr = (((840 as i32)) as u32);
__init[11].rd_addr = (((844 as i32)) as u32);
__init[11].block_id = (((19 as i32)) as u32);
__init[11].block_id_max = (((2 as i32)) as u32);
__init[11].test_id = (0 as u32);
__init[11].test_id_max = (((8 as i32)) as u32);
__init[12].wr_addr = (((840 as i32)) as u32);
__init[12].rd_addr = (((844 as i32)) as u32);
__init[12].block_id = (((24 as i32)) as u32);
__init[12].block_id_max = (((2 as i32)) as u32);
__init[12].test_id = (0 as u32);
__init[12].test_id_max = (((8 as i32)) as u32);
__init[13].wr_addr = (((840 as i32)) as u32);
__init[13].rd_addr = (((844 as i32)) as u32);
__init[13].block_id = (((31 as i32)) as u32);
__init[13].block_id_max = (((8 as i32)) as u32);
__init[13].test_id = (0 as u32);
__init[13].test_id_max = (((8 as i32)) as u32);
__init[14].wr_addr = (((840 as i32)) as u32);
__init[14].rd_addr = (((844 as i32)) as u32);
__init[14].block_id = (((42 as i32)) as u32);
__init[14].block_id_max = (((12 as i32)) as u32);
__init[14].test_id = (0 as u32);
__init[14].test_id_max = (((8 as i32)) as u32);
__init[15].wr_addr = (((840 as i32)) as u32);
__init[15].rd_addr = (((844 as i32)) as u32);
__init[15].block_id = (((54 as i32)) as u32);
__init[15].block_id_max = (((2 as i32)) as u32);
__init[15].test_id = (0 as u32);
__init[15].test_id_max = (((32 as i32)) as u32);
__init[16].wr_addr = (((840 as i32)) as u32);
__init[16].rd_addr = (((844 as i32)) as u32);
__init[16].block_id = (((56 as i32)) as u32);
__init[16].block_id_max = (((2 as i32)) as u32);
__init[16].test_id = (0 as u32);
__init[16].test_id_max = (((8 as i32)) as u32);
__init[17].wr_addr = (((840 as i32)) as u32);
__init[17].rd_addr = (((844 as i32)) as u32);
__init[17].block_id = (((63 as i32)) as u32);
__init[17].block_id_max = (((73 as i32)) as u32);
__init[17].test_id = (0 as u32);
__init[17].test_id_max = (((8 as i32)) as u32);
__init[18].wr_addr = (((1048 as i32)) as u32);
__init[18].rd_addr = (((844 as i32)) as u32);
__init[18].block_id = (0 as u32);
__init[18].block_id_max = (((1 as i32)) as u32);
__init[18].test_id = (0 as u32);
__init[18].test_id_max = (((8 as i32)) as u32);
__init[19].wr_addr = (((1048 as i32)) as u32);
__init[19].rd_addr = (((844 as i32)) as u32);
__init[19].block_id = (((47 as i32)) as u32);
__init[19].block_id_max = (((7 as i32)) as u32);
__init[19].test_id = (0 as u32);
__init[19].test_id_max = (((8 as i32)) as u32);
__init[20].wr_addr = (((1048 as i32)) as u32);
__init[20].rd_addr = (((844 as i32)) as u32);
__init[20].block_id = (((60 as i32)) as u32);
__init[20].block_id_max = (((14 as i32)) as u32);
__init[20].test_id = (0 as u32);
__init[20].test_id_max = (((8 as i32)) as u32);
__init[21].wr_addr = (((1048 as i32)) as u32);
__init[21].rd_addr = (((844 as i32)) as u32);
__init[21].block_id = (((80 as i32)) as u32);
__init[21].block_id_max = (((3 as i32)) as u32);
__init[21].test_id = (0 as u32);
__init[21].test_id_max = (((8 as i32)) as u32);
__init } };
    pub static mut dbg_bus_sde_limited_ver_c00: [sde_debug_bus_entry; 22] = unsafe { { let mut __init: [sde_debug_bus_entry; 22] = core::mem::zeroed();
__init[0].wr_addr = (((392 as i32)) as u32);
__init[0].rd_addr = (((904 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((9 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((8 as i32)) as u32);
__init[1].wr_addr = (((392 as i32)) as u32);
__init[1].rd_addr = (((904 as i32)) as u32);
__init[1].block_id = (((20 as i32)) as u32);
__init[1].block_id_max = (((34 as i32)) as u32);
__init[1].test_id = (0 as u32);
__init[1].test_id_max = (((8 as i32)) as u32);
__init[2].wr_addr = (((392 as i32)) as u32);
__init[2].rd_addr = (((904 as i32)) as u32);
__init[2].block_id = (((60 as i32)) as u32);
__init[2].block_id_max = (((4 as i32)) as u32);
__init[2].test_id = (0 as u32);
__init[2].test_id_max = (((8 as i32)) as u32);
__init[3].wr_addr = (((392 as i32)) as u32);
__init[3].rd_addr = (((904 as i32)) as u32);
__init[3].block_id = (((70 as i32)) as u32);
__init[3].block_id_max = (((4 as i32)) as u32);
__init[3].test_id = (0 as u32);
__init[3].test_id_max = (((8 as i32)) as u32);
__init[4].wr_addr = (((664 as i32)) as u32);
__init[4].rd_addr = (((904 as i32)) as u32);
__init[4].block_id = (0 as u32);
__init[4].block_id_max = (((9 as i32)) as u32);
__init[4].test_id = (0 as u32);
__init[4].test_id_max = (((8 as i32)) as u32);
__init[5].wr_addr = (((664 as i32)) as u32);
__init[5].rd_addr = (((904 as i32)) as u32);
__init[5].block_id = (((20 as i32)) as u32);
__init[5].block_id_max = (((34 as i32)) as u32);
__init[5].test_id = (0 as u32);
__init[5].test_id_max = (((8 as i32)) as u32);
__init[6].wr_addr = (((664 as i32)) as u32);
__init[6].rd_addr = (((904 as i32)) as u32);
__init[6].block_id = (((60 as i32)) as u32);
__init[6].block_id_max = (((4 as i32)) as u32);
__init[6].test_id = (0 as u32);
__init[6].test_id_max = (((8 as i32)) as u32);
__init[7].wr_addr = (((664 as i32)) as u32);
__init[7].rd_addr = (((904 as i32)) as u32);
__init[7].block_id = (((70 as i32)) as u32);
__init[7].block_id_max = (((4 as i32)) as u32);
__init[7].test_id = (0 as u32);
__init[7].test_id_max = (((8 as i32)) as u32);
__init[8].wr_addr = (((900 as i32)) as u32);
__init[8].rd_addr = (((904 as i32)) as u32);
__init[8].block_id = (0 as u32);
__init[8].block_id_max = (((1 as i32)) as u32);
__init[8].test_id = (0 as u32);
__init[8].test_id_max = (((8 as i32)) as u32);
__init[9].wr_addr = (((900 as i32)) as u32);
__init[9].rd_addr = (((904 as i32)) as u32);
__init[9].block_id = (((9 as i32)) as u32);
__init[9].block_id_max = (((1 as i32)) as u32);
__init[9].test_id = (0 as u32);
__init[9].test_id_max = (((8 as i32)) as u32);
__init[10].wr_addr = (((900 as i32)) as u32);
__init[10].rd_addr = (((904 as i32)) as u32);
__init[10].block_id = (((13 as i32)) as u32);
__init[10].block_id_max = (((2 as i32)) as u32);
__init[10].test_id = (0 as u32);
__init[10].test_id_max = (((8 as i32)) as u32);
__init[11].wr_addr = (((900 as i32)) as u32);
__init[11].rd_addr = (((904 as i32)) as u32);
__init[11].block_id = (((19 as i32)) as u32);
__init[11].block_id_max = (((2 as i32)) as u32);
__init[11].test_id = (0 as u32);
__init[11].test_id_max = (((8 as i32)) as u32);
__init[12].wr_addr = (((900 as i32)) as u32);
__init[12].rd_addr = (((904 as i32)) as u32);
__init[12].block_id = (((24 as i32)) as u32);
__init[12].block_id_max = (((2 as i32)) as u32);
__init[12].test_id = (0 as u32);
__init[12].test_id_max = (((8 as i32)) as u32);
__init[13].wr_addr = (((900 as i32)) as u32);
__init[13].rd_addr = (((904 as i32)) as u32);
__init[13].block_id = (((31 as i32)) as u32);
__init[13].block_id_max = (((8 as i32)) as u32);
__init[13].test_id = (0 as u32);
__init[13].test_id_max = (((8 as i32)) as u32);
__init[14].wr_addr = (((900 as i32)) as u32);
__init[14].rd_addr = (((904 as i32)) as u32);
__init[14].block_id = (((42 as i32)) as u32);
__init[14].block_id_max = (((12 as i32)) as u32);
__init[14].test_id = (0 as u32);
__init[14].test_id_max = (((8 as i32)) as u32);
__init[15].wr_addr = (((900 as i32)) as u32);
__init[15].rd_addr = (((904 as i32)) as u32);
__init[15].block_id = (((54 as i32)) as u32);
__init[15].block_id_max = (((2 as i32)) as u32);
__init[15].test_id = (0 as u32);
__init[15].test_id_max = (((32 as i32)) as u32);
__init[16].wr_addr = (((900 as i32)) as u32);
__init[16].rd_addr = (((904 as i32)) as u32);
__init[16].block_id = (((56 as i32)) as u32);
__init[16].block_id_max = (((2 as i32)) as u32);
__init[16].test_id = (0 as u32);
__init[16].test_id_max = (((8 as i32)) as u32);
__init[17].wr_addr = (((900 as i32)) as u32);
__init[17].rd_addr = (((904 as i32)) as u32);
__init[17].block_id = (((63 as i32)) as u32);
__init[17].block_id_max = (((73 as i32)) as u32);
__init[17].test_id = (0 as u32);
__init[17].test_id_max = (((8 as i32)) as u32);
__init[18].wr_addr = (((1048 as i32)) as u32);
__init[18].rd_addr = (((904 as i32)) as u32);
__init[18].block_id = (0 as u32);
__init[18].block_id_max = (((1 as i32)) as u32);
__init[18].test_id = (0 as u32);
__init[18].test_id_max = (((8 as i32)) as u32);
__init[19].wr_addr = (((1048 as i32)) as u32);
__init[19].rd_addr = (((904 as i32)) as u32);
__init[19].block_id = (((47 as i32)) as u32);
__init[19].block_id_max = (((7 as i32)) as u32);
__init[19].test_id = (0 as u32);
__init[19].test_id_max = (((8 as i32)) as u32);
__init[20].wr_addr = (((1048 as i32)) as u32);
__init[20].rd_addr = (((904 as i32)) as u32);
__init[20].block_id = (((60 as i32)) as u32);
__init[20].block_id_max = (((14 as i32)) as u32);
__init[20].test_id = (0 as u32);
__init[20].test_id_max = (((8 as i32)) as u32);
__init[21].wr_addr = (((1048 as i32)) as u32);
__init[21].rd_addr = (((904 as i32)) as u32);
__init[21].block_id = (((80 as i32)) as u32);
__init[21].block_id_max = (((3 as i32)) as u32);
__init[21].test_id = (0 as u32);
__init[21].test_id_max = (((8 as i32)) as u32);
__init } };
    pub static mut dbg_bus_sde: [sde_debug_bus_entry; 24] = unsafe { { let mut __init: [sde_debug_bus_entry; 24] = core::mem::zeroed();
__init[0].wr_addr = (((392 as i32)) as u32);
__init[0].rd_addr = (((844 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((74 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((32 as i32)) as u32);
__init[1].wr_addr = (((664 as i32)) as u32);
__init[1].rd_addr = (((844 as i32)) as u32);
__init[1].block_id = (0 as u32);
__init[1].block_id_max = (((74 as i32)) as u32);
__init[1].test_id = (0 as u32);
__init[1].test_id_max = (((32 as i32)) as u32);
__init[2].wr_addr = (((840 as i32)) as u32);
__init[2].rd_addr = (((844 as i32)) as u32);
__init[2].block_id = (0 as u32);
__init[2].block_id_max = (((137 as i32)) as u32);
__init[2].test_id = (0 as u32);
__init[2].test_id_max = (((32 as i32)) as u32);
__init[3].wr_addr = (((1048 as i32)) as u32);
__init[3].rd_addr = (((844 as i32)) as u32);
__init[3].block_id = (0 as u32);
__init[3].block_id_max = (((78 as i32)) as u32);
__init[3].test_id = (0 as u32);
__init[3].test_id_max = (((32 as i32)) as u32);
__init[4].wr_addr = (((404 as i32)) as u32);
__init[4].rd_addr = (((844 as i32)) as u32);
__init[4].block_id = (0 as u32);
__init[4].block_id_max = (((63 as i32)) as u32);
__init[4].test_id = (0 as u32);
__init[4].test_id_max = (((32 as i32)) as u32);
__init[5].wr_addr = (((840 as i32)) as u32);
__init[5].rd_addr = (((844 as i32)) as u32);
__init[5].block_id = (((31 as i32)) as u32);
__init[5].block_id_max = (((1 as i32)) as u32);
__init[5].test_id = (0 as u32);
__init[5].test_id_max = (((1 as i32)) as u32);
__init[5].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[6].wr_addr = (((840 as i32)) as u32);
__init[6].rd_addr = (((844 as i32)) as u32);
__init[6].block_id = (((33 as i32)) as u32);
__init[6].block_id_max = (((1 as i32)) as u32);
__init[6].test_id = (0 as u32);
__init[6].test_id_max = (((1 as i32)) as u32);
__init[6].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[7].wr_addr = (((840 as i32)) as u32);
__init[7].rd_addr = (((844 as i32)) as u32);
__init[7].block_id = (((35 as i32)) as u32);
__init[7].block_id_max = (((1 as i32)) as u32);
__init[7].test_id = (0 as u32);
__init[7].test_id_max = (((1 as i32)) as u32);
__init[7].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[8].wr_addr = (((840 as i32)) as u32);
__init[8].rd_addr = (((844 as i32)) as u32);
__init[8].block_id = (((42 as i32)) as u32);
__init[8].block_id_max = (((1 as i32)) as u32);
__init[8].test_id = (0 as u32);
__init[8].test_id_max = (((1 as i32)) as u32);
__init[8].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[9].wr_addr = (((840 as i32)) as u32);
__init[9].rd_addr = (((844 as i32)) as u32);
__init[9].block_id = (((47 as i32)) as u32);
__init[9].block_id_max = (((1 as i32)) as u32);
__init[9].test_id = (0 as u32);
__init[9].test_id_max = (((1 as i32)) as u32);
__init[9].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[10].wr_addr = (((840 as i32)) as u32);
__init[10].rd_addr = (((844 as i32)) as u32);
__init[10].block_id = (((49 as i32)) as u32);
__init[10].block_id_max = (((1 as i32)) as u32);
__init[10].test_id = (0 as u32);
__init[10].test_id_max = (((1 as i32)) as u32);
__init[10].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[11].wr_addr = (((840 as i32)) as u32);
__init[11].rd_addr = (((844 as i32)) as u32);
__init[11].block_id = (((32 as i32)) as u32);
__init[11].block_id_max = (((1 as i32)) as u32);
__init[11].test_id = (0 as u32);
__init[11].test_id_max = (((1 as i32)) as u32);
__init[11].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[12].wr_addr = (((840 as i32)) as u32);
__init[12].rd_addr = (((844 as i32)) as u32);
__init[12].block_id = (((34 as i32)) as u32);
__init[12].block_id_max = (((1 as i32)) as u32);
__init[12].test_id = (0 as u32);
__init[12].test_id_max = (((1 as i32)) as u32);
__init[12].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[13].wr_addr = (((840 as i32)) as u32);
__init[13].rd_addr = (((844 as i32)) as u32);
__init[13].block_id = (((36 as i32)) as u32);
__init[13].block_id_max = (((1 as i32)) as u32);
__init[13].test_id = (0 as u32);
__init[13].test_id_max = (((1 as i32)) as u32);
__init[13].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[14].wr_addr = (((840 as i32)) as u32);
__init[14].rd_addr = (((844 as i32)) as u32);
__init[14].block_id = (((43 as i32)) as u32);
__init[14].block_id_max = (((1 as i32)) as u32);
__init[14].test_id = (0 as u32);
__init[14].test_id_max = (((1 as i32)) as u32);
__init[14].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[15].wr_addr = (((840 as i32)) as u32);
__init[15].rd_addr = (((844 as i32)) as u32);
__init[15].block_id = (((48 as i32)) as u32);
__init[15].block_id_max = (((1 as i32)) as u32);
__init[15].test_id = (0 as u32);
__init[15].test_id_max = (((1 as i32)) as u32);
__init[15].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[16].wr_addr = (((840 as i32)) as u32);
__init[16].rd_addr = (((844 as i32)) as u32);
__init[16].block_id = (((50 as i32)) as u32);
__init[16].block_id_max = (((1 as i32)) as u32);
__init[16].test_id = (0 as u32);
__init[16].test_id_max = (((1 as i32)) as u32);
__init[16].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[17].wr_addr = (((840 as i32)) as u32);
__init[17].rd_addr = (((844 as i32)) as u32);
__init[17].block_id = (0 as u32);
__init[17].block_id_max = (((1 as i32)) as u32);
__init[17].test_id = (0 as u32);
__init[17].test_id_max = (((1 as i32)) as u32);
__init[17].analyzer = Some(_sde_debug_bus_xbar_dump);
__init[18].wr_addr = (((840 as i32)) as u32);
__init[18].rd_addr = (((844 as i32)) as u32);
__init[18].block_id = (((63 as i32)) as u32);
__init[18].block_id_max = (((1 as i32)) as u32);
__init[18].test_id = (((7 as i32)) as u32);
__init[18].test_id_max = (((1 as i32)) as u32);
__init[18].analyzer = Some(_sde_debug_bus_lm_dump);
__init[19].wr_addr = (((840 as i32)) as u32);
__init[19].rd_addr = (((844 as i32)) as u32);
__init[19].block_id = (((70 as i32)) as u32);
__init[19].block_id_max = (((1 as i32)) as u32);
__init[19].test_id = (((7 as i32)) as u32);
__init[19].test_id_max = (((1 as i32)) as u32);
__init[19].analyzer = Some(_sde_debug_bus_lm_dump);
__init[20].wr_addr = (((840 as i32)) as u32);
__init[20].rd_addr = (((844 as i32)) as u32);
__init[20].block_id = (((77 as i32)) as u32);
__init[20].block_id_max = (((1 as i32)) as u32);
__init[20].test_id = (((7 as i32)) as u32);
__init[20].test_id_max = (((1 as i32)) as u32);
__init[20].analyzer = Some(_sde_debug_bus_lm_dump);
__init[21].wr_addr = (((840 as i32)) as u32);
__init[21].rd_addr = (((844 as i32)) as u32);
__init[21].block_id = (((110 as i32)) as u32);
__init[21].block_id_max = (((1 as i32)) as u32);
__init[21].test_id = (((7 as i32)) as u32);
__init[21].test_id_max = (((1 as i32)) as u32);
__init[21].analyzer = Some(_sde_debug_bus_lm_dump);
__init[22].wr_addr = (((840 as i32)) as u32);
__init[22].rd_addr = (((844 as i32)) as u32);
__init[22].block_id = (((96 as i32)) as u32);
__init[22].block_id_max = (((1 as i32)) as u32);
__init[22].test_id = (((7 as i32)) as u32);
__init[22].test_id_max = (((1 as i32)) as u32);
__init[22].analyzer = Some(_sde_debug_bus_lm_dump);
__init[23].wr_addr = (((840 as i32)) as u32);
__init[23].rd_addr = (((844 as i32)) as u32);
__init[23].block_id = (((124 as i32)) as u32);
__init[23].block_id_max = (((1 as i32)) as u32);
__init[23].test_id = (((7 as i32)) as u32);
__init[23].test_id_max = (((1 as i32)) as u32);
__init[23].analyzer = Some(_sde_debug_bus_lm_dump);
__init } };
    pub static mut dbg_bus_sde_ver_c00: [sde_debug_bus_entry; 25] = unsafe { { let mut __init: [sde_debug_bus_entry; 25] = core::mem::zeroed();
__init[0].wr_addr = (((392 as i32)) as u32);
__init[0].rd_addr = (((904 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((74 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((32 as i32)) as u32);
__init[1].wr_addr = (((664 as i32)) as u32);
__init[1].rd_addr = (((904 as i32)) as u32);
__init[1].block_id = (0 as u32);
__init[1].block_id_max = (((74 as i32)) as u32);
__init[1].test_id = (0 as u32);
__init[1].test_id_max = (((32 as i32)) as u32);
__init[2].wr_addr = (((900 as i32)) as u32);
__init[2].rd_addr = (((904 as i32)) as u32);
__init[2].block_id = (0 as u32);
__init[2].block_id_max = (((137 as i32)) as u32);
__init[2].test_id = (0 as u32);
__init[2].test_id_max = (((32 as i32)) as u32);
__init[3].wr_addr = (((840 as i32)) as u32);
__init[3].rd_addr = (((904 as i32)) as u32);
__init[3].block_id = (0 as u32);
__init[3].block_id_max = (((137 as i32)) as u32);
__init[3].test_id = (0 as u32);
__init[3].test_id_max = (((32 as i32)) as u32);
__init[4].wr_addr = (((1048 as i32)) as u32);
__init[4].rd_addr = (((904 as i32)) as u32);
__init[4].block_id = (0 as u32);
__init[4].block_id_max = (((78 as i32)) as u32);
__init[4].test_id = (0 as u32);
__init[4].test_id_max = (((32 as i32)) as u32);
__init[5].wr_addr = (((404 as i32)) as u32);
__init[5].rd_addr = (((904 as i32)) as u32);
__init[5].block_id = (0 as u32);
__init[5].block_id_max = (((63 as i32)) as u32);
__init[5].test_id = (0 as u32);
__init[5].test_id_max = (((32 as i32)) as u32);
__init[6].wr_addr = (((900 as i32)) as u32);
__init[6].rd_addr = (((904 as i32)) as u32);
__init[6].block_id = (((31 as i32)) as u32);
__init[6].block_id_max = (((1 as i32)) as u32);
__init[6].test_id = (0 as u32);
__init[6].test_id_max = (((1 as i32)) as u32);
__init[6].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[7].wr_addr = (((900 as i32)) as u32);
__init[7].rd_addr = (((904 as i32)) as u32);
__init[7].block_id = (((33 as i32)) as u32);
__init[7].block_id_max = (((1 as i32)) as u32);
__init[7].test_id = (0 as u32);
__init[7].test_id_max = (((1 as i32)) as u32);
__init[7].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[8].wr_addr = (((900 as i32)) as u32);
__init[8].rd_addr = (((904 as i32)) as u32);
__init[8].block_id = (((35 as i32)) as u32);
__init[8].block_id_max = (((1 as i32)) as u32);
__init[8].test_id = (0 as u32);
__init[8].test_id_max = (((1 as i32)) as u32);
__init[8].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[9].wr_addr = (((900 as i32)) as u32);
__init[9].rd_addr = (((904 as i32)) as u32);
__init[9].block_id = (((42 as i32)) as u32);
__init[9].block_id_max = (((1 as i32)) as u32);
__init[9].test_id = (0 as u32);
__init[9].test_id_max = (((1 as i32)) as u32);
__init[9].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[10].wr_addr = (((900 as i32)) as u32);
__init[10].rd_addr = (((904 as i32)) as u32);
__init[10].block_id = (((47 as i32)) as u32);
__init[10].block_id_max = (((1 as i32)) as u32);
__init[10].test_id = (0 as u32);
__init[10].test_id_max = (((1 as i32)) as u32);
__init[10].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[11].wr_addr = (((900 as i32)) as u32);
__init[11].rd_addr = (((904 as i32)) as u32);
__init[11].block_id = (((49 as i32)) as u32);
__init[11].block_id_max = (((1 as i32)) as u32);
__init[11].test_id = (0 as u32);
__init[11].test_id_max = (((1 as i32)) as u32);
__init[11].analyzer = Some(_sde_debug_bus_ppb0_dump);
__init[12].wr_addr = (((900 as i32)) as u32);
__init[12].rd_addr = (((904 as i32)) as u32);
__init[12].block_id = (((32 as i32)) as u32);
__init[12].block_id_max = (((1 as i32)) as u32);
__init[12].test_id = (0 as u32);
__init[12].test_id_max = (((1 as i32)) as u32);
__init[12].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[13].wr_addr = (((900 as i32)) as u32);
__init[13].rd_addr = (((904 as i32)) as u32);
__init[13].block_id = (((34 as i32)) as u32);
__init[13].block_id_max = (((1 as i32)) as u32);
__init[13].test_id = (0 as u32);
__init[13].test_id_max = (((1 as i32)) as u32);
__init[13].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[14].wr_addr = (((900 as i32)) as u32);
__init[14].rd_addr = (((904 as i32)) as u32);
__init[14].block_id = (((36 as i32)) as u32);
__init[14].block_id_max = (((1 as i32)) as u32);
__init[14].test_id = (0 as u32);
__init[14].test_id_max = (((1 as i32)) as u32);
__init[14].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[15].wr_addr = (((900 as i32)) as u32);
__init[15].rd_addr = (((904 as i32)) as u32);
__init[15].block_id = (((43 as i32)) as u32);
__init[15].block_id_max = (((1 as i32)) as u32);
__init[15].test_id = (0 as u32);
__init[15].test_id_max = (((1 as i32)) as u32);
__init[15].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[16].wr_addr = (((900 as i32)) as u32);
__init[16].rd_addr = (((904 as i32)) as u32);
__init[16].block_id = (((48 as i32)) as u32);
__init[16].block_id_max = (((1 as i32)) as u32);
__init[16].test_id = (0 as u32);
__init[16].test_id_max = (((1 as i32)) as u32);
__init[16].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[17].wr_addr = (((900 as i32)) as u32);
__init[17].rd_addr = (((904 as i32)) as u32);
__init[17].block_id = (((50 as i32)) as u32);
__init[17].block_id_max = (((1 as i32)) as u32);
__init[17].test_id = (0 as u32);
__init[17].test_id_max = (((1 as i32)) as u32);
__init[17].analyzer = Some(_sde_debug_bus_ppb1_dump);
__init[18].wr_addr = (((900 as i32)) as u32);
__init[18].rd_addr = (((904 as i32)) as u32);
__init[18].block_id = (0 as u32);
__init[18].block_id_max = (((1 as i32)) as u32);
__init[18].test_id = (0 as u32);
__init[18].test_id_max = (((1 as i32)) as u32);
__init[18].analyzer = Some(_sde_debug_bus_xbar_dump);
__init[19].wr_addr = (((900 as i32)) as u32);
__init[19].rd_addr = (((904 as i32)) as u32);
__init[19].block_id = (((63 as i32)) as u32);
__init[19].block_id_max = (((1 as i32)) as u32);
__init[19].test_id = (((7 as i32)) as u32);
__init[19].test_id_max = (((1 as i32)) as u32);
__init[19].analyzer = Some(_sde_debug_bus_lm_dump);
__init[20].wr_addr = (((900 as i32)) as u32);
__init[20].rd_addr = (((904 as i32)) as u32);
__init[20].block_id = (((70 as i32)) as u32);
__init[20].block_id_max = (((1 as i32)) as u32);
__init[20].test_id = (((7 as i32)) as u32);
__init[20].test_id_max = (((1 as i32)) as u32);
__init[20].analyzer = Some(_sde_debug_bus_lm_dump);
__init[21].wr_addr = (((900 as i32)) as u32);
__init[21].rd_addr = (((904 as i32)) as u32);
__init[21].block_id = (((77 as i32)) as u32);
__init[21].block_id_max = (((1 as i32)) as u32);
__init[21].test_id = (((7 as i32)) as u32);
__init[21].test_id_max = (((1 as i32)) as u32);
__init[21].analyzer = Some(_sde_debug_bus_lm_dump);
__init[22].wr_addr = (((900 as i32)) as u32);
__init[22].rd_addr = (((904 as i32)) as u32);
__init[22].block_id = (((110 as i32)) as u32);
__init[22].block_id_max = (((1 as i32)) as u32);
__init[22].test_id = (((7 as i32)) as u32);
__init[22].test_id_max = (((1 as i32)) as u32);
__init[22].analyzer = Some(_sde_debug_bus_lm_dump);
__init[23].wr_addr = (((900 as i32)) as u32);
__init[23].rd_addr = (((904 as i32)) as u32);
__init[23].block_id = (((96 as i32)) as u32);
__init[23].block_id_max = (((1 as i32)) as u32);
__init[23].test_id = (((7 as i32)) as u32);
__init[23].test_id_max = (((1 as i32)) as u32);
__init[23].analyzer = Some(_sde_debug_bus_lm_dump);
__init[24].wr_addr = (((900 as i32)) as u32);
__init[24].rd_addr = (((904 as i32)) as u32);
__init[24].block_id = (((124 as i32)) as u32);
__init[24].block_id_max = (((1 as i32)) as u32);
__init[24].test_id = (((7 as i32)) as u32);
__init[24].test_id_max = (((1 as i32)) as u32);
__init[24].analyzer = Some(_sde_debug_bus_lm_dump);
__init } };
    pub static mut vbif_dbg_bus_limited: [sde_debug_bus_entry; 11] = unsafe { { let mut __init: [sde_debug_bus_entry; 11] = core::mem::zeroed();
__init[0].wr_addr = (((532 as i32)) as u32);
__init[0].rd_addr = (((560 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((2 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((12 as i32)) as u32);
__init[1].wr_addr = (((532 as i32)) as u32);
__init[1].rd_addr = (((560 as i32)) as u32);
__init[1].block_id = (((4 as i32)) as u32);
__init[1].block_id_max = (((6 as i32)) as u32);
__init[1].test_id = (0 as u32);
__init[1].test_id_max = (((12 as i32)) as u32);
__init[2].wr_addr = (((532 as i32)) as u32);
__init[2].rd_addr = (((560 as i32)) as u32);
__init[2].block_id = (((12 as i32)) as u32);
__init[2].block_id_max = (((2 as i32)) as u32);
__init[2].test_id = (0 as u32);
__init[2].test_id_max = (((12 as i32)) as u32);
__init[3].wr_addr = (((540 as i32)) as u32);
__init[3].rd_addr = (((560 as i32)) as u32);
__init[3].block_id = (0 as u32);
__init[3].block_id_max = (((2 as i32)) as u32);
__init[3].test_id = (0 as u32);
__init[3].test_id_max = (((16 as i32)) as u32);
__init[4].wr_addr = (((540 as i32)) as u32);
__init[4].rd_addr = (((560 as i32)) as u32);
__init[4].block_id = (0 as u32);
__init[4].block_id_max = (((2 as i32)) as u32);
__init[4].test_id = (((128 as i32)) as u32);
__init[4].test_id_max = (((208 as i32)) as u32);
__init[5].wr_addr = (((540 as i32)) as u32);
__init[5].rd_addr = (((560 as i32)) as u32);
__init[5].block_id = (((4 as i32)) as u32);
__init[5].block_id_max = (((6 as i32)) as u32);
__init[5].test_id = (0 as u32);
__init[5].test_id_max = (((16 as i32)) as u32);
__init[6].wr_addr = (((540 as i32)) as u32);
__init[6].rd_addr = (((560 as i32)) as u32);
__init[6].block_id = (((4 as i32)) as u32);
__init[6].block_id_max = (((6 as i32)) as u32);
__init[6].test_id = (((128 as i32)) as u32);
__init[6].test_id_max = (((208 as i32)) as u32);
__init[7].wr_addr = (((540 as i32)) as u32);
__init[7].rd_addr = (((560 as i32)) as u32);
__init[7].block_id = (((12 as i32)) as u32);
__init[7].block_id_max = (((2 as i32)) as u32);
__init[7].test_id = (0 as u32);
__init[7].test_id_max = (((16 as i32)) as u32);
__init[8].wr_addr = (((540 as i32)) as u32);
__init[8].rd_addr = (((560 as i32)) as u32);
__init[8].block_id = (((12 as i32)) as u32);
__init[8].block_id_max = (((2 as i32)) as u32);
__init[8].test_id = (((128 as i32)) as u32);
__init[8].test_id_max = (((208 as i32)) as u32);
__init[9].wr_addr = (((540 as i32)) as u32);
__init[9].rd_addr = (((560 as i32)) as u32);
__init[9].block_id = (((16 as i32)) as u32);
__init[9].block_id_max = (((2 as i32)) as u32);
__init[9].test_id = (0 as u32);
__init[9].test_id_max = (((16 as i32)) as u32);
__init[10].wr_addr = (((540 as i32)) as u32);
__init[10].rd_addr = (((560 as i32)) as u32);
__init[10].block_id = (((16 as i32)) as u32);
__init[10].block_id_max = (((2 as i32)) as u32);
__init[10].test_id = (((128 as i32)) as u32);
__init[10].test_id_max = (((208 as i32)) as u32);
__init } };
    pub static mut vbif_dbg_bus: [sde_debug_bus_entry; 2] = unsafe { { let mut __init: [sde_debug_bus_entry; 2] = core::mem::zeroed();
__init[0].wr_addr = (((532 as i32)) as u32);
__init[0].rd_addr = (((560 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((15 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((512 as i32)) as u32);
__init[1].wr_addr = (((540 as i32)) as u32);
__init[1].rd_addr = (((560 as i32)) as u32);
__init[1].block_id = (0 as u32);
__init[1].block_id_max = (((18 as i32)) as u32);
__init[1].test_id = (0 as u32);
__init[1].test_id_max = (((512 as i32)) as u32);
__init } };
    pub static mut dsi_dbg_bus: [sde_debug_bus_entry; 1] = unsafe { { let mut __init: [sde_debug_bus_entry; 1] = core::mem::zeroed();
__init[0].wr_addr = (((292 as i32)) as u32);
__init[0].rd_addr = (((296 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((4 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((64 as i32)) as u32);
__init } };
    pub static mut rsc_dbg_bus: [sde_debug_bus_entry; 1] = unsafe { { let mut __init: [sde_debug_bus_entry; 1] = core::mem::zeroed();
__init[0].wr_addr = (((16 as i32)) as u32);
__init[0].rd_addr = (((20 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((1 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((16 as i32)) as u32);
__init } };
    pub static mut dbg_bus_lutdma: [sde_debug_bus_entry; 18] = unsafe { { let mut __init: [sde_debug_bus_entry; 18] = core::mem::zeroed();
__init[0].wr_addr = (((488 as i32)) as u32);
__init[0].rd_addr = (((492 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((1 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((12 as i32)) as u32);
__init[1].wr_addr = (((488 as i32)) as u32);
__init[1].rd_addr = (((492 as i32)) as u32);
__init[1].block_id = (0 as u32);
__init[1].block_id_max = (((1 as i32)) as u32);
__init[1].test_id = (((256 as i32)) as u32);
__init[1].test_id_max = (((1 as i32)) as u32);
__init[2].wr_addr = (((488 as i32)) as u32);
__init[2].rd_addr = (((492 as i32)) as u32);
__init[2].block_id = (0 as u32);
__init[2].block_id_max = (((1 as i32)) as u32);
__init[2].test_id = (((512 as i32)) as u32);
__init[2].test_id_max = (((4 as i32)) as u32);
__init[3].wr_addr = (((488 as i32)) as u32);
__init[3].rd_addr = (((492 as i32)) as u32);
__init[3].block_id = (0 as u32);
__init[3].block_id_max = (((1 as i32)) as u32);
__init[3].test_id = (((768 as i32)) as u32);
__init[3].test_id_max = (((1 as i32)) as u32);
__init[4].wr_addr = (((488 as i32)) as u32);
__init[4].rd_addr = (((492 as i32)) as u32);
__init[4].block_id = (0 as u32);
__init[4].block_id_max = (((1 as i32)) as u32);
__init[4].test_id = (((784 as i32)) as u32);
__init[4].test_id_max = (((11 as i32)) as u32);
__init[5].wr_addr = (((488 as i32)) as u32);
__init[5].rd_addr = (((492 as i32)) as u32);
__init[5].block_id = (0 as u32);
__init[5].block_id_max = (((1 as i32)) as u32);
__init[5].test_id = (((8192 as i32)) as u32);
__init[5].test_id_max = (((2 as i32)) as u32);
__init[6].wr_addr = (((488 as i32)) as u32);
__init[6].rd_addr = (((492 as i32)) as u32);
__init[6].block_id = (0 as u32);
__init[6].block_id_max = (((1 as i32)) as u32);
__init[6].test_id = (((8448 as i32)) as u32);
__init[6].test_id_max = (((1 as i32)) as u32);
__init[7].wr_addr = (((488 as i32)) as u32);
__init[7].rd_addr = (((492 as i32)) as u32);
__init[7].block_id = (0 as u32);
__init[7].block_id_max = (((1 as i32)) as u32);
__init[7].test_id = (((8704 as i32)) as u32);
__init[7].test_id_max = (((1 as i32)) as u32);
__init[8].wr_addr = (((488 as i32)) as u32);
__init[8].rd_addr = (((492 as i32)) as u32);
__init[8].block_id = (0 as u32);
__init[8].block_id_max = (((1 as i32)) as u32);
__init[8].test_id = (((8960 as i32)) as u32);
__init[8].test_id_max = (((1 as i32)) as u32);
__init[9].wr_addr = (((2536 as i32)) as u32);
__init[9].rd_addr = (((2540 as i32)) as u32);
__init[9].block_id = (0 as u32);
__init[9].block_id_max = (((1 as i32)) as u32);
__init[9].test_id = (0 as u32);
__init[9].test_id_max = (((12 as i32)) as u32);
__init[10].wr_addr = (((2536 as i32)) as u32);
__init[10].rd_addr = (((2540 as i32)) as u32);
__init[10].block_id = (0 as u32);
__init[10].block_id_max = (((1 as i32)) as u32);
__init[10].test_id = (((256 as i32)) as u32);
__init[10].test_id_max = (((1 as i32)) as u32);
__init[11].wr_addr = (((2536 as i32)) as u32);
__init[11].rd_addr = (((2540 as i32)) as u32);
__init[11].block_id = (0 as u32);
__init[11].block_id_max = (((1 as i32)) as u32);
__init[11].test_id = (((512 as i32)) as u32);
__init[11].test_id_max = (((4 as i32)) as u32);
__init[12].wr_addr = (((2536 as i32)) as u32);
__init[12].rd_addr = (((2540 as i32)) as u32);
__init[12].block_id = (0 as u32);
__init[12].block_id_max = (((1 as i32)) as u32);
__init[12].test_id = (((768 as i32)) as u32);
__init[12].test_id_max = (((1 as i32)) as u32);
__init[13].wr_addr = (((2536 as i32)) as u32);
__init[13].rd_addr = (((2540 as i32)) as u32);
__init[13].block_id = (0 as u32);
__init[13].block_id_max = (((1 as i32)) as u32);
__init[13].test_id = (((784 as i32)) as u32);
__init[13].test_id_max = (((11 as i32)) as u32);
__init[14].wr_addr = (((2536 as i32)) as u32);
__init[14].rd_addr = (((2540 as i32)) as u32);
__init[14].block_id = (0 as u32);
__init[14].block_id_max = (((1 as i32)) as u32);
__init[14].test_id = (((8192 as i32)) as u32);
__init[14].test_id_max = (((2 as i32)) as u32);
__init[15].wr_addr = (((2536 as i32)) as u32);
__init[15].rd_addr = (((2540 as i32)) as u32);
__init[15].block_id = (0 as u32);
__init[15].block_id_max = (((1 as i32)) as u32);
__init[15].test_id = (((8448 as i32)) as u32);
__init[15].test_id_max = (((1 as i32)) as u32);
__init[16].wr_addr = (((2536 as i32)) as u32);
__init[16].rd_addr = (((2540 as i32)) as u32);
__init[16].block_id = (0 as u32);
__init[16].block_id_max = (((1 as i32)) as u32);
__init[16].test_id = (((8704 as i32)) as u32);
__init[16].test_id_max = (((1 as i32)) as u32);
__init[17].wr_addr = (((2536 as i32)) as u32);
__init[17].rd_addr = (((2540 as i32)) as u32);
__init[17].block_id = (0 as u32);
__init[17].block_id_max = (((1 as i32)) as u32);
__init[17].test_id = (((8960 as i32)) as u32);
__init[17].test_id_max = (((1 as i32)) as u32);
__init } };
    pub static mut dp_dbg_bus: [sde_debug_bus_entry; 1] = unsafe { { let mut __init: [sde_debug_bus_entry; 1] = core::mem::zeroed();
__init[0].wr_addr = (((136 as i32)) as u32);
__init[0].rd_addr = (((140 as i32)) as u32);
__init[0].block_id = (0 as u32);
__init[0].block_id_max = (((1 as i32)) as u32);
__init[0].test_id = (0 as u32);
__init[0].test_id_max = (((145 as i32)) as u32);
__init } };
    pub static mut sde_md_notify_blk: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(sde_md_notify_handler);
__init.priority = (((2147483647 as u32)) as i32);
__init } };
    pub static mut exclude_modules: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"vbif_rt\0".as_ptr()) as *const u8);
__init[1] = ((b"vbif_nrt\0".as_ptr()) as *const u8);
__init[2] = ((b"wb_2\0".as_ptr()) as *const u8);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
    pub static sde_evtlog_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(sde_dbg_debugfs_open);
__init.read = Some(sde_evtlog_dump_read);
__init.write = Some(sde_evtlog_dump_write);
__init } };
    pub static sde_dbg_ctrl_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(sde_dbg_debugfs_open);
__init.read = Some(sde_dbg_ctrl_read);
__init.write = Some(sde_dbg_ctrl_write);
__init } };
    pub static sde_recovery_reg_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(sde_recovery_regdump_open);
__init.read = Some(sde_recovery_regdump_read);
__init } };
    pub static sde_off_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(sde_dbg_reg_base_open);
__init.release = Some(sde_dbg_reg_base_release);
__init.read = Some(sde_dbg_reg_base_offset_read);
__init.write = Some(sde_dbg_reg_base_offset_write);
__init } };
    pub static sde_reg_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(sde_dbg_reg_base_open);
__init.release = Some(sde_dbg_reg_base_release);
__init.read = Some(sde_dbg_reg_base_reg_read);
__init } };
}
pub use __globals::sde_dbg_base;
use __globals::sde_dbg_dsi_list;
use __globals::sde_dbg_dsi_mutex;
pub use __globals::sde_dbg_base_evtlog;
pub use __globals::sde_dbg_base_reglog;
use __globals::dsi_block_offset;
use __globals::dbg_bus_sde_limited;
use __globals::dbg_bus_sde_limited_ver_c00;
use __globals::dbg_bus_sde;
use __globals::dbg_bus_sde_ver_c00;
use __globals::vbif_dbg_bus_limited;
use __globals::vbif_dbg_bus;
use __globals::dsi_dbg_bus;
use __globals::rsc_dbg_bus;
use __globals::dbg_bus_lutdma;
use __globals::dp_dbg_bus;
use __globals::sde_md_notify_blk;
use __globals::exclude_modules;
use __globals::sde_evtlog_fops;
use __globals::sde_dbg_ctrl_fops;
use __globals::sde_recovery_reg_fops;
use __globals::sde_off_fops;
use __globals::sde_reg_fops;

// source line 329
unsafe extern "C" fn _sde_debug_bus_xbar_dump(mut wr_addr: u32, mut block_id: u32, mut test_id: u32, mut val: u32) {
    { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s 0x%x %d %d 0x%x\n\0".as_ptr()) as *const u8), ((b"xbar\0".as_ptr()) as *mut u8), wr_addr, block_id, test_id, val);
 };
}

// source line 334
unsafe extern "C" fn _sde_debug_bus_lm_dump(mut wr_addr: u32, mut block_id: u32, mut test_id: u32, mut val: u32) {
    if (!((((val) & ((((16773120 as i32)) as u32)))) != 0)) {
        return;
    }
    { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s 0x%x %d %d 0x%x\n\0".as_ptr()) as *const u8), ((b"lm\0".as_ptr()) as *mut u8), wr_addr, block_id, test_id, val);
 };
}

// source line 342
unsafe extern "C" fn _sde_debug_bus_ppb0_dump(mut wr_addr: u32, mut block_id: u32, mut test_id: u32, mut val: u32) {
    if (!((((((val) as u64)) & ((32768 as u64)))) != 0)) {
        return;
    }
    { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s 0x%x %d %d 0x%x\n\0".as_ptr()) as *const u8), ((b"pp0\0".as_ptr()) as *mut u8), wr_addr, block_id, test_id, val);
 };
}

// source line 350
unsafe extern "C" fn _sde_debug_bus_ppb1_dump(mut wr_addr: u32, mut block_id: u32, mut test_id: u32, mut val: u32) {
    if (!((((((val) as u64)) & ((32768 as u64)))) != 0)) {
        return;
    }
    { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s 0x%x %d %d 0x%x\n\0".as_ptr()) as *const u8), ((b"pp1\0".as_ptr()) as *mut u8), wr_addr, block_id, test_id, val);
 };
}

// source line 551
unsafe extern "C" fn _sde_dump_reg(mut dump_name: *const u8, mut reg_dump_flag: u32, mut base_addr: *mut u8, mut addr: *mut u8, mut len_bytes: u64, mut dump_mem: *mut *mut u32) {
    let mut in_log: u32 = 0 as u32;
    let mut in_mem: u32 = 0 as u32;
    let mut in_dump: u32 = 0 as u32;
    let mut len_align: u32 = 0 as u32;
    let mut len_padded: u32 = 0 as u32;
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut dump_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut end_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    if (((!((len_bytes) != 0))) || ((!(!(dump_mem).is_null())))) {
        return;
    }
    in_log = ((reg_dump_flag) & ((((5 as i32)) as u32)));
    in_mem = ((reg_dump_flag) & ((((2 as i32)) as u32)));
    in_dump = ((reg_dump_flag) & ((((8 as i32)) as u32)));
    (0 as i32);
    if (((((!((in_log) != 0))) && ((!((in_mem) != 0))))) && ((!((in_dump) != 0)))) {
        return;
    }
    len_align = (({ let __a: u64 = ((((len_bytes).wrapping_add((((16 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    len_padded = ((len_align).wrapping_mul((((16 as i32)) as u32)));
    end_addr = (addr).wrapping_offset((len_bytes) as isize);
    (*(dump_mem)) = (((*(dbg_base)).reg_dump_addr) as *mut u32);
    { let __lp = ((&raw mut (*(dbg_base)).reg_dump_addr)) as *mut *mut core::ffi::c_void; let __old = *__lp; let __nv = (((__old) as *mut u8).wrapping_offset((len_padded) as isize) as *mut core::ffi::c_void); *__lp = __nv; __nv };
    dump_addr = (*(dump_mem));
    if (in_log) != 0 {
        { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s: start_addr:0x%pK len:0x%zx offset=0x%x\n\0".as_ptr()) as *const u8), dump_name, dump_addr, ((len_padded) as u64), ((((((((addr) as usize as isize).wrapping_sub((base_addr) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32));
 };
    }
    if (((in_dump) != 0) && (((((sde_dbg_base).coredump_reading) as i32)) != 0)) {
        drm_printf((sde_dbg_base).sde_dbg_printer, ((b"%s: start_addr:0x%pK len:0x%x reg_offset=0x%lx\n\0".as_ptr()) as *const u8), dump_name, dump_addr, len_padded, ((((((((addr) as usize as isize).wrapping_sub((base_addr) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (len_align))) { break '__kf_loop_1; }
            let mut x0: u32 = 0 as u32;
            let mut x4: u32 = 0 as u32;
            let mut x8: u32 = 0 as u32;
            let mut xc: u32 = 0 as u32;
            x0 = (if ((addr) < (end_addr)) { readl_relaxed((((addr).wrapping_offset(((0 as i32)) as isize)) as *const core::ffi::c_void)) } else { (0 as u32) });
            x4 = (if (((addr).wrapping_offset(((4 as i32)) as isize)) < (end_addr)) { readl_relaxed((((addr).wrapping_offset(((4 as i32)) as isize)) as *const core::ffi::c_void)) } else { (0 as u32) });
            x8 = (if (((addr).wrapping_offset(((8 as i32)) as isize)) < (end_addr)) { readl_relaxed((((addr).wrapping_offset(((8 as i32)) as isize)) as *const core::ffi::c_void)) } else { (0 as u32) });
            xc = (if (((addr).wrapping_offset(((12 as i32)) as isize)) < (end_addr)) { readl_relaxed((((addr).wrapping_offset(((12 as i32)) as isize)) as *const core::ffi::c_void)) } else { (0 as u32) });
            if (in_log) != 0 {
                { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"0x%08x| %08x %08x %08x %08x\n\0".as_ptr()) as *const u8), ((((((((addr) as usize as isize).wrapping_sub((base_addr) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32), x0, x4, x8, xc);
 };
            }
            if ((((!(dump_addr).is_null()) && ((((in_mem) != 0) || ((in_dump) != 0))))) && ((!((sde_dbg_base).coredump_reading)))) {
                (*(dump_addr).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize)) = x0;
                (*(dump_addr).wrapping_offset((((((i).wrapping_mul((4 as i32)))).wrapping_add((1 as i32)))) as isize)) = x4;
                (*(dump_addr).wrapping_offset((((((i).wrapping_mul((4 as i32)))).wrapping_add((2 as i32)))) as isize)) = x8;
                (*(dump_addr).wrapping_offset((((((i).wrapping_mul((4 as i32)))).wrapping_add((3 as i32)))) as isize)) = xc;
            }
            if ((((!(dump_addr).is_null()) && ((in_dump) != 0))) && (((((sde_dbg_base).coredump_reading) as i32)) != 0)) {
                drm_printf((sde_dbg_base).sde_dbg_printer, ((b"0x%08lx| %08x %08x %08x %08x\n\0".as_ptr()) as *const u8), ((((((((addr) as usize as isize).wrapping_sub((base_addr) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), (*(dump_addr).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize)), (*(dump_addr).wrapping_offset((((((i).wrapping_mul((4 as i32)))).wrapping_add((1 as i32)))) as isize)), (*(dump_addr).wrapping_offset((((((i).wrapping_mul((4 as i32)))).wrapping_add((2 as i32)))) as isize)), (*(dump_addr).wrapping_offset((((((i).wrapping_mul((4 as i32)))).wrapping_add((3 as i32)))) as isize)));
            }
            { let __old = addr; let __nv = __old.wrapping_offset(((16 as i32)) as isize); addr = __nv; __nv };
        }
    }
}

// source line 625
unsafe extern "C" fn _sde_dbg_get_dump_range(mut range_node: *mut sde_dbg_reg_offset, mut max_offset: u64) -> u32 {
    let mut length: u32 = (0 as u32);
    if (((((*(range_node)).start) == ((0 as u32)))) && ((((*(range_node)).end) == ((0 as u32))))) {
        length = ((max_offset) as u32);
    } else {
        if (((((*(range_node)).start) as u64)) < (max_offset)) {
            if (((((*(range_node)).end) as u64)) > (max_offset)) {
                length = ((((max_offset).wrapping_sub((((*(range_node)).start) as u64)))) as u32);
            } else {
                if (((*(range_node)).start) < ((*(range_node)).end)) {
                    length = (((*(range_node)).end).wrapping_sub((*(range_node)).start));
                }
            }
        }
    }
    return length;
}

// source line 642
unsafe extern "C" fn _sde_dbg_get_reg_blk_size(mut dbg: *mut sde_dbg_reg_base) -> u32 {
    let mut len: u32 = 0 as u32;
    let mut len_align: u32 = 0 as u32;
    let mut len_padded: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    let mut range_node: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    if (((!(!(dbg).is_null()))) || ((!(!((*(dbg)).base).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] dbg base is null!\n\0".as_ptr()) as *const u8), ((b"_sde_dbg_get_reg_blk_size\0".as_ptr()) as *const u8), (649 as i32)) };
        return (0 as u32);
    }
    if (!((list_empty((((((&raw mut (*(dbg)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            range_node = { {
}
((((((((*((((&raw mut (*(dbg)).sub_range_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_range = { {
}
(((((((((*(range_node)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) }; range_node = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(range_node)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                len = _sde_dbg_get_dump_range((((&raw mut (*(range_node)).offset)) as *mut sde_dbg_reg_offset), (*(dbg)).max_offset);
                len_align = { let __a: u32 = ((((len).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                len_padded = ((len_align).wrapping_mul((((16 as i32)) as u32)));
                { let __old = size; let __nv = __old.wrapping_add((((((120 as i32)) as u32)).wrapping_add(len_padded))); size = __nv; __nv };
            }
        }
    } else {
        len = (((*(dbg)).max_offset) as u32);
        len_align = { let __a: u32 = ((((len).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        len_padded = ((len_align).wrapping_mul((((16 as i32)) as u32)));
        { let __old = size; let __nv = __old.wrapping_add((((((120 as i32)) as u32)).wrapping_add(len_padded))); size = __nv; __nv };
    }
    return size;
}

// source line 671
unsafe extern "C" fn _sde_dbg_get_reg_dump_size() -> u32 {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut blk_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut size: u32 = (0 as u32);
    {
        blk_base = { {
}
((((((((*((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_base = { {
}
(((((((((*(blk_base)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; blk_base = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk_base)).reg_base_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = size; let __nv = __old.wrapping_add(_sde_dbg_get_reg_blk_size(blk_base)); size = __nv; __nv };
        }
    }
    return size;
}

// source line 684
unsafe extern "C" fn sde_dbg_add_dbg_buses_to_minidump_va() {
    static mut dbg: *mut sde_dbg_base = unsafe { (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base) };
    sde_mini_dump_add_va_region(((b"sde_dbgbus\0".as_ptr()) as *const u8), (((((((((*(dbg)).dbgbus_sde).cmn).content_size) as u64)).wrapping_mul((4u64)))) as u32), (((((*(dbg)).dbgbus_sde).cmn).dumped_content) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"vbif_dbgbus\0".as_ptr()) as *const u8), (((((((((*(dbg)).dbgbus_vbif_rt).cmn).content_size) as u64)).wrapping_mul((4u64)))) as u32), (((((*(dbg)).dbgbus_vbif_rt).cmn).dumped_content) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"dsi_dbgbus\0".as_ptr()) as *const u8), (((((((((*(dbg)).dbgbus_dsi).cmn).content_size) as u64)).wrapping_mul((4u64)))) as u32), (((((*(dbg)).dbgbus_dsi).cmn).dumped_content) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"lutdma_dbgbus\0".as_ptr()) as *const u8), (((((((((*(dbg)).dbgbus_lutdma).cmn).content_size) as u64)).wrapping_mul((4u64)))) as u32), (((((*(dbg)).dbgbus_lutdma).cmn).dumped_content) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"rsc_dbgbus\0".as_ptr()) as *const u8), (((((((((*(dbg)).dbgbus_rsc).cmn).content_size) as u64)).wrapping_mul((4u64)))) as u32), (((((*(dbg)).dbgbus_rsc).cmn).dumped_content) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"dp_dbgbus\0".as_ptr()) as *const u8), (((((((((*(dbg)).dbgbus_dp).cmn).content_size) as u64)).wrapping_mul((4u64)))) as u32), (((((*(dbg)).dbgbus_dp).cmn).dumped_content) as *mut core::ffi::c_void));
}

// source line 708
unsafe extern "C" fn sde_md_notify_handler(mut this: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut dev: *mut device = (sde_dbg_base).dev;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ddev: *mut drm_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(ddev)).dev_private) as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut reg_dump_size: u32 = _sde_dbg_get_reg_dump_size();
    sde_mini_dump_add_va_region(((b"msm_drm_priv\0".as_ptr()) as *const u8), (((5760u64)) as u32), ((r#priv) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"sde_evtlog\0".as_ptr()) as *const u8), (((786496u64)) as u32), ((sde_dbg_base_evtlog) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"sde_reglog\0".as_ptr()) as *const u8), (((24624u64)) as u32), ((sde_dbg_base_reglog) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"sde_reg_dump\0".as_ptr()) as *const u8), reg_dump_size, (*(dbg_base)).reg_dump_base);
    sde_dbg_add_dbg_buses_to_minidump_va();
    sde_kms_add_data_to_minidump_va(sde_kms);
    return (0 as i32);
}

// source line 738
unsafe extern "C" fn sde_register_md_panic_notifer() -> i32 {
    qcom_va_md_register(((b"display\0".as_ptr()) as *const u8), (((&raw mut (sde_md_notify_blk))) as *mut notifier_block));
    return (0 as i32);
}

// source line 744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_mini_dump_add_va_region(mut name: *const u8, mut size: u32, mut virt_addr: *mut core::ffi::c_void) {
    let mut md_entry: va_md_entry = core::mem::zeroed::<va_md_entry>();
    let mut ret: i32 = 0 as i32;
    sized_strscpy((((&raw mut (md_entry).owner)) as *mut u8), name, (32 as u64));
    (md_entry).vaddr = ((virt_addr) as u64);
    (md_entry).size = size;
    ret = qcom_va_md_add_region((((&raw mut (md_entry))) as *mut va_md_entry));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]va minudmp add entry failed for %s, returned %d\n\0".as_ptr()) as *const u8), ((b"sde_mini_dump_add_va_region\0".as_ptr()) as *const u8), (756 as i32), name, ret) };
    }
    return;
}

// source line 773
unsafe extern "C" fn _sde_dump_reg_range_cmp(mut r#priv: *mut core::ffi::c_void, mut a: *const list_head, mut b: *const list_head) -> i32 {
    let mut ar: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    let mut br: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    if (((!(!(a).is_null()))) || ((!(!(b).is_null())))) {
        return (0 as i32);
    }
    ar = { {
}
(((((((a) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) };
    br = { {
}
(((((((b) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) };
    return ((((((*(ar)).offset).start).wrapping_sub(((*(br)).offset).start))) as i32);
}

// source line 792
unsafe extern "C" fn _sde_dump_blk_phys_addr_cmp(mut r#priv: *mut core::ffi::c_void, mut a: *const list_head, mut b: *const list_head) -> i32 {
    let mut ar: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut br: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    if (((!(!(a).is_null()))) || ((!(!(b).is_null())))) {
        return (0 as i32);
    }
    ar = { {
}
(((((((a) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
    br = { {
}
(((((((b) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
    return (((((*(ar)).phys_addr).wrapping_sub((*(br)).phys_addr))) as i32);
}

// source line 817
unsafe extern "C" fn is_block_exclude(mut modules: *mut *mut u8, mut name: *mut u8) -> bool {
    let mut ptr: *mut *mut u8 = modules;
    '__kf_loop_1: while (((*(ptr))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        if (!((strcmp(((name) as *const u8), (((*(ptr))) as *const u8))) != 0)) {
            return ((1 as i32)) != 0;
        }
        { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __nv };
    }
    return ((0 as i32)) != 0;
}

// source line 834
unsafe extern "C" fn _sde_dump_reg_by_ranges(mut dbg: *mut sde_dbg_reg_base, mut reg_dump_flag: u32) {
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u64 = 0 as u64;
    let mut range_node: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    let mut in_log: bool = false;
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    if (((!(!(dbg).is_null()))) || ((!(((!((*(dbg)).base).is_null()) || (((*(dbg)).cb).is_some())))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] dbg base is null!\n\0".as_ptr()) as *const u8), ((b"_sde_dump_reg_by_ranges\0".as_ptr()) as *const u8), (843 as i32)) };
        return;
    }
    in_log = (((reg_dump_flag) & ((((5 as i32)) as u32)))) != 0;
    if in_log {
        { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"======== %s %s dump =========\n\0".as_ptr()) as *const u8), ((b"start\0".as_ptr()) as *mut u8), (((&raw mut (*(dbg)).name)) as *mut u8));
 };
    }
    if (((((reg_dump_flag) & ((((8 as i32)) as u32)))) != 0) && (((((sde_dbg_base).coredump_reading) as i32)) != 0)) {
        drm_printf((sde_dbg_base).sde_dbg_printer, ((b"%s:=========%s DUMP=========\n\0".as_ptr()) as *const u8), ((b"_sde_dump_reg_by_ranges\0".as_ptr()) as *const u8), (((&raw mut (*(dbg)).name)) as *mut u8));
    }
    if ((*(dbg)).cb).is_some() {
        (((*(dbg)).cb).unwrap_unchecked())((*(dbg)).cb_ptr);
    } else {
        if (!((list_empty((((((&raw mut (*(dbg)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0)) {
            list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dbg)).sub_range_list)) as *mut list_head), Some(_sde_dump_reg_range_cmp));
            {
                range_node = { {
}
((((((((*((((&raw mut (*(dbg)).sub_range_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_range = { {
}
(((((((((*(range_node)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) }; range_node = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(range_node)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    len = ((_sde_dbg_get_dump_range((((&raw mut (*(range_node)).offset)) as *mut sde_dbg_reg_offset), (*(dbg)).max_offset)) as u64);
                    addr = ((((((*(dbg)).base) as *mut u8).wrapping_offset((((*(range_node)).offset).start) as isize) as *mut core::ffi::c_void)) as *mut u8);
                    (0 as i32);
                    scnprintf((((*(dbg_base)).reg_dump_addr) as *mut u8), (((80 as i32)) as u64), (((((&raw mut (*(dbg)).name)) as *mut u8)) as *const u8));
                    { let __lp = ((&raw mut (*(dbg_base)).reg_dump_addr)) as *mut *mut core::ffi::c_void; let __old = *__lp; let __nv = (((__old) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void); *__lp = __nv; __nv };
                    scnprintf((((*(dbg_base)).reg_dump_addr) as *mut u8), (((40 as i32)) as u64), (((((&raw mut (*(range_node)).range_name)) as *mut u8)) as *const u8));
                    { let __lp = ((&raw mut (*(dbg_base)).reg_dump_addr)) as *mut *mut core::ffi::c_void; let __old = *__lp; let __nv = (((__old) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void); *__lp = __nv; __nv };
                    _sde_dump_reg((((((&raw mut (*(range_node)).range_name)) as *mut u8)) as *const u8), reg_dump_flag, (((*(dbg)).base) as *mut u8), addr, len, (((&raw mut (*(range_node)).reg_dump)) as *mut *mut u32));
                }
            }
        } else {
            if in_log {
                { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s: start_addr:0x%pK len:0x%zx offset=0x%x\n\0".as_ptr()) as *const u8), ((b"base\0".as_ptr()) as *mut u8), (*(dbg)).base, (*(dbg)).max_offset, (0 as i32));
 };
            }
            addr = (((*(dbg)).base) as *mut u8);
            len = (*(dbg)).max_offset;
            scnprintf((((*(dbg_base)).reg_dump_addr) as *mut u8), (((80 as i32)) as u64), (((((&raw mut (*(dbg)).name)) as *mut u8)) as *const u8));
            { let __lp = ((&raw mut (*(dbg_base)).reg_dump_addr)) as *mut *mut core::ffi::c_void; let __old = *__lp; let __nv = (((__old) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(dbg_base)).reg_dump_addr)) as *mut *mut core::ffi::c_void; let __old = *__lp; let __nv = (((__old) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void); *__lp = __nv; __nv };
            _sde_dump_reg((((((&raw mut (*(dbg)).name)) as *mut u8)) as *const u8), reg_dump_flag, (((*(dbg)).base) as *mut u8), addr, len, (((&raw mut (*(dbg)).reg_dump)) as *mut *mut u32));
        }
    }
}

// source line 893
unsafe extern "C" fn _sde_dump_reg_mask(mut dump_blk_mask: u64, mut dump_secure: bool) {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut blk_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    if (!((dump_blk_mask) != 0)) {
        return;
    }
    list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head), Some(_sde_dump_blk_phys_addr_cmp));
    {
        blk_base = { {
}
((((((((*((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_base = { {
}
(((((((((*(blk_base)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; blk_base = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk_base)).reg_base_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((!(((((*(blk_base)).blk_id) & (dump_blk_mask))) != 0))) || ((!((strlen((((((&raw mut (*(blk_base)).name)) as *mut u8)) as *const u8))) != 0)))) {
                continue '__kf_loop_1;
            }
            if (((((dump_secure) as i32)) != 0) && ((((is_block_exclude((((((&raw mut (exclude_modules))) as *const *const u8)) as *mut *mut u8), (((&raw mut (*(blk_base)).name)) as *mut u8))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            _sde_dump_reg_by_ranges(blk_base, (*(dbg_base)).dump_option);
        }
    }
}

// source line 920
unsafe extern "C" fn _sde_dump_get_blk_addr(mut blk_name: *const u8) -> *mut sde_dbg_reg_base {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut blk_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    {
        blk_base = { {
}
((((((((*((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_base = { {
}
(((((((((*(blk_base)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; blk_base = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk_base)).reg_base_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((strlen((((((&raw mut (*(blk_base)).name)) as *mut u8)) as *const u8))) != 0) && ((!((strcmp((((((&raw mut (*(blk_base)).name)) as *mut u8)) as *const u8), blk_name)) != 0)))) {
                return blk_base;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
}

// source line 932
unsafe extern "C" fn _sde_dbg_cmn_read_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut val: u32) -> u32 {
    writel_relaxed(val, (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return readl_relaxed((((((mem_base) as *mut u8).wrapping_offset((rd_addr) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 939
unsafe extern "C" fn _sde_dbg_cmn_clear_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32) {
    writel_relaxed((0 as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 944
unsafe extern "C" fn _sde_dbg_dp_read_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut block_id: u32, mut test_id: u32) -> u32 {
    let mut val: u32 = ((((((((test_id) << (((4 as i32)) as u32))) as u64)) | ((1 as u64)))) as u32);
    return _sde_dbg_cmn_read_test_point(mem_base, wr_addr, rd_addr, val);
}

// source line 952
unsafe extern "C" fn _sde_dbg_rsc_read_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut block_id: u32, mut test_id: u32) -> u32 {
    let mut val: u32 = ((((((((((test_id) & ((((15 as i32)) as u32)))) << (((1 as i32)) as u32))) as u64)) | ((1 as u64)))) as u32);
    return _sde_dbg_cmn_read_test_point(mem_base, wr_addr, rd_addr, val);
}

// source line 960
unsafe extern "C" fn _sde_dbg_lutdma_read_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut block_id: u32, mut test_id: u32) -> u32 {
    let mut val: u32 = (((((((1 as u64)) | (((((test_id) << (((1 as i32)) as u32))) as u64)))) & ((((65535 as i32)) as u64)))) as u32);
    return _sde_dbg_cmn_read_test_point(mem_base, wr_addr, rd_addr, val);
}

// source line 968
unsafe extern "C" fn _sde_dbg_dsi_read_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut block_id: u32, mut test_id: u32) -> u32 {
    let mut val: u32 = ((((((((((((block_id) & ((((3 as i32)) as u32)))) << (((12 as i32)) as u32))) | (((((test_id) & ((((63 as i32)) as u32)))) << (((4 as i32)) as u32))))) as u64)) | ((1 as u64)))) as u32);
    return _sde_dbg_cmn_read_test_point(mem_base, wr_addr, rd_addr, val);
}

// source line 976
unsafe extern "C" fn _sde_dbg_vbif_disable_block(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32) {
    let mut disable_addr: u32 = (((if ((wr_addr) == ((((532 as i32)) as u32))) { (540 as i32) } else { (532 as i32) })) as u32);
    writel_relaxed((0 as u32), (((((mem_base) as *mut u8).wrapping_offset((disable_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((1 as u64)) as u32), (((((mem_base) as *mut u8).wrapping_offset(((528 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 988
unsafe extern "C" fn _sde_dbg_vbif_read_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut block_id: u32, mut test_id: u32) -> u32 {
    writel_relaxed((((((1 as i32)) << ((block_id) as u32))) as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(test_id, ((((((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return readl_relaxed((((((mem_base) as *mut u8).wrapping_offset((rd_addr) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 997
unsafe extern "C" fn _sde_dbg_vbif_clear_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32) {
    writel_relaxed((0 as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((0 as u32), ((((((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1004
unsafe extern "C" fn _sde_dbg_sde_read_test_point_ver_c00(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut block_id: u32, mut test_id: u32) -> u32 {
    if ((test_id) > ((((7 as i32)) as u32))) {
        writel_relaxed(((((((((((((((test_id) >> (((3 as i32)) as u32))) << (((24 as i32)) as u32))) | (((block_id) << (((4 as i32)) as u32))))) | (((((test_id) & ((((7 as i32)) as u32)))) << (((1 as i32)) as u32))))) as u64)) | ((1 as u64)))) as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed(((((((((((block_id) << (((4 as i32)) as u32))) | (((test_id) << (((1 as i32)) as u32))))) as u64)) | ((1 as u64)))) as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if ((wr_addr) != ((((900 as i32)) as u32))) {
        writel_relaxed((((28673 as i32)) as u32), (((((mem_base) as *mut u8).wrapping_offset(((900 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return readl_relaxed((((((mem_base) as *mut u8).wrapping_offset((rd_addr) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 1020
unsafe extern "C" fn _sde_dbg_sde_read_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32, mut rd_addr: u32, mut block_id: u32, mut test_id: u32) -> u32 {
    if ((test_id) > ((((7 as i32)) as u32))) {
        writel_relaxed(((((((((((((((test_id) >> (((3 as i32)) as u32))) << (((24 as i32)) as u32))) | (((block_id) << (((4 as i32)) as u32))))) | (((((test_id) & ((((7 as i32)) as u32)))) << (((1 as i32)) as u32))))) as u64)) | ((1 as u64)))) as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed(((((((((((block_id) << (((4 as i32)) as u32))) | (((test_id) << (((1 as i32)) as u32))))) as u64)) | ((1 as u64)))) as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if ((wr_addr) != ((((840 as i32)) as u32))) {
        writel_relaxed((((28673 as i32)) as u32), (((((mem_base) as *mut u8).wrapping_offset(((840 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return readl_relaxed((((((mem_base) as *mut u8).wrapping_offset((rd_addr) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 1036
unsafe extern "C" fn _sde_dbg_sde_clear_test_point_ver_c00(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32) {
    writel_relaxed((0 as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if ((wr_addr) != ((((900 as i32)) as u32))) {
        writel_relaxed((0 as u32), (((((mem_base) as *mut u8).wrapping_offset(((900 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 1043
unsafe extern "C" fn _sde_dbg_sde_clear_test_point(mut mem_base: *mut core::ffi::c_void, mut wr_addr: u32) {
    writel_relaxed((0 as u32), (((((mem_base) as *mut u8).wrapping_offset((wr_addr) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if ((wr_addr) != ((((840 as i32)) as u32))) {
        writel_relaxed((0 as u32), (((((mem_base) as *mut u8).wrapping_offset(((840 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 1050
unsafe extern "C" fn _sde_dbg_dump_vbif_err_info(mut mem_base: *mut core::ffi::c_void) {
    let mut value: u32 = 0 as u32;
    let mut d0: u32 = 0 as u32;
    let mut d1: u32 = 0 as u32;
    let mut reg: u64 = 0 as u64;
    let mut reg1: u64 = 0 as u64;
    let mut reg2: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    value = readl_relaxed((((((mem_base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    writel_relaxed(((((((value) as u64)) | ((2 as u64)))) as u32), (((((mem_base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    reg = ((readl_relaxed((((((mem_base) as *mut u8).wrapping_offset(((516 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
    reg1 = ((readl_relaxed((((((mem_base) as *mut u8).wrapping_offset(((400 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
    reg2 = ((readl_relaxed((((((mem_base) as *mut u8).wrapping_offset(((404 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
    { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"xin halt:0x%lx, pnd err:0x%lx, src err:0x%lx\n\0".as_ptr()) as *const u8), reg, reg1, reg2);
 };
    { let __old = reg; let __nv = (__old >> (((16 as i32)) as u32)); reg = __nv; __nv };
    { let __old = reg; let __nv = (__old & ((!(((reg1) | (reg2)))))); reg = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((14 as i32)))) { break '__kf_loop_1; }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (reg))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (reg))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (reg))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                writel_relaxed(((i) as u32), (((((mem_base) as *mut u8).wrapping_offset(((416 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                {
                    {
                    }
                    core::arch::asm!("dsb st", options(nostack));
                }
                d0 = readl_relaxed((((((mem_base) as *mut u8).wrapping_offset(((416 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                d1 = readl_relaxed((((((mem_base) as *mut u8).wrapping_offset(((420 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"Client:%d, errinfo=0x%x, errinfo1=0x%x\n\0".as_ptr()) as *const u8), i, d0, d1);
 };
            }
            { let __old = reg; let __nv = (__old >> (((1 as i32)) as u32)); reg = __nv; __nv };
        }
    }
}

// source line 1086
unsafe extern "C" fn _is_dbg_bus_limited_valid(mut bus: *mut sde_dbg_sde_debug_bus, mut wr_addr: u32, mut block_id: u32, mut test_id: u32) -> bool {
    let mut entry: *mut sde_debug_bus_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_debug_bus_entry);
    let mut block_id_max: u32 = 0 as u32;
    let mut test_id_max: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (((!(!((*(bus)).limited_entries).is_null()))) || ((!((((*(bus)).cmn).limited_entries_size) != 0)))) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(bus)).cmn).limited_entries_size))) { break '__kf_loop_1; }
            entry = ((*(bus)).limited_entries).wrapping_offset((i) as isize);
            block_id_max = (((*(entry)).block_id).wrapping_add((*(entry)).block_id_max));
            test_id_max = (((*(entry)).test_id).wrapping_add((*(entry)).test_id_max));
            if ((((((wr_addr) == ((*(entry)).wr_addr))) && (((((block_id) >= ((*(entry)).block_id))) && (((block_id) < (block_id_max))))))) && (((((test_id) >= ((*(entry)).test_id))) && (((test_id) < (test_id_max)))))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1110
unsafe extern "C" fn _sde_dbg_dump_bus_entry(mut bus: *mut sde_dbg_sde_debug_bus, mut entries: *mut sde_debug_bus_entry, mut bus_size: u32, mut mem_base: *mut core::ffi::c_void, mut dump_addr: *mut u32, mut enable_mask: u32, mut hw_idx: u32) {
    let mut status: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut in_mem: bool = false;
    let mut in_log: bool = false;
    let mut in_dump: bool = false;
    let mut in_log_limited: bool = false;
    let mut entry: *mut sde_debug_bus_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_debug_bus_entry);
    let mut test_id: u32 = 0 as u32;
    let mut block_id: u32 = 0 as u32;
    let mut wr_addr: u32 = 0 as u32;
    if (((!(((*(bus)).read_tp).is_some()))) || ((!(((*(bus)).clear_tp).is_some())))) {
        return;
    }
    in_mem = (((enable_mask) & ((((2 as i32)) as u32)))) != 0;
    in_log = (((enable_mask) & ((((1 as i32)) as u32)))) != 0;
    in_log_limited = (((enable_mask) & ((((4 as i32)) as u32)))) != 0;
    in_dump = (((enable_mask) & ((((8 as i32)) as u32)))) != 0;
    {
        k = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((((k) as u32)) < (bus_size))) { break '__kf_loop_1; }
            entry = (entries).wrapping_offset((k) as isize);
            if ((*(bus)).disable_block).is_some() {
                (((*(bus)).disable_block).unwrap_unchecked())(mem_base, (*(entry)).wr_addr);
            }
            {
                i = (((*(entry)).block_id) as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((((*(entry)).block_id).wrapping_add((*(entry)).block_id_max))))) { break '__kf_loop_2; }
                    {
                        j = (((*(entry)).test_id) as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((((*(entry)).test_id).wrapping_add((*(entry)).test_id_max))))) { break '__kf_loop_3; }
                            status = (((*(bus)).read_tp).unwrap_unchecked())(mem_base, (*(entry)).wr_addr, (*(entry)).rd_addr, ((i) as u32), ((j) as u32));
                            wr_addr = (*(entry)).wr_addr;
                            block_id = ((i) as u32);
                            test_id = ((j) as u32);
                            if (!((strcmp(((((*(bus)).cmn).name) as *const u8), ((b"vbif_rt\0".as_ptr()) as *const u8))) != 0)) {
                                block_id = (((((1 as i32)) << ((block_id) as u32))) as u32);
                            } else {
                                if (((!((strcmp(((((*(bus)).cmn).name) as *const u8), ((b"dsi\0".as_ptr()) as *const u8))) != 0))) && (((((hw_idx) as u64)) < ((2 as u64))))) {
                                    wr_addr = (((*(entry)).wr_addr).wrapping_add((*((((&raw mut (dsi_block_offset))) as *mut u32)).wrapping_offset((hw_idx) as isize))));
                                }
                            }
                            if (((!(((*(entry)).analyzer).is_some()))) && ((((((in_log) as i32)) != 0) || ((((((in_log_limited) as i32)) != 0) && ((((_is_dbg_bus_limited_valid(bus, (*(entry)).wr_addr, block_id, test_id)) as i32)) != 0)))))) {
                                { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"0x%08x| %08x %08x %08x %08x\n\0".as_ptr()) as *const u8), (0 as i32), wr_addr, block_id, test_id, status);
 };
                            }
                            if ((*(entry)).analyzer).is_some() {
                                (((*(entry)).analyzer).unwrap_unchecked())(wr_addr, ((i) as u32), ((j) as u32), status);
                                continue '__kf_loop_3;
                            }
                            if ((((!(dump_addr).is_null()) && ((((((in_mem) as i32)) != 0) || ((((in_dump) as i32)) != 0))))) && ((!((sde_dbg_base).coredump_reading)))) {
                                (*({ let __old = dump_addr; let __nv = (__old).wrapping_offset(1); dump_addr = __nv; __old })) = wr_addr;
                                (*({ let __old = dump_addr; let __nv = (__old).wrapping_offset(1); dump_addr = __nv; __old })) = block_id;
                                (*({ let __old = dump_addr; let __nv = (__old).wrapping_offset(1); dump_addr = __nv; __old })) = test_id;
                                (*({ let __old = dump_addr; let __nv = (__old).wrapping_offset(1); dump_addr = __nv; __old })) = status;
                            }
                            if ((((!(dump_addr).is_null()) && ((((in_dump) as i32)) != 0))) && (((((sde_dbg_base).coredump_reading) as i32)) != 0)) {
                                drm_printf((sde_dbg_base).sde_dbg_printer, ((b"0x%08x| %08x %08x %08x %08x\n\0".as_ptr()) as *const u8), (0 as i32), (*(dump_addr)), (*((dump_addr).wrapping_offset(((1 as i32)) as isize))), (*((dump_addr).wrapping_offset(((2 as i32)) as isize))), (*((dump_addr).wrapping_offset(((3 as i32)) as isize))));
                                { let __old = dump_addr; let __nv = __old.wrapping_offset(((4 as i32)) as isize); dump_addr = __nv; __nv };
                            }
                        }
                    }
                }
            }
            (((*(bus)).clear_tp).unwrap_unchecked())(mem_base, (*(entry)).wr_addr);
        }
    }
}

// source line 1182
unsafe extern "C" fn _sde_dbg_dump_sde_dbg_bus(mut bus: *mut sde_dbg_sde_debug_bus, mut enable_mask: u32) {
    let mut in_mem: bool = false;
    let mut in_dump: bool = false;
    let mut in_log: bool = false;
    let mut dump_mem: *mut *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u32);
    let mut dump_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut list_size: i32 = (0 as i32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut reg_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut entries: *mut sde_debug_bus_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_debug_bus_entry);
    let mut bus_size: u32 = 0 as u32;
    let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    reg_base = _sde_dump_get_blk_addr(((((*(bus)).cmn).name) as *const u8));
    if (((!(!(reg_base).is_null()))) || ((!(!((*(reg_base)).base).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] unable to find mem_base for %s\n\0".as_ptr()) as *const u8), ((b"_sde_dbg_dump_sde_dbg_bus\0".as_ptr()) as *const u8), (1196 as i32), ((*(bus)).cmn).name) };
        return;
    }
    in_mem = (((enable_mask) & ((((2 as i32)) as u32)))) != 0;
    in_dump = (((enable_mask) & ((((8 as i32)) as u32)))) != 0;
    in_log = (((enable_mask) & ((((5 as i32)) as u32)))) != 0;
    mem_base = (*(reg_base)).base;
    if (!((strcmp(((((*(bus)).cmn).name) as *const u8), ((b"sde\0".as_ptr()) as *const u8))) != 0)) {
        { let __old = mem_base; let __nv = (((__old) as *mut u8).wrapping_offset(((*(bus)).top_blk_off) as isize) as *mut core::ffi::c_void); mem_base = __nv; __nv };
    }
    if (!((strcmp(((((*(bus)).cmn).name) as *const u8), ((b"vbif_rt\0".as_ptr()) as *const u8))) != 0)) {
        _sde_dbg_dump_vbif_err_info(mem_base);
    }
    entries = (*(bus)).entries;
    bus_size = ((*(bus)).cmn).entries_size;
    dump_mem = (((&raw mut ((*(bus)).cmn).dumped_content)) as *mut *mut u32);
    if (((((!(!(dump_mem).is_null()))) || ((!(!(entries).is_null()))))) || ((!((bus_size) != 0)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (bus_size))) { break '__kf_loop_1; }
            { let __old = list_size; let __nv = __old.wrapping_add(((((((*(entries).wrapping_offset((i) as isize))).block_id_max).wrapping_mul(((*(entries).wrapping_offset((i) as isize))).test_id_max))) as i32)); list_size = __nv; __nv };
        }
    }
    { let __old = list_size; let __nv = __old.wrapping_mul((((16 as u64)) as i32)); list_size = __nv; __nv };
    snprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"%s-debugbus\0".as_ptr()) as *const u8), ((*(bus)).cmn).name);
    if in_log {
        { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"======== %s %s dump =========\n\0".as_ptr()) as *const u8), ((b"start\0".as_ptr()) as *mut u8), (((&raw mut (name))) as *mut u8));
 };
    }
    if (((((((in_mem) as i32)) != 0) || ((((in_dump) as i32)) != 0))) && ((!(!((*(dump_mem))).is_null())))) {
        (*(dump_mem)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((list_size) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((list_size) as u64));
}
_res } }) as *mut u32);
        ((*(bus)).cmn).content_size = (({ let __a: u64 = ((list_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    dump_addr = (*(dump_mem));
    if in_log {
        { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s: start_addr:0x%pK len:0x%zx offset=0x%x\n\0".as_ptr()) as *const u8), ((*(bus)).cmn).name, dump_addr, ((list_size) as u64), (0 as i32));
 };
    }
    _sde_dbg_dump_bus_entry(bus, entries, bus_size, mem_base, dump_addr, enable_mask, (0 as u32));
}

// source line 1236
unsafe extern "C" fn _sde_dbg_dump_dsi_dbg_bus(mut bus: *mut sde_dbg_sde_debug_bus, mut enable_mask: u32) {
    let mut ctl_entry: *mut sde_dbg_dsi_ctrl_list_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_dsi_ctrl_list_entry);
    let mut list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut list_size: i32 = (0 as i32);
    let mut in_mem: bool = false;
    let mut in_dump: bool = false;
    let mut in_log: bool = false;
    let mut i: u32 = 0 as u32;
    let mut dsi_count: u32 = (0 as u32);
    let mut dump_mem: *mut *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u32);
    let mut dump_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut entries: *mut sde_debug_bus_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_debug_bus_entry);
    let mut bus_size: u32 = 0 as u32;
    let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    entries = (*(bus)).entries;
    bus_size = ((*(bus)).cmn).entries_size;
    dump_mem = (((&raw mut ((*(bus)).cmn).dumped_content)) as *mut *mut u32);
    if (((((((!(!(dump_mem).is_null()))) || ((!(!(entries).is_null()))))) || ((!((bus_size) != 0))))) || ((list_empty((((((&raw mut (sde_dbg_dsi_list))) as *mut list_head)) as *const list_head))) != 0)) {
        return;
    }
    in_mem = (((enable_mask) & ((((2 as i32)) as u32)))) != 0;
    in_dump = (((enable_mask) & ((((8 as i32)) as u32)))) != 0;
    in_log = (((enable_mask) & ((((5 as i32)) as u32)))) != 0;
    {
        list = (*((((&raw mut (sde_dbg_dsi_list))) as *mut list_head))).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(list)).next; list = __v; __v }; }
            if !((!((list_is_head(((list) as *const list_head), (((((&raw mut (sde_dbg_dsi_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = dsi_count; let __nv = (__old).wrapping_add(1); dsi_count = __nv; __old };
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bus_size))) { break '__kf_loop_2; }
            { let __old = list_size; let __nv = __old.wrapping_add(((((((*(entries).wrapping_offset((i) as isize))).block_id_max).wrapping_mul(((*(entries).wrapping_offset((i) as isize))).test_id_max))) as i32)); list_size = __nv; __nv };
        }
    }
    { let __old = list_size; let __nv = __old.wrapping_mul((((((16 as u64)).wrapping_mul(((dsi_count) as u64)))) as i32)); list_size = __nv; __nv };
    snprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"%s-debugbus\0".as_ptr()) as *const u8), ((*(bus)).cmn).name);
    if in_log {
        { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"======== %s %s dump =========\n\0".as_ptr()) as *const u8), ((b"start\0".as_ptr()) as *mut u8), (((&raw mut (name))) as *mut u8));
 };
    }
    mutex_lock((((&raw mut (sde_dbg_dsi_mutex))) as *mut mutex));
    if (((((((in_mem) as i32)) != 0) || ((((in_dump) as i32)) != 0))) && ((!(!((*(dump_mem))).is_null())))) {
        (*(dump_mem)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((list_size) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((list_size) as u64));
}
_res } }) as *mut u32);
        ((*(bus)).cmn).content_size = (({ let __a: u64 = ((list_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    dump_addr = (*(dump_mem));
    i = (0 as u32);
    {
        ctl_entry = { {
}
((((((((*((((&raw mut (sde_dbg_dsi_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_dsi_ctrl_list_entry) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut sde_dbg_dsi_ctrl_list_entry = { {
}
(((((((((*(ctl_entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_dsi_ctrl_list_entry) }; ctl_entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctl_entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_dbg_dsi_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if in_log {
                { {
}
_dev_err((((sde_dbg_base).dev) as *const device), ((b"%s: start_addr:0x%pK len:0x%zx offset=0x%x\n\0".as_ptr()) as *const u8), (*(ctl_entry)).name, dump_addr, { let __a: u64 = ((list_size) as u64); let __b: u64 = ((dsi_count) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (0 as i32));
 };
            }
            _sde_dbg_dump_bus_entry(bus, entries, bus_size, (*(ctl_entry)).base, dump_addr, enable_mask, i);
            if !(dump_addr).is_null() {
                { let __old = dump_addr; let __nv = __old.wrapping_offset(({ let __a: u64 = ((list_size) as u64); let __b: u64 = (((4u64)).wrapping_mul(((dsi_count) as u64))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); dump_addr = __nv; __nv };
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    mutex_unlock((((&raw mut (sde_dbg_dsi_mutex))) as *mut mutex));
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_dump_all(mut evtlog: *mut sde_dbg_evtlog) {
    let mut buf: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut update_last_entry: bool = ((1 as i32)) != 0;
    let mut in_log: u32 = 0 as u32;
    let mut in_mem: u32 = 0 as u32;
    let mut in_dump: u32 = 0 as u32;
    let mut dump_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    if (!(!(evtlog).is_null())) {
        return;
    }
    in_log = (((*(evtlog)).dump_mode) & ((((5 as i32)) as u32)));
    in_mem = (((*(evtlog)).dump_mode) & ((((2 as i32)) as u32)));
    in_dump = (((*(evtlog)).dump_mode) & ((((8 as i32)) as u32)));
    if (!(!((*(evtlog)).dumped_evtlog).is_null())) {
        (*(evtlog)).dumped_evtlog = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((4194304 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((4194304 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u8);
        if (!(!((*(evtlog)).dumped_evtlog).is_null())) {
            return;
        }
        (*(evtlog)).log_size = (((8192 as i32)) as u32);
    }
    dump_addr = (*(evtlog)).dumped_evtlog;
    if (((((((in_mem) != 0) || ((in_dump) != 0))) && (!(dump_addr).is_null()))) && ((!((sde_dbg_base).coredump_reading)))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(evtlog)).log_size))) { break '__kf_loop_1; }
                if (!((sde_evtlog_dump_to_buffer(evtlog, dump_addr, (((512 as i32)) as i64), update_last_entry, ((1 as i32)) != 0)) != 0)) {
                    break '__kf_loop_1;
                }
                { let __old = dump_addr; let __nv = __old.wrapping_offset(((512 as i32)) as isize); dump_addr = __nv; __nv };
                update_last_entry = ((0 as i32)) != 0;
            }
        }
    }
    if (((((in_dump) != 0) && (!(dump_addr).is_null()))) && (((((sde_dbg_base).coredump_reading) as i32)) != 0)) {
        drm_printf((sde_dbg_base).sde_dbg_printer, ((b"===================evtlog================\n\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(evtlog)).log_size))) { break '__kf_loop_2; }
                drm_printf((sde_dbg_base).sde_dbg_printer, ((b"%s\0".as_ptr()) as *const u8), dump_addr);
                { let __old = dump_addr; let __nv = __old.wrapping_offset(((512 as i32)) as isize); dump_addr = __nv; __nv };
            }
        }
        drm_printf((sde_dbg_base).sde_dbg_printer, ((b"\n\0".as_ptr()) as *const u8));
    }
    if (in_log) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(evtlog)).log_size))) { break '__kf_loop_3; }
                if (!((sde_evtlog_dump_to_buffer(evtlog, (((&raw mut (buf))) as *mut u8), (((512 as i32)) as i64), update_last_entry, ((0 as i32)) != 0)) != 0)) {
                    break '__kf_loop_3;
                }
                { {
}
_printk(((b"\x016[drm:%s:%d] %s\n\0".as_ptr()) as *const u8), ((b"sde_evtlog_dump_all\0".as_ptr()) as *const u8), (1342 as i32), (((&raw mut (buf))) as *mut u8)) };
                update_last_entry = ((0 as i32)) != 0;
            }
        }
    }
}

// source line 1356
unsafe extern "C" fn _sde_dump_array(mut do_panic: bool, mut name: *const u8, mut dump_secure: bool, mut dump_blk_mask: u64) {
    let mut rc: i32 = 0 as i32;
    let mut start: i64 = 0 as i64;
    let mut end: i64 = 0 as i64;
    let mut reg_dump_size: u32 = 0 as u32;
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut skip_power: bool = false;
    let mut coredump_reading: bool = false;
    let mut in_dump: u32 = 0 as u32;
    mutex_lock((((&raw mut (*(dbg_base)).mutex)) as *mut mutex));
    reg_dump_size = _sde_dbg_get_reg_dump_size();
    if (!(!((*(dbg_base)).reg_dump_base).is_null())) {
        (*(dbg_base)).reg_dump_base = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((reg_dump_size) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((reg_dump_size) as u64));
}
_res } };
    }
    (*(dbg_base)).reg_dump_addr = (*(dbg_base)).reg_dump_base;
    skip_power = (((*(dbg_base)).dump_mode) == ((((2 as i32)) as u32)));
    if sde_evtlog_is_enabled((*(dbg_base)).evtlog, ((((-1i128) as i32)) as u32)) {
        sde_evtlog_dump_all((*(dbg_base)).evtlog);
    }
    if (!(skip_power)) {
        rc = pm_runtime_resume_and_get((*(dbg_base)).dev);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_dump_array\0".as_ptr()) as *const u8), (1386 as i32), rc) };
            return;
        }
    }
    in_dump = (((*(dbg_base)).dump_option) & ((((8 as i32)) as u32)));
    coredump_reading = (sde_dbg_base).coredump_reading;
    start = ktime_get();
    _sde_dump_reg_mask(dump_blk_mask, dump_secure);
    end = ktime_get();
    { {
}
_dev_info((((*(dbg_base)).dev) as *const device), ((b"ctx:%d, reg-dump logging time start_us:%llu, end_us:%llu , duration_us:%llu\n\0".as_ptr()) as *const u8), (*(dbg_base)).dump_mode, ktime_to_us(start), ktime_to_us(end), ktime_us_delta(end, start));
 };
    start = ktime_get();
    if (((in_dump) != 0) && ((((coredump_reading) as i32)) != 0)) {
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"[dbgbus_%s]\n\0".as_ptr()) as *const u8), ((b"sde\0".as_ptr()) as *mut u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
    }
    if (((dump_blk_mask) & ((4096 as u64)))) != 0 {
        _sde_dbg_dump_sde_dbg_bus((((&raw mut (*(dbg_base)).dbgbus_sde)) as *mut sde_dbg_sde_debug_bus), (*(dbg_base)).dump_option);
    }
    if (((in_dump) != 0) && ((((coredump_reading) as i32)) != 0)) {
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"[dbgbus_%s]\n\0".as_ptr()) as *const u8), ((b"lutdma\0".as_ptr()) as *mut u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
    }
    if (((dump_blk_mask) & ((16384 as u64)))) != 0 {
        _sde_dbg_dump_sde_dbg_bus((((&raw mut (*(dbg_base)).dbgbus_lutdma)) as *mut sde_dbg_sde_debug_bus), (*(dbg_base)).dump_option);
    }
    if (((in_dump) != 0) && ((((coredump_reading) as i32)) != 0)) {
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"[dbgbus_%s]\n\0".as_ptr()) as *const u8), ((b"rsc\0".as_ptr()) as *mut u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
    }
    if (((dump_blk_mask) & ((8192 as u64)))) != 0 {
        _sde_dbg_dump_sde_dbg_bus((((&raw mut (*(dbg_base)).dbgbus_rsc)) as *mut sde_dbg_sde_debug_bus), (*(dbg_base)).dump_option);
    }
    if (((in_dump) != 0) && ((((coredump_reading) as i32)) != 0)) {
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"[dbgbus_%s]\n\0".as_ptr()) as *const u8), ((b"vbif_rt\0".as_ptr()) as *mut u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
    }
    if (((dump_blk_mask) & ((32768 as u64)))) != 0 {
        _sde_dbg_dump_sde_dbg_bus((((&raw mut (*(dbg_base)).dbgbus_vbif_rt)) as *mut sde_dbg_sde_debug_bus), (*(dbg_base)).dump_option);
    }
    if (((in_dump) != 0) && ((((coredump_reading) as i32)) != 0)) {
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"[dbgbus_%s]\n\0".as_ptr()) as *const u8), ((b"dsi\0".as_ptr()) as *mut u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
    }
    if (((dump_blk_mask) & ((65536 as u64)))) != 0 {
        _sde_dbg_dump_dsi_dbg_bus((((&raw mut (*(dbg_base)).dbgbus_dsi)) as *mut sde_dbg_sde_debug_bus), (*(dbg_base)).dump_option);
    }
    if (((in_dump) != 0) && ((((coredump_reading) as i32)) != 0)) {
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"[dbgbus_%s]\n\0".as_ptr()) as *const u8), ((b"dp\0".as_ptr()) as *mut u8));
        drm_printf((*(dbg_base)).sde_dbg_printer, ((b"---------------------------------\n\0".as_ptr()) as *const u8));
    }
    if (((dump_blk_mask) & ((33554432 as u64)))) != 0 {
        _sde_dbg_dump_sde_dbg_bus((((&raw mut (*(dbg_base)).dbgbus_dp)) as *mut sde_dbg_sde_debug_bus), (*(dbg_base)).dump_option);
    }
    end = ktime_get();
    { {
}
_dev_info((((*(dbg_base)).dev) as *const device), ((b"debug-bus logging time start_us:%llu, end_us:%llu , duration_us:%llu\n\0".as_ptr()) as *const u8), ktime_to_us(start), ktime_to_us(end), ktime_us_delta(end, start));
 };
    if (!(skip_power)) {
        pm_runtime_put_sync((*(dbg_base)).dev);
    }
    if (((((((do_panic) as i32)) != 0) && (((*(dbg_base)).panic_on_err) != 0))) && ((!((in_dump) != 0)))) {
        panic(name);
    }
    mutex_unlock((((&raw mut (*(dbg_base)).mutex)) as *mut mutex));
}

// source line 1450
unsafe extern "C" fn sde_devcoredump_drm_read(mut buffer: *mut u8, mut size: u64) -> i64 {
    let mut iter: drm_print_iterator = core::mem::zeroed::<drm_print_iterator>();
    let mut p: drm_printer = core::mem::zeroed::<drm_printer>();
    (iter).data = ((buffer) as *mut core::ffi::c_void);
    (iter).start = (0 as i64);
    (iter).remain = ((size) as i64);
    p = drm_coredump_printer((((&raw mut (iter))) as *mut drm_print_iterator));
    drm_printf((((&raw mut (p))) as *mut drm_printer), ((b"---\n\0".as_ptr()) as *const u8));
    drm_printf((((&raw mut (p))) as *mut drm_printer), ((b"module: msm_drm\n\0".as_ptr()) as *const u8));
    drm_printf((((&raw mut (p))) as *mut drm_printer), ((b"sde devcoredump\n\0".as_ptr()) as *const u8));
    (sde_dbg_base).sde_dbg_printer = (((&raw mut (p))) as *mut drm_printer);
    (sde_dbg_base).coredump_reading = ((1 as i32)) != 0;
    _sde_dump_array(((0 as i32)) != 0, ((b"devcoredump\0".as_ptr()) as *const u8), (sde_dbg_base).dump_secure, (sde_dbg_base).dump_blk_mask);
    return ((((size).wrapping_sub((((iter).remain) as u64)))) as i64);
}

// source line 1473
unsafe extern "C" fn sde_devcoredump_read(mut buffer: *mut u8, mut offset: i64, mut count: u64, mut data: *mut core::ffi::c_void, mut datalen: u64) -> i64 {
    static mut read_size: u32 = 0 as u32;
    if (!(!((sde_dbg_base).read_buf).is_null())) {
        (sde_dbg_base).read_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((2883584 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((2883584 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut u8);
        if (!(!((sde_dbg_base).read_buf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        (sde_dbg_base).is_dumped = ((0 as i32)) != 0;
    }
    if (!((sde_dbg_base).is_dumped)) {
        read_size = ((sde_devcoredump_drm_read((sde_dbg_base).read_buf, (((2883584 as i32)) as u64))) as u32);
        (sde_dbg_base).is_dumped = ((1 as i32)) != 0;
    }
    if ((((read_size) as i64)) > (offset)) {
        memcpy(((buffer) as *mut core::ffi::c_void), ((((sde_dbg_base).read_buf).wrapping_offset((offset) as isize)) as *const core::ffi::c_void), { let mut __UNIQUE_ID_x__719: u64 = count;
let mut __UNIQUE_ID_y__720: u64 = ((((((read_size) as i64)).wrapping_sub(offset))) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) });
    } else {
        return (0 as i64);
    }
    return (({ let mut __UNIQUE_ID_x__722: u64 = count;
let mut __UNIQUE_ID_y__723: u64 = ((((((read_size) as i64)).wrapping_sub(offset))) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__722) < (__UNIQUE_ID_y__723)) { __UNIQUE_ID_x__722 } else { __UNIQUE_ID_y__723 }) }) as i64);
}

// source line 1500
unsafe extern "C" fn sde_devcoredump_free(mut data: *mut core::ffi::c_void) {
    if !((*((sde_dbg_base).evtlog)).dumped_evtlog).is_null() {
        kvfree((((*((sde_dbg_base).evtlog)).dumped_evtlog) as *const core::ffi::c_void));
        (*((sde_dbg_base).evtlog)).dumped_evtlog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((sde_dbg_base).read_buf).is_null() {
        kvfree((((sde_dbg_base).read_buf) as *const core::ffi::c_void));
        (sde_dbg_base).read_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    (sde_dbg_base).coredump_reading = ((0 as i32)) != 0;
    (sde_dbg_base).coredump_pending = ((0 as i32)) != 0;
}

// source line 1516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_update_dump_mode(mut enable_coredump: bool) {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut new_mode: u32 = (((2 as i32)) as u32);
    if enable_coredump {
        new_mode = (((8 as i32)) as u32);
    }
    (*(dbg_base)).dump_option = new_mode;
    (*((*(dbg_base)).evtlog)).dump_mode = new_mode;
}

// source line 1536
unsafe extern "C" fn _sde_dump_work(mut work: *mut work_struct) {
    _sde_dump_array((sde_dbg_base).work_panic, ((b"evtlog_workitem\0".as_ptr()) as *const u8), (sde_dbg_base).dump_secure, (sde_dbg_base).dump_blk_mask);
    if ((((sde_dbg_base).dump_option) & ((((8 as i32)) as u32)))) != 0 {
        dev_coredumpm((sde_dbg_base).dev, (((&raw mut (__this_module))) as *mut module), (((((&raw mut (sde_dbg_base))) as *mut sde_dbg_base)) as *mut core::ffi::c_void), (0 as u64), (3264 as u32), Some(sde_devcoredump_read), Some(sde_devcoredump_free));
        (sde_dbg_base).coredump_pending = ((1 as i32)) != 0;
    }
}

// source line 1550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_dump(mut dump_mode: u32, mut name: *const u8, mut dump_blk_mask: u64, mut __kforge_va: ...) {
    let mut i: i32 = (0 as i32);
    let mut do_panic: bool = ((0 as i32)) != 0;
    let mut dump_secure: bool = ((0 as i32)) != 0;
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(sde_evtlog_is_enabled((sde_dbg_base).evtlog, ((((-1i128) as i32)) as u32)))) {
        return;
    }
    if ((((((dump_mode) == ((((1 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((&raw mut (*((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((((sde_dbg_base).coredump_pending) as i32)) != 0)) {
        (0 as i32);
        return;
    }
    (sde_dbg_base).dump_mode = dump_mode;
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    '__kf_loop_1: while !({ let __v: *mut u8 = { let __ap_ptr = ((&raw mut (args))) as *mut u8; if core::mem::size_of::<core::ffi::VaList<'_>>() == core::mem::size_of::<*mut u8>() { let mut __vl: core::ffi::VaList<'_> = core::mem::transmute_copy(&__ap_ptr); __vl.arg::<*mut u8>() } else { let __vl: &mut core::ffi::VaList<'_> = &mut *(__ap_ptr as *mut core::ffi::VaList<'_>); __vl.arg::<*mut u8>() } }; str = __v; __v }).is_null() {
        if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) >= ((15 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] could not parse all dump arguments\n\0".as_ptr()) as *const u8), ((b"sde_dbg_dump\0".as_ptr()) as *const u8), (1577 as i32)) };
            break '__kf_loop_1;
        }
        if (!((strcmp(((str) as *const u8), ((b"panic\0".as_ptr()) as *const u8))) != 0)) {
            do_panic = ((1 as i32)) != 0;
        } else {
            if (!((strcmp(((str) as *const u8), ((b"secure\0".as_ptr()) as *const u8))) != 0)) {
                dump_secure = ((1 as i32)) != 0;
            }
        }
    }
    ();
    if ((dump_mode) == ((((1 as i32)) as u32))) {
        (sde_dbg_base).work_panic = do_panic;
        (sde_dbg_base).dump_blk_mask = dump_blk_mask;
        schedule_work((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct));
    } else {
        _sde_dump_array(do_panic, name, dump_secure, dump_blk_mask);
        if ((((sde_dbg_base).dump_option) & ((((8 as i32)) as u32)))) != 0 {
            dev_coredumpm((sde_dbg_base).dev, (((&raw mut (__this_module))) as *mut module), (((((&raw mut (sde_dbg_base))) as *mut sde_dbg_base)) as *mut core::ffi::c_void), (0 as u64), (3264 as u32), Some(sde_devcoredump_read), Some(sde_devcoredump_free));
            (sde_dbg_base).coredump_pending = ((1 as i32)) != 0;
        }
    }
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_ctrl(mut name: *const u8, mut __kforge_va: ...) {
    let mut i: i32 = (0 as i32);
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut blk_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(((sde_dbg_base).debugfs_ctrl) != 0)) {
        return;
    }
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    '__kf_loop_1: while !({ let __v: *mut u8 = { let __ap_ptr = ((&raw mut (args))) as *mut u8; if core::mem::size_of::<core::ffi::VaList<'_>>() == core::mem::size_of::<*mut u8>() { let mut __vl: core::ffi::VaList<'_> = core::mem::transmute_copy(&__ap_ptr); __vl.arg::<*mut u8>() } else { let __vl: &mut core::ffi::VaList<'_> = &mut *(__ap_ptr as *mut core::ffi::VaList<'_>); __vl.arg::<*mut u8>() } }; blk_name = __v; __v }).is_null() {
        if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) >= ((15 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] could not parse all dbg arguments\n\0".as_ptr()) as *const u8), ((b"sde_dbg_ctrl\0".as_ptr()) as *const u8), (1620 as i32)) };
            break '__kf_loop_1;
        }
        if IS_ERR_OR_NULL(((blk_name) as *const core::ffi::c_void)) {
            break '__kf_loop_1;
        }
        if (((!((strcmp(((blk_name) as *const u8), ((b"stop_ftrace\0".as_ptr()) as *const u8))) != 0))) && (((((((sde_dbg_base).debugfs_ctrl) as u64)) & ((1 as u64)))) != 0)) {
            (0 as i32);
            tracing_off();
        }
        if (((!((strcmp(((blk_name) as *const u8), ((b"panic_underrun\0".as_ptr()) as *const u8))) != 0))) && (((((((sde_dbg_base).debugfs_ctrl) as u64)) & ((2 as u64)))) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] panic underrun\n\0".as_ptr()) as *const u8), ((b"sde_dbg_ctrl\0".as_ptr()) as *const u8), (1635 as i32)) };
            sde_dbg_dump((((1 as i32)) as u32), ((b"sde_dbg_ctrl\0".as_ptr()) as *const u8), (((16777215 as i32)) as u64), ((b"panic\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        if (((!((strcmp(((blk_name) as *const u8), ((b"reset_hw_panic\0".as_ptr()) as *const u8))) != 0))) && (((((((sde_dbg_base).debugfs_ctrl) as u64)) & ((4 as u64)))) != 0)) {
            (0 as i32);
            panic(((b"reset_hw\0".as_ptr()) as *const u8));
        }
    }
    ();
}

// source line 1655
unsafe extern "C" fn sde_dbg_debugfs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    if (((!(!(inode).is_null()))) || ((!(!(file).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(file)).f_mode)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((28 as u32))))); *__lp = __nv; __nv };
    (*(file)).private_data = (*(inode)).i_private;
    mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    (sde_dbg_base).cur_evt_index = (0 as u32);
    (*((sde_dbg_base).evtlog)).first = ((((atomic_add_return((0 as i32), (((&raw mut (*((sde_dbg_base).evtlog)).curr)) as *mut atomic_t))) as u32)).wrapping_add((((1 as i32)) as u32)));
    atomic_set((((&raw mut (*((sde_dbg_base).evtlog)).last)) as *mut atomic_t), (((((*((sde_dbg_base).evtlog)).first).wrapping_add((((8192 as i32)) as u32)))) as i32));
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 1677
unsafe extern "C" fn sde_dbg_reg_base_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut base_name: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut reg_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    if (((!(!(inode).is_null()))) || ((!(!(file).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (base_name))) as *mut u8), (64u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut ((*(((*(file)).f_path).dentry)).d_shortname).string)) as *mut u8));
    (*((((&raw mut (base_name))) as *mut u8)).wrapping_offset((((strlen((((((&raw mut ((*(((*(file)).f_path).dentry)).d_shortname).string)) as *mut u8)) as *const u8))).wrapping_sub((((4 as i32)) as u64)))) as isize)) = (0 as u8);
    reg_base = _sde_dump_get_blk_addr((((((&raw mut (base_name))) as *mut u8)) as *const u8));
    if (!(!(reg_base).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] error: unable to locate base %s\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_base_open\0".as_ptr()) as *const u8), (1692 as i32), (((&raw mut (base_name))) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(file)).f_mode)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((28 as u32))))); *__lp = __nv; __nv };
    (*(file)).private_data = ((reg_base) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1709
unsafe extern "C" fn sde_evtlog_dump_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut len: i64 = (0 as i64);
    let mut evtlog_buf: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    if (((!(!(buff).is_null()))) || ((!(!(ppos).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    len = sde_evtlog_dump_to_buffer((sde_dbg_base).evtlog, (((&raw mut (evtlog_buf))) as *mut u8), (((512 as i32)) as i64), (!(((sde_dbg_base).cur_evt_index) != 0)), ((1 as i32)) != 0);
    { let __lp = ((&raw mut (sde_dbg_base).cur_evt_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    if ((((len) < ((0 as i64)))) || (((((len) as u64)) > (count)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] len is more than user buffer size\n\0".as_ptr()) as *const u8), ((b"sde_evtlog_dump_read\0".as_ptr()) as *const u8), (1726 as i32)) };
        return (0 as i64);
    }
    if (copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (evtlog_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    return len;
}

// source line 1744
unsafe extern "C" fn sde_evtlog_dump_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    _sde_dump_array(((sde_dbg_base).panic_on_err) != 0, ((b"dump_debugfs\0".as_ptr()) as *const u8), ((0 as i32)) != 0, (sde_dbg_base).dump_blk_mask);
    return ((count) as i64);
}

// source line 1766
unsafe extern "C" fn sde_dbg_ctrl_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut len: i64 = (0 as i64);
    let mut buf: [u8; 24] = { let mut __init: [u8; 24] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buff).is_null()))) || ((!(!(ppos).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = ((snprintf((((&raw mut (buf))) as *mut u8), (24u64), ((b"0x%x\n\0".as_ptr()) as *const u8), (sde_dbg_base).debugfs_ctrl)) as i64);
    (0 as i32);
    if ((((len) < ((0 as i64)))) || (((((len) as u64)) >= ((24u64))))) {
        return (0 as i64);
    }
    if ((((count) < ((24u64)))) || ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] error copying the buffer! count:0x%zx\n\0".as_ptr()) as *const u8), ((b"sde_dbg_ctrl_read\0".as_ptr()) as *const u8), (1786 as i32), count) };
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    return len;
}

// source line 1801
unsafe extern "C" fn sde_dbg_ctrl_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dbg_ctrl: u32 = (0 as u32);
    let mut buf: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    if (!(!(file).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] DbgDbg: %s: error no file --\n\0".as_ptr()) as *const u8), ((b"sde_dbg_ctrl_write\0".as_ptr()) as *const u8), (1808 as i32), ((b"sde_dbg_ctrl_write\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((count) >= ((24u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    if (kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (dbg_ctrl))) as *mut u32))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] %s: error in the number of bytes\n\0".as_ptr()) as *const u8), ((b"sde_dbg_ctrl_write\0".as_ptr()) as *const u8), (1822 as i32), ((b"sde_dbg_ctrl_write\0".as_ptr()) as *const u8)) };
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (0 as i32);
    (sde_dbg_base).debugfs_ctrl = dbg_ctrl;
    return ((count) as i64);
}

// source line 1838
unsafe extern "C" fn sde_recovery_regdump_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    if (((!(!(inode).is_null()))) || ((!(!(file).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(file)).f_mode)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((28 as u32))))); *__lp = __nv; __nv };
    (*(file)).private_data = (*(inode)).i_private;
    ((sde_dbg_base).regbuf).rpos = (0 as i32);
    ((sde_dbg_base).regbuf).cur_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    ((sde_dbg_base).regbuf).dump_done = (0 as i32);
    return (0 as i32);
}

// source line 1855
unsafe extern "C" fn _sde_dbg_dump_reg_rows(mut reg_start: u32, mut start: *mut core::ffi::c_void, mut count: i32, mut buf: *mut u8, mut buflen: i32) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut reg_offset: u32 = (0 as u32);
    let mut rows: i32 = { let mut __UNIQUE_ID_x__725: i32 = { let __a: i32 = count; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut __UNIQUE_ID_y__726: i32 = (512 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__725) < (__UNIQUE_ID_y__726)) { __UNIQUE_ID_x__725 } else { __UNIQUE_ID_y__726 }) };
    if (((!(!(start).is_null()))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid address for dump\n\0".as_ptr()) as *const u8), ((b"_sde_dbg_dump_reg_rows\0".as_ptr()) as *const u8), (1865 as i32)) };
        return ((len) as i64);
    }
    if ((((buflen) as u64)) < ((4096 as u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] buffer too small for dump\n\0".as_ptr()) as *const u8), ((b"_sde_dbg_dump_reg_rows\0".as_ptr()) as *const u8), (1870 as i32)) };
        return ((len) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (rows))) { break '__kf_loop_1; }
            addr = (((((start) as *mut u8).wrapping_offset((((((((i).wrapping_mul((4 as i32)))) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
            reg_offset = ((((((reg_start) as u64)).wrapping_add(((((((i).wrapping_mul((4 as i32)))) as u64)).wrapping_mul((4u64)))))) as u32);
            if ((buflen) < (((len).wrapping_add((256 as i32))))) {
                break '__kf_loop_1;
            }
            { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"0x%.8X | %.8X %.8X %.8X %.8X\n\0".as_ptr()) as *const u8), reg_offset, (*(addr).wrapping_offset(((0 as i32)) as isize)), (*(addr).wrapping_offset(((1 as i32)) as isize)), (*(addr).wrapping_offset(((2 as i32)) as isize)), (*(addr).wrapping_offset(((3 as i32)) as isize)))); len = __nv; __nv };
        }
    }
    return ((len) as i64);
}

// source line 1888
unsafe extern "C" fn _sde_dbg_recovery_dump_sub_blk(mut sub_blk: *mut sde_dbg_reg_range, mut buf: *mut u8, mut buflen: i32) -> i32 {
    let mut count: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    if (((!(!(sub_blk).is_null()))) || (((((buflen) as u64)) < ((4096 as u64))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid params buflen:%d subblk valid:%d\n\0".as_ptr()) as *const u8), ((b"_sde_dbg_recovery_dump_sub_blk\0".as_ptr()) as *const u8), (1896 as i32), buflen, ((((sub_blk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range)))) as i32)) };
        return len;
    }
    count = (({ let __a: u64 = ((((((*(sub_blk)).offset).end).wrapping_sub(((*(sub_blk)).offset).start))) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    if ((count) < ((4 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid count for register dumps :%d\n\0".as_ptr()) as *const u8), ((b"_sde_dbg_recovery_dump_sub_blk\0".as_ptr()) as *const u8), (1902 as i32), count) };
        return len;
    }
    { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"------------------------------------------\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"**** sub block [%s] - size:%d ****\n\0".as_ptr()) as *const u8), (((&raw mut (*(sub_blk)).range_name)) as *mut u8), count)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((_sde_dbg_dump_reg_rows(((*(sub_blk)).offset).start, (((*(sub_blk)).reg_dump) as *mut core::ffi::c_void), count, (buf).wrapping_offset((len) as isize), ((buflen).wrapping_sub(len)))) as i32)); len = __nv; __nv };
    return len;
}

// source line 1917
unsafe extern "C" fn _sde_dbg_recovery_dump_reg_blk(mut blk: *mut sde_dbg_reg_base, mut buf: *mut u8, mut buf_size: i32, mut out_len: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut sub_blk: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    if ((((buf_size) as u64)) < ((4096 as u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] buffer too small for dump\n\0".as_ptr()) as *const u8), ((b"_sde_dbg_recovery_dump_reg_blk\0".as_ptr()) as *const u8), (1925 as i32)) };
        return len;
    }
    if (((!(!(blk).is_null()))) || ((!((strlen((((((&raw mut (*(blk)).name)) as *mut u8)) as *const u8))) != 0)))) {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"Found one invalid block - skip dump\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
        (*(out_len)) = len;
        return len;
    }
    { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"******************************************\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"==========================================\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"****** DUMP of %s block (0x%08lx) ******\n\0".as_ptr()) as *const u8), (((&raw mut (*(blk)).name)) as *mut u8), (*(blk)).phys_addr)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((256 as i32)) as u64), ((b"count:%ld max-off:0x%lx has_sub_blk:%d\n\0".as_ptr()) as *const u8), (*(blk)).cnt, (*(blk)).max_offset, (((!((list_empty((((((&raw mut (*(blk)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0))) as i32))); len = __nv; __nv };
    if (list_empty((((((&raw mut (*(blk)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((_sde_dbg_dump_reg_rows((0 as u32), (((*(blk)).reg_dump) as *mut core::ffi::c_void), (({ let __a: u64 = (*(blk)).max_offset; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32), (buf).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(len)))) as i32)); len = __nv; __nv };
    } else {
        {
            sub_blk = { {
}
((((((((*((((&raw mut (*(blk)).sub_range_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_range = { {
}
(((((((((*(sub_blk)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) }; sub_blk = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(sub_blk)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(blk)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(_sde_dbg_recovery_dump_sub_blk(sub_blk, (buf).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(len)))); len = __nv; __nv };
            }
        }
    }
    (*(out_len)) = len;
    return ret;
}

// source line 1962
unsafe extern "C" fn sde_recovery_regdump_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut len: i64 = 0 as i64;
    let mut usize: i32 = 0 as i32;
    let mut dbg_base: *mut sde_dbg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_base);
    let mut rbuf: *mut sde_dbg_regbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_regbuf);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        len = (0 as i64);
        usize = (0 as i32);
        dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
        rbuf = (((&raw mut (*(dbg_base)).regbuf)) as *mut sde_dbg_regbuf);
        mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
        if (!((sde_dbg_base).hw_ownership)) {
            (0 as i32);
            len = ((((95 as i32)).wrapping_neg()) as i64);
            break '__lbl_err;
        }
        if (((!(((*(rbuf)).dump_done) != 0))) && ((!(!((*(rbuf)).cur_blk).is_null())))) {
            if (!(!((*(rbuf)).buf).is_null())) {
                (*(rbuf)).buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((2097152 as i32)) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((2097152 as i32)) as u64));
}
_res } }) as *mut u8);
            }
            if (!(!((*(rbuf)).buf).is_null())) {
                len = ((((12 as i32)).wrapping_neg()) as i64);
                break '__lbl_err;
            }
            (*(rbuf)).rpos = (0 as i32);
            (*(rbuf)).len = (0 as i32);
            (*(rbuf)).buf_size = (2097152 as i32);
            (*(rbuf)).cur_blk = { {
}
((((((((*((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
            if !((*(rbuf)).cur_blk).is_null() {
                _sde_dbg_recovery_dump_reg_blk((*(rbuf)).cur_blk, (*(rbuf)).buf, (*(rbuf)).buf_size, (((&raw mut (*(rbuf)).len)) as *mut i32));
            }
            (0 as i32);
        } else {
            if (((((*(rbuf)).len) == ((*(rbuf)).rpos))) && (!((*(rbuf)).cur_blk).is_null())) {
                (*(rbuf)).rpos = (0 as i32);
                (*(rbuf)).len = (0 as i32);
                (*(rbuf)).buf_size = (2097152 as i32);
                if (((*(rbuf)).cur_blk) == ({ {
}
((((((((*((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) })) {
                    (*(rbuf)).cur_blk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
                } else {
                    (*(rbuf)).cur_blk = { {
}
(((((((((*((*(rbuf)).cur_blk)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
                }
                if !((*(rbuf)).cur_blk).is_null() {
                    _sde_dbg_recovery_dump_reg_blk((*(rbuf)).cur_blk, (*(rbuf)).buf, (*(rbuf)).buf_size, (((&raw mut (*(rbuf)).len)) as *mut i32));
                }
                (0 as i32);
            }
        }
        if (((((*(rbuf)).len).wrapping_sub((*(rbuf)).rpos))) > ((0 as i32))) {
            usize = (((if (((((((*(rbuf)).len).wrapping_sub((*(rbuf)).rpos))) as u64)) > (count)) { count } else { (((((*(rbuf)).len).wrapping_sub((*(rbuf)).rpos))) as u64) })) as i32);
            if (copy_to_user(((ubuf) as *mut core::ffi::c_void), ((((*(rbuf)).buf).wrapping_offset(((*(rbuf)).rpos) as isize)) as *const core::ffi::c_void), ((usize) as u64))) != 0 {
                len = ((((14 as i32)).wrapping_neg()) as i64);
                break '__lbl_err;
            }
            len = ((usize) as i64);
            { let __lp = ((&raw mut (*(rbuf)).rpos)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(usize); *__lp = __nv; __nv };
            { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((usize) as i64)); *__lp = __nv; __nv };
        }
        if (((!((len) != 0))) && (!((*(rbuf)).buf).is_null())) {
            (*(rbuf)).dump_done = (1 as i32);
        }
    } // label: err
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    return len;
    0 as i64
}

// source line 2225
unsafe extern "C" fn sde_dbg_reg_base_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut dbg: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    if (!(!(file).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dbg = (((*(file)).private_data) as *mut sde_dbg_reg_base);
    if (!(!(dbg).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    if ((!(dbg).is_null()) && (!((*(dbg)).buf).is_null())) {
        kfree((((*(dbg)).buf) as *const core::ffi::c_void));
        (*(dbg)).buf_len = (0 as u64);
        (*(dbg)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 2253
unsafe extern "C" fn sde_dbg_reg_base_is_valid_range(mut base: *mut sde_dbg_reg_base, mut off: u32, mut cnt: u32) -> bool {
    let mut node: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    (0 as i32);
    {
        node = { {
}
((((((((*((((&raw mut (*(base)).sub_range_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_range = { {
}
(((((((((*(node)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(base)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (0 as i32);
            if ((((((((*(node)).offset).start) <= (off))) && (((off) <= (((*(node)).offset).end))))) && (((((off).wrapping_add(cnt))) <= (((*(node)).offset).end)))) {
                (0 as i32);
                return ((1 as i32)) != 0;
            }
        }
    }
    { {
}
_printk(((b"\x013[drm:%s:%d] invalid range requested\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_base_is_valid_range\0".as_ptr()) as *const u8), (2273 as i32)) };
    return ((0 as i32)) != 0;
}

// source line 2284
unsafe extern "C" fn sde_dbg_reg_base_offset_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dbg: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut off: u32 = (0 as u32);
    let mut cnt: u32 = (((92 as i32)) as u32);
    let mut buf: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut rc: i32 = 0 as i32;
    if (!(!(file).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    dbg = (((*(file)).private_data) as *mut sde_dbg_reg_base);
    if (!(!(dbg).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((count) >= ((24u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%5x %x\0".as_ptr()) as *const u8), (((&raw mut (off))) as *mut u32), (((&raw mut (cnt))) as *mut u32))) != ((2 as i32))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if ((((off) as u64)) > ((*(dbg)).max_offset)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ({ let __a: u64 = ((off) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((cnt) as u64)) > ((((*(dbg)).max_offset).wrapping_sub(((off) as u64))))) {
        cnt = (((((*(dbg)).max_offset).wrapping_sub(((off) as u64)))) as u32);
    }
    if ((cnt) == ((0 as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!((list_empty((((((&raw mut (*(dbg)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0)) {
        rc = ((sde_dbg_reg_base_is_valid_range(dbg, off, cnt)) as i32);
        if (!((rc) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    (*(dbg)).off = ((off) as u64);
    (*(dbg)).cnt = ((cnt) as u64);
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    (0 as i32);
    return ((count) as i64);
}

// source line 2346
unsafe extern "C" fn sde_dbg_reg_base_offset_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dbg: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut len: i32 = (0 as i32);
    let mut buf: [u8; 24] = { let mut __init: [u8; 24] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(file).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    dbg = (((*(file)).private_data) as *mut sde_dbg_reg_base);
    if (!(!(dbg).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(ppos).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    if ({ let __a: u64 = (*(dbg)).off; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    len = snprintf((((&raw mut (buf))) as *mut u8), (24u64), ((b"0x%08zx %zx\n\0".as_ptr()) as *const u8), (*(dbg)).off, (*(dbg)).cnt);
    if ((((len) < ((0 as i32)))) || (((((len) as u64)) >= ((24u64))))) {
        mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
        return (0 as i64);
    }
    if ((((count) < ((24u64)))) || ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    return ((len) as i64);
}

// source line 2479
unsafe extern "C" fn sde_dbg_reg_base_reg_read(mut file: *mut file, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dbg: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut len: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut c: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut dump_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut cur_offset: u32 = 0 as u32;
    let mut tot: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut reg_val: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__728: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__729: u64 = 0 as u64;
    '__lbl_end: {
        if (!(!(file).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        dbg = (((*(file)).private_data) as *mut sde_dbg_reg_base);
        if (!(!(dbg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] invalid handle\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_base_reg_read\0".as_ptr()) as *const u8), (2491 as i32)) };
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if (!(!(ppos).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
        if (!((sde_dbg_base).hw_ownership)) {
            (0 as i32);
            len = ((((95 as i32)).wrapping_neg()) as u64);
            break '__lbl_end;
        }
        if (!(!((*(dbg)).buf).is_null())) {
            c = { let mut __init: sde_hw_blk_reg_map = core::mem::zeroed();
__init.base_off = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
            cur_offset = (0 as u32);
            tot = (0 as u32);
            (*(dbg)).buf_len = (((64u64)).wrapping_mul({ let __a: u64 = (((((*(dbg)).cnt).wrapping_add((((16 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            (*(dbg)).buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((*(dbg)).buf_len, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((*(dbg)).buf_len, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!((*(dbg)).buf).is_null())) {
                len = ((((12 as i32)).wrapping_neg()) as u64);
                break '__lbl_end;
            }
            if ({ let __a: u64 = (*(dbg)).off; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                len = ((((14 as i32)).wrapping_neg()) as u64);
                break '__lbl_end;
            }
            rc = pm_runtime_resume_and_get((sde_dbg_base).dev);
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_base_reg_read\0".as_ptr()) as *const u8), (2526 as i32), rc) };
                len = ((rc) as u64);
                break '__lbl_end;
            }
            (c).base_off = (*(dbg)).base;
            (c).blk_off = (((*(dbg)).off) as u32);
            '__kf_loop_1: while ((((cur_offset) as u64)) < ((*(dbg)).cnt)) {
                if ((cur_offset) == ((0 as u32))) {
                    { let __old = tot; let __nv = __old.wrapping_add(((scnprintf(((*(dbg)).buf).wrapping_offset((tot) as isize), (((*(dbg)).buf_len).wrapping_sub(((tot) as u64))), ((b"0x%08x:\0".as_ptr()) as *const u8), (((((((*(dbg)).off) as i32)) as u32)).wrapping_add(cur_offset)))) as u32)); tot = __nv; __nv };
                } else {
                    if (!(({ let __a: u32 = cur_offset; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                        { let __old = tot; let __nv = __old.wrapping_add(((scnprintf(((*(dbg)).buf).wrapping_offset((tot) as isize), (((*(dbg)).buf_len).wrapping_sub(((tot) as u64))), ((b"\n0x%08x:\0".as_ptr()) as *const u8), (((((((*(dbg)).off) as i32)) as u32)).wrapping_add(cur_offset)))) as u32)); tot = __nv; __nv };
                    }
                }
                reg_val = ((sde_reg_read((((&raw mut (c))) as *mut sde_hw_blk_reg_map), cur_offset)) as u32);
                { let __old = cur_offset; let __nv = __old.wrapping_add((((4u64)) as u32)); cur_offset = __nv; __nv };
                { let __old = tot; let __nv = __old.wrapping_add(((scnprintf(((*(dbg)).buf).wrapping_offset((tot) as isize), (((*(dbg)).buf_len).wrapping_sub(((tot) as u64))), ((b" %08x\0".as_ptr()) as *const u8), reg_val)) as u32)); tot = __nv; __nv };
                if ((((tot) as u64)) >= ((*(dbg)).buf_len)) {
                    break '__kf_loop_1;
                }
            }
            { let __old = tot; let __nv = __old.wrapping_add(((scnprintf(((*(dbg)).buf).wrapping_offset((tot) as isize), (((*(dbg)).buf_len).wrapping_sub(((tot) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as u32)); tot = __nv; __nv };
            pm_runtime_put_sync((sde_dbg_base).dev);
            (*(dbg)).buf_len = ((tot) as u64);
        }
        if (((((*(ppos))) as u64)) >= ((*(dbg)).buf_len)) {
            len = (0 as u64);
            break '__lbl_end;
        }
        len = { let mut __UNIQUE_ID_x__728: u64 = count;
let mut __UNIQUE_ID_y__729: u64 = (((*(dbg)).buf_len).wrapping_sub((((*(ppos))) as u64)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__728) < (__UNIQUE_ID_y__729)) { __UNIQUE_ID_x__728 } else { __UNIQUE_ID_y__729 }) };
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((((*(dbg)).buf).wrapping_offset(((*(ppos))) as isize)) as *const core::ffi::c_void), len)) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] failed to copy to user\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_base_reg_read\0".as_ptr()) as *const u8), (2568 as i32)) };
            len = ((((14 as i32)).wrapping_neg()) as u64);
            break '__lbl_end;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: end
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    return ((len) as i64);
    0 as i64
}

// source line 2597
unsafe extern "C" fn _sde_dbg_power_wakelock_rd(mut file: *mut file, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut phandle: *mut sde_power_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    let mut len: i32 = 0 as i32;
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    '__lbl_end: {
        '__lbl_buf_check: {
            len = (0 as i32);
            buf = { let mut __init: [u8; 257] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            if ((*(ppos))) != 0 {
                return (0 as i64);
            }
            if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            phandle = (((*(file)).private_data) as *mut sde_power_handle);
            if (!(!((*(phandle)).dev).is_null())) {
                len = scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"device not initialized\n\0".as_ptr()) as *const u8));
                break '__lbl_buf_check;
            }
            if (((!(dev_pm_info::__bf_get_can_wakeup((((&raw mut (*((*(phandle)).dev)).power)) as *const dev_pm_info))))) || ((!(!(((*((*(phandle)).dev)).power).wakeup).is_null())))) {
                len = scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"device cannot wakeup\n\0".as_ptr()) as *const u8));
                break '__lbl_buf_check;
            }
            len = scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"%d\n\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(phandle)).wakelock_count)) as *mut atomic_t)) as *const atomic_t)));
        } // label: buf_check
        if ((count) <= (((len) as u64))) {
            len = (0 as i32);
            break '__lbl_end;
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            len = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 2641
unsafe extern "C" fn _sde_dbg_power_wakelock_wr(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut phandle: *mut sde_power_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    let mut buf_copy: u64 = 0 as u64;
    let mut enable: u32 = 0 as u32;
    let mut buf: [u8; 257] = { let mut __init: [u8; 257] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    phandle = (((*(file)).private_data) as *mut sde_power_handle);
    if (!(!(phandle).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    buf_copy = { let mut __UNIQUE_ID_x__731: u64 = count;
let mut __UNIQUE_ID_y__732: u64 = (((256 as i32)) as u64);
(if ((__UNIQUE_ID_x__731) < (__UNIQUE_ID_y__732)) { __UNIQUE_ID_x__731 } else { __UNIQUE_ID_y__732 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), buf_copy)) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((buf_copy) as isize)) = (0 as u8);
    if (kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (enable))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (enable) != 0 {
        sde_power_wakelock_ctrl(phandle, ((1 as i32)) != 0);
    } else {
        sde_power_wakelock_ctrl(phandle, ((0 as i32)) != 0);
    }
    return ((count) as i64);
}

// source line 2673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_debugfs_register(mut dev: *mut device) -> i32 {
    static mut dbg: *mut sde_dbg_base = unsafe { (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base) };
    let mut blk_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut debug_name: [u8; 80] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    let mut debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ddev: *mut drm_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    static sde_power_wakelock_debugfs_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_dbg_power_wakelock_rd);
__init.write = Some(_sde_dbg_power_wakelock_wr);
__init } };
    if (((!(!(ddev).is_null()))) || ((!(!((*(ddev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] Invalid drm device node\n\0".as_ptr()) as *const u8), ((b"sde_dbg_debugfs_register\0".as_ptr()) as *const u8), (2690 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(ddev)).dev_private) as *mut msm_drm_private);
    debugfs_root = debugfs_create_dir(((b"debug\0".as_ptr()) as *const u8), (*((*(ddev)).primary)).debugfs_root);
    if IS_ERR_OR_NULL(((debugfs_root) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] debugfs_root create_dir fail, error %ld\n\0".as_ptr()) as *const u8), ((b"sde_dbg_debugfs_register\0".as_ptr()) as *const u8), (2697 as i32), __kforge_ptr_err(((debugfs_root) as *const core::ffi::c_void))) };
        (*(r#priv)).debug_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).debug_root = debugfs_root;
    debugfs_create_file_full(((b"dbg_ctrl\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_dbg_ctrl_fops))) as *const file_operations));
    debugfs_create_file_full(((b"dump\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_evtlog_fops))) as *const file_operations));
    debugfs_create_file_full(((b"recovery_reg\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_root, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_recovery_reg_fops))) as *const file_operations));
    debugfs_create_u32(((b"enable\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (*((sde_dbg_base).evtlog)).enable)) as *mut u32));
    debugfs_create_u32(((b"reglog_enable\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (*((sde_dbg_base).reglog)).enable)) as *mut u32));
    debugfs_create_u32(((b"panic\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (sde_dbg_base).panic_on_err)) as *mut u32));
    debugfs_create_u32(((b"dump_mode\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (sde_dbg_base).dump_option)) as *mut u32));
    debugfs_create_u64(((b"reg_dump_blk_mask\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (sde_dbg_base).dump_blk_mask)) as *mut u64));
    debugfs_create_u32(((b"evtlog_dump\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((&raw mut (*((sde_dbg_base).evtlog)).dump_mode)) as *mut u32));
    debugfs_create_file_full(((b"wakelock\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_root, (((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_power_wakelock_debugfs_fops))) as *const file_operations));
    {
        blk_base = { {
}
((((((((*((((&raw mut (*(dbg)).reg_base_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_base = { {
}
(((((((((*(blk_base)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; blk_base = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(blk_base)).reg_base_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg)).reg_base_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            snprintf((((&raw mut (debug_name))) as *mut u8), (80u64), ((b"%s_off\0".as_ptr()) as *const u8), (((&raw mut (*(blk_base)).name)) as *mut u8));
            debugfs_create_file_full((((((&raw mut (debug_name))) as *mut u8)) as *const u8), (((384 as i32)) as u16), debugfs_root, ((blk_base) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_off_fops))) as *const file_operations));
            snprintf((((&raw mut (debug_name))) as *mut u8), (80u64), ((b"%s_reg\0".as_ptr()) as *const u8), (((&raw mut (*(blk_base)).name)) as *mut u8));
            debugfs_create_file_full((((((&raw mut (debug_name))) as *mut u8)) as *const u8), (((256 as i32)) as u16), debugfs_root, ((blk_base) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_reg_fops))) as *const file_operations));
        }
    }
    return (0 as i32);
}

// source line 2763
unsafe extern "C" fn _sde_dbg_debugfs_destroy() {
}

// source line 2767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_init_dbg_buses(mut hw_rev: u32) {
    static mut dbg: *mut sde_dbg_base = unsafe { (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base) };
    memset((((((&raw mut (*(dbg)).dbgbus_sde)) as *mut sde_dbg_sde_debug_bus)) as *mut core::ffi::c_void), (0 as i32), (88u64));
    memset((((((&raw mut (*(dbg)).dbgbus_vbif_rt)) as *mut sde_dbg_sde_debug_bus)) as *mut core::ffi::c_void), (0 as i32), (88u64));
    memset((((((&raw mut (*(dbg)).dbgbus_dsi)) as *mut sde_dbg_sde_debug_bus)) as *mut core::ffi::c_void), (0 as i32), (88u64));
    memset((((((&raw mut (*(dbg)).dbgbus_rsc)) as *mut sde_dbg_sde_debug_bus)) as *mut core::ffi::c_void), (0 as i32), (88u64));
    memset((((((&raw mut (*(dbg)).dbgbus_dp)) as *mut sde_dbg_sde_debug_bus)) as *mut core::ffi::c_void), (0 as i32), (88u64));
    if ((((hw_rev) >> (((28 as i32)) as u32))) >= ((12 as u32))) {
        ((*(dbg)).dbgbus_sde).entries = (((&raw mut (dbg_bus_sde_ver_c00))) as *mut sde_debug_bus_entry);
        (((*(dbg)).dbgbus_sde).cmn).entries_size = (((25 as u64)) as u32);
        ((*(dbg)).dbgbus_sde).limited_entries = (((&raw mut (dbg_bus_sde_limited_ver_c00))) as *mut sde_debug_bus_entry);
        (((*(dbg)).dbgbus_sde).cmn).limited_entries_size = (((22 as u64)) as u32);
        ((*(dbg)).dbgbus_sde).clear_tp = Some(_sde_dbg_sde_clear_test_point_ver_c00);
        ((*(dbg)).dbgbus_sde).read_tp = Some(_sde_dbg_sde_read_test_point_ver_c00);
    } else {
        ((*(dbg)).dbgbus_sde).entries = (((&raw mut (dbg_bus_sde))) as *mut sde_debug_bus_entry);
        (((*(dbg)).dbgbus_sde).cmn).entries_size = (((24 as u64)) as u32);
        ((*(dbg)).dbgbus_sde).limited_entries = (((&raw mut (dbg_bus_sde_limited))) as *mut sde_debug_bus_entry);
        (((*(dbg)).dbgbus_sde).cmn).limited_entries_size = (((22 as u64)) as u32);
        ((*(dbg)).dbgbus_sde).clear_tp = Some(_sde_dbg_sde_clear_test_point);
        ((*(dbg)).dbgbus_sde).read_tp = Some(_sde_dbg_sde_read_test_point);
    }
    (((*(dbg)).dbgbus_sde).cmn).name = ((b"sde\0".as_ptr()) as *mut u8);
    (((*(dbg)).dbgbus_sde).cmn).blk_id = (4096 as u64);
    ((*(dbg)).dbgbus_vbif_rt).entries = (((&raw mut (vbif_dbg_bus))) as *mut sde_debug_bus_entry);
    (((*(dbg)).dbgbus_vbif_rt).cmn).entries_size = (((2 as u64)) as u32);
    ((*(dbg)).dbgbus_vbif_rt).limited_entries = (((&raw mut (vbif_dbg_bus_limited))) as *mut sde_debug_bus_entry);
    (((*(dbg)).dbgbus_vbif_rt).cmn).limited_entries_size = (((11 as u64)) as u32);
    (((*(dbg)).dbgbus_vbif_rt).cmn).name = ((b"vbif_rt\0".as_ptr()) as *mut u8);
    (((*(dbg)).dbgbus_vbif_rt).cmn).blk_id = (32768 as u64);
    ((*(dbg)).dbgbus_vbif_rt).read_tp = Some(_sde_dbg_vbif_read_test_point);
    ((*(dbg)).dbgbus_vbif_rt).clear_tp = Some(_sde_dbg_vbif_clear_test_point);
    ((*(dbg)).dbgbus_vbif_rt).disable_block = Some(_sde_dbg_vbif_disable_block);
    ((*(dbg)).dbgbus_dsi).entries = (((&raw mut (dsi_dbg_bus))) as *mut sde_debug_bus_entry);
    (((*(dbg)).dbgbus_dsi).cmn).entries_size = (((1 as u64)) as u32);
    (((*(dbg)).dbgbus_dsi).cmn).name = ((b"dsi\0".as_ptr()) as *mut u8);
    (((*(dbg)).dbgbus_dsi).cmn).blk_id = (65536 as u64);
    ((*(dbg)).dbgbus_dsi).read_tp = Some(_sde_dbg_dsi_read_test_point);
    ((*(dbg)).dbgbus_dsi).clear_tp = Some(_sde_dbg_cmn_clear_test_point);
    ((*(dbg)).dbgbus_rsc).entries = (((&raw mut (rsc_dbg_bus))) as *mut sde_debug_bus_entry);
    (((*(dbg)).dbgbus_rsc).cmn).entries_size = (((1 as u64)) as u32);
    (((*(dbg)).dbgbus_rsc).cmn).name = ((b"sde_rsc_wrapper\0".as_ptr()) as *mut u8);
    (((*(dbg)).dbgbus_rsc).cmn).blk_id = (8192 as u64);
    ((*(dbg)).dbgbus_rsc).read_tp = Some(_sde_dbg_rsc_read_test_point);
    ((*(dbg)).dbgbus_rsc).clear_tp = Some(_sde_dbg_cmn_clear_test_point);
    ((*(dbg)).dbgbus_dp).entries = (((&raw mut (dp_dbg_bus))) as *mut sde_debug_bus_entry);
    (((*(dbg)).dbgbus_dp).cmn).entries_size = (((1 as u64)) as u32);
    (((*(dbg)).dbgbus_dp).cmn).name = ((b"dp_ahb\0".as_ptr()) as *mut u8);
    (((*(dbg)).dbgbus_dp).cmn).blk_id = (33554432 as u64);
    ((*(dbg)).dbgbus_dp).read_tp = Some(_sde_dbg_dp_read_test_point);
    ((*(dbg)).dbgbus_dp).clear_tp = Some(_sde_dbg_cmn_clear_test_point);
    ((*(dbg)).dbgbus_lutdma).entries = (((&raw mut (dbg_bus_lutdma))) as *mut sde_debug_bus_entry);
    (((*(dbg)).dbgbus_lutdma).cmn).name = ((b"reg_dma\0".as_ptr()) as *mut u8);
    (((*(dbg)).dbgbus_lutdma).cmn).blk_id = (16384 as u64);
    (((*(dbg)).dbgbus_lutdma).cmn).entries_size = (((18 as u64)) as u32);
    ((*(dbg)).dbgbus_lutdma).read_tp = Some(_sde_dbg_lutdma_read_test_point);
    ((*(dbg)).dbgbus_lutdma).clear_tp = Some(_sde_dbg_cmn_clear_test_point);
}

// source line 2834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_init(mut dev: *mut device) -> i32 {
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"sde_dbg_init\0".as_ptr()) as *const u8), (2837 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (sde_dbg_base).mutex)) as *mut mutex), ((b"&sde_dbg_base.mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (sde_dbg_base).reg_base_list)) as *mut list_head));
    (sde_dbg_base).dev = dev;
    (sde_dbg_base).evtlog = sde_evtlog_init();
    if IS_ERR_OR_NULL((((sde_dbg_base).evtlog) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((sde_dbg_base).evtlog) as *const core::ffi::c_void))) as i32);
    }
    sde_dbg_base_evtlog = (sde_dbg_base).evtlog;
    (sde_dbg_base).reglog = sde_reglog_init();
    if IS_ERR_OR_NULL((((sde_dbg_base).reglog) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((sde_dbg_base).reglog) as *const core::ffi::c_void))) as i32);
    }
    sde_dbg_base_reglog = (sde_dbg_base).reglog;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (sde_dbg_base).dump_work)) as *mut work_struct))).func = Some(_sde_dump_work);
        }
    }
    (sde_dbg_base).work_panic = ((0 as i32)) != 0;
    (sde_dbg_base).coredump_reading = ((0 as i32)) != 0;
    (sde_dbg_base).panic_on_err = (((1 as i32)) as u32);
    (sde_dbg_base).dump_option = (((2 as i32)) as u32);
    (sde_dbg_base).dump_blk_mask = (((16777215 as i32)) as u64);
    memset((((((&raw mut (sde_dbg_base).regbuf)) as *mut sde_dbg_regbuf)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    sde_register_md_panic_notifer();
    { {
}
_printk(((b"\x016[drm:%s:%d] evtlog_status: enable:%d, panic:%d, dump:%d\n\0".as_ptr()) as *const u8), ((b"sde_dbg_init\0".as_ptr()) as *const u8), (2868 as i32), (*((sde_dbg_base).evtlog)).enable, (sde_dbg_base).panic_on_err, (sde_dbg_base).dump_option) };
    return (0 as i32);
}

// source line 2873
unsafe extern "C" fn sde_dbg_reg_base_destroy() {
    let mut range_node: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    let mut range_tmp: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    let mut blk_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut blk_tmp: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    if (!(!(dbg_base).is_null())) {
        return;
    }
    {
        { { let __v: *mut sde_dbg_reg_base = { {
}
((((((((*((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; blk_base = __v; __v }; { let __v: *mut sde_dbg_reg_base = { {
}
(((((((((*(blk_base)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; blk_tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_dbg_reg_base = blk_tmp; blk_base = __v; __v }; { let __v: *mut sde_dbg_reg_base = { {
}
(((((((((*(blk_tmp)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; blk_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(blk_base)).reg_base_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                { { let __v: *mut sde_dbg_reg_range = { {
}
((((((((*((((&raw mut (*(blk_base)).sub_range_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) }; range_node = __v; __v }; { let __v: *mut sde_dbg_reg_range = { {
}
(((((((((*(range_node)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) }; range_tmp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut sde_dbg_reg_range = range_tmp; range_node = __v; __v }; { let __v: *mut sde_dbg_reg_range = { {
}
(((((((((*(range_tmp)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_range) }; range_tmp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(range_node)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(blk_base)).sub_range_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del((((&raw mut (*(range_node)).head)) as *mut list_head));
                    kfree(((range_node) as *const core::ffi::c_void));
                }
            }
            list_del((((&raw mut (*(blk_base)).reg_base_head)) as *mut list_head));
            kfree(((blk_base) as *const core::ffi::c_void));
        }
    }
    vfree((((*(dbg_base)).reg_dump_base) as *const core::ffi::c_void));
}

// source line 2895
unsafe extern "C" fn sde_dbg_dsi_ctrl_destroy() {
    let mut entry: *mut sde_dbg_dsi_ctrl_list_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_dsi_ctrl_list_entry);
    let mut tmp: *mut sde_dbg_dsi_ctrl_list_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_dsi_ctrl_list_entry);
    mutex_lock((((&raw mut (sde_dbg_dsi_mutex))) as *mut mutex));
    {
        { { let __v: *mut sde_dbg_dsi_ctrl_list_entry = { {
}
((((((((*((((&raw mut (sde_dbg_dsi_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_dsi_ctrl_list_entry) }; entry = __v; __v }; { let __v: *mut sde_dbg_dsi_ctrl_list_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_dsi_ctrl_list_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_dbg_dsi_ctrl_list_entry = tmp; entry = __v; __v }; { let __v: *mut sde_dbg_dsi_ctrl_list_entry = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_dsi_ctrl_list_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_dbg_dsi_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(entry)).list)) as *mut list_head));
            kfree(((entry) as *const core::ffi::c_void));
        }
    }
    mutex_unlock((((&raw mut (sde_dbg_dsi_mutex))) as *mut mutex));
}

// source line 2907
unsafe extern "C" fn sde_dbg_buses_destroy() {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    vfree((((((*(dbg_base)).dbgbus_sde).cmn).dumped_content) as *const core::ffi::c_void));
    vfree((((((*(dbg_base)).dbgbus_vbif_rt).cmn).dumped_content) as *const core::ffi::c_void));
    vfree((((((*(dbg_base)).dbgbus_dsi).cmn).dumped_content) as *const core::ffi::c_void));
    vfree((((((*(dbg_base)).dbgbus_lutdma).cmn).dumped_content) as *const core::ffi::c_void));
    vfree((((((*(dbg_base)).dbgbus_rsc).cmn).dumped_content) as *const core::ffi::c_void));
    vfree((((((*(dbg_base)).dbgbus_dp).cmn).dumped_content) as *const core::ffi::c_void));
}

// source line 2922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_destroy() {
    vfree(((((sde_dbg_base).regbuf).buf) as *const core::ffi::c_void));
    memset((((((&raw mut (sde_dbg_base).regbuf)) as *mut sde_dbg_regbuf)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    _sde_dbg_debugfs_destroy();
    sde_dbg_base_evtlog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_evtlog);
    sde_evtlog_destroy((sde_dbg_base).evtlog);
    (sde_dbg_base).evtlog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_evtlog);
    sde_dbg_base_reglog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reglog);
    sde_reglog_destroy((sde_dbg_base).reglog);
    (sde_dbg_base).reglog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reglog);
    sde_dbg_reg_base_destroy();
    sde_dbg_dsi_ctrl_destroy();
    sde_dbg_buses_destroy();
    mutex_destroy((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
}

// source line 2939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_dsi_ctrl_register(mut base: *mut core::ffi::c_void, mut name: *const u8) -> i32 {
    let mut entry: *mut sde_dbg_dsi_ctrl_list_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_dsi_ctrl_list_entry);
    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_dbg_dsi_ctrl_list_entry);
    if (!(!(entry).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(entry)).name = name;
    (*(entry)).base = base;
    mutex_lock((((&raw mut (sde_dbg_dsi_mutex))) as *mut mutex));
    list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (sde_dbg_dsi_list))) as *mut list_head));
    mutex_unlock((((&raw mut (sde_dbg_dsi_mutex))) as *mut mutex));
    (0 as i32);
    return (0 as i32);
}

// source line 2957
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_reg_register_base(mut name: *const u8, mut base: *mut core::ffi::c_void, mut max_offset: u64, mut phys_addr: u64, mut blk_id: u64) -> i32 {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut reg_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    if (((!(!(name).is_null()))) || ((!((strlen(name)) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] no debug name provided\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_register_base\0".as_ptr()) as *const u8), (2964 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    reg_base = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_dbg_reg_base);
    if (!(!(reg_base).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(reg_base)).name)) as *mut u8), name, (80 as u64));
    (*(reg_base)).base = base;
    (*(reg_base)).phys_addr = phys_addr;
    (*(reg_base)).max_offset = max_offset;
    (*(reg_base)).off = (0 as u64);
    (*(reg_base)).cnt = (((92 as i32)) as u64);
    (*(reg_base)).reg_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(reg_base)).blk_id = blk_id;
    INIT_LIST_HEAD((((&raw mut (*(reg_base)).sub_range_list)) as *mut list_head));
    (0 as i32);
    list_add((((&raw mut (*(reg_base)).reg_base_head)) as *mut list_head), (((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head));
    return (0 as i32);
}

// source line 2992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_reg_register_cb(mut name: *const u8, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut reg_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    if (((!(!(name).is_null()))) || ((!((strlen(name)) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] no debug name provided\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_register_cb\0".as_ptr()) as *const u8), (2998 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    reg_base = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_dbg_reg_base);
    if (!(!(reg_base).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(reg_base)).name)) as *mut u8), name, (80 as u64));
    (*(reg_base)).base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(reg_base)).max_offset = (0 as u64);
    (*(reg_base)).off = (0 as u64);
    (*(reg_base)).cnt = (((92 as i32)) as u64);
    (*(reg_base)).reg_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(reg_base)).cb = cb;
    (*(reg_base)).cb_ptr = ptr;
    INIT_LIST_HEAD((((&raw mut (*(reg_base)).sub_range_list)) as *mut list_head));
    (0 as i32);
    list_add((((&raw mut (*(reg_base)).reg_base_head)) as *mut list_head), (((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head));
    return (0 as i32);
}

// source line 3026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_reg_unregister_cb(mut name: *const u8, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut ptr: *mut core::ffi::c_void) {
    let mut dbg_base: *mut sde_dbg_base = (((&raw mut (sde_dbg_base))) as *mut sde_dbg_base);
    let mut reg_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    if (!(!(dbg_base).is_null())) {
        return;
    }
    {
        reg_base = { {
}
((((((((*((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_dbg_reg_base = { {
}
(((((((((*(reg_base)).reg_base_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_dbg_reg_base) }; reg_base = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(reg_base)).reg_base_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dbg_base)).reg_base_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((strlen((((((&raw mut (*(reg_base)).name)) as *mut u8)) as *const u8))) != 0) && ((!((strcmp((((((&raw mut (*(reg_base)).name)) as *mut u8)) as *const u8), name)) != 0)))) {
                (0 as i32);
                list_del((((&raw mut (*(reg_base)).reg_base_head)) as *mut list_head));
                kfree(((reg_base) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
}

// source line 3046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_reg_register_dump_range(mut base_name: *const u8, mut range_name: *const u8, mut offset_start: u32, mut offset_end: u32, mut xin_id: u32) {
    let mut reg_base: *mut sde_dbg_reg_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_base);
    let mut range: *mut sde_dbg_reg_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reg_range);
    reg_base = _sde_dump_get_blk_addr(base_name);
    if (!(!(reg_base).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] error: for range %s unable to locate base %s\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_register_dump_range\0".as_ptr()) as *const u8), (3056 as i32), range_name, base_name) };
        return;
    }
    if (((!(!(range_name).is_null()))) || (((strlen(range_name)) == ((0 as u64))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] %pS: bad range name, base_name %s, offset_start 0x%X, end 0x%X\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_register_dump_range\0".as_ptr()) as *const u8), (3063 as i32), core::ptr::null_mut::<core::ffi::c_void>(), base_name, offset_start, offset_end) };
        return;
    }
    if ((offset_start) > (offset_end)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] %pS: bad range, base_name %s, range_name %s, offset_start 0x%X, end 0x%X\n\0".as_ptr()) as *const u8), ((b"sde_dbg_reg_register_dump_range\0".as_ptr()) as *const u8), (3070 as i32), core::ptr::null_mut::<core::ffi::c_void>(), base_name, range_name, offset_start, offset_end) };
        return;
    }
    range = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_dbg_reg_range);
    if (!(!(range).is_null())) {
        return;
    }
    sized_strscpy((((&raw mut (*(range)).range_name)) as *mut u8), range_name, (40 as u64));
    ((*(range)).offset).start = offset_start;
    ((*(range)).offset).end = offset_end;
    (*(range)).xin_id = xin_id;
    list_add_tail((((&raw mut (*(range)).head)) as *mut list_head), (((&raw mut (*(reg_base)).sub_range_list)) as *mut list_head));
    (0 as i32);
}

// source line 3089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_set_hw_ownership_status(mut enable: bool) {
    mutex_lock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
    (sde_dbg_base).hw_ownership = enable;
    mutex_unlock((((&raw mut (sde_dbg_base).mutex)) as *mut mutex));
}

// source line 3096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dbg_set_sde_top_offset(mut blk_off: u32) {
    ((sde_dbg_base).dbgbus_sde).top_blk_off = blk_off;
}

