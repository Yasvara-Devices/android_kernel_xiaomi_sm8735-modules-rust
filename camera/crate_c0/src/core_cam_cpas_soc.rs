// ===========================================================================
// LAYER 1: Module Core Logic — cam_cpas_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_cpas/cam_cpas_soc.c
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
    pub static mut cpas_dump: u32 = 0 as u32;
    pub static __param_str_cpas_dump: [u8; 10] = [99u8, 112u8, 97u8, 115u8, 95u8, 100u8, 117u8, 109u8, 112u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cpas_dump: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_cpas_dump))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (cpas_dump))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
}
use __globals::cpas_dump;
use __globals::__param_str_cpas_dump;
use __globals::__param_cpas_dump;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dump_tree_vote_info(mut cpas_hw: *mut cam_hw_info, mut tree_node: *const cam_cpas_tree_node, mut identifier: *const u8, mut ddr_drv_idx: i32, mut cesta_drv_idx: i32) {
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    if ((((((cpas_dump) as u64)) & ((1 as u64)))) == ((0 as u64))) {
        return;
    }
    if ((cesta_drv_idx) > ((0 as i32))) {
        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_tree_vote_info\0".as_ptr()) as *const u8), (44 as i32), ((b"%s node:%s lvl:%d cesta_drv_idx:%d DRV BW camnoc[%llu %llu]\0".as_ptr()) as *const u8), identifier, (*(tree_node)).node_name, (*(tree_node)).level_idx, cesta_drv_idx, ((((*((*(tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc, ((((*((*(tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc);
 };
    } else {
        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_tree_vote_info\0".as_ptr()) as *const u8), (49 as i32), ((b"%s node:%s lvl:%d cesta_drv_idx:%d HLOS BW camnoc[%llu]\0".as_ptr()) as *const u8), identifier, (*(tree_node)).node_name, (*(tree_node)).level_idx, cesta_drv_idx, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64));
 };
    }
    if ((ddr_drv_idx) > ((0 as i32))) {
        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_tree_vote_info\0".as_ptr()) as *const u8), (58 as i32), ((b"%s node:%s lvl:%d ddr_drv_idx:%d DRV BW ab[%llu %llu] ib[%llu %llu]\0".as_ptr()) as *const u8), identifier, (*(tree_node)).node_name, (*(tree_node)).level_idx, ddr_drv_idx, ((((*((*(tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ab, ((((*((*(tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ab, ((((*((*(tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ib, ((((*((*(tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ib);
 };
    } else {
        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_tree_vote_info\0".as_ptr()) as *const u8), (64 as i32), ((b"%s node:%s lvl:%d ddr_drv_idx:%d HLOS BW ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), identifier, (*(tree_node)).node_name, (*(tree_node)).level_idx, ddr_drv_idx, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
    }
    if (*(soc_private)).enable_cam_ddr_drv {
        let mut i: i32 = 0 as i32;
        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_tree_vote_info\0".as_ptr()) as *const u8), (72 as i32), ((b"%s node:%s lvl:%d drv_idx:%d cesta_drv_idx:%d ==== printing full node state\0".as_ptr()) as *const u8), identifier, (*(tree_node)).node_name, (*(tree_node)).level_idx, ddr_drv_idx, cesta_drv_idx);
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if ((i) == ((0 as i32))) {
                    { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_tree_vote_info\0".as_ptr()) as *const u8), (82 as i32), ((b"idx[%d] HLOS camnoc[%llu], DDR ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), i, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
                } else {
                    { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_tree_vote_info\0".as_ptr()) as *const u8), (92 as i32), ((b"idx[%d] DRV camnoc[%llu %llu], DDR ab[%llu %llu] ib[%llu %llu]\0".as_ptr()) as *const u8), i, ((((*((*(tree_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).high).camnoc, ((((*((*(tree_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).low).camnoc, ((((*((*(tree_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).high).ab, ((((*((*(tree_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).low).ab, ((((*((*(tree_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).high).ib, ((((*((*(tree_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).low).ib);
 };
                }
            }
        }
    }
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dump_full_tree_state(mut cpas_hw: *mut cam_hw_info, mut identifier: *const u8) {
    let mut j: i32 = 0 as i32;
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut curr_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    if ((((((cpas_dump) as u64)) & ((2 as u64)))) == ((0 as u64))) {
        return;
    }
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_full_tree_state\0".as_ptr()) as *const u8), (108 as i32), ((b"Dumping cpas tree full state start ============== %s\0".as_ptr()) as *const u8), identifier);
 };
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((63 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((j) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            curr_node = (*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((j) as isize));
            if (*(soc_private)).enable_cam_ddr_drv {
                let mut i: i32 = 0 as i32;
                { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_full_tree_state\0".as_ptr()) as *const u8), (131 as i32), ((b"Identifier[%s] node:[%s] cell:%d lvl:%d PortIdx mnoc[%d %d %d %d] camnoc[%d] camnoc_max %d, bus_width:%d, drv_idx:%d\0".as_ptr()) as *const u8), identifier, (*(curr_node)).node_name, (*(curr_node)).cell_idx, (*(curr_node)).level_idx, (*((*(curr_node)).axi_port_idx_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(curr_node)).axi_port_idx_arr).wrapping_offset(((1 as i32)) as isize)), (*((*(curr_node)).axi_port_idx_arr).wrapping_offset(((2 as i32)) as isize)), (*((*(curr_node)).axi_port_idx_arr).wrapping_offset(((3 as i32)) as isize)), (*(curr_node)).camnoc_axi_port_idx, (((*(curr_node)).camnoc_max_needed) as i32), (*(curr_node)).bus_width_factor, (*(curr_node)).drv_voting_idx);
 };
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                        if ((i) == ((0 as i32))) {
                            { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_full_tree_state\0".as_ptr()) as *const u8), (140 as i32), ((b"    idx[%d] HLOS camnoc[%llu], DDR ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), i, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_node)).bw_info).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_node)).bw_info).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_node)).bw_info).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
                        } else {
                            { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_full_tree_state\0".as_ptr()) as *const u8), (150 as i32), ((b"    idx[%d] DRV camnoc[%llu %llu], DDR ab[%llu %llu] ib[%llu %llu]\0".as_ptr()) as *const u8), i, ((((*((*(curr_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).high).camnoc, ((((*((*(curr_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).low).camnoc, ((((*((*(curr_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).high).ab, ((((*((*(curr_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).low).ab, ((((*((*(curr_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).high).ib, ((((*((*(curr_node)).bw_info).wrapping_offset((i) as isize))).drv_vote).low).ib);
 };
                        }
                    }
                }
            } else {
                { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_full_tree_state\0".as_ptr()) as *const u8), (165 as i32), ((b"[%s] Cell[%d] level[%d] PortIdx[%d][%d] camnoc_bw[%d %d %lld %lld] mnoc_bw[%lld %lld]\0".as_ptr()) as *const u8), (*(curr_node)).node_name, (*(curr_node)).cell_idx, (*(curr_node)).level_idx, (*((*(curr_node)).axi_port_idx_arr).wrapping_offset(((0 as i32)) as isize)), (*(curr_node)).camnoc_axi_port_idx, (((*(curr_node)).camnoc_max_needed) as i32), (*(curr_node)).bus_width_factor, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64), ((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64)).wrapping_mul((((*(curr_node)).bus_width_factor) as u64))), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
            }
        }
    }
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_full_tree_state\0".as_ptr()) as *const u8), (169 as i32), ((b"Dumping cpas tree full state end ============== %s\0".as_ptr()) as *const u8), identifier);
 };
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dump_cons_axi_vote_info(mut cpas_client: *const cam_cpas_client, mut identifier: *const u8, mut axi_vote: *mut cam_axi_consolidate_vote) {
    let mut i: i32 = 0 as i32;
    if ((((((cpas_dump) as u64)) & ((1 as u64)))) == ((0 as u64))) {
        return;
    }
    if (((!(!(axi_vote).is_null()))) || ((((*(axi_vote)).num_paths) > ((((15 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_cpas_dump_cons_axi_vote_info\0".as_ptr()) as *const u8), (185 as i32), ((b"Invalid num_paths %d\0".as_ptr()) as *const u8), (if !(axi_vote).is_null() { (*(axi_vote)).num_paths } else { ((((1 as i32)).wrapping_neg()) as u32) }));
 };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(axi_vote)).num_paths))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_cons_axi_vote_info\0".as_ptr()) as *const u8), (201 as i32), ((b"Client [%s][%d] : [%s], Path=[%d] [%d],[HIGH LOW] camnoc[%llu %llu], mnoc_ab[%llu %llu], mnoc_ib[%llu %llu]\0".as_ptr()) as *const u8), (((&raw const ((*(cpas_client)).data).identifier)) as *const u8), ((*(cpas_client)).data).cell_index, identifier, ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type, ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type, ((((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).camnoc, ((((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).camnoc, ((((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ab, ((((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ab, ((((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ib, ((((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ib);
 };
        }
    }
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_dump_axi_vote_info(mut cpas_client: *const cam_cpas_client, mut identifier: *const u8, mut axi_vote: *mut cam_axi_vote) {
    let mut i: i32 = 0 as i32;
    if ((((((cpas_dump) as u64)) & ((1 as u64)))) == ((0 as u64))) {
        return;
    }
    if (((!(!(axi_vote).is_null()))) || ((((*(axi_vote)).num_paths) > ((((15 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_cpas_dump_axi_vote_info\0".as_ptr()) as *const u8), (219 as i32), ((b"Invalid num_paths %d\0".as_ptr()) as *const u8), (if !(axi_vote).is_null() { (*(axi_vote)).num_paths } else { ((((1 as i32)).wrapping_neg()) as u32) }));
 };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(axi_vote)).num_paths))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_dump_axi_vote_info\0".as_ptr()) as *const u8), (233 as i32), ((b"Client [%s][%d] : [%s], Path=[%d] [%d], [%s], camnoc[%llu], mnoc_ab[%llu], mnoc_ib[%llu]\0".as_ptr()) as *const u8), (((&raw const ((*(cpas_client)).data).identifier)) as *const u8), ((*(cpas_client)).data).cell_index, identifier, ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type, ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type, cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level), ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
        }
    }
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_util_debug_parse_data(mut soc_private: *mut cam_cpas_private_soc) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut curr_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    if ((((((cpas_dump) as u64)) & ((1 as u64)))) == ((0 as u64))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((63 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_1;
            }
            curr_node = (*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_debug_parse_data\0".as_ptr()) as *const u8), (258 as i32), ((b"NODE cell_idx: %d, level: %d, name: %s, axi_port_idx: %d, merge_type: %d, parent_name: %s camnoc_max_needed: %d\0".as_ptr()) as *const u8), (*(curr_node)).cell_idx, (*(curr_node)).level_idx, (*(curr_node)).node_name, (*((*(curr_node)).axi_port_idx_arr).wrapping_offset(((0 as i32)) as isize)), (*(curr_node)).merge_type, (if !((*(curr_node)).parent_node).is_null() { (*((*(curr_node)).parent_node)).node_name } else { ((b"no parent\0".as_ptr()) as *const u8) }), (((*(curr_node)).camnoc_max_needed) as i32));
 };
            if ((*(curr_node)).level_idx) != 0 {
                continue '__kf_loop_1;
            }
            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_debug_parse_data\0".as_ptr()) as *const u8), (266 as i32), ((b"path_type: %d, transac_type: %s drv_voting_idx:%d\0".as_ptr()) as *const u8), (*(curr_node)).path_data_type, cam_cpas_axi_util_trans_type_to_string((*(curr_node)).path_trans_type), (*(curr_node)).drv_voting_idx);
 };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((42 as i32)))) { break '__kf_loop_2; }
                    if (*((((&raw mut (*(curr_node)).constituent_paths)) as *mut bool)).wrapping_offset((j) as isize)) {
                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_debug_parse_data\0".as_ptr()) as *const u8), (270 as i32), ((b"Constituent path: %d\0".as_ptr()) as *const u8), j);
 };
                    }
                }
            }
        }
    }
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_debug_parse_data\0".as_ptr()) as *const u8), (274 as i32), ((b"NUMBER OF NODES PARSED: %d\0".as_ptr()) as *const u8), i);
 };
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_node_tree_cleanup(mut cpas_core: *mut cam_cpas, mut soc_private: *mut cam_cpas_private_soc) -> i32 {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((63 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize))).is_null() {
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).bw_info) as *const core::ffi::c_void)); } } else { { kvfree((((*((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).bw_info) as *const core::ffi::c_void)); } });
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).axi_port_idx_arr) as *const core::ffi::c_void)); } } else { { kvfree((((*((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).axi_port_idx_arr) as *const core::ffi::c_void)); } });
                (*((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_bw_info);
                (*((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).axi_port_idx_arr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                of_node_put((*((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).tree_dev_node);
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            if !((*((((&raw mut (*(soc_private)).level_node)) as *mut *mut device_node)).wrapping_offset((i) as isize))).is_null() {
                of_node_put((*((((&raw mut (*(soc_private)).level_node)) as *mut *mut device_node)).wrapping_offset((i) as isize)));
                (*((((&raw mut (*(soc_private)).level_node)) as *mut *mut device_node)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            }
        }
    }
    if !((*(soc_private)).camera_bus_node).is_null() {
        of_node_put((*(soc_private)).camera_bus_node);
        (*(soc_private)).camera_bus_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    }
    mutex_destroy((((&raw mut (*(cpas_core)).tree_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 311
unsafe extern "C" fn cam_cpas_util_path_type_to_idx(mut path_data_type: *mut u32) -> i32 {
    if (((*(path_data_type))) >= ((((256 as i32)) as u32))) {
        (*(path_data_type)) = (((((32 as i32)) as u32)).wrapping_add({ let __a: u32 = (*(path_data_type)); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
    } else {
        { let __lp = (path_data_type) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
    }
    if (((*(path_data_type))) >= ((((42 as i32)) as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_path_type_to_idx\0".as_ptr()) as *const u8), (322 as i32), ((b"index Invalid: %u\0".as_ptr()) as *const u8), (*(path_data_type)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 329
unsafe extern "C" fn cam_cpas_update_camnoc_node(mut cpas_core: *mut cam_cpas, mut curr_node: *mut device_node, mut cpas_node_ptr: *mut cam_cpas_tree_node, mut camnoc_idx: *mut i32) -> i32 {
    let mut camnoc_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    camnoc_node = of_find_node_by_name(curr_node, ((b"qcom,axi-port-camnoc\0".as_ptr()) as *const u8));
    if !(camnoc_node).is_null() {
        if (((*(camnoc_idx))) >= ((6 as i32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_camnoc_node\0".as_ptr()) as *const u8), (345 as i32), ((b"CAMNOC axi index overshoot %d\0".as_ptr()) as *const u8), (*(camnoc_idx)));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset(((*(camnoc_idx))) as isize))).axi_port_node = camnoc_node;
        rc = of_property_read_string(((curr_node) as *const device_node), ((b"qcom,axi-port-name\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset(((*(camnoc_idx))) as isize))).axi_port_name)) as *mut *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_camnoc_node\0".as_ptr()) as *const u8), (360 as i32), ((b"fail to read camnoc-port-name rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        (*(cpas_node_ptr)).camnoc_axi_port_idx = (*(camnoc_idx));
        { let __lp = ((&raw mut (*(cpas_core)).num_camnoc_axi_ports)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = (camnoc_idx) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return (0 as i32);
}

// source line 370
unsafe extern "C" fn cam_cpas_parse_mnoc_node(mut cpas_core: *mut cam_cpas, mut soc_private: *mut cam_cpas_private_soc, mut curr_node_ptr: *mut cam_cpas_tree_node, mut mnoc_node: *mut device_node, mut mnoc_idx: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ib_voting_needed: bool = false;
    let mut src_args: of_phandle_args = core::mem::zeroed::<of_phandle_args>();
    let mut dst_args: of_phandle_args = core::mem::zeroed::<of_phandle_args>();
    let mut curr_axi_port: *mut cam_cpas_axi_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port);
    '__lbl_err: {
        rc = (0 as i32);
        ib_voting_needed = ((0 as i32)) != 0;
        src_args = { let mut __init: of_phandle_args = core::mem::zeroed();
__init.np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
__init };
        dst_args = { let mut __init: of_phandle_args = core::mem::zeroed();
__init.np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
__init };
        ib_voting_needed = of_property_read_bool((((*(curr_node_ptr)).tree_dev_node) as *const device_node), ((b"ib-bw-voting-needed\0".as_ptr()) as *const u8));
        (*(curr_node_ptr)).is_rt_node = of_property_read_bool((((*(curr_node_ptr)).tree_dev_node) as *const device_node), ((b"rt-axi-port\0".as_ptr()) as *const u8));
        if (*(soc_private)).bus_icc_based {
            if (*(soc_private)).use_cam_icc_path_str {
                count = of_property_count_strings(((mnoc_node) as *const device_node), ((b"cam-icc-path-names\0".as_ptr()) as *const u8));
            } else {
                count = of_property_count_strings(((mnoc_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8));
            }
            if ((count) <= ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (391 as i32), ((b"Missing icc info for camera bus nodes count: %d\0".as_ptr()) as *const u8), count);
 };
                return ((22 as i32)).wrapping_neg();
            } else {
                if ((count) > ((4 as i32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (395 as i32), ((b"Number of interconnects %d greater than max ports %d\0".as_ptr()) as *const u8), count, (4 as i32));
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (count))) { break '__kf_loop_1; }
                    if ((((i) > ((0 as i32)))) && ((!((*(soc_private)).enable_cam_ddr_drv)))) {
                        break '__kf_loop_1;
                    }
                    if (((*(mnoc_idx))) >= ((6 as i32))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (404 as i32), ((b"Invalid mnoc index: %d\0".as_ptr()) as *const u8), (*(mnoc_idx)));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    curr_axi_port = (((((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset(((*(mnoc_idx))) as isize))) as *mut cam_cpas_axi_port);
                    (*(curr_axi_port)).axi_port_node = mnoc_node;
                    if (*(soc_private)).use_cam_icc_path_str {
                        rc = of_property_read_string_index(((mnoc_node) as *const device_node), ((b"cam-icc-path-names\0".as_ptr()) as *const u8), i, (((&raw mut (((*(curr_axi_port)).bus_client).common_data).name)) as *mut *const u8));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (417 as i32), ((b"failed to read cam icc name strings mnoc_node: %s i: %d rc=%d\0".as_ptr()) as *const u8), (*(curr_node_ptr)).node_name, i, rc);
 };
                            return rc;
                        }
                    } else {
                        rc = of_property_read_string_index(((mnoc_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), i, (((&raw mut (((*(curr_axi_port)).bus_client).common_data).name)) as *mut *const u8));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (425 as i32), ((b"failed to read interconnect-names rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        if (!(cam_vmrm_proxy_icc_voting_enable())) {
                            rc = of_parse_phandle_with_args(((mnoc_node) as *const device_node), ((b"interconnects\0".as_ptr()) as *const u8), ((b"#interconnect-cells\0".as_ptr()) as *const u8), (((2 as i32)).wrapping_mul(i)), (((&raw mut (src_args))) as *mut of_phandle_args));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (436 as i32), ((b"failed to read axi bus src info rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                            of_node_put((src_args).np);
                            if (((src_args).args_count) != ((1 as i32))) {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (444 as i32), ((b"Invalid number of axi src args: %d\0".as_ptr()) as *const u8), (src_args).args_count);
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                            (((*(curr_axi_port)).bus_client).common_data).src_id = (*((((&raw mut (src_args).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                            rc = of_parse_phandle_with_args(((mnoc_node) as *const device_node), ((b"interconnects\0".as_ptr()) as *const u8), ((b"#interconnect-cells\0".as_ptr()) as *const u8), (((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32))), (((&raw mut (dst_args))) as *mut of_phandle_args));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (456 as i32), ((b"failed to read axi bus dst info rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                            of_node_put((dst_args).np);
                            if (((dst_args).args_count) != ((1 as i32))) {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (464 as i32), ((b"Invalid number of axi dst args: %d\0".as_ptr()) as *const u8), (dst_args).args_count);
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                            (((*(curr_axi_port)).bus_client).common_data).dst_id = (*((((&raw mut (dst_args).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                        }
                    }
                    (((*(curr_axi_port)).bus_client).common_data).num_usecases = (2 as i32);
                    (*(curr_axi_port)).axi_port_name = (((*(curr_axi_port)).bus_client).common_data).name;
                    (*(curr_axi_port)).drv_idx = ((i) as u32);
                    if ((i) > ((0 as i32))) {
                        (((*(curr_axi_port)).bus_client).common_data).is_drv_port = ((1 as i32)) != 0;
                        ((*(curr_axi_port)).curr_bw).vote_type = (((1 as i32)) as u32);
                        ((*(curr_axi_port)).applied_bw).vote_type = (((1 as i32)) as u32);
                        (*(curr_axi_port)).cam_rsc_dev = cam_cpas_get_rsc_dev_for_drv(((((i).wrapping_sub((1 as i32)))) as u32));
                        if (!(!((*(curr_axi_port)).cam_rsc_dev).is_null())) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (486 as i32), ((b"Port[%s][%d] Failed to get rsc device drv_idx:%d\0".as_ptr()) as *const u8), (*(curr_axi_port)).axi_port_name, (*(mnoc_idx)), i);
 };
                            rc = ((19 as i32)).wrapping_neg();
                            break '__lbl_err;
                        }
                    }
                    (*((*(curr_node_ptr)).axi_port_idx_arr).wrapping_offset((i) as isize)) = (*(mnoc_idx));
                    (*(curr_axi_port)).ib_bw_voting_needed = ib_voting_needed;
                    (*(curr_axi_port)).is_rt = (*(curr_node_ptr)).is_rt_node;
                    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (503 as i32), ((b"Adding Bus Client=[%s] : src=%d, dst=%d mnoc_idx:%d\0".as_ptr()) as *const u8), (((*(curr_axi_port)).bus_client).common_data).name, (((*(curr_axi_port)).bus_client).common_data).src_id, (((*(curr_axi_port)).bus_client).common_data).dst_id, (*(mnoc_idx)));
 };
}
 };
                    { let __lp = (mnoc_idx) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { let __lp = ((&raw mut (*(cpas_core)).num_axi_ports)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        } else {
            if (*(soc_private)).enable_cam_ddr_drv {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (509 as i32), ((b"DRV not supported for old bus scaling clients\0".as_ptr()) as *const u8));
 };
                return ((1 as i32)).wrapping_neg();
            }
            if (((*(mnoc_idx))) >= ((6 as i32))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (514 as i32), ((b"Invalid mnoc index: %d\0".as_ptr()) as *const u8), (*(mnoc_idx)));
 };
                return ((22 as i32)).wrapping_neg();
            }
            curr_axi_port = (((((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset(((*(mnoc_idx))) as isize))) as *mut cam_cpas_axi_port);
            (*(curr_axi_port)).axi_port_node = mnoc_node;
            rc = of_property_read_string((((*(curr_node_ptr)).tree_dev_node) as *const device_node), ((b"qcom,axi-port-name\0".as_ptr()) as *const u8), (((&raw mut (((*(curr_axi_port)).bus_client).common_data).name)) as *mut *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_mnoc_node\0".as_ptr()) as *const u8), (525 as i32), ((b"failed to read mnoc-port-name rc=%d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            (*(curr_axi_port)).axi_port_name = (((*(curr_axi_port)).bus_client).common_data).name;
            (*((*(curr_node_ptr)).axi_port_idx_arr).wrapping_offset(((0 as i32)) as isize)) = (*(mnoc_idx));
            (*(curr_axi_port)).ib_bw_voting_needed = ib_voting_needed;
            (*(curr_axi_port)).is_rt = (*(curr_node_ptr)).is_rt_node;
            { let __lp = (mnoc_idx) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(cpas_core)).num_axi_ports)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } // label: err
    return rc;
    0 as i32
}

// source line 542
unsafe extern "C" fn cam_cpas_parse_node_tree(mut cpas_core: *mut cam_cpas, mut of_node: *mut device_node, mut soc_private: *mut cam_cpas_private_soc) -> i32 {
    let mut camera_bus_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut level_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut curr_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut parent_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut mnoc_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut mnoc_idx: i32 = (0 as i32);
    let mut camnoc_idx: i32 = (0 as i32);
    let mut level_idx: i32 = (0 as i32);
    let mut path_idx: u32 = 0 as u32;
    let mut camnoc_max_needed: bool = ((0 as i32)) != 0;
    let mut curr_node_ptr: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut curr_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut client_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut client_idx: u32 = (0 as u32);
    let mut cell_idx: u32 = (0 as u32);
    let mut auto_path_incr: [u32; 43] = { let mut __init: [u32; 43] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut niu_idx: u8 = (0 as u8);
    let mut rc: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_drv_ports: i32 = 0 as i32;
    camera_bus_node = of_get_child_by_name(((of_node) as *const device_node), ((b"camera-bus-nodes\0".as_ptr()) as *const u8));
    if (!(!(camera_bus_node).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (563 as i32), ((b"Camera Bus node not found in cpas DT node\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(soc_private)).camera_bus_node = camera_bus_node;
    {
        level_node = of_get_next_available_child(((camera_bus_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((camera_bus_node) as *const device_node), level_node); level_node = __v; __v }; }
            if !(((level_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            rc = of_property_read_u32(((level_node) as *const device_node), ((b"level-index\0".as_ptr()) as *const u8), (((((&raw mut (level_idx))) as *mut i32)) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (572 as i32), ((b"Error reading level idx rc: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            if ((level_idx) >= ((4 as i32))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (576 as i32), ((b"Invalid level idx: %d\0".as_ptr()) as *const u8), level_idx);
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*((((&raw mut (*(soc_private)).level_node)) as *mut *mut device_node)).wrapping_offset((level_idx) as isize)) = level_node;
        }
    }
    if (*(soc_private)).enable_smart_qos {
        (*((*(soc_private)).smart_qos_info)).num_rt_wr_nius = (0 as u8);
    }
    if (*(soc_private)).enable_cam_ddr_drv {
        num_drv_ports = (4 as i32);
    } else {
        num_drv_ports = (1 as i32);
    }
    {
        level_idx = (3 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = level_idx; let __nv = (__old).wrapping_sub(1); level_idx = __nv; __old }; }
            if !(((level_idx) >= ((0 as i32)))) { break '__kf_loop_2; }
            level_node = (*((((&raw mut (*(soc_private)).level_node)) as *mut *mut device_node)).wrapping_offset((level_idx) as isize));
            if (!(!(level_node).is_null())) {
                continue '__kf_loop_2;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (596 as i32), ((b"Parsing level %d nodes\0".as_ptr()) as *const u8), level_idx);
 };
}
 };
            camnoc_max_needed = of_property_read_bool(((level_node) as *const device_node), ((b"camnoc-max-needed\0".as_ptr()) as *const u8));
            {
                curr_node = of_get_next_available_child(((level_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((level_node) as *const device_node), curr_node); curr_node = __v; __v }; }
                    if !(((curr_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_3; }
                    curr_node_ptr = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((152u64), (3264 as u32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (601 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((152u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((152u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cpas_tree_node);
                    if (!(!(curr_node_ptr).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(curr_node_ptr)).tree_dev_node = curr_node;
                    rc = of_property_read_u32(((curr_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).cell_idx)) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (609 as i32), ((b"Node index not found\0".as_ptr()) as *const u8));
 };
                        return rc;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (614 as i32), ((b"Parsing Node with cell index %d\0".as_ptr()) as *const u8), (*(curr_node_ptr)).cell_idx);
 };
}
 };
                    if (((*(curr_node_ptr)).cell_idx) >= ((((63 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (618 as i32), ((b"Invalid cell idx: %d\0".as_ptr()) as *const u8), (*(curr_node_ptr)).cell_idx);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset(((*(curr_node_ptr)).cell_idx) as isize)) = curr_node_ptr;
                    (*(curr_node_ptr)).level_idx = level_idx;
                    rc = of_property_read_string(((curr_node) as *const device_node), ((b"node-name\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).node_name)) as *mut *const u8));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (628 as i32), ((b"failed to read node-name rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                    (*(curr_node_ptr)).bw_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((56u64)).wrapping_mul(((num_drv_ports) as u64))), (3264 as u32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (634 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((56u64)).wrapping_mul(((num_drv_ports) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((56u64)).wrapping_mul(((num_drv_ports) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cpas_axi_bw_info);
                    if (!(!((*(curr_node_ptr)).bw_info).is_null())) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (636 as i32), ((b"Failed in allocating memory for bw info\0".as_ptr()) as *const u8));
 };
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(curr_node_ptr)).axi_port_idx_arr = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((4u64)).wrapping_mul(((num_drv_ports) as u64))), (3264 as u32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (642 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((4u64)).wrapping_mul(((num_drv_ports) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((4u64)).wrapping_mul(((num_drv_ports) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut i32);
                    if (!(!((*(curr_node_ptr)).axi_port_idx_arr).is_null())) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (644 as i32), ((b"Failed in allocating memory for port indices\0".as_ptr()) as *const u8));
 };
                        return ((12 as i32)).wrapping_neg();
                    }
                    if ((((((((*(soc_private)).enable_smart_qos) as i32)) != 0) && (((level_idx) == ((1 as i32)))))) && ((((of_property_read_bool(((curr_node) as *const device_node), ((b"rt-wr-niu\0".as_ptr()) as *const u8))) as i32)) != 0)) {
                        rc = of_property_read_u32(((curr_node) as *const device_node), ((b"priority-lut-low-offset\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).pri_lut_low_offset)) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (654 as i32), ((b"Invalid priority low offset rc %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        rc = of_property_read_u32(((curr_node) as *const device_node), ((b"priority-lut-high-offset\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).pri_lut_high_offset)) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (661 as i32), ((b"Invalid priority high offset rc %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        rc = of_property_read_u32(((curr_node) as *const device_node), ((b"niu-size\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).niu_size)) as *mut u32));
                        if (((rc) != 0) || ((!(((*(curr_node_ptr)).niu_size) != 0)))) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (668 as i32), ((b"Invalid niu size rc %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        niu_idx = (*((*(soc_private)).smart_qos_info)).num_rt_wr_nius;
                        if ((((niu_idx) as i32)) >= ((10 as i32))) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (675 as i32), ((b"Invalid number of level1 nodes %d\0".as_ptr()) as *const u8), (((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((niu_idx) as isize)) = curr_node_ptr;
                        { let __lp = ((&raw mut (*((*(soc_private)).smart_qos_info)).num_rt_wr_nius)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (686 as i32), ((b"level1[%d] : Node %s idx %d priority offset 0x%x, NIU size %dKB\0".as_ptr()) as *const u8), ((niu_idx) as i32), (*(curr_node_ptr)).node_name, (*(curr_node_ptr)).cell_idx, (*(curr_node_ptr)).pri_lut_low_offset, (*(curr_node_ptr)).niu_size);
 };
}
 };
                    }
                    (*(curr_node_ptr)).camnoc_max_needed = camnoc_max_needed;
                    rc = of_property_read_u32(((curr_node) as *const device_node), ((b"bus-width-factor\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).bus_width_factor)) as *mut u32));
                    if (rc) != 0 {
                        (*(curr_node_ptr)).bus_width_factor = (((1 as i32)) as u32);
                    }
                    rc = of_property_read_u32(((curr_node) as *const device_node), ((b"traffic-merge-type\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).merge_type)) as *mut u32));
                    if (rc) != 0 {
                        (*(curr_node_ptr)).merge_type = (0 as u32);
                    }
                    {
                        j = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (num_drv_ports))) { break '__kf_loop_4; }
                            (*((*(curr_node_ptr)).axi_port_idx_arr).wrapping_offset((j) as isize)) = ((1 as i32)).wrapping_neg();
                        }
                    }
                    mnoc_node = of_get_child_by_name(((curr_node) as *const device_node), ((b"qcom,axi-port-mnoc\0".as_ptr()) as *const u8));
                    if !(mnoc_node).is_null() {
                        rc = cam_cpas_parse_mnoc_node(cpas_core, soc_private, curr_node_ptr, mnoc_node, (((&raw mut (mnoc_idx))) as *mut i32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (709 as i32), ((b"failed to parse mnoc node info rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                    }
                    if (!((*(soc_private)).control_camnoc_axi_clk)) {
                        rc = cam_cpas_update_camnoc_node(cpas_core, curr_node, curr_node_ptr, (((&raw mut (camnoc_idx))) as *mut i32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (719 as i32), ((b"failed to parse camnoc node info rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                    }
                    if ((level_idx) == ((0 as i32))) {
                        let mut traffic_data_found: bool = ((0 as i32)) != 0;
                        let mut constituent_path_found: bool = ((0 as i32)) != 0;
                        traffic_data_found = ((if !(of_find_property(((curr_node) as *const device_node), ((b"traffic-data\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
                        constituent_path_found = ((if !(of_find_property(((curr_node) as *const device_node), ((b"constituent-paths\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
                        if (((!(traffic_data_found))) && ((!(constituent_path_found)))) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (738 as i32), ((b"Essential path identifier property missing, traffic-data:%s constituent-paths:%s\0".as_ptr()) as *const u8), (if (((traffic_data_found) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (((constituent_path_found) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = of_property_read_string(((curr_node) as *const device_node), ((b"client-name\0".as_ptr()) as *const u8), (((&raw mut (client_name))) as *mut *const u8));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (745 as i32), ((b"Client name not found\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = cam_common_util_get_string_index((((&raw mut (*(soc_private)).client_name)) as *mut *const u8), (*(soc_private)).num_clients, client_name, (((&raw mut (client_idx))) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (753 as i32), ((b"client name not found in list: %s\0".as_ptr()) as *const u8), client_name);
 };
                            return rc;
                        }
                        if ((client_idx) >= ((((43 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (759 as i32), ((b"Client idx:%d exceeds max:%d\0".as_ptr()) as *const u8), client_idx, (43 as i32));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = of_property_read_u32(((curr_node) as *const device_node), ((b"traffic-data\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).path_data_type)) as *mut u32));
                        if (((rc) != 0) && ((!(constituent_path_found)))) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (766 as i32), ((b"Path Data type not found\0".as_ptr()) as *const u8));
 };
                            return rc;
                        }
                        if constituent_path_found {
                            (*(curr_node_ptr)).path_data_type = (((((256 as i32)) as u32)).wrapping_add({ let __lp = ((((((&raw mut (auto_path_incr))) as *mut u32)).wrapping_offset((client_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }));
                        }
                        rc = cam_cpas_util_path_type_to_idx((((&raw mut (*(curr_node_ptr)).path_data_type)) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (783 as i32), ((b"Incorrect path type for client: %s\0".as_ptr()) as *const u8), client_name);
 };
                            return rc;
                        }
                        rc = of_property_read_u32(((curr_node) as *const device_node), ((b"traffic-transaction-type\0".as_ptr()) as *const u8), (((&raw mut (*(curr_node_ptr)).path_trans_type)) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (790 as i32), ((b"Path Transac type not found\0".as_ptr()) as *const u8));
 };
                            return rc;
                        }
                        if (((*(curr_node_ptr)).path_trans_type) >= ((((2 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (796 as i32), ((b"Invalid transac type: %d\0".as_ptr()) as *const u8), (*(curr_node_ptr)).path_trans_type);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        count = of_property_count_u32_elems(((curr_node) as *const device_node), ((b"constituent-paths\0".as_ptr()) as *const u8));
                        {
                            i = (0 as i32);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (count))) { break '__kf_loop_5; }
                                rc = of_property_read_u32_index(((curr_node) as *const device_node), ((b"constituent-paths\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut (path_idx))) as *mut u32));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (805 as i32), ((b"No constituent path at %d\0".as_ptr()) as *const u8), i);
 };
                                    return rc;
                                }
                                rc = cam_cpas_util_path_type_to_idx((((&raw mut (path_idx))) as *mut u32));
                                if (rc) != 0 {
                                    return rc;
                                }
                                (*((((&raw mut (*(curr_node_ptr)).constituent_paths)) as *mut bool)).wrapping_offset((path_idx) as isize)) = ((1 as i32)) != 0;
                            }
                        }
                        curr_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_idx) as isize));
                        (*(curr_client)).tree_node_valid = ((1 as i32)) != 0;
                        (*((((((((&raw mut (*(curr_client)).tree_node)) as *mut [*mut cam_cpas_tree_node; 2])).wrapping_offset(((*(curr_node_ptr)).path_data_type) as isize))) as *mut *mut cam_cpas_tree_node)).wrapping_offset(((*(curr_node_ptr)).path_trans_type) as isize)) = curr_node_ptr;
                        if (*(soc_private)).enable_cam_ddr_drv {
                            rc = of_property_read_u32(((curr_node) as *const device_node), ((b"drv-voting-index\0".as_ptr()) as *const u8), (((((&raw mut (*(curr_node_ptr)).drv_voting_idx)) as *mut i32)) as *mut u32));
                            if (rc) != 0 {
                                (*(curr_node_ptr)).merge_type = (0 as u32);
                            }
                            if (((*(curr_node_ptr)).drv_voting_idx) == ((32 as i32))) {
                                (*(curr_client)).is_drv_dyn = ((1 as i32)) != 0;
                            }
                            if ((((((*(curr_client)).is_drv_dyn) as i32)) != 0) && ((((*(curr_node_ptr)).drv_voting_idx) != ((32 as i32))))) {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (835 as i32), ((b"Invalid config for drv dyn client: %s drv_idx: %d\0".as_ptr()) as *const u8), client_name, (*(curr_node_ptr)).drv_voting_idx);
 };
                            }
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (843 as i32), ((b"Node Added: Client[%s] DataType[%d] TransType[%d] DRV idx[%d]\0".as_ptr()) as *const u8), client_name, (*(curr_node_ptr)).path_data_type, (*(curr_node_ptr)).path_trans_type, (*(curr_node_ptr)).drv_voting_idx);
 };
}
 };
                    }
                    if (*(soc_private)).enable_cam_ddr_drv {
                        {
                            j = (1 as i32);
                            let mut __kf_first_6: bool = true;
                            '__kf_loop_6: loop {
                                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < (num_drv_ports))) { break '__kf_loop_6; }
                                ((*((*(curr_node_ptr)).bw_info).wrapping_offset((j) as isize))).vote_type = (((1 as i32)) as u32);
                            }
                        }
                    }
                    parent_node = of_parse_phandle(((curr_node) as *const device_node), ((b"parent-node\0".as_ptr()) as *const u8), (0 as i32));
                    if !(parent_node).is_null() {
                        of_property_read_u32(((parent_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (cell_idx))) as *mut u32));
                        (*(curr_node_ptr)).parent_node = (*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((cell_idx) as isize));
                        (*(curr_node_ptr)).is_rt_node = (*((*(curr_node_ptr)).parent_node)).is_rt_node;
                    } else {
                        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_node_tree\0".as_ptr()) as *const u8), (857 as i32), ((b"no parent node at this level\0".as_ptr()) as *const u8));
 };
}
 };
                    }
                }
            }
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(cpas_core)).tree_lock)) as *mut mutex), ((b"&cpas_core->tree_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    cam_cpas_util_debug_parse_data(soc_private);
    return (0 as i32);
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_get_hw_features(mut pdev: *mut platform_device, mut soc_private: *mut cam_cpas_private_soc) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut fuse: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut fuse_addr: u32 = 0 as u32;
    let mut fuse_mask: u32 = 0 as u32;
    let mut fuse_shift: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut fuse_val: u32 = 0 as u32;
    let mut feature: u32 = 0 as u32;
    let mut enable_type: u32 = 0 as u32;
    let mut hw_map: u32 = 0 as u32;
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_feature: i32 = 0 as i32;
    let mut num_fuse: i32 = 0 as i32;
    let mut feature_info: *mut cam_cpas_feature_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_feature_info);
    '__lbl_end: {
        val = (0 as u32);
        fuse_val = (0 as u32);
        enable_type = (0 as u32);
        hw_map = (0 as u32);
        count = (0 as i32);
        i = (0 as i32);
        j = (0 as i32);
        num_feature = (0 as i32);
        num_fuse = (0 as i32);
        of_node = ((*(pdev)).dev).of_node;
        count = of_property_count_u32_elems(((of_node) as *const device_node), ((b"cam_hw_fuse\0".as_ptr()) as *const u8));
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (882 as i32), ((b"fuse info elements count %d\0".as_ptr()) as *const u8), count);
 };
}
 };
        if ((count) <= ((0 as i32))) {
            break '__lbl_end;
        } else {
            if (({ let __a: i32 = count; let __b: i32 = (5 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as i32))) {
                { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (888 as i32), ((b"fuse entries should be multiple of 5 %d\0".as_ptr()) as *const u8), count);
 };
                break '__lbl_end;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: i32 = ((i).wrapping_add((5 as i32))); i = __v; __v }; }
                if !(((((i).wrapping_add((5 as i32)))) <= (count))) { break '__kf_loop_1; }
                of_property_read_u32_index(((of_node) as *const device_node), ((b"cam_hw_fuse\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut (feature))) as *mut u32));
                of_property_read_u32_index(((of_node) as *const device_node), ((b"cam_hw_fuse\0".as_ptr()) as *const u8), ((((i).wrapping_add((1 as i32)))) as u32), (((&raw mut (fuse_addr))) as *mut u32));
                of_property_read_u32_index(((of_node) as *const device_node), ((b"cam_hw_fuse\0".as_ptr()) as *const u8), ((((i).wrapping_add((2 as i32)))) as u32), (((&raw mut (fuse_mask))) as *mut u32));
                of_property_read_u32_index(((of_node) as *const device_node), ((b"cam_hw_fuse\0".as_ptr()) as *const u8), ((((i).wrapping_add((3 as i32)))) as u32), (((&raw mut (enable_type))) as *mut u32));
                of_property_read_u32_index(((of_node) as *const device_node), ((b"cam_hw_fuse\0".as_ptr()) as *const u8), ((((i).wrapping_add((4 as i32)))) as u32), (((&raw mut (hw_map))) as *mut u32));
                val = (({ let __v = (((fuse_mask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }) as u32);
                if ((val) == ((0 as u32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (906 as i32), ((b"fuse_mask not valid 0x%x\0".as_ptr()) as *const u8), fuse_mask);
 };
                    fuse_shift = (0 as u32);
                } else {
                    fuse_shift = ((val).wrapping_sub((((1 as i32)) as u32)));
                }
                { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (914 as i32), ((b"feature 0x%x addr 0x%x, mask 0x%x, shift 0x%x type 0x%x hw_map 0x%x\0".as_ptr()) as *const u8), feature, fuse_addr, fuse_mask, fuse_shift, enable_type, hw_map);
 };
                fuse = __ioremap_prot(((fuse_addr) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                if !(fuse).is_null() {
                    fuse_val = cam_io_r(fuse);
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) < (num_fuse))) && (((j) < ((32 as i32)))))) { break '__kf_loop_2; }
                            if ((((*((((&raw mut ((*(soc_private)).fuse_info).fuse_val)) as *mut cam_cpas_fuse_value)).wrapping_offset((j) as isize))).fuse_id) == (fuse_addr)) {
                                break '__kf_loop_2;
                            }
                        }
                    }
                    if ((j) >= ((32 as i32))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (927 as i32), ((b"fuse_info array overflow! %d\0".as_ptr()) as *const u8), j);
 };
                        break '__lbl_end;
                    }
                    if ((j) == (num_fuse)) {
                        ((*((((&raw mut ((*(soc_private)).fuse_info).fuse_val)) as *mut cam_cpas_fuse_value)).wrapping_offset((j) as isize))).fuse_id = fuse_addr;
                        ((*((((&raw mut ((*(soc_private)).fuse_info).fuse_val)) as *mut cam_cpas_fuse_value)).wrapping_offset((j) as isize))).fuse_val = fuse_val;
                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (937 as i32), ((b"fuse_addr 0x%x, fuse_val %x\0".as_ptr()) as *const u8), fuse_addr, fuse_val);
 };
                        { let __old = num_fuse; let __nv = (__old).wrapping_add(1); num_fuse = __nv; __old };
                    }
                } else {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (944 as i32), ((b"fuse register io remap failed fuse_addr:0x%x feature0x%x \0".as_ptr()) as *const u8), fuse_addr, feature);
 };
                    if ((((enable_type) == ((((1 as i32)) as u32)))) || (((enable_type) == ((0 as u32))))) {
                        fuse_val = (if (enable_type) != 0 { (!(fuse_mask)) } else { fuse_mask });
                    } else {
                        fuse_val = (0 as u32);
                    }
                }
                if ((num_feature) >= ((10 as i32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (956 as i32), ((b"feature_info array overflow %d\0".as_ptr()) as *const u8), num_feature);
 };
                    break '__lbl_end;
                }
                ((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((num_feature) as isize))).feature = feature;
                ((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((num_feature) as isize))).hw_map = hw_map;
                ((*((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((num_feature) as isize))).r#type = enable_type;
                feature_info = (((((((&raw mut (*(soc_private)).feature_info)) as *mut cam_cpas_feature_info)).wrapping_offset((num_feature) as isize))) as *mut cam_cpas_feature_info);
                if ((enable_type) != ((((2 as i32)) as u32))) {
                    if ((enable_type) == ((((1 as i32)) as u32))) {
                        if (((fuse_val) & (fuse_mask))) != 0 {
                            (*(feature_info)).enable = ((1 as i32)) != 0;
                        } else {
                            (*(feature_info)).enable = ((0 as i32)) != 0;
                        }
                    } else {
                        if ((enable_type) == ((0 as u32))) {
                            if (((fuse_val) & (fuse_mask))) != 0 {
                                (*(feature_info)).enable = ((0 as i32)) != 0;
                            } else {
                                (*(feature_info)).enable = ((1 as i32)) != 0;
                            }
                        } else {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (991 as i32), ((b"Feature type not valid, type: %d\0".as_ptr()) as *const u8), enable_type);
 };
                            break '__lbl_end;
                        }
                    }
                    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (997 as i32), ((b"feature 0x%x enable=%d hw_map=0x%x\0".as_ptr()) as *const u8), (*(feature_info)).feature, (((*(feature_info)).enable) as i32), (*(feature_info)).hw_map);
 };
                } else {
                    (*(feature_info)).value = ((((fuse_val) & (fuse_mask))) >> ((fuse_shift) as u32));
                    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_get_hw_features\0".as_ptr()) as *const u8), (1004 as i32), ((b"feature 0x%x value=0x%x hw_map=0x%x\0".as_ptr()) as *const u8), (*(feature_info)).feature, (*(feature_info)).value, (*(feature_info)).hw_map);
 };
                }
                { let __old = num_feature; let __nv = (__old).wrapping_add(1); num_feature = __nv; __old };
                iounmap(((fuse) as *mut core::ffi::c_void));
            }
        }
    } // label: end
    ((*(soc_private)).fuse_info).num_fuses = ((num_fuse) as u32);
    (*(soc_private)).num_feature_info = ((num_feature) as u32);
    return (0 as i32);
    0 as i32
}

// source line 1017
#[inline(always)]
unsafe extern "C" fn cam_cpas_find_type_from_string(mut cache_name: *const u8) -> i32 {
    if ((strcmp(cache_name, ((b"small-1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        return (0 as i32);
    } else {
        if ((strcmp(cache_name, ((b"small-2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            return (1 as i32);
        } else {
            if ((strcmp(cache_name, ((b"large-1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                return (2 as i32);
            } else {
                if ((strcmp(cache_name, ((b"large-2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                    return (3 as i32);
                } else {
                    if ((strcmp(cache_name, ((b"large-3\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                        return (4 as i32);
                    } else {
                        if ((strcmp(cache_name, ((b"large-4\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                            return (5 as i32);
                        } else {
                            if ((strcmp(cache_name, ((b"ofe_ip\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                return (6 as i32);
                            } else {
                                if ((strcmp(cache_name, ((b"ipe_rt_ip\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                    return (7 as i32);
                                } else {
                                    if ((strcmp(cache_name, ((b"ipe_srt_ip\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                        return (8 as i32);
                                    } else {
                                        if ((strcmp(cache_name, ((b"ipe_rt_rf\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                            return (9 as i32);
                                        } else {
                                            if ((strcmp(cache_name, ((b"ipe_srt_rf\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                return (10 as i32);
                                            } else {
                                                return ((1 as i32)).wrapping_neg();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    0 as i32
}

// source line 1046
#[inline(always)]
unsafe extern "C" fn cam_cpas_is_valid_fw_based_scid(mut r#type: u32) -> bool {
    let mut rc: bool = false;
    match ((r#type) as i128) {
        6 | 7 | 8 | 9 | 10 => '__kf_sw_1: {
            rc = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1067
unsafe extern "C" fn cam_cpas_parse_sys_cache_uids(mut of_node: *mut device_node, mut soc_private: *mut cam_cpas_private_soc) -> i32 {
    let mut r#type: i32 = 0 as i32;
    let mut num_caches: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut scid: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        r#type = ((1 as i32)).wrapping_neg();
        (*(soc_private)).llcc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sys_cache_info);
        (*(soc_private)).num_caches = (0 as u32);
        if cam_presil_mode_enabled() {
            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1079 as i32), ((b"PRESIL parse syscache uids is DISABLED\0".as_ptr()) as *const u8));
 };
            return (0 as i32);
        }
        num_caches = of_property_count_strings(((of_node) as *const device_node), ((b"sys-cache-names\0".as_ptr()) as *const u8));
        if ((num_caches) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1085 as i32), ((b"no cache-names found\0".as_ptr()) as *const u8));
 };
}
 };
            return (0 as i32);
        }
        (*(soc_private)).llcc_info = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_caches) as u64)).wrapping_mul((64u64))), (3264 as u32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1090 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_caches) as u64)).wrapping_mul((64u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_caches) as u64)).wrapping_mul((64u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((num_caches) as u64), (64u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((num_caches) as u64), (64u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut cam_sys_cache_info);
        if (!(!((*(soc_private)).llcc_info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_caches))) { break '__kf_loop_1; }
                rc = of_property_read_string_index(((of_node) as *const device_node), ((b"sys-cache-names\0".as_ptr()) as *const u8), i, (((&raw mut ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).name)) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1098 as i32), ((b"failed to read cache-names at %d\0".as_ptr()) as *const u8), i);
 };
                    break '__lbl_end;
                }
                r#type = cam_cpas_find_type_from_string(((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).name);
                if ((r#type) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1106 as i32), ((b"Unsupported cache found: %s\0".as_ptr()) as *const u8), ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).name);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type = ((r#type) as u32);
                rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"sys-cache-uids\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).uid)) as *mut u32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1117 as i32), ((b"unable to read sys cache uid at index %d\0".as_ptr()) as *const u8), i);
 };
                    break '__lbl_end;
                }
                rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"sys-cache-concur\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).concur)) as *mut u32));
                if ((((rc) < ((0 as i32)))) && ((((cam_cpas_is_valid_fw_based_scid(((r#type) as u32))) as i32)) != 0)) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1126 as i32), ((b"unable to read sys cache concur at index %d cache type = %d\0".as_ptr()) as *const u8), i, r#type);
 };
                    break '__lbl_end;
                } else {
                    if ((rc) < ((0 as i32))) {
                        ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).concur = (((1 as i32)) as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1133 as i32), ((b"read sys cache concur at index %d cache type = %d\0".as_ptr()) as *const u8), i, r#type);
 };
}
 };
                    }
                }
                ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).slic_desc = llcc_slice_getd(((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).uid);
                if IS_ERR_OR_NULL(((((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).slic_desc) as *const core::ffi::c_void)) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1142 as i32), ((b"Failed to get slice desc for uid %u\0".as_ptr()) as *const u8), ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).uid);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                scid = ((llcc_get_slice_id(((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).slic_desc)) as u32);
                ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).scid = ((scid) as i32);
                ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).size = llcc_get_slice_size(((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).slic_desc);
                ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).staling_distance = (0 as u32);
                ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).mode = (1 as i32);
                ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).op_type = (1 as i32);
                { let __lp = ((&raw mut (*(soc_private)).num_caches)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_sys_cache_uids\0".as_ptr()) as *const u8), (1160 as i32), ((b"Cache: %s uid: %u scid: %d size: %zukb\0".as_ptr()) as *const u8), ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).name, ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).uid, scid, ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).size);
 };
}
 };
            }
        }
        return (0 as i32);
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).llcc_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).llcc_info) as *const core::ffi::c_void)); } });
    (*(soc_private)).llcc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sys_cache_info);
    return rc;
    0 as i32
}

// source line 1172
unsafe extern "C" fn cam_cpas_parse_domain_id_mapping(mut of_node: *mut device_node, mut soc_private: *mut cam_cpas_private_soc) -> i32 {
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut domain_id_entry: *mut cam_cpas_domain_id_mapping = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_mapping);
    '__lbl_err: {
        rc = (0 as i32);
        ((*(soc_private)).domain_id_info).num_domain_ids = (0 as u32);
        ((*(soc_private)).domain_id_info).domain_id_supported = ((0 as i32)) != 0;
        ((*(soc_private)).domain_id_info).domain_id_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_mapping);
        count = of_property_count_u32_elems(((of_node) as *const device_node), ((b"domain-id\0".as_ptr()) as *const u8));
        if ((count) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1182 as i32), ((b"No domain-id mapping found, count: %d\0".as_ptr()) as *const u8), count);
 };
}
 };
            return rc;
        }
        if ({ let __a: i32 = count; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1189 as i32), ((b"Mismatch in domain-id mapping, found %d number of entries\0".as_ptr()) as *const u8), count);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        ((*(soc_private)).domain_id_info).num_domain_ids = (({ let __a: i32 = count; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if ((((*(soc_private)).domain_id_info).num_domain_ids) > ((((5 as i32)) as u32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1199 as i32), ((b"Number of domain id types: %u more than supported: %d\0".as_ptr()) as *const u8), ((*(soc_private)).domain_id_info).num_domain_ids, (5 as i32));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        ((*(soc_private)).domain_id_info).domain_id_entries = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((((*(soc_private)).domain_id_info).num_domain_ids) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1206 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((((*(soc_private)).domain_id_info).num_domain_ids) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((((*(soc_private)).domain_id_info).num_domain_ids) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((((*(soc_private)).domain_id_info).num_domain_ids) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((((*(soc_private)).domain_id_info).num_domain_ids) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut cam_cpas_domain_id_mapping);
        if (!(!(((*(soc_private)).domain_id_info).domain_id_entries).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1210 as i32), ((b"Error allocating memory for %u domain-id mapping(s)\0".as_ptr()) as *const u8), ((*(soc_private)).domain_id_info).num_domain_ids);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(soc_private)).domain_id_info).num_domain_ids))) { break '__kf_loop_1; }
                domain_id_entry = ((((((*(soc_private)).domain_id_info).domain_id_entries).wrapping_offset((i) as isize))) as *mut cam_cpas_domain_id_mapping);
                rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"domain-id\0".as_ptr()) as *const u8), ((((i).wrapping_mul((2 as i32)))) as u32), (((&raw mut (*(domain_id_entry)).domain_type)) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1222 as i32), ((b"Error reading domain-id type entry at pos %d\0".as_ptr()) as *const u8), i);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                if (((*(domain_id_entry)).domain_type) > ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1229 as i32), ((b"Unexpected domain id type: %u\0".as_ptr()) as *const u8), (*(domain_id_entry)).domain_type);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"domain-id\0".as_ptr()) as *const u8), ((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as u32), (((&raw mut (*(domain_id_entry)).mapping_id)) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1237 as i32), ((b"Error reading domain-id mapping id at pos %d\0".as_ptr()) as *const u8), i);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_parse_domain_id_mapping\0".as_ptr()) as *const u8), (1243 as i32), ((b"Domain-id type: %u, mapping: %u at pos: %d\0".as_ptr()) as *const u8), (*(domain_id_entry)).domain_type, (*(domain_id_entry)).mapping_id, i);
 };
}
 };
            }
        }
        ((*(soc_private)).domain_id_info).domain_id_supported = ((1 as i32)) != 0;
        return rc;
    } // label: err
    ((*(soc_private)).domain_id_info).num_domain_ids = (0 as u32);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(soc_private)).domain_id_info).domain_id_entries) as *const core::ffi::c_void)); } } else { { kvfree(((((*(soc_private)).domain_id_info).domain_id_entries) as *const core::ffi::c_void)); } });
    ((*(soc_private)).domain_id_info).domain_id_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_mapping);
    return rc;
    0 as i32
}

// source line 1258
unsafe extern "C" fn cam_cpas_get_domain_id_support_clks(mut of_node: *mut device_node, mut soc_info: *mut cam_hw_soc_info, mut soc_private: *mut cam_cpas_private_soc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut domain_id_clks: *mut cam_cpas_domain_id_support_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_support_clks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        rc = (0 as i32);
        (*(soc_private)).domain_id_clks = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1265 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cpas_domain_id_support_clks);
        if (!(!((*(soc_private)).domain_id_clks).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1267 as i32), ((b"Failed in allocating memory for domain_id_clk\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        domain_id_clks = (*(soc_private)).domain_id_clks;
        count = of_property_count_strings(((of_node) as *const device_node), ((b"domain-id-support-clks\0".as_ptr()) as *const u8));
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1274 as i32), ((b"Domain-id clk count: %d\0".as_ptr()) as *const u8), count);
 };
}
 };
        if ((count) > ((7 as i32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1276 as i32), ((b"Invalid cnt of clocks, count: %d\0".as_ptr()) as *const u8), count);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if ((count) <= ((0 as i32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1281 as i32), ((b"No domain-id clk found\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(domain_id_clks)).number_clks = count;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                rc = of_property_read_string_index(((of_node) as *const device_node), ((b"domain-id-support-clks\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(domain_id_clks)).clk_names)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1294 as i32), ((b"Failed reading domain-id clk name at i: %d, total clks: %d\0".as_ptr()) as *const u8), i, count);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                rc = cam_soc_util_get_option_clk_by_name(soc_info, (*((((&raw mut (*(domain_id_clks)).clk_names)) as *mut *const u8)).wrapping_offset((i) as isize)), (((((((&raw mut (*(domain_id_clks)).clk_idx)) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1304 as i32), ((b"Failed reading domain-id clk %s at i: %d, total clks; %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(domain_id_clks)).clk_names)) as *mut *const u8)).wrapping_offset((i) as isize)), i, count);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_domain_id_support_clks\0".as_ptr()) as *const u8), (1310 as i32), ((b"Domain-id-clk %s with clk index %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(domain_id_clks)).clk_names)) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (*(domain_id_clks)).clk_idx)) as *mut i32)).wrapping_offset((i) as isize)));
 };
}
 };
            }
        }
        return rc;
    } // label: err
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((domain_id_clks) as *const core::ffi::c_void)); } } else { { kvfree(((domain_id_clks) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_get_custom_dt_info(mut cpas_hw: *mut cam_hw_info, mut pdev: *mut platform_device, mut soc_private: *mut cam_cpas_private_soc) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut src_args: of_phandle_args = core::mem::zeroed::<of_phandle_args>();
    let mut dst_args: of_phandle_args = core::mem::zeroed::<of_phandle_args>();
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_bw_values: i32 = 0 as i32;
    let mut num_levels: i32 = 0 as i32;
    let mut cam_drv_en_mask_val: u32 = 0 as u32;
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut ahb_bus_client_ab: u32 = 0 as u32;
    let mut ahb_bus_client_ib: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ahb_string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut value: u32 = 0 as u32;
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut port_idx: i32 = 0 as i32;
    let mut rt_port_exists: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                src_args = { let mut __init: of_phandle_args = core::mem::zeroed();
__init.np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
__init };
                dst_args = { let mut __init: of_phandle_args = core::mem::zeroed();
__init.np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
__init };
                count = (0 as i32);
                i = (0 as i32);
                rc = (0 as i32);
                num_bw_values = (0 as i32);
                num_levels = (0 as i32);
                cam_drv_en_mask_val = (0 as u32);
                cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
                ahb_bus_client_ab = (0 as u32);
                ahb_bus_client_ib = (0 as u32);
                if (((!(!(soc_private).is_null()))) || ((!(!(pdev).is_null())))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1333 as i32), ((b"invalid input arg %pK %pK\0".as_ptr()) as *const u8), soc_private, pdev);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                of_node = ((*(pdev)).dev).of_node;
                rc = of_property_read_string(((of_node) as *const device_node), ((b"arch-compat\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).arch_compat)) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1343 as i32), ((b"device %s failed to read arch-compat\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                    return rc;
                }
                cam_cpas_get_hw_features(pdev, soc_private);
                rc = cam_cpas_parse_domain_id_mapping(of_node, soc_private);
                if (rc) != 0 {
                    return rc;
                }
                if ((((((*(soc_private)).domain_id_info).domain_id_supported) as i32)) == ((0 as i32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1356 as i32), ((b"Domain ID configuration is expected for this target\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(soc_private)).camnoc_axi_min_ib_bw = (0 as u64);
                rc = of_property_read_u64(((of_node) as *const device_node), ((b"camnoc-axi-min-ib-bw\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).camnoc_axi_min_ib_bw)) as *mut u64));
                if ((rc) == (((75 as i32)).wrapping_neg())) {
                    (*(soc_private)).camnoc_axi_min_ib_bw = (0 as u64);
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"camnoc-axi-min-ib-bw\0".as_ptr()) as *const u8), (((((&raw mut (*(soc_private)).camnoc_axi_min_ib_bw)) as *mut u64)) as *mut u32));
                }
                if (rc) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1371 as i32), ((b"failed to read camnoc-axi-min-ib-bw rc:%d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    (*(soc_private)).camnoc_axi_min_ib_bw = (3000000000 as u64);
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1375 as i32), ((b"camnoc-axi-min-ib-bw = %llu\0".as_ptr()) as *const u8), (*(soc_private)).camnoc_axi_min_ib_bw);
 };
}
 };
                rc = of_property_read_u64(((of_node) as *const device_node), ((b"cam-max-rt-axi-bw\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).cam_max_rt_axi_bw)) as *mut u64));
                if (rc) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1379 as i32), ((b"failed to read cam-max-rt-axi-bw rc:%d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    (*(soc_private)).cam_max_rt_axi_bw = (0 as u64);
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1383 as i32), ((b"cam-max-rt-axi-bw = %llu\0".as_ptr()) as *const u8), (*(soc_private)).cam_max_rt_axi_bw);
 };
}
 };
                (*(soc_private)).client_id_based = of_property_read_bool(((of_node) as *const device_node), ((b"client-id-based\0".as_ptr()) as *const u8));
                (*(soc_private)).bus_icc_based = of_property_read_bool(((of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8));
                if (!((*(soc_private)).bus_icc_based)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(soc_private)).use_cam_icc_path_str = of_property_read_bool(((of_node) as *const device_node), ((b"cam-icc-path-names\0".as_ptr()) as *const u8));
                if (*(soc_private)).use_cam_icc_path_str {
                    rc = of_property_read_string(((of_node) as *const device_node), ((b"cam-icc-path-names\0".as_ptr()) as *const u8), (((&raw mut (((*(cpas_core)).ahb_bus_client).common_data).name)) as *mut *const u8));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1396 as i32), ((b"device %s failed to read ahb cam-icc-path-names\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                        return rc;
                    }
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                rc = of_property_read_string(((of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), (((&raw mut (((*(cpas_core)).ahb_bus_client).common_data).name)) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1407 as i32), ((b"device %s failed to read ahb interconnect-names\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                    return rc;
                }
                if (!(cam_vmrm_proxy_icc_voting_enable())) {
                    rc = of_parse_phandle_with_args(((of_node) as *const device_node), ((b"interconnects\0".as_ptr()) as *const u8), ((b"#interconnect-cells\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (src_args))) as *mut of_phandle_args));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1417 as i32), ((b"device %s failed to read ahb bus src info\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                        return rc;
                    }
                    of_node_put((src_args).np);
                    if (((src_args).args_count) != ((1 as i32))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1424 as i32), ((b"Invalid number of ahb src args: %d\0".as_ptr()) as *const u8), (src_args).args_count);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    (((*(cpas_core)).ahb_bus_client).common_data).src_id = (*((((&raw mut (src_args).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    rc = of_parse_phandle_with_args(((of_node) as *const device_node), ((b"interconnects\0".as_ptr()) as *const u8), ((b"#interconnect-cells\0".as_ptr()) as *const u8), (1 as i32), (((&raw mut (dst_args))) as *mut of_phandle_args));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1434 as i32), ((b"device %s failed to read ahb bus dst info\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                        return rc;
                    }
                    of_node_put((dst_args).np);
                    if (((dst_args).args_count) != ((1 as i32))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1441 as i32), ((b"Invalid number of ahb dst args: %d\0".as_ptr()) as *const u8), (dst_args).args_count);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    (((*(cpas_core)).ahb_bus_client).common_data).dst_id = (*((((&raw mut (dst_args).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: parse_ahb_table
            1 => {
                rc = of_property_read_u32(((of_node) as *const device_node), ((b"cam-ahb-num-cases\0".as_ptr()) as *const u8), (((((&raw mut (((*(cpas_core)).ahb_bus_client).common_data).num_usecases)) as *mut i32)) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1454 as i32), ((b"device %s failed to read ahb num usecases\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                    return rc;
                }
                if (((((*(cpas_core)).ahb_bus_client).common_data).num_usecases) > ((9 as i32))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1461 as i32), ((b"Invalid number of usecases: %d\0".as_ptr()) as *const u8), (((*(cpas_core)).ahb_bus_client).common_data).num_usecases);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                num_bw_values = of_property_count_u32_elems(((of_node) as *const device_node), ((b"cam-ahb-bw-KBps\0".as_ptr()) as *const u8));
                if ((num_bw_values) <= ((0 as i32))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1467 as i32), ((b"Error counting ahb bw values\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1471 as i32), ((b"AHB: num bw values %d\0".as_ptr()) as *const u8), num_bw_values);
 };
}
 };
                num_levels = { let __a: i32 = num_bw_values; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
                if ((num_levels) != ((((*(cpas_core)).ahb_bus_client).common_data).num_usecases)) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1476 as i32), ((b"Invalid number of levels: %d\0".as_ptr()) as *const u8), { let __a: i32 = num_bw_values; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
                    return ((22 as i32)).wrapping_neg();
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num_levels))) { break '__kf_loop_1; }
                        rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"cam-ahb-bw-KBps\0".as_ptr()) as *const u8), ((((i).wrapping_mul((2 as i32)))) as u32), (((&raw mut (ahb_bus_client_ab))) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1484 as i32), ((b"Error reading ab bw value, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        ((*((((&raw mut (((*(cpas_core)).ahb_bus_client).common_data).bw_pair)) as *mut cam_soc_bus_client_ab_ib)).wrapping_offset((i) as isize))).ab = ((ahb_bus_client_ab) as u64);
                        rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"cam-ahb-bw-KBps\0".as_ptr()) as *const u8), ((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as u32), (((&raw mut (ahb_bus_client_ib))) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1493 as i32), ((b"Error reading ib bw value, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        ((*((((&raw mut (((*(cpas_core)).ahb_bus_client).common_data).bw_pair)) as *mut cam_soc_bus_client_ab_ib)).wrapping_offset((i) as isize))).ib = ((ahb_bus_client_ib) as u64);
                        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1501 as i32), ((b"AHB: Level: %d, ab_value %llu, ib_value: %llu\0".as_ptr()) as *const u8), i, ((*((((&raw mut (((*(cpas_core)).ahb_bus_client).common_data).bw_pair)) as *mut cam_soc_bus_client_ab_ib)).wrapping_offset((i) as isize))).ab, ((*((((&raw mut (((*(cpas_core)).ahb_bus_client).common_data).bw_pair)) as *mut cam_soc_bus_client_ab_ib)).wrapping_offset((i) as isize))).ib);
 };
}
 };
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                count = of_property_count_strings(((of_node) as *const device_node), ((b"client-names\0".as_ptr()) as *const u8));
                if ((count) <= ((0 as i32))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1507 as i32), ((b"no client-names found\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if ((count) > ((43 as i32))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1511 as i32), ((b"Number of clients %d greater than max %d\0".as_ptr()) as *const u8), count, (43 as i32));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                (*(soc_private)).num_clients = ((count) as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1519 as i32), ((b"arch-compat=%s, client_id_based = %d, num_clients=%d\0".as_ptr()) as *const u8), (*(soc_private)).arch_compat, (((*(soc_private)).client_id_based) as i32), (*(soc_private)).num_clients);
 };
}
 };
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(soc_private)).num_clients))) { break '__kf_loop_2; }
                        rc = of_property_read_string_index(((of_node) as *const device_node), ((b"client-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(soc_private)).client_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1525 as i32), ((b"no client-name at cnt=%d\0".as_ptr()) as *const u8), i);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1712u64), (3264 as u32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1530 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((1712u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((1712u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cpas_client);
                        if (!(!((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize))).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1537 as i32), ((b"Client[%d] : %s\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(soc_private)).client_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    }
                }
                (*(soc_private)).control_camnoc_axi_clk = of_property_read_bool(((of_node) as *const device_node), ((b"control-camnoc-axi-clk\0".as_ptr()) as *const u8));
                if (((((*(soc_private)).control_camnoc_axi_clk) as i32)) == ((1 as i32))) {
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"camnoc-bus-width\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).camnoc_bus_width)) as *mut u32));
                    if (((rc) != 0) || ((((*(soc_private)).camnoc_bus_width) == ((0 as u32))))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1548 as i32), ((b"Bus width not found rc=%d, %d\0".as_ptr()) as *const u8), rc, (*(soc_private)).camnoc_bus_width);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if (of_property_read_u32(((of_node) as *const device_node), ((b"camnoc-axi-clk-bw-margin-perc\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).camnoc_axi_clk_bw_margin)) as *mut u32))) != 0 {
                        (*(soc_private)).camnoc_axi_clk_bw_margin = (0 as u32);
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1565 as i32), ((b"control_camnoc_axi_clk=%d, width=%d, margin=%d\0".as_ptr()) as *const u8), (((*(soc_private)).control_camnoc_axi_clk) as i32), (*(soc_private)).camnoc_bus_width, (*(soc_private)).camnoc_axi_clk_bw_margin);
 };
}
 };
                count = of_property_count_u32_elems(((of_node) as *const device_node), ((b"vdd-corners\0".as_ptr()) as *const u8));
                if ((((((count) > ((0 as i32)))) && (((count) <= ((16 as i32)))))) && (((of_property_count_strings(((of_node) as *const device_node), ((b"vdd-corner-ahb-mapping\0".as_ptr()) as *const u8))) == (count)))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (count))) { break '__kf_loop_3; }
                            rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"vdd-corners\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut ((*((((&raw mut (*(soc_private)).vdd_ahb)) as *mut cam_cpas_vdd_ahb_mapping)).wrapping_offset((i) as isize))).vdd_corner)) as *mut u32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1578 as i32), ((b"vdd-corners failed at index=%d\0".as_ptr()) as *const u8), i);
 };
                                rc = ((19 as i32)).wrapping_neg();
                                __kforge_lbl = 5; continue '__kforge_sm;
                            }
                            rc = of_property_read_string_index(((of_node) as *const device_node), ((b"vdd-corner-ahb-mapping\0".as_ptr()) as *const u8), i, (((&raw mut (ahb_string))) as *mut *const u8));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1587 as i32), ((b"no ahb-mapping at index=%d\0".as_ptr()) as *const u8), i);
 };
                                rc = ((19 as i32)).wrapping_neg();
                                __kforge_lbl = 5; continue '__kforge_sm;
                            }
                            rc = cam_soc_util_get_level_from_string(ahb_string, (((&raw mut ((*((((&raw mut (*(soc_private)).vdd_ahb)) as *mut cam_cpas_vdd_ahb_mapping)).wrapping_offset((i) as isize))).ahb_level)) as *mut u32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1596 as i32), ((b"invalid ahb-string at index=%d\0".as_ptr()) as *const u8), i);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                __kforge_lbl = 5; continue '__kforge_sm;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1604 as i32), ((b"Vdd-AHB mapping [%d] : [%d] [%s] [%d]\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(soc_private)).vdd_ahb)) as *mut cam_cpas_vdd_ahb_mapping)).wrapping_offset((i) as isize))).vdd_corner, ahb_string, ((*((((&raw mut (*(soc_private)).vdd_ahb)) as *mut cam_cpas_vdd_ahb_mapping)).wrapping_offset((i) as isize))).ahb_level);
 };
}
 };
                        }
                    }
                    (*(soc_private)).num_vdd_ahb_mapping = ((count) as u32);
                }
                (*(soc_private)).enable_secure_qos_update = of_property_read_bool(((of_node) as *const device_node), ((b"enable-secure-qos-update\0".as_ptr()) as *const u8));
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1613 as i32), ((b"Enable secure qos update: %s\0".as_ptr()) as *const u8), (if ((((*(soc_private)).enable_secure_qos_update) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
                (*(soc_private)).enable_smart_qos = of_property_read_bool(((of_node) as *const device_node), ((b"enable-smart-qos\0".as_ptr()) as *const u8));
                if (*(soc_private)).enable_smart_qos {
                    (*(soc_private)).smart_qos_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((96u64), (3264 as u32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1622 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_cpas_smart_qos_info);
                    if (!(!((*(soc_private)).smart_qos_info).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-priority-min\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1638 as i32), ((b"Invalid min Qos priority rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    (*((*(soc_private)).smart_qos_info)).rt_wr_priority_min = ((value) as u8);
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-priority-max\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1646 as i32), ((b"Invalid max Qos priority rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    (*((*(soc_private)).smart_qos_info)).rt_wr_priority_max = ((value) as u8);
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-priority-clamp\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1654 as i32), ((b"Invalid clamp Qos priority rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    (*((*(soc_private)).smart_qos_info)).rt_wr_priority_clamp = ((value) as u8);
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-slope-factor\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1662 as i32), ((b"Invalid slope factor rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if ((value) > ((((100 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1667 as i32), ((b"Invalid slope factor value %d\0".as_ptr()) as *const u8), value);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 5; continue '__kforge_sm;
                    } else {
                        (*((*(soc_private)).smart_qos_info)).rt_wr_slope_factor = ((value) as u8);
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1678 as i32), ((b"SmartQoS enabled, priority min=%u, max=%u, clamp=%u, slope factor=%u\0".as_ptr()) as *const u8), (((*((*(soc_private)).smart_qos_info)).rt_wr_priority_min) as u32), (((*((*(soc_private)).smart_qos_info)).rt_wr_priority_max) as u32), (((*((*(soc_private)).smart_qos_info)).rt_wr_priority_clamp) as u32), (((*((*(soc_private)).smart_qos_info)).rt_wr_slope_factor) as u32));
 };
}
 };
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-leaststressed-clamp-threshold\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1683 as i32), ((b"Invalid leaststressed clamp threshold rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    (*((*(soc_private)).smart_qos_info)).leaststressed_clamp_th = ((value) as u8);
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-moststressed-clamp-threshold\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1691 as i32), ((b"Invalid moststressed clamp threshold rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    (*((*(soc_private)).smart_qos_info)).moststressed_clamp_th = ((value) as u8);
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1699 as i32), ((b"leaststressed_clamp_th=%u, moststressed_clamp_th=%u\0".as_ptr()) as *const u8), (((*((*(soc_private)).smart_qos_info)).leaststressed_clamp_th) as u32), (((*((*(soc_private)).smart_qos_info)).moststressed_clamp_th) as u32));
 };
}
 };
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-highstress-indicator-threshold\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1704 as i32), ((b"Invalid highstress indicator threshold rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if ((value) > ((((100 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1709 as i32), ((b"Invalid highstress indicator threshold value %d\0".as_ptr()) as *const u8), value);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 5; continue '__kforge_sm;
                    } else {
                        (*((*(soc_private)).smart_qos_info)).highstress_indicator_th = ((value) as u8);
                    }
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-lowstress-indicator-threshold\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1718 as i32), ((b"Invalid lowstress indicator threshold rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if ((value) > ((((100 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1723 as i32), ((b"Invalid lowstress indicator threshold value %d\0".as_ptr()) as *const u8), value);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 5; continue '__kforge_sm;
                    } else {
                        (*((*(soc_private)).smart_qos_info)).lowstress_indicator_th = ((value) as u8);
                    }
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"rt-wr-bw-ratio-scale-factor\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1732 as i32), ((b"Invalid bw ratio scale factor rc %d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    (*((*(soc_private)).smart_qos_info)).bw_ratio_scale_factor = ((value) as u8);
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1741 as i32), ((b"highstress_indicator_th=%u, lowstress_indicator_th=%u, scale factor=%u\0".as_ptr()) as *const u8), (((*((*(soc_private)).smart_qos_info)).highstress_indicator_th) as u32), (((*((*(soc_private)).smart_qos_info)).lowstress_indicator_th) as u32), (((*((*(soc_private)).smart_qos_info)).bw_ratio_scale_factor) as u32));
 };
}
 };
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1743 as i32), ((b"SmartQoS not enabled, use static settings\0".as_ptr()) as *const u8));
 };
}
 };
                    (*(soc_private)).smart_qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_smart_qos_info);
                }
                rc = of_property_read_u32(((of_node) as *const device_node), ((b"enable-cam-drv\0".as_ptr()) as *const u8), (((&raw mut (cam_drv_en_mask_val))) as *mut u32));
                if (!((rc) != 0)) {
                    if (((cam_drv_en_mask_val) & ((((1 as i32)) as u32)))) != 0 {
                        (*(soc_private)).enable_cam_ddr_drv = ((1 as i32)) != 0;
                    }
                    if (((cam_drv_en_mask_val) & ((((2 as i32)) as u32)))) != 0 {
                        if (!((*(soc_private)).enable_cam_ddr_drv)) {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1755 as i32), ((b"DDR DRV needs to be enabled for Clock DRV\0".as_ptr()) as *const u8));
 };
                            rc = ((1 as i32)).wrapping_neg();
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        (*(soc_private)).enable_cam_clk_drv = ((1 as i32)) != 0;
                        rc = cam_soc_util_cesta_populate_crm_device();
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1764 as i32), ((b"Failed to populate cam cesta crm device rc %d\0".as_ptr()) as *const u8), rc);
 };
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1772 as i32), ((b"enable_cam_ddr_drv %d enable_cam_clk_drv %d cam_drv_en_mask_val %d\0".as_ptr()) as *const u8), (((*(soc_private)).enable_cam_ddr_drv) as i32), (((*(soc_private)).enable_cam_clk_drv) as i32), cam_drv_en_mask_val);
 };
}
 };
                rc = cam_cpas_parse_node_tree(cpas_core, of_node, soc_private);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1776 as i32), ((b"Node tree parsing failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (*(soc_private)).enable_smart_qos {
                    rt_port_exists = ((0 as i32)) != 0;
                    if (((((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)) == ((0 as i32)))) || ((((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)) > ((10 as i32))))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1789 as i32), ((b"Invalid number of level1 nodes %d\0".as_ptr()) as *const u8), (((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    {
                        port_idx = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = port_idx; let __nv = (__old).wrapping_add(1); port_idx = __nv; __old }; }
                            if !(((((port_idx) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_4; }
                            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1798 as i32), ((b"[%d] : Port[%s] is_rt=%d\0".as_ptr()) as *const u8), port_idx, ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((port_idx) as isize))).axi_port_name, ((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((port_idx) as isize))).is_rt) as i32));
 };
}
 };
                            if ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((port_idx) as isize))).is_rt {
                                rt_port_exists = ((1 as i32)) != 0;
                                break '__kf_loop_4;
                            }
                        }
                    }
                    if (!(rt_port_exists)) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1808 as i32), ((b"RT AXI port not tagged, num ports %d\0".as_ptr()) as *const u8), (*(cpas_core)).num_axi_ports);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                }
                count = of_property_count_u32_elems(((of_node) as *const device_node), ((b"rpmh-bcm-info\0".as_ptr()) as *const u8));
                if ((count) == ((5 as i32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (count))) { break '__kf_loop_5; }
                            rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"rpmh-bcm-info\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1834 as i32), ((b"Incorrect rpmh info at %d, count=%d\0".as_ptr()) as *const u8), i, count);
 };
                                break '__kf_loop_5;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1838 as i32), ((b"RPMH BCM Info [%d]=0x%x\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
                        }
                    }
                    if (rc) != 0 {
                        (*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                    }
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_custom_dt_info\0".as_ptr()) as *const u8), (1845 as i32), ((b"RPMH BCM info not available in DT, count=%d\0".as_ptr()) as *const u8), count);
 };
}
 };
                }
                rc = cam_cpas_parse_sys_cache_uids(of_node, soc_private);
                if (rc) != 0 {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                return (0 as i32);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: cache_parse_fail
            3 => {
                (*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: cleanup_tree
            4 => {
                cam_cpas_node_tree_cleanup(cpas_core, soc_private);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: cleanup_clients
            5 => {
                cam_cpas_util_client_cleanup(cpas_hw);
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1864
unsafe extern "C" fn cam_cpas_soc_fill_irq_data(mut cpas_hw: *mut cam_hw_info, mut soc_info: *mut cam_hw_soc_info, mut irq_data: *mut *mut core::ffi::c_void) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (((*(soc_info)).soc_private) as *mut cam_cpas_private_soc);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
            ((*((*(soc_private)).irq_data).wrapping_offset((i) as isize))).cpas_hw = cpas_hw;
            if (!((strcmp((*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), ((b"cpas_camnoc\0".as_ptr()) as *const u8))) != 0)) {
                ((*((*(soc_private)).irq_data).wrapping_offset((i) as isize))).camnoc_type = (0 as u32);
            } else {
                if (!((strcmp((*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), ((b"cpas_camnoc_rt\0".as_ptr()) as *const u8))) != 0)) {
                    ((*((*(soc_private)).irq_data).wrapping_offset((i) as isize))).camnoc_type = (((1 as i32)) as u32);
                } else {
                    if (!((strcmp((*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), ((b"cpas_camnoc_nrt\0".as_ptr()) as *const u8))) != 0)) {
                        ((*((*(soc_private)).irq_data).wrapping_offset((i) as isize))).camnoc_type = (((2 as i32)) as u32);
                    } else {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_fill_irq_data\0".as_ptr()) as *const u8), (1881 as i32), ((b"Unable to identify interrupt name: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            (*(irq_data).wrapping_offset((i) as isize)) = (((((((*(soc_private)).irq_data).wrapping_offset((i) as isize))) as *mut cam_cpas_soc_irq_data)) as *mut core::ffi::c_void);
        }
    }
    return (0 as i32);
}

// source line 1891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_soc_init_resources(mut soc_info: *mut cam_hw_soc_info, mut irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut irq_data: [*mut core::ffi::c_void; 2] = core::mem::zeroed::<[*mut core::ffi::c_void; 2]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_soc_private: {
        '__lbl_free_irq_data: {
            '__lbl_release_res: {
                rc = (0 as i32);
                irq_data = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
                rc = cam_soc_util_get_dt_properties(soc_info);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1900 as i32), ((b"failed in get_dt_properties, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                if (((((*(soc_info)).irq_count) > ((0 as u32)))) && ((!((irq_handler).is_some())))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1905 as i32), ((b"Invalid IRQ handler\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(soc_info)).soc_private = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1664u64), (3264 as u32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1910 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((1664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((1664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
                if (!(!((*(soc_info)).soc_private).is_null())) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1912 as i32), ((b"Failed to allocate soc private\0".as_ptr()) as *const u8));
 };
                    return ((12 as i32)).wrapping_neg();
                }
                soc_private = (((*(soc_info)).soc_private) as *mut cam_cpas_private_soc);
                rc = cam_cpas_get_custom_dt_info(cpas_hw, (*(soc_info)).pdev, soc_private);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1919 as i32), ((b"failed in get_custom_info, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_soc_private;
                }
                (*(soc_private)).irq_data = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(soc_info)).irq_count) as u64)).wrapping_mul((16u64))), (3264 as u32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1925 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((((((*(soc_info)).irq_count) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((((((*(soc_info)).irq_count) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } }) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kvmalloc_array_node_noprof((((*(soc_info)).irq_count) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kvmalloc_array_node_noprof((((*(soc_info)).irq_count) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } } })) as *mut cam_cpas_soc_irq_data);
                if (!(!((*(soc_private)).irq_data).is_null())) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1927 as i32), ((b"Failed to allocate irq data\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_soc_private;
                }
                rc = cam_cpas_soc_fill_irq_data(cpas_hw, soc_info, (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1934 as i32), ((b"Failed to fill irq data rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_irq_data;
                }
                (*(soc_info)).is_clk_drv_en = (*(soc_private)).enable_cam_clk_drv;
                rc = cam_soc_util_request_platform_resource(soc_info, irq_handler, (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1942 as i32), ((b"failed in request_platform_resource, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_irq_data;
                }
                rc = cam_soc_util_get_option_clk_by_name(soc_info, ((b"cam_icp_clk\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).icp_clk_index)) as *mut i32));
                if (rc) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1949 as i32), ((b"ICP option clk get failed with rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    (*(soc_private)).icp_clk_index = ((1 as i32)).wrapping_neg();
                    rc = (0 as i32);
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1954 as i32), ((b"ICP option clk get success index %d\0".as_ptr()) as *const u8), (*(soc_private)).icp_clk_index);
 };
}
 };
                }
                if ((*(soc_private)).domain_id_info).domain_id_supported {
                    rc = cam_cpas_get_domain_id_support_clks(((*((*(soc_info)).pdev)).dev).of_node, soc_info, soc_private);
                    if (rc) != 0 {
                        break '__lbl_release_res;
                    }
                }
                rc = cam_soc_util_get_reset_resource(soc_info);
                if (rc) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_soc_init_resources\0".as_ptr()) as *const u8), (1966 as i32), ((b"Reset resource get failed rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    rc = (0 as i32);
                }
                return rc;
            } // label: release_res
            cam_soc_util_release_platform_resource(soc_info);
        } // label: free_irq_data
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).irq_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).irq_data) as *const core::ffi::c_void)); } });
    } // label: free_soc_private
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).llcc_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).llcc_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).smart_qos_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).smart_qos_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } });
    (*(soc_info)).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return rc;
    0 as i32
}

// source line 1984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_soc_deinit_resources(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut soc_private: *mut cam_cpas_private_soc = (((*(soc_info)).soc_private) as *mut cam_cpas_private_soc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_private)).num_caches))) { break '__kf_loop_1; }
            llcc_slice_putd(((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).slic_desc);
        }
    }
    if (((*(soc_private)).icp_clk_index) != (((1 as i32)).wrapping_neg())) {
        rc = cam_soc_util_put_optional_clk(soc_info, (*(soc_private)).icp_clk_index);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_deinit_resources\0".as_ptr()) as *const u8), (1995 as i32), ((b"Error Put optional clk failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(soc_private)).domain_id_info).domain_id_entries) as *const core::ffi::c_void)); } } else { { kvfree(((((*(soc_private)).domain_id_info).domain_id_entries) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).domain_id_clks) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).domain_id_clks) as *const core::ffi::c_void)); } });
    rc = cam_soc_util_release_platform_resource(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_deinit_resources\0".as_ptr()) as *const u8), (2004 as i32), ((b"release platform failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_soc_util_put_reset_resource(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_deinit_resources\0".as_ptr()) as *const u8), (2008 as i32), ((b"release put reset failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).irq_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).irq_data) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).llcc_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).llcc_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_private)).smart_qos_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_private)).smart_qos_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } });
    (*(soc_info)).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return rc;
}

// source line 2019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_soc_enable_resources(mut soc_info: *mut cam_hw_soc_info, mut default_level: u32) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (((*(soc_info)).soc_private) as *mut cam_cpas_private_soc);
    let mut rc: i32 = (0 as i32);
    (*(soc_info)).is_clk_drv_en = (*(soc_private)).enable_cam_clk_drv;
    rc = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, default_level, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_enable_resources\0".as_ptr()) as *const u8), (2031 as i32), ((b"enable platform resource failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 2036
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_soc_disable_resources(mut soc_info: *mut cam_hw_soc_info, mut disable_clocks: bool, mut disable_irq: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), disable_clocks, disable_irq);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_disable_resources\0".as_ptr()) as *const u8), (2044 as i32), ((b"disable platform failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 2049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_soc_disable_irq(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_soc_util_irq_disable(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_soc_disable_irq\0".as_ptr()) as *const u8), (2055 as i32), ((b"disable irq failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 2060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_vmrm_callback_handler(mut cb_data: *mut core::ffi::c_void, mut msg: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut msg_type: u32 = 0 as u32;
    let mut cpas_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut bus_client: *mut cam_soc_bus_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client);
    let mut cpas_msg: *mut cam_vmrm_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vmrm_msg);
    let mut cesta_clk_rate_high: u64 = 0 as u64;
    let mut cesta_clk_rate_low: u64 = 0 as u64;
    let mut clk_level_high: i32 = 0 as i32;
    let mut clk_level_low: i32 = 0 as i32;
    let mut clk_lvl: i32 = 0 as i32;
    let mut highest_level: i32 = 0 as i32;
    let mut do_not_set_src_clk: bool = false;
    let mut cesta_client_idx: i32 = 0 as i32;
    let mut applied_rate: i64 = 0 as i64;
    let mut msg_set_clk_rate: *mut cam_msg_set_clk_rate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_msg_set_clk_rate);
    let mut msg_set_clk_rate_level: *mut cam_msg_set_clk_rate_level = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_msg_set_clk_rate_level);
    let mut msg_icc_vote: *mut cam_msg_icc_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_msg_icc_vote);
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut ab: u64 = 0 as u64;
    let mut ib: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__976: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__977: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                cpas_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                cpas_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
                cpas_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
                bus_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client);
                cpas_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vmrm_msg);
                cesta_clk_rate_high = (0 as u64);
                cesta_clk_rate_low = (0 as u64);
                cesta_client_idx = ((1 as i32)).wrapping_neg();
                applied_rate = (0 as i64);
                msg_set_clk_rate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_msg_set_clk_rate);
                msg_set_clk_rate_level = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_msg_set_clk_rate_level);
                msg_icc_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_msg_icc_vote);
                cpas_hw_intf = ((cb_data) as *mut cam_hw_intf);
                cpas_hw = (((*(cpas_hw_intf)).hw_priv) as *mut cam_hw_info);
                soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
                cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
                cpas_msg = ((msg) as *mut cam_vmrm_msg);
                msg_type = (*(cpas_msg)).msg_type;
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2089 as i32), ((b"msg type %d\0".as_ptr()) as *const u8), msg_type);
 };
}
 };
                match ((msg_type) as i128) {
                    4 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    5 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    6 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    7 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    8 => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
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
                rc = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((*(cpas_hw)).soc_info).lowest_clk_level, ((0 as i32)) != 0);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2096 as i32), ((b"cpas soc enable resource failed %d\0".as_ptr()) as *const u8), rc);
 };
                }
                __kforge_lbl = 8; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                rc = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((0 as i32)) != 0);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2103 as i32), ((b"cpas soc disable resource failed %d\0".as_ptr()) as *const u8), rc);
 };
                }
                __kforge_lbl = 8; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            3 => {
                msg_set_clk_rate = (((((((((&raw mut (*(cpas_msg)).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut cam_msg_set_clk_rate);
                cesta_client_idx = (*(msg_set_clk_rate)).cesta_client_idx;
                cesta_clk_rate_high = (*(msg_set_clk_rate)).clk_rate_high;
                cesta_clk_rate_low = (*(msg_set_clk_rate)).clk_rate_low;
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2114 as i32), ((b"set %s, cesta_client_idx %d rate [%ld %ld] dev_name %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low, (*(soc_info)).dev_name);
 };
}
 };
                rc = cam_soc_util_set_src_clk_rate(soc_info, cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2121 as i32), ((b"set %s, cesta_client_idx %d rate [%ld %ld] dev_name %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low, (*(soc_info)).dev_name);
 };
                }
                __kforge_lbl = 8; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            4 => {
                msg_set_clk_rate_level = (((((((((&raw mut (*(cpas_msg)).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut cam_msg_set_clk_rate_level);
                cesta_client_idx = (*(msg_set_clk_rate_level)).cesta_client_idx;
                clk_level_high = (*(msg_set_clk_rate_level)).clk_level_high;
                clk_level_low = (*(msg_set_clk_rate_level)).clk_level_low;
                cesta_clk_rate_high = (*(msg_set_clk_rate_level)).clk_rate;
                do_not_set_src_clk = (*(msg_set_clk_rate_level)).do_not_set_src_clk;
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2135 as i32), ((b"set %s, cesta_client_idx %d level [%d %d] rate %ld dev_name %s do_not_set_src_clk %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), cesta_client_idx, clk_level_high, clk_level_low, cesta_clk_rate_high, (*(soc_info)).dev_name);
 };
}
 };
                if (cesta_clk_rate_high) != 0 {
                    rc = cam_soc_util_get_clk_level(soc_info, ((cesta_clk_rate_high) as i64), (*(soc_info)).src_clk_idx, (((&raw mut (clk_lvl))) as *mut i32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2143 as i32), ((b"failed to get clk lvl: %d, src clk idx: %d, hlos clk rate %lld\0".as_ptr()) as *const u8), rc, (*(soc_info)).src_clk_idx, cesta_clk_rate_high);
 };
                        return rc;
                    }
                    highest_level = { let mut __UNIQUE_ID_x__976: i32 = clk_level_high;
let mut __UNIQUE_ID_y__977: i32 = clk_lvl;
{
    {
    }
}
(if ((__UNIQUE_ID_x__976) > (__UNIQUE_ID_y__977)) { __UNIQUE_ID_x__976 } else { __UNIQUE_ID_y__977 }) };
                    rc = cam_soc_util_get_valid_clk_rate(soc_info, ((highest_level) as u32), (((&raw mut (applied_rate))) as *mut i64));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2152 as i32), ((b"Failed in getting valid clk rate to apply rc: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2158 as i32), ((b"Highest valid lvl: %d, applying corresponding rate %lld\0".as_ptr()) as *const u8), highest_level, applied_rate);
 };
}
 };
                    rc = cam_soc_util_set_src_clk_rate(soc_info, ((1 as i32)).wrapping_neg(), ((applied_rate) as u64), (0 as u64));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2164 as i32), ((b"Failed in setting camnoc axi clk applied rate:[%lld] rc:%d\0".as_ptr()) as *const u8), applied_rate, rc);
 };
                        return rc;
                    }
                } else {
                    rc = cam_soc_util_set_clk_rate_level(soc_info, cesta_client_idx, ((clk_level_high) as u32), ((clk_level_low) as u32), do_not_set_src_clk);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2173 as i32), ((b"Failed in scaling clock rate level %d for cpas\0".as_ptr()) as *const u8), clk_level_high);
 };
                        return rc;
                    }
                }
                __kforge_lbl = 8; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_4
            5 => {
                msg_icc_vote = (((((((((&raw mut (*(cpas_msg)).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut cam_msg_icc_vote);
                scnprintf((((&raw mut (name))) as *mut u8), (32u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (*(msg_icc_vote)).name)) as *mut u8));
                ab = (*(msg_icc_vote)).ab;
                ib = (*(msg_icc_vote)).ib;
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2185 as i32), ((b"name %s, ab %llu ib %llu\0".as_ptr()) as *const u8), (((&raw mut (name))) as *mut u8), ab, ib);
 };
}
 };
                if (!((strcmp((((((&raw mut (name))) as *mut u8)) as *const u8), (((*(cpas_core)).ahb_bus_client).common_data).name)) != 0)) {
                    bus_client = ((((*(cpas_core)).ahb_bus_client).soc_bus_client) as *mut cam_soc_bus_client);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_2; }
                        if (!((strcmp((((((&raw mut (name))) as *mut u8)) as *const u8), ((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).name)) != 0)) {
                            bus_client = (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).soc_bus_client) as *mut cam_soc_bus_client);
                            __kforge_lbl = 6; continue '__kforge_sm;
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(cpas_core)).num_camnoc_axi_ports))) { break '__kf_loop_3; }
                        if (!((strcmp((((((&raw mut (name))) as *mut u8)) as *const u8), ((((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).name)) != 0)) {
                            bus_client = (((((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).soc_bus_client) as *mut cam_soc_bus_client);
                            break '__kf_loop_3;
                        }
                    }
                }
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: update_bw
            6 => {
                if ((bus_client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2212 as i32), ((b"Invalid bus client name %s\0".as_ptr()) as *const u8), (((&raw mut (name))) as *mut u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = cam_soc_bus_client_update_bw(((bus_client) as *mut core::ffi::c_void), ab, ib, (0 as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2219 as i32), ((b"bus client %s ab %llu ib %llu update bw failed %d\0".as_ptr()) as *const u8), (((&raw mut (name))) as *mut u8), ab, ib, rc);
 };
                }
                __kforge_lbl = 8; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_5
            7 => {
                rc = ((22 as i32)).wrapping_neg();
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_vmrm_callback_handler\0".as_ptr()) as *const u8), (2224 as i32), ((b"Invalid msg type:%d\0".as_ptr()) as *const u8), msg_type);
 };
                __kforge_lbl = 8; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            8 => {
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

