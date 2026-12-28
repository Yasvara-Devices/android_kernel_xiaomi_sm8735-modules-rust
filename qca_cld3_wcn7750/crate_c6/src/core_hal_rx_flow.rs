// ===========================================================================
// LAYER 1: Module Core Logic — hal_rx_flow
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_rx_flow.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_setup_fse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_setup_fse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_write_fse_metadata: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_write_fse_metadata ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_setup_cmem_fse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_setup_cmem_fse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_delete_cmem_fse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_delete_cmem_fse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_get_cmem_fse_timestamp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_get_cmem_fse_timestamp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_delete_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_delete_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_get_tuple_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_get_tuple_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_fst_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_fst_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_fst_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_fst_detach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_flow_toeplitz_hash: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_flow_toeplitz_hash ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_get_hal_hash: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_get_hal_hash ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_insert_flow_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_insert_flow_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_find_flow_from_tuple: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_find_flow_from_tuple ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_rx_flow_cmem_update_reo_dst_ind: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_rx_flow_cmem_update_reo_dst_ind ; .previous");

// source line 33
unsafe extern "C" fn hal_rx_flow_get_cmem_fse(mut hal_soc_hdl: *mut hal_soc_handle, mut fse_offset: u32, mut fse: *mut u32, mut len: u64) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_get_cmem_fse).is_some() {
        (((*((*(hal_soc)).ops)).hal_rx_flow_get_cmem_fse).unwrap_unchecked())(hal_soc, fse_offset, fse, len);
        return;
    }
}

// source line 45
#[inline(always)]
unsafe extern "C" fn hal_rx_dump_fse(mut fse: *mut rx_flow_search_entry, mut index: i32) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: index %d: src_ip_127_96 0x%x src_ip_95_640 0x%x src_ip_63_32 0x%x src_ip_31_0 0x%x dest_ip_127_96 0x%x dest_ip_95_64 0x%x dest_ip_63_32 0x%x dest_ip_31_0 0x%x src_port 0x%x dest_port 0x%x l4_protocol 0x%x valid 0x%x reo_destination_indication 0x%x msdu_drop 0x%x reo_destination_handler 0x%x metadata 0x%x aggregation_count0x%x lro_eligible 0x%x msdu_count 0x%x msdu_byte_count 0x%x timestamp 0x%x cumulative_l4_checksum 0x%x cumulative_ip_length 0x%x tcp_sequence_number 0x%x\0".as_ptr()) as *const u8), ((b"hal_rx_dump_fse\0".as_ptr()) as *const u8), index, rx_flow_search_entry::__bf_get_src_ip_127_96(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_src_ip_95_64(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_src_ip_63_32(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_src_ip_31_0(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_dest_ip_127_96(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_dest_ip_95_64(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_dest_ip_63_32(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_dest_ip_31_0(((fse) as *const rx_flow_search_entry)), ((rx_flow_search_entry::__bf_get_src_port(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_dest_port(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_l4_protocol(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_valid(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_reo_destination_indication(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_msdu_drop(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_reo_destination_handler(((fse) as *const rx_flow_search_entry))) as i32), rx_flow_search_entry::__bf_get_metadata(((fse) as *const rx_flow_search_entry)), ((rx_flow_search_entry::__bf_get_aggregation_count(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_lro_eligible(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_msdu_count(((fse) as *const rx_flow_search_entry))) as i32), rx_flow_search_entry::__bf_get_msdu_byte_count(((fse) as *const rx_flow_search_entry)), rx_flow_search_entry::__bf_get_timestamp(((fse) as *const rx_flow_search_entry)), ((rx_flow_search_entry::__bf_get_cumulative_ip_length_pmac1(((fse) as *const rx_flow_search_entry))) as i32), ((rx_flow_search_entry::__bf_get_cumulative_ip_length(((fse) as *const rx_flow_search_entry))) as i32), rx_flow_search_entry::__bf_get_tcp_sequence_number(((fse) as *const rx_flow_search_entry)));
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_dump_fse_table(mut fst: *mut hal_rx_fst) {
    let mut i: i32 = (0 as i32);
    let mut fse: *mut rx_flow_search_entry = (((*(fst)).base_vaddr) as *mut rx_flow_search_entry);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Number flow table entries %d\0".as_ptr()) as *const u8), ((b"hal_rx_dump_fse_table\0".as_ptr()) as *const u8), (*(fst)).add_flow_count);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(fst)).max_entries) as i32)))) { break '__kf_loop_1; }
            if (rx_flow_search_entry::__bf_get_valid(((((fse).wrapping_offset((i) as isize))) as *const rx_flow_search_entry))) != 0 {
                hal_rx_dump_fse(((((fse).wrapping_offset((i) as isize))) as *mut rx_flow_search_entry), i);
            }
        }
    }
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_dump_cmem_fse(mut hal_soc_hdl: *mut hal_soc_handle, mut fse_offset: u32, mut index: i32) {
    let mut fse: rx_flow_search_entry = { let mut __init: rx_flow_search_entry = core::mem::zeroed();
rx_flow_search_entry::__bf_set_src_ip_127_96(&raw mut __init, (0 as u32));
__init };
    if (!((fse_offset) != 0)) {
        return;
    }
    hal_rx_flow_get_cmem_fse(hal_soc_hdl, fse_offset, (((((&raw mut (fse))) as *mut rx_flow_search_entry)) as *mut u32), (64u64));
    if (rx_flow_search_entry::__bf_get_valid((((&raw mut (fse))) as *const rx_flow_search_entry))) != 0 {
        hal_rx_dump_fse((((&raw mut (fse))) as *mut rx_flow_search_entry), index);
    }
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_setup_fse(mut hal_soc_hdl: *mut hal_soc_handle, mut fst: *mut hal_rx_fst, mut table_offset: u32, mut flow: *mut hal_rx_flow) -> *mut core::ffi::c_void {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_setup_fse).is_some() {
        return (((*((*(hal_soc)).ops)).hal_rx_flow_setup_fse).unwrap_unchecked())(((fst) as *mut u8), table_offset, ((flow) as *mut u8));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_write_fse_metadata(mut hal_soc_hdl: *mut hal_soc_handle, mut fst: *mut hal_rx_fst, mut table_offset: u32, mut flow: *mut hal_rx_flow) -> *mut core::ffi::c_void {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut ret: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_write_fse_metadata).is_some() {
        ret = (((*((*(hal_soc)).ops)).hal_rx_flow_write_fse_metadata).unwrap_unchecked())(((fst) as *mut u8), table_offset, ((flow) as *mut u8));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_setup_cmem_fse(mut hal_soc_hdl: *mut hal_soc_handle, mut cmem_ba: u32, mut table_offset: u32, mut flow: *mut hal_rx_flow) -> u32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_setup_cmem_fse).is_some() {
        return (((*((*(hal_soc)).ops)).hal_rx_flow_setup_cmem_fse).unwrap_unchecked())(hal_soc, cmem_ba, table_offset, ((flow) as *mut u8));
    }
    return (0 as u32);
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_delete_cmem_fse(mut hal_soc_hdl: *mut hal_soc_handle, mut cmem_ba: u32, mut table_offset: u32) -> u32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_delete_cmem_fse).is_some() {
        return (((*((*(hal_soc)).ops)).hal_rx_flow_delete_cmem_fse).unwrap_unchecked())(hal_soc, cmem_ba, table_offset);
    }
    return (0 as u32);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_get_cmem_fse_timestamp(mut hal_soc_hdl: *mut hal_soc_handle, mut fse_offset: u32) -> u32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_get_cmem_fse_ts).is_some() {
        return (((*((*(hal_soc)).ops)).hal_rx_flow_get_cmem_fse_ts).unwrap_unchecked())(hal_soc, fse_offset);
    }
    return (0 as u32);
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_delete_entry(mut hal_soc_hdl: *mut hal_soc_handle, mut fst: *mut hal_rx_fst, mut hal_rx_fse: *mut core::ffi::c_void) -> u32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_delete_entry).is_some() {
        return (((*((*(hal_soc)).ops)).hal_rx_flow_delete_entry).unwrap_unchecked())(((fst) as *mut u8), hal_rx_fse);
    }
    return (((11 as i32)) as u32);
}

// source line 266
unsafe extern "C" fn hal_rx_fst_key_configure(mut fst: *mut hal_rx_fst) {
}

// source line 289
#[inline(always)]
unsafe extern "C" fn hal_rx_fst_get_fse_size(mut hal_soc_hdl: *mut hal_soc_handle) -> u32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_fst_get_fse_size).is_some() {
        return (((*((*(hal_soc)).ops)).hal_rx_fst_get_fse_size).unwrap_unchecked())();
    }
    return (0 as u32);
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_get_tuple_info(mut hal_soc_hdl: *mut hal_soc_handle, mut fst: *mut hal_rx_fst, mut hal_hash: u32, mut tuple_info: *mut hal_flow_tuple_info) -> *mut core::ffi::c_void {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_get_tuple_info).is_some() {
        return (((*((*(hal_soc)).ops)).hal_rx_flow_get_tuple_info).unwrap_unchecked())(((fst) as *mut u8), hal_hash, ((tuple_info) as *mut u8));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 389
unsafe extern "C" fn hal_flow_toeplitz_create_cache(mut fst: *mut hal_rx_fst) {
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_fst_attach(mut hal_soc_hdl: *mut hal_soc_handle, mut qdf_dev: *mut __qdf_device, mut hal_fst_base_paddr: *mut u64, mut max_entries: u16, mut max_search: u16, mut hash_key: *mut u8, mut fst_cmem_base: u64) -> *mut hal_rx_fst {
    let mut fst: *mut hal_rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rx_fst);
    let mut fst_entry_size: u32 = 0 as u32;
    '__lbl_out: {
        fst = ((__qdf_mem_malloc((48u64), ((b"hal_rx_fst_attach\0".as_ptr()) as *const u8), (((401 as i32)) as u32))) as *mut hal_rx_fst);
        if (!(!(fst).is_null())) {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal fst allocation failed\0".as_ptr()) as *const u8), ((b"hal_rx_fst_attach\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rx_fst);
        }
        qdf_mem_set(((fst) as *mut core::ffi::c_void), (((48u64)) as u32), (0 as u32));
        (*(fst)).key = hash_key;
        (*(fst)).max_skid_length = max_search;
        (*(fst)).max_entries = max_entries;
        (*(fst)).hash_mask = ((((((max_entries) as i32)).wrapping_sub((1 as i32)))) as u16);
        fst_entry_size = hal_rx_fst_get_fse_size(hal_soc_hdl);
        (*(fst)).fst_entry_size = fst_entry_size;
        qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"HAL FST allocation %pK %d * %d\n\0".as_ptr()) as *const u8), fst, (((*(fst)).max_entries) as i32), fst_entry_size);
        qdf_ssr_driver_dump_register_region(((b"hal_rx_fst\0".as_ptr()) as *mut u8), ((fst) as *mut core::ffi::c_void), (48u64));
        if ((fst_cmem_base) == ((0 as u64))) {
            (*(fst)).base_vaddr = ((__qdf_mem_alloc_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), (((((((*(fst)).max_entries) as u32)).wrapping_mul(fst_entry_size))) as u64), (((&raw mut (*(fst)).base_paddr)) as *mut u64), ((b"hal_rx_fst_attach\0".as_ptr()) as *const u8), (((430 as i32)) as u32))) as *mut u8);
            if (!(!((*(fst)).base_vaddr).is_null())) {
                qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal fst->base_vaddr allocation failed\0".as_ptr()) as *const u8), ((b"hal_rx_fst_attach\0".as_ptr()) as *const u8));
                __qdf_mem_free(((fst) as *mut core::ffi::c_void));
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rx_fst);
            }
            qdf_ssr_driver_dump_register_region(((b"dp_fisa_hw_fse_table\0".as_ptr()) as *mut u8), (((*(fst)).base_vaddr) as *mut core::ffi::c_void), (((((((*(fst)).max_entries) as u32)).wrapping_mul(fst_entry_size))) as u64));
            (*(hal_fst_base_paddr)) = (*(fst)).base_paddr;
        } else {
            (*(hal_fst_base_paddr)) = fst_cmem_base;
            break '__lbl_out;
        }
        qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"hal_rx_fst base address 0x%pK\0".as_ptr()) as *const u8), (((*(fst)).base_paddr) as *mut core::ffi::c_void));
        qdf_trace_hex_dump((((166 as i32)) as u32), (((8 as i32)) as u32), (((*(fst)).key) as *mut core::ffi::c_void), (40 as i32));
        qdf_mem_set((((*(fst)).base_vaddr) as *mut core::ffi::c_void), (((((*(fst)).max_entries) as u32)).wrapping_mul(fst_entry_size)), (0 as u32));
    } // label: out
    hal_rx_fst_key_configure(fst);
    hal_flow_toeplitz_create_cache(fst);
    return fst;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rx_fst)
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_fst_detach(mut hal_soc_hdl: *mut hal_soc_handle, mut rx_fst: *mut hal_rx_fst, mut qdf_dev: *mut __qdf_device, mut fst_cmem_base: u64) {
    if (((!(!(rx_fst).is_null()))) || ((!(!(qdf_dev).is_null())))) {
        return;
    }
    qdf_ssr_driver_dump_unregister_region(((b"hal_rx_fst\0".as_ptr()) as *mut u8));
    if ((((fst_cmem_base) == ((0 as u64)))) && (!((*(rx_fst)).base_vaddr).is_null())) {
        qdf_ssr_driver_dump_unregister_region(((b"dp_fisa_hw_fse_table\0".as_ptr()) as *mut u8));
        __qdf_mem_free_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), (((((((*(rx_fst)).max_entries) as u32)).wrapping_mul((*(rx_fst)).fst_entry_size))) as u64), (((*(rx_fst)).base_vaddr) as *mut core::ffi::c_void), (*(rx_fst)).base_paddr, (0 as u64));
    }
    __qdf_mem_free(((rx_fst) as *mut core::ffi::c_void));
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_flow_toeplitz_hash(mut hal_fst: *mut core::ffi::c_void, mut flow: *mut hal_rx_flow) -> u32 {
    return (0 as u32);
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_get_hal_hash(mut hal_fst: *mut hal_rx_fst, mut flow_hash: u32) -> u32 {
    let mut trunc_hash: u32 = flow_hash;
    if ((flow_hash) >= ((((*(hal_fst)).max_entries) as u32))) {
        { let __old = trunc_hash; let __nv = (__old & ((((*(hal_fst)).hash_mask) as u32))); trunc_hash = __nv; __nv };
    }
    return trunc_hash;
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_insert_flow_entry(mut hal_soc: *mut hal_soc_handle, mut fst: *mut hal_rx_fst, mut flow_hash: u32, mut flow_tuple_info: *mut core::ffi::c_void, mut flow_idx: *mut u32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut hal_fse: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hal_hash: u32 = (0 as u32);
    let mut hal_tuple_info: hal_flow_tuple_info = { let mut __init: hal_flow_tuple_info = core::mem::zeroed();
__init.dest_ip_127_96 = (0 as u32);
__init };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(fst)).max_skid_length) as i32)))) { break '__kf_loop_1; }
            hal_hash = hal_rx_get_hal_hash(fst, ((flow_hash).wrapping_add(((i) as u32))));
            hal_fse = hal_rx_flow_get_tuple_info(hal_soc, fst, hal_hash, (((&raw mut (hal_tuple_info))) as *mut hal_flow_tuple_info));
            if (!(!(hal_fse).is_null())) {
                break '__kf_loop_1;
            }
            if (!((qdf_mem_cmp((((((&raw mut (hal_tuple_info))) as *mut hal_flow_tuple_info)) as *const core::ffi::c_void), ((flow_tuple_info) as *const core::ffi::c_void), (40u64))) != 0)) {
                (*(flow_idx)) = hal_hash;
                return (((14 as i32)) as u32);
            }
        }
    }
    if ((i) == ((((*(fst)).max_skid_length) as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Max skid length reached for hash %u\0".as_ptr()) as *const u8), ((b"hal_rx_insert_flow_entry\0".as_ptr()) as *const u8), flow_hash);
        return (((46 as i32)) as u32);
    }
    (*(flow_idx)) = hal_hash;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow_hash = %u, skid_entry = %d, flow_addr = %pK flow_idx = %d\0".as_ptr()) as *const u8), ((b"hal_rx_insert_flow_entry\0".as_ptr()) as *const u8), flow_hash, i, hal_fse, (*(flow_idx)));
    return (0 as u32);
}

// source line 588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_find_flow_from_tuple(mut hal_soc_hdl: *mut hal_soc_handle, mut fst: *mut hal_rx_fst, mut flow_hash: u32, mut flow_tuple_info: *mut core::ffi::c_void, mut flow_idx: *mut u32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut hal_fse: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hal_hash: u32 = (0 as u32);
    let mut hal_tuple_info: hal_flow_tuple_info = { let mut __init: hal_flow_tuple_info = core::mem::zeroed();
__init.dest_ip_127_96 = (0 as u32);
__init };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(fst)).max_skid_length) as i32)))) { break '__kf_loop_1; }
            hal_hash = hal_rx_get_hal_hash(fst, ((flow_hash).wrapping_add(((i) as u32))));
            hal_fse = hal_rx_flow_get_tuple_info(hal_soc_hdl, fst, hal_hash, (((&raw mut (hal_tuple_info))) as *mut hal_flow_tuple_info));
            if (!(!(hal_fse).is_null())) {
                continue '__kf_loop_1;
            }
            if (!((qdf_mem_cmp((((((&raw mut (hal_tuple_info))) as *mut hal_flow_tuple_info)) as *const core::ffi::c_void), ((flow_tuple_info) as *const core::ffi::c_void), (40u64))) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((((*(fst)).max_skid_length) as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Max skid length reached for hash %u\0".as_ptr()) as *const u8), ((b"hal_rx_find_flow_from_tuple\0".as_ptr()) as *const u8), flow_hash);
        return (((46 as i32)) as u32);
    }
    (*(flow_idx)) = hal_hash;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow_hash = %u, skid_entry = %d, flow_addr = %pK flow_idx = %d\0".as_ptr()) as *const u8), ((b"hal_rx_find_flow_from_tuple\0".as_ptr()) as *const u8), flow_hash, i, hal_fse, (*(flow_idx)));
    return (0 as u32);
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_rx_flow_cmem_update_reo_dst_ind(mut hal_soc_hdl: *mut hal_soc_handle, mut cmem_ba: u32, mut flow_idx: u32, mut reo_dest_ind: u8) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if ((*((*(hal_soc)).ops)).hal_rx_flow_cmem_update_reo_dst_ind).is_some() {
        (((*((*(hal_soc)).ops)).hal_rx_flow_cmem_update_reo_dst_ind).unwrap_unchecked())(hal_soc, cmem_ba, flow_idx, reo_dest_ind);
    }
}

